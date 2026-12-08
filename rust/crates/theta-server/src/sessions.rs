//! `GET /api/v1/sessions`: the viewer's own live sessions, newest first.
//! Ported from `backend/src/routes/v1/sessions.ts` and `listSessionsPage` in
//! `backend/src/data/sessions.ts`.
//!
//! NOT WIRED YET: the handler and its tests are here, and no `WIRED` row
//! sends it requests. The suite-over-HTTP gate wants every wired route
//! answered by Rust in a passing upstream test file, and the only file that
//! asks for this one (`api-v1-auth.test.ts`) does not pass over HTTP for
//! reasons of its own. Until it does, the original answers `GET /sessions`.
//!
//! A person who cannot see their own sessions has no answer to a stolen
//! cookie except a password reset. LIVE sessions only, by the predicate a
//! session authenticates with (not revoked, not expired), so a listed row is
//! one that can be used. No token and no hash is in the payload.
//!
//! WHOSE SESSIONS: the list is the viewer's by its own WHERE clause and by
//! nothing else. `sessions` has NO row-level-security policy (the lookup
//! that authenticates a request runs before anybody is signed in), so
//! `user_id = $1` is the whole rule: `$1` is the transaction's viewer, which
//! the session resolved to, and nothing a request can name. The cursor does
//! not carry the viewer either: one person's cursor in another's hands pages
//! the other's own rows. `tests/account.rs` holds both.
//!
//! Cursor-paged (`crate::paging`), `created_at DESC, id DESC`.
//!
//! ONE KNOWN DIFFERENCE: the cursor's key is `created_at::text`, which
//! Postgres writes in the session's time zone: UTC on this side (sqlx sets
//! it), the database's default on the original's. Where that default is UTC
//! (the compose file, the recording) a `nextCursor` is the original's byte
//! for byte. Elsewhere its key ends `+00` here and in the local offset there;
//! both name the same instant, and each side pages the other's cursor.

use crate::db::ViewerTx;
use crate::paging::{Cursors, Position, keep_page, limit_of, ok_page, rows_to_fetch};
use crate::platform::js_iso;
use crate::problem::Problem;
use crate::request::Caller;
use crate::session::Session;
use crate::{AppState, Error};
use axum::response::Response;
use chrono::{DateTime, Utc};
use serde::Serialize;

/// `Session` on the wire.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionItem {
    id: i64,
    created_at: String,
    last_seen_at: Option<String>,
    expires_at: String,
    user_agent: Option<String>,
    ip_address: Option<String>,
    /// The session this request is authenticated by.
    is_current: bool,
    can: SessionCapabilities,
}

#[derive(Debug, Serialize)]
struct SessionCapabilities {
    /// `canRevokeSession`: asked of the ROW's owner, not assumed from the
    /// filter, so it goes false if the filter is ever dropped.
    revoke: bool,
}

#[derive(sqlx::FromRow)]
struct Row {
    id: i64,
    user_id: i64,
    created_at: DateTime<Utc>,
    /// The sort key at the column's own precision (microseconds), as text:
    /// a bound rendered from milliseconds would skip a row that shares one
    /// with the page boundary.
    created_at_key: String,
    last_seen_at: Option<DateTime<Utc>>,
    expires_at: DateTime<Utc>,
    user_agent: Option<String>,
    ip_address: Option<String>,
}

/// `$1` the viewer, `$2` now, `$3` the rows to fetch (one more than the
/// page), and after a cursor `$4`, `$5` its key and id: both columns
/// descend, so the keyset is one row-value comparison.
fn list_sql(after: bool) -> String {
    format!(
        r#"
    SELECT id, user_id, created_at, created_at::text AS created_at_key,
           last_seen_at, expires_at, user_agent, ip_address
      FROM sessions
     WHERE sessions.user_id = $1
       AND sessions.revoked_at IS NULL
       AND sessions.expires_at > $2{keyset}
     ORDER BY sessions.created_at DESC, sessions.id DESC
     LIMIT $3"#,
        keyset = if after {
            "\n       AND (sessions.created_at, sessions.id) < ($4::timestamptz, $5::bigint)"
        } else {
            ""
        }
    )
}

