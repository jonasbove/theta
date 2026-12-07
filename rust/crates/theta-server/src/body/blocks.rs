//! A body as structured blocks. Ported from `backend/src/lib/body-blocks.ts`.
//!
//! Blocks are the third form of a body, beside its raw text and its HTML:
//! the same parse, as data, for a client that should not have to parse and
//! sanitise markup. They are built from the TOKEN STREAM of the one parse
//! that also produces `body_html`, never from the HTML, and stored beside it
//! (`posts.body_blocks`, `messages.body_blocks`, `events.description_blocks`).
//! The wire contract is `backend/src/schemas/body-blocks.ts`.
//!
//! The field order of these types is the key order the original writes, and
//! is part of what is stored: `serde_json::to_string` of a `Vec<Block>` is
//! `JSON.stringify(bodyBlocks)`.

use super::core::{fence_language, inline_as_text};
use super::js;
use super::sanitize;
use super::token::{Kind, Token};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Inline {
    Text {
        text: String,
    },
    Strong {
        content: Vec<Inline>,
    },
    Em {
        content: Vec<Inline>,
    },
    Strike {
        content: Vec<Inline>,
    },
    Underline {
        content: Vec<Inline>,
    },
    Code {
        text: String,
    },
    Link {
        href: String,
        content: Vec<Inline>,
    },
    /// `user_id: None` is the group-wide `@alle`; `name` is shown after the `@`.
    Mention {
        #[serde(rename = "userId")]
        user_id: Option<i64>,
        name: String,
    },
    /// A group CUSTOM emoji. Unicode emoji are plain text.
    Emoji {
        shortcode: String,
        url: String,
    },
    Break,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Block {
    Paragraph {
        content: Vec<Inline>,
    },
    Heading {
        level: u8,
        content: Vec<Inline>,
    },
    List {
        ordered: bool,
        /// Present only when an ordered list does not start at 1.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start: Option<u64>,
        items: Vec<Vec<Block>>,
    },
    Blockquote {
        blocks: Vec<Block>,
    },
    Code {
        lang: Option<String>,
        text: String,
    },
    Rule,
    Image {
        src: String,
        alt: String,
        /// The link the image is the content of: a clickable picture.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        href: Option<String>,
    },
}

/// THE CONTRACT'S URL RULE: one of `schemes`, or a site-relative path (one
/// leading `/`, never `//`). Stricter than the sanitizer, which also lets
/// `www.x.dk`, `#frag` and `?q=1` through as relative: a native client has
/// no page to resolve those against, and renders a block's `href` with no
/// sanitizer in between.
fn allowed_url(url: &str, schemes: &[&str]) -> bool {
    // /^([a-z][a-z0-9+.-]*):/i
    let scheme_len = url
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
        .count();
    if scheme_len > 0
        && url.as_bytes()[0].is_ascii_alphabetic()
        && url.as_bytes().get(scheme_len) == Some(&b':')
    {
        return schemes.contains(&url[..scheme_len].to_ascii_lowercase().as_str());
    }
    url.starts_with('/') && !url.starts_with("//")
}

#[derive(Clone, PartialEq)]
enum Wrap {
    Strong,
    Em,
    Strike,
    Underline,
    Link(String),
}

/// A node while an inline run is being built: wrappers hold their content by
/// list id, so a wrapper can be closed and reopened around a lifted image.
enum Node {
    Leaf(Inline),
    Image(Block),
    Wrapper(Wrap, usize),
}

/// The same tree, resolved, with the marks `lift` left on wrapper halves.
enum Built {
    Leaf(Inline),
    Image(Block),
    Wrapper {
        wrap: Wrap,
        content: Vec<Built>,
        cut_start: bool,
        cut_end: bool,
    },
}

struct Run {
    /// Node lists; list 0 is the top level.
    lists: Vec<Vec<Node>>,
    /// The list the next node goes into, per open frame. A TRANSPARENT frame
    /// (a styling span, a link whose URL is refused) repeats its parent's
    /// list, so its content lands one level up and its close still pops.
    stack: Vec<usize>,
    /// What each frame wraps; `None` for a transparent one.
    wrappers: Vec<Option<Wrap>>,
    /// The open links' hrefs, innermost last (`""` for one refused).
    links: Vec<String>,
    /// Lists that are the half of a wrapper before / after a lifted image.
    cut_end: HashSet<usize>,
    cut_start: HashSet<usize>,
}

impl Run {
    fn top(&self) -> usize {
        self.stack.last().copied().unwrap_or(0)
    }

    fn push(&mut self, node: Inline) {
        let top = self.top();
        if let Inline::Text { text } = &node
            && let Some(Node::Leaf(Inline::Text { text: last })) = self.lists[top].last_mut()
        {
            last.push_str(text);
            return;
        }
        self.lists[top].push(Node::Leaf(node));
    }

    fn open(&mut self, wrap: Wrap) {
        self.lists.push(Vec::new());
        let content = self.lists.len() - 1;
        let top = self.top();
        self.lists[top].push(Node::Wrapper(wrap.clone(), content));
        self.stack.push(content);
        self.wrappers.push(Some(wrap));
    }

    fn transparent(&mut self) {
        self.stack.push(self.top());
        self.wrappers.push(None);
    }

    fn close(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
            self.wrappers.pop();
        }
    }

    /// An image in the MIDDLE of a link or emphasis: the wrappers close
    /// before it, it goes to the top level, and they reopen after it, so the
    /// words on either side keep their order and their styling.
    fn lift(&mut self, image: Block) {
        self.lists[0].push(Node::Image(image));
        let mut parent = 0;
        for d in 1..self.stack.len() {
            if let Some(wrap) = self.wrappers[d].clone() {
                self.cut_end.insert(self.stack[d]);
                self.lists.push(Vec::new());
                let reopened = self.lists.len() - 1;
                self.cut_start.insert(reopened);
                self.lists[parent].push(Node::Wrapper(wrap, reopened));
                parent = reopened;
            }
            self.stack[d] = parent;
        }
    }

    fn build(&mut self, list: usize) -> Vec<Built> {
        std::mem::take(&mut self.lists[list])
            .into_iter()
            .map(|node| match node {
                Node::Leaf(inline) => Built::Leaf(inline),
                Node::Image(block) => Built::Image(block),
                Node::Wrapper(wrap, content) => Built::Wrapper {
                    wrap,
                    cut_start: self.cut_start.contains(&content),
                    cut_end: self.cut_end.contains(&content),
                    content: self.build(content),
                },
            })
            .collect()
    }
}

