use std::rc::Rc;

use rune::{
    Align, BoolHandler, Cursor, Curve, El, IntoPressHandler, LiveRegion, Side, Transition, TxHandler, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Placement};

use crate::base::{EASE, FAST, SHADOW_MD, Size, browser_shift, focus_ring, glyph, ringed, say, still};
use crate::type_::{MONO, XS};
use crate::{Text, Theme, Ui, icons};

const COPIED_SECS: f64 = 1.5;

/// Text to copy, with a button that copies it.
pub struct ClipboardText<'a> {
    ui: &'a Ui,
    key: String,
    text: String,
    copy: Option<String>,
    size: Size,
    masked: bool,
    tooltip: Option<(String, String, Side)>,
    labels: (String, String, String),
    on_copy: Option<TxHandler>,
}

impl<'a> ClipboardText<'a> {
    /// `key` must be unique in the window.
    pub fn new(ui: &'a Ui, key: impl Into<String>, text: impl Into<String>) -> ClipboardText<'a> {
        ClipboardText {
            ui,
            key: key.into(),
            text: text.into(),
            copy: None,
            size: Size::Lg,
            masked: false,
            tooltip: None,
            labels: ("Copy to clipboard".into(), "Reveal value".into(), "Hide value".into()),
            on_copy: None,
        }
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

    /// Hides the value until someone presses the eye button.
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Shows a tooltip on hover and an anchored toast after copying.
    pub fn tooltip(mut self, text: impl Into<String>, copied_text: impl Into<String>, side: Side) -> Self {
        self.tooltip = Some((text.into(), copied_text.into(), side));
        self
    }

    /// The accessible names of the copy, reveal and hide buttons.
    pub fn labels(mut self, copy: impl Into<String>, reveal: impl Into<String>, hide: impl Into<String>) -> Self {
        self.labels = (copy.into(), reveal.into(), hide.into());
        self
    }

    /// Runs after the copy.
    pub fn on_copy<M>(mut self, f: impl IntoPressHandler<M>) -> Self {
        self.on_copy = Some(f.into_tx_handler());
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let (h, radius, font, icon_size) = match self.size {
            Size::Xs | Size::Sm => (26.0, 6.0, XS.mono(), 12.0),
            Size::Base => (36.0, 8.0, MONO, 14.0),
            Size::Lg => (40.0, 8.0, MONO, 14.0),
        };
        let revealed = self.ui.is_revealed(&self.key);
        let done = self.ui.is_copied(&self.key);
        let slide = Curve::tween(0.2, EASE);
        let face = |icon, shown: bool, away: f32, key: String| {
            row()
                .key(key.clone())
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .offset(0.0, if shown { 0.0 } else { away })
                .offset_motion(slide)
                .opacity_motion(slide)
                .animated_changes()
                .opacity(if shown { 1.0 } else { 0.0 })
                .inert()
                .child(glyph(icon, icon_size, k.text_default).key(format!("{key}-glyph")))
        };
        let anchor = format!("{}-copy", self.key);
        let (lens, id, anchor_id) = (Rc::clone(&self.ui.lens), self.key.clone(), anchor.clone());
        let value = self.copy.unwrap_or_else(|| self.text.clone());
        let then = self.on_copy;
        let tooltip_key = format!("{}-tip", self.key);
        let tip_cfg = self.tooltip.clone();
        let tip_for_press = tip_cfg.clone();
        let copied_label = tip_cfg.as_ref().map_or_else(|| "Copied".to_owned(), |(_, copied, _)| copied.clone());
        let copy_label = self.labels.0.clone();
        let (copy_lens, copy_key) = (Rc::clone(&self.ui.lens), tooltip_key.clone());
        let copy = row()
            .key(anchor.clone())
            .role("button")
            .label(if done { copied_label.clone() } else { copy_label.clone() })
            .live_region(LiveRegion::Polite)
            .focusable(true)
            .press_on_return()
            .items_center()
            .justify_center()
            .w(icon_size + 25.0)
            .h(h)
            .corners([0.0, radius, radius, 0.0])
            .clip_corners([0.0, radius, radius, 0.0])
            .border_sides([0.0, 0.0, 0.0, 1.0], k.line)
            .border_layout()
            .hover_fill(k.tint)
            .hover_motion(slide, slide)
            .animated_changes()
            .no_focus_ring()
            .cursor(Cursor::Pointer)
            .on_press(TxHandler::from_erased(move |mut s, tx| {
                if let Some((_, copied, side)) = &tip_for_press {
                    copy_lens(s.reborrow()).hide_tip(&copy_key);
                    lens(s.reborrow()).copy_toast(&id, &anchor_id, &value, copied, *side, COPIED_SECS, tx);
                } else {
                    lens(s.reborrow()).copy_for(&id, &value, COPIED_SECS, tx);
                }
                if let Some(then) = &then {
                    then.call(s, tx);
                }
            }))
            .child(face(&icons::CHECK, done, h, format!("{}-check", self.key)))
            .child(face(&icons::COPY, !done, -h, format!("{}-copy-icon", self.key)))
            .child(
                el()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .corners([0.0, radius, radius, 0.0])
                    .inert()
                    .focus_ring_for(anchor.clone(), 2.0, -2.0, k.brand),
            );
        let copy = if let Some((tip_text, _, side)) = &tip_cfg {
            let trigger = copy.chain_on_pressing_change_handler(BoolHandler::from_erased({
                let (lens, key) = (Rc::clone(&self.ui.lens), tooltip_key.clone());
                move |s, down, _| {
                    if down {
                        lens(s).hide_tip(&key);
                    }
                }
            }));
            clipboard_tooltip(self.ui, &tooltip_key, tip_text, *side, done, trigger, k, layer)
        } else {
            copy
        };
        let shift = browser_shift(font) + if font.size == 13.0 { 1.0 } else { 0.0 };
        let words = say(
            if self.masked && !revealed { "••••••••".to_owned() } else { self.text.clone() },
            font,
            k.text_default,
        )
        .offset(0.0, shift)
        .truncate()
        .selectable(true)
        .grow(1.0)
        .shrink()
        .pl(16.0)
        .pr(8.0);
        let mut e = row().key(self.key.clone()).h(h).items_center().radius(radius).fill(k.base);
        e = ringed(e, 1.0, k.line, &[]).child(words);
        if self.masked {
            let (lens, id) = (Rc::clone(&self.ui.lens), self.key.clone());
            let (reveal, hide) = (self.labels.1.clone(), self.labels.2.clone());
            let visibility = still(row())
                .key(format!("{}-eye", self.key))
                .h(h)
                .w(icon_size + 25.0)
                .items_center()
                .justify_center()
                .border_sides([0.0, 0.0, 0.0, 1.0], k.line)
                .border_layout()
                .hover_fill(k.tint)
                .no_focus_ring()
                .focusable(true)
                .press_on_return()
                .role("button")
                .label(if revealed { hide } else { reveal })
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(move |s, _| lens(s).toggle_revealed(&id)))
                .child(glyph(
                    if revealed { &icons::EYE_SLASH } else { &icons::EYE },
                    icon_size,
                    k.text_default,
                ))
                .child(
                    el()
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .inert()
                        .focus_ring_for(format!("{}-eye", self.key), 2.0, -2.0, k.brand),
                );
            e = e.child(visibility);
        }
        e.child(copy)
    }
}

#[allow(clippy::too_many_arguments)]
fn clipboard_tooltip(
    ui: &Ui,
    key: &str,
    text: &str,
    side: Side,
    disabled: bool,
    trigger: El,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let open = !disabled && ui.tip.as_ref().is_some_and(|(k, _)| k == key);
    let hover = {
        let (lens, key) = (Rc::clone(&ui.lens), key.to_owned());
        BoolHandler::from_erased(move |mut s, on, tx| {
            if on && lens(s.reborrow()).is_copied(key.trim_end_matches("-tip")) {
                return;
            }
            lens(s).tip_hover(&key, on, tx);
        })
    };
    let focus = {
        let (lens, key) = (Rc::clone(&ui.lens), key.to_owned());
        BoolHandler::from_erased(move |mut s, on, _| {
            if on && lens(s.reborrow()).is_copied(key.trim_end_matches("-tip")) {
                return;
            }
            lens(s).tip_focus(&key, on);
        })
    };
    let content = open.then(|| {
        ringed(
            row()
                .px(12.0)
                .py(6.0)
                .radius(6.0)
                .fill(k.base)
                .child(say(text.to_owned(), XS, k.text_default))
                .inert()
                .transition(Transition::none()),
            1.0,
            k.line,
            SHADOW_MD,
        )
    });
    let mut tip = headless::Tooltip::new(key.to_owned())
        .label(text.to_owned())
        .open(open)
        .trigger(trigger)
        .floating(FloatingPlacement::new(Placement::from_parts(side, Align::Center)).gap(8.0).fit(false))
        .on_trigger_hover_handler(hover)
        .on_trigger_focus_handler(focus);
    if let Some(content) = content {
        tip = tip.content(content);
    }
    tip.build(layer)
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
        let key = self.key.clone();
        let lit = self.ui.inline_hover.as_deref() == Some(self.key.as_str())
            || self.ui.inline_focus.as_ref().is_some_and(|(k, visible)| k == &self.key && *visible);
        let words = match self.content {
            Some(e) => e,
            None if self.quiet && self.in_group => say(self.value.clone(), MONO, if lit { k.text_default } else { k.text_subtle })
                .offset(0.0, browser_shift(MONO) + 1.0)
                .truncate(),
            None if self.quiet => self
                .text
                .build(k)
                .truncate()
                .offset(0.0, browser_shift(MONO) + 1.0)
                .group_color(k.text_default)
                .group_focus_within(key.clone()),
            None => self.text.build(k).truncate(),
        };
        let fade = Curve::tween(FAST, EASE);
        let icon_key = format!("{}-icon", self.key);
        let pointer_focused =
            self.ui.inline_focus.as_ref().is_some_and(|(k, visible)| k == &self.key && !visible);
        let icon = if done {
            glyph(&icons::CHECK, 14.0, k.text_default).key(icon_key)
        } else {
            glyph(&icons::COPY_SIMPLE, 14.0, k.text_default)
                .key(icon_key)
                .group_opacity(if self.in_group && pointer_focused { 1.0 } else { 0.0 }, 1.0)
                .group_motion(fade, fade)
                .group_focus_within(key.clone())
        };
        let words = row().shrink().a11y_hidden().child(words.shrink());
        let (copy, copied) = self.labels;
        let (lens, id, value, then) = (Rc::clone(&self.ui.lens), self.key.clone(), self.value, self.copied);
        let mut e = focus_ring(row(), k)
            .key(self.key.clone())
            .role("button")
            .label(if done { copied } else { copy })
            .live_region(LiveRegion::Polite)
            .focusable(true)
            .press_on_return()
            .shrink()
            .min_w(0.0)
            .max_w_full()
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
        if self.in_group {
            let (hover_lens, hover_key) = (Rc::clone(&self.ui.lens), self.key.clone());
            let (focus_lens, focus_key) = (Rc::clone(&self.ui.lens), self.key.clone());
            e = e
                .on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, _| {
                    hover_lens(s.reborrow()).set_inline_hover(&hover_key, on);
                }))
                .on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
                    let visible = on && tx.focus_visible();
                    focus_lens(s.reborrow()).set_inline_focus(&focus_key, on, visible);
                }))
                .child(words)
                .child(icon);
        } else {
            e = e.hover_group().child(words).child(icon);
        }
        e
    }
}
