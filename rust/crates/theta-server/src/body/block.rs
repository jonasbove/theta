//! The block parser: markdown-it's `ParserBlock`, `StateBlock` and the block
//! rules this configuration runs (markdown-it/lib/rules_block/*.mjs), in
//! their order: code, fence, blockquote, hr, list, reference, heading,
//! lheading, paragraph. `table` is disabled by the original and `html_block`
//! never fires with `html: false`.
//!
//! Ported rule by rule; the comments say what a rule decides, the original
//! says why. Positions are byte offsets: every character the block rules
//! test is ASCII.

use super::js::byte_at;
use super::mdurl;
use super::token::{Kind, Token};
use std::collections::HashMap;

/// `env.references`: normalised label -> (href, title).
pub(super) type References = HashMap<String, (String, String)>;

/// `options.maxNesting`.
pub(super) const MAX_NESTING: i32 = 100;

fn is_space(b: u8) -> bool {
    b == b'\t' || b == b' '
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Parent {
    Root,
    Paragraph,
    Blockquote,
    List,
    Reference,
}

/// Which rule set may interrupt a block (`ruler.getRules(chain)`).
#[derive(Clone, Copy)]
enum Chain {
    Paragraph,
    Reference,
    Blockquote,
    List,
}

struct State<'a> {
    src: &'a str,
    tokens: Vec<Token>,
    references: &'a mut References,
    /// Per line: where it begins and ends, the offset of its first
    /// non-space, and its indent with tabs expanded.
    b_marks: Vec<usize>,
    e_marks: Vec<usize>,
    t_shift: Vec<usize>,
    s_count: Vec<i32>,
    /// Indent a blockquote marker consumed, for tab stops.
    bs_count: Vec<i32>,
    blk_indent: i32,
    line: usize,
    line_max: usize,
    tight: bool,
    list_indent: i32,
    parent: Parent,
    level: i32,
}

impl<'a> State<'a> {
    fn new(src: &'a str, references: &'a mut References) -> Self {
        let mut s = Self {
            src,
            tokens: Vec::new(),
            references,
            b_marks: Vec::new(),
            e_marks: Vec::new(),
            t_shift: Vec::new(),
            s_count: Vec::new(),
            bs_count: Vec::new(),
            blk_indent: 0,
            line: 0,
            line_max: 0,
            tight: false,
            list_indent: -1,
            parent: Parent::Root,
            level: 0,
        };
        let bytes = src.as_bytes();
        let len = bytes.len();
        let (mut start, mut indent, mut offset, mut indent_found) = (0usize, 0usize, 0i32, false);
        let mut pos = 0;
        while pos < len {
            let ch = bytes[pos];
            if !indent_found {
                if is_space(ch) {
                    indent += 1;
                    if ch == b'\t' {
                        offset += 4 - offset % 4;
                    } else {
                        offset += 1;
                    }
                    pos += 1;
                    continue;
                }
                indent_found = true;
            }
            if ch == b'\n' || pos == len - 1 {
                if ch != b'\n' {
                    pos += 1;
                }
                s.b_marks.push(start);
                s.e_marks.push(pos);
                s.t_shift.push(indent);
                s.s_count.push(offset);
                s.bs_count.push(0);
                indent_found = false;
                indent = 0;
                offset = 0;
                start = pos + 1;
            }
            pos += 1;
        }
        // A fake last line, so `line + 1` is always addressable.
        s.b_marks.push(len);
        s.e_marks.push(len);
        s.t_shift.push(0);
        s.s_count.push(0);
        s.bs_count.push(0);
        s.line_max = s.b_marks.len() - 1;
        s
    }

    fn push(&mut self, kind: Kind, tag: &'static str, nesting: i8) -> &mut Token {
        let mut token = Token::new(kind, tag, nesting);
        token.block = true;
        if nesting < 0 {
            self.level -= 1;
        }
        token.level = self.level;
        if nesting > 0 {
            self.level += 1;
        }
        self.tokens.push(token);
        let last = self.tokens.len() - 1;
        &mut self.tokens[last]
    }

    /// The paragraph/heading triple: open, the inline run, close.
    fn push_inline(&mut self, kind: (Kind, Kind), tag: &'static str, content: String) {
        self.push(kind.0, tag, 1);
        self.push(Kind::Inline, "", 0).content = content;
        self.push(kind.1, tag, -1);
    }

    fn start(&self, line: usize) -> usize {
        self.b_marks[line] + self.t_shift[line]
    }

    fn is_empty(&self, line: usize) -> bool {
        self.start(line) >= self.e_marks[line]
    }

