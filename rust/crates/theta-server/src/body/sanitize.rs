//! The sanitizer: `sanitize-html` 2 under the one configuration the original
//! gives it (`SANITIZE` in `backend/src/lib/markdown.ts`).
//!
//! THE ALLOWLIST IS CLOSED. Output is built only from tags and attributes
//! named below; everything else is dropped, including every event handler
//! and every `style`. The renderer upstream of this escapes raw HTML
//! (`html: false`), so this is the second line of defence, and it has to hold
//! on its own: `tests::*` runs it on raw HTML, one case per tag, attribute
//! and URL scheme, against what the original's sanitizer answered
//! (`tests/body/sanitizer.jsonl`), and checks that the constants here are the
//! original's.
//!
//! What sanitize-html does that is not filtering, and is therefore part of
//! byte parity: void elements come out as `<br />`, text is re-escaped (`&`,
//! `<`, `>`; a `"` in text is NOT), attribute values are re-escaped with
//! `&quot;`, and an external `<a>` gains `rel` and `target`.

use super::html::{self, Event};
use super::js;

pub(super) const ALLOWED_TAGS: &[&str] = &[
    "p",
    "br",
    "hr",
    "strong",
    "em",
    "s",
    "del",
    "b",
    "i",
    "ins",
    "a",
    "img",
    "ul",
    "ol",
    "li",
    "blockquote",
    "code",
    "pre",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "span",
];

/// Per tag; a tag not listed keeps no attribute at all.
pub(super) const ALLOWED_ATTRIBUTES: &[(&str, &[&str])] = &[
    (
        "a",
        &["href", "title", "class", "data-user-id", "rel", "target"],
    ),
    ("span", &["data-mention-all"]),
    (
        "img",
        &["src", "alt", "title", "class", "width", "height", "loading"],
    ),
    // `start` and `value` are CONTENT: dropping them renumbers the author's list.
    ("ol", &["start", "type"]),
    ("li", &["value"]),
    ("code", &["class"]),
    ("pre", &["class"]),
];

/// Tags whose `class` is filtered to these names (and which may carry one).
pub(super) const ALLOWED_CLASSES: &[(&str, &[&str])] =
    &[("span", &["theta-bot-address", "mention", "mention-all"])];

/// No `data:` and no `javascript:`. `mailto:` stays: group organisers use it.
pub(super) const ALLOWED_SCHEMES: &[&str] = &["http", "https", "mailto"];
pub(super) const ALLOWED_SCHEMES_BY_TAG: &[(&str, &[&str])] = &[("img", &["http", "https"])];

// sanitize-html's defaults that this configuration leaves in force.

