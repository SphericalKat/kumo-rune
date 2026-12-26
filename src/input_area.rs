use rune::EditLens;
use std::rc::Rc;

use rune::{
    Color, Cursor, Drag, DragHandler, El, Icon, Phase, ScrollSpec, TextEdit, TextStyle, Tx, col, icon, row, text_input,
};

use crate::base::{Size, Wire, field_width, selection_color, wired};
use crate::field::{FieldError, under_error};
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
    let (_, pad, _, font) = metrics(size);
    field_width(font).1 + 2.0 * pad
}

/// The pixels of Chrome's resize grip on a 2x screen: a dark line, and a light one beside it.
static GRIP: [Icon; 2] = [
    Icon::svg(
        "kumo_resize_grip_dark",
        r#"<svg viewBox="0 0 20 20" fill="currentColor"><path d="M15 1h1v1h-1zM14 2h3v1h-3zM13 3h3v1h-3zM12 4h3v1h-3zM11 5h3v1h-3zM10 6h3v1h-3zM9 7h3v1h-3zM8 8h3v1h-3zM7 9h3v1h-3zM6 10h3v1h-3zM5 11h3v1h-3zM4 12h3v1h-3zM3 13h3v1h-3zM2 14h3v1h-3zM2 15h2v1h-2zM15 8h1v1h-1zM14 9h3v1h-3zM13 10h3v1h-3zM12 11h3v1h-3zM11 12h3v1h-3zM10 13h3v1h-3zM9 14h3v1h-3zM9 15h2v1h-2z"/></svg>"#,
    ),
    Icon::svg(
        "kumo_resize_grip_light",
        r#"<svg viewBox="0 0 20 20" fill="currentColor"><path d="M15 3h1v1h-1zM14 4h3v1h-3zM13 5h3v1h-3zM12 6h3v1h-3zM11 7h3v1h-3zM10 8h3v1h-3zM9 9h3v1h-3zM8 10h3v1h-3zM7 11h3v1h-3zM6 12h3v1h-3zM5 13h3v1h-3zM4 14h3v1h-3zM4 15h2v1h-2zM15 10h1v1h-1zM14 11h3v1h-3zM13 12h3v1h-3zM12 13h3v1h-3zM11 14h3v1h-3zM11 15h2v1h-2z"/></svg>"#,
    ),
];

/// A text field with several lines.
///
/// ```
/// # use kumo_rune::{InputArea, Theme};
/// # use rune::TextEdit;
/// struct App { notes: TextEdit }
/// let s = App { notes: TextEdit::default() };
/// InputArea::new(&s.notes)
///     .placeholder("Notes")
///     .rows(3)
///     .on_edit(|s: &mut App| &mut s.notes)
///     .build(Theme::light());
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
    error: Option<FieldError>,
    ui: Option<&'a Ui>,
    lens: Option<EditLens>,
    wire: Vec<Wire>,
}

impl<'a> InputArea<'a> {
    /// A textarea bound to `edit`.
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
            error: None,
            ui: None,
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

    /// The text and padding size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The height, in lines, when the field does not grow with its text.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// The field's width. Without it the field fills a column or a grid cell, and is as wide as a browser makes it
    /// (about 20 characters) in a row or a plain `el`.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// Grows the field with its text between [`Self::min_rows`] and [`Self::max_rows`].
    pub fn auto_resize(mut self, auto_resize: bool) -> Self {
        self.auto_resize = auto_resize;
        self
    }

    /// The least number of lines shown while auto-resizing.
    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = rows.max(1);
        self
    }

    /// The most lines shown before the text scrolls.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = Some(rows.max(1));
        self
    }

    /// Remembers the height someone drags the corner to.
    pub fn ui(mut self, ui: &'a Ui) -> Self {
        self.ui = Some(ui);
        self
    }

    /// Draws the textarea.
    pub fn build(mut self, k: &Theme) -> El {
        let error = self.error.take();
        let (line, px, radius, font) = metrics(self.size);
        let name = self.label.unwrap_or_else(|| self.placeholder.clone());
        let ink = if self.disabled { k.text_inactive } else { k.text_default };
        let key = format!("area-{:x}", self.edit as *const TextEdit as usize);
        let resized = self.ui.and_then(|ui| ui.resized(&key)).map(|(_, h)| h);

        let field = text_input(self.edit, font)
            .color(ink)
            .caret_color(ink)
            .caret_style(rune::CaretStyle::new().width(1.0))
            .placeholder(self.placeholder, k.text_placeholder)
            .focus_ring(0.0, 0.0, Color::TRANSPARENT)
            .return_inserts_newline(true)
            .label(name)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .w_full()
            .px(px)
            .py(8.0)
            .selection_color(selection_color(k));
        let field = match self.lens {
            Some(lens) => field.on_edit_handler(lens),
            None => field,
        };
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
                let line = |i: usize, color: u32| {
                    icon(&GRIP[i], 10.0).color(Color::srgb(color).alpha(0.6)).pin(None, None, Some(0.0), Some(0.0))
                };
                let grip = [line(0, 0x000000), line(1, 0xffffff)].map(|e| e.a11y_hidden());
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
                    .cursor(Cursor::ResizeNs)
                    .hit()
                    .on_drag_handler(drag)
                    .children(grip)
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
        let e = e.children(handle);
        match error {
            Some(error) => under_error(e, error, k),
            None => e,
        }
    }
}
