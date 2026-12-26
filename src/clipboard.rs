use std::rc::Rc;

use rune::live::Property;
use rune::{
    BoolHandler, Cursor, Curve, El, IntoPressHandler, KeyEvent, KeyHandler, LiveRegion, Side, Transition, TxHandler,
    el, row,
};

use crate::base::{
    EASE, FAST, PRESS_DOWN, PRESS_UP, Size, focus_ring, glyph, hover_wash, is_chord, keyboard_rings, press_fill_feel,
    press_ink_feel, press_surface, recolor, ringed, say, still,
};
use crate::type_::{MONO, XS};
use crate::ui::CopyToast;
use crate::{Text, Theme, Ui, icons};

const COPIED_SECS: f64 = 1.5;

/// The wording and side of a [`ClipboardText`] tooltip and its copied toast.
///
/// Every field has Kumo's default: "Copy", "Copied" and [`Side::Top`].
#[derive(Clone, Debug)]
pub struct ClipboardTooltip {
    text: String,
    copied_text: String,
    side: Side,
}

impl Default for ClipboardTooltip {
    fn default() -> ClipboardTooltip {
        ClipboardTooltip::new()
    }
}

impl ClipboardTooltip {
    /// The defaults: "Copy", "Copied" and the top side.
    pub fn new() -> ClipboardTooltip {
        ClipboardTooltip { text: "Copy".into(), copied_text: "Copied".into(), side: Side::Top }
    }

    /// The words shown while the pointer rests on the button.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// The words shown in the toast after a copy.
    pub fn copied_text(mut self, copied_text: impl Into<String>) -> Self {
        self.copied_text = copied_text.into();
        self
    }

    /// The side of the button where the tooltip and the toast appear.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }
}

/// Text to copy, with a button that copies it.
///
/// ```
/// # use kumo_rune::{ClipboardText, Theme, Ui};
/// struct App { ui: Ui }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui) };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = ClipboardText::new(&app.ui, "copy", "npm install pkg").build(k, &mut layer);
/// ```
pub struct ClipboardText<'a> {
    ui: &'a Ui,
    key: String,
    text: String,
    copy: Option<String>,
    size: Size,
    masked: bool,
    tooltip: Option<ClipboardTooltip>,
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
        self.tooltip = Some(ClipboardTooltip::new().text(text).copied_text(copied_text).side(side));
        self
    }

    /// Shows a tooltip on hover and an anchored toast after copying. Fields you leave unset keep Kumo's defaults.
    pub fn with_tooltip(mut self, tooltip: ClipboardTooltip) -> Self {
        self.tooltip = Some(tooltip);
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

    /// Draws the text and its buttons; tooltips go into `layer`.
    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let (h, radius, font, icon_size) = match self.size {
            Size::Xs | Size::Sm => (26.0, 6.0, XS.mono(), 12.0),
            Size::Base => (36.0, 8.0, MONO, 14.0),
            Size::Lg => (40.0, 8.0, MONO, 14.0),
        };
        let revealed = self.ui.is_revealed(&self.key);
        let done = self.ui.is_copied(&self.key);
        let slide = Curve::tween_proportional(0.2, EASE);
        // The icon that arrives moves by its own height, the one that leaves by the button's.
        let face = |icon, side: f32, key: String| {
            row()
                .key(key.clone())
                .pin(Some(1.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .transition(Transition::asymmetric(
                    Transition::offset(0.0, side * icon_size).combined(Transition::opacity()),
                    Transition::offset(0.0, side * h),
                ))
                .transition_motion(slide, slide)
                .animated_changes()
                .inert()
                .child(recolor(
                    glyph(icon, icon_size, k.text_default).key(format!("{key}-glyph")),
                    Property::TextColor,
                    k.text_default,
                    slide,
                ))
        };
        let anchor = format!("{}-copy", self.key);
        let (lens, id, anchor_id) = (Rc::clone(&self.ui.lens), self.key.clone(), anchor.clone());
        let value = self.copy.unwrap_or_else(|| self.text.clone());
        let tooltip_key = format!("{}-tip", self.key);
        // The copy closes the hint at once, in the frame the copied state and its toast show.
        let then = {
            let (lens, hint, user) = (Rc::clone(&self.ui.lens), tooltip_key.clone(), self.on_copy);
            TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).popups.tip_press(&hint, tx);
                if let Some(user) = &user {
                    user.call(s, tx);
                }
            })
        };
        let tip_cfg = self.tooltip.clone();
        let tip_for_press = tip_cfg.clone();
        let copied_label = tip_cfg.as_ref().map_or_else(|| "Copied".to_owned(), |t| t.copied_text.clone());
        let copy_label = self.labels.0.clone();
        let copy = press_fill_feel(
            row()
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
                .pl(1.0)
                .hover_group_pointer()
                .press_group()
                .animated_changes()
                .no_focus_ring()
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    let toast = tip_for_press.as_ref().map(|tip| CopyToast {
                        anchor: anchor_id.clone(),
                        text: tip.copied_text.clone(),
                        side: tip.side,
                    });
                    lens(s.reborrow()).copy_shown(
                        id.clone(),
                        value.clone(),
                        COPIED_SECS,
                        toast,
                        Some(then.clone()),
                        tx,
                    );
                }))
                .child(
                    hover_wash([0.0, radius, radius, 0.0], k.tint, slide)
                        .group_press()
                        .press_fill(k.interact)
                        .press_motion(PRESS_DOWN, PRESS_UP),
                )
                .child(recolor(
                    el().pin(Some(0.0), Some(0.0), None, Some(0.0)).w(1.0).fill(k.line),
                    Property::Fill,
                    k.line,
                    slide,
                ))
                .child(if done {
                    face(&icons::CHECK, 1.0, format!("{}-check", self.key))
                } else {
                    face(&icons::COPY, -1.0, format!("{}-copy-icon", self.key))
                })
                .children(keyboard_rings(
                    el().pin(Some(1.0), Some(0.0), Some(0.0), Some(0.0))
                        .corners([0.0, radius, radius, 0.0])
                        .inert()
                        .focus_ring_for(anchor.clone(), 2.0, -2.0, k.brand),
                )),
            k.interact,
        );
        let copy = if let Some(tip) = &tip_cfg {
            crate::popup::Tooltip::new(self.ui, &tooltip_key, &tip.text)
                .side(tip.side)
                .disabled(done)
                .keeps_open_on_press()
                .without_motion()
                .arrow(false)
                .gap(8.0)
                .padding(12.0, 6.0)
                .content(say(tip.text.clone(), XS, k.text_default))
                .build(copy, k, layer)
        } else {
            copy
        };
        let mut words =
            say(if self.masked && !revealed { "••••••••".to_owned() } else { self.text.clone() }, font, k.text_default)
                .truncate()
                .selectable(true)
                .shrink()
                .pl(16.0)
                .pr(8.0);
        words.style.set_flex_grow(1.0);
        let mut e = row().key(self.key.clone()).h(h).items_center().radius(radius).fill(k.base).shrink();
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
                .child(glyph(if revealed { &icons::EYE_SLASH } else { &icons::EYE }, icon_size, k.text_default))
                .children(keyboard_rings(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert().focus_ring_for(
                    format!("{}-eye", self.key),
                    2.0,
                    -2.0,
                    k.brand,
                )));
            e = e.child(press_surface(visibility, k.interact, true));
        }
        let spot = format!("{anchor}-spot");
        if let Some(shadow) = crate::toast::clipboard_shadow(self.ui, &anchor, &spot, k) {
            let place = el().key(spot).pin(None, Some(0.0), Some(0.0), None).size(icon_size + 25.0, h).inert();
            e = e.child(place).child(shadow);
        }
        e.child(copy)
    }
}