pub(super) const SELF_CLOSING: &[&str] = &[
    "img", "br", "hr", "area", "base", "basefont", "input", "link", "meta", "col",
];
/// Attributes whose value is checked against the scheme allowlist.
pub(super) const SCHEME_CHECKED_ATTRIBUTES: &[&str] = &[
    "href",
    "src",
    "cite",
    "action",
    "formaction",
    "data",
    "xlink:href",
    "poster",
    "background",
    "ping",
    "longdesc",
    "usemap",
    "codebase",
    "classid",
    "archive",
    "profile",
    "manifest",
    "itemid",
    "dynsrc",
    "lowsrc",
];
pub(super) const ALLOWED_EMPTY_ATTRIBUTES: &[&str] = &["alt"];
/// Attributes that mean nothing when empty, and are dropped when they are.
pub(super) const NON_BOOLEAN_ATTRIBUTES: &[&str] = &[
    "abbr",
    "accept",
    "accept-charset",
    "accesskey",
    "action",
    "allow",
    "alt",
    "as",
    "autocapitalize",
    "autocomplete",
    "blocking",
    "charset",
    "cite",
    "class",
    "color",
    "cols",
    "colspan",
    "content",
    "contenteditable",
    "coords",
    "crossorigin",
    "data",
    "datetime",
    "decoding",
    "dir",
    "dirname",
    "download",
    "draggable",
    "enctype",
    "enterkeyhint",
    "fetchpriority",
    "for",
    "form",
    "formaction",
    "formenctype",
    "formmethod",
    "formtarget",
    "headers",
    "height",
    "hidden",
    "high",
    "href",
    "hreflang",
    "http-equiv",
    "id",
    "imagesizes",
    "imagesrcset",
    "inputmode",
    "integrity",
    "is",
    "itemid",
    "itemprop",
    "itemref",
    "itemtype",
    "kind",
    "label",
    "lang",
    "list",
    "loading",
    "low",
    "max",
    "maxlength",
    "media",
    "method",
    "min",
    "minlength",
    "name",
    "nonce",
    "optimum",
    "pattern",
    "ping",
    "placeholder",
    "popover",
    "popovertarget",
    "popovertargetaction",
    "poster",
    "preload",
    "referrerpolicy",
    "rel",
    "rows",
    "rowspan",
    "sandbox",
    "scope",
    "shape",
    "size",
    "sizes",
    "slot",
    "span",
    "spellcheck",
    "src",
    "srcdoc",
    "srclang",
    "srcset",
    "start",
    "step",
    "style",
    "tabindex",
    "target",
    "title",
    "translate",
    "type",
    "usemap",
    "value",
    "width",
    "wrap",
    "onauxclick",
    "onafterprint",
    "onbeforematch",
    "onbeforeprint",
    "onbeforeunload",
    "onbeforetoggle",
    "onblur",
    "oncancel",
    "oncanplay",
    "oncanplaythrough",
    "onchange",
    "onclick",
    "onclose",
    "oncontextlost",
    "oncontextmenu",
    "oncontextrestored",
    "oncopy",
    "oncuechange",
    "oncut",
    "ondblclick",
    "ondrag",
    "ondragend",
    "ondragenter",
    "ondragleave",
    "ondragover",
    "ondragstart",
    "ondrop",
    "ondurationchange",
    "onemptied",
    "onended",
    "onerror",
    "onfocus",
    "onformdata",
    "onhashchange",
    "oninput",
    "oninvalid",
    "onkeydown",
    "onkeypress",
    "onkeyup",
    "onlanguagechange",
    "onload",
    "onloadeddata",
    "onloadedmetadata",
    "onloadstart",
    "onmessage",
    "onmessageerror",
    "onmousedown",
    "onmouseenter",
    "onmouseleave",
    "onmousemove",
    "onmouseout",
    "onmouseover",
    "onmouseup",
    "onoffline",
    "ononline",
    "onpagehide",
    "onpageshow",
    "onpaste",
    "onpause",
    "onplay",
    "onplaying",
    "onpopstate",
    "onprogress",
    "onratechange",
    "onreset",
    "onresize",
    "onrejectionhandled",
    "onscroll",
    "onscrollend",
    "onsecuritypolicyviolation",
    "onseeked",
    "onseeking",
    "onselect",
    "onslotchange",
    "onstalled",
    "onstorage",
    "onsubmit",
    "onsuspend",
    "ontimeupdate",
    "ontoggle",
    "onunhandledrejection",
    "onunload",
    "onvolumechange",
    "onwaiting",
    "onwheel",
];
/// Disallowed tags whose text goes with them.
const NON_TEXT_TAGS: &[&str] = &["script", "style", "textarea", "option", "xmp"];
/// How deep an `<iframe>`'s fallback content is re-sanitized.
const MAX_IFRAME_FALLBACK_DEPTH: u32 = 8;

fn lookup<'a>(table: &'a [(&str, &'a [&'a str])], tag: &str) -> Option<&'a [&'a str]> {
    table.iter().find(|(t, _)| *t == tag).map(|(_, list)| *list)
}

fn tag_allowed(name: &str) -> bool {
    ALLOWED_TAGS.contains(&name)
}

/// sanitize-html's `escapeHtml` with entity decoding on.
fn escape(s: &str, quote: bool, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if quote => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// `launder`'s `naughtyHref`: is this URL's scheme off the allowlist?
fn naughty_href(tag: &str, href: &str) -> bool {
    // Browsers ignore control characters and spaces in a scheme, and may
    // read past a comment: both are removed before the scheme is judged.
    let mut cleaned: String = href.chars().filter(|c| *c > ' ').collect();
    while let Some(first) = cleaned.find("<!--") {
        let Some(last) = cleaned[first + 4..].find("-->") else {
            break;
        };
        cleaned.replace_range(first..first + 4 + last + 3, "");
    }
    // /^([a-zA-Z][a-zA-Z0-9.\-+]*):/
    let scheme_len = cleaned
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
        .count();
    let has_scheme = scheme_len > 0
        && cleaned.as_bytes()[0].is_ascii_alphabetic()
        && cleaned.as_bytes().get(scheme_len) == Some(&b':');
    if !has_scheme {
        // `//host` and `\\host` leave the site; `allowProtocolRelative` is off.
        let b = cleaned.as_bytes();
        return b.len() >= 2 && matches!(b[0], b'/' | b'\\') && matches!(b[1], b'/' | b'\\');
    }
    let scheme = cleaned[..scheme_len].to_ascii_lowercase();
    let allowed = lookup(ALLOWED_SCHEMES_BY_TAG, tag).unwrap_or(ALLOWED_SCHEMES);
    !allowed.contains(&scheme.as_str())
}

/// /^[^\0\t\n\f\r /<=>]+$/
fn valid_attribute_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['\0', '\t', '\n', '\u{c}', '\r', ' ', '/', '<', '=', '>'])
}

struct Sanitizer {
    result: String,
    /// Open elements as the sanitizer tracks them, outermost first.
    stack: Vec<String>,
    depth: usize,
    /// Depths whose element was dropped (so its end tag is too).
    skipped: Vec<usize>,
    /// Inside a dropped element whose text is dropped with it.
    skip_text: bool,
    skip_text_depth: usize,
    iframe_fallback_depth: u32,
}