    fn skip_empty_lines(&self, mut from: usize) -> usize {
        while from < self.line_max && self.is_empty(from) {
            from += 1;
        }
        from
    }

    fn skip_spaces(&self, mut pos: usize) -> usize {
        while pos < self.src.len() && is_space(byte_at(self.src, pos)) {
            pos += 1;
        }
        pos
    }

    fn skip_spaces_back(&self, mut pos: usize, min: usize) -> usize {
        if pos <= min {
            return pos;
        }
        while pos > min {
            pos -= 1;
            if !is_space(byte_at(self.src, pos)) {
                return pos + 1;
            }
        }
        pos
    }

    fn skip_chars(&self, mut pos: usize, code: u8) -> usize {
        while pos < self.src.len() && byte_at(self.src, pos) == code {
            pos += 1;
        }
        pos
    }

    fn skip_chars_back(&self, mut pos: usize, code: u8, min: usize) -> usize {
        if pos <= min {
            return pos;
        }
        while pos > min {
            pos -= 1;
            if byte_at(self.src, pos) != code {
                return pos + 1;
            }
        }
        pos
    }

    /// Lines `begin..end` with `indent` columns of indentation removed.
    fn get_lines(&self, begin: usize, end: usize, indent: i32, keep_last_lf: bool) -> String {
        let mut out = String::new();
        for line in begin..end {
            let mut line_indent = 0i32;
            let line_start = self.b_marks[line];
            let mut first = line_start;
            let last = if line + 1 < end || keep_last_lf {
                // The fake last line has no newline to keep.
                (self.e_marks[line] + 1).min(self.src.len())
            } else {
                self.e_marks[line]
            };
            while first < last && line_indent < indent {
                let ch = byte_at(self.src, first);
                if is_space(ch) {
                    if ch == b'\t' {
                        line_indent += 4 - (line_indent + self.bs_count[line]) % 4;
                    } else {
                        line_indent += 1;
                    }
                } else if first - line_start < self.t_shift[line] {
                    // A blockquote marker counted as indent.
                    line_indent += 1;
                } else {
                    break;
                }
                first += 1;
            }
            if line_indent > indent {
                // A tab was only partly consumed.
                out.extend(std::iter::repeat_n(' ', (line_indent - indent) as usize));
            }
            out.push_str(&self.src[first..last]);
        }
        out
    }

    fn terminates(&mut self, chain: Chain, line: usize, end_line: usize) -> bool {
        // The chains, from the `alt` lists in parser_block.mjs, minus the
        // rules that are off: paragraph, reference and blockquote can be cut
        // short by a fence, blockquote, hr, list or heading; a list item by a
        // fence, blockquote or hr.
        if self.fence(line, end_line, true)
            || self.blockquote(line, end_line, true)
            || self.hr(line, true)
        {
            return true;
        }
        match chain {
            Chain::List => false,
            Chain::Paragraph | Chain::Reference | Chain::Blockquote => {
                self.list(line, end_line, true) || self.heading(line, true)
            }
        }
    }

    /// `ParserBlock.tokenize`.
    fn tokenize(&mut self, start_line: usize, end_line: usize) {
        let mut line = start_line;
        let mut has_empty_lines = false;
        while line < end_line {
            line = self.skip_empty_lines(line);
            self.line = line;
            if line >= end_line {
                break;
            }
            // A less indented line ends a nested block.
            if self.s_count[line] < self.blk_indent {
                break;
            }
            if self.level >= MAX_NESTING {
                self.line = end_line;
                break;
            }
            // The first rule to take the line wins; `paragraph` always does.
            let _ = self.code(line, end_line)
                || self.fence(line, end_line, false)
                || self.blockquote(line, end_line, false)
                || self.hr(line, false)
                || self.list(line, end_line, false)
                || self.reference(line, false)
                || self.heading(line, false)
                || self.lheading(line, end_line)
                || self.paragraph(line, end_line);

            self.tight = !has_empty_lines;
            if self.is_empty(self.line - 1) {
                has_empty_lines = true;
            }
            line = self.line;
            if line < end_line && self.is_empty(line) {
                has_empty_lines = true;
                line += 1;
                self.line = line;
            }
        }
    }

    // --- rules ---------------------------------------------------------------

