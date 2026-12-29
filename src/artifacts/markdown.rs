//! The block's safe Markdown renderer.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::text;
use rune::text::advance;
use rune::{
    Color, El, GridTrack, LayoutHandler, Link, LinkHandler, Span, SpanBox, TextDecoration, TextStyle, Tx, col, el,
    rich, row,
};

use super::labels::Labels;
use super::types::MarkdownHref;

type LinkHref<'a> = Option<&'a dyn Fn(&str) -> Option<String>>;
use super::util::parent_path;
use crate::Theme;
use crate::Ui;
use crate::base::ringed;
use crate::type_::{BASE, tabular, weight};

/// Safe Markdown for repository files: no raw HTML and no remote images.
///
/// Relative links resolve against the file's folder. The app can handle them with
/// [`ArtifactsMarkdown::on_link`]; external `http(s)` and `mailto` links open directly.
pub struct ArtifactsMarkdown {
    source: String,
    path: String,
    plain: bool,
    labels: Labels,
    link: Option<LinkHandler>,
    href: Option<MarkdownHref>,
}

impl ArtifactsMarkdown {
    /// A renderer for `source`, with `path` as the file path that relative links resolve from. It starts with
    /// the default labels and no link handler.
    pub fn new(source: impl Into<String>, path: impl Into<String>) -> ArtifactsMarkdown {
        ArtifactsMarkdown {
            source: source.into(),
            path: path.into(),
            plain: false,
            labels: Labels::default(),
            link: None,
            href: None,
        }
    }

    /// Shows the source as plain text, for a README without a Markdown preview.
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    /// Sets the block's localized text. Code blocks, tables and images use it for their accessible labels.
    pub fn labels(mut self, labels: &Labels) -> Self {
        self.labels = labels.clone();
        self
    }

    /// Handles a link press with the external URL or resolved repository path.
    ///
    /// External links arrive as their URL. Repository links arrive as the resolved path
    /// from the file's folder, with a trailing `/` when the source link ended with one.
    pub fn on_link<S: 'static>(mut self, handler: impl Fn(&mut S, &str) + 'static) -> Self {
        self.link = Some(LinkHandler::new(move |s: &mut S, id: &str, _: &mut Tx| handler(s, id)));
        self
    }

    /// Uses a handler the app already shares, such as one that navigates and opens URLs.
    pub fn on_link_handler(mut self, handler: LinkHandler) -> Self {
        self.link = Some(handler);
        self
    }

    pub(crate) fn on_link_href(mut self, href: MarkdownHref) -> Self {
        self.href = Some(href);
        self
    }

    /// Draws the Markdown in a full-width article. Use `build_with_ui` to keep measured table widths.
    pub fn build(self, k: &Theme) -> El {
        self.build_in(k, None)
    }

    /// Builds the view and remembers measured table widths in `ui`, so cells wrap like the web table.
    pub fn build_with_ui(self, k: &Theme, ui: &Ui) -> El {
        self.build_in(k, Some(ui))
    }

    fn build_in(self, k: &Theme, ui: Option<&Ui>) -> El {
        if self.plain {
            return el()
                .w_full()
                .min_w(0.0)
                .px(16.0)
                .py(14.0)
                .child(plain_text(self.source, body(), k.text_default).wrap().wrap_anywhere());
        }
        let handler = self.link.unwrap_or_else(|| {
            LinkHandler::any(|id, tx| {
                if is_external(id) {
                    let _ = tx.open_url(id);
                }
            })
        });
        let blocks = render_blocks(
            &self.source,
            &self.path,
            k.text_default,
            &self.labels,
            &handler,
            self.href.as_deref(),
            k,
            ui,
        );
        let content = stack_blocks(blocks, true);
        el().w_full().min_w(0.0).px(24.0).py(20.0).role("article").child(content)
    }
}

/// Resolves a relative link from the folder of `from`. `None` when it leaves the repository.
pub fn resolve_relative(from: &str, href: &str) -> Option<String> {
    let parent = parent_path(from);
    let mut parts: Vec<&str> =
        if href.starts_with('/') { Vec::new() } else { parent.split('/').filter(|p| !p.is_empty()).collect() };
    for part in href.trim_start_matches('/').split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            if parts.is_empty() {
                return None;
            }
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    Some(parts.join("/"))
}

fn is_external(href: &str) -> bool {
    let lower = href.to_ascii_lowercase();
    lower.starts_with("http:") || lower.starts_with("https:") || lower.starts_with("mailto:")
}

fn has_scheme(href: &str) -> bool {
    let bytes = href.as_bytes();
    let Some(&first) = bytes.first() else {
        return false;
    };
    if !first.is_ascii_alphabetic() {
        return false;
    }
    for &byte in &bytes[1..] {
        if byte == b':' {
            return true;
        }
        if !(byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'.' | b'-')) {
            return false;
        }
    }
    false
}

#[derive(Clone, PartialEq, Eq)]
enum Target {
    External(String),
    Internal(String),
}

impl Target {
    fn id(&self) -> &str {
        match self {
            Target::External(href) | Target::Internal(href) => href,
        }
    }
}

fn link_target(href: &str, path: &str) -> Option<Target> {
    if is_external(href) {
        return Some(Target::External(href.to_owned()));
    }
    if href.starts_with('#') || has_scheme(href) {
        return None;
    }
    let clean = href.split(['?', '#']).next().unwrap_or("");
    let target = resolve_relative(path, clean)?;
    let id = if clean.ends_with('/') { format!("{target}/") } else { target };
    Some(Target::Internal(id))
}