/// Text that copies itself when pressed, for IDs and other short values inside a line or a table cell.
///
/// The icon shows while the pointer or the keyboard focus is on the text.
///
/// ```
/// # use kumo_rune::{InlineCopyText, Theme, Ui};
/// struct App { ui: Ui }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui) };
/// let k = Theme::light();
/// let _ = InlineCopyText::new(&app.ui, "copy", "npm install pkg").build(k);
/// ```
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

    /// Draws the copyable text.
    pub fn build(self, k: &Theme) -> El {
        let done = self.ui.is_copied(&self.key);
        let lit = self.ui.inline_lit(self.key.as_str());
        let words = match self.content {
            Some(e) => e,
            None if self.quiet && self.in_group => {
                say(self.value.clone(), MONO, if lit { k.text_default } else { k.text_subtle }).truncate()
            }
            None if self.quiet => self.text.build(k).truncate().group_color(k.text_default).color(if lit {
                k.text_default
            } else {
                k.text_subtle
            }),
            None => self.text.build(k).truncate(),
        };
        let fade = Curve::tween_proportional(FAST, EASE);
        let icon_key = format!("{}-icon", self.key);
        let pointer_focused = self.ui.inline_pointer_focus(self.key.as_str());
        let icon = if done {
            glyph(&icons::CHECK, 14.0, k.text_default).key(icon_key)
        } else {
            glyph(&icons::COPY_SIMPLE, 14.0, k.text_default)
                .key(icon_key)
                .group_opacity(if lit || self.in_group && pointer_focused { 1.0 } else { 0.0 }, 1.0)
                .group_motion(fade, fade)
                .animated_changes()
        };
        let words = row().shrink().a11y_hidden().child(words.shrink());
        let (copy, copied) = self.labels;
        let (lens, id, value, then) = (Rc::clone(&self.ui.lens), self.key.clone(), self.value, self.copied);
        let ring = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(2.0).inert();
        let mut e = row()
            .no_focus_ring()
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
                lens(s.reborrow()).copy_shown(id.clone(), value.clone(), COPIED_SECS, None, then.clone(), tx);
            }));
        // Focus shows after Tab, or after a click and then any key, as `:focus-visible` does.
        let (focus_lens, focus_key) = (Rc::clone(&self.ui.lens), self.key.clone());
        let (key_lens, key_key) = (Rc::clone(&self.ui.lens), self.key.clone());
        e = e
            .on_focus_change_handler(BoolHandler::from_erased(move |s, on, tx| {
                focus_lens(s).set_inline_focus(&focus_key, on, on && tx.focus_visible());
            }))
            .on_key_preview_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, _| {
                if !is_chord(ev) {
                    key_lens(s).set_inline_focus(&key_key, true, true);
                }
                false
            }));
        // In a group, the row lights the icon and the text lights itself.
        if self.in_group {
            let (hover_lens, hover_key) = (Rc::clone(&self.ui.lens), self.key.clone());
            e = e
                .on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, _| {
                    hover_lens(s.reborrow()).set_inline_hover(&hover_key, on);
                }))
                .child(words)
                .child(icon);
        } else {
            e = e.hover_group().child(words).child(icon);
        }
        press_ink_feel(e.children(keyboard_rings(focus_ring(ring, k))), k)
    }
}
