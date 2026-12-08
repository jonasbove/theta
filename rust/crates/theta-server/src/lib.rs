//! The Rust port of Theta's backend, one slice at a time.
//!
//! Nothing here listens on a port. The front door (`rust/app`) owns the
//! socket and calls into this crate for the routes that have been wired; every
//! other request it proxies to the original Fastify server. Both processes
//! share one Postgres, so what this crate must get exactly right is the part
//! the database trusts it for: WHO the request is (`session`) and the
//! per-transaction RLS viewer (`db`).
//!
//! Each module names the TypeScript it was ported from. The original is the
//! specification; when the two disagree, `rust-anything app replay` says so.

pub mod avatar;
pub mod body;
pub mod config;
pub mod crypto;
pub mod db;
pub mod discovery;
pub mod dm_crypto;
pub mod documents;
pub mod group_rules;
pub mod groups;
pub mod http;
pub mod js_number;
pub mod locale;
pub mod me;
pub mod media_url;
pub mod messages;
pub mod meta;
pub mod notification_catalogue;
pub mod openapi;
pub mod paging;
pub mod places;
pub mod platform;
pub mod problem;
pub mod request;
pub mod session;
pub mod sessions;
pub mod shared_state;
pub mod state;
pub mod users;
pub mod wired;

use sqlx::PgPool;

/// What every ported handler needs. Cheap to clone.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub keys: std::sync::Arc<crypto::KeyRing>,
    /// The request limiter and the session cache, shared with the original.
    pub shared: shared_state::SharedState,
    /// The original's plain settings a handler reads.
    pub settings: config::Settings,
    /// The settings a response shows (`platform`), or why they could not be
    /// read; ask through [`AppState::platform`].
    pub platform: std::sync::Arc<Result<platform::Settings, String>>,
}

/// Why a ported handler could not answer. The front door treats any of these
/// as "let the original answer" and logs it, so a bug here degrades to the old
/// behaviour instead of a wrong response.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("configuration: {0}")]
    Config(String),
    /// A wired route's declaration and `backend/openapi.json` disagree.
    #[error("contract: {0}")]
    Contract(String),
    #[error("database: {0}")]
    Db(#[from] sqlx::Error),
    /// Something the original decides in a way this port does not reproduce.
    #[error("not ported: {0}")]
    Unported(&'static str),
}

impl AppState {
    /// Connect with the settings the original reads (`backend/src/config.ts`,
    /// `backend/src/db/client.ts`).
    pub async fn from_env() -> Result<Self, Error> {
        let cfg = config::Config::from_env()?;
        let pool = db::connect(&cfg).await?;
        let shared = shared_state::SharedState::start(&pool, cfg.shared);
        Ok(Self {
            pool,
            keys: std::sync::Arc::new(cfg.keys),
            shared,
            settings: cfg.settings,
            platform: std::sync::Arc::new(platform::Settings::from_env()),
        })
    }

    /// The settings a response shows. `Err` when one of them is written in a
    /// way this port does not read (`platform`): the route that asked is then
    /// the original's to answer, and the log says which setting.
    pub fn platform(&self) -> Result<&platform::Settings, Error> {
        self.platform
            .as_ref()
            .as_ref()
            .map_err(|why| Error::Config(why.clone()))
    }
}