    /// Indented code.
    fn code(&mut self, start_line: usize, end_line: usize) -> bool {
        if self.s_count[start_line] - self.blk_indent < 4 {
            return false;
        }
        let mut next_line = start_line + 1;
        let mut last = next_line;
        while next_line < end_line {
            if self.is_empty(next_line) {
                next_line += 1;
                continue;
            }
            if self.s_count[next_line] - self.blk_indent >= 4 {
                next_line += 1;
                last = next_line;
                continue;
            }
            break;
        }
        self.line = last;
        let content = self.get_lines(start_line, last, 4 + self.blk_indent, false) + "\n";
        self.push(Kind::CodeBlock, "code", 0).content = content;
        true
    }

    /// ``` or ~~~ fenced code.
    fn fence(&mut self, start_line: usize, end_line: usize, silent: bool) -> bool {
        let mut pos = self.start(start_line);
        let mut max = self.e_marks[start_line];
        if self.s_count[start_line] - self.blk_indent >= 4 {
            return false;
        }
        if pos + 3 > max {
            return false;
        }
        let marker = byte_at(self.src, pos);
        if marker != b'~' && marker != b'`' {
            return false;
        }
        let mut mem = pos;
        pos = self.skip_chars(pos, marker);
        let len = pos - mem;
        if len < 3 {
            return false;
        }
        let params = self.src[pos..max].to_string();
        if marker == b'`' && params.contains('`') {
            return false;
        }
        if silent {
            return true;
        }

        let mut next_line = start_line;
        let mut have_end_marker = false;
        loop {
            next_line += 1;
            if next_line >= end_line {
                // Unclosed: the block runs to the end of its container.
                break;
            }
            pos = self.start(next_line);
            mem = pos;
            max = self.e_marks[next_line];
            if pos < max && self.s_count[next_line] < self.blk_indent {
                // A non-empty, less indented line ends it, as with lists.
                break;
            }
            if byte_at(self.src, pos) != marker {
                continue;
            }
            if self.s_count[next_line] - self.blk_indent >= 4 {
                continue;
            }
            pos = self.skip_chars(pos, marker);
            if pos - mem < len {
                continue;
            }
            pos = self.skip_spaces(pos);
            if pos < max {
                continue;
            }
            have_end_marker = true;
            break;
        }

        let indent = self.s_count[start_line];
        self.line = next_line + usize::from(have_end_marker);
        let content = self.get_lines(start_line + 1, next_line, indent, true);
        let token = self.push(Kind::Fence, "code", 0);
        token.info = params;
        token.content = content;
        true
    }

    fn blockquote(&mut self, start_line: usize, end_line: usize, silent: bool) -> bool {
        let mut pos = self.start(start_line);
        let old_line_max = self.line_max;
        if self.s_count[start_line] - self.blk_indent >= 4 {
            return false;
        }
        if byte_at(self.src, pos) != b'>' {
            return false;
        }
        if silent {
            return true;
        }

        // The quote's lines are re-based past their `>` for the nested parse
        // and restored afterwards.
        let mut old: Vec<(usize, i32, i32, usize)> = Vec::new();
        let old_parent = self.parent;
        self.parent = Parent::Blockquote;
        let mut last_line_empty = false;
        let mut next_line = start_line;
        while next_line < end_line {
            let is_outdented = self.s_count[next_line] < self.blk_indent;
            pos = self.start(next_line);
            let max = self.e_marks[next_line];
            if pos >= max {
                break;
            }
            let ch = byte_at(self.src, pos);
            pos += 1;
            if ch == b'>' && !is_outdented {
                let mut initial = self.s_count[next_line] + 1;
                let space_after_marker;
                let mut adjust_tab = false;
                if byte_at(self.src, pos) == b' ' {
                    pos += 1;
                    initial += 1;
                    space_after_marker = true;
                } else if byte_at(self.src, pos) == b'\t' {
                    space_after_marker = true;
                    if (self.bs_count[next_line] + initial) % 4 == 3 {
                        pos += 1;
                        initial += 1;
                    } else {
                        adjust_tab = true;
                    }
                } else {
                    space_after_marker = false;
                }

                let mut offset = initial;
                old.push((
                    self.b_marks[next_line],
                    self.bs_count[next_line],
                    self.s_count[next_line],
                    self.t_shift[next_line],
                ));
                self.b_marks[next_line] = pos;
                while pos < max {
                    let ch = byte_at(self.src, pos);
                    if !is_space(ch) {
                        break;
                    }
                    if ch == b'\t' {
                        offset +=
                            4 - (offset + self.bs_count[next_line] + i32::from(adjust_tab)) % 4;
                    } else {
                        offset += 1;
                    }
                    pos += 1;
                }
                last_line_empty = pos >= max;
                self.bs_count[next_line] =
                    self.s_count[next_line] + 1 + i32::from(space_after_marker);
                self.s_count[next_line] = offset - initial;
                self.t_shift[next_line] = pos - self.b_marks[next_line];
                next_line += 1;
                continue;
            }

            if last_line_empty {
                break;
            }
            // A line without `>`: lazy continuation, unless another block
            // starts here.
            if self.terminates(Chain::Blockquote, next_line, end_line) {
                self.line_max = next_line;
                if self.blk_indent != 0 {
                    old.push((
                        self.b_marks[next_line],
                        self.bs_count[next_line],
                        self.s_count[next_line],
                        self.t_shift[next_line],
                    ));
                    self.s_count[next_line] -= self.blk_indent;
                }
                break;
            }
            old.push((
                self.b_marks[next_line],
                self.bs_count[next_line],
                self.s_count[next_line],
                self.t_shift[next_line],
            ));
            // Marks the line as a lazy continuation for the paragraph rule.
            self.s_count[next_line] = -1;
            next_line += 1;
        }

        let old_indent = self.blk_indent;
        self.blk_indent = 0;
        self.push(Kind::BlockquoteOpen, "blockquote", 1);
        self.tokenize(start_line, next_line);
        self.push(Kind::BlockquoteClose, "blockquote", -1);
        self.line_max = old_line_max;
        self.parent = old_parent;
        for (i, (b, bs, s, t)) in old.into_iter().enumerate() {
            self.b_marks[i + start_line] = b;
            self.bs_count[i + start_line] = bs;
            self.s_count[i + start_line] = s;
            self.t_shift[i + start_line] = t;
        }
        self.blk_indent = old_indent;
        true
    }

