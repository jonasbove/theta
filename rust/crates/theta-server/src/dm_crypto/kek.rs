//! The key-encryption-key provider and its settings. Ported from
//! `backend/src/crypto/dm/kek.ts`, `backend/src/crypto/dm/local-kek.ts` and
//! the DM part of `backend/src/config.ts`.
//!
//! A conversation's 32-byte data key is only ever stored WRAPPED
//! (`conversations.dek_wrapped`). Two providers wrap it:
//!
//!   openbao  Transit key `theta-dm`. The plaintext key exists only in this
//!            process's memory; every unwrap is in OpenBao's audit log.
//!            Production.
//!   local    AES-256-GCM under `DM_LOCAL_KEK`. Stage (its own KEK) and
//!            development (the fixed dev KEK). Refused in production.

use super::cipher::{self, NONCE_BYTES, TAG_BYTES, node_base64};
use super::openbao::{OpenBaoAuth, OpenBaoClient, OpenBaoOptions};
use super::{DataKey, KeysUnavailable, ProviderError};
use crate::Error;
use crate::config::is_loopback;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use std::time::Duration;
use zeroize::Zeroizing;

/// `DEV_DM_LOCAL_KEK` in local-kek.ts, before its base64. Published, so a
/// process may only run on it locally; the replay snapshot is sealed under it.
pub const DEV_DM_LOCAL_KEK: &[u8; 32] = b"dev-insecure-dm-local-kek-000000";

const LOCAL_PREFIX: &str = "local:v1:";
const LOCAL_AAD: &[u8] = b"theta-dm-data-key";

/// Who wraps the data keys, as the environment says (`DM_KEY_PROVIDER`).
pub enum DmConfig {
    Local { kek: Zeroizing<[u8; 32]> },
    OpenBao(OpenBaoOptions),
}

impl std::fmt::Debug for DmConfig {
    /// The provider's name and nothing else: both arms hold a secret.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Local { .. } => "DmConfig::Local",
            Self::OpenBao(_) => "DmConfig::OpenBao",
        })
    }
}

/// `parseLocalKek`: 32 bytes of base64. The error never echoes the value.
fn parse_local_kek(raw: &str) -> Result<Zeroizing<[u8; 32]>, Error> {
    let bytes = Zeroizing::new(node_base64(raw));
    let key: [u8; 32] = bytes.as_slice().try_into().map_err(|_| {
        Error::Config(format!(
            "DM_LOCAL_KEK must be 32 bytes of base64 (got {})",
            bytes.len()
        ))
    })?;
    Ok(Zeroizing::new(key))
}