#[derive(Clone, Default)]
struct InlineStyle {
    bold: bool,
    italic: bool,
}

#[derive(Clone)]
struct Piece {
    text: String,
    bold: bool,
    italic: bool,
    code: bool,
    link: Option<Target>,
}

fn parse_inline(
    text: &str,
    style: &InlineStyle,
    target: Option<&Target>,
    path: &str,
    image_label: &str,
    out: &mut Vec<Piece>,
) {
    let mut cursor = 0usize;
    while cursor < text.len() {
        let Some(found) = find_inline(text, cursor) else {
            push_plain(out, &text[cursor..], style, target);
            break;
        };
        if found.start > cursor {
            push_plain(out, &text[cursor..found.start], style, target);
        }
        match found.kind {
            MatchKind::Code(content) => out.push(Piece {
                text: content.to_owned(),
                bold: style.bold,
                italic: style.italic,
                code: true,
                link: target.cloned(),
            }),
            MatchKind::Link { image, label, href } => {
                let new_target = link_target(href, path);
                if image {
                    let text = if label.is_empty() { image_label } else { label };
                    out.push(Piece {
                        text: text.to_owned(),
                        bold: style.bold,
                        italic: style.italic,
                        code: false,
                        link: new_target.or_else(|| target.cloned()),
                    });
                } else {
                    parse_inline(label, style, new_target.as_ref().or(target), path, image_label, out);
                }
            }
            MatchKind::Bold(content) => {
                let nested = InlineStyle { bold: true, ..style.clone() };
                parse_inline(content, &nested, target, path, image_label, out);
            }
            MatchKind::Italic(content) => {
                let nested = InlineStyle { italic: true, ..style.clone() };
                parse_inline(content, &nested, target, path, image_label, out);
            }
        }
        cursor = found.end;
    }
}

fn push_plain(out: &mut Vec<Piece>, text: &str, style: &InlineStyle, target: Option<&Target>) {
    if text.is_empty() {
        return;
    }
    out.push(Piece {
        text: text.to_owned(),
        bold: style.bold,
        italic: style.italic,
        code: false,
        link: target.cloned(),
    });
}

