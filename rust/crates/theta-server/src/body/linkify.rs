//! Bare links: `linkify-it` 5 as markdown-it configures it for Theta
//! (`md.linkify.tlds(LINKIFY_TLDS, false)`, default options and schemas).
//!
//! linkify-it is a handful of large regular expressions assembled from parts
//! (linkify-it/lib/re.mjs, index.mjs). They are assembled the same way here,
//! from the same parts, and run by `fancy-regex`, a backtracking engine with
//! the lookahead they need and the same leftmost, greedy semantics.
//!
//! What differs from the JavaScript source, and why it is the same language:
//!
//! - The Unicode classes come from `tables.rs` (generated from uc.micro), as
//!   one character class each. The original spells an astral code point as a
//!   surrogate pair in an alternation; here it is one `char`.
//! - JS `.` excludes line terminators. Everywhere linkify-it uses it, it is
//!   under a lookahead that already excludes separators and controls, so
//!   `(?!X).` becomes the negated class `[^X]`.
//! - The `i` flag is spelled out per ASCII letter. Rust's `(?i)` folds by
//!   Unicode (`k` would match the Kelvin sign); JS's does not.
//! - `\d` is `[0-9]`.
//! - The optional user-info part (`src_auth`) is matched by hand
//!   (`auth_len`): its `{1,50}` counts UTF-16 units, which a regex over
//!   `char`s cannot. It can only ever be "everything up to the first `@`",
//!   so taking it or not is two anchored attempts, in the regex's order.

use super::js;
use super::tables;
use fancy_regex::Regex;
use std::sync::OnceLock;

/// `LINKIFY_TLDS` in markdown.ts, `dk` included.
const TLDS: &[&str] = &[
    "com", "net", "org", "io", "onion", "co", "tv", "ru", "cn", "us", "uk", "me", "de", "fr", "fi",
    "gov", "dk",
];

pub(super) struct Match {
    /// `http:`, `mailto:`, `//`, or empty for a fuzzy link (lower-cased).
    pub schema: String,
    pub index: usize,
    pub last_index: usize,
    /// The text as written.
    pub text: String,
    /// The text with the scheme a fuzzy match implies.
    pub url: String,
}

pub(super) struct Linkify {
    /// `schema_test` and `schema_search`: one pattern, used both ways.
    schema: Regex,
    schema_at_start: Regex,
    pretest: Regex,
    host_fuzzy_test: Regex,
    link_no_ip_fuzzy: Regex,
    email_fuzzy: Regex,
    http: Regex,
    no_http: Regex,
    mailto: Regex,
}

/// How many backtracking steps one regex call may take. The original's
/// engine has no such bound; a text that needs more than this is one the
/// port declines to render (`gave_up`), so the caller lets the original
/// answer, rather than one it renders differently.
const BACKTRACK_LIMIT: usize = 20_000_000;