/// An inline run as nodes, with every markdown IMAGE at the top level for
/// `hoist` to split the enclosing block on. An image whose `src` the URL
/// rule refuses is its alt text.
fn inlines(children: &[Token]) -> Vec<Built> {
    let mut run = Run {
        lists: vec![Vec::new()],
        stack: vec![0],
        wrappers: vec![None],
        links: Vec::new(),
        cut_end: HashSet::new(),
        cut_start: HashSet::new(),
    };
    let mut i = 0;
    while i < children.len() {
        let t = &children[i];
        match t.kind {
            Kind::Softbreak | Kind::Hardbreak => run.push(Inline::Break),
            Kind::CodeInline => run.push(Inline::Code {
                text: t.content.clone(),
            }),
            Kind::StrongOpen => run.open(Wrap::Strong),
            Kind::EmOpen => run.open(Wrap::Em),
            Kind::SOpen => run.open(Wrap::Strike),
            Kind::InsOpen => run.open(Wrap::Underline),
            Kind::LinkOpen => {
                if let Some(user_id) = t.attr("data-user-id") {
                    // The mention rule's own triple: link_open, "@Label", link_close.
                    let label = children.get(i + 1).map_or("", |n| n.content.as_str());
                    run.push(Inline::Mention {
                        user_id: user_id.parse().ok(),
                        name: label.strip_prefix('@').unwrap_or(label).to_string(),
                    });
                    i += 2;
                } else {
                    let href = t.attr("href").unwrap_or("");
                    if allowed_url(href, &["http", "https", "mailto"]) {
                        run.links.push(href.to_string());
                        run.open(Wrap::Link(href.to_string()));
                    } else {
                        run.links.push(String::new());
                        run.transparent();
                    }
                }
            }
            Kind::SpanOpen => {
                if t.attr("data-mention-all").is_some() {
                    run.push(Inline::Mention {
                        user_id: None,
                        name: "alle".to_string(),
                    });
                    i += 2;
                } else {
                    // `theta-bot-address`: styling of a DM greeting, not structure.
                    run.transparent();
                }
            }
            Kind::LinkClose => {
                run.links.pop();
                run.close();
            }
            Kind::StrongClose | Kind::EmClose | Kind::SClose | Kind::InsClose | Kind::SpanClose => {
                run.close();
            }
            Kind::Image => {
                let src = t.attr("src").unwrap_or("");
                if t.attr("class") == Some("theta-emoji") {
                    // /^:|:$/g
                    let shortcode = t.content.strip_prefix(':').unwrap_or(&t.content);
                    let shortcode = shortcode.strip_suffix(':').unwrap_or(shortcode);
                    run.push(Inline::Emoji {
                        shortcode: shortcode.to_string(),
                        url: src.to_string(),
                    });
                } else {
                    let alt = inline_as_text(&t.children);
                    if allowed_url(src, &["http", "https"]) {
                        let href = run.links.last().filter(|h| !h.is_empty()).cloned();
                        run.lift(Block::Image {
                            src: src.to_string(),
                            alt,
                            href,
                        });
                    } else if !alt.is_empty() {
                        run.push(Inline::Text { text: alt });
                    }
                }
            }
            // Text, and anything a future rule adds: its words survive as
            // text rather than vanish.
            _ => {
                if !t.content.is_empty() {
                    run.push(Inline::Text {
                        text: t.content.clone(),
                    });
                }
            }
        }
        i += 1;
    }
    run.build(0)
}

