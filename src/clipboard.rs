use std::rc::Rc;

use rune::{Cursor, Curve, El, LiveRegion, TxHandler, row};

use crate::base::{EASE, Size, glyph, ringed, say, still};
use crate::type_::{MONO, XS};
use crate::{Theme, Ui, icons};

/// Text to copy, with a button that copies it.
pub struct ClipboardText<'a> {
    ui: &'a Ui,
    key: String,
    text: String,
    copy: Option<String>,
    size: Size,
}

impl<'a> ClipboardText<'a> {
    /// `key` must be unique in the window.
    pub fn new(ui: &'a Ui, key: impl Into<String>, text: impl Into<String>) -> ClipboardText<'a> {
        ClipboardText { ui, key: key.into(), text: text.into(), copy: None, size: Size::Lg }
    }

    /// Copies `text` instead of the text that shows.
    pub fn copies(mut self, text: impl Into<String>) -> Self {
        self.copy = Some(text.into());
        self
    }

    /// `Size::Lg` unless you set it.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let (h, radius, font) = match self.size {
            Size::Xs | Size::Sm => (26.0, 6.0, XS.mono()),
            Size::Base => (36.0, 8.0, MONO),
            Size::Lg => (40.0, 8.0, MONO),
        };
        let icon_size = if h < 30.0 { 12.0 } else { 14.0 };
        let done = self.ui.is_copied(&self.key);
        let slide = Curve::tween(0.2, EASE);
        let face = |icon, shown: bool, away: f32| {
            row()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .offset(0.0, if shown { 0.0 } else { away })
                .offset_motion(slide)
                .animated_changes()
                .opacity(if shown { 1.0 } else { 0.0 })
                .inert()
                .child(glyph(icon, icon_size, k.text_default))
        };
        let (lens, id) = (Rc::clone(&self.ui.lens), self.key.clone());
        let value = self.copy.unwrap_or_else(|| self.text.clone());
        let copy = still(row())
            .key(format!("{}-copy", self.key))
            .role("button")
            .label(if done { "Copied" } else { "Copy to clipboard" })
            .live_region(LiveRegion::Polite)
            .focusable(true)
            .press_on_return()
            .w(icon_size + 25.0)
            .h(h)
            .corners([0.0, radius, radius, 0.0])
            .clip_corners([0.0, radius, radius, 0.0])
            .border_sides([0.0, 0.0, 0.0, 1.0], k.line)
            .border_layout()
            .hover_fill(k.tint)
            .focus_ring(2.0, -2.0, k.brand)
            .cursor(Cursor::Pointer)
            .on_press(TxHandler::from_erased(move |s, tx| lens(s).copy(&id, &value, tx)))
            .child(face(&icons::CHECK, done, h))
            .child(face(&icons::COPY, !done, -h));
        let words = say(self.text, font, k.text_default).truncate().selectable(true).grow(1.0).shrink();
        let e = row().key(self.key).h(h).items_center().radius(radius).fill(k.base);
        ringed(e, 1.0, k.line, &[]).child(words.pl(16.0).pr(8.0)).child(copy).w_fit()
    }
}
