//! The settings this crate shares with the original. Ported from
//! `backend/src/config.ts` and `backend/src/crypto/key-ring.ts`: same names,
//! same defaults, same refusals.

use crate::Error;
use crate::crypto::{DEFAULT_ACTIVE_KEY_ID, KeyRing};
use crate::shared_state::client_ip::TrustProxy;
use crate::shared_state::rate_limit::Limiter;

/// `DEV_MASTER_KEYS` in key-ring.ts: `k1:` + base64 of this. Published, so a
/// process may only run on it locally.
const DEV_MASTER_KEY: &[u8; 32] = b"dev-insecure-master-key-00000000";

pub struct Config {
    /// `DATABASE_URL`: the UNPRIVILEGED role. Never the admin URL: a
    /// superuser bypasses row-level security (see `db::connect`).
    pub database_url: String,
    pub pool_max: u32,
    pub keys: KeyRing,
    pub shared: SharedSettings,
    pub settings: Settings,
}

/// The original's plain settings a ported handler reads, from the same names
/// with the same defaults. `Default` is the original's defaults, for a test
/// that builds an `AppState` by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// `MEDIA_SIGNED_WINDOW_SECONDS` (3600): the window a signed media URL's
    /// expiry is rounded to (`media_url`).
    pub media_signed_window_seconds: u64,
    /// `THETA_INTEROP` (off): the interop surface. A route whose answer
    /// depends on it leaves the request to the original while it is on.
    pub interop: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            media_signed_window_seconds: 3600,
            interop: false,
        }
    }
}

impl Settings {
    pub fn from_lookup(env: impl Fn(&str) -> Option<String>) -> Result<Self, Error> {
        let set = |name: &str| env(name).filter(|v| !v.is_empty());
        let default = Self::default();
        // `z.coerce.number().int().positive()`.
        let media_signed_window_seconds = match set("MEDIA_SIGNED_WINDOW_SECONDS") {
            None => default.media_signed_window_seconds,
            Some(raw) => raw
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| {
                    Error::Config(format!(
                        "MEDIA_SIGNED_WINDOW_SECONDS={raw} is not a positive whole number"
                    ))
                })?,
        };
        // `booleanish` in config.ts: "1" and "true" are on.
        let interop = match set("THETA_INTEROP").as_deref() {
            None => default.interop,
            Some("1" | "true") => true,
            Some("0" | "false") => false,
            Some(other) => {
                return Err(Error::Config(format!(
                    "THETA_INTEROP={other} is not 0, 1, true or false"
                )));
            }
        };
        Ok(Self {
            media_signed_window_seconds,
            interop,
        })
    }
}

/// What `shared_state` is started with: the original's own settings for the
/// request limiter, the session cache and the trusted proxies, read from the
/// same names with the same defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedSettings {
    /// `RATE_LIMIT_ENABLED` (on unless `NODE_ENV=test`), `RATE_LIMIT_MAX`
    /// (300), `RATE_LIMIT_WINDOW_MS` (60 000). `None` when it is off.
    pub limiter: Option<Limiter>,
    /// `THETA_SESSION_CACHE_TTL_MS` (5 000; 0 is off, 60 000 the most).
    pub session_cache_ttl_ms: u32,
    /// `TRUST_PROXY` (`loopback`).
    pub trust_proxy: TrustProxy,
}

