//! Who is asking. Ported from `resolveSession` in
//! `backend/src/auth/session.ts` and `findSessionUser`, `touchSession`,
//! `touchLastSeen` in `backend/src/data`.
//!
//! One `sessions` row, two carriers: the `_t` cookie (web) and
//! `Authorization: Bearer` (the app). A bearer header, when present, is THE
//! credential: a bad one does not fall back to the cookie.
//!
//! Resolution also WRITES: it stamps `sessions.last_seen_at` at most every
//! 15 minutes and `users.last_seen_at` at most every minute (never for the
//! service worker's background polls). A port that only read would leave
//! "last active" frozen for every request it serves.
//!
//! NOT PORTED: the in-process session cache (`session-cache.ts`). Without it
//! every request looks the session up, which is slower but never staler.

use crate::db::ViewerTx;
use crate::http::{bearer_token, cookie, header_str};
use crate::locale::Locale;
use crate::{AppState, Error};
use axum::http::HeaderMap;
use chrono::{DateTime, Utc};

pub const SESSION_COOKIE: &str = "_t";
const SESSION_TOUCH_INTERVAL_MS: i64 = 15 * 60 * 1000;
const USER_TOUCH_INTERVAL_MS: i64 = 60 * 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carrier {
    Cookie,
    Bearer,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub session_id: i64,
    pub user_id: i64,
    pub carrier: Carrier,
    /// `admin OR moderator`. Platform staff; grants no group content.
    pub is_staff: bool,
    pub locale: Option<Locale>,
}

/// `{ id, isStaff }` in the original; `None` is the anonymous viewer.
pub fn viewer_id(session: Option<&Session>) -> Option<i64> {
    session.map(|s| s.user_id)
}

#[derive(sqlx::FromRow)]
struct Row {
    session_id: i64,
    session_last_seen_at: Option<DateTime<Utc>>,
    user_last_seen_at: Option<DateTime<Utc>>,
    id: i64,
    admin: bool,
    moderator: bool,
    locale: Option<String>,
}

/// The lookup of `findSessionUser`, minus the columns no ported route reads
/// yet. The WHERE clause is the original's, verbatim: it is the definition of
/// "a session that still authenticates".
const FIND_SESSION_USER: &str = r#"
    SELECT s.id AS session_id,
           s.last_seen_at AS session_last_seen_at,
           users.last_seen_at AS user_last_seen_at,
           users.id AS id,
           users.admin AS admin,
           users.moderator AS moderator,
           users.locale::text AS locale
      FROM sessions s
      JOIN users ON users.id = s.user_id
     WHERE s.token_hash = $1
       AND s.revoked_at IS NULL
       AND s.expires_at > $2::timestamptz
       AND users.deleted_at IS NULL
       AND (users.suspended_till IS NULL OR users.suspended_till < now())
     LIMIT 1"#;

pub async fn resolve(state: &AppState, headers: &HeaderMap) -> Result<Option<Session>, Error> {
    let bearer = bearer_token(headers);
    let carrier = if bearer.is_some() {
        Carrier::Bearer
    } else {
        Carrier::Cookie
    };
    let Some(token) = bearer.or_else(|| cookie(headers, SESSION_COOKIE)) else {
        return Ok(None);
    };
    let Some(token_hash) = state.keys.hash_token(&token) else {
        return Ok(None);
    };
    let service_worker =
        header_str(headers, "x-theta-client").is_some_and(|c| c.starts_with("theta-web-sw/"));

    // Looked up as the ANONYMOUS viewer, like the original: nobody is signed
    // in until this query says so.
    let mut tx = ViewerTx::begin(&state.pool, None).await?;
    let now = Utc::now();
    let row: Option<Row> = sqlx::query_as(FIND_SESSION_USER)
        .bind(&token_hash)
        .bind(now)
        .fetch_optional(tx.conn())
        .await?;
    let Some(row) = row else {
        tx.commit().await?;
        return Ok(None);
    };

    let since = |seen: Option<DateTime<Utc>>| {
        now.timestamp_millis() - seen.map_or(0, |t| t.timestamp_millis())
    };
    if since(row.session_last_seen_at) >= SESSION_TOUCH_INTERVAL_MS {
        sqlx::query("update sessions set last_seen_at = $1 where id = $2")
            .bind(Utc::now())
            .bind(row.session_id)
            .execute(tx.conn())
            .await?;
    }
    if since(row.user_last_seen_at) >= USER_TOUCH_INTERVAL_MS && !service_worker {
        // `updated_at` too: the original's Drizzle schema stamps it on every
        // UPDATE (`$onUpdate` in schema/_shared.ts), so its statement sets both.
        // Found by the replay's database dump, not by reading `touchLastSeen`.
        sqlx::query("update users set last_seen_at = $1, updated_at = $1 where id = $2")
            .bind(Utc::now())
            .bind(row.id)
            .execute(tx.conn())
            .await?;
    }
    tx.commit().await?;

    Ok(Some(Session {
        session_id: row.session_id,
        user_id: row.id,
        carrier,
        is_staff: row.admin || row.moderator,
        locale: row.locale.as_deref().and_then(Locale::parse),
    }))
}
