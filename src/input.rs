use rune::{
    Color, Cursor, El, IconSource, IntoPressHandler, TextEdit, TextStyle, Tx, row, text_input,
};

use crate::base::{SHADOW_XS, Size, Wire, focus_ring, glyph, ringed, say, still, wired};
use crate::type_::{BASE, XS};
use crate::{Button, Theme, icons};

/// Height, side padding, inner padding, radius and text for a field size.
pub(crate) fn metrics(size: Size) -> (f32, f32, f32, f32, TextStyle) {
    match size {
        Size::Xs => (20.0, 6.0, 4.0, 4.0, XS),
        Size::Sm => (26.0, 8.0, 6.0, 6.0, XS),
        Size::Base => (36.0, 12.0, 8.0, 8.0, BASE),
        Size::Lg => (40.0, 16.0, 10.0, 8.0, BASE),
    }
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
        .placeholder(placeholder, k.text_placeholder)
        .focus_ring(0.0, 0.0, Color::TRANSPARENT)
        .single_line()
}

macro_rules! field_setters {
    () => {
        pub fn placeholder(mut self, text: impl Into<String>) -> Self {
            self.placeholder = text.into();
            self
        }

        /// The name screen readers read. A `Field`'s label is only visible text.
        pub fn label(mut self, text: impl Into<String>) -> Self {
            self.label = Some(text.into());
            self
        }

        pub fn invalid(mut self, invalid: bool) -> Self {
            self.invalid = invalid;
            self
        }

        pub fn disabled(mut self, disabled: bool) -> Self {
            self.disabled = disabled;
            self
        }

        /// Where the text lives: `.on_edit(|s: &mut App| &mut s.name)`. Without it the field is read-only.
        pub fn on_edit<S: 'static>(self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
            self.with(move |e| e.on_edit(f))
        }

        /// Runs after each edit.
        pub fn on_change<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
            self.with(move |e| e.on_input_change(f))
        }

        /// Runs on Return.
        pub fn on_submit<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
            self.with(move |e| e.on_submit(f))
        }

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

/// A one-line text field.
///
/// ```
/// # use kumo_rune::{Input, Theme};
/// # use rune::TextEdit;
/// struct App { name: TextEdit }
/// # let s = App { name: TextEdit::default() };
/// Input::new(&s.name).placeholder("Name").on_edit(|s: &mut App| &mut s.name).build(Theme::light());
/// ```
pub struct Input<'a> {
    edit: &'a TextEdit,
    placeholder: String,
    label: Option<String>,
    size: Size,
    width: Option<f32>,
    invalid: bool,
    disabled: bool,
    wire: Vec<Wire>,
}

impl<'a> Input<'a> {
    pub fn new(edit: &'a TextEdit) -> Input<'a> {
        Input {
            edit,
            placeholder: String::new(),
            label: None,
            size: Size::Base,
            width: None,
            invalid: false,
            disabled: false,
            wire: Vec::new(),
        }
    }

    field_setters!();

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Fills the parent's width unless you set one.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// The text element alone, with its padding, for a container that draws the surface.
    pub(crate) fn face(self, k: &Theme) -> El {
        let (h, pad, _, _, font) = metrics(self.size);
        let ink = if self.disabled { k.text_inactive } else { k.text_default };
        let name = self.label.unwrap_or_else(|| self.placeholder.clone());
        let e = bare(self.edit, font, k, &self.placeholder)
            .color(ink)
            .label(name)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .h(h)
            .pt(((h - font.line_px()) / 2.0).ceil())
            .px(pad);
        let e = match self.width {
            Some(w) => e.w(w),
            None => e.w_full(),
        };
        wired(e, self.wire)
    }

    pub fn build(self, k: &Theme) -> El {
        let (_, _, _, radius, _) = metrics(self.size);
        let (invalid, width) = (self.invalid, self.width);
        let e = field_box(row(), k, radius, invalid).child(self.face(k).shrink());
        if let Some(w) = width { e.w(w) } else { e.w_full() }
    }
}

/// A text field with several lines.
pub struct InputArea<'a> {
    edit: &'a TextEdit,
    placeholder: String,
    label: Option<String>,
    rows: usize,
    width: Option<f32>,
    invalid: bool,
    disabled: bool,
    wire: Vec<Wire>,
}

impl<'a> InputArea<'a> {
    pub fn new(edit: &'a TextEdit) -> InputArea<'a> {
        InputArea {
            edit,
            placeholder: String::new(),
            label: None,
            rows: 2,
            width: None,
            invalid: false,
            disabled: false,
            wire: Vec::new(),
        }
    }

    field_setters!();

    /// The least height, in lines. The field grows with its text.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let name = self.label.unwrap_or_else(|| self.placeholder.clone());
        let field = text_input(self.edit, BASE)
            .color(if self.disabled { k.text_inactive } else { k.text_default })
            .caret_color(k.text_default)
            .placeholder(self.placeholder, k.text_placeholder)
            .focus_ring(0.0, 0.0, Color::TRANSPARENT)
            .return_inserts_newline(true)
            .label(name)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .w_full()
            .min_h(self.rows as f32 * BASE.line_height + 16.0)
            .px(12.0)
            .py(8.0);
        let e = field_box(row(), k, 8.0, self.invalid).child(wired(field, self.wire).shrink());
        if let Some(w) = self.width { e.w(w) } else { e.w_full() }
    }
}

