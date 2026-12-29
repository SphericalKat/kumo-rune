use rune::{CaretStyle, Color, Cursor, EditLens, El, IntoPressHandler, TextEdit, TextStyle, Tx, row, text_input};

use crate::Theme;
use crate::base::{
    PRESS_DOWN, PRESS_UP, Size, Wire, field_width, focus_ring, ringed, selection_color, still, tab_select, wired,
};
use crate::field::{FieldError, under_error};
use crate::type_::{BASE, XS};

/// Height, side padding, inner padding, radius and text for a field size.
pub(crate) fn metrics(size: Size) -> (f32, f32, f32, f32, TextStyle) {
    let h = size.points();
    match size {
        Size::Xs => (h, 6.0, 4.0, 4.0, XS),
        Size::Sm => (h, 8.0, 6.0, 6.0, XS),
        Size::Base => (h, 12.0, 8.0, 8.0, BASE),
        Size::Lg => (h, 16.0, 10.0, 8.0, BASE),
    }
}

/// Chrome draws a caret and a selection at the font's height, while Rune trims its caret by a fifth of the
/// line box and fills the selection with the whole line box. Use the font's line height for the caret, and
/// its rounded ascent plus descent for the selection.
pub(crate) fn field_line(edit: &TextEdit, font: TextStyle) -> f32 {
    if edit.anchor == edit.focus {
        return font.line_px();
    }
    if font.size > 12.0 { (0.96875 * font.size).round() + (0.2412 * font.size).round() } else { font.line_px() }
}

/// The surface and ring of a field. The ring thickens while focus is inside.
pub(crate) fn field_box(e: El, k: &Theme, radius: f32, invalid: bool) -> El {
    let (rest, focused) = if invalid { (k.danger, k.danger) } else { (k.line, k.focus_soft()) };
    still(ringed(e.radius(radius).fill(k.control), 1.0, rest, &[]))
        .focus_within_flat()
        .focus_within_ring(1.5, 0.0, focused)
}

/// A text field without a surface.
pub(crate) fn bare(edit: &TextEdit, style: TextStyle, k: &Theme, placeholder: &str) -> El {
    text_input(edit, style)
        .color(k.text_default)
        .caret_color(k.text_default)
        .caret_style(CaretStyle::new().width(1.0))
        .placeholder(placeholder, k.text_placeholder)
        .focus_ring(0.0, 0.0, Color::TRANSPARENT)
        .single_line()
}

macro_rules! field_setters {
    () => {
        /// Text shown while the field is empty.
        pub fn placeholder(mut self, text: impl Into<String>) -> Self {
            self.placeholder = text.into();
            self
        }

        /// The name screen readers read. A `Field`'s label is only visible text.
        pub fn label(mut self, text: impl Into<String>) -> Self {
            self.label = Some(text.into());
            self
        }

        /// Draws the error ring.
        pub fn invalid(mut self, invalid: bool) -> Self {
            self.invalid = invalid;
            self
        }

        /// Stops edits and dims the text.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.disabled = disabled;
            self
        }

        /// Shows the value without letting edits change it.
        pub fn read_only(self, read_only: bool) -> Self {
            self.with(move |e| e.read_only(read_only))
        }

        /// Where your app keeps the text: `.on_edit(|s: &mut App| &mut s.field)`. Without it the field is read-only.
        pub fn on_edit<S: 'static>(self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
            self.edit_lens(rune::EditLens::new(f))
        }

        /// The text as an erased lens, for our own callers that build their own `EditLens`.
        pub(crate) fn edit_lens(mut self, lens: rune::EditLens) -> Self {
            self.lens = Some(lens);
            self
        }

        /// Runs after each edit.
        pub fn on_change<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
            self.with(move |e| e.on_input_change(f))
        }

        /// The element key, for handlers that reach the field by key.
        pub fn key(self, key: impl Into<String>) -> Self {
            let key = key.into();
            self.with(move |e| e.key(key))
        }

        /// Changes the text element itself.
        pub fn with(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
            self.wire.push(Box::new(f));
            self
        }
    };
}

pub(crate) use field_setters;