thread_local! {
    /// Set when a regex call on this thread ran out of steps.
    static GAVE_UP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Did any linkify call on this thread give up since the last time this was
/// asked? Taking the answer clears the mark. (A thread-local rather than a
/// `Result` through every rule: the matcher is called from deep inside the
/// inline parser, whose rules answer "matched or not" as the original's do.)
pub(super) fn take_gave_up() -> bool {
    GAVE_UP.with(|flag| flag.replace(false))
}

/// A regex result, with "ran out of steps" recorded rather than read as
/// "no match".
fn found<T>(result: Result<Option<T>, fancy_regex::Error>) -> Option<T> {
    result.unwrap_or_else(|_| {
        GAVE_UP.with(|flag| flag.set(true));
        None
    })
}

fn is_match(re: &Regex, text: &str) -> bool {
    found(re.is_match(text).map(|m| m.then_some(()))).is_some()
}

/// A table of ranges as the inside of a character class.
fn class(table: &[(u32, u32)]) -> String {
    let mut out = String::new();
    for &(lo, hi) in table {
        if lo == hi {
            out.push_str(&format!("\\x{{{lo:x}}}"));
        } else {
            out.push_str(&format!("\\x{{{lo:x}}}-\\x{{{hi:x}}}"));
        }
    }
    out
}

/// A literal, ASCII letters matching either case.
fn ci(word: &str) -> String {
    let mut out = String::new();
    for c in word.chars() {
        if c.is_ascii_alphabetic() {
            out.push('[');
            out.push(c.to_ascii_lowercase());
            out.push(c.to_ascii_uppercase());
            out.push(']');
        } else if c.is_ascii_alphanumeric() {
            out.push(c);
        } else {
            out.push('\\');
            out.push(c);
        }
    }
    out
}

fn compile(pattern: &str) -> Regex {
    // INFALLIBLE: the patterns are constants assembled above; one that did
    // not compile would fail every test in this module.
    #[allow(clippy::expect_used)]
    let regex = fancy_regex::RegexBuilder::new(pattern)
        .backtrack_limit(BACKTRACK_LIMIT)
        .build()
        .expect("a linkify pattern compiles");
    regex
}

impl Linkify {
    fn new() -> Self {
        // lib/re.mjs, in its order and with its names.
        let z = class(tables::Z);
        let p = class(tables::P);
        let cc = class(tables::CC);
        let zpcc = format!("[{z}{p}{cc}]");
        let zcc = format!("{z}{cc}"); // always used inside a class
        let seps = "><\u{ff5c}"; // text_separators, likewise
        let pseudo_letter = format!("[^{seps}{z}{p}{cc}]");
        let port = "(?::(?:6(?:[0-4][0-9]{3}|5(?:[0-4][0-9]{2}|5(?:[0-2][0-9]|3[0-5])))|[1-5]?[0-9]{1,4}))?";
        let host_terminator = format!(r"(?=\z|[{seps}]|{zpcc})(?!-|_|:[0-9]|\.-|\.(?!\z|{zpcc}))");
        let path = format!(
            concat!(
                "(?:",
                "[/?#]",
                "(?:",
                r#"[^{zcc}{seps}()\[\]{{}}.,"'?!\-;]|"#,
                r"\[[^{zcc}\]]*\]|",
                r"\([^{zcc})]*\)|",
                r"\{{[^{zcc}}}]*\}}|",
                r#""[^{zcc}"]+"|"#,
                r"'[^{zcc}']+'|",
                r"'(?={pl}|[-])|",
                r"\.{{2,}}[a-zA-Z0-9%/&]|",
                r"\.(?![{zcc}.]|\z)|",
                r"\-+|",
                r",(?![{zcc}]|\z)|",
                r";(?![{zcc}]|\z)|",
                r"!+(?![{zcc}!]|\z)|",
                r"\?(?![{zcc}?]|\z)",
                ")+",
                r"|/",
                ")?"
            ),
            zcc = zcc,
            seps = seps,
            pl = pseudo_letter
        );
        let email_name = r#"[\-;:&=+$,.a-zA-Z0-9_][\-;:&=+$,".a-zA-Z0-9_]{0,63}"#;
        let xn = r"[xX][nN]--[a-zA-Z0-9\-]{1,59}";
        let domain_root = format!("(?:{xn}|{pseudo_letter}{{1,63}})");
        let domain = format!(
            "(?:{xn}|(?:{pl})|(?:{pl}(?:-|{pl}){{0,61}}{pl}))",
            pl = pseudo_letter
        );
        let host = format!(r"(?:(?:(?:{domain})\.)*{domain})");
        // `tlds(list, false)` replaces the defaults, two-letter ones included.
        let tlds = TLDS
            .iter()
            .map(|t| ci(t))
            .chain([xn.to_string()])
            .collect::<Vec<_>>()
            .join("|");
        let host_no_ip_fuzzy = format!(r"(?:(?:(?:{domain})\.)+(?:{tlds}))");
        let ip4 = r"(?:(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)";
        let host_fuzzy = format!("(?:{ip4}|{host_no_ip_fuzzy})");
        let host_strict = format!("{host}{host_terminator}");
        let host_fuzzy_strict = format!("{host_fuzzy}{host_terminator}");
        let host_port_strict = format!("{host}{port}{host_terminator}");
        let host_port_no_ip_fuzzy_strict = format!("{host_no_ip_fuzzy}{port}{host_terminator}");
        let host_fuzzy_test = format!(
            r"{localhost}|{www}\.|\.[0-9]{{1,3}}\.|(?:\.(?:{tlds})(?:{zpcc}|>|\z))",
            localhost = ci("localhost"),
            www = ci("www")
        );
        let email_fuzzy = format!(r#"(^|[{seps}]|"|\(|[{zcc}])({email_name}@{host_fuzzy_strict})"#);
        let link_no_ip_fuzzy = format!(
            r"(^|(?![.:/\-_@])(?:[$+<=>^`|\x{{ff5c}}]|{zpcc}))((?![$+<=>^`|\x{{ff5c}}]){host_port_no_ip_fuzzy_strict}{path})"
        );

        // index.mjs `compile`: the schemas in the order they are declared.
        let slist = ["http:", "https:", "ftp:", "//", "mailto:"]
            .iter()
            .map(|s| ci(s))
            .collect::<Vec<_>>()
            .join("|");
        let schema = format!(r"(^|(?!_)(?:[{seps}]|{zpcc}))({slist})");

        Self {
            schema: compile(&schema),
            schema_at_start: compile(&format!("^{schema}")),
            pretest: compile(&format!("({schema})|({host_fuzzy_test})|@")),
            host_fuzzy_test: compile(&host_fuzzy_test),
            link_no_ip_fuzzy: compile(&link_no_ip_fuzzy),
            email_fuzzy: compile(&email_fuzzy),
            http: compile(&format!(r"^{host_port_strict}{path}")),
            no_http: compile(&format!(
                r"^(?:{localhost}|(?:(?:{domain})\.)+{domain_root}){port}{host_terminator}{path}",
                localhost = ci("localhost")
            )),
            mailto: compile(&format!("^{email_name}@{host_strict}")),
        }
    }

    /// How long a link with `schema` is at `pos` (just past the schema), or 0.
    fn test_schema_at(&self, text: &str, schema: &str, pos: usize) -> usize {
        let tail = &text[pos..];
        match schema.to_ascii_lowercase().as_str() {
            // `^\/\/` + auth + host + port + path
            "http:" | "https:" | "ftp:" => match tail.strip_prefix("//") {
                Some(rest) => match after_auth(&self.http, rest) {
                    0 => 0,
                    len => 2 + len,
                },
                None => 0,
            },
            "//" => {
                let found = after_auth(&self.no_http, tail);
                // Not after `:` (the tail of `http://`) or `/` (`///`).
                if found > 0 && pos >= 3 && matches!(text.as_bytes()[pos - 3], b':' | b'/') {
                    return 0;
                }
                found
            }
            "mailto:" => found(self.mailto.find(tail)).map_or(0, |m| m.end()),
            _ => 0,
        }
    }

    /// Might `text` hold a link at all? A cheap filter.
    pub(super) fn pretest(&self, text: &str) -> bool {
        is_match(&self.pretest, text)
    }

    /// `(index, last_index)` of every non-overlapping match of `re`, as
    /// `m.index + m[1].length` and `m.index + m[0].length`.
    fn each(re: &Regex, text: &str) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut from = 0;
        while from <= text.len() {
            let Some(caps) = found(re.captures_from_pos(text, from)) else {
                break;
            };
            let (Some(whole), Some(lead)) = (caps.get(0), caps.get(1)) else {
                break;
            };
            out.push((lead.end(), whole.end()));
            // The patterns cannot match empty: group 2 never is.
            from = whole.end().max(from + 1);
            while from < text.len() && !text.is_char_boundary(from) {
                from += 1;
            }
        }
        out
    }

    /// Does `text` hold a link?
    pub(super) fn test(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        if is_match(&self.schema, text) {
            for (index, end) in Self::each(&self.schema, text) {
                if self.test_schema_at(text, &text[index..end], end) > 0 {
                    return true;
                }
            }
        }
        if is_match(&self.host_fuzzy_test, text) && is_match(&self.link_no_ip_fuzzy, text) {
            return true;
        }
        text.contains('@') && is_match(&self.email_fuzzy, text)
    }

    fn make(text: &str, schema: &str, index: usize, last_index: usize) -> Match {
        let raw = &text[index..last_index];
        let schema = schema.to_ascii_lowercase();
        // `normalize`
        let url = if schema.is_empty() {
            format!("http://{raw}")
        } else if schema == "mailto:" && !has_mailto_prefix(raw) {
            format!("mailto:{raw}")
        } else {
            raw.to_string()
        };
        Match {
            schema,
            index,
            last_index,
            text: raw.to_string(),
            url,
        }
    }

    /// Every link in `text`, in order, none overlapping.
    pub(super) fn matches(&self, text: &str) -> Vec<Match> {
        if text.is_empty() {
            return Vec::new();
        }
        // Three kinds of candidate, each in source order.
        let mut schemed: Vec<(usize, usize, &str)> = Vec::new();
        if is_match(&self.schema, text) {
            for (index, end) in Self::each(&self.schema, text) {
                let len = self.test_schema_at(text, &text[index..end], end);
                if len > 0 {
                    schemed.push((index, end + len, &text[index..end]));
                }
            }
        }
        let fuzzy_links: Vec<(usize, usize, &str)> = Self::each(&self.link_no_ip_fuzzy, text)
            .into_iter()
            .map(|(index, end)| (index, end, ""))
            .collect();
        let fuzzy_emails: Vec<(usize, usize, &str)> = Self::each(&self.email_fuzzy, text)
            .into_iter()
            .map(|(index, end)| (index, end, "mailto:"))
            .collect();

        // Merge: the earliest start wins, then the longest; on a full tie a
        // schemed link beats an email beats a fuzzy link.
        let lists = [schemed, fuzzy_emails, fuzzy_links];
        let mut next = [0usize; 3];
        let mut out = Vec::new();
        let mut last_index = 0;
        loop {
            let mut best: Option<usize> = None;
            for (which, list) in lists.iter().enumerate() {
                let Some(candidate) = list.get(next[which]) else {
                    continue;
                };
                best = match best {
                    None => Some(which),
                    Some(b) => {
                        let a = lists[b][next[b]];
                        let keep_a = if a.0 != candidate.0 {
                            a.0 < candidate.0
                        } else {
                            a.1 >= candidate.1
                        };
                        Some(if keep_a { b } else { which })
                    }
                };
            }
            let Some(which) = best else { break };
            let (index, end, schema) = lists[which][next[which]];
            next[which] += 1;
            if index < last_index {
                continue;
            }
            out.push(Self::make(text, schema, index, end));
            last_index = end;
        }
        out
    }

    /// The link `text` starts with, if it starts with a schemed one.
    pub(super) fn match_at_start(&self, text: &str) -> Option<Match> {
        if text.is_empty() {
            return None;
        }
        let caps = found(self.schema_at_start.captures(text))?;
        let (whole, lead, schema) = (caps.get(0)?, caps.get(1)?, caps.get(2)?);
        let len = self.test_schema_at(text, schema.as_str(), whole.end());
        (len > 0).then(|| Self::make(text, schema.as_str(), lead.end(), whole.end() + len))
    }
}

/// `/^mailto:/i`
pub(super) fn has_mailto_prefix(s: &str) -> bool {
    s.get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("mailto:"))
}

