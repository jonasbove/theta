//! The key ring and the token hash. Ported from `backend/src/crypto/keys.ts`,
//! `key-ring.ts` and `backend/src/auth/tokens.ts`.
//!
//! A bearer token is `<kid>.<secret>`. The database stores
//! `<kid>.hex(HMAC-SHA256(purpose_key("token-hash", kid), token))`, where the
//! purpose key is HKDF-SHA256 of the ring's master key with no salt and the
//! info string `theta:<purpose>:v1`. Fastify wrote the rows this crate reads,
//! so every byte of that has to match; `tests::golden_vectors` pins it against
//! values computed by the original.
//!
//! Every key in the ring VERIFIES; new values are made under the ACTIVE key
//! id (`THETA_ACTIVE_KEY_ID`, `k1` unless set). A cursor carries no key id,
//! so its key (`purposeKey("cursor", activeKeyId())` in
//! `backend/src/http/cursor.ts`) is the active one's only.

use base64::Engine;
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::HashMap;

pub struct KeyRing {
    /// kid -> the derived `token-hash` key.
    token_hash: HashMap<String, [u8; 32]>,
    /// The `cursor` key of the active key id.
    cursor: [u8; 32],
    /// The `media-url` key of the active key id, and that id.
    media_url: [u8; 32],
    /// kid -> the derived `email-preferences` key: every key in the ring
    /// verifies a mail's link, the active one signs.
    email_preferences: HashMap<String, [u8; 32]>,
    active: String,
    masters: Vec<[u8; 32]>,
}

/// What a signature is for (`Purpose` in `backend/src/crypto/keys.ts`): one
/// HKDF derivation of the master key per purpose, so a value signed for one
/// cannot verify as another. Only the purposes a ported route signs with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// The signature on a protected media URL (`media_url.rs`).
    MediaUrl,
    /// The link in a notification mail's footer (`email_preferences.rs`).
    EmailPreferences,
}

/// `THETA_ACTIVE_KEY_ID`'s default.
pub const DEFAULT_ACTIVE_KEY_ID: &str = "k1";

