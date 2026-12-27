use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use rune::{Color, Curve, El, GridTrack, LineFill, Span, Tx, TxHandler, col, el, row};
use rune_highlights::{Highlighter, Lang};

use crate::base::{EASE, Size};
use crate::display::browser_focus;
use crate::type_::MONO_LG;
use crate::{Button, SyntaxTheme, Theme, Ui};

/// The coloured byte ranges of a highlighted block, shared with the cache.
type ColoredRuns = Rc<[(Range<usize>, Color)]>;

/// The kinds of token that [`Code`] colours by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Keyword,
    Function,
    Parameter,
    Constant,
}

/// The languages Kumo bundles for highlighting, and Rust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeLang {
    JavaScript,
    TypeScript,
    Jsx,
    Tsx,
    Json,
    Jsonc,
    Html,
    Css,
    Python,
    Yaml,
    Markdown,
    Graphql,
    Sql,
    Bash,
    Shell,
    Diff,
    Hcl,
    Toml,
    Rust,
}

impl CodeLang {
    /// Reads a language name or one of Kumo's aliases, such as `"ts"` or `"sh"`.
    pub fn from_name(name: &str) -> Option<CodeLang> {
        Some(match name {
            "javascript" | "js" | "cjs" | "mjs" => CodeLang::JavaScript,
            "typescript" | "ts" | "cts" | "mts" => CodeLang::TypeScript,
            "jsx" => CodeLang::Jsx,
            "tsx" => CodeLang::Tsx,
            "json" => CodeLang::Json,
            "jsonc" => CodeLang::Jsonc,
            "html" => CodeLang::Html,
            "css" => CodeLang::Css,
            "python" | "py" => CodeLang::Python,
            "yaml" | "yml" => CodeLang::Yaml,
            "markdown" | "md" => CodeLang::Markdown,
            "graphql" | "gql" => CodeLang::Graphql,
            "sql" => CodeLang::Sql,
            "bash" | "sh" | "zsh" => CodeLang::Bash,
            "shell" => CodeLang::Shell,
            "diff" => CodeLang::Diff,
            "hcl" => CodeLang::Hcl,
            "toml" => CodeLang::Toml,
            "rust" | "rs" => CodeLang::Rust,
            _ => return None,
        })
    }

