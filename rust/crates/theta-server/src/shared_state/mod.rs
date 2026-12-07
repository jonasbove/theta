//! State the original keeps in one process's memory, shared with it through
//! Postgres while two processes serve one site (ADR 0006,
//! `backend/src/db/shared-state.ts`, `backend/drizzle/0183_shared_state.sql`).
//!
//!   · `rate_limit`: the request limiter. The counters are rows; both
//!     processes count through one SQL function.
//!   · `session_cache`: each process keeps its own cache of resolved
//!     sessions; a forget made in either is announced on a Postgres channel
//!     and heard by both.
//!   · `client_ip`: whose address an anonymous request is counted under.
//!
//! Not here yet, and why, is in ADR 0006: the sign-in limits, the bound on
//! password work and the adaptive poll floor.

pub mod client_ip;
pub mod rate_limit;
pub mod session_cache;

use crate::db::ViewerTx;
use crate::{Error, config::SharedSettings};
use client_ip::TrustProxy;
use rate_limit::Limiter;
use session_cache::SessionCache;
use sqlx::PgPool;
use sqlx::postgres::PgListener;
use std::sync::Arc;
use std::time::Duration;

/// The channel a forget is announced on; the payload is the user id in
/// decimal. `SESSIONS_FORGOTTEN_CHANNEL` in `backend/src/db/shared-state.ts`.
pub const SESSIONS_FORGOTTEN_CHANNEL: &str = "theta_sessions_forgotten";

/// Cheap to clone; one per process.
#[derive(Clone)]
pub struct SharedState {
    /// `None`: `RATE_LIMIT_ENABLED` is off, nothing is counted.
    pub limiter: Option<Limiter>,
    pub sessions: Arc<SessionCache>,
    pub trust_proxy: TrustProxy,
}

impl SharedState {
    /// Nothing shared: no limiter, no cache. For tests of other things.
    pub fn off() -> Self {
        Self {
            limiter: None,
            sessions: Arc::new(SessionCache::new(0)),
            trust_proxy: TrustProxy::Nobody,
        }
    }

    /// With the cache on, starts the task that LISTENs for forgets for as
    /// long as the process lives. The cache serves nothing until that task
    /// has its connection, and empties whenever it loses it.
    pub fn start(pool: &PgPool, settings: SharedSettings) -> Self {
        // The listener keeps one of the pool's connections for good. From a
        // pool of one that would leave none for requests, so there the cache
        // stays off: every request asks the database.
        let ttl = if pool.options().get_max_connections() < 2 {
            0
        } else {
            settings.session_cache_ttl_ms
        };
        let sessions = Arc::new(SessionCache::new(ttl));
        if sessions.enabled() {
            tokio::spawn(hear_forgets(pool.clone(), Arc::clone(&sessions)));
        }
        Self {
            limiter: settings.limiter,
            sessions,
            trust_proxy: settings.trust_proxy,
        }
    }

    /// `forgetSessionsOf`: the account's sessions changed, or what they
    /// resolve to did. Every write that changes it calls this INSIDE its
    /// transaction (the list is at `findSessionUser`,
    /// `backend/src/data/sessions.ts`).
    ///
    /// Forgotten here at once, so a lookup that starts before the commit does
    /// not store the old row; and announced with `pg_notify`, which Postgres
    /// delivers when the transaction commits and not at all if it rolls back.
    /// The announcement comes back to this process too, which is what forgets
    /// an entry stored between this call and the commit.
    pub async fn forget_sessions_of(&self, tx: &mut ViewerTx, user_id: i64) -> Result<(), Error> {
        self.sessions.forget_user(user_id);
        sqlx::query("select pg_notify($1, $2)")
            .bind(SESSIONS_FORGOTTEN_CHANNEL)
            .bind(user_id.to_string())
            .execute(tx.conn())
            .await?;
        Ok(())
    }
}

/// How long to wait before connecting again after the LISTEN connection
/// failed. The cache is off meanwhile, so this only bounds how soon it is
/// back on.
const RECONNECT_AFTER: Duration = Duration::from_millis(500);

async fn hear_forgets(pool: PgPool, cache: Arc<SessionCache>) {
    loop {
        if let Err(error) = hear_forgets_once(&pool, &cache).await {
            eprintln!(
                "shared state: the forget listener stopped, the session cache is off: {error}"
            );
        }
        // Announcements made from now on are lost until the next LISTEN.
        cache.set_ready(false);
        if pool.is_closed() {
            return;
        }
        tokio::time::sleep(RECONNECT_AFTER).await;
    }
}

async fn hear_forgets_once(pool: &PgPool, cache: &SessionCache) -> Result<(), sqlx::Error> {
    let mut listener = PgListener::connect_with(pool).await?;
    listener.listen(SESSIONS_FORGOTTEN_CHANNEL).await?;
    cache.set_ready(true);
    // `try_recv` answers `None` when the connection was lost: whatever was
    // announced since is gone, so start over rather than let it reconnect
    // quietly.
    while let Some(notification) = listener.try_recv().await? {
        match notification.payload().parse::<i64>() {
            Ok(user_id) if user_id > 0 => cache.forget_user(user_id),
            _ => cache.forget_everything(),
        }
    }
    Ok(())
}
