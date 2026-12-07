//! The pool and the RLS contract. Ported from `backend/src/db/client.ts` and
//! `backend/src/db/rls.ts`.
//!
//! Row-level security is keyed on ONE setting, `app.user_id`: the viewer's id,
//! or empty for an anonymous visitor. It must be set with `SET LOCAL`
//! semantics inside a transaction (`set_config(.., true)`), so it ends with
//! the transaction and cannot leak to whoever gets the connection next.
//!
//! Handlers reach the database through `ViewerTx` and nothing else, which is
//! the Rust form of the original's rule that a handler touches it only inside
//! `request.data()`. It carries the viewer it was opened for, so the id a
//! query's own predicate binds cannot differ from the one RLS sees.

use crate::{Error, config::Config};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgPool, Postgres, Transaction};
use std::str::FromStr;

pub async fn connect(cfg: &Config) -> Result<PgPool, Error> {
    // `connection: { jit: "off" }`, as the original's pool sets it.
    let options = PgConnectOptions::from_str(&cfg.database_url)?.options([("jit", "off")]);
    let pool = PgPoolOptions::new()
        .max_connections(cfg.pool_max)
        .connect_with(options)
        .await?;
    refuse_privileged_role(&pool).await?;
    Ok(pool)
}

/// A superuser, or a role with BYPASSRLS, reads every row whatever
/// `app.user_id` says. The original relies on being started with the
/// unprivileged `theta_app` URL; a second process is a second chance to get
/// that wrong, so this one checks.
pub async fn refuse_privileged_role(pool: &PgPool) -> Result<(), Error> {
    let (role, privileged): (String, bool) = sqlx::query_as(
        "select current_user::text, (rolsuper or rolbypassrls) from pg_roles where rolname = current_user",
    )
    .fetch_one(pool)
    .await?;
    if privileged {
        return Err(Error::Config(format!(
            "DATABASE_URL connects as `{role}`, which bypasses row-level security; use the unprivileged app role"
        )));
    }
    Ok(())
}

/// A transaction with the RLS viewer pinned. Dropping it rolls back.
pub struct ViewerTx {
    tx: Transaction<'static, Postgres>,
    viewer: Option<i64>,
}

impl ViewerTx {
    /// `withViewer`: BEGIN, then `set_config('app.user_id', <id or ''>, true)`.
    pub async fn begin(pool: &PgPool, viewer: Option<i64>) -> Result<Self, Error> {
        let mut tx = pool.begin().await?;
        sqlx::query("select set_config('app.user_id', $1, true)")
            .bind(viewer.map(|id| id.to_string()).unwrap_or_default())
            .execute(&mut *tx)
            .await?;
        Ok(Self { tx, viewer })
    }

    /// Who this transaction reads as; `None` is the anonymous viewer.
    pub fn viewer(&self) -> Option<i64> {
        self.viewer
    }

    pub fn conn(&mut self) -> &mut sqlx::PgConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), Error> {
        Ok(self.tx.commit().await?)
    }
}
