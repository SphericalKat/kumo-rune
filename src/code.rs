use std::rc::Rc;

use rune::{Color, Curve, El, GridTrack, LineFill, Span, TxHandler, col, el, row};

use crate::base::{EASE, FAST, Size};
use crate::display::browser_focus;
use crate::type_::MONO;
use crate::{Button, Theme, Ui};

/// The kinds of token that [`Code`] colours by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Keyword,
    Function,
    Parameter,
    Constant,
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
            self.tokens
                .iter()
                .map(|(range, token)| {
                    let ink = match token {
                        Token::Keyword => k.code_keyword,
                        Token::Function => k.code_function,
                        Token::Parameter => k.code_parameter,
                        Token::Constant => k.code_constant,
                    };
                    Span::new(range.start, range.end).color(ink)
                })
                .collect()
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Keyword,
    Function,
    Parameter,
    Constant,
    String,
    Comment,
    Tag,
    JsxPunct,
    JsxAttr,
    Property,
    Unit,
    JsonConst,
}

impl Kind {
    fn color(self, k: &Theme) -> Color {
        match self {
            Kind::Keyword => k.code_keyword,
            Kind::Function => k.code_function,
            Kind::Parameter => k.code_parameter,
            Kind::Constant => k.code_constant,
            Kind::String => k.code_string,
            Kind::Comment => k.code_comment,
            Kind::Tag => k.code_tag,
            Kind::JsxPunct => k.code_jsx_punct,
            Kind::JsxAttr => {
                if k.dark {
                    k.code_keyword
                } else {
                    k.code_function
                }
            }
            Kind::Property | Kind::JsonConst => k.code_property,
            Kind::Unit => k.code_unit,
        }
    }
}

