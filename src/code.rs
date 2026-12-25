use std::rc::Rc;

use rune::{Color, Curve, El, GridTrack, LineFill, Span, TxHandler, col, el, row};

use crate::base::{EASE, FAST, Size};
use crate::display::browser_focus;
use crate::type_::MONO;
use crate::{Button, Theme, Ui};

/// The kinds of token in highlighted code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Keyword,
    Function,
    Parameter,
    Constant,
    String,
    Comment,
    Tag,
    TagPunctuation,
    Attribute,
    Property,
    Unit,
    MarkdownText,
    MarkdownHeading,
    MarkdownCode,
    MarkdownLink,
    MarkdownLinkUrl,
    MarkdownQuoteLinkUrl,
    MarkdownList,
    MarkdownQuote,
    MarkdownRule,
    MarkdownEscape,
    MarkdownTitle,
    MarkdownReference,
}

impl Token {
    pub(crate) fn color(self, k: &Theme) -> Color {
        match self {
            Token::Keyword => k.code_keyword,
            Token::Function => k.code_function,
            Token::Parameter => k.code_parameter,
            Token::Constant => k.code_constant,
            Token::String => k.code_string,
            Token::Comment => k.code_comment,
            Token::Tag => k.code_tag,
            Token::TagPunctuation => k.code_jsx_punct,
            Token::Attribute if k.dark => k.code_keyword,
            Token::Attribute => k.code_function,
            Token::Property => k.code_property,
            Token::Unit => k.code_unit,
            Token::MarkdownText => k.code_text,
            Token::MarkdownHeading => k.code_constant,
            Token::MarkdownCode => k.code_property,
            Token::MarkdownLink => {
                if k.dark {
                    k.code_text
                } else {
                    k.code_string
                }
            }
            Token::MarkdownLinkUrl => {
                if k.dark {
                    k.code_constant
                } else {
                    k.code_text
                }
            }
            Token::MarkdownQuoteLinkUrl => {
                if k.dark {
                    k.code_constant
                } else {
                    k.code_tag
                }
            }
            Token::MarkdownList => k.code_parameter,
            Token::MarkdownQuote => {
                if k.dark {
                    k.code_text
                } else {
                    k.code_tag
                }
            }
            Token::MarkdownRule => {
                if k.dark {
                    Color::srgb(0x65737e)
                } else {
                    k.code_constant
                }
            }
            Token::MarkdownEscape => {
                if k.dark {
                    k.code_keyword
                } else {
                    k.code_constant
                }
            }
            Token::MarkdownTitle => {
                if k.dark {
                    Color::srgb(0xa0a0a0)
                } else {
                    k.code_string
                }
            }
            Token::MarkdownReference => {
                if k.dark {
                    k.code_constant
                } else {
                    k.code_string
                }
            }
        }
    }
}

/// The languages the built-in highlighter reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeLang {
    TypeScript,
    Tsx,
    JavaScript,
    Jsx,
    Json,
    Jsonc,
    Bash,
    Css,
    Markdown,
}

impl CodeLang {
    /// Reads a language name or alias such as `"ts"` or `"sh"`.
    pub fn from_name(name: &str) -> Option<CodeLang> {
        match name {
            "typescript" | "ts" => Some(CodeLang::TypeScript),
            "tsx" => Some(CodeLang::Tsx),
            "javascript" | "js" | "cjs" | "mjs" => Some(CodeLang::JavaScript),
            "jsx" => Some(CodeLang::Jsx),
            "json" => Some(CodeLang::Json),
            "jsonc" => Some(CodeLang::Jsonc),
            "bash" | "sh" | "zsh" | "shell" => Some(CodeLang::Bash),
            "css" => Some(CodeLang::Css),
            "markdown" | "md" => Some(CodeLang::Markdown),
            _ => None,
        }
    }
}

/// How a [`Code`] block frames its text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeVariant {
    /// A bordered surface with padding.
    #[default]
    Default,
    /// No border, padding or background.
    Plain,
}

/// A highlighted code block with optional line numbers, line highlights and a copy button.
///
/// ```
/// # use kumo_rune::{Code, CodeLang, Theme};
/// let block = Code::new("const x = 1;").lang(CodeLang::TypeScript);
/// # let _ = block.build(Theme::light());
/// ```
pub struct Code<'a> {
    code: String,
    tokens: Vec<(std::ops::Range<usize>, Token)>,
    lang: Option<CodeLang>,
    variant: CodeVariant,
    show_line_numbers: bool,
    highlight_lines: Vec<usize>,
    show_copy_button: bool,
    labels: (String, String),
    ui: Option<&'a Ui>,
    key: String,
}