fn is_glue(node: Option<&Inline>) -> bool {
    match node {
        Some(Inline::Break) => true,
        Some(Inline::Text { text }) => js::trim(text).is_empty(),
        _ => false,
    }
}

/// Resolve wrappers to `Inline`s, dropping those left empty by an image
/// lifted out of them. At a CUT the line breaks and the space were glue
/// around the picture and go; the wrapper's outer edges are the author's and
/// stay.
fn prune(nodes: Vec<Built>) -> Vec<Inline> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Built::Leaf(inline) => out.push(inline),
            // Images are hoisted before this is called.
            Built::Image(_) => {}
            Built::Wrapper {
                wrap,
                content,
                cut_start,
                cut_end,
            } => {
                let mut content = prune(content);
                if cut_start {
                    let glue = content.iter().take_while(|n| is_glue(Some(n))).count();
                    content.drain(..glue);
                    if let Some(Inline::Text { text }) = content.first_mut() {
                        *text = js::trim_start(text).to_string();
                    }
                }
                if cut_end {
                    while is_glue(content.last()) {
                        content.pop();
                    }
                    if let Some(Inline::Text { text }) = content.last_mut() {
                        *text = js::trim_end(text).to_string();
                    }
                }
                if content.is_empty() {
                    continue;
                }
                out.push(match wrap {
                    Wrap::Strong => Inline::Strong { content },
                    Wrap::Em => Inline::Em { content },
                    Wrap::Strike => Inline::Strike { content },
                    Wrap::Underline => Inline::Underline { content },
                    Wrap::Link(href) => Inline::Link { href, content },
                });
            }
        }
    }
    out
}

