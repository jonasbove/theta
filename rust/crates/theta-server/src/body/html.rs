//! An HTML reader that sees what `htmlparser2` 12 sees: its `Tokenizer`
//! state machine and its `Parser`'s tree fix-ups (implied end tags, void
//! elements, raw-text elements, foreign content), in HTML mode with entity
//! decoding, as sanitize-html drives it.
//!
//! The sanitizer's output is a function of the events this produces, so the
//! reader has to make the original's choices on malformed input too: where a
//! bogus comment ends, which unterminated tag is dropped, what `</p>` with
//! nothing open means. It is a port of
//! `htmlparser2/dist/{Tokenizer,Parser}.js`, state for state. Callbacks the
//! sanitizer does not register (comments, declarations, processing
//! instructions) are consumed and dropped.
//!
//! Indices are byte offsets. Every character the state machine branches on is
//! ASCII, so a multi-byte character is only ever passed over.

use super::entities::{self, Mode};

/// What the sanitizer is told, in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Event {
    /// A start tag: its lower-cased name and its attributes in source order
    /// (the first of a repeated name wins).
    Open(String, Vec<(String, String)>),
    Text(String),
    /// An end tag, written or implied.
    Close(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum St {
    Text,
    BeforeTagName,
    InTagName,
    InSelfClosingTag,
    BeforeClosingTagName,
    InClosingTagName,
    AfterClosingTagName,
    BeforeAttributeName,
    InAttributeName,
    AfterAttributeName,
    BeforeAttributeValue,
    InAttributeValueDq,
    InAttributeValueSq,
    InAttributeValueNq,
    BeforeDeclaration,
    InDeclaration,
    BeforeComment,
    CdataSequence,
    DeclarationSequence,
    InSpecialComment,
    InCommentLike,
    SpecialStartSequence,
    InSpecialTag,
    InPlainText,
    InEntity,
}

/// The byte sequences the tokenizer matches against.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Seq {
    Empty,
    Cdata,
    CdataEnd,
    CommentEnd,
    Doctype,
    IframeEnd,
    NoembedEnd,
    NoframesEnd,
    Plaintext,
    ScriptEnd,
    StyleEnd,
    TitleEnd,
    TextareaEnd,
    XmpEnd,
}

impl Seq {
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Empty => b"",
            Self::Cdata => b"CDATA[",
            Self::CdataEnd => b"]]>",
            Self::CommentEnd => b"--!>",
            Self::Doctype => b"doctype",
            Self::IframeEnd => b"</iframe",
            Self::NoembedEnd => b"</noembed",
            Self::NoframesEnd => b"</noframes",
            Self::Plaintext => b"</plaintext",
            Self::ScriptEnd => b"</script",
            Self::StyleEnd => b"</style",
            Self::TitleEnd => b"</title",
            Self::TextareaEnd => b"</textarea",
            Self::XmpEnd => b"</xmp",
        }
    }

    /// Elements whose content is not markup, by the first letter of their
    /// name (`specialStartSequences`). `s` and `t` and `n` each stand for
    /// two; the second is told apart a few letters in.
    fn special(first: u8) -> Option<Self> {
        match first {
            b'i' => Some(Self::IframeEnd),
            b'n' => Some(Self::NoembedEnd),
            b'p' => Some(Self::Plaintext),
            b's' => Some(Self::ScriptEnd),
            b't' => Some(Self::TitleEnd),
            b'x' => Some(Self::XmpEnd),
            _ => None,
        }
    }
}

fn is_whitespace(c: u8) -> bool {
    matches!(c, b' ' | b'\n' | b'\t' | 0x0c | b'\r')
}
fn is_end_of_tag_section(c: u8) -> bool {
    c == b'/' || c == b'>' || is_whitespace(c)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Foreign {
    None,
    Svg,
    MathMl,
}

const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "basefont", "br", "col", "command", "embed", "frame", "hr", "img", "input",
    "isindex", "keygen", "link", "meta", "param", "source", "track", "wbr",
];
const HTML_INTEGRATION: &[&str] = &[
    "mi",
    "mo",
    "mn",
    "ms",
    "mtext",
    "annotation-xml",
    "foreignObject",
    "desc",
    "title",
];
const FORM_TAGS: &[&str] = &[
    "input", "option", "optgroup", "select", "button", "datalist", "textarea",
];
const HEADING_TAGS: &[&str] = &["h1", "h2", "h3", "h4", "h5", "h6", "p"];
const P_TAG: &[&str] = &["p"];

