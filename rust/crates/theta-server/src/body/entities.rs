//! HTML character references, decoded the way the `entities` package does
//! (`EntityDecoder` in entities/lib/decode.js). markdown-it and htmlparser2
//! both decode through it, in three modes.

use super::tables::ENTITIES;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    /// A reference need not end in `;` where a legacy form exists (text).
    Legacy,
    /// Only references that end in `;`.
    Strict,
    /// Legacy, except that a reference without `;` followed by `=` or an
    /// alphanumeric is left alone (attribute values, per the HTML spec).
    Attribute,
}

fn lookup(name: &str) -> Option<&'static str> {
    ENTITIES
        .binary_search_by(|(n, _)| (*n).cmp(name))
        .ok()
        .map(|i| ENTITIES[i].1)
}

/// `replaceCodePoint`: the Windows-1252 remapping browsers apply to C1
/// numeric references, and U+FFFD for what is not a scalar value.
fn replace_code_point(cp: u64) -> char {
    const C1: [(u64, u32); 28] = [
        (0, 65533),
        (128, 8364),
        (130, 8218),
        (131, 402),
        (132, 8222),
        (133, 8230),
        (134, 8224),
        (135, 8225),
        (136, 710),
        (137, 8240),
        (138, 352),
        (139, 8249),
        (140, 338),
        (142, 381),
        (145, 8216),
        (146, 8217),
        (147, 8220),
        (148, 8221),
        (149, 8226),
        (150, 8211),
        (151, 8212),
        (152, 732),
        (153, 8482),
        (154, 353),
        (155, 8250),
        (156, 339),
        (158, 382),
        (159, 376),
    ];
    if let Some(&(_, to)) = C1.iter().find(|&&(from, _)| from == cp) {
        return char::from_u32(to).unwrap_or('\u{fffd}');
    }
    u32::try_from(cp)
        .ok()
        .and_then(char::from_u32)
        .unwrap_or('\u{fffd}')
}

/// Decode one reference. `after` is the text following the `&`. Returns the
/// decoded text and how many bytes of `after` it consumed, or `None` when
/// this `&` is not a reference in `mode`.
pub(super) fn decode_one(after: &str, mode: Mode) -> Option<(String, usize)> {
    let bytes = after.as_bytes();
    if bytes.first() == Some(&b'#') {
        let (radix, digits_from) = match bytes.get(1) {
            Some(b'x' | b'X') => (16, 2),
            _ => (10, 1),
        };
        let mut end = digits_from;
        let mut value: u64 = 0;
        while let Some(d) = bytes.get(end).and_then(|b| (*b as char).to_digit(radix)) {
            value = value
                .saturating_mul(u64::from(radix))
                .saturating_add(u64::from(d));
            end += 1;
        }
        if end == digits_from {
            return None;
        }
        if bytes.get(end) == Some(&b';') {
            end += 1;
        } else if mode == Mode::Strict {
            return None;
        }
        return Some((replace_code_point(value).to_string(), end));
    }

    // The longest name in the table that `after` starts with. Names are ASCII
    // alphanumerics with an optional final `;`.
    let run = bytes
        .iter()
        .take_while(|b| b.is_ascii_alphanumeric())
        .count();
    let limit = if bytes.get(run) == Some(&b';') {
        run + 1
    } else {
        run
    };
    let mut len = limit;
    while len > 0 {
        if let Some(value) = lookup(&after[..len]) {
            let terminated = bytes[len - 1] == b';';
            if terminated {
                return Some((value.to_string(), len));
            }
            return match mode {
                Mode::Strict => None,
                Mode::Legacy => Some((value.to_string(), len)),
                // The trie walk gives up at the first character that leads
                // nowhere. In an attribute the reference then only counts if
                // that character directly follows the name and could not be
                // part of one.
                Mode::Attribute => {
                    let walked = trie_walk_len(after, limit);
                    let next = bytes.get(walked);
                    let invalid_end = next.is_some_and(|b| *b == b'=' || b.is_ascii_alphanumeric());
                    (walked == len && !invalid_end).then(|| (value.to_string(), len))
                }
            };
        }
        len -= 1;
    }
    None
}

/// How far the decoder's trie walk gets into `after`: the longest prefix of
/// `after[..limit]` that is itself a prefix of some name.
fn trie_walk_len(after: &str, limit: usize) -> usize {
    let mut len = 0;
    while len < limit {
        let prefix = &after[..=len];
        let at = ENTITIES.partition_point(|(n, _)| *n < prefix);
        if !ENTITIES.get(at).is_some_and(|(n, _)| n.starts_with(prefix)) {
            break;
        }
        len += 1;
    }
    len
}

/// `decodeHTML` / `decodeHTMLStrict` / `decodeHTMLAttribute` over a whole string.
pub(super) fn decode(s: &str, mode: Mode) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        match decode_one(after, mode) {
            Some((text, used)) => {
                out.push_str(&text);
                rest = &after[used..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_modes() {
        assert_eq!(decode("&amp; &ampx; &amp", Mode::Legacy), "& &x; &");
        assert_eq!(decode("&amp; &ampx; &amp", Mode::Strict), "& &ampx; &amp");
        assert_eq!(
            decode("&amp=1 &ampx &amp; &amp", Mode::Attribute),
            "&amp=1 &ampx & &"
        );
        assert_eq!(
            decode("&#x41;&#65&#128;&#xD800;&#;", Mode::Legacy),
            "AA\u{20ac}\u{fffd}&#;"
        );
        assert_eq!(decode("&#65", Mode::Strict), "&#65");
        assert_eq!(
            decode("&notit; &notin;", Mode::Legacy),
            "\u{ac}it; \u{2209}"
        );
    }
}
