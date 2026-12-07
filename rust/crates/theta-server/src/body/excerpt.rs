//! Plain text from a body. Ported from
//! `backend/src/modules/content/excerpt.ts`.
//!
//! Two sources, on purpose. A post's `excerpt` and a search snippet come
//! from `body_html` (`excerpt_from_html`). A notification's excerpt comes
//! from the RAW text (`excerpt`), because excerpting cooked HTML would mean
//! unpicking mention anchors again.
//!
//! Every length here is in UTF-16 code units, as the original's are, and no
//! cut leaves half a surrogate pair or half a mention behind.

use super::js;
use super::mention_text::mention_tokens;

const EXCERPT_LIMIT: usize = 300;

/// The excerpt length every notification uses.
pub const NOTIFICATION_EXCERPT_LENGTH: usize = 100;

/// Replace every `<…>` tag `matcher` accepts. `matcher` is given the text
/// from a `<` on and returns how many bytes the tag is.
fn replace_tags(s: &str, replacement: &str, matcher: impl Fn(&str) -> Option<usize>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        match matcher(&rest[lt..]) {
            Some(len) => {
                out.push_str(replacement);
                rest = &rest[lt + len..];
            }
            None => {
                out.push('<');
                rest = &rest[lt + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `s.replace(/<[^>]*>/g, "")`.
fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(lt) = rest.find('<') {
        // With no `>` ahead, no later `<` starts a tag either.
        let Some(len) = rest[lt..].find('>') else {
            break;
        };
        out.push_str(&rest[..lt]);
        rest = &rest[lt + len + 1..];
    }
    out.push_str(rest);
    out
}

/// `</name>` for one of `names` (ASCII case-insensitive), exactly.
fn closing_tag(tag: &str, names: &[&str]) -> Option<usize> {
    // The longest name is "blockquote": the `>` is near or it is not there.
    let end = tag.as_bytes().iter().take(14).position(|b| *b == b'>')?;
    let name = tag.get(2..end)?;
    (tag.as_bytes().get(1) == Some(&b'/') && names.iter().any(|n| n.eq_ignore_ascii_case(name)))
        .then_some(end + 1)
}

/// `/<br\s*\/?>/i`
fn br_tag(tag: &str) -> Option<usize> {
    if !tag.get(..3)?.eq_ignore_ascii_case("<br") {
        return None;
    }
    let rest = &tag[3..];
    let spaces = rest.len() - js::trim_start(rest).len();
    let mut at = 3 + spaces;
    if tag.as_bytes().get(at) == Some(&b'/') {
        at += 1;
    }
    (tag.as_bytes().get(at) == Some(&b'>')).then_some(at + 1)
}

const HEADINGS_AND_BLOCKS: &[&str] = &[
    "p",
    "div",
    "li",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "tr",
];

/// `plainTextFromHtml`: `body_html` as one line of plain text. Every tag
/// gone, the common entities decoded, whitespace collapsed.
pub fn plain_text_from_html(html: &str) -> String {
    // A block boundary is a word boundary: without this, "<p>a</p><p>b</p>"
    // excerpts as "ab".
    let s = replace_tags(html, " ", |t| closing_tag(t, HEADINGS_AND_BLOCKS));
    let s = replace_tags(&s, " ", br_tag);
    let s = strip_tags(&s);
    // /&(?:amp|lt|gt|quot|#39|nbsp);/g, in ONE pass: `&amp;lt;` is `&lt;`.
    let mut out = String::with_capacity(s.len());
    let mut rest = s.as_str();
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let tail = &rest[amp..];
        let decoded = [
            ("&amp;", "&"),
            ("&lt;", "<"),
            ("&gt;", ">"),
            ("&quot;", "\""),
            ("&#39;", "'"),
            ("&nbsp;", " "),
        ]
        .iter()
        .find(|(entity, _)| tail.starts_with(entity));
        match decoded {
            Some((entity, ch)) => {
                out.push_str(ch);
                rest = &tail[entity.len()..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    js::trim(&js::collapse_spaces(&out)).to_string()
}

/// `text.slice(0, end)` in UTF-16 units, where `end` does not split a pair.
fn slice_utf16(units: &[u16], end: usize) -> String {
    String::from_utf16_lossy(&units[..end.min(units.len())])
}

/// `wholeEnd`: a cut never falls between the two halves of a surrogate
/// pair. The half left over is not text, and Postgres refuses it in a json
/// column.
fn whole_end(units: &[u16], end: usize) -> usize {
    match end.checked_sub(1).and_then(|i| units.get(i)) {
        Some(before) if (0xd800..=0xdbff).contains(before) => end - 1,
        _ => end,
    }
}

fn cut(units: &[u16], end: usize) -> String {
    format!("{}…", js::trim_end(&slice_utf16(units, end)))
}

/// `excerptFromHtml`: the short plain-text `excerpt` the contract carries
/// (300 units, then an ellipsis); `None` for a body with no text.
pub fn excerpt_from_html(html: &str) -> Option<String> {
    if html.is_empty() {
        return None;
    }
    let text = plain_text_from_html(html);
    if text.is_empty() {
        return None;
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= EXCERPT_LIMIT {
        return Some(text);
    }
    Some(cut(&units, whole_end(&units, EXCERPT_LIMIT)))
}

/// The next `needle` at or after `from`, remembered between calls so a text
/// full of openers and short of closers is still read in one pass.
struct Ahead {
    needle: char,
    /// `Some(None)`: looked, and there is none from here on.
    at: Option<Option<usize>>,
}

impl Ahead {
    fn new(needle: char) -> Self {
        Self { needle, at: None }
    }

    fn next(&mut self, s: &str, from: usize) -> Option<usize> {
        match self.at {
            Some(None) => None,
            Some(Some(at)) if at >= from => Some(at),
            _ => {
                let found = s
                    .get(from..)
                    .and_then(|t| t.find(self.needle))
                    .map(|i| from + i);
                self.at = Some(found);
                found
            }
        }
    }
}

/// Remove `open … ]( … )`, keeping the label when `keep_label`:
/// `/!\[[^\]]*\]\([^)]*\)/g` and `/\[([^\]]*)\]\([^)]*\)/g`.
fn strip_links(s: &str, open: &str, keep_label: bool) -> String {
    let mut out = String::with_capacity(s.len());
    let mut copied = 0;
    let mut from = 0;
    let mut close = Ahead::new(']');
    let mut paren = Ahead::new(')');
    while let Some(at) = s.get(from..).and_then(|t| t.find(open)).map(|i| from + i) {
        let label_from = at + open.len();
        // With no `]` ahead, no later opener is a link either.
        let Some(label_to) = close.next(s, label_from) else {
            break;
        };
        if s.as_bytes().get(label_to + 1) != Some(&b'(') {
            // Not a link here: look from the next character on.
            from = at + 1;
            continue;
        }
        let Some(end) = paren.next(s, label_to + 2) else {
            break;
        };
        out.push_str(&s[copied..at]);
        if keep_label {
            out.push_str(&s[label_from..label_to]);
        }
        copied = end + 1;
        from = end + 1;
    }
    out.push_str(&s[copied..]);
    out
}

/// `flatten`: the raw markdown as one line of words.
fn flatten(raw: &str) -> String {
    let s = strip_links(raw, "![", false); // images
    let s = strip_links(&s, "[", true); // links -> their text
    let s: String = s
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`' | '>' | '#'))
        .collect();
    js::trim(&js::collapse_spaces(&s)).to_string()
}

/// `mentionSafeEnd`: NEVER CUT INSIDE A MENTION. The bell, the push and the
/// mail turn `@[42]` into a name AFTER the cut, and half a token matches
/// nothing. A mention the cut lands inside is dropped whole, the cut moving
/// back to before its `@`; one that starts the text is kept whole instead,
/// a few characters over, rather than leaving an excerpt of only the
/// ellipsis.
fn mention_safe_end(flat: &str, end: usize) -> usize {
    for token in mention_tokens(flat, false) {
        let start = js::utf16_len(&flat[..token.start]);
        if start >= end {
            break;
        }
        let stop = start + js::utf16_len(&flat[token.start..token.end]);
        if stop > end {
            return if start > 0 { start } else { stop };
        }
    }
    end
}

/// `excerpt`: plain text from the RAW markdown, at most `length` UTF-16
/// units, ellipsis included. What a notification, a push and a digest row
/// show.
pub fn excerpt(raw: &str, length: usize) -> String {
    let flat = flatten(raw);
    let units: Vec<u16> = flat.encode_utf16().collect();
    if units.len() <= length {
        return flat;
    }
    let end = mention_safe_end(&flat, length.saturating_sub(1));
    cut(&units, whole_end(&units, end))
}

/// `excerptCutAnywhere`: `excerpt` as it cut before OSO-1140, anywhere,
/// including inside a mention. Only for matching rows written back then
/// against a recomputed excerpt; nothing new is written with it. Where the
/// original's cut leaves half a surrogate pair, this leaves U+FFFD (a Rust
/// string cannot hold the half, and Postgres never stored one).
pub fn excerpt_cut_anywhere(raw: &str, length: usize) -> String {
    let flat = flatten(raw);
    let units: Vec<u16> = flat.encode_utf16().collect();
    if units.len() <= length {
        return flat;
    }
    cut(&units, length.saturating_sub(1))
}

/// `/<img\b[^>]*?\balt="([^"]*)"[^>]*>/i`: an image tag with an `alt`, and
/// the range of the alt text within it.
fn img_with_alt(tag: &str) -> Option<(usize, std::ops::Range<usize>)> {
    let bytes = tag.as_bytes();
    if !tag.get(..4)?.eq_ignore_ascii_case("<img")
        || bytes.get(4).is_some_and(|b| js::is_word_byte(*b))
    {
        return None;
    }
    // The lazy `[^>]*?` cannot cross a `>`.
    let limit = tag.find('>')?;
    let mut from = 4;
    while from <= limit {
        // The match has to begin before the `>`: look no further than that.
        let window = &tag.as_bytes()[from..(limit + 5).min(tag.len())];
        let hit = from + find_ascii_ci(window, b"alt=\"")?;
        if hit > limit {
            return None;
        }
        // `\b` before `alt`: the character before it is not a word character.
        if !js::is_word_byte(bytes[hit - 1]) {
            let value_from = hit + 5;
            let value_to = value_from + tag[value_from..].find('"')?;
            let end = value_to + 1 + tag[value_to + 1..].find('>')?;
            return Some((end + 1, value_from..value_to));
        }
        from = hit + 1;
    }
    None
}

fn find_ascii_ci(h: &[u8], n: &[u8]) -> Option<usize> {
    (0..=h.len().checked_sub(n.len())?).find(|&i| h[i..i + n.len()].eq_ignore_ascii_case(n))
}

/// `/&(#\d+|#x[0-9a-f]+|[a-z]+\d*);/gi` with `decodeEntity`.
fn decode_entities_loosely(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let tail = &rest[amp + 1..];
        let bytes = tail.as_bytes();
        let count = |from: usize, pred: fn(&u8) -> bool| {
            bytes[from.min(bytes.len())..]
                .iter()
                .take_while(|b| pred(b))
                .count()
        };
        // The name, by the first alternative that reaches a `;`.
        let name_len = [
            (bytes.first() == Some(&b'#'))
                .then(|| 1 + count(1, u8::is_ascii_digit))
                .filter(|n| *n > 1),
            (bytes.first() == Some(&b'#') && matches!(bytes.get(1), Some(b'x' | b'X')))
                .then(|| 2 + count(2, u8::is_ascii_hexdigit))
                .filter(|n| *n > 2),
            Some(count(0, u8::is_ascii_alphabetic))
                .filter(|n| *n > 0)
                .map(|letters| letters + count(letters, u8::is_ascii_digit)),
        ]
        .into_iter()
        .flatten()
        .find(|len| bytes.get(*len) == Some(&b';'));
        let Some(name_len) = name_len else {
            out.push('&');
            rest = tail;
            continue;
        };
        let name = &tail[..name_len];
        let whole = &rest[amp..amp + 1 + name_len + 1];
        let decoded = match name.strip_prefix('#') {
            Some(number) => {
                let code = match number.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => number.parse::<u32>().ok(),
                };
                // A surrogate code point is U+FFFD here; see `excerpt_cut_anywhere`.
                code.filter(|c| (1..=0x10_ffff).contains(c))
                    .map(|c| char::from_u32(c).unwrap_or('\u{fffd}').to_string())
            }
            None => match whole {
                "&amp;" => Some("&".to_string()),
                "&lt;" => Some("<".to_string()),
                "&gt;" => Some(">".to_string()),
                "&quot;" => Some("\"".to_string()),
                "&nbsp;" => Some(" ".to_string()),
                _ => None,
            },
        };
        out.push_str(decoded.as_deref().unwrap_or(whole));
        rest = &rest[amp + whole.len()..];
    }
    out.push_str(rest);
    out
}

/// `plainTextWithBreaks`: `body_html` as plain text that keeps its
/// paragraphs. A block ends in a blank line, a list item and a `<br>` in a
/// line break; an emoji `<img>` is its alt text.
pub fn plain_text_with_breaks(html: &str) -> String {
    let s = js::collapse_spaces(html);
    let s = replace_tags(&s, "\n", br_tag);
    let s = replace_tags(&s, "\n", |t| closing_tag(t, &["li"]));
    let s = replace_tags(&s, "\n\n", |t| {
        closing_tag(
            t,
            &[
                "p",
                "div",
                "ul",
                "ol",
                "h1",
                "h2",
                "h3",
                "h4",
                "h5",
                "h6",
                "blockquote",
                "pre",
                "tr",
                "table",
            ],
        )
    });
    // An image with an alt is its alt text.
    let mut with_alts = String::with_capacity(s.len());
    let mut copied = 0;
    let mut from = 0;
    let mut gt = Ahead::new('>');
    while let Some(lt) = s.get(from..).and_then(|t| t.find('<')).map(|i| from + i) {
        // With no `>` ahead, nothing further on is a tag.
        if gt.next(&s, lt).is_none() {
            break;
        }
        from = lt + 1;
        if let Some((len, alt)) = img_with_alt(&s[lt..]) {
            with_alts.push_str(&s[copied..lt]);
            with_alts.push_str(&s[lt..][alt]);
            copied = lt + len;
            from = copied;
        }
    }
    with_alts.push_str(&s[copied..]);
    let s = strip_tags(&with_alts);
    let s = decode_entities_loosely(&s);
    // Per line: runs of spaces, tabs and no-break spaces are one space.
    let lines: Vec<String> = s
        .split('\n')
        .map(|line| {
            let mut out = String::with_capacity(line.len());
            let mut in_run = false;
            for c in line.chars() {
                if matches!(c, ' ' | '\t' | '\u{a0}') {
                    if !in_run {
                        out.push(' ');
                    }
                    in_run = true;
                } else {
                    out.push(c);
                    in_run = false;
                }
            }
            js::trim(&out).to_string()
        })
        .collect();
    // /\n{3,}/g -> "\n\n"
    let joined = lines.join("\n");
    let mut out = String::with_capacity(joined.len());
    let mut newlines = 0;
    for c in joined.chars() {
        if c == '\n' {
            newlines += 1;
            if newlines <= 2 {
                out.push(c);
            }
        } else {
            newlines = 0;
            out.push(c);
        }
    }
    js::trim(&out).to_string()
}