impl<'a> Code<'a> {
    pub fn new(code: impl Into<String>) -> Code<'a> {
        Code {
            code: code.into(),
            tokens: Vec::new(),
            lang: None,
            variant: CodeVariant::Default,
            show_line_numbers: false,
            highlight_lines: Vec::new(),
            show_copy_button: false,
            labels: ("Copy".into(), "Copied!".into()),
            ui: None,
            key: String::new(),
        }
    }

    /// Colours a byte range by hand. Use [`Code::lang`] to highlight a whole language.
    pub fn token(mut self, range: std::ops::Range<usize>, token: Token) -> Self {
        self.tokens.push((range, token));
        self
    }

    /// Highlights the code with the theme for `lang`.
    pub fn lang(mut self, lang: CodeLang) -> Self {
        self.lang = Some(lang);
        self
    }

    pub fn variant(mut self, variant: CodeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Numbers every line. A single line has no number.
    pub fn show_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    /// Fills these 1-based lines with a tint.
    pub fn highlight_lines(mut self, lines: impl IntoIterator<Item = usize>) -> Self {
        self.highlight_lines = lines.into_iter().collect();
        self
    }

    /// Shows a button that copies the code. It shows on hover, or while it says "Copied!".
    pub fn show_copy_button(mut self, show: bool) -> Self {
        self.show_copy_button = show;
        self
    }

    /// What the copy button says before and after a copy.
    pub fn labels(mut self, copy: impl Into<String>, copied: impl Into<String>) -> Self {
        self.labels = (copy.into(), copied.into());
        self
    }

    /// Remembers the copied state under `key` for two seconds.
    pub fn copies(mut self, ui: &'a Ui, key: impl Into<String>) -> Self {
        self.ui = Some(ui);
        self.key = key.into();
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let plain = self.variant == CodeVariant::Plain;
        let line_count = self.code.split('\n').count();
        let single = line_count == 1;
        let done = self.ui.is_some_and(|ui| ui.is_copied(&self.key));
        let style = MONO.lh(21.125);
        let mut spans: Vec<Span> = if let Some(lang) = self.lang {
            highlight(&self.code, lang)
                .into_iter()
                .map(|(range, kind)| Span::new(range.start, range.end).color(kind.color(k)))
                .collect()
        } else {
            self.tokens.iter().map(|(range, token)| Span::new(range.start, range.end).color(token.color(k))).collect()
        };
        spans.sort_by_key(|s| s.start);
        let mut body = crate::base::say(self.code.clone(), style, k.code_text).nowrap().selectable(true).spans(spans);
        if !self.highlight_lines.is_empty() {
            let ink = if k.dark { Color::WHITE.alpha(0.08) } else { Color::BLACK.alpha(0.05) };
            let outset = if plain { 0.0 } else { 16.0 };
            // Neighbouring lines share one fill, because two fills leave a light line between them.
            let mut runs: Vec<std::ops::Range<usize>> = Vec::new();
            let mut offset = 0usize;
            for (index, line) in self.code.split('\n').enumerate() {
                let end = offset + line.len();
                if self.highlight_lines.contains(&(index + 1)) {
                    match runs.last_mut() {
                        Some(run) if run.end + 1 == offset => run.end = end,
                        _ => runs.push(offset..end),
                    }
                }
                offset = end + 1;
            }
            let fills =
                runs.into_iter().map(|run| LineFill::new(run.start, run.end).bg(ink).radius(0.0).outset(outset, 0.0));
            body = body.line_fills(fills);
        }
        let pad = if plain { 0.0 } else { 16.0 };
        let single_copy = single && self.show_copy_button;
        // Kumo's highlighter makes the scrolling block a Tab stop, with the browser's outline.
        let scroller = || col().scroll_x().focusable(true).focus_ring(1.0, -1.0, browser_focus(k)).label("Code");
        let inner = if single_copy {
            col().w_fit().px(pad).py(pad).child(body.w_fit())
        } else {
            col().w_fit().min_w_frac(1.0).px(pad).py(pad).child(body.w_full())
        };
        let code_area = if self.show_line_numbers && !single {
            let numbers = col()
                .shrink()
                .items_end()
                .pl(12.0)
                .pr(16.0)
                .py(pad)
                .unselectable()
                .a11y_hidden()
                .opacity(0.4)
                .children((1..=line_count).map(|n| crate::base::say(n.to_string(), style, k.text_default)));
            el().w_full()
                .grid_columns(&[GridTrack::max_content(), GridTrack::auto()])
                .child(numbers)
                .child(scroller().min_w(0.0).child(inner))
        } else {
            let e = scroller().child(inner);
            if single_copy { e } else { e.w_full() }
        };
        let mut container = if single_copy { row().w_full().items_center() } else { col().w_full() };
        container = container.hover_group_pointer();
        if !plain {
            container = container.radius(6.0).border(1.0, k.fill).border_layout().fill(k.base);
        }
        let copy = if self.show_copy_button {
            let label = if done { self.labels.1.clone() } else { self.labels.0.clone() };
            let handler = match self.ui {
                Some(ui) => {
                    let lens = Rc::clone(&ui.lens);
                    let (key, text) = (self.key.clone(), self.code.clone());
                    TxHandler::from_erased(move |s, tx| lens(s).copy_for(&key, &text, 2.0, tx))
                }
                None => {
                    let text = self.code.clone();
                    TxHandler::any(move |tx| tx.copy(text.clone()))
                }
            };
            let button =
                Button::new(label).variant(crate::ButtonVariant::Secondary).size(Size::Sm).on_press(handler).build(k);
            let wrap = if single {
                row().px(8.0).shrink_by(0.0).child(button)
            } else {
                let (top, right) = if plain { (0.0, 0.0) } else { (8.0, 8.0) };
                el().pin(None, Some(top), Some(right), None).child(button)
            };
            if done {
                wrap
            } else {
                let curve = Curve::tween_proportional(FAST, EASE);
                wrap.group_opacity(0.0, 1.0).group_motion(curve, curve)
            }
        } else {
            el()
        };
        container = container.child(code_area);
        if self.show_copy_button {
            container = container.child(copy);
        }
        container
    }
}