fn highlight(src: &str, lang: CodeLang) -> Vec<(std::ops::Range<usize>, Kind)> {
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
    }
    out.sort_by_key(|(r, _)| r.start);
    out
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    out: &'a mut Vec<(std::ops::Range<usize>, Kind)>,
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
    fn push(&mut self, start: usize, end: usize, kind: Kind) {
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
                self.push(start, i, Kind::Comment);
                continue;
            }
            if self.src[i..].starts_with("/*") {
                let start = i;
                i += 2;
                while i + 1 < end && &self.bytes[i..i + 2] != b"*/" {
                    i += 1;
                }
                i = (i + 2).min(end);
                self.push(start, i, Kind::Comment);
                continue;
            }
            if b == b'"' || b == b'\'' {
                let start = i;
                i = self.scan_quoted(i, end);
                self.push(start, i, Kind::String);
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
                        self.push(start, i, Kind::String);
                        break;
                    }
                    if i + 1 < end && self.bytes[i] == b'$' && self.bytes[i + 1] == b'{' {
                        self.push(start, i + 2, Kind::String);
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
                self.push(start, i, Kind::Constant);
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
                    self.push(i, i + 1, Kind::Keyword);
                }
                state.after_params = false;
                i += 1;
                continue;
            }
            if b == b'=' {
                if self.bytes.get(i + 1) == Some(&b'>') {
                    self.push(i, i + 2, Kind::Keyword);
                    i += 2;
                } else if self.bytes.get(i + 1) == Some(&b'=') {
                    let n = if self.bytes.get(i + 2) == Some(&b'=') { 3 } else { 2 };
                    self.push(i, i + n, Kind::Keyword);
                    i += n;
                } else {
                    self.push(i, i + 1, Kind::Keyword);
                    state.decl_mode = false;
                    i += 1;
                }
                continue;
            }
            if matches!(b, b'+' | b'-' | b'*' | b'%' | b'!' | b'?' | b'&' | b'|') {
                let two = self.bytes.get(i + 1).is_some_and(|c| *c == b'=' || *c == b'&' || *c == b'|' || *c == b'?');
                let n = if two { 2 } else { 1 };
                self.push(i, i + n, Kind::Keyword);
                i += n;
                continue;
            }
            if b == b'/' {
                self.push(i, i + 1, Kind::Keyword);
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
                self.push(start, end, Kind::Keyword);
                state.import_mode = false;
            } else if is_keyword(word) {
                self.push(start, end, Kind::Keyword);
            }
            return;
        }
        if state.expect_name {
            state.expect_name = false;
            self.push(start, end, Kind::Function);
            if state.expect_interface {
                state.expect_interface = false;
                state.interface_pending = true;
            } else {
                state.pending_params = true;
            }
            return;
        }
        if word == "import" {
            self.push(start, end, Kind::Keyword);
            state.import_mode = true;
            return;
        }
        if word == "function" {
            self.push(start, end, Kind::Keyword);
            state.expect_name = true;
            return;
        }
        if matches!(word, "interface" | "class" | "enum") {
            self.push(start, end, Kind::Keyword);
            state.expect_name = true;
            state.expect_interface = word == "interface";
            return;
        }
        if word == "type" && self.bytes.get(next).copied().is_some_and(is_ident_start) {
            self.push(start, end, Kind::Keyword);
            state.expect_name = true;
            state.expect_interface = true;
            return;
        }
        if is_keyword(word) {
            self.push(start, end, Kind::Keyword);
            if matches!(word, "const" | "let" | "var") {
                state.decl_mode = true;
            }
            return;
        }
        if is_primitive(word) || matches!(word, "true" | "false" | "null" | "undefined") {
            self.push(start, end, Kind::Constant);
            return;
        }
        if state.decl_mode {
            self.push(start, end, Kind::Constant);
            return;
        }
        if state.param_paren.is_some() {
            self.push(start, end, Kind::Parameter);
            return;
        }
        if state.interface_depth == Some(state.brace_depth) {
            let after = self.bytes.get(next).copied();
            if after == Some(b':') {
                self.push(start, end, Kind::Parameter);
                return;
            }
            if after == Some(b'?') && self.bytes.get(next + 1) == Some(&b':') {
                self.push(start, end, Kind::Parameter);
                return;
            }
        }
        let rest = &self.src[next..];
        if rest.starts_with("=>") {
            self.push(start, end, Kind::Parameter);
            return;
        }
        if self.bytes.get(next) == Some(&b'(') {
            self.push(start, end, Kind::Function);
            return;
        }
        if word != "Boolean" && word.chars().next().is_some_and(char::is_uppercase) {
            self.push(start, end, Kind::Function);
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
        self.push(start, i, Kind::JsxPunct);
        let name_start = i;
        while i < end && (is_ident_continue(self.bytes[i]) || matches!(self.bytes[i], b'.' | b'-' | b':')) {
            i += 1;
        }
        let name = &self.src[name_start..i];
        let tag_kind = if name.chars().next().is_some_and(char::is_uppercase) { Kind::Constant } else { Kind::Tag };
        self.push(name_start, i, tag_kind);
        if closing {
            while i < end && self.bytes[i] != b'>' {
                i += 1;
            }
            if i < end {
                self.push(i, i + 1, Kind::JsxPunct);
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
                self.push(i, i + 2, Kind::JsxPunct);
                return i + 2;
            }
            if self.bytes[i] == b'>' {
                self.push(i, i + 1, Kind::JsxPunct);
                i += 1;
                break;
            }
            if is_ident_start(self.bytes[i]) {
                let attr_start = i;
                i += 1;
                while i < end && (is_ident_continue(self.bytes[i]) || matches!(self.bytes[i], b'-' | b':')) {
                    i += 1;
                }
                self.push(attr_start, i, Kind::JsxAttr);
                while i < end && self.bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if self.bytes.get(i) == Some(&b'=') {
                    self.push(i, i + 1, Kind::Keyword);
                    i += 1;
                    while i < end && self.bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if i < end && (self.bytes[i] == b'"' || self.bytes[i] == b'\'') {
                        let s = i;
                        i = self.scan_quoted(i, end);
                        self.push(s, i, Kind::String);
                    } else if self.bytes.get(i) == Some(&b'{') {
                        self.push(i, i + 1, Kind::JsxPunct);
                        i += 1;
                        let mut inner = TsState::default();
                        i = self.scan_js(i, end, true, &mut inner);
                        self.push(i.saturating_sub(1), i, Kind::JsxPunct);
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
                self.push(i, i + 1, Kind::JsxPunct);
                i += 1;
                let mut inner = TsState::default();
                i = self.scan_js(i, end, true, &mut inner);
                self.push(i.saturating_sub(1), i, Kind::JsxPunct);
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

fn lex_bash(src: &str, out: &mut Vec<(std::ops::Range<usize>, Kind)>) {
    let mut offset = 0usize;
    for line in src.split('\n') {
        let trimmed = line.trim_start();
        let lead = line.len() - trimmed.len();
        if trimmed.starts_with('#') {
            out.push((offset + lead..offset + line.len(), Kind::Comment));
        } else if !trimmed.is_empty() {
            let word_end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
            out.push((offset + lead..offset + lead + word_end, Kind::Function));
            if word_end < trimmed.len() {
                out.push((offset + lead + word_end..offset + line.len(), Kind::String));
            }
        }
        offset += line.len() + 1;
    }
}

fn lex_json(src: &str, out: &mut Vec<(std::ops::Range<usize>, Kind)>) {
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
            let kind = if bytes.get(next) == Some(&b':') { Kind::Constant } else { Kind::String };
            out.push((start..i, kind));
            continue;
        }
        if b == b'-' || b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < end && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'.' | b'+' | b'-')) {
                i += 1;
            }
            out.push((start..i, Kind::JsonConst));
            continue;
        }
        if b.is_ascii_alphabetic() {
            let start = i;
            while i < end && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            let word = &src[start..i];
            if matches!(word, "true" | "false" | "null") {
                out.push((start..i, Kind::JsonConst));
            }
            continue;
        }
        i += 1;
    }
}

fn lex_css(src: &str, out: &mut Vec<(std::ops::Range<usize>, Kind)>) {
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
            out.push((start..i, Kind::Comment));
            continue;
        }
        if b == b'.' || b == b'#' {
            let start = i;
            i += 1;
            while i < end && (is_ident_continue(bytes[i]) || bytes[i] == b'-') {
                i += 1;
            }
            out.push((start..i, Kind::Function));
            continue;
        }
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            let start = i;
            i += 2;
            while i < end && (is_ident_continue(bytes[i]) || bytes[i] == b'-') {
                i += 1;
            }
            out.push((start..i, Kind::Parameter));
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
            out.push((start..i, Kind::JsxPunct));
            continue;
        }
        if b == b'(' || b == b')' {
            out.push((i..i + 1, Kind::JsxPunct));
            i += 1;
            continue;
        }
        if b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < end && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            out.push((start..i, Kind::Constant));
            if i < end && bytes[i].is_ascii_alphabetic() {
                let u = i;
                while i < end && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }
                out.push((u..i, Kind::Unit));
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
                out.push((start..i, Kind::Constant));
            } else if bytes.get(next) == Some(&b':') {
                out.push((start..i, Kind::Property));
            }
            continue;
        }
        i += 1;
    }
}
