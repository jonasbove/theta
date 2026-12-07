//! The inline parser: markdown-it's `ParserInline`, `StateInline` and the
//! inline rules (markdown-it/lib/rules_inline/*.mjs), with Theta's own rules
//! from `backend/src/lib/markdown.ts` at the places the original registers
//! them:
//!
//! ```text
//! bot_address  text  linkify  newline  escape  backticks  strikethrough
//! mention  ins  custom_emoji  emphasis  link  image  autolink  entity
//! ```
//!
//! then the post-processing rules: balance_pairs, strikethrough, emphasis,
//! fragments_join. (`html_inline` never fires with `html: false`.)
//!
//! A mention and a shortcode are matched HERE, inside the parser, which is
//! what makes them invisible in code spans, fenced blocks, link labels and
//! URLs. The same parser, with the mention rule swapped for one that
//! collects instead of resolving, is the mention scan
//! (`extractMentionRefs`): what is linked and what is notified come from one
//! grammar.
//!
//! Positions are byte offsets. Every character a rule dispatches on is
//! ASCII; where the original looks at a neighbouring character (emphasis
//! flanking) it reads a whole code point, and so does this.

use super::block::{
    MAX_NESTING, References, normalize_reference, parse_link_destination, parse_link_title,
};
use super::entities;
use super::js::{self, byte_at, char_at, char_before};
use super::linkify;
use super::mdurl;
use super::tables;
use super::token::{Kind, Token};
use std::collections::{HashMap, HashSet};

/// What the mention scan finds (`MentionRefs` in markdown.ts), in source
/// order, de-duplicated.
#[derive(Debug, Default)]
pub(super) struct Scan {
    pub usernames: Vec<String>,
    pub user_ids: Vec<u64>,
    pub mentions_everyone: bool,
    seen_ids: HashSet<u64>,
    seen_names: HashSet<String>,
}

/// What the parse is run for.
pub(super) enum Purpose<'a> {
    /// `renderBody`: resolve mentions and shortcodes against what the caller
    /// passed in.
    Render {
        /// id -> the label shown after the `@`.
        mentions: &'a HashMap<u64, String>,
        custom_emoji: &'a HashMap<String, String>,
        mentions_everyone: bool,
        /// Consumed by the first inline run long enough to hold it.
        bot_address_length: Option<usize>,
    },
    /// `extractMentionRefs`: treat every candidate as resolvable and collect.
    Scan(Scan),
}

/// markdown-it's `env`: what one parse carries from rule to rule.
pub(super) struct Env<'a> {
    pub references: References,
    pub purpose: Purpose<'a>,
}

#[derive(Clone, Copy)]
struct Delim {
    marker: u8,
    /// The length of the run this delimiter came from (0 for `~~`).
    length: usize,
    /// Index of its text token.
    token: usize,
    /// Index of its closer in the same list, once matched.
    end: Option<usize>,
    open: bool,
    close: bool,
}

struct State<'s, 'e, 'p> {
    src: &'s str,
    env: &'e mut Env<'p>,
    tokens: Vec<Token>,
    pos: usize,
    pos_max: usize,
    level: i32,
    pending: String,
    pending_level: i32,
    /// `skip_token` results by start position.
    cache: HashMap<usize, usize>,
    /// Every delimiter list of this run; index 0 is the top level, and each
    /// opening tag starts a new one.
    delimiters: Vec<Vec<Delim>>,
    current: usize,
    previous: Vec<usize>,
    /// Backtick run length -> position of the last such run seen.
    backticks: HashMap<usize, usize>,
    backticks_scanned: bool,
    link_level: u32,
}

/// markdown-it's `isWhiteSpace`.
pub(super) fn is_white_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n'
            | '\u{b}'
            | '\u{c}'
            | '\r'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
    ) || ('\u{2000}'..='\u{200a}').contains(&c)
}

/// `isMdAsciiPunct(c) || isPunctChar(c)`.
pub(super) fn is_punct(c: char) -> bool {
    c.is_ascii_punctuation() || js::in_ranges(tables::PUNCT, c)
}

fn is_space(b: u8) -> bool {
    b == b'\t' || b == b' '
}

/// The characters the `text` rule stops at: every one some rule starts on.
fn is_terminator(b: u8) -> bool {
    matches!(
        b,
        b'\n'
            | b'!'
            | b'#'
            | b'$'
            | b'%'
            | b'&'
            | b'*'
            | b'+'
            | b'-'
            | b':'
            | b'<'
            | b'='
            | b'>'
            | b'@'
            | b'['
            | b'\\'
            | b']'
            | b'^'
            | b'_'
            | b'`'
            | b'{'
            | b'}'
            | b'~'
    )
}

/// `isValidEntityCode`.
fn is_valid_entity_code(c: u32) -> bool {
    !((0xd800..=0xdfff).contains(&c)
        || (0xfdd0..=0xfdef).contains(&c)
        || c & 0xffff == 0xffff
        || c & 0xffff == 0xfffe
        || c <= 0x08
        || c == 0x0b
        || (0x0e..=0x1f).contains(&c)
        || (0x7f..=0x9f).contains(&c)
        || c > 0x10_ffff)
}

