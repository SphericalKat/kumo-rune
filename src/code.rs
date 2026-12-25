mod highlight;

use std::rc::Rc;

use rune::{Color, Curve, El, GridTrack, LineFill, Span, TxHandler, col, el, row};

use crate::base::{EASE, FAST, Size};
use crate::display::browser_focus;
use crate::type_::MONO;
use crate::{Button, Theme, Ui};

pub use highlight::{CodeLang, Token, highlight};

impl Token {
    pub(crate) fn color(self, k: &Theme) -> Color {
        match self {
            Token::Colors(light, dark) => Color::srgb(if k.dark { dark } else { light }),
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
