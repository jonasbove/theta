//! One parse: markdown-it's core chain (markdown-it/lib/rules_core/*.mjs) as
//! the original configures it, and its renderer.
//!
//! ```text
//! normalize -> block -> inline -> linkify -> smartquotes -> text_join -> drop upload refs
//! ```
//!
//! `replacements` is disabled by the original (it rewrites `--` and `...` in
//! what people typed) and is absent here.

use super::block;
use super::inline::{self, Env, Purpose, is_punct, is_white_space, unescape_all};
use super::js;
use super::linkify;
use super::mdurl;
use super::token::{Kind, Token};

/// `normalize`: one kind of line ending, and no NUL.
fn normalize(src: &str) -> String {
    src.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\0', "\u{fffd}")
}

/// Block and inline parsing only: all the mention scan needs.
fn parse_blocks_and_inlines(raw: &str, env: &mut Env<'_>) -> Vec<Token> {
    let src = normalize(raw);
    let mut tokens = block::parse(&src, &mut env.references);
    for token in &mut tokens {
        if token.kind == Kind::Inline {
            token.children = inline::parse(&token.content, env);
        }
    }
    tokens
}

/// `md.parse(raw, env)` for a render.
pub(super) fn parse(raw: &str, purpose: Purpose<'_>) -> Vec<Token> {
    let mut env = Env {
        references: block::References::new(),
        purpose,
    };
    let mut tokens = parse_blocks_and_inlines(raw, &mut env);
    for token in tokens.iter_mut().filter(|t| t.kind == Kind::Inline) {
        linkify_text(token);
    }
    // Last block first, as the original walks them; the blocks are independent.
    for token in tokens.iter_mut().rev().filter(|t| t.kind == Kind::Inline) {
        if token.content.contains(['\'', '"']) {
            smartquotes(&mut token.children);
        }
    }
    for token in tokens.iter_mut().filter(|t| t.kind == Kind::Inline) {
        text_join(&mut token.children);
        drop_upload_refs(&mut token.children);
    }
    tokens
}

/// How deep the inline markup of these tokens nests (emphasis inside
/// emphasis inside a link …).
pub(super) fn inline_depth(tokens: &[Token]) -> i32 {
    tokens
        .iter()
        .flat_map(|t| t.children.iter())
        .map(|t| t.level.max(inline_depth(std::slice::from_ref(t))))
        .max()
        .unwrap_or(0)
}

/// The mention scan (`extractMentionRefs`): the same grammar, collecting.
pub(super) fn scan(raw: &str) -> inline::Scan {
    let mut env = Env {
        references: block::References::new(),
        purpose: Purpose::Scan(inline::Scan::default()),
    };
    parse_blocks_and_inlines(raw, &mut env);
    match env.purpose {
        Purpose::Scan(found) => found,
        Purpose::Render { .. } => inline::Scan::default(),
    }
}

