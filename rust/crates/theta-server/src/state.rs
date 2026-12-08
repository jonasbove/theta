//! `?ifChanged=` state tokens: how a pollable read says "nothing you render
//! has changed". Ported from `backend/src/http/state.ts`, which argues the
//! design at length; this is what it does.
//!
//! A token is `st_<16 hex>`, the hash of what the read renders, optionally
//! followed by `.<exp>-<nonce>`: the instant the media URLs in THAT payload
//! stop working. A client sends back the token it holds; the read answers
//! `unchanged` while the content half is the fresh one and the deadline, less
//! a lead that differs per token, has not come.
//!
//! PORTED: the kind of token `GET /me` uses, the hash of the serialized
//! document ([`of_payload`]), and the conditional itself ([`hit`]), for any
//! token a client can send.
//!
//! NOT PORTED, and refused rather than guessed ([`published`] is an `Err`,
//! so the original answers):
//!   - a document that carries a SIGNED media URL. Its deadline is the URL's
//!     `exp` if the signature verifies (`verifyMediaSignature`, the
//!     `media-url` key). `Me` has no such field, but a name is the person's
//!     own text and can quote one.
//!   - the fingerprint kind of token (`stateOfParts`) and the deadline a bare
//!     media address gets on such a read. They come with the first read that
//!     uses them (the feed, a thread).
//!
//! Held to the original by `tests/account_vectors.rs`.

use crate::Error;
use fancy_regex::{Captures, Regex};
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

/// `MEDIA_URL_PATTERN` in `backend/src/modules/media/sign-url.ts`: a media
/// URL inside serialized JSON, with its credential if it has one. JavaScript's
/// `\d` is ASCII, hence `[0-9]`.
static MEDIA_URL: LazyLock<Regex> = LazyLock::new(|| {
    // INFALLIBLE: a constant pattern, exercised by every test of this module.
    #[allow(clippy::expect_used)]
    Regex::new(
        r"/api/v1/media/([0-9]+)/([A-Za-z0-9_-]+)(?:\?exp=([0-9]{1,15})&sig=([A-Za-z0-9_.-]+))?",
    )
    .expect("the media URL pattern compiles")
});

/// `stateOfPayload`: the token of a document, given as the JSON text the
/// response carries it as (`JSON.stringify(value ?? null)`). The credential
/// of a signed media URL is redacted first (`canonicalJson`), so re-minting a
/// signature does not move the token; the address stays in the hash.
pub fn of_payload(json: &str) -> String {
    let canonical = MEDIA_URL.replace_all(json, |found: &Captures<'_>| {
        match (found.get(3), found.get(1), found.get(2)) {
            (Some(_), Some(id), Some(variant)) => {
                format!("/api/v1/media/{}/{}?signed", id.as_str(), variant.as_str())
            }
            _ => found
                .get(0)
                .map(|all| all.as_str().to_owned())
                .unwrap_or_default(),
        }
    });
    let digest = Sha256::digest(canonical.as_bytes());
    let hex: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    format!("st_{hex}")
}

/// `stateWithMedia(state, document, {hashesTheDocument: true})`: the token
/// to publish with a document whose state is [`of_payload`] of itself. Such a
/// read takes no deadline from a bare media address (a revoked tier changes
/// the address, which moves the hash), so the token is the state unless the
/// document carries a signed URL, which this port does not verify.
pub fn published(state: String, json: &str) -> Result<String, Error> {
    for found in MEDIA_URL.captures_iter(json) {
        let found = found.map_err(|_| Error::Unported("a media URL the pattern cannot scan"))?;
        if found.get(3).is_some() {
            return Err(Error::Unported(
                "a signed media URL in a polled document: its deadline needs the media-url signature verified",
            ));
        }
    }
    Ok(state)
}

/// `stateHit`: may this conditional read answer `unchanged`?
///
/// `sent` is the client's `?ifChanged=`, `content` the freshly computed
/// state without a deadline, `now_ms` the clock and `window_seconds`
/// `MEDIA_SIGNED_WINDOW_SECONDS`. On a hit the answer echoes `sent`, not
/// `content`: the deadline is the client's payload's.
///
/// `Err` for the one input this does not decide: a deadline written as
/// JavaScript's `Number()` reads it and plain digits do not (`1e15`, `0x1F`,
/// padded with spaces) on a token whose content half is the fresh one.
pub fn hit(
    sent: Option<&str>,
    content: &str,
    now_ms: i64,
    window_seconds: u64,
) -> Result<bool, Error> {
    let Some(sent) = sent else {
        return Ok(false);
    };
    let (sent_content, deadline) = split(sent, content)?;
    if sent_content != content {
        return Ok(false);
    }
    Ok(match deadline {
        None => true,
        Some(exp) => now_ms.div_euclid(1000) < exp - refresh_lead(sent, window_seconds),
    })
}