/// The tokens in `src`, in order, for a highlighter of your own.
///
/// ```
/// # use kumo_rune::{CodeLang, Token, highlight};
/// assert_eq!(highlight("true", CodeLang::Json), vec![(0..4, Token::Property)]);
/// ```
pub fn highlight(src: &str, lang: CodeLang) -> Vec<(std::ops::Range<usize>, Token)> {
    let mut out = Vec::new();
    match lang {
        CodeLang::TypeScript | CodeLang::Tsx | CodeLang::JavaScript | CodeLang::Jsx => {
            let tsx = matches!(lang, CodeLang::Tsx | CodeLang::Jsx);
            let mut lexer = Lexer { src, bytes: src.as_bytes(), out: &mut out, tsx };
            let mut state = TsState::default();
            lexer.scan_js(0, src.len(), false, &mut state);
        }
        CodeLang::Json | CodeLang::Jsonc => lex_json(src, &mut out),
        CodeLang::Bash => lex_bash(src, &mut out),
        CodeLang::Css => lex_css(src, &mut out),
        CodeLang::Markdown => lex_markdown(src, &mut out),
    }
    out.sort_by_key(|(r, _)| r.start);
    out
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    out: &'a mut Vec<(std::ops::Range<usize>, Token)>,
    tsx: bool,
}

#[derive(Clone, Copy, Default)]
struct TsState {
    import_mode: bool,
    decl_mode: bool,
    brace_depth: usize,
    interface_depth: Option<usize>,
    interface_pending: bool,
    paren_depth: usize,
    param_paren: Option<usize>,
    pending_params: bool,
    after_params: bool,
    expect_name: bool,
    expect_interface: bool,
}