/// `openImpliesClose`: opening `name` closes these, if one is the innermost
/// open element.
fn open_implies_close(name: &str) -> &'static [&'static str] {
    match name {
        "tr" => &["tr", "th", "td"],
        "th" => &["th"],
        "td" => &["thead", "th", "td"],
        "body" => &["head", "link", "script"],
        "a" => &["a"],
        "li" => &["li"],
        "p" => P_TAG,
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => HEADING_TAGS,
        "select" | "input" | "output" | "button" | "datalist" | "textarea" => FORM_TAGS,
        "option" => &["option"],
        "optgroup" => &["optgroup", "option"],
        "dd" | "dt" => &["dd", "dt"],
        "address" | "article" | "aside" | "blockquote" | "details" | "div" | "dl" | "fieldset"
        | "figcaption" | "figure" | "footer" | "form" | "header" | "hr" | "main" | "nav" | "ol"
        | "pre" | "section" | "table" | "ul" => P_TAG,
        "rt" | "rp" => &["rt", "rp"],
        "tbody" | "tfoot" => &["thead", "tbody"],
        _ => &[],
    }
}

/// `svgTagNameAdjustments`: SVG's camel-cased names, restored after the
/// lower-casing every tag name gets.
fn svg_adjust(name: &str) -> Option<&'static str> {
    const ADJUSTED: &[&str] = &[
        "altGlyph",
        "altGlyphDef",
        "altGlyphItem",
        "animateColor",
        "animateMotion",
        "animateTransform",
        "clipPath",
        "feBlend",
        "feColorMatrix",
        "feComponentTransfer",
        "feComposite",
        "feConvolveMatrix",
        "feDiffuseLighting",
        "feDisplacementMap",
        "feDistantLight",
        "feDropShadow",
        "feFlood",
        "feFuncA",
        "feFuncB",
        "feFuncG",
        "feFuncR",
        "feGaussianBlur",
        "feImage",
        "feMerge",
        "feMergeNode",
        "feMorphology",
        "feOffset",
        "fePointLight",
        "feSpecularLighting",
        "feSpotLight",
        "feTile",
        "feTurbulence",
        "foreignObject",
        "glyphRef",
        "linearGradient",
        "radialGradient",
        "textPath",
    ];
    ADJUSTED
        .iter()
        .copied()
        .find(|a| a.eq_ignore_ascii_case(name) && a.to_ascii_lowercase() == name)
}

