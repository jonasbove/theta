//! Reading the request the way Fastify does. Ported from
//! `backend/src/auth/session.ts` (`bearerToken`, `carrierToken`) and the
//! `cookie` package `@fastify/cookie` parses with.

use axum::http::{HeaderMap, header};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str};

/// `encodeURIComponent`: what it leaves alone besides letters and digits.
pub(crate) const URI_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

/// `bearerToken`: `/^bearer[ \t]+(.+)$/i` over the trimmed header.
pub fn bearer_token(headers: &HeaderMap) -> Option<String> {
    let header = headers.get(header::AUTHORIZATION)?.to_str().ok()?.trim();
    let scheme = header.get(..6)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let rest = &header[6..];
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let token = rest.trim();
    (!token.is_empty()).then(|| token.to_owned())
}

/// One cookie by name. The FIRST pair with that name wins, and the value is
/// percent-decoded (left as written when it does not decode), as
/// `parseCookie` of `cookie` 2.0.2 does. A quoted value KEEPS its quotes:
/// that version no longer strips them, which the original's own answer to
/// `theta_locale="kl"` shows (`tests/problem_catalogue.rs`). A header with
/// bytes outside ASCII is skipped here; the front door sends such a request
/// to the original.
pub fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for header in headers.get_all(header::COOKIE) {
        let Ok(raw) = header.to_str() else { continue };
        for pair in raw.split(';') {
            let Some((key, value)) = pair.split_once('=') else {
                continue;
            };
            if key.trim_matches([' ', '\t']) != name {
                continue;
            }
            // `valueSlice`: spaces and tabs, nothing else.
            let value = value.trim_matches([' ', '\t']);
            // `decodeURIComponent` in a try/catch: one bad escape, or bytes
            // that are not UTF-8, and the value is kept exactly as written.
            let escapes_ok = value.split('%').skip(1).all(|rest| {
                rest.len() >= 2 && rest.as_bytes()[..2].iter().all(u8::is_ascii_hexdigit)
            });
            return Some(match percent_decode_str(value).decode_utf8() {
                Ok(decoded) if escapes_ok => decoded.into_owned(),
                _ => value.to_owned(),
            });
        }
    }
    None
}

pub fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (k, v) in pairs {
            map.append(*k, HeaderValue::from_static(v));
        }
        map
    }

    #[test]
    fn bearer_forms() {
        let get = |v: &'static str| bearer_token(&headers(&[("authorization", v)]));
        assert_eq!(get("Bearer abc").as_deref(), Some("abc"));
        assert_eq!(get("bearer\t abc  ").as_deref(), Some("abc"));
        assert_eq!(get("  BEARER abc").as_deref(), Some("abc"));
        assert_eq!(get("Bearer a b").as_deref(), Some("a b"));
        assert_eq!(get("Bearer"), None);
        assert_eq!(get("Bearer   "), None);
        assert_eq!(get("Bearerabc"), None);
        assert_eq!(get("Basic abc"), None);
        assert_eq!(bearer_token(&HeaderMap::new()), None);
    }

    #[test]
    fn cookie_forms() {
        let get = |v: &'static str| cookie(&headers(&[("cookie", v)]), "_t");
        assert_eq!(get("_t=k1.abc").as_deref(), Some("k1.abc"));
        assert_eq!(get("a=1; _t=k1.abc; b=2").as_deref(), Some("k1.abc"));
        assert_eq!(get("_t=first; _t=second").as_deref(), Some("first"));
        assert_eq!(get("_t=\"quoted\"").as_deref(), Some("\"quoted\""));
        assert_eq!(get(" _t\t= \tk1.abc\t ").as_deref(), Some("k1.abc"));
        assert_eq!(get("_t=a%2Eb").as_deref(), Some("a.b"));
        assert_eq!(get("_t=bad%ZZ").as_deref(), Some("bad%ZZ"));
        assert_eq!(
            get("_t=a%2Eb%ZZ").as_deref(),
            Some("a%2Eb%ZZ"),
            "one bad escape keeps it all"
        );
        assert_eq!(get("_t=a%FFb").as_deref(), Some("a%FFb"), "not UTF-8");
        assert_eq!(get("x_t=1"), None);
        assert_eq!(get("_t"), None);
    }
}