impl Lexer<'_> {
    fn push(&mut self, start: usize, end: usize, kind: Token) {
        if start < end {
            self.out.push((start..end, kind));
        }
    }

    fn next_non_ws(&self, mut i: usize, end: usize) -> usize {
        while i < end && self.bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    }

    fn scan_js(&mut self, mut i: usize, end: usize, stop_brace: bool, state: &mut TsState) -> usize {
        while i < end {
            let b = self.bytes[i];
            if stop_brace && b == b'}' && state.brace_depth == 0 {
                return i + 1;
            }
            if b.is_ascii_whitespace() {
                i += 1;
                continue;
            }
            if self.src[i..].starts_with("//") {
                let start = i;
                while i < end && self.bytes[i] != b'\n' {
                    i += 1;
                }
                self.push(start, i, Token::Comment);
                continue;
            }
            if self.src[i..].starts_with("/*") {
                let start = i;
                i += 2;
                while i + 1 < end && &self.bytes[i..i + 2] != b"*/" {
                    i += 1;
                }
                i = (i + 2).min(end);
                self.push(start, i, Token::Comment);
                continue;
            }
            if b == b'"' || b == b'\'' {
                let start = i;
                i = self.scan_quoted(i, end);
                self.push(start, i, Token::String);
                continue;
            }
            if b == b'`' {
                let mut start = i;
                i += 1;
                while i < end {
                    if self.bytes[i] == b'\\' {
                        i = (i + 2).min(end);
                        continue;
                    }
                    if self.bytes[i] == b'`' {
                        i += 1;
                        self.push(start, i, Token::String);
                        break;
                    }
                    if i + 1 < end && self.bytes[i] == b'$' && self.bytes[i + 1] == b'{' {
                        self.push(start, i + 2, Token::String);
                        let mut inner = TsState::default();
                        let after = self.scan_js(i + 2, end, true, &mut inner);
                        i = after;
                        start = i.saturating_sub(1);
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            if self.tsx && b == b'<' {
                let next = self.bytes.get(i + 1).copied();
                if next.is_some_and(|c| c == b'/' || is_ident_start(c)) {
                    i = self.lex_jsx(i);
                    continue;
                }
            }
            if b.is_ascii_digit() {
                let start = i;
                i += 1;
                while i < end
                    && (self.bytes[i].is_ascii_alphanumeric() || self.bytes[i] == b'.' || self.bytes[i] == b'_')
                {
                    i += 1;
                }
                self.push(start, i, Token::Constant);
                continue;
            }
            if is_ident_start(b) {
                let start = i;
                i += 1;
                while i < end && is_ident_continue(self.bytes[i]) {
                    i += 1;
                }
                let word = &self.src[start..i];
                self.classify_word(start, i, word, state);
                continue;
            }
            if b == b'{' {
                if state.interface_pending {
                    state.interface_pending = false;
                    state.interface_depth = Some(state.brace_depth + 1);
                }
                state.brace_depth += 1;
                state.after_params = false;
                i += 1;
                continue;
            }
            if b == b'}' {
                if state.interface_depth == Some(state.brace_depth) {
                    state.interface_depth = None;
                }
                state.brace_depth = state.brace_depth.saturating_sub(1);
                i += 1;
                continue;
            }
            if b == b'(' {
                state.paren_depth += 1;
                if state.pending_params {
                    state.pending_params = false;
                    state.param_paren = Some(state.paren_depth);
                }
                i += 1;
                continue;
            }
            if b == b')' {
                if state.param_paren == Some(state.paren_depth) {
                    state.param_paren = None;
                    state.after_params = true;
                }
                state.paren_depth = state.paren_depth.saturating_sub(1);
                i += 1;
                continue;
            }
            if b == b':' {
                let typed = state.param_paren.is_some()
                    || state.interface_depth == Some(state.brace_depth)
                    || state.after_params;
                if typed {
                    self.push(i, i + 1, Token::Keyword);
                }
                state.after_params = false;
                i += 1;
                continue;
            }
            if b == b'=' {
                if self.bytes.get(i + 1) == Some(&b'>') {
                    self.push(i, i + 2, Token::Keyword);
                    i += 2;
                } else if self.bytes.get(i + 1) == Some(&b'=') {
                    let n = if self.bytes.get(i + 2) == Some(&b'=') { 3 } else { 2 };
                    self.push(i, i + n, Token::Keyword);
                    i += n;
                } else {
                    self.push(i, i + 1, Token::Keyword);
                    state.decl_mode = false;
                    i += 1;
                }
                continue;
            }
            if matches!(b, b'+' | b'-' | b'*' | b'%' | b'!' | b'?' | b'&' | b'|') {
                let two = self.bytes.get(i + 1).is_some_and(|c| *c == b'=' || *c == b'&' || *c == b'|' || *c == b'?');
                let n = if two { 2 } else { 1 };
                self.push(i, i + n, Token::Keyword);
                i += n;
                continue;
            }
            if b == b'/' {
                self.push(i, i + 1, Token::Keyword);
                i += 1;
                continue;
            }
            if b == b';' {
                state.import_mode = false;
                state.decl_mode = false;
                state.after_params = false;
                state.interface_pending = false;
                i += 1;
                continue;
            }
            i += 1;
        }
        i
    }

    fn classify_word(&mut self, start: usize, end: usize, word: &str, state: &mut TsState) {
        let next = self.next_non_ws(end, self.src.len());
        if state.import_mode {
            if word == "from" {
                self.push(start, end, Token::Keyword);
                state.import_mode = false;
            } else if is_keyword(word) {
                self.push(start, end, Token::Keyword);
            }
            return;
        }
        if state.expect_name {
            state.expect_name = false;
            self.push(start, end, Token::Function);
            if state.expect_interface {
                state.expect_interface = false;
                state.interface_pending = true;
            } else {
                state.pending_params = true;
            }
            return;
        }
        if word == "import" {
            self.push(start, end, Token::Keyword);
            state.import_mode = true;
            return;
        }
        if word == "function" {
            self.push(start, end, Token::Keyword);
            state.expect_name = true;
            return;
        }
        if matches!(word, "interface" | "class" | "enum") {
            self.push(start, end, Token::Keyword);
            state.expect_name = true;
            state.expect_interface = word == "interface";
            return;
        }
        if word == "type" && self.bytes.get(next).copied().is_some_and(is_ident_start) {
            self.push(start, end, Token::Keyword);
            state.expect_name = true;
            state.expect_interface = true;
            return;
        }
        if is_keyword(word) {
            self.push(start, end, Token::Keyword);
            if matches!(word, "const" | "let" | "var") {
                state.decl_mode = true;
            }
            return;
        }
        if is_primitive(word) || matches!(word, "true" | "false" | "null" | "undefined") {
            self.push(start, end, Token::Constant);
            return;
        }
        if state.decl_mode {
            self.push(start, end, Token::Constant);
            return;
        }
        if state.param_paren.is_some() {
            self.push(start, end, Token::Parameter);
            return;
        }
        if state.interface_depth == Some(state.brace_depth) {
            let after = self.bytes.get(next).copied();
            if after == Some(b':') {
                self.push(start, end, Token::Parameter);
                return;
            }
            if after == Some(b'?') && self.bytes.get(next + 1) == Some(&b':') {
                self.push(start, end, Token::Parameter);
                return;
            }
        }
        let rest = &self.src[next..];
        if rest.starts_with("=>") {
            self.push(start, end, Token::Parameter);
            return;
        }
        if self.bytes.get(next) == Some(&b'(') {
            self.push(start, end, Token::Function);
            return;
        }
        if word != "Boolean" && word.chars().next().is_some_and(char::is_uppercase) {
            self.push(start, end, Token::Function);
        }
    }

    fn scan_quoted(&self, start: usize, end: usize) -> usize {
        let quote = self.bytes[start];
        let mut i = start + 1;
        while i < end {
            if self.bytes[i] == b'\\' {
                i = (i + 2).min(end);
                continue;
            }
            if self.bytes[i] == quote {
                return i + 1;
            }
            i += 1;
        }
        end
    }

    fn lex_jsx(&mut self, mut i: usize) -> usize {
        let end = self.src.len();
        let start = i;
        i += 1;
        let closing = self.bytes.get(i) == Some(&b'/');
        if closing {
            i += 1;
        }
        self.push(start, i, Token::TagPunctuation);
        let name_start = i;
        while i < end && (is_ident_continue(self.bytes[i]) || matches!(self.bytes[i], b'.' | b'-' | b':')) {
            i += 1;
        }
        let name = &self.src[name_start..i];
        let tag_kind = if name.chars().next().is_some_and(char::is_uppercase) { Token::Constant } else { Token::Tag };
        self.push(name_start, i, tag_kind);
        if closing {
            while i < end && self.bytes[i] != b'>' {
                i += 1;
            }
            if i < end {
                self.push(i, i + 1, Token::TagPunctuation);
                i += 1;
            }
            return i;
        }
        loop {
            while i < end && self.bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= end {
                return i;
            }
            if self.src[i..].starts_with("/>") {
                self.push(i, i + 2, Token::TagPunctuation);
                return i + 2;
            }
            if self.bytes[i] == b'>' {
                self.push(i, i + 1, Token::TagPunctuation);
                i += 1;
                break;
            }
            if is_ident_start(self.bytes[i]) {
                let attr_start = i;
                i += 1;
                while i < end && (is_ident_continue(self.bytes[i]) || matches!(self.bytes[i], b'-' | b':')) {
                    i += 1;
                }
                self.push(attr_start, i, Token::Attribute);
                while i < end && self.bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if self.bytes.get(i) == Some(&b'=') {
                    self.push(i, i + 1, Token::Keyword);
                    i += 1;
                    while i < end && self.bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if i < end && (self.bytes[i] == b'"' || self.bytes[i] == b'\'') {
                        let s = i;
                        i = self.scan_quoted(i, end);
                        self.push(s, i, Token::String);
                    } else if self.bytes.get(i) == Some(&b'{') {
                        self.push(i, i + 1, Token::TagPunctuation);
                        i += 1;
                        let mut inner = TsState::default();
                        i = self.scan_js(i, end, true, &mut inner);
                        self.push(i.saturating_sub(1), i, Token::TagPunctuation);
                    }
                }
            } else {
                i += 1;
            }
        }
        loop {
            if i >= end {
                return i;
            }
            if self.bytes[i] == b'{' {
                self.push(i, i + 1, Token::TagPunctuation);
                i += 1;
                let mut inner = TsState::default();
                i = self.scan_js(i, end, true, &mut inner);
                self.push(i.saturating_sub(1), i, Token::TagPunctuation);
                continue;
            }
            if self.bytes[i] == b'<' {
                let next = self.bytes.get(i + 1).copied();
                if next == Some(b'/') {
                    return self.lex_jsx(i);
                }
                if next.is_some_and(is_ident_start) {
                    i = self.lex_jsx(i);
                    continue;
                }
            }
            i += 1;
        }
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'$'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}

fn is_primitive(word: &str) -> bool {
    matches!(
        word,
        "string" | "boolean" | "number" | "any" | "unknown" | "never" | "void" | "object" | "symbol" | "bigint"
    )
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "async"
            | "await"
            | "break"
            | "case"
            | "catch"
            | "const"
            | "continue"
            | "debugger"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "export"
            | "extends"
            | "finally"
            | "for"
            | "from"
            | "if"
            | "implements"
            | "in"
            | "instanceof"
            | "let"
            | "new"
            | "of"
            | "private"
            | "protected"
            | "public"
            | "readonly"
            | "return"
            | "satisfies"
            | "static"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "try"
            | "typeof"
            | "var"
            | "while"
            | "with"
            | "yield"
            | "abstract"
            | "declare"
            | "keyof"
            | "infer"
            | "asserts"
            | "namespace"
    )
}

fn lex_bash(src: &str, out: &mut Vec<(std::ops::Range<usize>, Token)>) {
    let mut offset = 0usize;
    for line in src.split('\n') {
        let trimmed = line.trim_start();
        let lead = line.len() - trimmed.len();
        if trimmed.starts_with('#') {
            out.push((offset + lead..offset + line.len(), Token::Comment));
        } else if !trimmed.is_empty() {
            let word_end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
            out.push((offset + lead..offset + lead + word_end, Token::Function));
            if word_end < trimmed.len() {
                out.push((offset + lead + word_end..offset + line.len(), Token::String));
            }
        }
        offset += line.len() + 1;
    }
}

fn lex_json(src: &str, out: &mut Vec<(std::ops::Range<usize>, Token)>) {
    let bytes = src.as_bytes();
    let mut i = 0usize;
    let end = bytes.len();
    while i < end {
        let b = bytes[i];
        if b == b'"' {
            let start = i;
            i += 1;
            while i < end {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(end);
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let mut next = i;
            while next < end && bytes[next].is_ascii_whitespace() {
                next += 1;
            }
            let kind = if bytes.get(next) == Some(&b':') { Token::Constant } else { Token::String };
            out.push((start..i, kind));
            continue;
        }
        if b == b'-' || b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < end && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'.' | b'+' | b'-')) {
                i += 1;
            }
            out.push((start..i, Token::Property));
            continue;
        }
        if b.is_ascii_alphabetic() {
            let start = i;
            while i < end && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            let word = &src[start..i];
            if matches!(word, "true" | "false" | "null") {
                out.push((start..i, Token::Property));
            }
            continue;
        }
        i += 1;
    }
}