impl DmConfig {
    pub fn from_env() -> Result<Self, Error> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// The same names, defaults and refusals as config.ts. An empty variable
    /// counts as unset, as everywhere in this crate's settings.
    pub fn from_lookup(env: impl Fn(&str) -> Option<String>) -> Result<Self, Error> {
        let set = |name: &str| env(name).filter(|v| !v.is_empty());
        let or = |name: &str, default: &str| set(name).unwrap_or_else(|| default.to_owned());
        let refuse = |why: &str| Err(Error::Config(why.to_owned()));

        let node_env = set("NODE_ENV");
        let production = node_env.as_deref() == Some("production");
        let openbao = match or("DM_KEY_PROVIDER", "local").as_str() {
            "local" => false,
            "openbao" => true,
            _ => return refuse("DM_KEY_PROVIDER must be `openbao` or `local`"),
        };
        let token_auth = match or("OPENBAO_AUTH", "kubernetes").as_str() {
            "kubernetes" => false,
            "token" => true,
            _ => return refuse("OPENBAO_AUTH must be `kubernetes` or `token`"),
        };
        // Parsed whichever provider is chosen, as the original does: a KEK
        // that is set but broken refuses the boot.
        let kek = match set("DM_LOCAL_KEK") {
            Some(raw) => parse_local_kek(&raw)?,
            None => Zeroizing::new(*DEV_DM_LOCAL_KEK),
        };
        let dev_kek = *kek == *DEV_DM_LOCAL_KEK;
        let addr = or("OPENBAO_ADDR", "");

        if production && !openbao {
            // E7: stage runs the local provider with its own key; production never.
            if set("SENTRY_ENVIRONMENT").as_deref() != Some("stage") {
                return refuse(
                    "DM_KEY_PROVIDER=local is refused in production (only stage, SENTRY_ENVIRONMENT=stage, may use it)",
                );
            }
            if dev_kek {
                return refuse("DM_LOCAL_KEK must be set on stage (it is the dev key)");
            }
        }
        if openbao && addr.is_empty() {
            return refuse("DM_KEY_PROVIDER=openbao requires OPENBAO_ADDR");
        }
        if production && openbao && token_auth {
            return refuse(
                "OPENBAO_AUTH=token is for tests and development; production uses kubernetes auth",
            );
        }
        // `assertDevKeysAllowed`: the published KEK and a static token are for
        // a process that says it is not production AND is only reachable from
        // this machine.
        if !production && ((!openbao && dev_kek) || (openbao && token_auth)) {
            let allow =
                set("THETA_ALLOW_DEV_KEYS").is_some_and(|v| matches!(v.as_str(), "1" | "true"));
            let local = is_loopback(&or("HOST", "0.0.0.0")) || allow;
            if node_env.is_none() || !local {
                return refuse(
                    "refusing to run on the published development DM key or a static OpenBao token: set \
                     DM_LOCAL_KEK (or use kubernetes auth), or for local development set \
                     NODE_ENV=development and HOST=127.0.0.1",
                );
            }
        }

        if !openbao {
            return Ok(Self::Local { kek });
        }
        Ok(Self::OpenBao(OpenBaoOptions {
            addr,
            transit_mount: or("OPENBAO_TRANSIT_MOUNT", "transit-dm"),
            key_name: or("OPENBAO_TRANSIT_KEY", "theta-dm"),
            auth: if token_auth {
                OpenBaoAuth::Token {
                    token: or("OPENBAO_TOKEN", ""),
                }
            } else {
                OpenBaoAuth::Kubernetes {
                    mount: or("OPENBAO_K8S_MOUNT", "k8s-backend"),
                    role: or("OPENBAO_K8S_ROLE", "theta-backend"),
                    token_file: or("OPENBAO_K8S_TOKEN_FILE", "/var/run/secrets/openbao/token")
                        .into(),
                }
            },
            timeout: Duration::from_secs(5),
            extra_ca_file: set("NODE_EXTRA_CA_CERTS").map(Into::into),
        }))
    }
}

pub(super) struct LocalKek(pub(super) Zeroizing<[u8; 32]>);

impl LocalKek {
    fn wrap(&self, key: &DataKey) -> String {
        let raw = cipher::encrypt(&self.0, LOCAL_AAD, key.bytes());
        format!("{LOCAL_PREFIX}{}", URL_SAFE_NO_PAD.encode(raw))
    }

    fn unwrap_one(&self, wrapped: &str) -> Option<DataKey> {
        let raw = node_base64(wrapped.strip_prefix(LOCAL_PREFIX)?);
        if raw.len() != NONCE_BYTES + 32 + TAG_BYTES {
            return None;
        }
        let key = Zeroizing::new(cipher::decrypt(&self.0, LOCAL_AAD, &raw)?);
        DataKey::from_slice(&key)
    }
}

pub(super) enum KeyProvider {
    Local(LocalKek),
    OpenBao(OpenBaoClient),
}

/// A REFUSAL IS A MISCONFIGURATION, BUT TO A REQUEST IT IS THE SAME OUTAGE:
/// 503 and nothing written, never a plaintext fallback. `rewrap` is the
/// rotation job's, which wants the refusal as it is.
fn as_unavailable(what: &str) -> impl Fn(ProviderError) -> KeysUnavailable {
    move |err| match err {
        ProviderError::Unavailable(unavailable) => unavailable,
        ProviderError::Refused(refused) => KeysUnavailable::new(format!("{what}: {refused}")),
    }
}