enum MatchKind<'a> {
    Code(&'a str),
    Link { image: bool, label: &'a str, href: &'a str },
    Bold(&'a str),
    Italic(&'a str),
}

struct InlineMatch<'a> {
    start: usize,
    end: usize,
    kind: MatchKind<'a>,
}

fn find_inline(text: &str, from: usize) -> Option<InlineMatch<'_>> {
    let mut at = from;
    while at < text.len() {
        if let Some(found) = match_at(text, at) {
            return Some(found);
        }
        at += text[at..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

fn match_at(text: &str, at: usize) -> Option<InlineMatch<'_>> {
    if let Some((end, content)) = match_code(text, at) {
        return Some(InlineMatch { start: at, end, kind: MatchKind::Code(content) });
    }
    if let Some((end, image, label, href)) = match_link(text, at) {
        return Some(InlineMatch { start: at, end, kind: MatchKind::Link { image, label, href } });
    }
    if let Some((end, content)) = match_bold(text, at) {
        return Some(InlineMatch { start: at, end, kind: MatchKind::Bold(content) });
    }
    if let Some((end, content)) = match_italic(text, at) {
        return Some(InlineMatch { start: at, end, kind: MatchKind::Italic(content) });
    }
    None
}

fn char_at(text: &str, at: usize) -> Option<char> {
    text.get(at..)?.chars().next()
}

fn prev_char(text: &str, at: usize) -> Option<char> {
    text.get(..at)?.chars().next_back()
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn match_code(text: &str, at: usize) -> Option<(usize, &str)> {
    if char_at(text, at) != Some('`') {
        return None;
    }
    let mut mut_at = at + 1;
    let mut count = 0usize;
    while let Some(c) = char_at(text, mut_at) {
        if c == '`' {
            if count == 0 {
                return None;
            }
            return Some((mut_at + 1, &text[at + 1..mut_at]));
        }
        if c == '\n' || count >= 500 {
            return None;
        }
        count += 1;
        mut_at += c.len_utf8();
    }
    None
}

fn match_link(text: &str, at: usize) -> Option<(usize, bool, &str, &str)> {
    let mut cursor = at;
    let image = char_at(text, cursor) == Some('!');
    if image {
        cursor += 1;
    }
    if char_at(text, cursor) != Some('[') {
        return None;
    }
    cursor += 1;
    let label_start = cursor;
    let mut label_count = 0usize;
    loop {
        let c = char_at(text, cursor)?;
        if c == ']' {
            break;
        }
        if c == '[' || c == '\n' || label_count >= 500 {
            return None;
        }
        label_count += 1;
        cursor += c.len_utf8();
    }
    let label = &text[label_start..cursor];
    cursor += 1;
    if char_at(text, cursor) != Some('(') {
        return None;
    }
    cursor += 1;
    let href_start = cursor;
    let mut href_count = 0usize;
    loop {
        let c = char_at(text, cursor)?;
        if c == ')' || c == '\n' || c.is_whitespace() {
            break;
        }
        if href_count >= 2000 {
            return None;
        }
        href_count += 1;
        cursor += c.len_utf8();
    }
    if href_count == 0 {
        return None;
    }
    let href = &text[href_start..cursor];
    if char_at(text, cursor) == Some(')') {
        return Some((cursor + 1, image, label, href));
    }
    // Optional title: whitespace, then a quoted string, then `)`.
    let mut space = 0usize;
    while char_at(text, cursor).is_some_and(char::is_whitespace) {
        cursor += char_at(text, cursor).map_or(1, char::len_utf8);
        space += 1;
    }
    if space == 0 || char_at(text, cursor) != Some('"') {
        return None;
    }
    cursor += 1;
    let mut title_count = 0usize;
    loop {
        let c = char_at(text, cursor)?;
        if c == '"' {
            break;
        }
        if c == '\n' || title_count >= 500 {
            return None;
        }
        title_count += 1;
        cursor += c.len_utf8();
    }
    cursor += 1;
    if char_at(text, cursor) != Some(')') {
        return None;
    }
    Some((cursor + 1, image, label, href))
}

fn match_bold(text: &str, at: usize) -> Option<(usize, &str)> {
    if text.get(at..).is_some_and(|rest| rest.starts_with("**")) {
        let start = at + 2;
        let mut cursor = start;
        let mut count = 0usize;
        loop {
            let c = char_at(text, cursor)?;
            if c == '*' {
                if text.get(cursor..).is_some_and(|rest| rest.starts_with("**")) {
                    if count == 0 {
                        return None;
                    }
                    return Some((cursor + 2, &text[start..cursor]));
                }
                return None;
            }
            if c == '\n' || count >= 500 {
                return None;
            }
            count += 1;
            cursor += c.len_utf8();
        }
    }
    if text.get(at..).is_some_and(|rest| rest.starts_with("__")) {
        if prev_char(text, at).is_some_and(is_word) {
            return None;
        }
        let start = at + 2;
        let mut cursor = start;
        let mut count = 0usize;
        loop {
            let c = char_at(text, cursor)?;
            if c == '_' {
                if text.get(cursor..).is_some_and(|rest| rest.starts_with("__")) {
                    if count == 0 {
                        return None;
                    }
                    let end = cursor + 2;
                    if char_at(text, end).is_some_and(is_word) {
                        return None;
                    }
                    return Some((end, &text[start..cursor]));
                }
                return None;
            }
            if c == '\n' || count >= 500 {
                return None;
            }
            count += 1;
            cursor += c.len_utf8();
        }
    }
    None
}

fn match_italic(text: &str, at: usize) -> Option<(usize, &str)> {
    if char_at(text, at) == Some('*') {
        let start = at + 1;
        let first = char_at(text, start)?;
        if first == '*' || first == '\n' || first.is_whitespace() {
            return None;
        }
        let mut cursor = start + first.len_utf8();
        let mut rest = 0usize;
        loop {
            let c = char_at(text, cursor)?;
            if c == '*' {
                return Some((cursor + 1, &text[start..cursor]));
            }
            if c == '\n' || rest >= 500 {
                return None;
            }
            rest += 1;
            cursor += c.len_utf8();
        }
    }
    if char_at(text, at) == Some('_') {
        if prev_char(text, at).is_some_and(is_word) {
            return None;
        }
        let start = at + 1;
        let first = char_at(text, start)?;
        if first == '_' || first == '\n' || first.is_whitespace() {
            return None;
        }
        let mut cursor = start + first.len_utf8();
        let mut rest = 0usize;
        loop {
            let c = char_at(text, cursor)?;
            if c == '_' {
                let end = cursor + 1;
                if char_at(text, end).is_some_and(is_word) {
                    return None;
                }
                return Some((end, &text[start..cursor]));
            }
            if c == '\n' || rest >= 500 {
                return None;
            }
            rest += 1;
            cursor += c.len_utf8();
        }
    }
    None
}

pub(super) fn plain_text(words: impl Into<String>, style: TextStyle, color: Color) -> El {
    text(words.into()).font(style).color(color)
}

/// Inline code is a little smaller than the words around it, and stands this far inside its fill.
const CODE_SIZE: f32 = 0.9;
const CODE_PAD: f32 = 4.0;

fn body() -> TextStyle {
    TextStyle { size: 13.0, ..BASE }.lh(21.125)
}

fn heading_font(level: u8) -> TextStyle {
    match level {
        1 => weight(TextStyle { size: 16.0, ..BASE }.lh(24.0), 600.0),
        2 => weight(TextStyle { size: 14.0, ..BASE }.lh(21.0), 600.0),
        _ => weight(TextStyle { size: 13.0, ..BASE }.lh(13.0 * 1.25 / 0.875), 600.0),
    }
}

fn table_font(header: bool) -> TextStyle {
    let style = TextStyle { size: 14.0, ..BASE }.lh(21.0);
    if header { weight(style, 600.0) } else { style }
}

fn inline_el(
    pieces: &[Piece],
    font: TextStyle,
    ink: Color,
    k: &Theme,
    handler: &LinkHandler,
    href: LinkHref<'_>,
) -> El {
    let mut content = String::new();
    let mut spans: Vec<Span> = Vec::new();
    let mut decorations: Vec<TextDecoration> = Vec::new();
    let mut boxes: Vec<(std::ops::Range<usize>, SpanBox)> = Vec::new();
    let mut links: Vec<Link> = Vec::new();
    let mut current_link: Option<(Target, usize, usize)> = None;
    let focus_paint = rune::LinkPaint::new().ring(crate::display::browser_focus(k), 2.0);
    let flush = |target: &Target, start: usize, end: usize, links: &mut Vec<Link>| {
        if start >= end {
            return;
        }
        let mut link = Link::new(start..end, target.id()).focused(focus_paint);
        match target {
            Target::External(url) => link = link.href(url.clone()),
            Target::Internal(id) => {
                if let Some(address) = href.and_then(|f| f(id)) {
                    link = link.href(address);
                }
            }
        }
        links.push(link);
    };
    for piece in pieces {
        let start = content.len();
        content.push_str(&piece.text);
        let end = content.len();
        if start == end {
            continue;
        }
        match &piece.link {
            Some(target) => match &mut current_link {
                Some((active, _, active_end)) if active == target => *active_end = end,
                _ => {
                    if let Some((target, start, end)) = current_link.take() {
                        flush(&target, start, end, &mut links);
                    }
                    current_link = Some((target.clone(), start, end));
                }
            },
            None => {
                if let Some((target, start, end)) = current_link.take() {
                    flush(&target, start, end, &mut links);
                }
            }
        }
        let linked = piece.link.is_some();
        let mut span = Span::new(start, end);
        let mut any = false;
        if piece.code {
            let code_size = font.size * CODE_SIZE;
            // Kumo's inline code is `bg-kumo-recessed px-1 py-0.5`: 2 points above and below the run.
            span = span.mono().size(code_size);
            span = span.color(if linked { k.text_link } else { ink });
            boxes.push((
                start..end,
                SpanBox::new().bg(k.recessed).radius(4.0).pad_x(CODE_PAD, CODE_PAD).pad_y(2.0, 2.25),
            ));
            any = true;
        } else if linked {
            span = span.color(k.text_link);
            any = true;
        }
        if piece.bold && !piece.code {
            span = span.weight(600.0);
            any = true;
        }
        if piece.italic {
            span = span.italic();
            any = true;
        }
        if linked {
            let size = if piece.code { font.size * CODE_SIZE } else { font.size };
            let font_base = if piece.code { 130.0 } else { 348.0 };
            let offset = 1.0 - size * font_base / 2048.0;
            decorations.push(TextDecoration::underline(start..end).color(k.text_link).offset(offset));
            any = true;
        }
        if any {
            spans.push(span);
        }
    }
    if let Some((target, start, end)) = current_link.take() {
        flush(&target, start, end, &mut links);
    }
    let tags = html_tag_ranges(&content);
    let text = if content.is_empty() {
        plain_text(String::new(), font, ink)
    } else if spans.is_empty() && boxes.is_empty() {
        plain_text(content, font, ink)
    } else {
        rich(content, spans).font(font).color(ink)
    };
    let text = if tags.is_empty() { text } else { text.no_wrap_ranges(tags) };
    let text = if boxes.is_empty() { text } else { text.span_boxes(boxes) };
    let text = if decorations.is_empty() { text } else { text.text_decorations(decorations) };
    if links.is_empty() {
        text
    } else {
        let mut text = text.on_link_handler(handler.clone());
        for link in links {
            text = text.link(link);
        }
        text
    }
}

fn find_close_tag(bytes: &[u8], from: usize, name: &[u8]) -> Option<usize> {
    let needle_len = 2 + name.len();
    if from + needle_len > bytes.len() {
        return None;
    }
    let last = bytes.len() - needle_len;
    let mut i = from;
    while i <= last {
        if bytes[i] == b'<' && bytes[i + 1] == b'/' && bytes[i + 2..i + needle_len].eq_ignore_ascii_case(name) {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn html_tag_ranges(content: &str) -> Vec<std::ops::Range<usize>> {
    let bytes = content.as_bytes();
    let mut ranges = Vec::new();
    let mut at = 0usize;
    while at < bytes.len() {
        if bytes[at] == b'<' && at + 1 < bytes.len() {
            let next = bytes[at + 1];
            if next.is_ascii_alphabetic() || next == b'/' || next == b'!' {
                let mut end = at + 1;
                while end < bytes.len() && bytes[end] != b'>' && bytes[end] != b'\n' {
                    end += 1;
                }
                if end < bytes.len() && bytes[end] == b'>' {
                    let name_start = at + 1;
                    let name_end = bytes[name_start..end]
                        .iter()
                        .position(|&b| b.is_ascii_whitespace() || b == b'/')
                        .map_or(end, |offset| name_start + offset);
                    let name = &bytes[name_start..name_end];
                    if next.is_ascii_alphabetic()
                        && !name.is_empty()
                        && let Some(close_start) = find_close_tag(bytes, end + 1, name)
                        && let Some(close_offset) = bytes[close_start..].iter().position(|&b| b == b'>')
                    {
                        ranges.push(at..close_start + close_offset + 1);
                        at = close_start + close_offset + 1;
                        continue;
                    }
                    ranges.push(at..end + 1);
                    at = end + 1;
                    continue;
                }
            }
        }
        at += 1;
    }
    ranges
}

fn inline_width(pieces: &[Piece], font: TextStyle) -> f32 {
    let mut width = 0.0;
    for piece in pieces {
        let style = if piece.code {
            TextStyle { size: font.size * CODE_SIZE, ..font }.mono()
        } else {
            let style = if piece.bold { weight(font, 600.0) } else { font };
            if piece.italic { style.italic() } else { style }
        };
        width += advance(&piece.text, style);
        if piece.code {
            width += 2.0 * CODE_PAD;
        }
    }
    width
}

fn inline_min_width(pieces: &[Piece], font: TextStyle) -> f32 {
    let mut width = 0.0_f32;
    for piece in pieces {
        let style = if piece.code {
            TextStyle { size: font.size * CODE_SIZE, ..font }.mono()
        } else {
            let style = if piece.bold { weight(font, 600.0) } else { font };
            if piece.italic { style.italic() } else { style }
        };
        for word in piece.text.split_whitespace() {
            let mut word_width = advance(word, style);
            if piece.code {
                word_width += 2.0 * CODE_PAD;
            }
            width = width.max(word_width);
        }
    }
    width
}

fn inline_pieces(text: &str, path: &str, image_label: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    parse_inline(text, &InlineStyle::default(), None, path, image_label, &mut out);
    out
}

#[expect(clippy::too_many_arguments, reason = "Markdown rendering passes the link handler and its addresses")]
fn inline(
    text: &str,
    font: TextStyle,
    ink: Color,
    path: &str,
    labels: &Labels,
    handler: &LinkHandler,
    href: LinkHref<'_>,
    k: &Theme,
) -> El {
    let pieces = inline_pieces(text, path, &labels.image);
    inline_el(&pieces, font, ink, k, handler, href).wrap()
}

struct Block {
    el: El,
    mt: f32,
    mb: f32,
}

fn stack_blocks(blocks: Vec<Block>, outer: bool) -> El {
    let mut column = col().w_full().min_w(0.0);
    let mut previous_bottom: Option<f32> = None;
    let count = blocks.len();
    for (index, block) in blocks.into_iter().enumerate() {
        let mut mut_block = block.el;
        let top = if let Some(bottom) = previous_bottom {
            bottom.max(block.mt)
        } else if outer {
            block.mt
        } else {
            0.0
        };
        if top > 0.0 {
            mut_block = mut_block.mt(top);
        }
        if outer && index + 1 == count && block.mb > 0.0 {
            mut_block = mut_block.mb(block.mb);
        }
        column = column.child(mut_block);
        previous_bottom = Some(block.mb);
    }
    column
}

fn stack_inner(blocks: Vec<Block>) -> (El, f32, f32) {
    let top = blocks.first().map_or(0.0, |b| b.mt);
    let bottom = blocks.last().map_or(0.0, |b| b.mb);
    (stack_blocks(blocks, false), top, bottom)
}

enum ParsedBlock {
    Code(String),
    Heading { level: u8, text: String },
    Rule,
    Quote(Vec<ParsedBlock>),
    List { ordered: bool, items: Vec<String> },
    Table { head: Vec<String>, rows: Vec<Vec<String>> },
    Paragraph(String),
}

const MARKDOWN_CACHE_LIMIT: usize = 32;
const MARKDOWN_CACHE_MAX_BYTES: usize = 2 * 1024 * 1024;

thread_local! {
    static MARKDOWN_CACHE: RefCell<MarkdownCache> = RefCell::new(MarkdownCache::default());
}

#[derive(Default)]
struct MarkdownCache {
    buckets: HashMap<(u64, usize), Vec<MarkdownCacheEntry>>,
    order: VecDeque<((u64, usize), u64)>,
    next_id: u64,
    count: usize,
}

struct MarkdownCacheEntry {
    id: u64,
    source: String,
    blocks: Rc<[ParsedBlock]>,
}

fn source_hash(source: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    source.hash(&mut hasher);
    hasher.finish()
}

fn cached_parse_blocks(source: &str) -> Rc<[ParsedBlock]> {
    if source.len() > MARKDOWN_CACHE_MAX_BYTES {
        return parse_blocks(source).into();
    }
    let key = (source_hash(source), source.len());
    if let Some(hit) = MARKDOWN_CACHE.with_borrow_mut(|cache| {
        let bucket = cache.buckets.get(&key)?;
        let entry = bucket.iter().find(|entry| entry.source == source)?;
        let id = entry.id;
        let blocks = Rc::clone(&entry.blocks);
        if cache.order.back() != Some(&(key, id)) {
            if let Some(pos) = cache.order.iter().position(|&item| item == (key, id)) {
                cache.order.remove(pos);
            }
            cache.order.push_back((key, id));
        }
        Some(blocks)
    }) {
        return hit;
    }
    let blocks: Rc<[ParsedBlock]> = parse_blocks(source).into();
    MARKDOWN_CACHE.with_borrow_mut(|cache| {
        while cache.count >= MARKDOWN_CACHE_LIMIT {
            let Some((old_key, old_id)) = cache.order.pop_front() else { break };
            if let Some(bucket) = cache.buckets.get_mut(&old_key) {
                if let Some(pos) = bucket.iter().position(|entry| entry.id == old_id) {
                    bucket.swap_remove(pos);
                    cache.count -= 1;
                }
                if bucket.is_empty() {
                    cache.buckets.remove(&old_key);
                }
            }
        }
        let id = cache.next_id;
        cache.next_id += 1;
        cache.count += 1;
        cache.order.push_back((key, id));
        cache.buckets.entry(key).or_default().push(MarkdownCacheEntry {
            id,
            source: source.to_owned(),
            blocks: Rc::clone(&blocks),
        });
    });
    blocks
}

fn parse_blocks(source: &str) -> Vec<ParsedBlock> {
    let normalized: Cow<'_, str> = if source.contains('\r') {
        Cow::Owned(source.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(source)
    };
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut blocks = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if let Some(marker) = fence_marker(line) {
            let mut code: Vec<&str> = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim().starts_with(marker) {
                code.push(lines[i]);
                i += 1;
            }
            i += 1;
            blocks.push(ParsedBlock::Code(code.join("\n")));
            continue;
        }
        if let Some((level, content)) = heading(line) {
            blocks.push(ParsedBlock::Heading { level, text: content.to_owned() });
            i += 1;
            continue;
        }
        if is_rule(line) {
            blocks.push(ParsedBlock::Rule);
            i += 1;
            continue;
        }
        if line.trim_start().starts_with('>') {
            let mut quote: Vec<&str> = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                quote.push(strip_quote(lines[i]));
                i += 1;
            }
            blocks.push(ParsedBlock::Quote(parse_blocks(&quote.join("\n"))));
            continue;
        }
        if list_item_text(line).is_some() {
            let ordered = line.trim_start().chars().next().is_some_and(|c| c.is_ascii_digit());
            let mut items: Vec<String> = Vec::new();
            while i < lines.len() && !lines[i].trim().is_empty() {
                if let Some(item) = list_item_text(lines[i]) {
                    items.push(item.to_owned());
                } else if let Some(last) = items.last_mut() {
                    last.push(' ');
                    last.push_str(lines[i].trim());
                }
                i += 1;
            }
            blocks.push(ParsedBlock::List { ordered, items });
            continue;
        }
        if line.trim_start().starts_with('|') && lines.get(i + 1).is_some_and(|next| is_table_separator(next)) {
            let head = split_row(line);
            let mut rows: Vec<Vec<String>> = Vec::new();
            i += 2;
            while i < lines.len() && lines[i].trim_start().starts_with('|') {
                rows.push(split_row(lines[i]));
                i += 1;
            }
            blocks.push(ParsedBlock::Table { head, rows });
            continue;
        }
        let mut paragraph: Vec<&str> = Vec::new();
        while i < lines.len() && !lines[i].trim().is_empty() && !starts_block(lines[i]) {
            paragraph.push(lines[i].trim());
            i += 1;
        }
        if paragraph.is_empty() {
            paragraph.push(line.trim());
            i += 1;
        }
        blocks.push(ParsedBlock::Paragraph(paragraph.join(" ")));
    }
    blocks
}

#[expect(clippy::too_many_arguments, reason = "Markdown rendering passes the link handler and its addresses")]
fn render_blocks(
    source: &str,
    path: &str,
    ink: Color,
    labels: &Labels,
    handler: &LinkHandler,
    href: LinkHref<'_>,
    k: &Theme,
    ui: Option<&Ui>,
) -> Vec<Block> {
    let parsed = cached_parse_blocks(source);
    render_parsed_blocks(&parsed, path, ink, labels, handler, href, k, ui)
}

#[expect(clippy::too_many_arguments, reason = "Markdown rendering passes the link handler and its addresses")]
fn render_parsed_blocks(
    parsed: &[ParsedBlock],
    path: &str,
    ink: Color,
    labels: &Labels,
    handler: &LinkHandler,
    href: LinkHref<'_>,
    k: &Theme,
    ui: Option<&Ui>,
) -> Vec<Block> {
    let mut blocks = Vec::new();
    for block in parsed {
        match block {
            ParsedBlock::Code(code) => {
                blocks.push(Block { el: code_block(code, blocks.len(), ink, labels, k), mt: 16.0, mb: 16.0 });
            }
            ParsedBlock::Heading { level, text } => {
                let level = *level;
                let font = heading_font(level);
                let heading_ink = if level == 6 { k.text_subtle } else { ink };
                let mut e = col().w_full().min_w(0.0).role("heading").level(level.into()).child(inline(
                    text,
                    font,
                    heading_ink,
                    path,
                    labels,
                    handler,
                    href,
                    k,
                ));
                let (mt, mb, border, pb) = match level {
                    1 => (4.0, 16.0, true, 8.0),
                    2 => (24.0, 12.0, true, 6.0),
                    3 => (20.0, 8.0, false, 0.0),
                    _ => (16.0, 8.0, false, 0.0),
                };
                if border {
                    e = e.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout().pb(pb);
                }
                blocks.push(Block { el: e, mt, mb });
            }
            ParsedBlock::Rule => {
                blocks.push(Block { el: el().w_full().h(1.0).fill(k.hairline).role("separator"), mt: 24.0, mb: 24.0 });
            }
            ParsedBlock::Quote(inner_parsed) => {
                let inner = render_parsed_blocks(inner_parsed, path, k.text_subtle, labels, handler, href, k, ui);
                let (content, inner_top, inner_bottom) = stack_inner(inner);
                let e =
                    el().w_full().border_sides([0.0, 0.0, 0.0, 2.0], k.line).border_layout().pl(16.0).child(content);
                blocks.push(Block { el: e, mt: 16.0_f32.max(inner_top), mb: 16.0_f32.max(inner_bottom) });
            }
            ParsedBlock::List { ordered, items } => {
                let ordered = *ordered;
                let mut list = col().w_full().gap(4.0);
                for (n, item) in items.iter().enumerate() {
                    let text = task_text(item);
                    let content = inline(&text, body(), ink, path, labels, handler, href, k);
                    // A browser draws the dot itself, and sets the numbers in digits of one width.
                    let marker = if ordered {
                        let digits = tabular(body());
                        el().pr(3.5).child(plain_text(format!("{}.", n + 1), digits, ink).nowrap().unselectable())
                    } else {
                        el().pt(9.0).pr(7.5).child(el().size(4.0, 4.0).radius(2.0).fill(ink))
                    };
                    list = list.child(
                        row()
                            .w_full()
                            .items_start()
                            .child(row().w(20.0).shrink().justify_end().child(marker))
                            .child(el().min_w(0.0).grow(1.0).shrink().child(content)),
                    );
                }
                blocks.push(Block { el: list, mt: 12.0, mb: 12.0 });
            }
            ParsedBlock::Table { head, rows } => {
                blocks.push(Block { el: table(head, rows, path, labels, handler, href, k, ui), mt: 16.0, mb: 16.0 });
            }
            ParsedBlock::Paragraph(text) => {
                blocks.push(Block {
                    el: inline(text, body(), ink, path, labels, handler, href, k),
                    mt: 12.0,
                    mb: 12.0,
                });
            }
        }
    }
    blocks
}

fn fence_marker(line: &str) -> Option<&'static str> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("```") {
        Some("```")
    } else if trimmed.starts_with("~~~") {
        Some("~~~")
    } else {
        None
    }
}

/// Covers the hairline with the page colour while the block keyed `target` has the focus ring.
fn block_hairline(target: &str, k: &Theme) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(6.0)
        .focus_ring_for(target.to_owned(), 1.0, 0.0, k.base)
        .inert()
        .a11y_hidden()
}

fn code_block(code: &str, index: usize, ink: Color, labels: &Labels, k: &Theme) -> El {
    let mut hash = DefaultHasher::new();
    (code, index).hash(&mut hash);
    let key = format!("md-pre-{:x}", hash.finish());
    let font = TextStyle { size: 12.0, ..BASE }.lh(20.0).mono();
    let body = plain_text(code.to_owned(), font, ink).nowrap();
    let pre = el()
        .w_full()
        .radius(6.0)
        .clip_rounded(6.0)
        .fill(k.recessed)
        .scroll_x()
        .focusable(true)
        .focus_ring(2.0, -2.0, k.brand)
        .role("group")
        .label(labels.code.clone())
        .key(key.clone())
        .child(el().padding(12.0).child(body));
    ringed(el().w_full().radius(6.0).child(pre).child(block_hairline(&key, k)), 1.0, k.hairline, &[])
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &line[hashes..];
    let first = rest.chars().next()?;
    if !first.is_whitespace() {
        return None;
    }
    let mut content = rest.trim_start();
    content = content.trim_end();
    content = content.trim_end_matches('#');
    content = content.trim_end();
    Some((hashes as u8, content))
}

fn is_rule(line: &str) -> bool {
    let trimmed = line.trim();
    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !matches!(first, '-' | '*' | '_') {
        return false;
    }
    let mut count = 1usize;
    for c in chars {
        if c == first {
            count += 1;
        } else if !c.is_whitespace() {
            return false;
        }
    }
    count >= 3
}

fn strip_quote(line: &str) -> &str {
    let trimmed = line.trim_start();
    let rest = trimmed.strip_prefix('>').unwrap_or(trimmed);
    let mut chars = rest.chars();
    match chars.next() {
        Some(c) if c.is_whitespace() => &rest[c.len_utf8()..],
        _ => rest,
    }
}

fn list_item_text(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let bytes = trimmed.as_bytes();
    let marker_len = match bytes.first()? {
        b'-' | b'*' | b'+' => 1,
        b'0'..=b'9' => {
            let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
            match bytes.get(digits) {
                Some(b'.' | b')') => digits + 1,
                _ => return None,
            }
        }
        _ => return None,
    };
    let rest = &trimmed[marker_len..];
    let first = rest.chars().next()?;
    if !first.is_whitespace() {
        return None;
    }
    Some(rest.trim_start())
}

fn task_text(item: &str) -> String {
    let bytes = item.as_bytes();
    if bytes.len() >= 4 && bytes[0] == b'[' && bytes[2] == b']' && matches!(bytes[1], b' ' | b'x' | b'X') {
        let mut at = 3usize;
        let rest = &item[at..];
        let mut whitespace = 0usize;
        for c in rest.chars() {
            if c.is_whitespace() {
                whitespace += 1;
                at += c.len_utf8();
            } else {
                break;
            }
        }
        if whitespace > 0 {
            let mark = if bytes[1] == b' ' { "☐ " } else { "☑ " };
            return format!("{mark}{}", &item[at..]);
        }
    }
    item.to_owned()
}

fn split_row(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let trimmed = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let trimmed = trimmed.strip_suffix('|').unwrap_or(trimmed);
    trimmed.split('|').map(|cell| cell.trim().to_owned()).collect()
}

fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim();
    let trimmed = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let trimmed = trimmed.strip_suffix('|').unwrap_or(trimmed);
    !trimmed.is_empty() && trimmed.chars().all(|c| matches!(c, ' ' | '\t' | ':' | '|' | '-'))
}

