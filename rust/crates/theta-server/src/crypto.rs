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
    masters: Vec<[u8; 32]>,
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

impl KeyRing {
    /// `parseMasterKeys`: `kid:base64,kid:base64`, each key 32 bytes; and
    /// `active`, the key id new values are made under, which must be in it.
    pub fn parse(raw: &str, active: &str) -> Result<Self, String> {
        let mut ring = Self::empty();
        let mut active_master = None;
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
            if ring.token_hash.contains_key(kid) {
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
            ring.insert(kid, master);
            if kid == active {
                active_master = Some(master);
            }
        }
        if ring.token_hash.is_empty() {
            return Err("THETA_MASTER_KEYS is empty".into());
        }
        let Some(active_master) = active_master else {
            return Err(format!(
                "THETA_ACTIVE_KEY_ID={active} is not in THETA_MASTER_KEYS"
            ));
        };
        ring.cursor = purpose_key(&active_master, "cursor");
        Ok(ring)
    }

    fn empty() -> Self {
        Self {
            token_hash: HashMap::new(),
            cursor: [0; 32],
            masters: Vec::new(),
        }
    }

    /// The ring a fresh checkout boots on: `k1` = the published dev key.
    pub fn dev(master: &[u8; 32]) -> Self {
        let mut ring = Self::empty();
        ring.insert(DEFAULT_ACTIVE_KEY_ID, *master);
        ring.cursor = purpose_key(master, "cursor");
        ring
    }

    fn insert(&mut self, kid: &str, master: [u8; 32]) {
        self.token_hash
            .insert(kid.to_owned(), purpose_key(&master, "token-hash"));
        self.masters.push(master);
    }

    pub fn contains_key(&self, master: &[u8; 32]) -> bool {
        self.masters.contains(master)
    }

    /// What a cursor is signed and fingerprinted with (`paging.rs`).
    pub(crate) fn cursor_key(&self) -> &[u8; 32] {
        &self.cursor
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
        // INFALLIBLE: HMAC accepts a key of any length.
        #[allow(clippy::expect_used)]
        let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes any key length");
        mac.update(token.as_bytes());
        let digest = mac.finalize().into_bytes();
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
        let under = |active: &str| *KeyRing::parse(&ring, active).unwrap().cursor_key();
        assert_eq!(under("k1"), *KeyRing::dev(one).cursor_key());
        assert_eq!(under("k2"), *KeyRing::dev(two).cursor_key());
        assert_ne!(under("k1"), under("k2"));
    }
}
