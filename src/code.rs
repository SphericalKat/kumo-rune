use std::cell::{Cell, RefCell};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use rune::{Anim, Color, Cursor, Curve, El, GridTrack, LineFill, Span, TextStyle, Tx, TxHandler, col, el, row};
use rune_headless as headless;
use rune_highlights::{Highlighter, Lang};

use crate::base::{EASE, PRESS_DOWN, PRESS_UP, SHADOW_XS, instead_of, keyboard_rings, ringed, still};
use crate::display::browser_focus;
use crate::type_::{MONO_LG, XS};
use crate::{SyntaxTheme, Theme, Ui};

/// The coloured byte ranges of a highlighted block, shared with the cache.
type ColoredRuns = Rc<[(Range<usize>, Color)]>;

/// Pre-sorted Rune spans for a highlighted block, shared with the cache.
type SharedSpans = Rc<[Span]>;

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
        let runs = self.lang.and_then(|lang| highlight_entry(&self.code, lang, k));
        let text_ink = if self.lang.is_some() && runs.is_none() { k.text_subtle } else { k.code_text };
        // Compute line highlight fills while borrowing `&self.code`, before moving it into `say`.
        let highlight_fills = if !self.highlight_lines.is_empty() {
            let ink = k.code_highlight;
            let outset = if plain { 0.0 } else { 16.0 };
            let mut wanted = self.highlight_lines;
            wanted.sort_unstable();
            wanted.dedup();
            // Neighbouring lines share one fill, because two fills leave a light line between them.
            let mut line_runs: Vec<std::ops::Range<usize>> = Vec::new();
            let mut offset = 0usize;
            let mut cursor = 0usize;
            for (index, line) in self.code.split('\n').enumerate() {
                let end = offset + line.len();
                let number = index + 1;
                while cursor < wanted.len() && wanted[cursor] < number {
                    cursor += 1;
                }
                if cursor < wanted.len() && wanted[cursor] == number {
                    match line_runs.last_mut() {
                        Some(run) if run.end + 1 == offset => run.end = end,
                        _ => line_runs.push(offset..end),
                    }
                    cursor += 1;
                }
                offset = end + 1;
            }
            Some(
                line_runs
                    .into_iter()
                    .map(|run| LineFill::new(run.start, run.end).bg(ink).radius(0.0).outset(outset, 0.0))
                    .collect::<Vec<_>>(),
            )
        } else {
            None
        };
        let (body_text, copy_code) =
            if self.show_copy_button { (self.code.clone(), Some(self.code)) } else { (self.code, None) };
        let mut body = crate::base::say(body_text, style, text_ink).nowrap().selectable(true);
        body = match (self.lang, &runs) {
            (Some(_), Some((_, spans))) => body.spans_shared(Rc::clone(spans)),
            (Some(_), None) => body,
            (None, _) => {
                let mut spans: Vec<Span> = self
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
                    .collect();
                spans.sort_by_key(|s| s.start);
                body.spans(spans)
            }
        };
        if let Some(fills) = highlight_fills {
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
            let text = copy_code.unwrap_or_default();
            let handler = match self.ui {
                Some(ui) => {
                    let lens = Rc::clone(&ui.lens);
                    let key = self.key.clone();
                    TxHandler::from_erased(move |s, tx| lens(s).copy_for(&key, &text, 2.0, tx))
                }
                None => TxHandler::any(move |tx| tx.copy(text.clone())),
            };
            // Keep `done` and `!done` on one keyed button tree so focus stays on the button
            // across press and 2s expiry, and keep `group_opacity` on leaf siblings (face, label,
            // and pointer focus ring) so hovering a code block mid-scroll never opens an unfolded
            // `Kind::Layer` that spills Rune's spatial scroll scope.
            // Kumo's `transition-opacity` uses Tailwind's default: 150 ms on the same ease.
            let curve = Curve::tween_proportional(0.15, EASE);
            let rest = if done { 1.0 } else { 0.0 };
            let corners = [6.0; 4];
            let face = ringed(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners(corners).fill(k.base).hover_fill(k.tint),
                1.0,
                k.line,
                SHADOW_XS,
            )
            .group_press()
            .press_fill(k.interact)
            .press_motion(PRESS_DOWN, PRESS_UP)
            .group_opacity(rest, 1.0)
            .group_motion(curve, curve)
            .group_focus_within("code-copy-btn")
            .animated_changes()
            .frame_motion(Anim::INSTANT)
            .opacity_motion(curve)
            .a11y_hidden();
            let font = TextStyle { weight: 500.0, ..XS };
            let text_leaf = crate::base::say(label.clone(), font, k.text_default)
                .inert()
                .a11y_hidden()
                .group_opacity(rest, 1.0)
                .group_motion(curve, curve)
                .group_focus_within("code-copy-btn")
                .animated_changes()
                .frame_motion(Anim::INSTANT)
                .opacity_motion(curve);
            let pointer_ring = el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .corners(corners)
                .focus_ring(1.0, 0.0, instead_of(k.line, k.focus_soft(), k.canvas))
                .focus_ring_always()
                .inert()
                .a11y_hidden()
                .group_opacity(rest, 1.0)
                .group_motion(curve, curve)
                .group_focus_within("code-copy-btn")
                .animated_changes()
                .frame_motion(Anim::INSTANT)
                .opacity_motion(curve);
            let kb_ring = el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .corners(corners)
                .focus_ring(2.0, 0.0, k.brand)
                .inert()
                .a11y_hidden();
            let e = row()
                .h(26.0)
                .px(8.0)
                .items_center()
                .justify_center()
                .corners(corners)
                .unselectable()
                .cursor(Cursor::Pointer)
                .no_focus_ring()
                .press_group()
                .child(face)
                .child(text_leaf)
                .child(pointer_ring)
                .children(keyboard_rings(kb_ring));
            let button = headless::Button::new(still(e)).label(label).on_press(handler).build().key("code-copy-btn");
            if single {
                row().px(8.0).shrink_by(0.0).child(button)
            } else {
                let (top, right) = if plain { (0.0, 0.0) } else { (8.0, 8.0) };
                el().pin(None, Some(top), Some(right), None).child(button)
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
    highlight_entry(code, lang, k).map(|(runs, _)| runs)
}

/// Pre-sorted Rune spans for `code` as `lang` lexes it, for the theme `k`.
pub(crate) fn highlight_spans(code: &str, lang: CodeLang, k: &Theme) -> Option<SharedSpans> {
    highlight_entry(code, lang, k).map(|(_, spans)| spans)
}

fn highlight_entry(code: &str, lang: CodeLang, k: &Theme) -> Option<(ColoredRuns, SharedSpans)> {
    if let Some(hit) = CACHE.with_borrow_mut(|cache| cache.lookup(lang, k.dark, k.syntax, code)) {
        return Some(hit);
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
    let mut spans: Vec<Span> = runs.iter().map(|(range, ink)| Span::new(range.start, range.end).color(*ink)).collect();
    spans.sort_by_key(|s| s.start);
    let spans: SharedSpans = spans.into();
    CACHE.with_borrow_mut(|cache| cache.store(lang, k.dark, k.syntax, code, Rc::clone(&runs), Rc::clone(&spans)));
    Some((runs, spans))
}

type TokenColorTable = [[Option<Rc<[Color]>>; 2]; 19];

thread_local! {
    static HIGHLIGHTER: RefCell<Highlighter> = RefCell::new(Highlighter::new());
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
    static TOKEN_COLOR_CACHE: RefCell<TokenColorTable> = RefCell::new(std::array::from_fn(|_| [None, None]));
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
fn token_colors_for(lang: CodeLang, k: &Theme) -> Rc<[Color]> {
    match k.syntax {
        Some(syn) => rune_highlights::Token::all().map(|token| syntax_color(token.name(), &syn)).collect(),
        None => TOKEN_COLOR_CACHE.with_borrow_mut(|cache| {
            let slot = &mut cache[lang as usize][usize::from(k.dark)];
            if let Some(colors) = slot {
                return Rc::clone(colors);
            }
            let colors: Rc<[Color]> = token_colors(lang, k.dark).into();
            *slot = Some(Rc::clone(&colors));
            colors
        }),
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

/// Highlighted blocks, keyed by a hash of `(lang, dark, code)` with exact key verification on hit.
/// The cache keeps the last [`CACHE_BLOCKS`] blocks and at most [`CACHE_BYTES`] of source.
#[derive(Default)]
struct Cache {
    buckets: HashMap<u64, Vec<CacheEntry>>,
    order: VecDeque<(u64, u64)>,
    next_id: u64,
    count: usize,
    bytes: usize,
}

struct CacheEntry {
    id: u64,
    lang: CodeLang,
    dark: bool,
    syntax: Option<SyntaxTheme>,
    code: String,
    runs: ColoredRuns,
    spans: SharedSpans,
}

fn cache_hash(lang: CodeLang, dark: bool, code: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    (lang as u8, dark, code.len(), code).hash(&mut hasher);
    hasher.finish()
}

impl Cache {
    fn lookup(
        &mut self,
        lang: CodeLang,
        dark: bool,
        syntax: Option<SyntaxTheme>,
        code: &str,
    ) -> Option<(ColoredRuns, SharedSpans)> {
        let hash = cache_hash(lang, dark, code);
        let bucket = self.buckets.get(&hash)?;
        let entry = bucket
            .iter()
            .find(|entry| entry.lang == lang && entry.dark == dark && entry.syntax == syntax && entry.code == code)?;
        let id = entry.id;
        let hit = (Rc::clone(&entry.runs), Rc::clone(&entry.spans));
        if self.order.back() != Some(&(hash, id)) {
            if let Some(pos) = self.order.iter().position(|&item| item == (hash, id)) {
                self.order.remove(pos);
            }
            self.order.push_back((hash, id));
        }
        Some(hit)
    }

    fn store(
        &mut self,
        lang: CodeLang,
        dark: bool,
        syntax: Option<SyntaxTheme>,
        code: &str,
        runs: ColoredRuns,
        spans: SharedSpans,
    ) {
        if code.len() > CACHE_BYTES {
            return;
        }
        let hash = cache_hash(lang, dark, code);
        // Replace an existing entry for the exact same key rather than duplicating it.
        if let Some(bucket) = self.buckets.get_mut(&hash)
            && let Some(pos) = bucket.iter().position(|entry| {
                entry.lang == lang && entry.dark == dark && entry.syntax == syntax && entry.code == code
            })
        {
            let old = bucket.swap_remove(pos);
            self.bytes -= old.code.len();
            self.count -= 1;
            if let Some(order_pos) = self.order.iter().position(|&item| item == (hash, old.id)) {
                self.order.remove(order_pos);
            }
        }
        while self.count >= CACHE_BLOCKS || self.bytes + code.len() > CACHE_BYTES {
            let Some((old_hash, old_id)) = self.order.pop_front() else { break };
            if let Some(bucket) = self.buckets.get_mut(&old_hash) {
                if let Some(pos) = bucket.iter().position(|entry| entry.id == old_id) {
                    let old = bucket.swap_remove(pos);
                    self.bytes -= old.code.len();
                    self.count -= 1;
                }
                if bucket.is_empty() {
                    self.buckets.remove(&old_hash);
                }
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        self.bytes += code.len();
        self.count += 1;
        self.order.push_back((hash, id));
        self.buckets.entry(hash).or_default().push(CacheEntry {
            id,
            lang,
            dark,
            syntax,
            code: code.to_owned(),
            runs,
            spans,
        });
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
        assert_ne!(&*mocha, &*nord);
    }

    #[test]
    fn cache_differentiates_entries_by_syntax_theme() {
        let mocha = ThemePreset::CatppuccinMocha.theme();
        let nord = ThemePreset::Nord.theme();
        assert!(mocha.dark && nord.dark);

        let code = "fn main() {}";
        let runs_mocha: ColoredRuns = Rc::from([(0..2, mocha.syntax.unwrap().keyword)]);
        let spans_mocha: SharedSpans = Rc::from([Span::new(0, 2).color(mocha.syntax.unwrap().keyword)]);
        let runs_nord: ColoredRuns = Rc::from([(0..2, nord.syntax.unwrap().keyword)]);
        let spans_nord: SharedSpans = Rc::from([Span::new(0, 2).color(nord.syntax.unwrap().keyword)]);

        let mut cache = Cache::default();
        cache.store(CodeLang::Rust, true, mocha.syntax, code, Rc::clone(&runs_mocha), Rc::clone(&spans_mocha));
        assert!(cache.lookup(CodeLang::Rust, true, nord.syntax, code).is_none());

        cache.store(CodeLang::Rust, true, nord.syntax, code, Rc::clone(&runs_nord), Rc::clone(&spans_nord));
        assert_eq!(
            cache.lookup(CodeLang::Rust, true, mocha.syntax, code).map(|(r, _)| r).as_deref(),
            Some(&runs_mocha[..])
        );
        assert_eq!(
            cache.lookup(CodeLang::Rust, true, nord.syntax, code).map(|(r, _)| r).as_deref(),
            Some(&runs_nord[..])
        );
        assert!(cache.lookup(CodeLang::Rust, true, None, code).is_none());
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

            assert_eq!(&*token_colors_for(lang, light), expected_light.as_slice());
            assert_eq!(&*token_colors_for(lang, dark), expected_dark.as_slice());
        }
    }
}