fn lex_css(src: &str, out: &mut Vec<(std::ops::Range<usize>, Token)>) {
    let bytes = src.as_bytes();
    let mut i = 0usize;
    let end = bytes.len();
    while i < end {
        let b = bytes[i];
        if src[i..].starts_with("/*") {
            let start = i;
            i += 2;
            while i + 1 < end && &bytes[i..i + 2] != b"*/" {
                i += 1;
            }
            i = (i + 2).min(end);
            out.push((start..i, Token::Comment));
            continue;
        }
        if b == b'.' || b == b'#' {
            let start = i;
            i += 1;
            while i < end && (is_ident_continue(bytes[i]) || bytes[i] == b'-') {
                i += 1;
            }
            out.push((start..i, Token::Function));
            continue;
        }
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            let start = i;
            i += 2;
            while i < end && (is_ident_continue(bytes[i]) || bytes[i] == b'-') {
                i += 1;
            }
            out.push((start..i, Token::Parameter));
            continue;
        }
        if b == b':' {
            let start = i;
            i += 1;
            if i < end && bytes[i].is_ascii_alphabetic() {
                while i < end && (is_ident_continue(bytes[i]) || bytes[i] == b'-') {
                    i += 1;
                }
                let mut look = i;
                while look < end && bytes[look].is_ascii_whitespace() {
                    look += 1;
                }
                if bytes.get(look) == Some(&b'{') {
                    i = look + 1;
                }
            }
            out.push((start..i, Token::TagPunctuation));
            continue;
        }
        if b == b'(' || b == b')' {
            out.push((i..i + 1, Token::TagPunctuation));
            i += 1;
            continue;
        }
        if b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < end && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            out.push((start..i, Token::Constant));
            if i < end && bytes[i].is_ascii_alphabetic() {
                let u = i;
                while i < end && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }
                out.push((u..i, Token::Unit));
            }
            continue;
        }
        if is_ident_start(b) {
            let start = i;
            i += 1;
            while i < end && (is_ident_continue(bytes[i]) || bytes[i] == b'-') {
                i += 1;
            }
            let mut next = i;
            while next < end && bytes[next].is_ascii_whitespace() {
                next += 1;
            }
            if bytes.get(next) == Some(&b'(') {
                out.push((start..i, Token::Constant));
            } else if bytes.get(next) == Some(&b':') {
                out.push((start..i, Token::Property));
            }
            continue;
        }
        i += 1;
    }
}

