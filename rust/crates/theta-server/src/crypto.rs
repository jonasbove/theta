//! The key ring and the token hash. Ported from `backend/src/crypto/keys.ts`,
//! `key-ring.ts` and `backend/src/auth/tokens.ts`.
//!
//! A bearer token is `<kid>.<secret>`. The database stores
//! `<kid>.hex(HMAC-SHA256(purpose_key("token-hash", kid), token))`, where the
//! purpose key is HKDF-SHA256 of the ring's master key with no salt and the
//! info string `theta:<purpose>:v1`. Fastify wrote the rows this crate reads,
//! so every byte of that has to match; `tests::golden_vectors` pins it against
//! values computed by the original.

use base64::Engine;
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::HashMap;

pub struct KeyRing {
    /// kid -> the derived `token-hash` key (the only purpose ported so far).
    token_hash: HashMap<String, [u8; 32]>,
    masters: Vec<[u8; 32]>,
}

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
    /// `parseMasterKeys`: `kid:base64,kid:base64`, each key 32 bytes.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let mut ring = Self {
            token_hash: HashMap::new(),
            masters: Vec::new(),
        };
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
        }
        if ring.token_hash.is_empty() {
            return Err("THETA_MASTER_KEYS is empty".into());
        }
        Ok(ring)
    }

    /// The ring a fresh checkout boots on: `k1` = the published dev key.
    pub fn dev(master: &[u8; 32]) -> Self {
        let mut ring = Self {
            token_hash: HashMap::new(),
            masters: Vec::new(),
        };
        ring.insert("k1", *master);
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
        let ring = KeyRing::parse(&format!(" k1:{b64} , k2:{b64}")).map_err(|e| e.to_string());
        assert!(ring.is_ok());
        assert!(KeyRing::parse("").is_err());
        assert!(KeyRing::parse("x1:AAAA").is_err());
        assert!(KeyRing::parse("k1:AAAA").is_err(), "not 32 bytes");
        assert!(
            KeyRing::parse(&format!("k1:{b64},k1:{b64}")).is_err(),
            "twice"
        );
    }
}