impl KeyProvider {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Local(_) => "local",
            Self::OpenBao(_) => "openbao",
        }
    }

    pub(super) async fn new_data_key(&self) -> Result<(DataKey, String), KeysUnavailable> {
        match self {
            Self::Local(kek) => {
                let key = DataKey::generate();
                let wrapped = kek.wrap(&key);
                Ok((key, wrapped))
            }
            Self::OpenBao(client) => client.datakey().await.map_err(as_unavailable("datakey")),
        }
    }

    /// One batch; `None` for an entry that does not unwrap. `Err` when the
    /// provider cannot be asked.
    pub(super) async fn unwrap(
        &self,
        wrapped: &[String],
    ) -> Result<Vec<Option<DataKey>>, KeysUnavailable> {
        match self {
            Self::Local(kek) => Ok(wrapped.iter().map(|w| kek.unwrap_one(w)).collect()),
            Self::OpenBao(client) => client
                .decrypt(wrapped)
                .await
                .map_err(as_unavailable("decrypt")),
        }
    }

    /// Re-wrap under the newest key version. The data keys do not change.
    pub(super) async fn rewrap(&self, wrapped: &[String]) -> Result<Vec<String>, ProviderError> {
        match self {
            Self::Local(kek) => wrapped
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    kek.unwrap_one(w).map(|key| kek.wrap(&key)).ok_or_else(|| {
                        ProviderError::Unavailable(KeysUnavailable::new(format!(
                            "local rewrap: entry {i} does not unwrap"
                        )))
                    })
                })
                .collect(),
            Self::OpenBao(client) => client.rewrap(wrapped).await,
        }
    }

    pub(super) async fn probe(&self) -> Result<(), KeysUnavailable> {
        match self {
            Self::Local(_) => Ok(()),
            Self::OpenBao(client) => client.probe().await.map_err(as_unavailable("probe")),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn cfg(pairs: &[(&str, &str)]) -> Result<DmConfig, Error> {
        let owned: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        DmConfig::from_lookup(move |name| {
            owned
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        })
    }

    const DEV: [(&str, &str); 2] = [("NODE_ENV", "development"), ("HOST", "127.0.0.1")];
    /// 32 × 0x01 in base64: stage's "own" KEK in these tests.
    const OWN_KEK: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";

    #[test]
    fn the_test_kek_is_32_bytes() {
        assert_eq!(*parse_local_kek(OWN_KEK).unwrap(), [1; 32]);
    }

    fn refusal(pairs: &[(&str, &str)]) -> String {
        cfg(pairs).unwrap_err().to_string()
    }

    #[test]
    fn defaults_to_local_with_the_dev_kek_outside_production() {
        let DmConfig::Local { kek } = cfg(&DEV).unwrap() else {
            panic!("not the local provider");
        };
        assert_eq!(*kek, *DEV_DM_LOCAL_KEK);
    }

    #[test]
    fn the_dev_kek_needs_an_explicit_local_environment() {
        assert!(cfg(&[]).is_err(), "NODE_ENV unset");
        assert!(
            cfg(&[("NODE_ENV", "development")]).is_err(),
            "HOST not loopback"
        );
        assert!(cfg(&[("NODE_ENV", "development"), ("THETA_ALLOW_DEV_KEYS", "1")]).is_ok());
        // A KEK of one's own runs anywhere that is not production.
        assert!(cfg(&[("DM_LOCAL_KEK", OWN_KEK)]).is_ok());
    }

    #[test]
    fn refuses_local_in_production() {
        let why = refusal(&[("NODE_ENV", "production"), ("DM_LOCAL_KEK", OWN_KEK)]);
        assert!(why.contains("DM_KEY_PROVIDER=local is refused in production"));
    }

    #[test]
    fn allows_local_on_stage_with_stages_own_kek_and_refuses_the_dev_kek_there() {
        let stage = [("NODE_ENV", "production"), ("SENTRY_ENVIRONMENT", "stage")];
        assert!(cfg(&[stage[0], stage[1], ("DM_LOCAL_KEK", OWN_KEK)]).is_ok());
        assert!(refusal(&stage).contains("DM_LOCAL_KEK must be set on stage"));
    }

    #[test]
    fn refuses_openbao_without_an_address_and_a_static_token_in_production() {
        let why = refusal(&[("NODE_ENV", "production"), ("DM_KEY_PROVIDER", "openbao")]);
        assert!(why.contains("requires OPENBAO_ADDR"));
        let why = refusal(&[
            ("NODE_ENV", "production"),
            ("DM_KEY_PROVIDER", "openbao"),
            ("OPENBAO_ADDR", "https://bao.example"),
            ("OPENBAO_AUTH", "token"),
        ]);
        assert!(why.contains("OPENBAO_AUTH=token is for tests and development"));
        // The same token auth outside production is dev material: loopback only.
        let dev_token = [
            ("DM_KEY_PROVIDER", "openbao"),
            ("OPENBAO_ADDR", "http://127.0.0.1:8200"),
            ("OPENBAO_AUTH", "token"),
        ];
        assert!(
            cfg(&[
                dev_token[0],
                dev_token[1],
                dev_token[2],
                ("NODE_ENV", "development")
            ])
            .is_err()
        );
        assert!(cfg(&[dev_token[0], dev_token[1], dev_token[2], DEV[0], DEV[1]]).is_ok());
    }

    #[test]
    fn openbao_in_production_takes_the_originals_defaults() {
        let DmConfig::OpenBao(opts) = cfg(&[
            ("NODE_ENV", "production"),
            ("DM_KEY_PROVIDER", "openbao"),
            ("OPENBAO_ADDR", "https://bao.example/"),
        ])
        .unwrap() else {
            panic!("not the OpenBao provider");
        };
        assert_eq!(opts.transit_mount, "transit-dm");
        assert_eq!(opts.key_name, "theta-dm");
        assert_eq!(opts.timeout, Duration::from_secs(5));
        let OpenBaoAuth::Kubernetes {
            mount,
            role,
            token_file,
        } = opts.auth
        else {
            panic!("not kubernetes auth");
        };
        assert_eq!(
            (mount.as_str(), role.as_str(), token_file.to_str()),
            (
                "k8s-backend",
                "theta-backend",
                Some("/var/run/secrets/openbao/token")
            )
        );
    }

    #[test]
    fn refuses_a_kek_that_is_not_32_bytes_without_echoing_it() {
        let why = refusal(&[DEV[0], DEV[1], ("DM_LOCAL_KEK", "aGVtbWVsaWd0")]);
        assert!(why.contains("must be 32 bytes of base64 (got 9)"), "{why}");
        assert!(!why.contains("aGVtbWVsaWd0"));
        // Also when OpenBao is the provider: the original parses it regardless.
        assert!(
            cfg(&[
                ("NODE_ENV", "production"),
                ("DM_KEY_PROVIDER", "openbao"),
                ("OPENBAO_ADDR", "https://bao.example"),
                ("DM_LOCAL_KEK", "aGVtbWVsaWd0"),
            ])
            .is_err()
        );
    }

    #[test]
    fn refuses_a_provider_it_does_not_know() {
        assert!(cfg(&[DEV[0], DEV[1], ("DM_KEY_PROVIDER", "vault")]).is_err());
    }

    /// Computed by `node:crypto` the way kek.ts calls it, with the nonce
    /// fixed to 00..0b: KEK 32 × 0x09, data key 32 × 0x07.
    const ORIGINAL_WRAPPED: &str =
        "local:v1:AAECAwQFBgcICQoL7VacxTtILeKYUSuY18TCM9RyiKWaFzujeAk38UHO-NzoK9ABJs0AhJksQbnUvfAS";

    fn kek() -> LocalKek {
        LocalKek(Zeroizing::new([9; 32]))
    }

    #[test]
    fn unwraps_what_the_original_wrapped() {
        let key = kek().unwrap_one(ORIGINAL_WRAPPED).unwrap();
        assert_eq!(key.bytes(), &[7; 32]);
    }

    #[test]
    fn wraps_a_fresh_key_and_unwraps_it() {
        let key = DataKey::generate();
        let wrapped = kek().wrap(&key);
        assert!(wrapped.starts_with("local:v1:"));
        assert_eq!(kek().unwrap_one(&wrapped).unwrap().bytes(), key.bytes());
        assert_ne!(wrapped, kek().wrap(&key), "a nonce per wrap");
    }

    #[test]
    fn answers_nothing_for_another_kek_or_another_format() {
        let other = LocalKek(Zeroizing::new([8; 32]));
        assert!(other.unwrap_one(ORIGINAL_WRAPPED).is_none());
        assert!(kek().unwrap_one("vault:v1:abc").is_none());
        assert!(kek().unwrap_one("local:v1:AAAA").is_none());
        assert!(kek().unwrap_one("").is_none());
    }

    #[tokio::test]
    async fn rewraps_to_a_new_value_that_unwraps_to_the_same_key() {
        let provider = KeyProvider::Local(kek());
        let rewrapped = provider
            .rewrap(&[ORIGINAL_WRAPPED.to_owned()])
            .await
            .unwrap();
        assert_ne!(rewrapped[0], ORIGINAL_WRAPPED);
        assert_eq!(kek().unwrap_one(&rewrapped[0]).unwrap().bytes(), &[7; 32]);
        let err = provider
            .rewrap(&[ORIGINAL_WRAPPED.to_owned(), "local:v1:AAAA".to_owned()])
            .await
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "DM keys unavailable: local rewrap: entry 1 does not unwrap"
        );
    }
}