    /// The name the highlighter uses for this language.
    fn highlight_name(self) -> &'static str {
        match self {
            CodeLang::JavaScript => "javascript",
            CodeLang::TypeScript => "typescript",
            CodeLang::Jsx => "jsx",
            CodeLang::Tsx => "tsx",
            CodeLang::Json => "json",
            CodeLang::Jsonc => "jsonc",
            CodeLang::Html => "html",
            CodeLang::Css => "css",
            CodeLang::Python => "python",
            CodeLang::Yaml => "yaml",
            CodeLang::Markdown => "markdown",
            CodeLang::Graphql => "graphql",
            CodeLang::Sql => "sql",
            CodeLang::Bash => "bash",
            CodeLang::Shell => "shell",
            CodeLang::Diff => "diff",
            CodeLang::Hcl => "hcl",
            CodeLang::Toml => "toml",
            CodeLang::Rust => "rust",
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
/// With [`Code::lang`], the block shows plain text in the subtle text colour until the highlighter
/// is ready. On the web, the app must call [`Ui::poll`] so the block redraws when the highlighter
/// loads.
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
    /// Creates a Default block that shows `code` with no language.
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

    /// Highlights the code as `lang`.
    pub fn lang(mut self, lang: CodeLang) -> Self {
        self.lang = Some(lang);
        self
    }

    /// Chooses the frame: Default draws a border and padding, Plain draws neither.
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
        let style = MONO_LG.lh(22.75);
        let runs = self.lang.and_then(|lang| highlight_colors(&self.code, lang, k));
        let mut spans: Vec<Span> = match (self.lang, &runs) {
            (Some(_), Some(runs)) => {
                runs.iter().map(|(range, ink)| Span::new(range.start, range.end).color(*ink)).collect()
            }
            (Some(_), None) => Vec::new(),
            (None, _) => self
                .tokens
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
                .collect(),
        };
        spans.sort_by_key(|s| s.start);
        let text_ink = if self.lang.is_some() && runs.is_none() { k.text_subtle } else { k.code_text };
        let mut body = crate::base::say(self.code.clone(), style, text_ink).nowrap().selectable(true).spans(spans);
        if !self.highlight_lines.is_empty() {
            let ink = k.code_highlight;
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
                // Kumo's `transition-opacity` uses Tailwind's default: 150 ms on the same ease.
                let curve = Curve::tween_proportional(0.15, EASE);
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

/// Keeps the app polling while the highlighter loads, and reports when the view must be built
/// again. Called from [`Ui::poll`].
pub(crate) fn poll(tx: &mut Tx) -> bool {
    if !WAITING.get() {
        return false;
    }
    if still_loading() {
        tx.wake_after(POLL_EVERY);
        return false;
    }
    WAITING.set(false);
    highlights_ready()
}

/// The coloured byte ranges of `code` as `lang` lexes it, for the theme `k`. Returns `None` while
/// the highlighter is not ready, so the caller shows plain text.
pub(crate) fn highlight_colors(code: &str, lang: CodeLang, k: &Theme) -> Option<ColoredRuns> {
    if let Some(runs) = CACHE.with_borrow(|cache| cache.lookup(lang, k.dark, k.syntax, code)) {
        return Some(runs);
    }
    if still_loading() {
        WAITING.set(true);
        return None;
    }
    if !highlights_ready() {
        return None;
    }
    let (tokens, _) = HIGHLIGHTER.with_borrow_mut(|highlighter| highlighter.highlight_checked(rune_lang(lang), code));
    let colors = token_colors_for(lang, k);
    let runs: ColoredRuns = tokens.into_iter().map(|(range, token)| (range, colors[token.index()])).collect();
    CACHE.with_borrow_mut(|cache| cache.store(lang, k.dark, k.syntax, code, Rc::clone(&runs)));
    Some(runs)
}

thread_local! {
    static HIGHLIGHTER: RefCell<Highlighter> = RefCell::new(Highlighter::new());
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
    static WAITING: Cell<bool> = const { Cell::new(false) };
}

/// How many highlighted blocks the cache keeps.
const CACHE_BLOCKS: usize = 64;

/// How many bytes of source the cache keeps.
const CACHE_BYTES: usize = 4 * 1024 * 1024;

/// How often a waiting block asks again, in seconds.
const POLL_EVERY: Duration = Duration::from_millis(100);

/// Light and dark colours of each token name, as Kumo's Shiki themes colour it. Each colour is
/// `0xRRGGBBAA`.
const TOKEN_COLORS: &[(&str, u32, u32)] = &[
    ("attribute", 0x032F62FF, 0xFFC799FF),
    ("attribute.jsx", 0x6F42C1FF, 0xA0A0A0FF),
    ("boolean", 0x005CC5FF, 0xFFFFFFFF),
    ("comment", 0x6A737DFF, 0x8B8B8B94),
    ("comment.doc", 0x6A737DFF, 0x8B8B8B94),
    ("constant", 0x005CC5FF, 0xFFFFFFFF),
    ("constant.builtin", 0x005CC5FF, 0xFFC799FF),
    ("diff.minus", 0xB31D28FF, 0xFF8080FF),
    ("diff.plus", 0x22863AFF, 0x99FFE4FF),
    ("emphasis", 0x24292EFF, 0xFFFFFFFF),
    ("emphasis.strong", 0x24292EFF, 0xFFFFFFFF),
    ("function", 0x6F42C1FF, 0xFFC799FF),
    ("function.definition", 0x6F42C1FF, 0xFFC799FF),
    ("function.method", 0x6F42C1FF, 0xFFC799FF),
    ("keyword", 0xD73A49FF, 0xFFC799FF),
    ("keyword.control", 0xD73A49FF, 0xA0A0A0FF),
    ("keyword.declaration", 0xD73A49FF, 0xA0A0A0FF),
    ("keyword.import", 0xD73A49FF, 0xA0A0A0FF),
    ("keyword.jsdoc", 0xD73A49FF, 0xA0A0A0FF),
    ("keyword.operator", 0xD73A49FF, 0xA0A0A0FF),
    ("label", 0x24292EFF, 0xFFFFFFFF),
    ("link_text", 0x032F62FF, 0xFFFFFFFF),
    ("link_uri", 0x24292EFF, 0xFFC799FF),
    ("markup.strikethrough", 0x24292EFF, 0xFFFFFFFF),
    ("number", 0x005CC5FF, 0xFFC799FF),
    ("operator", 0xD73A49FF, 0xA0A0A0FF),
    ("property", 0x24292EFF, 0xFFFFFFFF),
    ("property.json_key", 0x005CC5FF, 0xFFC799FF),
    ("punctuation.bracket", 0x24292EFF, 0xFFFFFFFF),
    ("punctuation.bracket.html", 0x24292EFF, 0xA0A0A0FF),
    ("punctuation.bracket.jsx", 0x24292EFF, 0xA0A0A0FF),
    ("punctuation.delimiter", 0x24292EFF, 0xFFFFFFFF),
    ("punctuation.delimiter.html", 0x24292EFF, 0xFFFFFFFF),
    ("punctuation.delimiter.jsx", 0xD73A49FF, 0xA0A0A0FF),
    ("punctuation.list_marker", 0xE36209FF, 0xFFFFFFFF),
    ("punctuation.markup", 0x24292EFF, 0xFFFFFFFF),
    ("punctuation.special", 0x032F62FF, 0x99FFE4FF),
    ("selector.class", 0x6F42C1FF, 0xFFC799FF),
    ("selector.id", 0x6F42C1FF, 0xFFC799FF),
    ("selector.pseudo", 0x6F42C1FF, 0xA0A0A0FF),
    ("string", 0x032F62FF, 0x99FFE4FF),
    ("string.escape", 0x005CC5FF, 0xA0A0A0FF),
    ("string.regex", 0x032F62FF, 0xA0A0A0FF),
    ("string.special", 0x005CC5FF, 0xA0A0A0FF),
    ("tag", 0x24292EFF, 0xA0A0A0FF),
    ("tag.component.jsx", 0x005CC5FF, 0xFFC799FF),
    ("tag.doctype", 0x22863AFF, 0xFFC799FF),
    ("tag.jsx", 0x22863AFF, 0xFFC799FF),
    ("text.jsx", 0x24292EFF, 0xFFFFFFFF),
    ("text.literal", 0x24292EFF, 0xFFFFFFFF),
    ("title", 0x005CC5FF, 0xFFC799FF),
    ("type", 0x6F42C1FF, 0xFFC799FF),
    ("type.builtin", 0x005CC5FF, 0xFFC799FF),
    ("type.class", 0x6F42C1FF, 0xFFC799FF),
    ("variable", 0x24292EFF, 0xFFFFFFFF),
    ("variable.parameter", 0xE36209FF, 0xFFFFFFFF),
    ("variable.special", 0x24292EFF, 0xFFFFFFFF),
];

/// Colours that differ from [`TOKEN_COLORS`] for one language only.
fn language_colors(lang: CodeLang) -> &'static [(&'static str, u32, u32)] {
    match lang {
        CodeLang::Css => &[
            ("attribute", 0x6F42C1FF, 0xA0A0A0FF),
            ("function", 0x005CC5FF, 0xFFC799FF),
            ("keyword", 0xD73A49FF, 0xA0A0A0FF),
            ("property", 0x005CC5FF, 0xFFFFFFFF),
            ("punctuation.delimiter", 0x24292EFF, 0xA0A0A0FF),
            ("variable", 0xE36209FF, 0xFFFFFFFF),
        ],
        CodeLang::Diff => &[
            ("attribute", 0x24292EFF, 0xFFFFFFFF),
            ("constant", 0x24292EFF, 0xFFFFFFFF),
            ("function", 0x005CC5FF, 0xFFFFFFFF),
            ("keyword", 0x24292EFF, 0xFFFFFFFF),
            ("number", 0x24292EFF, 0xFFFFFFFF),
            ("variable.parameter", 0x005CC5FF, 0xFFFFFFFF),
        ],
        CodeLang::Graphql => &[
            ("constant", 0x005CC5FF, 0xFFC799FF),
            ("function", 0xE36209FF, 0xFFFFFFFF),
            ("keyword", 0xD73A49FF, 0xA0A0A0FF),
            ("property", 0xE36209FF, 0xFFFFFFFF),
            ("string", 0x6A737DFF, 0x8B8B8B94),
            ("type", 0x005CC5FF, 0xFFC799FF),
            ("variable", 0xE36209FF, 0xFFFFFFFF),
        ],
        CodeLang::Hcl => &[
            ("function", 0x005CC5FF, 0xFFC799FF),
            ("keyword.declaration", 0x6F42C1FF, 0xFFC799FF),
            ("punctuation.special", 0xD73A49FF, 0xFFC799FF),
            ("type.builtin", 0xD73A49FF, 0xA0A0A0FF),
        ],
        CodeLang::Html => &[
            ("attribute", 0x6F42C1FF, 0xFFC799FF),
            ("property", 0x005CC5FF, 0xFFFFFFFF),
            ("selector.pseudo", 0x6F42C1FF, 0xFFC799FF),
            ("tag", 0x22863AFF, 0xFFC799FF),
        ],
        CodeLang::Markdown => &[
            ("comment", 0x24292EFF, 0xFFFFFFFF),
            ("function", 0x24292EFF, 0xFFFFFFFF),
            ("string", 0x24292EFF, 0xFFFFFFFF),
        ],
        CodeLang::Python => &[
            ("constant.builtin", 0x005CC5FF, 0xFFFFFFFF),
            ("function", 0x24292EFF, 0xFFFFFFFF),
            ("function.method", 0x24292EFF, 0xFFFFFFFF),
            ("type", 0x24292EFF, 0xFFFFFFFF),
            ("variable.parameter", 0x24292EFF, 0xFFFFFFFF),
            ("variable.special", 0x005CC5FF, 0xA0A0A0FF),
        ],
        CodeLang::Rust => &[
            ("attribute", 0x24292EFF, 0xFFFFFFFF),
            ("keyword", 0xD73A49FF, 0xA0A0A0FF),
            ("keyword.import", 0xD73A49FF, 0xFFC799FF),
            ("keyword.operator", 0xD73A49FF, 0xFFC799FF),
            ("label", 0x6F42C1FF, 0xFFC799FF),
            ("namespace", 0x6F42C1FF, 0xFFC799FF),
            ("type.builtin", 0x6F42C1FF, 0xFFC799FF),
            ("variable.special", 0x005CC5FF, 0xA0A0A0FF),
        ],
        CodeLang::Shell => &[("string.special", 0x032F62FF, 0x99FFE4FF)],
        CodeLang::Sql => &[("type.builtin", 0xD73A49FF, 0xA0A0A0FF)],
        CodeLang::Toml => &[("constant", 0x005CC5FF, 0xFFC799FF), ("operator", 0x24292EFF, 0xFFFFFFFF)],
        CodeLang::Tsx => &[("constant.builtin", 0x005CC5FF, 0xFFFFFFFF)],
        CodeLang::TypeScript => &[("keyword", 0xD73A49FF, 0xA0A0A0FF), ("punctuation.special", 0xD73A49FF, 0xA0A0A0FF)],
        CodeLang::Yaml => &[("property", 0x22863AFF, 0xFFC799FF)],
        _ => &[],
    }
}

/// The colour of each token type of `lang`, using `k.syntax` when present or Kumo's Shiki tables otherwise.
fn token_colors_for(lang: CodeLang, k: &Theme) -> Vec<Color> {
    match k.syntax {
        Some(syn) => rune_highlights::Token::all().map(|token| syntax_color(token.name(), &syn)).collect(),
        None => token_colors(lang, k.dark),
    }
}

fn syntax_color(name: &str, syn: &SyntaxTheme) -> Color {
    if name == "keyword" || name.starts_with("keyword.") {
        syn.keyword
    } else if name == "operator" {
        syn.operator
    } else if name == "function" || name.starts_with("function.") || name == "constructor" {
        syn.function
    } else if name == "type"
        || name.starts_with("type.")
        || matches!(name, "enum" | "namespace" | "variant" | "selector.class" | "selector.id")
    {
        syn.type_name
    } else if name == "string" || name.starts_with("string.") || name == "link_uri" {
        syn.string
    } else if name == "number" {
        syn.number
    } else if name == "constant" || name.starts_with("constant.") || matches!(name, "boolean" | "preproc") {
        syn.constant
    } else if matches!(name, "variable.parameter" | "variable.jsdoc") {
        syn.parameter
    } else if name == "variable" || name.starts_with("variable.") {
        syn.variable
    } else if name == "property" || name.starts_with("property.") {
        syn.property
    } else if name == "tag" || name.starts_with("tag.") {
        syn.tag
    } else if name == "attribute"
        || name.starts_with("attribute.")
        || matches!(name, "label" | "selector.pseudo" | "title" | "link_text")
    {
        syn.attribute
    } else if name == "punctuation" || name.starts_with("punctuation.") {
        syn.punctuation
    } else if name == "comment" || name.starts_with("comment.") {
        syn.comment
    } else if name == "diff.plus" {
        syn.diff_plus
    } else if name == "diff.minus" {
        syn.diff_minus
    } else {
        syn.text
    }
}

/// The colour of each token type of `lang`, indexed by [`rune_highlights::Token::index`].
fn token_colors(lang: CodeLang, dark: bool) -> Vec<Color> {
    rune_highlights::Token::all()
        .map(|token| {
            let name = token.name();
            let (light, night) = language_colors(lang)
                .iter()
                .chain(TOKEN_COLORS)
                .find(|entry| entry.0 == name)
                .map_or(DEFAULT_COLOR, |&(_, light, night)| (light, night));
            rgba(if dark { night } else { light })
        })
        .collect()
}

/// Ink for text no token colour names: Shiki's default text colour, light and dark.
const DEFAULT_COLOR: (u32, u32) = (0x24292EFF, 0xFFFFFFFF);

fn rgba(value: u32) -> Color {
    Color::srgb_u8((value >> 24) as u8, (value >> 16) as u8, (value >> 8) as u8).alpha((value & 0xFF) as f32 / 255.0)
}

fn rune_lang(lang: CodeLang) -> Lang {
    Lang::from_name(lang.highlight_name()).unwrap_or(Lang::PLAIN)
}

/// Whether the highlighter gives settled results. On the web, it does once `highlights.wasm` loads.
fn highlights_ready() -> bool {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        rune_highlights::web_ready_generation() > 0
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    {
        true
    }
}

/// Whether the highlighter still answers with provisional results.
fn still_loading() -> bool {
    HIGHLIGHTER.with_borrow_mut(|highlighter| highlighter.highlight_checked(rune_lang(CodeLang::JavaScript), "x").1)
}

/// Highlighted blocks, oldest first. The cache keeps the last [`CACHE_BLOCKS`] blocks and at most
/// [`CACHE_BYTES`] of source.
#[derive(Default)]
struct Cache {
    entries: VecDeque<CacheEntry>,
    bytes: usize,
}

struct CacheEntry {
    lang: CodeLang,
    dark: bool,
    syntax: Option<SyntaxTheme>,
    code: String,
    runs: ColoredRuns,
}

impl Cache {
    fn lookup(&self, lang: CodeLang, dark: bool, syntax: Option<SyntaxTheme>, code: &str) -> Option<ColoredRuns> {
        self.entries
            .iter()
            .find(|entry| entry.lang == lang && entry.dark == dark && entry.syntax == syntax && entry.code == code)
            .map(|entry| Rc::clone(&entry.runs))
    }