/// `unescapeAll`: backslash escapes and entities, in link destinations,
/// titles and fence info strings.
pub(super) fn unescape_all(s: &str) -> String {
    if !s.contains('\\') && !s.contains('&') {
        return s.to_string();
    }
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut copied = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if bytes.get(i + 1).is_some_and(u8::is_ascii_punctuation) => {
                out.push_str(&s[copied..i]);
                out.push(bytes[i + 1] as char);
                i += 2;
                copied = i;
            }
            b'&' => {
                // &([a-z#][a-z0-9]{1,31});
                let first = bytes.get(i + 1).copied().unwrap_or(0);
                let run = bytes[(i + 2).min(bytes.len())..]
                    .iter()
                    .take_while(|b| b.is_ascii_alphanumeric())
                    .count();
                let end = i + 2 + run;
                if (first.is_ascii_alphabetic() || first == b'#')
                    && (1..=31).contains(&run)
                    && bytes.get(end) == Some(&b';')
                {
                    out.push_str(&s[copied..i]);
                    out.push_str(&replace_entity(&s[i..=end], &s[i + 1..end]));
                    i = end + 1;
                    copied = i;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    out.push_str(&s[copied..]);
    out
}

/// `replaceEntityPattern`.
fn replace_entity(whole: &str, name: &str) -> String {
    if let Some(digits) = name.strip_prefix('#') {
        // /^#((?:x[a-f0-9]{1,8}|[0-9]{1,8}))$/i
        let (radix, digits) = match digits.strip_prefix(['x', 'X']) {
            Some(hex) => (16, hex),
            None => (10, digits),
        };
        if (1..=8).contains(&digits.len())
            && let Ok(code) = u32::from_str_radix(digits, radix)
        {
            return match char::from_u32(code).filter(|_| is_valid_entity_code(code)) {
                Some(c) => c.to_string(),
                None => whole.to_string(),
            };
        }
    }
    entities::decode(whole, entities::Mode::Legacy)
}

// --- Theta's mention syntax ---------------------------------------------------

/// `@[42]` or `@[42|Label]` at `start` (just past the `@`): the id, the
/// position after the `]`, and the label.
fn read_mention_id(src: &str, start: usize) -> Option<(u64, usize, Option<&str>)> {
    if byte_at(src, start) != b'[' {
        return None;
    }
    let close = start + 1 + src.get(start + 1..)?.find(']')?;
    let inner = &src[start + 1..close];
    let (digits, label) = match inner.find('|') {
        Some(bar) => (&inner[..bar], Some(&inner[bar + 1..])),
        None => (inner, None),
    };
    // /^[^|\n]{1,80}$/, counted in UTF-16 units.
    if let Some(label) = label
        && (label.contains(['|', '\n']) || !(1..=80).contains(&js::utf16_len(label)))
    {
        return None;
    }
    // Digits and nothing else, and no longer than any real id.
    if digits.is_empty() || digits.len() > 16 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let id: u64 = digits.parse().ok()?;
    // `Number.isSafeInteger(id) && id > 0`
    (id > 0 && id <= 9_007_199_254_740_991).then_some((id, close + 1, label))
}

const EVERYONE_TOKEN: &str = "[alle]";

/// `mentionShown`: the author's trimmed label when its words are the first
/// words of the name, otherwise the name.
pub(super) fn mention_shown(name: &str, label: Option<&str>) -> String {
    let Some(label) = label.filter(|l| !l.is_empty()) else {
        return name.to_string();
    };
    let words = js::split_spaces(js::trim(label));
    let name_words = js::split_spaces(js::trim(name));
    if words
        .iter()
        .enumerate()
        .all(|(i, w)| name_words.get(i) == Some(w))
    {
        words.join(" ")
    } else {
        name.to_string()
    }
}

impl<'s, 'e, 'p> State<'s, 'e, 'p> {
    fn new(src: &'s str, env: &'e mut Env<'p>) -> Self {
        Self {
            src,
            env,
            tokens: Vec::new(),
            pos: 0,
            pos_max: src.len(),
            level: 0,
            pending: String::new(),
            pending_level: 0,
            cache: HashMap::new(),
            delimiters: vec![Vec::new()],
            current: 0,
            previous: Vec::new(),
            backticks: HashMap::new(),
            backticks_scanned: false,
            link_level: 0,
        }
    }

    fn push_pending(&mut self) {
        let token = Token::text(std::mem::take(&mut self.pending), self.pending_level);
        self.tokens.push(token);
    }

    fn push(&mut self, kind: Kind, tag: &'static str, nesting: i8) -> &mut Token {
        if !self.pending.is_empty() {
            self.push_pending();
        }
        let mut token = Token::new(kind, tag, nesting);
        if nesting < 0 {
            self.level -= 1;
            // Back to the delimiters of the enclosing tag.
            if let Some(outer) = self.previous.pop() {
                self.current = outer;
            }
        }
        token.level = self.level;
        if nesting > 0 {
            self.level += 1;
            self.previous.push(self.current);
            self.delimiters.push(Vec::new());
            self.current = self.delimiters.len() - 1;
        }
        self.pending_level = self.level;
        self.tokens.push(token);
        let last = self.tokens.len() - 1;
        &mut self.tokens[last]
    }

    fn push_text(&mut self, content: impl Into<String>) {
        self.push(Kind::Text, "", 0).content = content.into();
    }

    /// A run of `*`, `_` or `~` at `start`: can it open, can it close, and
    /// how long is it (CommonMark's left- and right-flanking rules).
    fn scan_delims(&self, start: usize, can_split_word: bool) -> (bool, bool, usize) {
        let marker = byte_at(self.src, start);
        let last_char = if start == 0 {
            ' '
        } else {
            char_before(self.src, start).unwrap_or(' ')
        };
        let mut pos = start;
        while pos < self.pos_max && byte_at(self.src, pos) == marker {
            pos += 1;
        }
        let next_char = if pos < self.pos_max {
            char_at(self.src, pos).unwrap_or(' ')
        } else {
            ' '
        };

        let last_punct = is_punct(last_char);
        let next_punct = is_punct(next_char);
        let last_space = is_white_space(last_char);
        let next_space = is_white_space(next_char);
        let left_flanking = !next_space && (!next_punct || last_space || last_punct);
        let right_flanking = !last_space && (!last_punct || next_space || next_punct);
        let can_open = left_flanking && (can_split_word || !right_flanking || last_punct);
        let can_close = right_flanking && (can_split_word || !left_flanking || next_punct);
        (can_open, can_close, pos - start)
    }

    /// Try each rule at `self.pos`, in the original's order.
    fn run_rules(&mut self, silent: bool) -> bool {
        let scan = matches!(self.env.purpose, Purpose::Scan(_));
        (!scan && self.bot_address(silent))
            || self.text(silent)
            || self.linkify(silent)
            || self.newline(silent)
            || self.escape(silent)
            || self.backticks(silent)
            || self.strikethrough(silent)
            || self.mention(silent)
            || (!scan && self.ins(silent))
            || (!scan && self.custom_emoji(silent))
            || self.emphasis(silent)
            || self.link(silent)
            || self.image(silent)
            || self.autolink(silent)
            || self.entity(silent)
    }

    /// `ParserInline.skipToken`: step over one token without emitting it.
    fn skip_token(&mut self) {
        let pos = self.pos;
        if let Some(&end) = self.cache.get(&pos) {
            self.pos = end;
            return;
        }
        let mut ok = false;
        if self.level < MAX_NESTING {
            self.level += 1;
            ok = self.run_rules(true);
            self.level -= 1;
        } else {
            // Too deep: give up on the rest of the run. The `+ 1` below then
            // steps past the end, as the original does; positions past
            // `pos_max` are only ever compared.
            self.pos = self.pos_max;
        }
        if !ok {
            self.pos += 1;
        }
        self.cache.insert(pos, self.pos);
    }

    /// `ParserInline.tokenize`: emit tokens for `pos..pos_max`.
    fn tokenize(&mut self) {
        let end = self.pos_max;
        while self.pos < end {
            let ok = self.level < MAX_NESTING && self.run_rules(false);
            if ok {
                if self.pos >= end {
                    break;
                }
                continue;
            }
            // No rule wanted this character: it is text.
            match char_at(self.src, self.pos) {
                Some(c) => {
                    self.pending.push(c);
                    self.pos += c.len_utf8();
                }
                None => self.pos += 1,
            }
        }
        if !self.pending.is_empty() {
            self.push_pending();
        }
    }

    // --- rules ---------------------------------------------------------------

    /// A run of ordinary characters.
    fn text(&mut self, silent: bool) -> bool {
        let mut pos = self.pos;
        while pos < self.pos_max && !is_terminator(byte_at(self.src, pos)) {
            pos += 1;
        }
        if pos == self.pos {
            return false;
        }
        if !silent {
            self.pending.push_str(&self.src[self.pos..pos]);
        }
        self.pos = pos;
        true
    }

    /// A bare `scheme://…` link, caught at its `://` so the scheme already in
    /// `pending` can be taken back out.
    fn linkify(&mut self, silent: bool) -> bool {
        if self.link_level > 0 {
            return false;
        }
        let pos = self.pos;
        if pos + 3 > self.pos_max || !self.src[pos..].starts_with("://") {
            return false;
        }
        let proto_min = pos - 10.min(js::utf16_len(&self.pending)).min(pos);
        let mut proto_start = pos;
        while proto_start > proto_min && {
            let b = byte_at(self.src, proto_start - 1);
            b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.')
        } {
            proto_start -= 1;
        }
        if proto_start == pos || !byte_at(self.src, proto_start).is_ascii_alphabetic() {
            return false;
        }
        let proto_length = pos - proto_start;
        let Some(link) = linkify::get().match_at_start(&self.src[proto_start..]) else {
            return false;
        };
        let mut url = link.url.as_str();
        if url.len() <= proto_length {
            return false;
        }
        // A trailing `*` is emphasis closing around the link, not part of it.
        url = url.trim_end_matches('*');
        let full_url = mdurl::normalize_link(url);
        if !mdurl::validate_link(&full_url) {
            return false;
        }
        if !silent {
            // The scheme is ASCII, so it is the last `proto_length` bytes.
            let keep = self.pending.len().saturating_sub(proto_length);
            let keep = (0..=keep)
                .rev()
                .find(|&i| self.pending.is_char_boundary(i))
                .unwrap_or(0);
            self.pending.truncate(keep);
            self.push(Kind::LinkOpen, "a", 1)
                .attrs
                .push(("href", full_url));
            self.push_text(mdurl::normalize_link_text(url));
            self.push(Kind::LinkClose, "a", -1);
        }
        self.pos += url.len() - proto_length;
        true
    }

    /// A line ending: a hard break after two spaces, else a soft one.
    fn newline(&mut self, silent: bool) -> bool {
        let mut pos = self.pos;
        if byte_at(self.src, pos) != b'\n' {
            return false;
        }
        if !silent {
            if self.pending.ends_with("  ") {
                let trimmed = self.pending.trim_end_matches(' ').len();
                self.pending.truncate(trimmed);
                self.push(Kind::Hardbreak, "br", 0);
            } else {
                if self.pending.ends_with(' ') {
                    self.pending.pop();
                }
                self.push(Kind::Softbreak, "br", 0);
            }
        }
        pos += 1;
        // Leading spaces of the next line are not content.
        while pos < self.pos_max && is_space(byte_at(self.src, pos)) {
            pos += 1;
        }
        self.pos = pos;
        true
    }

    /// `\` before punctuation, a space or a line ending.
    fn escape(&mut self, silent: bool) -> bool {
        let mut pos = self.pos;
        if byte_at(self.src, pos) != b'\\' {
            return false;
        }
        pos += 1;
        if pos >= self.pos_max {
            return false;
        }
        let ch1 = byte_at(self.src, pos);
        if ch1 == b'\n' {
            if !silent {
                self.push(Kind::Hardbreak, "br", 0);
            }
            pos += 1;
            while pos < self.pos_max && is_space(byte_at(self.src, pos)) {
                pos += 1;
            }
            self.pos = pos;
            return true;
        }
        if ch1 == b' ' {
            if !silent {
                self.push(Kind::TextSpecial, "", 0).content = "\\".to_string();
            }
            // The space itself is left for the next rule.
            self.pos = pos;
            return true;
        }
        let Some(escaped) = char_at(self.src, pos) else {
            return false;
        };
        if !silent {
            let content = if escaped.is_ascii_punctuation() {
                escaped.to_string()
            } else {
                format!("\\{escaped}")
            };
            self.push(Kind::TextSpecial, "", 0).content = content;
        }
        self.pos = pos + escaped.len_utf8();
        true
    }

    /// `` `code` ``.
    fn backticks(&mut self, silent: bool) -> bool {
        let start = self.pos;
        if byte_at(self.src, start) != b'`' {
            return false;
        }
        let mut pos = start + 1;
        let max = self.pos_max;
        while pos < max && byte_at(self.src, pos) == b'`' {
            pos += 1;
        }
        let marker = &self.src[start..pos];
        let opener_length = marker.len();
        if self.backticks_scanned
            && self.backticks.get(&opener_length).copied().unwrap_or(0) <= start
        {
            // Already known: no closer of this length lies ahead.
            if !silent {
                self.pending.push_str(marker);
            }
            self.pos += opener_length;
            return true;
        }
        let mut match_end = pos;
        // The search runs over the whole source, as the original's does.
        while let Some(found) = self.src.get(match_end..).and_then(|rest| rest.find('`')) {
            let match_start = match_end + found;
            match_end = match_start + 1;
            while match_end < max && byte_at(self.src, match_end) == b'`' {
                match_end += 1;
            }
            let closer_length = match_end - match_start;
            if closer_length == opener_length {
                if !silent {
                    let content = self.src[pos..match_start].replace('\n', " ");
                    // /^ (.+) $/ — `.` does not match a line terminator.
                    let content = match content.strip_prefix(' ').and_then(|c| c.strip_suffix(' '))
                    {
                        Some(inner)
                            if !inner.is_empty()
                                && !inner.contains(['\r', '\u{2028}', '\u{2029}']) =>
                        {
                            inner.to_string()
                        }
                        _ => content,
                    };
                    self.push(Kind::CodeInline, "code", 0).content = content;
                }
                self.pos = match_end;
                return true;
            }
            // Remember this run for later openers of its length.
            self.backticks.insert(closer_length, match_start);
        }
        self.backticks_scanned = true;
        if !silent {
            self.pending.push_str(marker);
        }
        self.pos += opener_length;
        true
    }

    /// `~~` delimiters; paired up in post-processing.
    fn strikethrough(&mut self, silent: bool) -> bool {
        let start = self.pos;
        if silent || byte_at(self.src, start) != b'~' {
            return false;
        }
        let (open, close, length) = self.scan_delims(start, true);
        if length < 2 {
            return false;
        }
        let mut len = length;
        if len % 2 == 1 {
            self.push_text("~");
            len -= 1;
        }
        for _ in 0..len / 2 {
            self.push_text("~~");
            let token = self.tokens.len() - 1;
            self.delimiters[self.current].push(Delim {
                marker: b'~',
                length: 0,
                token,
                end: None,
                open,
                close,
            });
        }
        self.pos += length;
        true
    }

    /// `*` and `_` delimiters; paired up in post-processing.
    fn emphasis(&mut self, silent: bool) -> bool {
        let start = self.pos;
        let marker = byte_at(self.src, start);
        if silent || (marker != b'_' && marker != b'*') {
            return false;
        }
        let (open, close, length) = self.scan_delims(start, marker == b'*');
        for _ in 0..length {
            self.push_text((marker as char).to_string());
            let token = self.tokens.len() - 1;
            self.delimiters[self.current].push(Delim {
                marker,
                length,
                token,
                end: None,
                open,
                close,
            });
        }
        self.pos += length;
        true
    }

    /// `@[42]`, `@[42|Label]`, `@[alle]` — Theta's mention rule
    /// (`mentionPlugin`), or its collecting twin (`theta_mention_scan`).
    fn mention(&mut self, silent: bool) -> bool {
        let src = self.src;
        let pos = self.pos;
        if byte_at(src, pos) != b'@' {
            return false;
        }
        // Must start a word: "email@example.com" is not a mention. The guard
        // is ASCII, as `\w` is.
        if pos > 0 && {
            let before = byte_at(src, pos - 1);
            js::is_word_byte(before) || before == b'@'
        } {
            return false;
        }
        let by_id = read_mention_id(src, pos + 1);
        let everyone_end = src[pos + 1..]
            .starts_with(EVERYONE_TOKEN)
            .then_some(pos + 1 + EVERYONE_TOKEN.len());

        if let Purpose::Scan(scan) = &mut self.env.purpose {
            if let Some((id, end, _)) = by_id {
                if !silent && scan.seen_ids.insert(id) {
                    scan.user_ids.push(id);
                }
                self.pos = end;
                return true;
            }
            if let Some(end) = everyone_end {
                if !silent {
                    scan.mentions_everyone = true;
                }
                self.pos = end;
                return true;
            }
            // `@handle`: nothing resolves one any more, but consuming it is
            // part of the grammar the scan has always had.
            let rest = &src[pos + 1..];
            let run = rest
                .bytes()
                .take_while(|b| js::is_word_byte(*b) || matches!(b, b'.' | b'-'))
                .count();
            let name = rest[..run].trim_end_matches(['.', '-']);
            if name.is_empty() {
                return false;
            }
            if !silent {
                let lower = name.to_lowercase();
                if scan.seen_names.insert(lower.clone()) {
                    scan.usernames.push(lower);
                }
            }
            self.pos = pos + 1 + name.len();
            return true;
        }

        let Purpose::Render {
            mentions,
            mentions_everyone,
            ..
        } = &self.env.purpose
        else {
            return false;
        };
        let Some((id, end, label)) = by_id else {
            // The group-wide mention: a SPAN, not an anchor (there is no
            // profile to link), and only when the caller authorised it.
            // Otherwise it stays literal text, like an unresolved id.
            let Some(end) = everyone_end.filter(|_| *mentions_everyone) else {
                return false;
            };
            if !silent {
                let open = self.push(Kind::SpanOpen, "span", 1);
                open.set_attr("class", "mention mention-all");
                open.set_attr("data-mention-all", "true");
                self.push_text("@alle");
                self.push(Kind::SpanClose, "span", -1);
            }
            self.pos = end;
            return true;
        };
        // Only a mention the caller resolved is linked.
        let Some(name) = mentions.get(&id) else {
            return false;
        };
        if !silent {
            let shown = format!("@{}", mention_shown(name, label));
            let open = self.push(Kind::LinkOpen, "a", 1);
            open.set_attr("href", format!("/profil/{id}"));
            open.set_attr("class", "mention");
            open.set_attr("data-user-id", id.to_string());
            self.push_text(shown);
            self.push(Kind::LinkClose, "a", -1);
        }
        self.pos = end;
        true
    }

    /// `<ins>…</ins>`: underline, the one HTML-shaped construct parsed
    /// (`insPlugin`). Only a pair; an unpaired tag stays escaped text.
    fn ins(&mut self, silent: bool) -> bool {
        let pos = self.pos;
        if !self.src[pos..].starts_with("<ins>") {
            return false;
        }
        let Some(found) = self.src[pos + 5..].find("</ins>") else {
            return false;
        };
        let close = pos + 5 + found;
        if close + 6 > self.pos_max {
            return false;
        }
        if !silent {
            self.push(Kind::InsOpen, "ins", 1);
            let old_max = self.pos_max;
            self.pos = pos + 5;
            self.pos_max = close;
            self.tokenize();
            self.pos_max = old_max;
            self.push(Kind::InsClose, "ins", -1);
        }
        self.pos = close + 6;
        true
    }

    /// `:shortcode:` for one of the group's custom emoji
    /// (`customEmojiPlugin`). Any other `:word:` stays text.
    fn custom_emoji(&mut self, silent: bool) -> bool {
        let src = self.src;
        let pos = self.pos;
        if byte_at(src, pos) != b':' {
            return false;
        }
        let Purpose::Render { custom_emoji, .. } = &self.env.purpose else {
            return false;
        };
        if custom_emoji.is_empty() {
            return false;
        }
        let mut end = pos + 1;
        while matches!(byte_at(src, end), b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-') {
            end += 1;
        }
        if end == pos + 1 || byte_at(src, end) != b':' {
            return false;
        }
        let shortcode = &src[pos + 1..end];
        let Some(url) = custom_emoji
            .get(shortcode)
            .filter(|u| !u.is_empty())
            .cloned()
        else {
            return false;
        };
        if !silent {
            let caption = format!(":{shortcode}:");
            let token = self.push(Kind::Image, "img", 0);
            token.set_attr("src", url);
            token.set_attr("class", "theta-emoji");
            token.set_attr("alt", caption.clone());
            token.set_attr("title", caption.clone());
            // The renderer overwrites `alt` with the rendered children.
            token.children = vec![Token::text(caption.clone(), 0)];
            token.content = caption;
        }
        self.pos = end + 1;
        true
    }

    /// "Kære <navn>" to a bot, as a styled span (`botAddressPlugin`): the
    /// first `length` UTF-16 units of the first inline run that holds them.
    fn bot_address(&mut self, silent: bool) -> bool {
        if silent || self.pos != 0 {
            return false;
        }
        let Purpose::Render {
            bot_address_length, ..
        } = &mut self.env.purpose
        else {
            return false;
        };
        let Some(length) = bot_address_length.filter(|l| *l > 0) else {
            return false;
        };
        let Some(end) = js::byte_offset_of_utf16(self.src, length) else {
            return false;
        };
        // Once only: a second paragraph must not fire it again.
        *bot_address_length = None;
        self.push(Kind::SpanOpen, "span", 1)
            .set_attr("class", "theta-bot-address");
        self.push_text(&self.src[..end]);
        self.push(Kind::SpanClose, "span", -1);
        self.pos = end;
        true
    }

    /// `helpers.parseLinkLabel`: the position of the `]` that closes the `[`
    /// at `start`.
    fn parse_link_label(&mut self, start: usize, disable_nested: bool) -> Option<usize> {
        let max = self.pos_max;
        let old_pos = self.pos;
        self.pos = start + 1;
        let mut level = 1;
        let mut found = false;
        while self.pos < max {
            let marker = byte_at(self.src, self.pos);
            if marker == b']' {
                level -= 1;
                if level == 0 {
                    found = true;
                    break;
                }
            }
            let prev_pos = self.pos;
            self.skip_token();
            if marker == b'[' {
                if prev_pos + 1 == self.pos {
                    // A bracket that is only a bracket.
                    level += 1;
                } else if disable_nested {
                    // A link inside a link's label: not a link.
                    self.pos = old_pos;
                    return None;
                }
            }
        }
        let label_end = found.then_some(self.pos);
        self.pos = old_pos;
        label_end
    }

    fn skip_spaces_and_newlines(&self, mut pos: usize, max: usize) -> usize {
        while pos < max && matches!(byte_at(self.src, pos), b' ' | b'\t' | b'\n') {
            pos += 1;
        }
        pos
    }

    /// The `[label]` or `[]` after a link text, resolved against the
    /// reference definitions: (href, title, position after).
    fn resolve_reference(
        &mut self,
        mut pos: usize,
        label_start: usize,
        label_end: usize,
    ) -> Option<(String, String, usize)> {
        let max = self.pos_max;
        let mut label = "";
        if pos < max && byte_at(self.src, pos) == b'[' {
            let start = pos + 1;
            match self.parse_link_label(pos, false) {
                Some(end) => {
                    label = &self.src[start..end];
                    pos = end + 1;
                }
                None => pos = label_end + 1,
            }
        } else {
            pos = label_end + 1;
        }
        // `[text][]` and `[text]`: the text is the label.
        if label.is_empty() {
            label = &self.src[label_start..label_end];
        }
        let (href, title) = self
            .env
            .references
            .get(&normalize_reference(label))?
            .clone();
        Some((href, title, pos))
    }

    /// `[text](href "title")` and `[text][ref]`.
    fn link(&mut self, silent: bool) -> bool {
        if byte_at(self.src, self.pos) != b'[' {
            return false;
        }
        let max = self.pos_max;
        let label_start = self.pos + 1;
        let Some(label_end) = self.parse_link_label(self.pos, true) else {
            return false;
        };
        let mut pos = label_end + 1;
        let mut href = String::new();
        let mut title = String::new();
        let mut parse_reference = true;

        if pos < max && byte_at(self.src, pos) == b'(' {
            // Inline link.
            parse_reference = false;
            pos = self.skip_spaces_and_newlines(pos + 1, max);
            if pos >= max {
                return false;
            }
            if let Some((dest, dest_end)) = parse_link_destination(self.src, pos, max) {
                href = mdurl::normalize_link(&dest);
                if mdurl::validate_link(&href) {
                    pos = dest_end;
                } else {
                    href = String::new();
                }
                let start = pos;
                pos = self.skip_spaces_and_newlines(pos, max);
                let res = parse_link_title(self.src, pos, max, None);
                if pos < max && start != pos && res.ok {
                    title = res.str;
                    pos = self.skip_spaces_and_newlines(res.pos, max);
                }
            }
            if pos >= max || byte_at(self.src, pos) != b')' {
                // Not an inline link after all; perhaps a reference.
                parse_reference = true;
            }
            pos += 1;
        }

        if parse_reference {
            let Some((ref_href, ref_title, after)) =
                self.resolve_reference(pos, label_start, label_end)
            else {
                return false;
            };
            href = ref_href;
            title = ref_title;
            pos = after;
        }

        if !silent {
            self.pos = label_start;
            self.pos_max = label_end;
            let open = self.push(Kind::LinkOpen, "a", 1);
            open.attrs.push(("href", href));
            if !title.is_empty() {
                open.attrs.push(("title", title));
            }
            self.link_level += 1;
            self.tokenize();
            self.link_level -= 1;
            self.push(Kind::LinkClose, "a", -1);
        }
        self.pos = pos;
        self.pos_max = max;
        true
    }

    /// `![alt](src "title")` and `![alt][ref]`.
    fn image(&mut self, silent: bool) -> bool {
        let max = self.pos_max;
        if byte_at(self.src, self.pos) != b'!' || byte_at(self.src, self.pos + 1) != b'[' {
            return false;
        }
        let label_start = self.pos + 2;
        let Some(label_end) = self.parse_link_label(self.pos + 1, false) else {
            return false;
        };
        let mut pos = label_end + 1;
        let mut href = String::new();
        let mut title = String::new();

        if pos < max && byte_at(self.src, pos) == b'(' {
            pos = self.skip_spaces_and_newlines(pos + 1, max);
            if pos >= max {
                return false;
            }
            if let Some((dest, dest_end)) = parse_link_destination(self.src, pos, max) {
                href = mdurl::normalize_link(&dest);
                if mdurl::validate_link(&href) {
                    pos = dest_end;
                } else {
                    href = String::new();
                }
            }
            let start = pos;
            pos = self.skip_spaces_and_newlines(pos, max);
            let res = parse_link_title(self.src, pos, max, None);
            if pos < max && start != pos && res.ok {
                title = res.str;
                pos = self.skip_spaces_and_newlines(res.pos, max);
            }
            if pos >= max || byte_at(self.src, pos) != b')' {
                return false;
            }
            pos += 1;
        } else {
            let Some((ref_href, ref_title, after)) =
                self.resolve_reference(pos, label_start, label_end)
            else {
                return false;
            };
            href = ref_href;
            title = ref_title;
            pos = after;
        }

        if !silent {
            let content = &self.src[label_start..label_end];
            // The alt text is parsed as a run of its own.
            let children = parse(content, self.env);
            let token = self.push(Kind::Image, "img", 0);
            token.attrs.push(("src", href));
            token.attrs.push(("alt", String::new()));
            token.children = children;
            token.content = content.to_string();
            if !title.is_empty() {
                token.attrs.push(("title", title));
            }
        }
        self.pos = pos;
        self.pos_max = max;
        true
    }

    /// `<https://…>` and `<a@b.dk>`.
    fn autolink(&mut self, silent: bool) -> bool {
        let start = self.pos;
        if byte_at(self.src, start) != b'<' {
            return false;
        }
        let max = self.pos_max;
        let mut pos = start;
        loop {
            pos += 1;
            if pos >= max {
                return false;
            }
            match byte_at(self.src, pos) {
                b'<' => return false,
                b'>' => break,
                _ => {}
            }
        }
        let url = &self.src[start + 1..pos];
        let full_url = if is_autolink_url(url) {
            mdurl::normalize_link(url)
        } else if is_autolink_email(url) {
            mdurl::normalize_link(&format!("mailto:{url}"))
        } else {
            return false;
        };
        if !mdurl::validate_link(&full_url) {
            return false;
        }
        if !silent {
            self.push(Kind::LinkOpen, "a", 1)
                .attrs
                .push(("href", full_url));
            self.push_text(mdurl::normalize_link_text(url));
            self.push(Kind::LinkClose, "a", -1);
        }
        self.pos += url.len() + 2;
        true
    }

    /// `&amp;`, `&#38;`, `&#x26;`.
    fn entity(&mut self, silent: bool) -> bool {
        let pos = self.pos;
        if byte_at(self.src, pos) != b'&' || pos + 1 >= self.pos_max {
            return false;
        }
        let rest = &self.src.as_bytes()[pos + 1..];
        if rest[0] == b'#' {
            // /^&#((?:x[a-f0-9]{1,6}|[0-9]{1,7}));/i
            let (radix, from, most) = match rest.get(1) {
                Some(b'x' | b'X') => (16, 2, 6),
                _ => (10, 1, 7),
            };
            let digits = rest[from.min(rest.len())..]
                .iter()
                .take_while(|b| (**b as char).is_digit(radix))
                .count();
            if (1..=most).contains(&digits) && rest.get(from + digits) == Some(&b';') {
                if !silent {
                    let text = &self.src[pos + 1 + from..pos + 1 + from + digits];
                    let code = u32::from_str_radix(text, radix).unwrap_or(0);
                    let c = char::from_u32(code)
                        .filter(|_| is_valid_entity_code(code))
                        .unwrap_or('\u{fffd}');
                    self.push(Kind::TextSpecial, "", 0).content = c.to_string();
                }
                self.pos += 1 + from + digits + 1;
                return true;
            }
        } else if rest[0].is_ascii_alphabetic() {
            // /^&([a-z][a-z0-9]{1,31});/i
            let run = rest[1..]
                .iter()
                .take_while(|b| b.is_ascii_alphanumeric())
                .count();
            if (1..=31).contains(&run) && rest.get(1 + run) == Some(&b';') {
                let name = &self.src[pos + 1..=pos + 2 + run];
                if let Some((decoded, _)) = entities::decode_one(name, entities::Mode::Strict) {
                    if !silent {
                        self.push(Kind::TextSpecial, "", 0).content = decoded;
                    }
                    self.pos += name.len() + 1;
                    return true;
                }
            }
        }
        false
    }

    // --- post-processing -------------------------------------------------------

    /// The delimiter lists in the original's order: the one current at the
    /// end of the run, then each opening tag's own.
    fn delimiter_lists(&self) -> Vec<usize> {
        std::iter::once(self.current)
            .chain(1..self.delimiters.len())
            .collect()
    }

    /// `balance_pairs`: match each closer with its opener (CommonMark's
    /// "process emphasis", with the rule of three).
    fn balance_pairs(&mut self) {
        for list in self.delimiter_lists() {
            balance(&mut self.delimiters[list]);
        }
    }

    fn strikethrough_post(&mut self) {
        for list in self.delimiter_lists() {
            let delimiters = self.delimiters[list].clone();
            let mut lone_markers = Vec::new();
            for start in &delimiters {
                let Some(end) = start.end.filter(|_| start.marker == b'~') else {
                    continue;
                };
                let end = delimiters[end];
                retag(&mut self.tokens[start.token], Kind::SOpen, "s", 1);
                retag(&mut self.tokens[end.token], Kind::SClose, "s", -1);
                if end.token > 0
                    && self.tokens[end.token - 1].kind == Kind::Text
                    && self.tokens[end.token - 1].content == "~"
                {
                    lone_markers.push(end.token - 1);
                }
            }
            // A lone `~` that ended up inside the pair (`~~~x~~~`) moves out
            // past the closing tags, so the tags nest properly.
            while let Some(i) = lone_markers.pop() {
                let mut j = i + 1;
                while j < self.tokens.len() && self.tokens[j].kind == Kind::SClose {
                    j += 1;
                }
                j -= 1;
                if i != j {
                    self.tokens.swap(i, j);
                }
            }
        }
    }

    fn emphasis_post(&mut self) {
        for list in self.delimiter_lists() {
            let delimiters = self.delimiters[list].clone();
            let mut i = delimiters.len();
            while i > 0 {
                i -= 1;
                let start = delimiters[i];
                if start.marker != b'_' && start.marker != b'*' {
                    continue;
                }
                let Some(end_idx) = start.end else { continue };
                let end = delimiters[end_idx];
                // Two adjacent pairs of the same marker are one <strong>.
                let is_strong = i > 0
                    && delimiters[i - 1].end == Some(end_idx + 1)
                    && delimiters[i - 1].marker == start.marker
                    && delimiters[i - 1].token + 1 == start.token
                    && delimiters
                        .get(end_idx + 1)
                        .is_some_and(|d| d.token == end.token + 1);
                let (open, close, tag) = if is_strong {
                    (Kind::StrongOpen, Kind::StrongClose, "strong")
                } else {
                    (Kind::EmOpen, Kind::EmClose, "em")
                };
                retag(&mut self.tokens[start.token], open, tag, 1);
                retag(&mut self.tokens[end.token], close, tag, -1);
                if is_strong {
                    self.tokens[delimiters[i - 1].token].content.clear();
                    self.tokens[delimiters[end_idx + 1].token].content.clear();
                    i -= 1;
                }
            }
        }
    }

    /// `fragments_join`: recompute levels and merge adjacent text tokens
    /// (what is left of unmatched delimiters).
    fn fragments_join(&mut self) {
        let mut level = 0;
        let mut out: Vec<Token> = Vec::with_capacity(self.tokens.len());
        let mut carry: Option<String> = None;
        let mut tokens = std::mem::take(&mut self.tokens).into_iter().peekable();
        while let Some(mut token) = tokens.next() {
            if token.nesting < 0 {
                level -= 1;
            }
            token.level = level;
            if token.nesting > 0 {
                level += 1;
            }
            if let Some(prefix) = carry.take() {
                token.content.insert_str(0, &prefix);
            }
            if token.kind == Kind::Text && tokens.peek().is_some_and(|next| next.kind == Kind::Text)
            {
                carry = Some(token.content);
            } else {
                out.push(token);
            }
        }
        self.tokens = out;
    }
}

fn retag(token: &mut Token, kind: Kind, tag: &'static str, nesting: i8) {
    token.kind = kind;
    token.tag = tag;
    token.nesting = nesting;
    token.content.clear();
}

/// `processDelimiters` in balance_pairs.mjs.
fn balance(delimiters: &mut [Delim]) {
    let max = delimiters.len();
    if max == 0 {
        return;
    }
    // Per marker, per (closer can open, length mod 3): the lowest index
    // already searched without success.
    let mut openers_bottom: HashMap<u8, [isize; 6]> = HashMap::new();
    let mut header_idx = 0usize;
    let mut last_token_idx: isize = -2;
    let mut jumps: Vec<isize> = Vec::with_capacity(max);

    for closer_idx in 0..max {
        let closer = delimiters[closer_idx];
        jumps.push(0);
        // A run of adjacent delimiters shares one header, so the search
        // starts before the whole run.
        if delimiters[header_idx].marker != closer.marker
            || last_token_idx != closer.token as isize - 1
        {
            header_idx = closer_idx;
        }
        last_token_idx = closer.token as isize;
        if !closer.close {
            continue;
        }
        let slot = usize::from(closer.open) * 3 + closer.length % 3;
        let bottoms = openers_bottom.entry(closer.marker).or_insert([-1; 6]);
        let min_opener_idx = bottoms[slot];
        let mut opener_idx = header_idx as isize - jumps[header_idx] - 1;
        let mut new_min_opener_idx = opener_idx;
        while opener_idx > min_opener_idx {
            let opener = delimiters[opener_idx as usize];
            if opener.marker == closer.marker && opener.open && opener.end.is_none() {
                // The rule of three: an opener and closer that could each be
                // both do not match if their lengths sum to a multiple of 3,
                // unless both lengths are.
                let is_odd_match = (opener.close || closer.open)
                    && (opener.length + closer.length).is_multiple_of(3)
                    && !(opener.length.is_multiple_of(3) && closer.length.is_multiple_of(3));
                if !is_odd_match {
                    // Later searches jump over this matched pair.
                    let last_jump = if opener_idx > 0 && !delimiters[opener_idx as usize - 1].open {
                        jumps[opener_idx as usize - 1] + 1
                    } else {
                        0
                    };
                    jumps[closer_idx] = closer_idx as isize - opener_idx + last_jump;
                    jumps[opener_idx as usize] = last_jump;
                    delimiters[closer_idx].open = false;
                    delimiters[opener_idx as usize].end = Some(closer_idx);
                    delimiters[opener_idx as usize].close = false;
                    new_min_opener_idx = -1;
                    // Treat the next token as the start of a run.
                    last_token_idx = -2;
                    break;
                }
            }
            opener_idx -= jumps[opener_idx as usize] + 1;
        }
        if new_min_opener_idx != -1 {
            // No opener found: remember how far down this search went. The
            // slot is recomputed, as the original does, though `open` cannot
            // have changed on this path.
            let slot = usize::from(delimiters[closer_idx].open) * 3 + closer.length % 3;
            if let Some(bottoms) = openers_bottom.get_mut(&closer.marker) {
                bottoms[slot] = new_min_opener_idx;
            }
        }
    }
}

/// /^([a-zA-Z][a-zA-Z0-9+.-]{1,31}):([^<>\x00-\x20]*)$/
fn is_autolink_url(url: &str) -> bool {
    let Some(colon) = url.find(':') else {
        return false;
    };
    let scheme = &url.as_bytes()[..colon];
    (2..=32).contains(&scheme.len())
        && scheme[0].is_ascii_alphabetic()
        && scheme
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
        && !url[colon + 1..]
            .bytes()
            .any(|b| b <= 0x20 || b == b'<' || b == b'>')
}

/// markdown-it's `EMAIL_RE`: the HTML5 email grammar.
fn is_autolink_email(url: &str) -> bool {
    let Some((local, domain)) = url.split_once('@') else {
        return false;
    };
    let label = |l: &str| {
        let b = l.as_bytes();
        (1..=63).contains(&b.len())
            && b[0].is_ascii_alphanumeric()
            && b[b.len() - 1].is_ascii_alphanumeric()
            && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'-')
    };
    !local.is_empty()
        && local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_`{|}~-".contains(&b))
        && domain.split('.').all(label)
}

/// `ParserInline.parse`: one inline run to its tokens.
pub(super) fn parse(src: &str, env: &mut Env<'_>) -> Vec<Token> {
    let mut state = State::new(src, env);
    state.tokenize();
    state.balance_pairs();
    state.strikethrough_post();
    state.emphasis_post();
    state.fragments_join();
    state.tokens
}
