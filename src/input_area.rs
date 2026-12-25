use std::rc::Rc;

use rune::{
    Color, Cursor, Drag, DragHandler, El, Icon, Phase, ScrollSpec, TextEdit, TextStyle, Tx, col, icon, row, text_input,
};

use crate::base::{Size, Wire, browser_shift, selection_color, wired};
use crate::input::{field_box, field_setters};
use crate::type_::{BASE, XS};
use crate::{Theme, Ui};

/// Height, side padding, radius and text for a textarea size.
fn metrics(size: Size) -> (f32, f32, f32, TextStyle) {
    match size {
        Size::Xs => (16.0, 6.0, 4.0, XS),
        Size::Sm => (16.0, 8.0, 6.0, XS),
        Size::Base => (21.0, 12.0, 8.0, BASE),
        Size::Lg => (21.0, 16.0, 8.0, BASE),
    }
}

/// The width a browser gives a bare textarea of this size.
fn intrinsic(size: Size) -> f32 {
    match size {
        Size::Xs => 167.0,
        Size::Sm => 171.0,
        Size::Base => 199.0,
        Size::Lg => 207.0,
    }
}

static GRIP: Icon = Icon::svg(
    "kumo_resize_grip",
    r#"<svg viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1"><path d="M8 1.5L1.5 8M8 5.75L5.5 8.25"/></svg>"#,
);

/// A text field with several lines.
///
/// ```
/// # use kumo_rune::{InputArea, Theme};
/// # use rune::TextEdit;
/// struct App { notes: TextEdit }
/// # let s = App { notes: TextEdit::default() };
/// InputArea::new(&s.notes).placeholder("Notes").rows(3).on_edit(|s: &mut App| &mut s.notes).build(Theme::light());
/// ```
pub struct InputArea<'a> {
    edit: &'a TextEdit,
    placeholder: String,
    label: Option<String>,
    size: Size,
    rows: usize,
    width: Option<f32>,
    auto_resize: bool,
    min_rows: usize,
    max_rows: Option<usize>,
    invalid: bool,
    disabled: bool,
    ui: Option<&'a Ui>,
    key: Option<String>,
    wire: Vec<Wire>,
}

impl<'a> InputArea<'a> {
    pub fn new(edit: &'a TextEdit) -> InputArea<'a> {
        InputArea {
            edit,
            placeholder: String::new(),
            label: None,
            size: Size::Base,
            rows: 2,
            width: None,
            auto_resize: false,
            min_rows: 1,
            max_rows: None,
            invalid: false,
            disabled: false,
            ui: None,
            key: None,
            wire: Vec::new(),
        }
    }

    field_setters!();

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The height, in lines, when the field does not grow with its text.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// Grows the field with its text between [`Self::min_rows`] and [`Self::max_rows`].
    pub fn auto_resize(mut self, auto_resize: bool) -> Self {
        self.auto_resize = auto_resize;
        self
    }

    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = rows.max(1);
        self
    }

    /// The most lines shown before the text scrolls.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = Some(rows.max(1));
        self
    }

    /// Remembers the height someone drags the corner to. `key` must be unique in the window.
    pub fn ui(mut self, ui: &'a Ui) -> Self {
        self.ui = Some(ui);
        self
    }

    pub fn resize_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let (line, px, radius, font) = metrics(self.size);
        let name = self.label.unwrap_or_else(|| self.placeholder.clone());
        let ink = if self.disabled { k.text_inactive } else { k.text_default };
        let key = self.key.unwrap_or_else(|| format!("area-{:x}", self.edit as *const TextEdit as usize));
        let resized = self.ui.and_then(|ui| ui.resized(&key)).map(|(_, h)| h);

        let field = text_input(self.edit, font)
            .color(ink)
            .caret_color(ink)
            .placeholder(self.placeholder, k.text_placeholder)
            .focus_ring(0.0, 0.0, Color::TRANSPARENT)
            .return_inserts_newline(true)
            .label(name)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .w_full()
            .px(px)
            .py(8.0)
            .offset(0.0, browser_shift(font))
            .selection_color(selection_color(k));
        let field = wired(field, self.wire);

        let (mut body, handle) = if self.auto_resize {
            let min_h = self.min_rows as f32 * line + 16.0;
            let mut view = col()
                .key(format!("{key}-scroll"))
                .w_full()
                .shrink()
                .min_h(min_h)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(field);
            if let Some(max) = self.max_rows {
                view = view.max_h(max as f32 * line + 16.0);
            }
            (view, None)
        } else {
            let height = resized.unwrap_or(self.rows as f32 * line + 16.0);
            let min_w = if self.width.is_some() { 0.0 } else { intrinsic(self.size) };
            let body = field.h(height).min_w(min_w);
            let handle = self.ui.map(|ui| {
                let lens = Rc::clone(&ui.lens);
                let key = key.clone();
                let start = height;
                let grip = icon(&GRIP, 10.0)
                    .color(if k.dark { Color::srgb(0xa2a2a2) } else { Color::srgb(0x666666) })
                    .a11y_hidden();
                let drag = DragHandler::from_erased(move |s, d: &mut Drag, _| {
                    if d.phase == Phase::Down {
                        d.data = start;
                    }
                    let height = (d.data + d.dy).max(16.0);
                    lens(s).set_resized(&key, (0.0, height));
                });
                row()
                    .pin(None, None, Some(0.0), Some(0.0))
                    .size(14.0, 14.0)
                    .items_end()
                    .justify_end()
                    .cursor(Cursor::ResizeNs)
                    .hit()
                    .on_drag_handler(drag)
                    .child(grip)
            });
            (body, handle)
        };
        body = body.shrink();

        let body = row().w_full().clip_rounded(radius).child(body);
        let mut e = field_box(row(), k, radius, self.invalid).child(body);
        if let Some(w) = self.width {
            e = e.w(w);
        } else if self.auto_resize {
            e = e.w_full();
        }
        e.children(handle)
    }
}