impl Sanitizer {
    fn open(&mut self, name: &str, mut attribs: Vec<(String, String)>) {
        if self.skip_text {
            self.skip_text_depth += 1;
            return;
        }
        self.stack.push(name.to_string());

        // `transformTags.a`: an external navigation opens a new tab and
        // vouches for nothing. A `mailto:` and a relative link are left alone.
        if name == "a" {
            let href = attribs
                .iter()
                .find(|(n, _)| n == "href")
                .map_or("", |(_, v)| v.as_str());
            let external = ["http://", "https://"].iter().any(|p| {
                href.get(..p.len())
                    .is_some_and(|start| start.eq_ignore_ascii_case(p))
            });
            if external {
                for (attr, value) in [("rel", "nofollow ugc noopener"), ("target", "_blank")] {
                    match attribs.iter_mut().find(|(n, _)| n == attr) {
                        Some(slot) => slot.1 = value.to_string(),
                        None => attribs.push((attr.to_string(), value.to_string())),
                    }
                }
            }
        }

        let skip = !tag_allowed(name);
        if skip {
            self.skipped.push(self.depth);
            if NON_TEXT_TAGS.contains(&name) {
                self.skip_text = true;
                self.skip_text_depth = 1;
            }
        }
        self.depth += 1;
        if skip {
            return;
        }

        self.result.push('<');
        self.result.push_str(name);
        let allowed_here = lookup(ALLOWED_ATTRIBUTES, name);
        let classes_here = lookup(ALLOWED_CLASSES, name);
        if allowed_here.is_some() || classes_here.is_some() {
            for (attr, value) in &attribs {
                let attr = attr.as_str();
                if !valid_attribute_name(attr) {
                    continue;
                }
                if value.is_empty()
                    && !ALLOWED_EMPTY_ATTRIBUTES.contains(&attr)
                    && NON_BOOLEAN_ATTRIBUTES.contains(&attr)
                {
                    continue;
                }
                let allowed = allowed_here.is_some_and(|list| list.contains(&attr))
                    || (attr == "class" && classes_here.is_some());
                if !allowed {
                    continue;
                }
                if SCHEME_CHECKED_ATTRIBUTES.contains(&attr) && naughty_href(name, value) {
                    continue;
                }
                let mut value = value.clone();
                if attr == "class"
                    && let Some(classes) = classes_here
                {
                    value = js::split_spaces(&value)
                        .into_iter()
                        .filter(|c| classes.contains(c))
                        .collect::<Vec<_>>()
                        .join(" ");
                    if value.is_empty() {
                        continue;
                    }
                }
                self.result.push(' ');
                self.result.push_str(attr);
                if !value.is_empty() {
                    self.result.push_str("=\"");
                    escape(&value, true, &mut self.result);
                    self.result.push('"');
                } else if ALLOWED_EMPTY_ATTRIBUTES.contains(&attr) {
                    self.result.push_str("=\"\"");
                }
            }
        }
        self.result.push_str(if SELF_CLOSING.contains(&name) {
            " />"
        } else {
            ">"
        });
    }

    fn text(&mut self, text: &str) {
        if self.skip_text {
            return;
        }
        if self.stack.last().is_some_and(|tag| tag == "iframe")
            && self.iframe_fallback_depth < MAX_IFRAME_FALLBACK_DEPTH
        {
            // An <iframe>'s content is text to the parser and markup to a
            // browser without iframes: sanitize it as markup.
            let inner = run(text, self.iframe_fallback_depth + 1);
            self.result.push_str(&inner);
            return;
        }
        escape(text, false, &mut self.result);
    }

    fn close(&mut self, name: &str) {
        if self.skip_text {
            self.skip_text_depth -= 1;
            if self.skip_text_depth > 0 {
                return;
            }
            self.skip_text = false;
        }
        match self.stack.last() {
            Some(top) if top == name => {
                self.stack.pop();
            }
            // An end tag for something this sanitizer is not tracking.
            _ => return,
        }
        self.depth -= 1;
        if let Some(at) = self.skipped.iter().position(|d| *d == self.depth) {
            self.skipped.remove(at);
            return;
        }
        if SELF_CLOSING.contains(&name) {
            return;
        }
        self.result.push_str("</");
        self.result.push_str(name);
        self.result.push('>');
    }
}

fn run(html: &str, iframe_fallback_depth: u32) -> String {
    // sanitize-html defuses CDATA before the parser sees it.
    let html = html.replace("<![CDATA[", "<!&#91;CDATA[");
    let mut s = Sanitizer {
        result: String::with_capacity(html.len() + html.len() / 8),
        stack: Vec::new(),
        depth: 0,
        skipped: Vec::new(),
        skip_text: false,
        skip_text_depth: 0,
        iframe_fallback_depth,
    };
    for event in html::read(&html) {
        match event {
            Event::Open(name, attribs) => s.open(&name, attribs),
            Event::Text(text) => s.text(&text),
            Event::Close(name) => s.close(&name),
        }
    }
    s.result
}

/// `sanitizeHtml(html, SANITIZE)`.
pub(super) fn sanitize(html: &str) -> String {
    run(html, 0)
}