/// `src_auth`, `(?:(?:(?!Z|Cc|[@/\[\]()]).){1,50}@)?`: the length of a
/// user-info part at the start of `s`, `@` included, if there is one.
fn auth_len(s: &str) -> Option<usize> {
    let at = s.find('@')?;
    let user = &s[..at];
    let ok = (1..=50).contains(&js::utf16_len(user))
        && !user.chars().any(|c| {
            matches!(c, '/' | '[' | ']' | '(' | ')')
                || js::in_ranges(tables::Z, c)
                || js::in_ranges(tables::CC, c)
        });
    ok.then_some(at + 1)
}

/// `{auth}{rest}` anchored at the start of `s`: with the user-info part if
/// that leads to a match, without it otherwise, as the regex would try them.
fn after_auth(rest: &Regex, s: &str) -> usize {
    let len = |s: &str| found(rest.find(s)).map_or(0, |m| m.end());
    if let Some(auth) = auth_len(s) {
        let matched = len(&s[auth..]);
        if matched > 0 {
            return auth + matched;
        }
    }
    len(s)
}

/// The one instance: the patterns are constants and costly to compile.
pub(super) fn get() -> &'static Linkify {
    static LINKIFY: OnceLock<Linkify> = OnceLock::new();
    LINKIFY.get_or_init(Linkify::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regex_that_runs_out_of_steps_is_recorded_not_read_as_no_match() {
        let tiny = fancy_regex::RegexBuilder::new(r"(?:a+)+(?=b)c")
            .backtrack_limit(10)
            .build()
            .expect("compiles");
        take_gave_up();
        assert!(!is_match(&tiny, &"a".repeat(64)));
        assert!(take_gave_up(), "the step limit was hit, and that was noted");
        assert!(!take_gave_up(), "taking the mark clears it");
    }

    #[test]
    fn schemed_fuzzy_and_email_links_are_found_in_order() {
        let found: Vec<(String, String)> = get()
            .matches("se https://a.dk/x, b.dk og c@d.dk.")
            .into_iter()
            .map(|m| (m.schema, m.url))
            .collect();
        assert_eq!(
            found,
            [
                ("https:".to_string(), "https://a.dk/x".to_string()),
                (String::new(), "http://b.dk".to_string()),
                ("mailto:".to_string(), "mailto:c@d.dk".to_string()),
            ]
        );
    }
}