/// `KEY_ID_PATTERN`: `/^k[0-9]+$/`.
fn is_key_id(kid: &str) -> bool {
    kid.strip_prefix('k')
        .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

fn purpose_key(master: &[u8; 32], purpose: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    // INFALLIBLE: 32 bytes is a valid HKDF-SHA256 output length.
    #[allow(clippy::expect_used)]
    Hkdf::<Sha256>::new(None, master)
        .expand(format!("theta:{purpose}:v1").as_bytes(), &mut out)
        .expect("32 is a valid HKDF-SHA256 length");
    out
}

fn hmac_sha256(key: &[u8; 32], message: &[u8]) -> [u8; 32] {
    // INFALLIBLE: HMAC accepts a key of any length.
    #[allow(clippy::expect_used)]
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(message);
    mac.finalize().into_bytes().into()
}

impl KeyRing {
    /// `parseMasterKeys`: `kid:base64,kid:base64`, each key 32 bytes; and
    /// `active`, the key id new values are made under, which must be in it.
    pub fn parse(raw: &str, active: &str) -> Result<Self, String> {
        let mut masters: Vec<(&str, [u8; 32])> = Vec::new();
        for (index, entry) in raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .enumerate()
        {
            let (kid, b64) = entry.split_once(':').unwrap_or(("", entry));
            if !is_key_id(kid) {
                return Err(format!(
                    "THETA_MASTER_KEYS: entry {} is not \"kid:base64\" with kid like k1",
                    index + 1
                ));
            }
            if masters.iter().any(|(known, _)| *known == kid) {
                return Err(format!("THETA_MASTER_KEYS: {kid} appears twice"));
            }
            // Node's base64 decoder takes padded and unpadded input alike.
            let bytes = base64::engine::general_purpose::STANDARD_NO_PAD
                .decode(b64.trim_end_matches('='))
                .map_err(|_| format!("THETA_MASTER_KEYS: {kid} is not base64"))?;
            let master: [u8; 32] = bytes.try_into().map_err(|b: Vec<u8>| {
                format!(
                    "THETA_MASTER_KEYS: {kid} must be 32 bytes of base64 (got {})",
                    b.len()
                )
            })?;
            masters.push((kid, master));
        }
        if masters.is_empty() {
            return Err("THETA_MASTER_KEYS is empty".into());
        }
        Self::of(&masters, active)
    }

    /// The ring a fresh checkout boots on: `k1` = the published dev key.
    /// `active` is refused unless it is `k1`, as for any other ring.
    pub fn dev_under(master: &[u8; 32], active: &str) -> Result<Self, String> {
        Self::of(&[(DEFAULT_ACTIVE_KEY_ID, *master)], active)
    }

    /// The dev ring with its one key active.
    pub fn dev(master: &[u8; 32]) -> Self {
        Self {
            token_hash: HashMap::from([(
                DEFAULT_ACTIVE_KEY_ID.to_owned(),
                purpose_key(master, "token-hash"),
            )]),
            cursor: purpose_key(master, "cursor"),
            media_url: purpose_key(master, "media-url"),
            email_preferences: HashMap::from([(
                DEFAULT_ACTIVE_KEY_ID.to_owned(),
                purpose_key(master, "email-preferences"),
            )]),
            active: DEFAULT_ACTIVE_KEY_ID.to_owned(),
            masters: vec![*master],
        }
    }

    /// A ring is whole or it is not made: every purpose key is derived here.
    fn of(masters: &[(&str, [u8; 32])], active: &str) -> Result<Self, String> {
        let (_, active_master) = masters
            .iter()
            .find(|(kid, _)| *kid == active)
            .ok_or_else(|| format!("THETA_ACTIVE_KEY_ID={active} is not in THETA_MASTER_KEYS"))?;
        Ok(Self {
            token_hash: masters
                .iter()
                .map(|(kid, master)| ((*kid).to_owned(), purpose_key(master, "token-hash")))
                .collect(),
            cursor: purpose_key(active_master, "cursor"),
            media_url: purpose_key(active_master, "media-url"),
            email_preferences: masters
                .iter()
                .map(|(kid, master)| ((*kid).to_owned(), purpose_key(master, "email-preferences")))
                .collect(),
            active: active.to_owned(),
            masters: masters.iter().map(|(_, master)| *master).collect(),
        })
    }

    pub fn contains_key(&self, master: &[u8; 32]) -> bool {
        self.masters.contains(master)
    }

    /// The base64url HMAC-SHA256 of `message` under the `cursor` key of the
    /// active key id: what a cursor is fingerprinted and signed with
    /// (`paging.rs`, which keeps a prefix of it).
    pub(crate) fn cursor_mac(&self, message: &[u8]) -> String {
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hmac_sha256(&self.cursor, message))
    }

    /// The key `purpose` signs and verifies with under `kid`, if the ring has
    /// one. A media URL carries no key id: only the active key's is kept.
    fn key_for(&self, purpose: Purpose, kid: &str) -> Option<&[u8; 32]> {
        match purpose {
            Purpose::MediaUrl => (kid == self.active).then_some(&self.media_url),
            Purpose::EmailPreferences => self.email_preferences.get(kid),
        }
    }

    /// `signWithKeyId`: `<kid>.<base64url HMAC-SHA256>` under the ACTIVE
    /// key's derivation for `purpose`.
    pub fn sign_with_key_id(&self, purpose: Purpose, message: &str) -> String {
        // INFALLIBLE: `of` refuses a ring without its active key id, and
        // every purpose key is derived for the active one.
        #[allow(clippy::expect_used)]
        let key = self
            .key_for(purpose, &self.active)
            .expect("the active key id is in the ring");
        let signature = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(hmac_sha256(key, message.as_bytes()));
        format!("{}.{signature}", self.active)
    }

    /// `verifyWithKeyId`: whether `signed` is `<kid>.<base64url HMAC>` of
    /// `message` under `kid`'s key for `purpose`, for any key in the ring.
    /// An unknown or malformed key id is `false`, never an error: every
    /// caller answers a bad signature with a 404.
    ///
    /// The original compares the base64url TEXT. Here the text is decoded
    /// strictly (no padding, no stray bits: exactly one text per 32 bytes,
    /// the one the original writes) and the bytes are compared by `hmac`'s
    /// own constant-time check, which is the same answer.
    pub fn verify_with_key_id(&self, purpose: Purpose, message: &str, signed: &str) -> bool {
        // `splitKeyId`: the first dot, a key id before it.
        let Some((kid, rest)) = signed.split_once('.') else {
            return false;
        };
        if !is_key_id(kid) {
            return false;
        }
        let Some(key) = self.key_for(purpose, kid) else {
            return false;
        };
        let Ok(signature) = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(rest) else {
            return false;
        };
        // INFALLIBLE: HMAC accepts a key of any length.
        #[allow(clippy::expect_used)]
        let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes any key length");
        mac.update(message.as_bytes());
        mac.verify_slice(&signature).is_ok()
    }

    /// `hashToken`: what a `sessions.token_hash` lookup matches on, or `None`
    /// for a token no row can match (no key id, or one not in the ring).
    ///
    /// The original answers a random `unmatchable.<hex>` there and still runs
    /// the query. Skipping the query is the one deliberate difference: no row
    /// matches, so nothing is read or stamped, but the answer does come back
    /// one round trip sooner, which tells a caller only what the token's own
    /// first characters already say (whether its key id is in the ring).
    pub fn hash_token(&self, token: &str) -> Option<String> {
        let (kid, _) = token.split_once('.')?;
        if !is_key_id(kid) {
            return None;
        }
        let key = self.token_hash.get(kid)?;
        let digest = hmac_sha256(key, token.as_bytes());
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        Some(format!("{kid}.{hex}"))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn dev() -> KeyRing {
        KeyRing::dev(b"dev-insecure-master-key-00000000")
    }

    /// Computed by the original: `hashToken()` in backend/src/auth/tokens.ts
    /// under the dev ring (NODE_ENV=development, HOST=127.0.0.1).
    #[test]
    fn golden_vectors() {
        let cases = [
            (
                "k1.golden-vector-token-000000000000000000000000000",
                "k1.6e73a7b7cc6cb52852e30a60e2b0d9944930f8c9b3f52903e4bd6d442ce72be6",
            ),
            (
                "k1.",
                "k1.e7e29ded79b3c8b14d600a054f4ddd98d151b5931e632d25645ee19107201f12",
            ),
            (
                "k1.æøå-☃",
                "k1.ecb6617dc9521c47e8b32d7a836cbfd1127d62c53c041897b17d0e93d1439060",
            ),
        ];
        for (token, stored) in cases {
            assert_eq!(dev().hash_token(token).as_deref(), Some(stored), "{token}");
        }
    }

    #[test]
    fn a_token_without_a_ring_key_matches_nothing() {
        for token in [
            "", "abc", ".abc", "k9.abc", "K1.abc", "k.abc", "k1x.abc", "kid.abc",
        ] {
            assert_eq!(dev().hash_token(token), None, "{token:?}");
        }
    }

    #[test]
    fn parses_the_env_format() {
        let b64 =
            base64::engine::general_purpose::STANDARD.encode(b"dev-insecure-master-key-00000000");
        let both = format!(" k1:{b64} , k2:{b64}");
        assert!(KeyRing::parse(&both, "k1").is_ok());
        assert!(KeyRing::parse(&both, "k2").is_ok());
        assert!(
            KeyRing::parse(&both, "k3").is_err_and(|e| e.contains("THETA_ACTIVE_KEY_ID=k3")),
            "the active key id is not in the ring"
        );
        assert!(KeyRing::parse("", "k1").is_err());
        assert!(KeyRing::parse("x1:AAAA", "k1").is_err());
        assert!(KeyRing::parse("k1:AAAA", "k1").is_err(), "not 32 bytes");
        assert!(
            KeyRing::parse(&format!("k1:{b64},k1:{b64}"), "k1").is_err(),
            "twice"
        );
    }

    /// The cursor key is the ACTIVE key id's, whichever comes first in the
    /// ring. (What it signs is pinned against the original in
    /// `tests/paging.rs`.)
    #[test]
    fn the_cursor_key_is_the_active_key_ids() {
        let b64 = |key: &[u8; 32]| base64::engine::general_purpose::STANDARD.encode(key);
        let (one, two) = (
            b"dev-insecure-master-key-00000000",
            b"another-master-key-for-vectors-2",
        );
        let ring = format!("k1:{},k2:{}", b64(one), b64(two));
        let under = |active: &str| KeyRing::parse(&ring, active).unwrap().cursor_mac(b"x");
        assert_eq!(under("k1"), KeyRing::dev(one).cursor_mac(b"x"));
        assert_eq!(under("k2"), KeyRing::dev(two).cursor_mac(b"x"));
        assert_ne!(under("k1"), under("k2"));
        assert!(KeyRing::dev_under(one, "k1").is_ok());
        assert!(KeyRing::dev_under(one, "k2").is_err());
    }
}