/// A paragraph (or heading) with images in it -> the paragraph split around
/// each image. `image` is a BLOCK in the contract because that is how a
/// client lays one out; markdown puts it inline.
fn hoist(nodes: Vec<Built>, wrap: impl Fn(Vec<Inline>) -> Block, out: &mut Vec<Block>) {
    let split = nodes.iter().any(|n| matches!(n, Built::Image(_)));
    let mut run: Vec<Built> = Vec::new();
    let flush = |run: &mut Vec<Built>, split: bool, out: &mut Vec<Block>| {
        let mut content = prune(std::mem::take(run));
        if split {
            // The line breaks at a split were glue around the image.
            let breaks = content
                .iter()
                .take_while(|n| matches!(n, Inline::Break))
                .count();
            content.drain(..breaks);
            while matches!(content.last(), Some(Inline::Break)) {
                content.pop();
            }
        }
        // Never an empty paragraph: nothing, or only whitespace, is no block.
        let has_content = content.iter().any(|n| match n {
            Inline::Text { text } => !js::trim(text).is_empty(),
            _ => true,
        });
        if has_content {
            out.push(wrap(content));
        }
    };
    for node in nodes {
        match node {
            Built::Image(image) => {
                flush(&mut run, true, out);
                out.push(image);
            }
            other => run.push(other),
        }
    }
    flush(&mut run, split, out);
}

struct Walker<'a> {
    tokens: &'a [Token],
    i: usize,
}

impl Walker<'_> {
    /// `*_open`, then the `inline` token, then `*_close`.
    fn content(&mut self) -> Vec<Built> {
        let children = self
            .tokens
            .get(self.i)
            .map_or(&[][..], |t| t.children.as_slice());
        self.i += 2;
        inlines(children)
    }

    fn until(&mut self, close: Option<Kind>) -> Vec<Block> {
        let mut out = Vec::new();
        while self.i < self.tokens.len() {
            let t = &self.tokens[self.i];
            self.i += 1;
            if Some(t.kind) == close {
                return out;
            }
            match t.kind {
                Kind::ParagraphOpen => {
                    let nodes = self.content();
                    hoist(nodes, |content| Block::Paragraph { content }, &mut out);
                }
                Kind::HeadingOpen => {
                    let level = t.tag[1..].parse().unwrap_or(1);
                    let nodes = self.content();
                    hoist(nodes, |content| Block::Heading { level, content }, &mut out);
                }
                Kind::BulletListOpen | Kind::OrderedListOpen => {
                    let ordered = t.kind == Kind::OrderedListOpen;
                    let mut items = Vec::new();
                    while self
                        .tokens
                        .get(self.i)
                        .is_some_and(|n| n.kind == Kind::ListItemOpen)
                    {
                        self.i += 1;
                        items.push(self.until(Some(Kind::ListItemClose)));
                    }
                    self.i += 1; // the list's own close
                    let start: u64 = t.attr("start").and_then(|s| s.parse().ok()).unwrap_or(1);
                    out.push(Block::List {
                        ordered,
                        start: (ordered && start != 1).then_some(start),
                        items,
                    });
                }
                Kind::BlockquoteOpen => {
                    let blocks = self.until(Some(Kind::BlockquoteClose));
                    out.push(Block::Blockquote { blocks });
                }
                Kind::Fence | Kind::CodeBlock => {
                    // The renderer's own reading of the info string, so
                    // `lang` is exactly the `language-*` class in `body_html`.
                    let lang = if t.kind == Kind::Fence {
                        fence_language(&t.info)
                    } else {
                        None
                    };
                    let text = t
                        .content
                        .strip_suffix('\n')
                        .unwrap_or(&t.content)
                        .to_string();
                    out.push(Block::Code { lang, text });
                }
                Kind::Hr => out.push(Block::Rule),
                _ => {}
            }
        }
        out
    }
}

/// The token stream of one body -> its blocks.
pub(super) fn to_blocks(tokens: &[Token]) -> Vec<Block> {
    Walker { tokens, i: 0 }.until(None)
}

// --- blocks -> HTML -----------------------------------------------------------

