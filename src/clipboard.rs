use std::rc::Rc;

use rune::{Cursor, Curve, El, IntoPressHandler, LiveRegion, TxHandler, row};

use crate::base::{EASE, POPUP, Size, focus_ring, glyph, ringed, say, still};
use crate::type_::{MONO, XS};
use crate::{Text, Theme, Ui, icons};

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

/// Text that copies itself when pressed, for IDs and other short values inside a line or a table cell.
///
/// The icon shows while the pointer or the keyboard focus is on the text.
pub struct InlineCopyText<'a> {
    ui: &'a Ui,
    key: String,
    value: String,
    text: Text,
    quiet: bool,
    content: Option<El>,
    labels: (String, String),
    in_group: bool,
    copied: Option<TxHandler>,
}

impl<'a> InlineCopyText<'a> {
    /// `key` must be unique in the window.
    pub fn new(ui: &'a Ui, key: impl Into<String>, text: impl Into<String>) -> InlineCopyText<'a> {
        let value: String = text.into();
        InlineCopyText {
            ui,
            key: key.into(),
            text: Text::new(value.clone()).mono().secondary(),
            value,
            quiet: true,
            content: None,
            labels: ("Copy to clipboard".into(), "Copied".into()),
            in_group: false,
            copied: None,
        }
    }

    /// Copies `value` instead of the text that shows.
    pub fn copies(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Replaces the quiet monospaced text.
    pub fn text(mut self, text: Text) -> Self {
        self.text = text;
        self.quiet = false;
        self
    }

    /// Shows an element of your own instead of text.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self.quiet = false;
        self
    }

    /// What a screen reader says before and after the copy.
    pub fn labels(mut self, copy: impl Into<String>, copied: impl Into<String>) -> Self {
        self.labels = (copy.into(), copied.into());
        self
    }

    /// Also shows the icon while the pointer is over the enclosing [`El::hover_group`], such as a table row.
    pub fn in_group(mut self) -> Self {
        self.in_group = true;
        self
    }

    /// Runs after the copy.
    pub fn on_copy<M>(mut self, f: impl IntoPressHandler<M>) -> Self {
        self.copied = Some(f.into_tx_handler());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let done = self.ui.is_copied(&self.key);
        let words = match self.content {
            Some(e) => e,
            None if self.quiet => self.text.build(k).truncate().group_color(k.text_default),
            None => self.text.build(k).truncate(),
        };
        let fade = Curve::tween(POPUP, EASE);
        let icon = if done {
            glyph(&icons::CHECK, 14.0, k.text_default)
        } else {
            glyph(&icons::COPY_SIMPLE, 14.0, k.text_default).group_opacity(0.0, 1.0).group_motion(fade, fade)
        };
        let words = row().shrink().a11y_hidden().child(words.shrink());
        let (copy, copied) = self.labels;
        let (lens, id, value, then) = (Rc::clone(&self.ui.lens), self.key.clone(), self.value, self.copied);
        let e = focus_ring(row(), k)
            .key(self.key)
            .role("button")
            .label(if done { copied } else { copy })
            .live_region(LiveRegion::Polite)
            .focusable(true)
            .press_on_return()
            .shrink()
            .items_center()
            .gap(4.0)
            .radius(2.0)
            .cursor(Cursor::Pointer)
            .on_press(TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).copy(&id, &value, tx);
                if let Some(then) = &then {
                    then.call(s, tx);
                }
            }));
        // In a group, the row lights the icon and the text lights itself.
        if self.in_group { e.child(words.hover_group()).child(icon) } else { e.hover_group().child(words).child(icon) }
    }
}
