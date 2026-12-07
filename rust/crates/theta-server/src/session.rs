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
//! A GET or HEAD may be answered from the session cache instead
//! (`shared_state::session_cache`, where the rules are), unless its route
//! needs the truth (`Freshness::Fresh`, the original's `freshSession`). A hit
//! still stamps a last-seen that is due: it goes to the database like a miss,
//! so the throttles hold either way.

use crate::db::ViewerTx;
use crate::http::{bearer_token, cookie, header_str};
use crate::locale::Locale;
use crate::shared_state::session_cache::CachedSession;
use crate::{AppState, Error};
use axum::http::{HeaderMap, Method};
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

/// May this request be answered from the session cache?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freshness {
    /// Yes, if it is a GET or HEAD.
    MayBeCached,
    /// Never: the route's answer must show a revocation or a verification at
    /// once. `freshSession` on the original's route (`GET /me`).
    Fresh,
}

#[derive(sqlx::FromRow)]
struct Row {
    session_id: i64,
    session_expires_at: DateTime<Utc>,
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
           s.expires_at AS session_expires_at,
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

pub async fn resolve(
    state: &AppState,
    method: &Method,
    headers: &HeaderMap,
    freshness: Freshness,
) -> Result<Option<Session>, Error> {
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
    let due = |session_seen: i64, user_seen: i64, now: i64| {
        (
            now - session_seen >= SESSION_TOUCH_INTERVAL_MS,
            now - user_seen >= USER_TOUCH_INTERVAL_MS && !service_worker,
        )
    };
    let session = |cached: &CachedSession| Session {
        session_id: cached.session_id,
        user_id: cached.user_id,
        carrier,
        is_staff: cached.is_staff,
        locale: cached.locale,
    };

    let cache = &state.shared.sessions;
    let cacheable = (method == Method::GET || method == Method::HEAD) && cache.enabled();
    if cacheable && freshness == Freshness::MayBeCached {
        let now = Utc::now().timestamp_millis();
        if let Some(hit) = cache.get(&token_hash, now)
            && due(hit.session_seen_at, hit.user_seen_at, now) == (false, false)
        {
            return Ok(Some(session(&hit)));
        }
    }
    let since = cache.epoch();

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

    let now_ms = now.timestamp_millis();
    let seen = |at: Option<DateTime<Utc>>| at.map_or(0, |t| t.timestamp_millis());
    let (session_due, user_due) = due(
        seen(row.session_last_seen_at),
        seen(row.user_last_seen_at),
        now_ms,
    );
    if session_due {
        sqlx::query("update sessions set last_seen_at = $1 where id = $2")
            .bind(Utc::now())
            .bind(row.session_id)
            .execute(tx.conn())
            .await?;
    }
    if user_due {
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

    let resolved = CachedSession {
        session_id: row.session_id,
        user_id: row.id,
        is_staff: row.admin || row.moderator,
        locale: row.locale.as_deref().and_then(Locale::parse),
        session_seen_at: if session_due {
            now_ms
        } else {
            seen(row.session_last_seen_at)
        },
        user_seen_at: if user_due {
            now_ms
        } else {
            seen(row.user_last_seen_at)
        },
    };
    let answer = session(&resolved);
    if cacheable {
        cache.remember(
            &token_hash,
            resolved,
            row.session_expires_at.timestamp_millis(),
            since,
            Utc::now().timestamp_millis(),
        );
    }
    Ok(Some(answer))
}