fn esc(s: &str, out: &mut String) {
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

fn wrapped(tag: &str, content: &[Inline], out: &mut String) {
    out.push('<');
    out.push_str(tag);
    out.push('>');
    inline_markup(content, out);
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

fn inline_markup(nodes: &[Inline], out: &mut String) {
    for node in nodes {
        match node {
            Inline::Text { text } => esc(text, out),
            Inline::Strong { content } => wrapped("strong", content, out),
            Inline::Em { content } => wrapped("em", content, out),
            Inline::Strike { content } => wrapped("s", content, out),
            Inline::Underline { content } => wrapped("ins", content, out),
            Inline::Code { text } => {
                out.push_str("<code>");
                esc(text, out);
                out.push_str("</code>");
            }
            Inline::Link { href, content } => {
                out.push_str("<a href=\"");
                esc(href, out);
                out.push_str("\">");
                inline_markup(content, out);
                out.push_str("</a>");
            }
            Inline::Mention {
                user_id: None,
                name,
            } => {
                out.push_str("<span class=\"mention mention-all\" data-mention-all=\"true\">@");
                esc(name, out);
                out.push_str("</span>");
            }
            Inline::Mention {
                user_id: Some(id),
                name,
            } => {
                out.push_str(&format!(
                    "<a href=\"/profil/{id}\" class=\"mention\" data-user-id=\"{id}\">@"
                ));
                esc(name, out);
                out.push_str("</a>");
            }
            Inline::Emoji { shortcode, url } => {
                out.push_str("<img src=\"");
                esc(url, out);
                out.push_str("\" class=\"theta-emoji\" alt=\":");
                esc(shortcode, out);
                out.push_str(":\" title=\":");
                esc(shortcode, out);
                out.push_str(":\">");
            }
            Inline::Break => out.push_str("<br>\n"),
        }
    }
}

/// Blocks -> the markup markdown-it would have produced for them,
/// UNSANITIZED. A list item's paragraphs render tight (no `<p>`) always:
/// whether the source had blank lines between items is spacing, not
/// structure, and is not carried.
fn blocks_to_markup(blocks: &[Block], tight: bool, out: &mut String) {
    for block in blocks {
        match block {
            Block::Paragraph { content } => {
                if tight {
                    inline_markup(content, out);
                    out.push('\n');
                } else {
                    wrapped("p", content, out);
                    out.push('\n');
                }
            }
            Block::Heading { level, content } => {
                wrapped(&format!("h{level}"), content, out);
                out.push('\n');
            }
            Block::List {
                ordered,
                start,
                items,
            } => {
                let tag = if *ordered { "ol" } else { "ul" };
                out.push('<');
                out.push_str(tag);
                if let Some(start) = start {
                    out.push_str(&format!(" start=\"{start}\""));
                }
                out.push_str(">\n");
                for item in items {
                    out.push_str("<li>");
                    blocks_to_markup(item, true, out);
                    out.push_str("</li>\n");
                }
                out.push_str(&format!("</{tag}>\n"));
            }
            Block::Blockquote { blocks } => {
                out.push_str("<blockquote>\n");
                blocks_to_markup(blocks, false, out);
                out.push_str("</blockquote>\n");
            }
            Block::Code { lang, text } => {
                out.push_str("<pre><code");
                if let Some(lang) = lang.as_deref().filter(|l| !l.is_empty()) {
                    out.push_str(" class=\"language-");
                    esc(lang, out);
                    out.push('"');
                }
                out.push('>');
                esc(text, out);
                if !text.is_empty() {
                    out.push('\n');
                }
                out.push_str("</code></pre>\n");
            }
            Block::Rule => out.push_str("<hr>\n"),
            Block::Image { src, alt, href } => {
                out.push_str("<p>");
                let href = href.as_deref().filter(|h| !h.is_empty());
                if let Some(href) = href {
                    out.push_str("<a href=\"");
                    esc(href, out);
                    out.push_str("\">");
                }
                out.push_str("<img src=\"");
                esc(src, out);
                out.push_str("\" alt=\"");
                esc(alt, out);
                out.push_str("\">");
                if href.is_some() {
                    out.push_str("</a>");
                }
                out.push_str("</p>\n");
            }
        }
    }
}

/// `blocksToHtml`: blocks through the SAME sanitizer as `body_html`, so the
/// two can be compared and a client that wants HTML from blocks gets markup
/// this service would itself have served.
pub(super) fn to_html(blocks: &[Block]) -> String {
    let mut markup = String::new();
    blocks_to_markup(blocks, false, &mut markup);
    js::trim(&sanitize::sanitize(&markup)).to_string()
}