    fn store(&mut self, lang: CodeLang, dark: bool, syntax: Option<SyntaxTheme>, code: &str, runs: ColoredRuns) {
        if code.len() > CACHE_BYTES {
            return;
        }
        while self.entries.len() >= CACHE_BLOCKS || self.bytes + code.len() > CACHE_BYTES {
            let Some(old) = self.entries.pop_front() else { break };
            self.bytes -= old.code.len();
        }
        self.bytes += code.len();
        self.entries.push_back(CacheEntry { lang, dark, syntax, code: code.to_owned(), runs });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ThemePreset;

    #[test]
    fn custom_themes_produce_distinct_token_colors() {
        let mocha = token_colors_for(CodeLang::Rust, ThemePreset::CatppuccinMocha.theme());
        let nord = token_colors_for(CodeLang::Rust, ThemePreset::Nord.theme());
        assert_ne!(mocha, nord);
    }

    #[test]
    fn cache_differentiates_entries_by_syntax_theme() {
        let mocha = ThemePreset::CatppuccinMocha.theme();
        let nord = ThemePreset::Nord.theme();
        assert!(mocha.dark && nord.dark);

        let code = "fn main() {}";
        let runs_mocha: ColoredRuns = Rc::from([(0..2, mocha.syntax.unwrap().keyword)]);
        let runs_nord: ColoredRuns = Rc::from([(0..2, nord.syntax.unwrap().keyword)]);

        let mut cache = Cache::default();
        cache.store(CodeLang::Rust, true, mocha.syntax, code, Rc::clone(&runs_mocha));
        assert_eq!(cache.lookup(CodeLang::Rust, true, nord.syntax, code).as_deref(), None);

        cache.store(CodeLang::Rust, true, nord.syntax, code, Rc::clone(&runs_nord));
        assert_eq!(cache.lookup(CodeLang::Rust, true, mocha.syntax, code).as_deref(), Some(&runs_mocha[..]));
        assert_eq!(cache.lookup(CodeLang::Rust, true, nord.syntax, code).as_deref(), Some(&runs_nord[..]));
        assert_eq!(cache.lookup(CodeLang::Rust, true, None, code).as_deref(), None);
    }

    #[test]
    fn kumo_defaults_match_exact_token_color_table() {
        let light = ThemePreset::KumoLight.theme();
        let dark = ThemePreset::KumoDark.theme();
        assert!(light.syntax.is_none());
        assert!(dark.syntax.is_none());

        for lang in [CodeLang::JavaScript, CodeLang::Rust, CodeLang::Css, CodeLang::Html] {
            let expected_light: Vec<Color> = rune_highlights::Token::all()
                .map(|token| {
                    let name = token.name();
                    let (l, _) = language_colors(lang)
                        .iter()
                        .chain(TOKEN_COLORS)
                        .find(|entry| entry.0 == name)
                        .map_or(DEFAULT_COLOR, |&(_, l, n)| (l, n));
                    rgba(l)
                })
                .collect();
            let expected_dark: Vec<Color> = rune_highlights::Token::all()
                .map(|token| {
                    let name = token.name();
                    let (_, n) = language_colors(lang)
                        .iter()
                        .chain(TOKEN_COLORS)
                        .find(|entry| entry.0 == name)
                        .map_or(DEFAULT_COLOR, |&(_, l, n)| (l, n));
                    rgba(n)
                })
                .collect();

            assert_eq!(token_colors_for(lang, light), expected_light);
            assert_eq!(token_colors_for(lang, dark), expected_dark);
        }
    }
}
