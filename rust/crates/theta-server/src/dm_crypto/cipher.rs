//! One DM field, sealed. Pure, no I/O. Ported from
//! `backend/src/crypto/dm/cipher.ts`.
//!
//!   dm1.<base64url(nonce ‖ ciphertext ‖ tag)>
//!
//! AES-256-GCM with a random 96-bit nonce per seal, so the same words sealed
//! twice are two different values. The associated data names the row, the
//! field and the conversation and is authenticated with the text: a value
//! copied into another row, field or conversation fails to open instead of
//! being shown in the wrong place.
//!
//! `dm1.` is the format's version. The tag is compared by the `aes-gcm`
//! crate, in constant time; the original has no comparison of its own here
//! (OpenSSL does it), so there is none to port.

use super::{DataKey, OpenError};
use aes_gcm::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

pub const FIELD_PREFIX: &str = "dm1.";
pub(super) const NONCE_BYTES: usize = 12;
pub(super) const TAG_BYTES: usize = 16;
/// Unpadded base64url characters that decode to at least a nonce and a tag.
const MIN_SEALED_CHARS: usize = ((NONCE_BYTES + TAG_BYTES) * 4).div_ceil(3);

/// STRUCTURAL, NOT A PREFIX TEST: `dm1.` followed by unpadded base64url long
/// enough to hold a nonce and a tag, which is the only shape `seal` writes.
/// A member's own words that merely start with `dm1.` fail it.
pub fn is_sealed(value: &str) -> bool {
    let Some(body) = value.strip_prefix(FIELD_PREFIX) else {
        return false;
    };
    // A length of 4n+1 is never valid base64. `len()` counts bytes where the
    // original counts UTF-16 units; the alphabet test makes them the same.
    body.len() >= MIN_SEALED_CHARS
        && body.len() % 4 != 1
        && body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `nonce ‖ ciphertext ‖ tag` under AES-256-GCM, which is the layout both
/// the DM field and the locally wrapped data key use.
pub(super) fn encrypt(key: &[u8; 32], aad: &[u8], plain: &[u8]) -> Vec<u8> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    // INFALLIBLE: AES-GCM encryption only fails past 64 GiB of plaintext,
    // and a request body is capped far below that.
    #[allow(clippy::expect_used)]
    let sealed = cipher
        .encrypt(&nonce, Payload { msg: plain, aad })
        .expect("AES-256-GCM encrypts anything a request can carry");
    let mut out = Vec::with_capacity(NONCE_BYTES + sealed.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    out
}

/// The reverse of `encrypt`. `None` for anything that does not authenticate.
pub(super) fn decrypt(key: &[u8; 32], aad: &[u8], raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() < NONCE_BYTES + TAG_BYTES {
        return None;
    }
    let (nonce, sealed) = raw.split_at(NONCE_BYTES);
    Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key))
        .decrypt(Nonce::from_slice(nonce), Payload { msg: sealed, aad })
        .ok()
}

pub(super) fn seal(key: &DataKey, aad: &str, text: &str) -> String {
    let raw = encrypt(key.bytes(), aad.as_bytes(), text.as_bytes());
    format!("{FIELD_PREFIX}{}", URL_SAFE_NO_PAD.encode(raw))
}

pub(super) fn open(key: &DataKey, aad: &str, value: &str) -> Result<String, OpenError> {
    if !is_sealed(value) {
        return Err(OpenError::Format);
    }
    let raw = node_base64(&value[FIELD_PREFIX.len()..]);
    if raw.len() < NONCE_BYTES + TAG_BYTES {
        return Err(OpenError::Format);
    }
    let plain = decrypt(key.bytes(), aad.as_bytes(), &raw).ok_or(OpenError::Auth)?;
    // `.toString("utf8")`: bytes that are not UTF-8 become U+FFFD, they do
    // not fail. Only a holder of the key could have sealed such a value.
    Ok(String::from_utf8_lossy(&plain).into_owned())
}