/// One page of the viewer's sessions, and whether there is another.
pub struct SessionsPage {
    pub items: Vec<SessionItem>,
    pub has_more: bool,
    /// The last row's position: where the next page starts.
    pub last: Option<Position>,
}

/// `listSessionsPage` and `serializeSession`, as the transaction's viewer.
/// `current` is the session the request came with.
pub async fn list(
    tx: &mut ViewerTx,
    current: i64,
    limit: u32,
    after: Option<&Position>,
) -> Result<SessionsPage, Error> {
    let Some(viewer) = tx.viewer() else {
        return Ok(SessionsPage {
            items: Vec::new(),
            has_more: false,
            last: None,
        });
    };
    let sql = list_sql(after.is_some());
    let mut query = sqlx::query_as::<_, Row>(&sql)
        .bind(viewer)
        .bind(Utc::now())
        .bind(rows_to_fetch(limit));
    if let Some(after) = after {
        query = query.bind(&after.key).bind(after.id);
    }
    let (rows, has_more) = keep_page(query.fetch_all(tx.conn()).await?, limit);
    let last = rows
        .last()
        .map(|row| Position::unpinned(row.created_at_key.clone(), row.id));
    let items = rows
        .into_iter()
        .map(|row| SessionItem {
            id: row.id,
            created_at: js_iso(row.created_at),
            last_seen_at: row.last_seen_at.map(js_iso),
            expires_at: js_iso(row.expires_at),
            user_agent: row.user_agent,
            ip_address: row.ip_address,
            is_current: row.id == current,
            can: SessionCapabilities {
                revoke: row.user_id == viewer,
            },
        })
        .collect();
    Ok(SessionsPage {
        items,
        has_more,
        last,
    })
}

/// The handler. `caller` is who `request::answer` let in; `cursor` and
/// `limit` are the query parameters, if the request carried them.
pub async fn get_sessions(
    state: &AppState,
    caller: Caller,
    cursor: Option<&str>,
    limit: Option<&str>,
) -> Result<Response, Error> {
    let answer = answer(
        state,
        caller.session.as_ref(),
        cursor,
        limit,
        &caller.request_id,
    )
    .await?;
    Ok(match answer {
        Ok(response) => response,
        Err(problem) => problem.into_response(caller.locale, &caller.request_id),
    })
}

async fn answer(
    state: &AppState,
    session: Option<&Session>,
    cursor: Option<&str>,
    limit: Option<&str>,
    request_id: &str,
) -> Result<Result<Response, Problem>, Error> {
    // The `authenticated` guard, before anything about the request is read:
    // an anonymous caller with a bad cursor is told to sign in.
    let Some(session) = session else {
        return Ok(Err(Problem::Unauthenticated));
    };
    let limit = limit_of(limit);
    // One sort, one filter set: nothing to vary, but a cursor from another
    // collection must not page this one.
    let cursors = Cursors::of(&state.keys, &["sessions".into()]);
    // An empty `?cursor=` is no cursor (`request.query.cursor ? … : null`).
    let after = match cursor.filter(|raw| !raw.is_empty()) {
        None => None,
        Some(raw) => match cursors.decode(raw) {
            Ok(position) => Some(position),
            Err(problem) => return Ok(Err(problem)),
        },
    };

    let mut tx = ViewerTx::begin(&state.pool, Some(session.user_id)).await?;
    let page = list(&mut tx, session.session_id, limit, after.as_ref()).await?;
    tx.commit().await?;

    Ok(Ok(ok_page(
        &page.items,
        &cursors.page(limit, page.has_more, page.last.as_ref()),
        request_id,
    )))
}