/// Paints Markdown into one colour per character, then merges equal neighbours.
fn lex_markdown(src: &str, out: &mut Vec<(std::ops::Range<usize>, Token)>) {
    let chars: Vec<char> = src.chars().collect();
    let mut offsets: Vec<usize> = src.char_indices().map(|(i, _)| i).collect();
    offsets.push(src.len());
    let count = chars.len();
    let mut paint = vec![Token::MarkdownText; count];
    let mut at = 0usize;
    let mut fence: Option<(char, usize)> = None;
    let mut prev_para = false;
    while at < count {
        let start = at;
        let mut end = at;
        while end < count && chars[end] != '\n' {
            end += 1;
        }
        at = if end < count { end + 1 } else { count };
        let line = &chars[start..end];
        if let Some((fence_char, fence_len)) = fence {
            if md_fence_close(line, fence_char, fence_len) {
                fence = None;
            }
            prev_para = false;
            continue;
        }
        if let Some(open) = md_fence_open(line) {
            fence = Some(open);
            prev_para = false;
            continue;
        }
        md_paint_line(&mut paint, start, end, Token::MarkdownText);
        if line.iter().all(|c| c.is_whitespace()) {
            prev_para = false;
            continue;
        }
        if md_atx(line) {
            md_paint_line(&mut paint, start, end, Token::MarkdownHeading);
            let mut view = MdLine { chars: line, paint: &mut paint, offset: start };
            view.inline(0, line.len(), true, false, 0);
            prev_para = false;
            continue;
        }
        let quote_start = md_quote_start(line);
        if let Some(after_marker) = quote_start {
            md_paint_line(&mut paint, start, end, Token::MarkdownQuote);
            let mut view = MdLine { chars: line, paint: &mut paint, offset: start };
            view.inline(after_marker, line.len(), false, true, 0);
            prev_para = false;
            continue;
        }
        if prev_para && md_setext(line) {
            md_paint_line(&mut paint, start, end, Token::MarkdownHeading);
            prev_para = false;
            continue;
        }
        if md_separator(line) {
            md_paint_line(&mut paint, start, end, Token::MarkdownRule);
            prev_para = false;
            continue;
        }
        if let Some((marker_start, marker_end)) = md_list_marker(line) {
            md_paint_line(&mut paint, start + marker_start, start + marker_end, Token::MarkdownList);
            let mut view = MdLine { chars: line, paint: &mut paint, offset: start };
            view.inline(marker_end, line.len(), false, false, 0);
            prev_para = false;
            continue;
        }
        let mut view = MdLine { chars: line, paint: &mut paint, offset: start };
        view.inline(0, line.len(), false, false, 0);
        prev_para = true;
    }
    let mut run = 0usize;
    while run < count {
        let token = paint[run];
        let mut next = run + 1;
        while next < count && paint[next] == token {
            next += 1;
        }
        let start = offsets[run];
        let end = offsets[next];
        if start < end {
            out.push((start..end, token));
        }
        run = next;
    }
}

fn md_paint_line(paint: &mut [Token], start: usize, end: usize, token: Token) {
    let end = end.min(paint.len());
    if start >= end {
        return;
    }
    for slot in &mut paint[start..end] {
        *slot = token;
    }
}

fn md_fence_open(line: &[char]) -> Option<(char, usize)> {
    let mut p = 0usize;
    while p < line.len() && line[p].is_whitespace() {
        p += 1;
    }
    let ch = *line.get(p)?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let mut q = p;
    while q < line.len() && line[q] == ch {
        q += 1;
    }
    let len = q - p;
    if len < 3 {
        return None;
    }
    if ch == '`' && line[q..].contains(&'`') {
        return None;
    }
    Some((ch, len))
}

fn md_fence_close(line: &[char], ch: char, len: usize) -> bool {
    let mut p = 0usize;
    while p < line.len() && p < 3 && line[p] == ' ' {
        p += 1;
    }
    if line.get(p) != Some(&ch) {
        return false;
    }
    let mut q = p;
    while q < line.len() && line[q] == ch {
        q += 1;
    }
    q - p >= len && line[q..].iter().all(|c| c.is_whitespace())
}

fn md_atx(line: &[char]) -> bool {
    let spaces = line.iter().take_while(|&&c| c == ' ').count();
    if spaces > 3 || line.get(spaces) != Some(&'#') {
        return false;
    }
    let mut q = spaces;
    while q < line.len() && line[q] == '#' {
        q += 1;
    }
    let hashes = q - spaces;
    hashes <= 6 && matches!(line.get(q), Some(' ' | '\t'))
}

fn md_quote_start(line: &[char]) -> Option<usize> {
    let spaces = line.iter().take_while(|&&c| c == ' ').count();
    if spaces > 3 || line.get(spaces) != Some(&'>') {
        return None;
    }
    Some(spaces + 1)
}

fn md_setext(line: &[char]) -> bool {
    let ch = match line.first() {
        Some('=') => '=',
        Some('-') => '-',
        _ => return false,
    };
    let run = line.iter().take_while(|&&c| c == ch).count();
    run >= 3 && line[run..].iter().all(|c| c.is_whitespace())
}