/// Core `linkify`: bare URLs, domains and e-mail addresses in text become
/// links. Text already inside a link is left alone.
fn linkify_text(block_token: &mut Token) {
    let linkify = linkify::get();
    if !linkify.pretest(&block_token.content) {
        return;
    }
    let tokens = &mut block_token.children;
    let mut replacements: Vec<(usize, Vec<Token>)> = Vec::new();
    let mut i = tokens.len();
    while i > 0 {
        i -= 1;
        let current = &tokens[i];
        // Skip the content of markdown links, back to the opening tag.
        if current.kind == Kind::LinkClose {
            let level = current.level;
            i = i.saturating_sub(1);
            while i > 0 && tokens[i].level != level && tokens[i].kind != Kind::LinkOpen {
                i -= 1;
            }
            continue;
        }
        if current.kind != Kind::Text || !linkify.test(&current.content) {
            continue;
        }
        let text = current.content.as_str();
        let mut links = linkify.matches(text);
        let mut level = current.level;
        let mut nodes: Vec<Token> = Vec::new();
        let mut last_pos = 0;
        // A link may not start right after an escape or entity: the escaped
        // character is not part of it, so the link would be a different one.
        if links.first().is_some_and(|l| l.index == 0)
            && i > 0
            && tokens[i - 1].kind == Kind::TextSpecial
        {
            links.remove(0);
        }
        for link in &links {
            let full_url = mdurl::normalize_link(&link.url);
            if !mdurl::validate_link(&full_url) {
                continue;
            }
            // What is shown: the text as typed, decoded, without a scheme the
            // author did not type.
            let url_text = if link.schema.is_empty() {
                let shown = mdurl::normalize_link_text(&format!("http://{}", link.text));
                shown
                    .strip_prefix("http://")
                    .map(str::to_string)
                    .unwrap_or(shown)
            } else if link.schema == "mailto:"
                && !link
                    .text
                    .get(..7)
                    .is_some_and(|p| p.eq_ignore_ascii_case("mailto:"))
            {
                let shown = mdurl::normalize_link_text(&format!("mailto:{}", link.text));
                shown
                    .strip_prefix("mailto:")
                    .map(str::to_string)
                    .unwrap_or(shown)
            } else {
                mdurl::normalize_link_text(&link.text)
            };
            if link.index > last_pos {
                nodes.push(Token::text(&text[last_pos..link.index], level));
            }
            let mut open = Token::new(Kind::LinkOpen, "a", 1);
            open.attrs.push(("href", full_url));
            open.level = level;
            level += 1;
            nodes.push(open);
            nodes.push(Token::text(url_text, level));
            level -= 1;
            let mut close = Token::new(Kind::LinkClose, "a", -1);
            close.level = level;
            nodes.push(close);
            last_pos = link.last_index;
        }
        if last_pos < text.len() {
            nodes.push(Token::text(&text[last_pos..], level));
        }
        replacements.push((i, nodes));
    }
    // Highest index first, so earlier indices stay valid.
    for (index, nodes) in replacements {
        tokens.splice(index..=index, nodes);
    }
}

/// What a quote sees next to it, read the way the original reads it: one
/// UTF-16 unit. Half a surrogate pair is neither space nor punctuation nor a
/// digit, so a character outside the BMP is stood in for by a letter.
fn neighbour(c: Option<char>) -> char {
    match c {
        Some(c) if c.len_utf16() == 1 => c,
        Some(_) => 'a',
        None => ' ',
    }
}

struct Opener {
    token: usize,
    pos: usize,
    single: bool,
    level: i32,
    /// The previous opener of the same kind of quote on the stack.
    prev_same: Option<usize>,
}

const MAX_OPENERS: usize = 1000;