struct Reader<'a> {
    buf: &'a str,
    bytes: &'a [u8],
    events: Vec<Event>,

    // --- Tokenizer ---
    state: St,
    section_start: usize,
    index: usize,
    entity_start: usize,
    base_state: St,
    is_special: bool,
    sequence: Seq,
    sequence_index: usize,

    // --- Parser ---
    tagname: String,
    attribname: String,
    attribvalue: String,
    /// `None` while no start tag is being read (or it is being ignored).
    attribs: Option<Vec<(String, String)>>,
    /// Open elements, innermost first.
    stack: Vec<String>,
    foreign: Vec<Foreign>,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a str) -> Self {
        Self {
            buf,
            bytes: buf.as_bytes(),
            events: Vec::new(),
            state: St::Text,
            section_start: 0,
            index: 0,
            entity_start: 0,
            base_state: St::Text,
            is_special: false,
            sequence: Seq::Empty,
            sequence_index: 0,
            tagname: String::new(),
            attribname: String::new(),
            attribvalue: String::new(),
            attribs: None,
            stack: Vec::new(),
            foreign: vec![Foreign::None],
        }
    }

    fn slice(&self, start: usize, end: usize) -> &'a str {
        self.buf.get(start..end).unwrap_or("")
    }

    // ===================== Parser =====================

    fn on_text(&mut self, start: usize, end: usize) {
        let data = self.slice(start, end);
        self.events.push(Event::Text(data.to_string()));
    }

    fn is_in_foreign_context(&self) -> bool {
        self.foreign.first() != Some(&Foreign::None)
    }

    fn read_tag_name(&self, start: usize, end: usize) -> String {
        let name = self.slice(start, end).to_lowercase();
        if self.foreign.first() == Some(&Foreign::Svg) {
            return svg_adjust(&name).map_or(name, str::to_string);
        }
        // Inside an HTML integration point within SVG, a closing tag may
        // still name an SVG element that is open further out.
        if self.foreign.len() > 1
            && let Some(adjusted) = svg_adjust(&name)
            && self.stack.iter().any(|s| s == adjusted)
        {
            return adjusted.to_string();
        }
        if !self.is_in_foreign_context() && name == "image" {
            return "img".to_string();
        }
        name
    }

    fn emit_open_tag(&mut self, name: String) {
        self.tagname.clone_from(&name);
        // A form inside a form is ignored (its content is not).
        if name == "form" && self.stack.iter().any(|s| s == "form") {
            self.tagname.clear();
            return;
        }
        let implies_close = open_implies_close(&name);
        while self
            .stack
            .first()
            .is_some_and(|top| implies_close.contains(&top.as_str()))
        {
            self.pop_element();
        }
        if !VOID_ELEMENTS.contains(&name.as_str()) {
            self.stack.insert(0, name.clone());
            if name == "svg" {
                self.foreign.insert(0, Foreign::Svg);
            } else if name == "math" {
                self.foreign.insert(0, Foreign::MathMl);
            } else if HTML_INTEGRATION.contains(&name.as_str()) {
                self.foreign.insert(0, Foreign::None);
            }
        }
        self.attribs = Some(Vec::new());
    }

    fn end_open_tag(&mut self) {
        if let Some(attribs) = self.attribs.take() {
            self.events.push(Event::Open(self.tagname.clone(), attribs));
        }
        if VOID_ELEMENTS.contains(&self.tagname.as_str()) {
            self.events.push(Event::Close(self.tagname.clone()));
        }
        self.tagname.clear();
    }

    fn on_close_tag(&mut self, start: usize, end: usize) {
        let name = self.read_tag_name(start, end);
        if !VOID_ELEMENTS.contains(&name.as_str()) {
            if let Some(pos) = self.stack.iter().position(|s| *s == name) {
                // Everything opened inside it is closed with it.
                for _ in 0..=pos {
                    self.pop_element();
                }
            } else if name == "p" {
                // `</p>` with no `<p>` open is an empty paragraph.
                self.emit_open_tag("p".to_string());
                self.close_current_tag();
            }
        } else if name == "br" {
            // `</br>` is `<br>`.
            self.events.push(Event::Open("br".to_string(), Vec::new()));
            self.events.push(Event::Close("br".to_string()));
        }
    }

    fn on_self_closing_tag(&mut self) {
        // `<x/>` closes only in foreign content; in HTML the slash is noise.
        if self.is_in_foreign_context() {
            self.close_current_tag();
        } else {
            self.end_open_tag();
        }
    }

    fn pop_element(&mut self) {
        if self.stack.is_empty() {
            return;
        }
        let element = self.stack.remove(0);
        if (element == "svg" || element == "math" || HTML_INTEGRATION.contains(&element.as_str()))
            && !self.foreign.is_empty()
        {
            self.foreign.remove(0);
        }
        self.events.push(Event::Close(element));
    }

    fn close_current_tag(&mut self) {
        let name = self.tagname.clone();
        self.end_open_tag();
        if self.stack.first() == Some(&name) {
            self.pop_element();
        }
    }

    fn on_attrib_name(&mut self, start: usize, end: usize) {
        self.attribname = self.slice(start, end).to_lowercase();
    }

    fn on_attrib_data(&mut self, start: usize, end: usize) {
        let data = self.slice(start, end);
        self.attribvalue.push_str(data);
    }

    fn on_attrib_end(&mut self) {
        let name = std::mem::take(&mut self.attribname);
        let value = std::mem::take(&mut self.attribvalue);
        if let Some(attribs) = &mut self.attribs
            && !attribs.iter().any(|(n, _)| *n == name)
        {
            attribs.push((name, value));
        }
    }

    fn on_cdata(&mut self, start: usize, end: usize, offset: usize) {
        // In HTML, CDATA is text only inside foreign content; elsewhere it
        // is a comment, which nobody here listens to.
        if self.is_in_foreign_context() {
            let value = self.slice(start, end.saturating_sub(offset));
            self.events.push(Event::Text(value.to_string()));
        }
    }

    fn on_end(&mut self) {
        // Whatever is still open is closed, innermost first.
        for name in self.stack.clone() {
            self.events.push(Event::Close(name));
        }
    }

    // ===================== Tokenizer =====================

    fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Move to the next `c`, or to the last character if there is none.
    fn fast_forward_to(&mut self, c: u8) -> bool {
        loop {
            self.index += 1;
            if self.index >= self.len() {
                break;
            }
            if self.bytes[self.index] == c {
                return true;
            }
        }
        // The main loop steps once more, ending the input.
        self.index = self.len().saturating_sub(1);
        false
    }

    fn state_text(&mut self, c: u8) {
        if c == b'<' {
            if self.index > self.section_start {
                self.on_text(self.section_start, self.index);
            }
            self.state = St::BeforeTagName;
            self.section_start = self.index;
        } else if c == b'&' {
            self.start_entity();
        }
    }

    fn enter_tag_body(&mut self) {
        if self.sequence == Seq::Plaintext {
            self.sequence = Seq::Empty;
            self.state = St::InPlainText;
        } else if self.is_special {
            self.state = St::InSpecialTag;
            self.sequence_index = 0;
        } else {
            self.state = St::Text;
        }
    }

    /// Reading a tag name that began like a raw-text element's.
    fn state_special_start_sequence(&mut self, c: u8) {
        let lower = c | 0x20;
        let seq = self.sequence.bytes();
        if self.sequence_index < seq.len() {
            if lower == seq[self.sequence_index] {
                self.sequence_index += 1;
                return;
            }
            if self.sequence_index == 3 {
                if self.sequence == Seq::ScriptEnd && lower == Seq::StyleEnd.bytes()[3] {
                    self.sequence = Seq::StyleEnd;
                    self.sequence_index = 4;
                    return;
                }
                if self.sequence == Seq::TitleEnd && lower == Seq::TextareaEnd.bytes()[3] {
                    self.sequence = Seq::TextareaEnd;
                    self.sequence_index = 4;
                    return;
                }
            } else if self.sequence_index == 4
                && self.sequence == Seq::NoembedEnd
                && lower == Seq::NoframesEnd.bytes()[4]
            {
                self.sequence = Seq::NoframesEnd;
                self.sequence_index = 5;
                return;
            }
        } else if is_end_of_tag_section(c) {
            // The whole name matched: this is a raw-text element.
            self.sequence_index = 0;
            self.state = St::InTagName;
            self.state_in_tag_name(c);
            return;
        }
        self.is_special = false;
        self.sequence = Seq::Empty;
        self.sequence_index = 0;
        self.state = St::InTagName;
        self.state_in_tag_name(c);
    }

    fn state_cdata_sequence(&mut self, c: u8) {
        if c == Seq::Cdata.bytes()[self.sequence_index] {
            self.sequence_index += 1;
            if self.sequence_index == Seq::Cdata.bytes().len() {
                self.state = St::InCommentLike;
                self.sequence = Seq::CdataEnd;
                self.sequence_index = 0;
                self.section_start = self.index + 1;
            }
        } else {
            self.sequence_index = 0;
            self.state = St::InSpecialComment;
            self.state_in_special_comment(c);
        }
    }

    fn emit_comment(&mut self) {
        self.sequence_index = 0;
        self.section_start = self.index + 1;
        self.state = St::Text;
    }

    /// Inside `<!-- … -->` or `<![CDATA[ … ]]>`.
    fn state_in_comment_like(&mut self, c: u8) {
        let seq = self.sequence.bytes();
        // `<!-->` and `<!--->` are whole (empty) comments; `--!>` ends one too.
        let abrupt_end =
            self.sequence_index <= 1 && self.index == self.section_start + self.sequence_index;
        if self.sequence == Seq::CommentEnd && (abrupt_end || self.sequence_index == 2) && c == b'>'
        {
            self.emit_comment();
        } else if self.sequence == Seq::CommentEnd
            && self.sequence_index == seq.len() - 1
            && c != b'>'
        {
            // `--!` not followed by `>`: still inside the comment.
            self.sequence_index = usize::from(c == b'-');
        } else if seq.get(self.sequence_index) == Some(&c) {
            self.sequence_index += 1;
            if self.sequence_index == seq.len() {
                if self.sequence == Seq::CdataEnd {
                    self.on_cdata(self.section_start, self.index, 2);
                }
                self.sequence_index = 0;
                self.section_start = self.index + 1;
                self.state = St::Text;
            }
        } else if self.sequence_index == 0 {
            // Fast-forward to the first character of the end sequence.
            if self.fast_forward_to(seq[0]) {
                self.sequence_index = 1;
            }
        } else if c != seq[self.sequence_index - 1] {
            // Allow long runs, e.g. `---->`.
            self.sequence_index = 0;
        }
    }

    /// Inside a raw-text element: text up to its own end tag.
    fn state_in_special_tag(&mut self, c: u8) {
        let seq = self.sequence.bytes();
        if self.sequence_index == seq.len() {
            if is_end_of_tag_section(c) {
                let end_of_text = self.index - seq.len();
                if self.section_start < end_of_text {
                    self.on_text(self.section_start, end_of_text);
                }
                self.is_special = false;
                self.section_start = end_of_text + 2; // skip over the `</`
                self.state_in_closing_tag_name(c);
                return;
            }
            self.sequence_index = 0;
        }
        if seq.get(self.sequence_index) == Some(&(c | 0x20)) {
            self.sequence_index += 1;
        } else if self.sequence_index == 0 {
            if self.sequence == Seq::TitleEnd || self.sequence == Seq::TextareaEnd {
                // <title> and <textarea> hold text, with entities.
                if c == b'&' {
                    self.start_entity();
                }
            } else if self.fast_forward_to(b'<') {
                self.sequence_index = 1;
            }
        } else {
            // A `<` may start the end tag over.
            self.sequence_index = usize::from(c == b'<');
        }
    }

    fn state_before_tag_name(&mut self, c: u8) {
        if c == b'!' {
            self.state = St::BeforeDeclaration;
            self.section_start = self.index + 1;
        } else if c == b'?' {
            self.state = St::InSpecialComment;
            self.section_start = self.index;
        } else if c.is_ascii_alphabetic() {
            self.section_start = self.index;
            let special = if self.is_in_foreign_context() {
                None
            } else {
                Seq::special(c | 0x20)
            };
            match special {
                None => self.state = St::InTagName,
                Some(seq) => {
                    self.is_special = true;
                    self.sequence = seq;
                    self.sequence_index = 3;
                    self.state = St::SpecialStartSequence;
                }
            }
        } else if c == b'/' {
            self.state = St::BeforeClosingTagName;
        } else {
            // Not a tag: the `<` was text.
            self.state = St::Text;
            self.state_text(c);
        }
    }

    fn state_in_tag_name(&mut self, c: u8) {
        if is_end_of_tag_section(c) {
            let name = self.read_tag_name(self.section_start, self.index);
            self.emit_open_tag(name);
            self.state = St::BeforeAttributeName;
            self.state_before_attribute_name(c);
        }
    }

    fn state_before_closing_tag_name(&mut self, c: u8) {
        if is_whitespace(c) {
            self.state = St::InSpecialComment;
            self.section_start = self.index;
        } else if c == b'>' {
            self.state = St::Text;
            self.section_start = self.index + 1;
        } else {
            self.state = if c.is_ascii_alphabetic() {
                St::InClosingTagName
            } else {
                St::InSpecialComment
            };
            self.section_start = self.index;
        }
    }

    fn state_in_closing_tag_name(&mut self, c: u8) {
        if is_end_of_tag_section(c) {
            self.on_close_tag(self.section_start, self.index);
            self.state = St::AfterClosingTagName;
            self.state_after_closing_tag_name(c);
        }
    }

    fn state_after_closing_tag_name(&mut self, c: u8) {
        // Skip everything until ">".
        if c == b'>' || self.fast_forward_to(b'>') {
            self.state = St::Text;
            self.section_start = self.index + 1;
        }
    }

    fn state_before_attribute_name(&mut self, c: u8) {
        if c == b'>' {
            self.end_open_tag();
            self.enter_tag_body();
            self.section_start = self.index + 1;
        } else if c == b'/' {
            self.state = St::InSelfClosingTag;
        } else if !is_whitespace(c) {
            self.state = St::InAttributeName;
            self.section_start = self.index;
        }
    }

    fn state_in_self_closing_tag(&mut self, c: u8) {
        if c == b'>' {
            self.on_self_closing_tag();
            self.section_start = self.index + 1;
            self.enter_tag_body();
        } else if !is_whitespace(c) {
            self.state = St::BeforeAttributeName;
            self.state_before_attribute_name(c);
        }
    }

    fn state_in_attribute_name(&mut self, c: u8) {
        if c == b'=' || is_end_of_tag_section(c) {
            self.on_attrib_name(self.section_start, self.index);
            self.section_start = self.index;
            self.state = St::AfterAttributeName;
            self.state_after_attribute_name(c);
        }
    }

    fn state_after_attribute_name(&mut self, c: u8) {
        if c == b'=' {
            self.state = St::BeforeAttributeValue;
        } else if c == b'/' || c == b'>' {
            self.on_attrib_end();
            self.state = St::BeforeAttributeName;
            self.state_before_attribute_name(c);
        } else if !is_whitespace(c) {
            self.on_attrib_end();
            self.state = St::InAttributeName;
            self.section_start = self.index;
        }
    }

    fn state_before_attribute_value(&mut self, c: u8) {
        if c == b'"' {
            self.state = St::InAttributeValueDq;
            self.section_start = self.index + 1;
        } else if c == b'\'' {
            self.state = St::InAttributeValueSq;
            self.section_start = self.index + 1;
        } else if !is_whitespace(c) {
            self.section_start = self.index;
            self.state = St::InAttributeValueNq;
            self.state_in_attribute_value_no_quotes(c);
        }
    }

    fn handle_in_attribute_value(&mut self, c: u8, quote: u8) {
        if c == quote {
            self.on_attrib_data(self.section_start, self.index);
            self.on_attrib_end();
            self.state = St::BeforeAttributeName;
        } else if c == b'&' {
            self.start_entity();
        }
    }

    fn state_in_attribute_value_no_quotes(&mut self, c: u8) {
        if is_whitespace(c) || c == b'>' {
            self.on_attrib_data(self.section_start, self.index);
            self.on_attrib_end();
            self.state = St::BeforeAttributeName;
            self.state_before_attribute_name(c);
        } else if c == b'&' {
            self.start_entity();
        }
    }

    fn state_before_declaration(&mut self, c: u8) {
        if c == b'[' {
            self.state = St::CdataSequence;
            self.sequence_index = 0;
        } else if (c | 0x20) == Seq::Doctype.bytes()[0] {
            self.state = St::DeclarationSequence;
            self.sequence = Seq::Doctype;
            self.sequence_index = 1;
        } else if c == b'>' {
            // `<!>`: an empty comment.
            self.state = St::Text;
            self.section_start = self.index + 1;
        } else if c == b'-' {
            self.state = St::BeforeComment;
        } else {
            self.state = St::InSpecialComment;
        }
    }

    fn state_declaration_sequence(&mut self, c: u8) {
        let seq = self.sequence.bytes();
        if self.sequence_index == seq.len() {
            self.state = St::InDeclaration;
            self.state_in_declaration(c);
        } else if (c | 0x20) == seq[self.sequence_index] {
            self.sequence_index += 1;
        } else if c == b'>' {
            self.state = St::Text;
            self.section_start = self.index + 1;
        } else {
            self.state = St::InSpecialComment;
        }
    }

    fn state_in_declaration(&mut self, c: u8) {
        if c == b'>' || self.fast_forward_to(b'>') {
            self.state = St::Text;
            self.section_start = self.index + 1;
        }
    }

    fn state_before_comment(&mut self, c: u8) {
        if c == b'-' {
            self.state = St::InCommentLike;
            self.sequence = Seq::CommentEnd;
            self.sequence_index = 0;
            self.section_start = self.index + 1;
        } else if c == b'>' {
            self.state = St::Text;
            self.section_start = self.index + 1;
        } else {
            self.state = St::InSpecialComment;
        }
    }

    /// A bogus comment (`<?…>`, `</ …>`, `<!x…>`): everything to the next `>`.
    fn state_in_special_comment(&mut self, c: u8) {
        if c == b'>' || self.fast_forward_to(b'>') {
            self.state = St::Text;
            self.section_start = self.index + 1;
        }
    }

    fn start_entity(&mut self) {
        self.base_state = self.state;
        self.state = St::InEntity;
        self.entity_start = self.index;
    }

    fn entity_mode(&self) -> Mode {
        if self.base_state == St::Text || self.base_state == St::InSpecialTag {
            Mode::Legacy
        } else {
            Mode::Attribute
        }
    }

    /// The character after an `&`: decode the reference, or go back to
    /// reading it as ordinary characters.
    fn state_in_entity(&mut self) {
        let after = self.slice(self.index, self.len());
        self.state = self.base_state;
        match entities::decode_one(after, self.entity_mode()) {
            None => {
                // Not a reference: reprocess this character in the base state.
                self.index -= 1;
            }
            Some((text, used)) => {
                // `consumed` counts the `&` as well.
                let consumed = used + 1;
                if self.base_state == St::Text || self.base_state == St::InSpecialTag {
                    if self.section_start < self.entity_start {
                        self.on_text(self.section_start, self.entity_start);
                    }
                    self.events.push(Event::Text(text));
                } else {
                    if self.section_start < self.entity_start {
                        self.on_attrib_data(self.section_start, self.entity_start);
                    }
                    self.attribvalue.push_str(&text);
                }
                self.section_start = self.entity_start + consumed;
                self.index = self.section_start - 1;
            }
        }
    }

    fn parse(&mut self) {
        while self.index < self.len() {
            let c = self.bytes[self.index];
            match self.state {
                St::Text => self.state_text(c),
                St::InPlainText => self.index = self.len() - 1,
                St::SpecialStartSequence => self.state_special_start_sequence(c),
                St::InSpecialTag => self.state_in_special_tag(c),
                St::CdataSequence => self.state_cdata_sequence(c),
                St::DeclarationSequence => self.state_declaration_sequence(c),
                St::InAttributeValueDq => self.handle_in_attribute_value(c, b'"'),
                St::InAttributeName => self.state_in_attribute_name(c),
                St::InCommentLike => self.state_in_comment_like(c),
                St::InSpecialComment => self.state_in_special_comment(c),
                St::BeforeAttributeName => self.state_before_attribute_name(c),
                St::InTagName => self.state_in_tag_name(c),
                St::InClosingTagName => self.state_in_closing_tag_name(c),
                St::BeforeTagName => self.state_before_tag_name(c),
                St::AfterAttributeName => self.state_after_attribute_name(c),
                St::InAttributeValueSq => self.handle_in_attribute_value(c, b'\''),
                St::BeforeAttributeValue => self.state_before_attribute_value(c),
                St::BeforeClosingTagName => self.state_before_closing_tag_name(c),
                St::AfterClosingTagName => self.state_after_closing_tag_name(c),
                St::InAttributeValueNq => self.state_in_attribute_value_no_quotes(c),
                St::InSelfClosingTag => self.state_in_self_closing_tag(c),
                St::InDeclaration => self.state_in_declaration(c),
                St::BeforeDeclaration => self.state_before_declaration(c),
                St::BeforeComment => self.state_before_comment(c),
                St::InEntity => self.state_in_entity(),
            }
            self.index += 1;
        }
    }

    /// End of input (`cleanup` and `finish`): flush what a text state still
    /// holds; an unfinished tag, comment or declaration is dropped.
    fn finish(&mut self) {
        if self.state == St::InEntity {
            // An `&` as the very last character.
            self.state = self.base_state;
        }
        let end = self.len();
        let flush = match self.state {
            St::Text | St::InPlainText => true,
            // Raw text that is not part-way into a would-be end tag flushes
            // in `cleanup`; `handleTrailingData` then flushes the rest.
            St::InSpecialTag => true,
            St::InCommentLike
            | St::BeforeDeclaration
            | St::InSpecialComment
            | St::BeforeComment
            | St::CdataSequence
            | St::DeclarationSequence
            | St::InDeclaration => false,
            St::InTagName
            | St::BeforeAttributeName
            | St::BeforeAttributeValue
            | St::AfterAttributeName
            | St::InAttributeName
            | St::InAttributeValueSq
            | St::InAttributeValueDq
            | St::InAttributeValueNq
            | St::InClosingTagName => false,
            // `<`, `</`, `<x/`, `</x …`: trailing characters that never
            // became a tag are text.
            St::BeforeTagName
            | St::InSelfClosingTag
            | St::BeforeClosingTagName
            | St::AfterClosingTagName
            | St::SpecialStartSequence
            | St::InEntity => true,
        };
        if flush && self.section_start < end {
            self.on_text(self.section_start, end);
        }
        self.on_end();
    }
}