/// `Buffer.from(text, "base64")` and `Buffer.from(text, "base64url")`, which
/// are one decoder in Node: both alphabets are accepted, a character outside
/// them is skipped, `=` ends the input, and bits left over at the end are
/// dropped. The `base64` crate is stricter on every one of those, and a
/// stored value or a configured key that Node reads must read the same here.
pub(super) fn node_base64(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u8);
    for byte in text.bytes() {
        let sextet = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            _ => continue,
        };
        acc = (acc << 6) | u32::from(sextet);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            // The mask keeps one byte, so the cast cannot truncate anything else.
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const AAD: &str = "messages:4711:body_raw:c=12";

    fn key() -> DataKey {
        DataKey::from_bytes([7; 32])
    }

    /// Computed by `node:crypto` the way cipher.ts calls it, with the nonce
    /// fixed to 00..0b: key 32 × 0x07, the AAD above.
    const ORIGINAL_SEALED: &str =
        "dm1.AAECAwQFBgcICQoLWu0q1X_KfzsQwCYkhnicZUqslmyY9lfykA37eQtpGeePJ_u5FcgKmhMrHyl3";
    const ORIGINAL_SEALED_EMPTY: &str = "dm1.AAECAwQFBgcICQoLB32Qhg6u0BnT6ZUAS4YR0Q";

    #[test]
    fn opens_what_the_original_sealed() {
        assert_eq!(
            open(&key(), AAD, ORIGINAL_SEALED).unwrap(),
            "Blåbærgrød 🫐 — ÆØÅ"
        );
        assert_eq!(open(&key(), AAD, ORIGINAL_SEALED_EMPTY).unwrap(), "");
    }

    #[test]
    fn round_trips_text_including_the_empty_string_and_non_ascii() {
        let long = "x".repeat(10_000);
        for text in ["", "Hej Bo", "Blåbærgrød 🫐 — ÆØÅ", long.as_str()] {
            assert_eq!(open(&key(), AAD, &seal(&key(), AAD, text)).unwrap(), text);
        }
    }

    #[test]
    fn writes_the_prefix_then_base64url_of_nonce_ciphertext_and_tag() {
        let sealed = seal(&key(), AAD, "abc");
        let body = sealed.strip_prefix(FIELD_PREFIX).unwrap();
        // 12-byte nonce + 3 bytes of ciphertext + 16-byte tag.
        assert_eq!(URL_SAFE_NO_PAD.decode(body).unwrap().len(), 31);
        assert!(is_sealed(&sealed));
        assert!(!is_sealed("abc"));
        assert!(!is_sealed(""));
    }

    #[test]
    fn tells_a_sealed_value_from_plain_words_by_its_shape_not_the_prefix_alone() {
        let sealed = seal(&key(), AAD, "");
        assert!(is_sealed(&sealed), "the shortest a seal can be");
        assert_eq!(sealed.len() - FIELD_PREFIX.len(), 38);
        let short = format!("dm1.{}", "A".repeat(37));
        for plain in [
            "dm1.",
            "dm1.x",
            "dm1.foo",
            "dm1.AAAA",
            "dm1. hej med dig",
            short.as_str(),
        ] {
            assert!(!is_sealed(plain), "{plain}");
        }
        // Not base64url, or a length no base64 has (41 characters: 4n+1).
        assert!(!is_sealed(&format!("{sealed}!")));
        assert!(!is_sealed(&format!("{sealed}AAA")));
        assert!(!is_sealed(&format!("{sealed}æ")));
    }

    #[test]
    fn the_same_text_seals_to_a_different_value_each_time() {
        assert_ne!(
            seal(&key(), AAD, "samme tekst"),
            seal(&key(), AAD, "samme tekst")
        );
    }

    #[test]
    fn refuses_the_wrong_associated_data() {
        let sealed = seal(&key(), AAD, "hemmelig");
        for aad in [
            "messages:4712:body_raw:c=12",
            "messages:4711:body_html:c=12",
            "messages:4711:body_raw:c=13",
        ] {
            assert_eq!(open(&key(), aad, &sealed), Err(OpenError::Auth), "{aad}");
            assert_eq!(
                open(&key(), aad, ORIGINAL_SEALED),
                Err(OpenError::Auth),
                "{aad}"
            );
        }
    }

    #[test]
    fn refuses_a_tampered_byte_in_the_nonce_the_ciphertext_or_the_tag() {
        let sealed = seal(&key(), AAD, "hemmelig");
        let raw = URL_SAFE_NO_PAD.decode(&sealed[4..]).unwrap();
        for at in [0, 12, raw.len() - 1] {
            let mut bad = raw.clone();
            bad[at] ^= 0x01;
            let value = format!("dm1.{}", URL_SAFE_NO_PAD.encode(bad));
            assert_eq!(open(&key(), AAD, &value), Err(OpenError::Auth), "byte {at}");
        }
    }

    #[test]
    fn refuses_the_wrong_key() {
        let other = DataKey::from_bytes([8; 32]);
        assert_eq!(
            open(&other, AAD, &seal(&key(), AAD, "hemmelig")),
            Err(OpenError::Auth)
        );
    }

    #[test]
    fn refuses_what_is_not_a_sealed_value_and_never_echoes_it() {
        for value in ["hemmelig", "dm1.", "dm1.AAAA"] {
            let err = open(&key(), AAD, value).unwrap_err();
            assert_eq!(err, OpenError::Format);
            assert!(!format!("{err} {err:?}").contains("hemmelig"));
        }
    }

    /// Each expected value is what Node 26 printed for
    /// `Buffer.from(text, "base64url").toString("hex")`.
    #[test]
    fn decodes_base64_as_leniently_as_node() {
        for (text, hex) in [
            ("AAEC", "000102"),
            ("AAEC\nAw", "00010203"),
            ("AAE=C", "0001"),
            ("AA+/", "000fbf"),
            ("AA-_", "000fbf"),
            ("AAF", "0001"),
            ("AAH", "0001"),
            ("A", ""),
            ("AA$$EC", "000102"),
            ("AA=EC", "00"),
            ("AAEC====", "000102"),
        ] {
            let got: String = node_base64(text)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(got, hex, "{text:?}");
        }
    }
}