/// A one-line text field.
///
/// Tab and Shift+Tab select its text. A click, a press on its label, or a focus from code keeps the caret where it was.
///
/// ```
/// # use kumo_rune::{Input, Theme};
/// # use rune::TextEdit;
/// struct App { name: TextEdit }
/// let s = App { name: TextEdit::default() };
/// Input::new(&s.name).placeholder("Name").error("A name is required").on_edit(|s: &mut App| &mut s.name)
///     .build(Theme::light());
/// ```
///
/// Add handlers to the text element with `with`. `on_submit` runs on Enter, and `on_focus_change` runs with `false`
/// when focus leaves the field.
///
/// ```
/// # use kumo_rune::{Input, Theme};
/// # use rune::TextEdit;
/// struct App { name: TextEdit, submitted: bool, left: bool }
/// let s = App { name: TextEdit::default(), submitted: false, left: false };
/// Input::new(&s.name)
///     .on_edit(|s: &mut App| &mut s.name)
///     .with(|e| e.on_submit(|s: &mut App, _tx| s.submitted = true))
///     .with(|e| e.on_focus_change(|s: &mut App, focused, _tx| s.left = !focused))
///     .build(Theme::light());
/// ```
pub struct Input<'a> {
    pub(crate) edit: &'a TextEdit,
    placeholder: String,
    label: Option<String>,
    size: Size,
    width: Option<f32>,
    invalid: bool,
    disabled: bool,
    mono: bool,
    focusable_when_disabled: bool,
    error: Option<FieldError>,
    lens: Option<EditLens>,
    wire: Vec<Wire>,
}

impl<'a> Input<'a> {
    /// A field bound to `edit`.
    pub fn new(edit: &'a TextEdit) -> Input<'a> {
        Input {
            edit,
            placeholder: String::new(),
            label: None,
            size: Size::Base,
            width: None,
            invalid: false,
            disabled: false,
            mono: false,
            focusable_when_disabled: true,
            error: None,
            lens: None,
            wire: Vec::new(),
        }
    }

    field_setters!();

    /// Shows `error` under the field and draws its ring red. Pass text, an `El` for rich content, or an
    /// `Option` of either. An empty message shows nothing.
    pub fn error(mut self, error: impl Into<FieldError>) -> Self {
        self.error = error.into().present();
        self.invalid |= self.error.is_some();
        self
    }

    /// Whether a disabled input stays in the focus order inside a `Toolbar`. On by default.
    /// Outside a toolbar the option has no effect.
    pub fn focusable_when_disabled(mut self, focusable: bool) -> Self {
        self.focusable_when_disabled = focusable;
        self
    }

    /// The control height.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The field's width. Without it the field fills a column or a grid cell, and is as wide as a browser makes it
    /// (about 20 characters) in a row or a plain `el`.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// The width this builder was given, if any.
    pub(crate) fn width_of(&self) -> Option<f32> {
        self.width
    }

    /// Whether this builder is disabled.
    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Whether a `Toolbar` keeps this input in the focus order while it is disabled. Only a `Toolbar` reads it.
    pub(crate) fn keeps_focus_when_disabled(&self) -> bool {
        self.focusable_when_disabled
    }

    /// Draws the text in the monospaced font.
    pub(crate) fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// The text element alone, with its padding, for a container that draws the surface.
    pub(crate) fn face(self, k: &Theme) -> El {
        let (h, pad, _, _, font) = metrics(self.size);
        let font = if self.mono { font.mono() } else { font };
        let ink = if self.disabled { k.text_inactive } else { k.text_default };
        let name = self.label.unwrap_or_else(|| self.placeholder.clone());
        let line = field_line(self.edit, font);
        let fitted = font.lh(line);
        let e = bare(self.edit, fitted, k, &self.placeholder)
            .color(ink)
            .caret_color(ink)
            .label(name)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .h(h)
            .pt((h - line) / 2.0)
            .px(pad)
            .selection_color(selection_color(k));
        let e = match self.lens.clone() {
            Some(lens) => e.on_edit_handler(lens.clone()).chain_on_focus_within_change_handler(tab_select(lens, true)),
            None => e.select_all_on_focus(true),
        };
        let e = match self.width {
            Some(w) => e.w(w),
            None => e.w_full().min_w(intrinsic(self.size)),
        };
        wired(e, self.wire)
    }

    /// Draws the field.
    pub fn build(mut self, k: &Theme) -> El {
        let (_, _, _, radius, _) = metrics(self.size);
        let (invalid, width, error) = (self.invalid, self.width, self.error.take());
        let e = field_box(row(), k, radius, invalid).child(self.face(k).shrink());
        let e = if let Some(w) = width { e.w(w) } else { e };
        match error {
            Some(error) => under_error(e, error, k),
            None => e,
        }
    }
}

/// The width a browser gives a bare input of this size.
pub(crate) fn intrinsic(size: Size) -> f32 {
    let (_, pad, _, _, font) = metrics(size);
    field_width(font).0 + 2.0 * pad
}

/// Runs `press` from any element, with Kumo's focus ring: for a custom control beside the library's.
pub fn pressable<M>(e: El, label: impl Into<String>, press: impl IntoPressHandler<M>, k: &Theme) -> El {
    let wash = if k.dark { Color::WHITE.alpha(0.08) } else { Color::BLACK.alpha(0.08) };
    focus_ring(still(e), k)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .press(wash)
        .press_motion(PRESS_DOWN, PRESS_UP)
        .on_press(press.into_tx_handler())
}