    /// `***`, `---`, `___`.
    fn hr(&mut self, start_line: usize, silent: bool) -> bool {
        let max = self.e_marks[start_line];
        if self.s_count[start_line] - self.blk_indent >= 4 {
            return false;
        }
        let mut pos = self.start(start_line);
        let marker = byte_at(self.src, pos);
        pos += 1;
        if !matches!(marker, b'*' | b'-' | b'_') {
            return false;
        }
        let mut count = 1;
        while pos < max {
            let ch = byte_at(self.src, pos);
            pos += 1;
            if ch != marker && !is_space(ch) {
                return false;
            }
            if ch == marker {
                count += 1;
            }
        }
        if count < 3 {
            return false;
        }
        if silent {
            return true;
        }
        self.line = start_line + 1;
        self.push(Kind::Hr, "hr", 0);
        true
    }

    /// The position after a bullet marker and its required space, if any.
    fn skip_bullet_marker(&self, line: usize) -> Option<usize> {
        let max = self.e_marks[line];
        let mut pos = self.start(line);
        let marker = byte_at(self.src, pos);
        pos += 1;
        if !matches!(marker, b'*' | b'-' | b'+') {
            return None;
        }
        if pos < max && !is_space(byte_at(self.src, pos)) {
            // " -test ": not a list item.
            return None;
        }
        Some(pos)
    }

    /// The position after `1.` / `1)` and its required space, if any.
    fn skip_ordered_marker(&self, line: usize) -> Option<usize> {
        let start = self.start(line);
        let max = self.e_marks[line];
        let mut pos = start;
        // At least two characters: "1.".
        if pos + 1 >= max {
            return None;
        }
        let ch = byte_at(self.src, pos);
        pos += 1;
        if !ch.is_ascii_digit() {
            return None;
        }
        loop {
            if pos >= max {
                return None;
            }
            let ch = byte_at(self.src, pos);
            pos += 1;
            if ch.is_ascii_digit() {
                // At most nine digits, as browsers allow.
                if pos - start >= 10 {
                    return None;
                }
                continue;
            }
            if ch == b')' || ch == b'.' {
                break;
            }
            return None;
        }
        if pos < max && !is_space(byte_at(self.src, pos)) {
            return None;
        }
        Some(pos)
    }