/// A text field with parts inside its surface: an icon, a suffix, a button.
pub struct InputGroup<'a> {
    edit: &'a TextEdit,
    placeholder: String,
    label: Option<String>,
    size: Size,
    invalid: bool,
    disabled: bool,
    start: Vec<El>,
    end: Vec<El>,
    end_button: Option<Button>,
    suffix: Option<String>,
    wire: Vec<Wire>,
}

impl<'a> InputGroup<'a> {
    pub fn new(edit: &'a TextEdit) -> InputGroup<'a> {
        InputGroup {
            edit,
            placeholder: String::new(),
            label: None,
            size: Size::Base,
            invalid: false,
            disabled: false,
            start: Vec::new(),
            end: Vec::new(),
            end_button: None,
            suffix: None,
            wire: Vec::new(),
        }
    }

    field_setters!();

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// An element before the text.
    pub fn start(mut self, e: El) -> Self {
        self.start.push(e);
        self
    }

    /// An icon before the text, such as a magnifying glass.
    pub fn start_icon(self, icon: impl Into<IconSource>, k: &Theme) -> Self {
        let size = metrics(self.size).4.size;
        self.start(glyph(icon, size, k.text_subtle))
    }

    /// An element after the text.
    pub fn end(mut self, e: El) -> Self {
        self.end.push(e);
        self
    }

    /// A small button after the text.
    pub fn end_button(mut self, button: Button) -> Self {
        self.end_button = Some(button);
        self
    }

    /// Quiet text that follows what you type, such as a domain.
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.suffix = Some(text.into());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let (h, pad, inner, radius, font) = metrics(self.size);
        let has_start = !self.start.is_empty();
        let has_end = !self.end.is_empty() || self.end_button.is_some();
        let name = self.label.unwrap_or_else(|| self.placeholder.clone());
        let mut field = bare(self.edit, font, k, &self.placeholder)
            .label(name)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .h(h)
            .pt(((h - font.line_px()) / 2.0).ceil())
            .pl(if has_start { inner } else { pad });
        field = match self.suffix {
            Some(_) => field.shrink(),
            None => field.grow(1.0).shrink().pr(if has_end { inner } else { pad }),
        };
        let mut e = field_box(row(), k, radius, self.invalid).w_full().h(h).items_center().cursor(Cursor::Text);
        if has_start {
            e = e.child(row().items_center().gap(6.0).pl(inner).children(self.start));
        }
        e = e.child(wired(field, self.wire));
        if let Some(suffix) = self.suffix {
            e = e.child(say(suffix, font, k.text_subtle).unselectable().truncate().grow(1.0).shrink().pr(pad));
        }
        if let Some(button) = self.end_button {
            e = e.child(row().items_center().gap(6.0).pr(4.0).children(self.end).child(button.build(k)));
        } else if has_end {
            e = e.child(row().items_center().gap(6.0).pr(inner).children(self.end));
        }
        if self.disabled { e.layer_opacity(0.5) } else { e }
    }
}

/// A one-line field that shows a magnifying glass.
pub fn search_input<'a>(edit: &'a TextEdit, k: &Theme) -> InputGroup<'a> {
    InputGroup::new(edit).start_icon(&icons::MAGNIFYING_GLASS, k)
}

enum Tool<'a> {
    Button(Button),
    Input(Input<'a>),
}

/// Buttons and fields joined in one bar.
pub struct Toolbar<'a> {
    label: String,
    tools: Vec<Tool<'a>>,
}

impl<'a> Toolbar<'a> {
    /// Screen readers read `label` as the bar's name.
    pub fn new(label: impl Into<String>) -> Toolbar<'a> {
        Toolbar { label: label.into(), tools: Vec::new() }
    }

    pub fn button(mut self, button: Button) -> Self {
        self.tools.push(Tool::Button(button.ghost()));
        self
    }

    pub fn input(mut self, input: Input<'a>) -> Self {
        self.tools.push(Tool::Input(input));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let last = self.tools.len().saturating_sub(1);
        let bar = row().role("toolbar").label(self.label).w_fit().h(36.0).radius(8.0).fill(k.control);
        let mut bar = ringed(bar, 1.0, k.line, SHADOW_XS);
        for (i, tool) in self.tools.into_iter().enumerate() {
            let (l, r) = (if i == 0 { 8.0 } else { 0.0 }, if i == last { 8.0 } else { 0.0 });
            let corners = [l, r, r, l];
            let e = match tool {
                Tool::Button(b) => b.joined(i > 0, i < last).build(k),
                Tool::Input(input) => {
                    let width = input.width;
                    let e = still(row()).focus_within_ring(1.5, 0.0, k.focus_soft()).child(input.face(k).shrink());
                    if let Some(w) = width { e.w(w) } else { e.grow(1.0) }
                }
            };
            let e = e.corners(corners);
            bar = bar.child(if i == 0 { e } else { e.border_sides([0.0, 0.0, 0.0, 1.0], k.line).border_layout() });
        }
        bar
    }
}

/// Runs `press` from any element, with Kumo's focus ring: for a custom control beside the library's.
pub fn pressable<M>(e: El, label: impl Into<String>, press: impl IntoPressHandler<M>, k: &Theme) -> El {
    focus_ring(still(e), k)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .on_press(press.into_tx_handler())
}
