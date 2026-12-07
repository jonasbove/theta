//! `@[42]` in plain text: what a notification says out loud. Ported from
//! `backend/src/modules/content/mention-text.ts`.
//!
//! A notification's excerpt is cut from the RAW body, which still holds the
//! id form, so every mail, push and bell row would read "@[181] hej". These
//! find the ids for one batched lookup and rewrite the tokens to names.
//!
//! The original uses a regex with a lookbehind here and a parser rule in the
//! renderer, on purpose: this works on an already flattened excerpt, where
//! there is no markup left for a parser to respect. The word-start guard is
//! kept, because that one is about the text.

use super::inline::mention_shown;
use super::js;
use std::collections::{HashMap, HashSet};

/// One `@[…]` token in a text.
pub(super) struct MentionToken<'a> {
    pub start: usize,
    pub end: usize,
    /// The digits; `None` for `@[alle]`.
    pub id: Option<&'a str>,
    pub label: Option<&'a str>,
}

/// Every match of
/// `/(?<![\w@])@\[(?:(\d{1,16})(?:\|([^|\]\n]{1,80}))?|alle)\]/g`
/// (`MENTION_TOKEN_IN_TEXT`), or of `MENTION_IN_TEXT` when `alle` is off.
///
/// THE GUARD LOOKS BEHIND AT THE ORIGINAL TEXT, so back-to-back mentions
/// (`@[1]@[2]`) both match: the `]` before the second `@` is not a word
/// character.
pub(super) fn mention_tokens(text: &str, alle: bool) -> Vec<MentionToken<'_>> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'@'
            || bytes.get(i + 1) != Some(&b'[')
            || (i > 0 && (js::is_word_byte(bytes[i - 1]) || bytes[i - 1] == b'@'))
        {
            i += 1;
            continue;
        }
        let inner = i + 2;
        if alle && text[inner..].starts_with("alle]") {
            let end = inner + 5;
            out.push(MentionToken {
                start: i,
                end,
                id: None,
                label: None,
            });
            i = end;
            continue;
        }
        let digits = bytes[inner..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        let mut end = None;
        let mut label = None;
        if (1..=16).contains(&digits) {
            let after = inner + digits;
            match bytes.get(after) {
                Some(b']') => end = Some(after + 1),
                Some(b'|') => {
                    let rest = &text[after + 1..];
                    let len = rest.find(['|', ']', '\n']).unwrap_or(rest.len());
                    if rest.as_bytes().get(len) == Some(&b']')
                        && (1..=80).contains(&js::utf16_len(&rest[..len]))
                    {
                        label = Some(&rest[..len]);
                        end = Some(after + 1 + len + 1);
                    }
                }
                _ => {}
            }
        }
        match end {
            Some(end) => {
                out.push(MentionToken {
                    start: i,
                    end,
                    id: Some(&text[inner..inner + digits]),
                    label,
                });
                i = end;
            }
            None => i += 1,
        }
    }
    out
}

/// `Number(digits)` when it is a safe, positive integer.
fn safe_id(digits: &str) -> Option<i64> {
    digits
        .parse::<i64>()
        .ok()
        .filter(|id| (1..=9_007_199_254_740_991).contains(id))
}

/// `mentionIdsInText`: every user id these texts mention, de-duplicated, in
/// order of first appearance.
pub(super) fn mention_ids_in_text<'a>(texts: impl IntoIterator<Item = &'a str>) -> Vec<i64> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    for text in texts {
        for token in mention_tokens(text, false) {
            if let Some(id) = token.id.and_then(safe_id)
                && seen.insert(id)
            {
                ids.push(id);
            }
        }
    }
    ids
}

/// `applyMentionLabels`: `"@[42] hej"` -> `"@Anna Nielsen hej"`, a trimmed
/// `@[42|Anna]` -> `"@Anna"` by the renderer's own rule, `@[alle]` ->
/// `"@alle"`. An id with no label is left alone, exactly as the post body
/// leaves it: inventing a name for a deleted account would make the mail
/// say something the page does not.
pub(super) fn apply_mention_labels(text: &str, labels: &HashMap<i64, String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    // One pass over the original text: a second pass would judge its word
    // boundaries against the first pass's output.
    for token in mention_tokens(text, true) {
        out.push_str(&text[copied..token.start]);
        match token.id {
            None => out.push_str("@alle"),
            Some(digits) => match digits.parse::<i64>().ok().and_then(|id| labels.get(&id)) {
                Some(label) => {
                    out.push('@');
                    out.push_str(&mention_shown(label, token.label));
                }
                None => out.push_str(&text[token.start..token.end]),
            },
        }
        copied = token.end;
    }
    out.push_str(&text[copied..]);
    out
}
