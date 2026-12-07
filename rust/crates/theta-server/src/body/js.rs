//! The JavaScript string semantics the original leans on, where Rust's own
//! differ. Byte parity with a JS program is mostly these few rules:
//!
//! - `\s` and `String.prototype.trim` cover U+FEFF and not U+0085; Rust's
//!   `char::is_whitespace` is the other way round.
//! - `\w` and `\d` are ASCII.
//! - `.length`, `.slice` and regex quantifiers count UTF-16 code units, so a
//!   character outside the BMP counts twice.

/// JS `\s` (and the set `trim` strips): WhiteSpace plus LineTerminator.
pub(super) fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

pub(super) fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}
pub(super) fn trim_start(s: &str) -> &str {
    s.trim_start_matches(is_space)
}
pub(super) fn trim_end(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// `s.replace(/\s+/g, " ")`.
pub(super) fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_run = false;
    for c in s.chars() {
        if is_space(c) {
            if !in_run {
                out.push(' ');
            }
            in_run = true;
        } else {
            out.push(c);
            in_run = false;
        }
    }
    out
}

/// `s.split(/\s+/)`: unlike `split_whitespace`, a leading or trailing run
/// yields an empty first or last piece, and `""` yields `[""]`.
pub(super) fn split_spaces(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut iter = s.char_indices().peekable();
    while let Some((i, c)) = iter.next() {
        if is_space(c) {
            out.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            while let Some(&(j, d)) = iter.peek() {
                if !is_space(d) {
                    break;
                }
                end = j + d.len_utf8();
                iter.next();
            }
            start = end;
        }
    }
    out.push(&s[start..]);
    out
}

/// markdown-it's `isSpace`: a space or a tab.
pub(super) fn is_md_space(b: u8) -> bool {
    b == b'\t' || b == b' '
}

/// `&`, `<`, `>` as entities, and `"` too when `quotes`. markdown-it's
/// `escapeHtml` always escapes the quote; sanitize-html's does in attribute
/// values and not in text.
pub(super) fn escape_html(s: &str, quotes: bool, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if quotes => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// JS `\w`.
pub(super) fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// `s.length`.
pub(super) fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// The byte offset of UTF-16 offset `units` in `s`, or `None` when it is
/// past the end. An offset that falls inside a surrogate pair rounds up to
/// the end of that character (JS would cut the pair in half; a Rust string
/// cannot hold the halves).
pub(super) fn byte_offset_of_utf16(s: &str, units: usize) -> Option<usize> {
    let mut seen = 0;
    for (i, c) in s.char_indices() {
        if seen >= units {
            return Some(i);
        }
        seen += c.len_utf16();
    }
    (seen >= units).then_some(s.len())
}

/// The byte at `i`, or 0 past the end (`charCodeAt` gives `NaN` there, which
/// equals nothing; 0 cannot occur in a normalised source, so it serves).
pub(super) fn byte_at(s: &str, i: usize) -> u8 {
    s.as_bytes().get(i).copied().unwrap_or(0)
}

/// The character that starts at byte `i`.
pub(super) fn char_at(s: &str, i: usize) -> Option<char> {
    s.get(i..).and_then(|t| t.chars().next())
}

/// The character that ends at byte `i`.
pub(super) fn char_before(s: &str, i: usize) -> Option<char> {
    s.get(..i).and_then(|t| t.chars().next_back())
}

/// Is `c` in a table of inclusive, ascending code point ranges?
pub(super) fn in_ranges(table: &[(u32, u32)], c: char) -> bool {
    let cp = c as u32;
    table
        .binary_search_by(|&(lo, hi)| {
            if cp < lo {
                std::cmp::Ordering::Greater
            } else if cp > hi {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_is_javascripts_not_rusts() {
        assert_eq!(trim("\u{feff} a \u{2028}"), "a");
        assert_eq!(trim("\u{85}a\u{85}"), "\u{85}a\u{85}");
        assert_eq!(trim("\u{200b}"), "\u{200b}");
    }

    #[test]
    fn split_keeps_the_empty_ends() {
        assert_eq!(split_spaces(" a  b "), ["", "a", "b", ""]);
        assert_eq!(split_spaces(""), [""]);
        assert_eq!(split_spaces("a"), ["a"]);
    }

    #[test]
    fn utf16_offsets() {
        assert_eq!(utf16_len("a😀æ"), 4);
        assert_eq!(byte_offset_of_utf16("a😀æ", 3), Some(5));
        assert_eq!(byte_offset_of_utf16("a😀æ", 2), Some(5));
        assert_eq!(byte_offset_of_utf16("a😀æ", 4), Some(7));
        assert_eq!(byte_offset_of_utf16("a😀æ", 5), None);
    }
}