    fn list(&mut self, start_line: usize, end_line: usize, silent: bool) -> bool {
        let mut next_line = start_line;
        let mut tight = true;
        if self.s_count[next_line] - self.blk_indent >= 4 {
            return false;
        }
        // An item indented four past its list's own indent is a code block
        // inside the previous item, not a new item.
        if self.list_indent >= 0
            && self.s_count[next_line] - self.list_indent >= 4
            && self.s_count[next_line] < self.blk_indent
        {
            return false;
        }
        let terminating_paragraph = silent
            && self.parent == Parent::Paragraph
            && self.s_count[next_line] >= self.blk_indent;

        let ordered;
        let mut marker_value = 0u64;
        let mut start = 0;
        let mut pos_after_marker;
        if let Some(pos) = self.skip_ordered_marker(next_line) {
            ordered = true;
            pos_after_marker = pos;
            start = self.start(next_line);
            marker_value = self.src[start..pos - 1].parse().unwrap_or(0);
            // Only a list that starts at 1 may interrupt a paragraph.
            if terminating_paragraph && marker_value != 1 {
                return false;
            }
        } else if let Some(pos) = self.skip_bullet_marker(next_line) {
            ordered = false;
            pos_after_marker = pos;
        } else {
            return false;
        }
        // Nor may an empty item.
        if terminating_paragraph && self.skip_spaces(pos_after_marker) >= self.e_marks[next_line] {
            return false;
        }
        if silent {
            return true;
        }

        let marker = byte_at(self.src, pos_after_marker - 1);
        let list_token = self.tokens.len();
        if ordered {
            let token = self.push(Kind::OrderedListOpen, "ol", 1);
            if marker_value != 1 {
                token.attrs.push(("start", marker_value.to_string()));
            }
        } else {
            self.push(Kind::BulletListOpen, "ul", 1);
        }

        let mut prev_empty_end = false;
        let old_parent = self.parent;
        self.parent = Parent::List;
        while next_line < end_line {
            let mut pos = pos_after_marker;
            let max = self.e_marks[next_line];
            let initial =
                self.s_count[next_line] + (pos_after_marker - self.start(next_line)) as i32;
            let mut offset = initial;
            while pos < max {
                match byte_at(self.src, pos) {
                    b'\t' => offset += 4 - (offset + self.bs_count[next_line]) % 4,
                    b' ' => offset += 1,
                    _ => break,
                }
                pos += 1;
            }
            let content_start = pos;
            let mut indent_after_marker = if content_start >= max {
                // Trimming space in "-    \n  3" case, indent is 1 here.
                1
            } else {
                offset - initial
            };
            // More than four spaces after the marker is one space and code.
            if indent_after_marker > 4 {
                indent_after_marker = 1;
            }
            let indent = initial + indent_after_marker;

            self.push(Kind::ListItemOpen, "li", 1);
            let old_tight = self.tight;
            let old_t_shift = self.t_shift[next_line];
            let old_s_count = self.s_count[next_line];
            let old_list_indent = self.list_indent;
            self.list_indent = self.blk_indent;
            self.blk_indent = indent;
            self.tight = true;
            self.t_shift[next_line] = content_start - self.b_marks[next_line];
            self.s_count[next_line] = offset;

            if content_start >= max && self.is_empty(next_line + 1) {
                // An empty item followed by a blank line: nothing can follow
                // inside it, so it is not parsed further.
                self.line = (self.line + 2).min(end_line);
            } else {
                self.tokenize(next_line, end_line);
            }

            // Any blank line between or inside items makes the list loose.
            if !self.tight || prev_empty_end {
                tight = false;
            }
            prev_empty_end = self.line - next_line > 1 && self.is_empty(self.line - 1);

            self.blk_indent = self.list_indent;
            self.list_indent = old_list_indent;
            self.t_shift[next_line] = old_t_shift;
            self.s_count[next_line] = old_s_count;
            self.tight = old_tight;
            self.push(Kind::ListItemClose, "li", -1);

            next_line = self.line;
            if next_line >= end_line {
                break;
            }
            if self.s_count[next_line] < self.blk_indent {
                break;
            }
            if self.s_count[next_line] - self.blk_indent >= 4 {
                break;
            }
            if self.terminates(Chain::List, next_line, end_line) {
                break;
            }
            let next_marker = if ordered {
                let found = self.skip_ordered_marker(next_line);
                if found.is_some() {
                    start = self.start(next_line);
                }
                found
            } else {
                self.skip_bullet_marker(next_line)
            };
            let Some(pos) = next_marker else { break };
            pos_after_marker = pos;
            // A different marker character starts a different list.
            if marker != byte_at(self.src, pos_after_marker - 1) {
                break;
            }
        }
        let _ = start;

        if ordered {
            self.push(Kind::OrderedListClose, "ol", -1);
        } else {
            self.push(Kind::BulletListClose, "ul", -1);
        }
        self.line = next_line;
        self.parent = old_parent;
        if tight {
            self.mark_tight_paragraphs(list_token);
        }
        true
    }

