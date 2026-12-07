//! The token stream: markdown-it's `Token` (markdown-it/lib/token.mjs), cut
//! down to the fields the renderer, the sanitizer and the blocks read.

/// A token's `type`. The names are markdown-it's, plus this renderer's own
/// (`ins_*`, `span_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    // block
    ParagraphOpen,
    ParagraphClose,
    HeadingOpen,
    HeadingClose,
    BulletListOpen,
    BulletListClose,
    OrderedListOpen,
    OrderedListClose,
    ListItemOpen,
    ListItemClose,
    BlockquoteOpen,
    BlockquoteClose,
    CodeBlock,
    Fence,
    Hr,
    /// The run of inline tokens inside a paragraph or heading (`children`).
    Inline,
    // inline
    Text,
    /// An escape or entity: text that linkify must not start a link at.
    TextSpecial,
    Softbreak,
    Hardbreak,
    CodeInline,
    StrongOpen,
    StrongClose,
    EmOpen,
    EmClose,
    SOpen,
    SClose,
    InsOpen,
    InsClose,
    LinkOpen,
    LinkClose,
    SpanOpen,
    SpanClose,
    Image,
}

#[derive(Clone, Debug)]
pub(super) struct Token {
    pub kind: Kind,
    pub tag: &'static str,
    pub attrs: Vec<(&'static str, String)>,
    /// 1 opens, -1 closes, 0 stands alone.
    pub nesting: i8,
    pub level: i32,
    pub children: Vec<Token>,
    pub content: String,
    /// A fence's info string.
    pub info: String,
    pub block: bool,
    /// A tight list's paragraph: present in the stream, not rendered.
    pub hidden: bool,
}

impl Token {
    pub fn new(kind: Kind, tag: &'static str, nesting: i8) -> Self {
        Self {
            kind,
            tag,
            attrs: Vec::new(),
            nesting,
            level: 0,
            children: Vec::new(),
            content: String::new(),
            info: String::new(),
            block: false,
            hidden: false,
        }
    }

    pub fn text(content: impl Into<String>, level: i32) -> Self {
        let mut t = Self::new(Kind::Text, "", 0);
        t.content = content.into();
        t.level = level;
        t
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }

    /// `attrSet`: replace the value in place, or append.
    pub fn set_attr(&mut self, name: &'static str, value: impl Into<String>) {
        let value = value.into();
        match self.attrs.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = value,
            None => self.attrs.push((name, value)),
        }
    }
}