fn starts_block(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with("```") || trimmed.starts_with("~~~") || trimmed.starts_with('>') {
        return true;
    }
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && trimmed[hashes..].chars().next().is_some_and(char::is_whitespace) {
        return true;
    }
    if let Some(first) = trimmed.chars().next() {
        if matches!(first, '-' | '*' | '+')
            && trimmed[first.len_utf8()..].chars().next().is_some_and(char::is_whitespace)
        {
            return true;
        }
        if first.is_ascii_digit() {
            let bytes = trimmed.as_bytes();
            let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
            if matches!(bytes.get(digits), Some(b'.' | b')'))
                && trimmed[digits + 1..].chars().next().is_some_and(char::is_whitespace)
            {
                return true;
            }
        }
    }
    false
}

#[expect(clippy::too_many_arguments, reason = "Markdown rendering passes the link handler and its addresses")]
fn table(
    head: &[String],
    rows: &[Vec<String>],
    path: &str,
    labels: &Labels,
    handler: &LinkHandler,
    href: LinkHref<'_>,
    k: &Theme,
    ui: Option<&Ui>,
) -> El {
    let columns = head.len();
    let mut sizes = ColumnSizes::new(columns);
    let head_font = table_font(true);
    let body_font = table_font(false);
    let mut head_pieces: Vec<Vec<Piece>> = Vec::with_capacity(columns);
    for (column, text) in head.iter().enumerate() {
        let pieces = inline_pieces(text, path, &labels.image);
        sizes.add(column, inline_min_width(&pieces, head_font), inline_width(&pieces, head_font));
        head_pieces.push(pieces);
    }
    let mut row_pieces: Vec<Vec<Vec<Piece>>> = Vec::with_capacity(rows.len());
    for data in rows {
        let mut parsed_row = Vec::with_capacity(columns);
        for column in 0..columns {
            let text = data.get(column).map(String::as_str).unwrap_or("");
            let pieces = inline_pieces(text, path, &labels.image);
            sizes.add(column, inline_min_width(&pieces, body_font), inline_width(&pieces, body_font));
            parsed_row.push(pieces);
        }
        row_pieces.push(parsed_row);
    }
    let mut cells: Vec<El> = Vec::with_capacity(columns * (rows.len() + 1));
    for pieces in &head_pieces {
        let content =
            inline_el(pieces, head_font, k.text_default, k, handler, href).wrap().min_w(0.0).grow(1.0).shrink();
        let cell =
            row().items_center().padding(12.0).fill(k.base).border_sides([0.0, 0.0, 1.0, 0.0], k.fill).border_layout();
        cells.push(cell.child(content));
    }
    for (index, parsed_row) in row_pieces.iter().enumerate() {
        for pieces in parsed_row {
            let content =
                inline_el(pieces, body_font, k.text_default, k, handler, href).wrap().min_w(0.0).grow(1.0).shrink();
            let mut cell_el = row().items_center().padding(12.0);
            if index % 2 == 1 {
                cell_el = cell_el.fill(k.elevated);
            }
            cells.push(cell_el.child(content));
        }
    }
    let key = table_key(path, head, rows);
    let scroll = scroll_table(key.clone(), &sizes, cells, labels, ui, k).key(key.clone()).radius(6.0).clip_rounded(6.0);
    ringed(el().w_full().radius(6.0).child(scroll).child(block_hairline(&key, k)), 1.0, k.hairline, &[])
}