    /// A tight list's paragraphs render without `<p>`.
    fn mark_tight_paragraphs(&mut self, idx: usize) {
        let level = self.level + 2;
        let mut i = idx + 2;
        while i + 2 < self.tokens.len() {
            if self.tokens[i].level == level && self.tokens[i].kind == Kind::ParagraphOpen {
                self.tokens[i + 2].hidden = true;
                self.tokens[i].hidden = true;
                i += 2;
            }
            i += 1;
        }
    }

    fn line_end(&self, line: usize) -> usize {
        (self.e_marks[line] + 1).min(self.src.len())
    }

    /// Where the next line's content starts, if a reference definition may
    /// continue onto it.
    fn next_line_pos(&mut self, next_line: usize) -> Option<usize> {
        let end_line = self.line_max;
        if next_line >= end_line || self.is_empty(next_line) {
            return None;
        }
        let continuation =
            self.s_count[next_line] - self.blk_indent > 3 || self.s_count[next_line] < 0;
        if !continuation {
            let old_parent = self.parent;
            self.parent = Parent::Reference;
            let terminate = self.terminates(Chain::Reference, next_line, end_line);
            self.parent = old_parent;
            if terminate {
                return None;
            }
        }
        Some(self.start(next_line))
    }

    /// `[label]: destination "title"`. Produces no token, only an entry in
    /// the references.
    fn reference(&mut self, start_line: usize, silent: bool) -> bool {
        let src = self.src;
        let mut pos = self.start(start_line);
        let mut next_line = start_line + 1;
        if self.s_count[start_line] - self.blk_indent >= 4 {
            return false;
        }
        if byte_at(src, pos) != b'[' {
            return false;
        }
        let mut max = self.line_end(start_line);
        let mut raw_label = String::new();
        let mut label_end = None;
        pos += 1;
        let mut segment_start = pos;
        while pos < max {
            // (The original also gives up here once the label passes 1998
            // UTF-16 units. Such a label is over the 999-character limit
            // below in any case, so the early exit changes nothing.)
            let mut ch = byte_at(src, pos);
            if ch == b'[' {
                return false;
            }
            if ch == b']' {
                label_end = Some(pos);
                break;
            }
            if ch == b'\\' {
                pos += 1;
                ch = byte_at(src, pos);
            }
            if ch == b'\n' && pos < max {
                let Some(next_pos) = self.next_line_pos(next_line) else {
                    return false;
                };
                raw_label.push_str(&src[segment_start..max]);
                pos = next_pos;
                segment_start = next_pos;
                max = self.line_end(next_line);
                next_line += 1;
                continue;
            }
            pos += 1;
        }
        let Some(label_end) = label_end else {
            return false;
        };
        if byte_at(src, label_end + 1) != b':' {
            return false;
        }
        // `pos` may have stepped past `max` over a trailing backslash.
        raw_label.push_str(src.get(segment_start..label_end).unwrap_or(""));
        if raw_label.chars().count() > 999 {
            return false;
        }

        // [label]:   destination   'title'
        //         ^^^ skip optional whitespace here
        pos = label_end + 2;
        while pos < max {
            let ch = byte_at(src, pos);
            if ch == b'\n' {
                let Some(next_pos) = self.next_line_pos(next_line) else {
                    break;
                };
                pos = next_pos;
                max = self.line_end(next_line);
                next_line += 1;
            } else if is_space(ch) {
                pos += 1;
            } else {
                break;
            }
        }

        let Some((dest, dest_end)) = parse_link_destination(src, pos, max) else {
            return false;
        };
        let href = mdurl::normalize_link(&dest);
        if !mdurl::validate_link(&href) {
            return false;
        }
        pos = dest_end;
        let (dest_end_pos, dest_end_max, dest_end_line) = (pos, max, next_line);

        while pos < max {
            let ch = byte_at(src, pos);
            if ch == b'\n' {
                let Some(next_pos) = self.next_line_pos(next_line) else {
                    break;
                };
                pos = next_pos;
                max = self.line_end(next_line);
                next_line += 1;
            } else if is_space(ch) {
                pos += 1;
            } else {
                break;
            }
        }

        // The title may span lines.
        let title_start = pos;
        let mut title_res = parse_link_title(src, pos, max, None);
        while title_res.can_continue {
            let Some(next_pos) = self.next_line_pos(next_line) else {
                break;
            };
            pos = next_pos;
            max = self.line_end(next_line);
            next_line += 1;
            title_res = parse_link_title(src, pos, max, Some(title_res));
        }
        let mut title = String::new();
        if title_start != dest_end_pos && title_res.ok {
            title = title_res.str;
            pos = title_res.pos;
        } else {
            pos = dest_end_pos;
            max = dest_end_max;
            next_line = dest_end_line;
        }

        while pos < max && is_space(byte_at(src, pos)) {
            pos += 1;
        }
        if pos < max && byte_at(src, pos) != b'\n' && !title.is_empty() {
            // Garbage after the title: retry as a definition without one.
            title = String::new();
            pos = dest_end_pos;
            max = dest_end_max;
            next_line = dest_end_line;
            while pos < max && is_space(byte_at(src, pos)) {
                pos += 1;
            }
        }
        if pos < max && byte_at(src, pos) != b'\n' {
            return false;
        }

        let label = normalize_reference(&raw_label);
        if label.is_empty() {
            return false;
        }
        if silent {
            return true;
        }
        // The first definition of a label wins.
        self.references.entry(label).or_insert((href, title));
        self.line = next_line;
        true
    }