/// `smartquotes`: straight quotes to “ ” ‘ ’, and a lone `'` to ’.
fn smartquotes(tokens: &mut [Token]) {
    let mut stack: Vec<Opener> = Vec::new();
    let mut head_single: Option<usize> = None;
    let mut head_double: Option<usize> = None;
    // token index -> (byte position, replacement)
    let mut replacements: Vec<(usize, usize, char)> = Vec::new();

    fn truncate(
        stack: &mut Vec<Opener>,
        single: &mut Option<usize>,
        double: &mut Option<usize>,
        length: usize,
    ) {
        while stack.len() > length {
            if let Some(item) = stack.pop() {
                if item.single {
                    *single = item.prev_same;
                } else {
                    *double = item.prev_same;
                }
            }
        }
    }

    for i in 0..tokens.len() {
        let this_level = tokens[i].level;
        // Quotes pair only within one nesting level.
        let keep = stack
            .iter()
            .rposition(|o| o.level <= this_level)
            .map_or(0, |j| j + 1);
        truncate(&mut stack, &mut head_single, &mut head_double, keep);
        if tokens[i].kind != Kind::Text {
            continue;
        }
        let text = tokens[i].content.as_str();
        let bytes = text.as_bytes();
        let max = text.len();
        let mut pos = 0;
        'quotes: while pos < max {
            let Some(found) = bytes[pos..].iter().position(|b| *b == b'\'' || *b == b'"') else {
                break;
            };
            let index = pos + found;
            let is_single = bytes[index] == b'\'';
            pos = index + 1;

            // The characters on either side, looking into neighbouring tokens
            // up to a line break.
            let last_char = if index > 0 {
                neighbour(js::char_before(text, index))
            } else {
                let mut found = ' ';
                for t in tokens[..i].iter().rev() {
                    if t.kind == Kind::Softbreak || t.kind == Kind::Hardbreak {
                        break;
                    }
                    if t.content.is_empty() {
                        continue;
                    }
                    found = neighbour(t.content.chars().next_back());
                    break;
                }
                found
            };
            let next_char = if pos < max {
                neighbour(js::char_at(text, pos))
            } else {
                let mut found = ' ';
                for t in &tokens[i + 1..] {
                    if t.kind == Kind::Softbreak || t.kind == Kind::Hardbreak {
                        break;
                    }
                    if t.content.is_empty() {
                        continue;
                    }
                    found = neighbour(t.content.chars().next());
                    break;
                }
                found
            };

            let last_punct = is_punct(last_char);
            let next_punct = is_punct(next_char);
            let last_space = is_white_space(last_char);
            let next_space = is_white_space(next_char);
            let mut can_open = !next_space && (!next_punct || last_space || last_punct);
            let mut can_close = !last_space && (!last_punct || next_space || next_punct);
            if next_char == '"' && !is_single && last_char.is_ascii_digit() {
                // 6"": inches, not a quotation.
                can_close = false;
                can_open = false;
            }
            if can_open && can_close {
                // Could be either: decide by the punctuation around it.
                can_open = last_punct;
                can_close = next_punct;
            }
            if !can_open && !can_close {
                // A quote in the middle of a word: an apostrophe.
                if is_single {
                    replacements.push((i, index, '\u{2019}'));
                }
                continue;
            }
            if can_close {
                let head = if is_single { head_single } else { head_double };
                if let Some(j) = head
                    && stack[j].level == this_level
                {
                    let (open_quote, close_quote) = if is_single {
                        ('\u{2018}', '\u{2019}')
                    } else {
                        ('\u{201c}', '\u{201d}')
                    };
                    replacements.push((i, index, close_quote));
                    replacements.push((stack[j].token, stack[j].pos, open_quote));
                    truncate(&mut stack, &mut head_single, &mut head_double, j);
                    continue 'quotes;
                }
            }
            if can_open {
                if stack.len() >= MAX_OPENERS {
                    // The original gives up on the whole run here, before
                    // applying anything.
                    return;
                }
                stack.push(Opener {
                    token: i,
                    pos: index,
                    single: is_single,
                    level: this_level,
                    prev_same: if is_single { head_single } else { head_double },
                });
                if is_single {
                    head_single = Some(stack.len() - 1);
                } else {
                    head_double = Some(stack.len() - 1);
                }
            } else if can_close && is_single {
                replacements.push((i, index, '\u{2019}'));
            }
        }
    }

    // Apply right to left within each token so byte positions stay valid.
    replacements.sort_by_key(|r| std::cmp::Reverse((r.0, r.1)));
    for (token, pos, ch) in replacements {
        let mut buf = [0u8; 4];
        tokens[token]
            .content
            .replace_range(pos..=pos, ch.encode_utf8(&mut buf));
    }
}

/// `text_join`: escapes and entities become ordinary text, and adjacent text
/// tokens become one.
fn text_join(tokens: &mut Vec<Token>) {
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    let mut carry: Option<String> = None;
    let mut iter = std::mem::take(tokens).into_iter().peekable();
    let is_text = |k: Kind| k == Kind::Text || k == Kind::TextSpecial;
    while let Some(mut token) = iter.next() {
        if token.kind == Kind::TextSpecial {
            token.kind = Kind::Text;
        }
        if let Some(prefix) = carry.take() {
            token.content.insert_str(0, &prefix);
        }
        if token.kind == Kind::Text && iter.peek().is_some_and(|next| is_text(next.kind)) {
            carry = Some(token.content);
        } else {
            out.push(token);
        }
    }
    *tokens = out;
}

fn is_upload(url: Option<&str>) -> bool {
    url.and_then(|u| u.get(..9))
        .is_some_and(|p| p.eq_ignore_ascii_case("upload://"))
}

/// `dropUploadRefsPlugin`: attachments are rows, not markdown. A body that
/// still carries a Discourse-era `upload://` image or link loses the token
/// rather than rendering a broken one.
fn drop_upload_refs(tokens: &mut Vec<Token>) {
    let mut drop_until_link_close = 0u32;
    tokens.retain(|token| {
        if drop_until_link_close > 0 {
            match token.kind {
                Kind::LinkOpen => drop_until_link_close += 1,
                Kind::LinkClose => drop_until_link_close -= 1,
                _ => {}
            }
            return false;
        }
        if token.kind == Kind::Image && is_upload(token.attr("src")) {
            return false;
        }
        if token.kind == Kind::LinkOpen && is_upload(token.attr("href")) {
            drop_until_link_close = 1;
            return false;
        }
        true
    });
}