impl SharedSettings {
    /// `THETA_SHARED_STATE=postgres` says the original counts and announces
    /// through Postgres too (`backend/src/db/shared-state.ts`). Without it the
    /// original's limiter and cache are its own memory, which this process
    /// cannot see, so:
    ///
    ///   · the limiter on is REFUSED: this side would either count nothing or
    ///     grant a second allowance, and neither is the original's limiter;
    ///   · the session cache is off here. Every request then asks the
    ///     database, which is slower and never stale.
    pub fn from_lookup(env: impl Fn(&str) -> Option<String>) -> Result<Self, Error> {
        let set = |name: &str| env(name).filter(|v| !v.is_empty());
        let number = |name: &str, default: u32, min: u32, max: u32| match set(name) {
            None => Ok(default),
            Some(raw) => raw
                .parse::<u32>()
                .ok()
                .filter(|n| (min..=max).contains(n))
                .ok_or_else(|| {
                    Error::Config(format!("{name}={raw} is not a number from {min} to {max}"))
                }),
        };
        let shared = match set("THETA_SHARED_STATE").as_deref().map(str::trim) {
            None | Some("" | "memory") => false,
            Some("postgres") => true,
            Some(other) => {
                return Err(Error::Config(format!(
                    "THETA_SHARED_STATE={other:?}: expected \"postgres\" or \"memory\" (the default)"
                )));
            }
        };
        // `booleanish` in config.ts: "1" and "true" are on.
        let limiter_on = match set("RATE_LIMIT_ENABLED").as_deref() {
            None => set("NODE_ENV").as_deref() != Some("test"),
            Some("1" | "true") => true,
            Some("0" | "false") => false,
            Some(other) => {
                return Err(Error::Config(format!(
                    "RATE_LIMIT_ENABLED={other} is not 0, 1, true or false"
                )));
            }
        };
        let limiter = if limiter_on {
            if !shared {
                return Err(Error::Config(
                    "the request limiter is on (RATE_LIMIT_ENABLED) but its counters are the \
                     original's own memory: set THETA_SHARED_STATE=postgres for both processes, or \
                     RATE_LIMIT_ENABLED=0 for both"
                        .into(),
                ));
            }
            // i32: the window is a Postgres `integer` of milliseconds.
            Some(Limiter {
                max: number("RATE_LIMIT_MAX", 300, 1, u32::MAX)?,
                window_ms: number("RATE_LIMIT_WINDOW_MS", 60_000, 1, i32::MAX.unsigned_abs())?
                    .cast_signed(),
            })
        } else {
            None
        };
        let ttl = number("THETA_SESSION_CACHE_TTL_MS", 5_000, 0, 60_000)?;
        let trust_proxy =
            TrustProxy::parse(&set("TRUST_PROXY").unwrap_or_else(|| "loopback".into()))
                .map_err(Error::Config)?;
        Ok(Self {
            limiter,
            session_cache_ttl_ms: if shared { ttl } else { 0 },
            trust_proxy,
        })
    }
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