/// Read `html` as htmlparser2 would and report the events sanitize-html
/// listens for.
pub(super) fn read(html: &str) -> Vec<Event> {
    let mut reader = Reader::new(html);
    reader.parse();
    reader.finish();
    reader.events
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(name: &str, attrs: &[(&str, &str)]) -> Event {
        Event::Open(
            name.to_string(),
            attrs
                .iter()
                .map(|(n, v)| ((*n).to_string(), (*v).to_string()))
                .collect(),
        )
    }
    fn text(s: &str) -> Event {
        Event::Text(s.to_string())
    }
    fn close(name: &str) -> Event {
        Event::Close(name.to_string())
    }

    #[test]
    fn tags_attributes_and_entities() {
        assert_eq!(
            read(r#"<A HREF="x&amp;y" title=t>a &lt; b</a>"#),
            [
                open("a", &[("href", "x&y"), ("title", "t")]),
                text("a "),
                text("<"),
                text(" b"),
                close("a")
            ]
        );
    }

    #[test]
    fn implied_ends_and_void_elements() {
        assert_eq!(
            read("<p>a<p>b<br>"),
            [
                open("p", &[]),
                text("a"),
                close("p"),
                open("p", &[]),
                text("b"),
                open("br", &[]),
                close("br"),
                close("p"),
            ]
        );
    }

    #[test]
    fn script_content_is_not_markup() {
        assert_eq!(
            read("<script>a<p>b</p></script>c"),
            [
                open("script", &[]),
                text("a<p>b</p>"),
                close("script"),
                text("c"),
            ]
        );
    }
}
