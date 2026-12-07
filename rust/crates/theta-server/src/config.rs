//! The settings this crate shares with the original. Ported from
//! `backend/src/config.ts` and `backend/src/crypto/key-ring.ts`: same names,
//! same defaults, same refusals.

use crate::Error;
use crate::crypto::{DEFAULT_ACTIVE_KEY_ID, KeyRing};

/// `DEV_MASTER_KEYS` in key-ring.ts: `k1:` + base64 of this. Published, so a
/// process may only run on it locally.
const DEV_MASTER_KEY: &[u8; 32] = b"dev-insecure-master-key-00000000";

pub struct Config {
    /// `DATABASE_URL`: the UNPRIVILEGED role. Never the admin URL: a
    /// superuser bypasses row-level security (see `db::connect`).
    pub database_url: String,
    pub pool_max: u32,
    pub keys: KeyRing,
}

impl Config {
    pub fn from_env() -> Result<Self, Error> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    pub fn from_lookup(env: impl Fn(&str) -> Option<String>) -> Result<Self, Error> {
        let set = |name: &str| env(name).filter(|v| !v.is_empty());
        let database_url = set("DATABASE_URL").ok_or_else(|| {
            Error::Config("DATABASE_URL is not set (see backend/.env.example)".into())
        })?;
        let pool_max = match set("DATABASE_POOL_MAX") {
            None => 10,
            Some(raw) => raw
                .parse()
                .map_err(|_| Error::Config(format!("DATABASE_POOL_MAX={raw} is not a number")))?,
        };

        let keys = match set("THETA_MASTER_KEYS") {
            // `THETA_ACTIVE_KEY_ID`: what new values are signed under.
            Some(raw) => KeyRing::parse(
                &raw,
                set("THETA_ACTIVE_KEY_ID")
                    .as_deref()
                    .unwrap_or(DEFAULT_ACTIVE_KEY_ID),
            )
            .map_err(Error::Config)?,
            None => match set("THETA_ACTIVE_KEY_ID") {
                Some(active) if active != DEFAULT_ACTIVE_KEY_ID => {
                    return Err(Error::Config(format!(
                        "THETA_ACTIVE_KEY_ID={active} is not in THETA_MASTER_KEYS"
                    )));
                }
                _ => KeyRing::dev(DEV_MASTER_KEY),
            },
        };
        if keys.contains_key(DEV_MASTER_KEY) {
            // `assertDevKeysAllowed`: the published key is for a process that
            // says it is not production AND is only reachable from this machine.
            let node_env = set("NODE_ENV");
            let host = set("HOST").unwrap_or_else(|| "0.0.0.0".into());
            let allow =
                set("THETA_ALLOW_DEV_KEYS").is_some_and(|v| matches!(v.as_str(), "1" | "true"));
            let local = is_loopback(&host) || allow;
            if node_env.as_deref() == Some("production") || node_env.is_none() || !local {
                return Err(Error::Config(
                    "refusing to run on the published development key: set THETA_MASTER_KEYS, or for \
                     local development set NODE_ENV=development and HOST=127.0.0.1"
                        .into(),
                ));
            }
        }
        Ok(Self {
            database_url,
            pool_max,
            keys,
        })
    }
}

pub(crate) fn is_loopback(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let h = h.trim_start_matches('[').trim_end_matches(']');
    if h == "localhost" {
        return true;
    }
    h.parse::<std::net::IpAddr>()
        .is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(pairs: &[(&str, &str)]) -> Result<Config, Error> {
        let owned: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::from_lookup(move |name| {
            owned
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        })
    }

    #[test]
    fn dev_key_needs_an_explicit_local_environment() {
        let url = ("DATABASE_URL", "postgres://x/y");
        assert!(cfg(&[url]).is_err(), "NODE_ENV unset");
        assert!(
            cfg(&[url, ("NODE_ENV", "development")]).is_err(),
            "HOST not loopback"
        );
        assert!(cfg(&[url, ("NODE_ENV", "production"), ("HOST", "127.0.0.1")]).is_err());
        assert!(cfg(&[url, ("NODE_ENV", "development"), ("HOST", "127.0.0.1")]).is_ok());
        assert!(cfg(&[url, ("NODE_ENV", "test"), ("HOST", "::1")]).is_ok());
        assert!(
            cfg(&[
                url,
                ("NODE_ENV", "development"),
                ("THETA_ALLOW_DEV_KEYS", "1")
            ])
            .is_ok()
        );
    }

    #[test]
    fn a_real_key_runs_anywhere() {
        let key = "k2:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        let c = cfg(&[
            ("DATABASE_URL", "postgres://x/y"),
            ("THETA_MASTER_KEYS", key),
            ("THETA_ACTIVE_KEY_ID", "k2"),
            ("NODE_ENV", "production"),
        ]);
        assert!(c.is_ok());
    }

    /// `THETA_ACTIVE_KEY_ID` must name a key of the ring, as in config.ts.
    #[test]
    fn the_active_key_id_must_be_in_the_ring() {
        let base = [
            ("DATABASE_URL", "postgres://x/y"),
            ("NODE_ENV", "development"),
            ("HOST", "127.0.0.1"),
        ];
        let with = |extra: &[(&str, &str)]| cfg(&[&base[..], extra].concat());
        let key = (
            "THETA_MASTER_KEYS",
            "k2:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        );
        assert!(with(&[key]).is_err(), "k1 by default, and the ring is k2");
        assert!(with(&[key, ("THETA_ACTIVE_KEY_ID", "k2")]).is_ok());
        assert!(
            with(&[("THETA_ACTIVE_KEY_ID", "k1")]).is_ok(),
            "the dev ring"
        );
        assert!(with(&[("THETA_ACTIVE_KEY_ID", "k2")]).is_err());
    }

    #[test]
    fn database_url_is_required() {
        assert!(cfg(&[("NODE_ENV", "development"), ("HOST", "127.0.0.1")]).is_err());
    }
}