/// The narrowest and widest each column of a table can be, with its padding.
pub(super) struct ColumnSizes {
    mins: Vec<f32>,
    maxs: Vec<f32>,
}

impl ColumnSizes {
    pub(super) fn new(columns: usize) -> ColumnSizes {
        ColumnSizes { mins: vec![24.0; columns], maxs: vec![24.0; columns] }
    }

    /// Counts one cell: the width of its longest word and of its whole line.
    pub(super) fn add(&mut self, column: usize, word: f32, line: f32) {
        if let (Some(min), Some(max)) = (self.mins.get_mut(column), self.maxs.get_mut(column)) {
            *min = min.max(word + 24.0);
            *max = max.max(line + 24.0);
        }
    }
}

/// Lays cells out as a browser lays out a table as wide as its box, which scrolls when the words do not fit.
///
/// `ui` remembers the width of the box under `key`; without it, no cell wraps.
pub(super) fn scroll_table(
    key: String,
    sizes: &ColumnSizes,
    cells: Vec<El>,
    labels: &Labels,
    ui: Option<&Ui>,
    k: &Theme,
) -> El {
    let (tracks, grid_width) = match ui.and_then(|ui| ui.artifacts.measured_width(&key)) {
        Some(available) => table_tracks(&sizes.mins, &sizes.maxs, available),
        None => {
            let track = |&width: &f32| GridTrack::minmax(GridTrack::max_content(), GridTrack::fr(width));
            (sizes.maxs.iter().map(track).collect(), 0.0)
        }
    };
    let mut grid = el().w_full().min_w(0.0).grid_columns(&tracks).children(cells);
    if grid_width > 0.0 {
        grid = grid.w(grid_width);
    }
    let mut scroll = el()
        .w_full()
        .scroll_x()
        .focusable(true)
        .focus_ring(2.0, -2.0, k.brand)
        .role("group")
        .label(labels.table.clone())
        .child(grid);
    if let Some(ui) = ui {
        let lens = Rc::clone(&ui.lens);
        scroll = scroll.on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
            let width = rect[2];
            let ui = lens(s);
            if ui.artifacts.measured_width(&key).is_some_and(|known| (known - width).abs() < 0.01) {
                tx.live_only();
            } else {
                ui.artifacts.set_measured_width(&key, width);
            }
        }));
    }
    scroll
}

fn table_key(path: &str, head: &[String], rows: &[Vec<String>]) -> String {
    let mut hash = DefaultHasher::new();
    path.hash(&mut hash);
    head.hash(&mut hash);
    rows.hash(&mut hash);
    format!("table-{:x}", hash.finish())
}

fn table_tracks(mins: &[f32], maxs: &[f32], available: f32) -> (Vec<GridTrack>, f32) {
    let sum_min: f32 = mins.iter().sum();
    let sum_max: f32 = maxs.iter().sum();
    let (widths, total) = if available <= sum_min {
        (mins.to_vec(), sum_min)
    } else if available >= sum_max {
        let widths = maxs.iter().map(|&max| available * max / sum_max).collect();
        (widths, available)
    } else {
        let spans: Vec<f32> = mins.iter().zip(maxs).map(|(&min, &max)| (max - min).max(0.0)).collect();
        let sum_span: f32 = spans.iter().sum();
        let extra = available - sum_min;
        let widths = mins
            .iter()
            .zip(&spans)
            .map(|(&min, &span)| if sum_span > 0.0 { min + extra * span / sum_span } else { min })
            .collect();
        (widths, available)
    };
    (widths.into_iter().map(GridTrack::fixed).collect(), total)
}