    /// `# heading`.
    fn heading(&mut self, start_line: usize, silent: bool) -> bool {
        let mut pos = self.start(start_line);
        let mut max = self.e_marks[start_line];
        if self.s_count[start_line] - self.blk_indent >= 4 {
            return false;
        }
        if byte_at(self.src, pos) != b'#' || pos >= max {
            return false;
        }
        let mut level = 1;
        pos += 1;
        let mut ch = byte_at(self.src, pos);
        while ch == b'#' && pos < max && level <= 6 {
            level += 1;
            pos += 1;
            ch = byte_at(self.src, pos);
        }
        if level > 6 || (pos < max && !is_space(ch)) {
            return false;
        }
        if silent {
            return true;
        }
        // Cut the closing `###`, if it is one.
        max = self.skip_spaces_back(max, pos);
        let tmp = self.skip_chars_back(max, b'#', pos);
        if tmp > pos && is_space(byte_at(self.src, tmp - 1)) {
            max = tmp;
        }
        self.line = start_line + 1;
        let content = ascii_trim(&self.src[pos..max]).to_string();
        self.push_inline(
            (Kind::HeadingOpen, Kind::HeadingClose),
            heading_tag(level),
            content,
        );
        true
    }

    /// A paragraph underlined with `===` or `---`.
    fn lheading(&mut self, start_line: usize, end_line: usize) -> bool {
        if self.s_count[start_line] - self.blk_indent >= 4 {
            return false;
        }
        let old_parent = self.parent;
        self.parent = Parent::Paragraph;
        let mut level = 0;
        let mut next_line = start_line + 1;
        while next_line < end_line && !self.is_empty(next_line) {
            // Deeply indented text is a continuation, never an underline.
            if self.s_count[next_line] - self.blk_indent > 3 {
                next_line += 1;
                continue;
            }
            if self.s_count[next_line] >= self.blk_indent {
                let mut pos = self.start(next_line);
                let max = self.e_marks[next_line];
                if pos < max {
                    let marker = byte_at(self.src, pos);
                    if marker == b'-' || marker == b'=' {
                        pos = self.skip_chars(pos, marker);
                        pos = self.skip_spaces(pos);
                        if pos >= max {
                            level = if marker == b'=' { 1 } else { 2 };
                            break;
                        }
                    }
                }
            }
            if self.s_count[next_line] < 0 {
                next_line += 1;
                continue;
            }
            if self.terminates(Chain::Paragraph, next_line, end_line) {
                break;
            }
            next_line += 1;
        }
        if level == 0 {
            self.parent = old_parent;
            return false;
        }
        let content =
            ascii_trim(&self.get_lines(start_line, next_line, self.blk_indent, false)).to_string();
        self.line = next_line + 1;
        self.push_inline(
            (Kind::HeadingOpen, Kind::HeadingClose),
            heading_tag(level),
            content,
        );
        self.parent = old_parent;
        true
    }

    fn paragraph(&mut self, start_line: usize, end_line: usize) -> bool {
        let old_parent = self.parent;
        let mut next_line = start_line + 1;
        self.parent = Parent::Paragraph;
        while next_line < end_line && !self.is_empty(next_line) {
            // Deeply indented, or a blockquote's lazy continuation: more of
            // this paragraph.
            if self.s_count[next_line] - self.blk_indent > 3 || self.s_count[next_line] < 0 {
                next_line += 1;
                continue;
            }
            if self.terminates(Chain::Paragraph, next_line, end_line) {
                break;
            }
            next_line += 1;
        }
        let content =
            ascii_trim(&self.get_lines(start_line, next_line, self.blk_indent, false)).to_string();
        self.line = next_line;
        self.push_inline((Kind::ParagraphOpen, Kind::ParagraphClose), "p", content);
        self.parent = old_parent;
        true
    }
}