/// `splitState`: a token's content half and its deadline, if it has one.
fn split<'a>(token: &'a str, fresh: &str) -> Result<(&'a str, Option<i64>), Error> {
    let Some(at) = token.rfind('.') else {
        return Ok((token, None));
    };
    let suffix = &token[at + 1..];
    let written = suffix.split_once('-').map_or(suffix, |(exp, _nonce)| exp);
    if !written.is_empty() && written.bytes().all(|b| b.is_ascii_digit()) {
        // `Number.isSafeInteger(exp) && exp > 0`; more digits than an i64
        // holds is not a safe integer either.
        let exp = written
            .parse::<i64>()
            .ok()
            .filter(|exp| (1..=crate::groups::MAX_SAFE_INTEGER).contains(exp));
        return Ok(match exp {
            Some(exp) => (&token[..at], Some(exp)),
            None => (token, None),
        });
    }
    // Not digits. Empty is 0 to `Number()` and most text is NaN: no deadline,
    // and the whole token is the content, which has a `.` and so is never the
    // fresh state. But `Number()` reads more spellings than digits; where
    // that could turn a miss into a hit, the original decides.
    if !written.is_empty() && &token[..at] == fresh {
        return Err(Error::Unported(
            "a state token whose deadline is not written in digits",
        ));
    }
    Ok((token, None))
}

/// `refreshLead`: how many seconds before its payload's deadline a token
/// gives up, a stable function of the whole token so that clients do not all
/// re-read in the same second.
fn refresh_lead(token: &str, window_seconds: u64) -> i64 {
    let window = i64::try_from(window_seconds).unwrap_or(i64::MAX);
    let max = (window - 1).max(0);
    let min = max.min((window / 8).max(1));
    let span = max - min + 1;
    let digest = Sha256::digest(token.as_bytes());
    let h = i64::from(u32::from_be_bytes([
        digest[0], digest[1], digest[2], digest[3],
    ]));
    min + h % span
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// The anonymous `/me`: the recording's `r073-me-anon`.
    #[test]
    fn the_state_of_nothing() {
        assert_eq!(of_payload("null"), "st_74234e98afe7498f");
    }

    #[test]
    fn a_signature_is_not_in_the_hash_and_the_address_is() {
        let doc = |url: &str| format!(r#"{{"cover":"{url}"}}"#);
        let signed = of_payload(&doc("/api/v1/media/7/thumb?exp=1796675000&sig=k1.abc"));
        assert_eq!(
            signed,
            of_payload(&doc("/api/v1/media/7/thumb?exp=1796678600&sig=k1.xyz")),
            "re-minted"
        );
        assert_ne!(signed, of_payload(&doc("/api/v1/media/7/thumb")), "public");
        assert_ne!(
            signed,
            of_payload(&doc("/api/v1/media/8/thumb?exp=1796675000&sig=k1.abc"))
        );
    }

    #[test]
    fn a_document_with_a_signed_url_is_the_originals_to_publish() {
        let state = || "st_0000000000000000".to_owned();
        assert_eq!(
            published(state(), r#"{"a":"/api/v1/media/7/s48"}"#).unwrap(),
            state()
        );
        assert!(published(state(), r#"{"a":"/api/v1/media/7/full?exp=1&sig=x"}"#).is_err());
    }

    #[test]
    fn a_deadline_number_would_read_differently_is_not_decided_here() {
        let fresh = "st_2902ce36d8d68852";
        let hit = |sent: &str| hit(Some(sent), fresh, 1_796_671_200_000, 3600);
        assert!(hit(&format!("{fresh}.1e15-a")).is_err());
        assert!(hit(&format!("{fresh}. 1796677200-a")).is_err());
        // On another content it is a miss whatever the number says.
        assert!(!hit("st_0000000000000000.1e15-a").unwrap());
        assert!(!hit(&format!("{fresh}.-a")).unwrap());
    }
}