fn md_separator(line: &[char]) -> bool {
    let mut p = 0usize;
    while p < line.len() && p < 3 && line[p] == ' ' {
        p += 1;
    }
    let ch = match line.get(p) {
        Some('-') => '-',
        Some('*') => '*',
        Some('_') => '_',
        _ => return false,
    };
    let mut count = 0usize;
    let mut j = p;
    loop {
        if line.get(j) == Some(&ch) {
            j += 1;
            count += 1;
        } else {
            break;
        }
        let before = j;
        while j < line.len() && line[j] == ' ' && j - before < 2 {
            j += 1;
        }
        if line.get(j) != Some(&ch) {
            break;
        }
    }
    count >= 3 && line[j..].iter().all(|c| *c == ' ' || *c == '\t')
}

fn md_list_marker(line: &[char]) -> Option<(usize, usize)> {
    let p = line.iter().take_while(|&&c| c == ' ' || c == '\t').count();
    let ch = *line.get(p)?;
    if matches!(ch, '-' | '*' | '+') && matches!(line.get(p + 1), Some(' ' | '\t')) {
        return Some((p, p + 1));
    }
    if ch.is_ascii_digit() {
        let mut q = p;
        while q < line.len() && line[q].is_ascii_digit() {
            q += 1;
        }
        if matches!(line.get(q), Some('.' | ')')) && matches!(line.get(q + 1), Some(' ' | '\t')) {
            return Some((p, q + 1));
        }
    }
    None
}

struct MdLine<'a> {
    chars: &'a [char],
    paint: &'a mut [Token],
    offset: usize,
}

impl MdLine<'_> {
    fn paint(&mut self, start: usize, end: usize, token: Token) {
        let low = self.offset.saturating_add(start);
        let high = self.offset.saturating_add(end).min(self.paint.len());
        if low < high {
            for slot in &mut self.paint[low..high] {
                *slot = token;
            }
        }
    }

    fn url_token(&self, heading: bool, quote: bool) -> Token {
        if heading {
            Token::MarkdownHeading
        } else if quote {
            Token::MarkdownQuoteLinkUrl
        } else {
            Token::MarkdownLinkUrl
        }
    }

    fn inline(&mut self, from: usize, to: usize, heading: bool, quote: bool, depth: usize) {
        let chars = self.chars;
        let to = to.min(chars.len());
        let mut i = from.min(to);
        // Marks that nothing closes further on, so a long line is not searched again for each of them.
        let mut unclosed: Vec<(char, usize)> = Vec::new();
        while i < to {
            let ch = chars[i];
            if ch == '\\' && i + 1 < to && md_escapable(chars[i + 1]) {
                self.paint(i, i + 2, Token::MarkdownEscape);
                i += 2;
                continue;
            }
            if ch == '!' && chars.get(i + 1) == Some(&'[') {
                if let Some(close) = md_link(chars, i + 1, to) {
                    self.paint(i + 2, close.label_end, Token::MarkdownLink);
                    if let Some((start, end)) = close.destination {
                        self.paint_destination(start, end, heading, quote, depth);
                    }
                    i = close.end;
                    continue;
                }
            }
            if ch == '[' {
                if let Some(close) = md_link(chars, i, to) {
                    self.paint(close.label_start, close.label_end, Token::MarkdownLink);
                    if depth < 16 {
                        self.inline(close.label_start, close.label_end, false, false, depth + 1);
                    }
                    if let Some((reference_start, reference_end)) = close.reference {
                        self.paint(reference_start, reference_end, Token::MarkdownReference);
                    }
                    if let Some((dest_start, dest_end)) = close.destination {
                        self.paint_destination(dest_start, dest_end, heading, quote, depth);
                    }
                    i = close.end;
                    continue;
                }
            }
            if ch == '`' {
                let mut run = i;
                while run < to && chars[run] == '`' {
                    run += 1;
                }
                let ticks = run - i;
                if let Some(close_end) = md_code_end(chars, run, to, ticks) {
                    let token = if heading { Token::MarkdownHeading } else { Token::MarkdownCode };
                    self.paint(i, close_end, token);
                    i = close_end;
                    continue;
                }
                i = run;
                continue;
            }
            if ch == '<' {
                if let Some((start, end)) = md_autolink(chars, i, to) {
                    let token = self.url_token(heading, quote);
                    self.paint(start, end, token);
                    i = end + 1;
                    continue;
                }
                if chars.get(i + 1) == Some(&'!') && chars.get(i + 2) == Some(&'-') && chars.get(i + 3) == Some(&'-') {
                    let mut j = i + 4;
                    let mut found = None;
                    while j + 2 < to {
                        if chars[j] == '-' && chars[j + 1] == '-' && chars[j + 2] == '>' {
                            found = Some(j + 3);
                            break;
                        }
                        j += 1;
                    }
                    let end = found.unwrap_or(to);
                    self.paint(i, end, Token::Comment);
                    i = end;
                    continue;
                }
            }
            if ch == '~' || ch == '*' || ch == '_' {
                let mut run = i;
                while run < to && chars[run] == ch {
                    run += 1;
                }
                let count = run - i;
                let width = if ch == '~' {
                    if count < 2 { 0 } else { 2 }
                } else if count >= 3 {
                    3
                } else {
                    count
                };
                if width > 0 {
                    let next = i + width;
                    let opens = next < to
                        && !chars[next].is_whitespace()
                        && (ch != '_' || i == 0 || !chars[i - 1].is_alphanumeric());
                    let mut close = None;
                    if opens && !unclosed.contains(&(ch, width)) {
                        close = md_close_delim(chars, next, to, ch, width);
                        if close.is_none() {
                            unclosed.push((ch, width));
                        }
                    }
                    if let Some(close) = close {
                        self.paint(i, close + width, Token::MarkdownText);
                        if depth < 16 {
                            self.inline(next, close, false, false, depth + 1);
                        }
                        i = close + width;
                        continue;
                    }
                    i = run;
                    continue;
                }
            }
            i += 1;
        }
    }

    fn paint_destination(&mut self, start: usize, end: usize, heading: bool, quote: bool, depth: usize) {
        let chars = self.chars;
        let mut a = start.min(chars.len());
        let mut b = end.min(chars.len());
        while a < b && chars[a].is_whitespace() {
            a += 1;
        }
        while b > a && chars[b - 1].is_whitespace() {
            b -= 1;
        }
        if a >= b {
            return;
        }
        let (url_start, url_end, rest) = if chars[a] == '<' {
            match (a + 1..b).find(|&k| chars[k] == '>') {
                Some(gt) => (a + 1, gt, gt + 1),
                None => (a, b, b),
            }
        } else {
            let mut e = a;
            while e < b && !chars[e].is_whitespace() {
                e += 1;
            }
            (a, e, e)
        };
        let token = self.url_token(heading, quote);
        self.paint(url_start, url_end, token);
        if depth >= 16 || rest >= b {
            return;
        }
        let mut r = rest;
        while r < b && chars[r].is_whitespace() {
            r += 1;
        }
        if r < b {
            let quote_char = match chars[r] {
                '"' => Some('"'),
                '\'' => Some('\''),
                '(' => Some(')'),
                _ => None,
            };
            if let Some(closing) = quote_char {
                let mut j = r + 1;
                while j < b && chars[j] != closing {
                    j += 1;
                }
                if j < b {
                    self.paint(r, j + 1, Token::MarkdownTitle);
                }
            }
        }
    }
}