        // `THETA_ACTIVE_KEY_ID`: what new values are signed under. Read as
        // written: an empty one is no key id, and is refused like any other
        // that is not in the ring.
        let active = env("THETA_ACTIVE_KEY_ID").unwrap_or_else(|| DEFAULT_ACTIVE_KEY_ID.into());
        let keys = match set("THETA_MASTER_KEYS") {
            Some(raw) => KeyRing::parse(&raw, &active),
            None => KeyRing::dev_under(DEV_MASTER_KEY, &active),
        }
        .map_err(Error::Config)?;
        if keys.contains_key(DEV_MASTER_KEY) {
            // `assertDevKeysAllowed`: the published key is for a process that
            // says it is not production AND is only reachable from this machine.
            let node_env = set("NODE_ENV");
            // `HOST` defaults to 127.0.0.1 in config.ts, as in `dm_crypto::kek`.
            let host = set("HOST").unwrap_or_else(|| "127.0.0.1".into());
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
            shared: SharedSettings::from_lookup(&env)?,
            settings: Settings::from_lookup(&env)?,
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

    const SHARED: (&str, &str) = ("THETA_SHARED_STATE", "postgres");

    #[test]
    fn dev_key_needs_an_explicit_local_environment() {
        let url = ("DATABASE_URL", "postgres://x/y");
        let cfg = |pairs: &[(&str, &str)]| cfg(&[pairs, &[SHARED]].concat());
        assert!(cfg(&[url]).is_err(), "NODE_ENV unset");
        assert!(
            cfg(&[url, ("NODE_ENV", "development"), ("HOST", "0.0.0.0")]).is_err(),
            "HOST not loopback"
        );
        assert!(
            cfg(&[url, ("NODE_ENV", "development")]).is_ok(),
            "HOST unset is the original's default, 127.0.0.1"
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
            SHARED,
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
        let with = |extra: &[(&str, &str)]| cfg(&[&base[..], extra, &[SHARED]].concat());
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
        assert!(
            with(&[("THETA_ACTIVE_KEY_ID", "")]).is_err(),
            "empty is not a key id"
        );
    }

    fn settings(pairs: &[(&str, &str)]) -> Result<SharedSettings, Error> {
        let owned: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        SharedSettings::from_lookup(move |name| {
            owned
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        })
    }

    #[test]
    fn shared_state_defaults_are_the_originals() {
        let s = settings(&[SHARED]).expect("settings");
        assert_eq!(
            s.limiter,
            Some(Limiter {
                max: 300,
                window_ms: 60_000
            })
        );
        assert_eq!(s.session_cache_ttl_ms, 5_000);
        assert_eq!(
            s.trust_proxy,
            TrustProxy::parse("loopback").expect("loopback")
        );

        let s = settings(&[
            SHARED,
            ("RATE_LIMIT_MAX", "10"),
            ("RATE_LIMIT_WINDOW_MS", "3600000"),
            ("THETA_SESSION_CACHE_TTL_MS", "60000"),
            ("TRUST_PROXY", "none"),
        ])
        .expect("settings");
        assert_eq!(
            s.limiter,
            Some(Limiter {
                max: 10,
                window_ms: 3_600_000
            })
        );
        assert_eq!(s.session_cache_ttl_ms, 60_000);
        assert_eq!(s.trust_proxy, TrustProxy::Nobody);

        // The test suite's default, as in config.ts.
        assert_eq!(
            settings(&[SHARED, ("NODE_ENV", "test")])
                .expect("settings")
                .limiter,
            None
        );
        assert!(
            settings(&[SHARED, ("NODE_ENV", "test"), ("RATE_LIMIT_ENABLED", "1")])
                .expect("settings")
                .limiter
                .is_some()
        );
    }

    #[test]
    fn without_shared_state_the_limiter_is_refused_and_the_cache_is_off() {
        assert!(settings(&[]).is_err(), "the limiter is on by default");
        assert!(settings(&[("THETA_SHARED_STATE", "memory")]).is_err());
        let s = settings(&[("RATE_LIMIT_ENABLED", "0")]).expect("settings");
        assert_eq!(s.limiter, None);
        assert_eq!(s.session_cache_ttl_ms, 0, "never stale instead");
        assert!(settings(&[("THETA_SHARED_STATE", "redis"), ("RATE_LIMIT_ENABLED", "0")]).is_err());
    }

    #[test]
    fn what_the_original_refuses_to_start_with() {
        for pair in [
            ("RATE_LIMIT_MAX", "0"),
            ("RATE_LIMIT_MAX", "many"),
            ("RATE_LIMIT_WINDOW_MS", "0"),
            ("THETA_SESSION_CACHE_TTL_MS", "60001"),
            ("RATE_LIMIT_ENABLED", "yes"),
            ("TRUST_PROXY", "true"),
        ] {
            assert!(settings(&[SHARED, pair]).is_err(), "{pair:?}");
        }
    }

    #[test]
    fn the_plain_settings_have_the_originals_defaults() {
        let with = |pairs: &[(&str, &str)]| {
            let mut all = vec![
                ("DATABASE_URL", "postgres://x/y"),
                ("NODE_ENV", "development"),
                ("HOST", "127.0.0.1"),
                ("RATE_LIMIT_ENABLED", "0"),
            ];
            all.extend_from_slice(pairs);
            cfg(&all).map(|c| c.settings)
        };
        assert_eq!(with(&[]).ok(), Some(Settings::default()));
        let set = with(&[("MEDIA_SIGNED_WINDOW_SECONDS", "2"), ("THETA_INTEROP", "1")]).ok();
        assert_eq!(
            set,
            Some(Settings {
                media_signed_window_seconds: 2,
                interop: true
            })
        );
        assert!(with(&[("MEDIA_SIGNED_WINDOW_SECONDS", "0")]).is_err());
        assert!(with(&[("THETA_INTEROP", "yes")]).is_err());
    }

    #[test]
    fn database_url_is_required() {
        assert!(cfg(&[("NODE_ENV", "development"), ("HOST", "127.0.0.1"), SHARED]).is_err());
    }
}