fn heading_tag(level: usize) -> &'static str {
    ["h1", "h2", "h3", "h4", "h5", "h6"][level.clamp(1, 6) - 1]
}

/// `asciiTrim`: spaces, tabs, `\n` and `\r` only.
fn ascii_trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\r'])
}

/// `normalizeReference`: how two labels are compared.
pub(super) fn normalize_reference(label: &str) -> String {
    // `.toLowerCase().toUpperCase()` is a poor man's case fold: it sends ẞ
    // and ß both to SS, which either call alone would not.
    super::js::collapse_spaces(super::js::trim(label))
        .to_lowercase()
        .to_uppercase()
}

/// `helpers.parseLinkDestination`: the destination and the position after it.
pub(super) fn parse_link_destination(s: &str, start: usize, max: usize) -> Option<(String, usize)> {
    let mut pos = start;
    if byte_at(s, pos) == b'<' {
        pos += 1;
        while pos < max {
            let code = byte_at(s, pos);
            if code == b'\n' || code == b'<' {
                return None;
            }
            if code == b'>' {
                return Some((super::inline::unescape_all(&s[start + 1..pos]), pos + 1));
            }
            if code == b'\\' && pos + 1 < max {
                pos += 2;
                continue;
            }
            pos += 1;
        }
        // No closing `>`.
        return None;
    }

    let mut level = 0;
    while pos < max {
        let code = byte_at(s, pos);
        if code == b' ' {
            break;
        }
        // ASCII control characters.
        if code < 0x20 || code == 0x7f {
            break;
        }
        if code == b'\\' && pos + 1 < max {
            if byte_at(s, pos + 1) == b' ' {
                // The backslash stays in the destination; the space ends it.
                pos += 1;
                continue;
            }
            pos += 2;
            continue;
        }
        if code == b'(' {
            level += 1;
            if level > 32 {
                return None;
            }
        }
        if code == b')' {
            if level == 0 {
                break;
            }
            level -= 1;
        }
        pos += 1;
    }
    if start == pos || level != 0 {
        return None;
    }
    Some((super::inline::unescape_all(&s[start..pos]), pos))
}

pub(super) fn ceil_char_boundary(s: &str, mut pos: usize) -> usize {
    while pos < s.len() && !s.is_char_boundary(pos) {
        pos += 1;
    }
    pos.min(s.len())
}

#[derive(Default)]
pub(super) struct TitleResult {
    pub ok: bool,
    /// The line ended inside the title: it may continue on the next.
    pub can_continue: bool,
    pub pos: usize,
    pub str: String,
    marker: u8,
}

/// `helpers.parseLinkTitle`.
pub(super) fn parse_link_title(
    s: &str,
    start: usize,
    max: usize,
    prev: Option<TitleResult>,
) -> TitleResult {
    let mut pos = start;
    let mut start = start;
    let mut state = TitleResult::default();
    if let Some(prev) = prev {
        state.str = prev.str;
        state.marker = prev.marker;
    } else {
        if pos >= max {
            return state;
        }
        let mut marker = byte_at(s, pos);
        if !matches!(marker, b'"' | b'\'' | b'(') {
            return state;
        }
        start += 1;
        pos += 1;
        // If the opening marker is "(", the closing one is ")".
        if marker == b'(' {
            marker = b')';
        }
        state.marker = marker;
    }
    while pos < max {
        let code = byte_at(s, pos);
        if code == state.marker {
            state.pos = pos + 1;
            state
                .str
                .push_str(&super::inline::unescape_all(&s[start..pos]));
            state.ok = true;
            return state;
        } else if code == b'(' && state.marker == b')' {
            return state;
        } else if code == b'\\' && pos + 1 < max {
            pos += 1;
        }
        pos += 1;
    }
    // No closing marker on this line.
    state.can_continue = true;
    let end = ceil_char_boundary(s, pos.min(s.len()));
    state.str.push_str(&super::inline::unescape_all(
        s.get(start..end).unwrap_or(""),
    ));
    state
}

/// `ParserBlock.parse`: the block-level token stream of a normalised source,
/// with every paragraph's and heading's text still unparsed in its `Inline`
/// token's `content`. Reference definitions go to `references`.
pub(super) fn parse(src: &str, references: &mut References) -> Vec<Token> {
    if src.is_empty() {
        return Vec::new();
    }
    let mut state = State::new(src, references);
    let line_max = state.line_max;
    state.tokenize(0, line_max);
    state.tokens
}