// --- the renderer (markdown-it/lib/renderer.mjs) ---------------------------------

fn escape_html(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

fn render_attrs(attrs: &[(&'static str, String)], out: &mut String) {
    for (name, value) in attrs {
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"");
        escape_html(value, out);
        out.push('"');
    }
}

/// `renderInlineAsText`: what an image's `alt` is. Only plain text and line
/// breaks contribute.
pub(super) fn inline_as_text(tokens: &[Token]) -> String {
    let mut out = String::new();
    for token in tokens {
        match token.kind {
            Kind::Text => out.push_str(&token.content),
            Kind::Image => out.push_str(&inline_as_text(&token.children)),
            Kind::Softbreak | Kind::Hardbreak => out.push('\n'),
            _ => {}
        }
    }
    out
}

/// `renderToken`: a tag, with the line breaks between block tags that make
/// the output readable (and are part of it).
fn render_token(tokens: &[Token], idx: usize, out: &mut String) {
    let token = &tokens[idx];
    if token.hidden {
        return;
    }
    // A block tag after a hidden paragraph still starts on its own line.
    if token.block && token.nesting != -1 && idx > 0 && tokens[idx - 1].hidden {
        out.push('\n');
    }
    out.push_str(if token.nesting == -1 { "</" } else { "<" });
    out.push_str(token.tag);
    render_attrs(&token.attrs, out);
    let mut need_lf = false;
    if token.block {
        need_lf = true;
        if token.nesting == 1
            && let Some(next) = tokens.get(idx + 1)
        {
            if next.kind == Kind::Inline || next.hidden {
                // The content follows on the same line.
                need_lf = false;
            } else if next.nesting == -1 && next.tag == token.tag {
                // An empty element closes on the same line.
                need_lf = false;
            }
        }
    }
    out.push_str(if need_lf { ">\n" } else { ">" });
}

fn render_inline(tokens: &[Token], out: &mut String) {
    for (idx, token) in tokens.iter().enumerate() {
        match token.kind {
            Kind::CodeInline => {
                out.push_str("<code>");
                escape_html(&token.content, out);
                out.push_str("</code>");
            }
            Kind::Image => {
                // `alt` is the rendered children, whatever the attribute held.
                let alt = inline_as_text(&token.children);
                out.push_str("<img");
                let attrs: Vec<(&'static str, String)> = token
                    .attrs
                    .iter()
                    .map(|(n, v)| (*n, if *n == "alt" { alt.clone() } else { v.clone() }))
                    .collect();
                render_attrs(&attrs, out);
                out.push('>');
            }
            // `breaks: true`: a single newline is a <br>.
            Kind::Hardbreak | Kind::Softbreak => out.push_str("<br>\n"),
            Kind::Text | Kind::TextSpecial => escape_html(&token.content, out),
            _ => render_token(tokens, idx, out),
        }
    }
}

/// `md.renderer.render`: the token stream as (unsanitized) HTML.
pub(super) fn render(tokens: &[Token]) -> String {
    let mut out = String::new();
    for (idx, token) in tokens.iter().enumerate() {
        match token.kind {
            Kind::Inline => render_inline(&token.children, &mut out),
            Kind::CodeBlock => {
                out.push_str("<pre><code>");
                escape_html(&token.content, &mut out);
                out.push_str("</code></pre>\n");
            }
            Kind::Fence => {
                out.push_str("<pre><code");
                if let Some(lang) = fence_language(&token.info) {
                    out.push_str(" class=\"");
                    escape_html(&format!("language-{lang}"), &mut out);
                    out.push('"');
                }
                out.push('>');
                escape_html(&token.content, &mut out);
                out.push_str("</code></pre>\n");
            }
            _ => render_token(tokens, idx, &mut out),
        }
    }
    out
}

/// The first word of a fence's info string, as the renderer reads it; `None`
/// when the info string is blank.
pub(super) fn fence_language(info: &str) -> Option<String> {
    if info.is_empty() {
        return None;
    }
    let unescaped = unescape_all(info);
    let info = js::trim(&unescaped);
    if info.is_empty() {
        return None;
    }
    Some(
        js::split_spaces(info)
            .first()
            .copied()
            .unwrap_or("")
            .to_string(),
    )
}