struct MdClose {
    label_start: usize,
    label_end: usize,
    end: usize,
    destination: Option<(usize, usize)>,
    reference: Option<(usize, usize)>,
}

fn md_link(chars: &[char], open: usize, to: usize) -> Option<MdClose> {
    if chars.get(open) != Some(&'[') {
        return None;
    }
    let limit = (open + 1024).min(to);
    let label_end = md_bracket_end(chars, open, limit)?;
    let label_start = open + 1;
    let after = label_end + 1;
    if chars.get(after) == Some(&'(') {
        let close = md_paren_end(chars, after, limit)?;
        return Some(MdClose {
            label_start,
            label_end,
            end: close + 1,
            destination: Some((after + 1, close)),
            reference: None,
        });
    }
    if chars.get(after) == Some(&'[') {
        let reference_end = md_bracket_end(chars, after, limit)?;
        return Some(MdClose {
            label_start,
            label_end,
            end: reference_end + 1,
            destination: None,
            reference: Some((after + 1, reference_end)),
        });
    }
    if after >= to {
        return None;
    }
    let label = &chars[label_start..label_end];
    if label.is_empty() || label.iter().any(|c| c.is_whitespace()) {
        return None;
    }
    Some(MdClose { label_start, label_end, end: after, destination: None, reference: None })
}

fn md_bracket_end(chars: &[char], open: usize, to: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    let to = to.min(chars.len());
    while i < to {
        match chars[i] {
            '\\' => {
                i += 2;
                continue;
            }
            '[' => depth += 1,
            ']' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn md_paren_end(chars: &[char], open: usize, to: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut quote: Option<char> = None;
    let mut i = open;
    let to = to.min(chars.len());
    while i < to {
        let c = chars[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' => depth += 1,
            ')' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn md_code_end(chars: &[char], from: usize, to: usize, ticks: usize) -> Option<usize> {
    let mut j = from;
    while j < to {
        if chars[j] == '`' {
            let mut k = j;
            while k < to && chars[k] == '`' {
                k += 1;
            }
            if k - j == ticks {
                return Some(k);
            }
            j = k;
            continue;
        }
        j += 1;
    }
    None
}

fn md_close_delim(chars: &[char], from: usize, to: usize, ch: char, count: usize) -> Option<usize> {
    let mut j = from;
    while j < to {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if chars[j] == ch {
            let mut k = j;
            while k < to && chars[k] == ch {
                k += 1;
            }
            if k - j == count && j > from && !chars[j - 1].is_whitespace() {
                if ch != '_' || k == to || !chars[k].is_alphanumeric() {
                    return Some(j);
                }
            }
            j = k;
            continue;
        }
        j += 1;
    }
    None
}

fn md_autolink(chars: &[char], open: usize, to: usize) -> Option<(usize, usize)> {
    if chars.get(open) != Some(&'<') {
        return None;
    }
    let mut close = open + 1;
    while close < to && chars[close] != '>' {
        if chars[close] == '<' || chars[close].is_whitespace() && !chars[open + 1..close].contains(&'@') {
            return None;
        }
        close += 1;
    }
    if close >= to {
        return None;
    }
    let content = &chars[open + 1..close];
    if content.is_empty() {
        return None;
    }
    let text: String = content.iter().collect();
    let web = text.starts_with("http://") || text.starts_with("https://") || text.starts_with("ftp://");
    let email = !web
        && !text.chars().any(char::is_whitespace)
        && text.chars().filter(|&c| c == '@').count() == 1
        && text.split_once('@').is_some_and(|(user, host)| !user.is_empty() && host.contains('.'));
    if web || email { Some((open + 1, close)) } else { None }
}

fn md_escapable(c: char) -> bool {
    matches!(
        c,
        '\\' | '`' | '*' | '_' | '{' | '}' | '[' | ']' | '(' | ')' | '#' | '+' | '-' | '.' | '!' | '>' | '~' | '|'
    )
}
