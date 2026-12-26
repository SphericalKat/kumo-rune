use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, EditLens, El, IntoPressHandler, Key, KeyEvent, KeyHandler, LiveRegion, TextEdit,
    TxHandler, el, row,
};

use crate::base::{
    EASE, FAST, On, PRESS_DOWN, PRESS_UP, Size, Wire, field_width, glyph, keyboard_rings, on, press_emphasis, ringed,
    say, wired,
};
use crate::field::FieldError;
use crate::input::{bare, metrics};
use crate::type_::XS;
use crate::{Field, Theme, Ui, icons};

const COPIED_SECS: f64 = 2.0;

/// A field that hides its value until someone selects it.
/// Your app keeps the `TextEdit` and whether the value is revealed between frames.
///
/// ```
/// # use kumo_rune::{SensitiveInput, Theme, Ui};
/// # use rune::TextEdit;
/// struct App { ui: Ui, key: TextEdit, revealed: bool }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui), key: TextEdit::new("secret"), revealed: false };
/// let k = Theme::light();
/// let _ = SensitiveInput::new(&app.ui, "api-key", &app.key, app.revealed)
///     .label("API key")
///     .on_reveal(|s: &mut App, on| s.revealed = on)
///     .on_edit(|s: &mut App| &mut s.key)
///     .build(k);
/// ```
pub struct SensitiveInput<'a> {
    ui: &'a Ui,
    key: String,
    edit: &'a TextEdit,
    revealed: bool,
    label: Option<String>,
    placeholder: String,
    tooltip: Option<(&'a mut Vec<El>, String)>,
    size: Size,
    disabled: bool,
    read_only: bool,
    description: Option<String>,
    error: Option<FieldError>,
    reveal: Option<On<bool>>,
    on_copy: Option<TxHandler>,
    edit_lens: Option<EditLens>,
    wire: Vec<Wire>,
}

impl<'a> SensitiveInput<'a> {
    /// `key` must be unique in the window.
    pub fn new(ui: &'a Ui, key: impl Into<String>, edit: &'a TextEdit, revealed: bool) -> SensitiveInput<'a> {
        SensitiveInput {
            ui,
            key: key.into(),
            edit,
            revealed,
            label: None,
            size: Size::Base,
            disabled: false,
            read_only: false,
            description: None,
            placeholder: String::new(),
            tooltip: None,
            error: None,
            reveal: None,
            on_copy: None,
            edit_lens: None,
            wire: Vec::new(),
        }
    }

    /// The name screen readers read, and the label above the field.
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// Text shown while the field is empty.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Adds an information button after the label that shows `text` in a tooltip. It needs a `label`, as in Kumo.
    pub fn label_tooltip(mut self, layer: &'a mut Vec<El>, text: impl Into<String>) -> Self {
        self.tooltip = Some((layer, text.into()));
        self
    }

    /// The control height.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Stops edits and dims the field.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lets people select and copy the value but not edit it.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Helper text below the field.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Shows `error` under the field and draws its ring red. Pass text, an `El` for rich content, or an
    /// `Option` of either. An empty message shows nothing.
    pub fn error(mut self, error: impl Into<FieldError>) -> Self {
        self.error = error.into().present();
        self
    }

    /// Runs when the field changes between masked and revealed.
    pub fn on_reveal<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.reveal = Some(on(f));
        self
    }

    /// Runs after the copy button copies the value.
    pub fn on_copy<M>(mut self, f: impl IntoPressHandler<M>) -> Self {
        self.on_copy = Some(f.into_tx_handler());
        self
    }

    /// Where the value lives, as in [`crate::Input::on_edit`].
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens = EditLens::new(f);
        self.edit_lens = Some(lens.clone());
        self.wire.push(Box::new(move |e| {
            e.on_edit_handler(lens.clone()).chain_on_focus_within_change_handler(crate::base::tab_select(lens, true))
        }));
        self
    }

    /// Draws the field.
    pub fn build(self, k: &Theme) -> El {
        let (h, pad, _, radius, font) = metrics(self.size);
        let (pr, icon_size) = match self.size {
            Size::Xs => (20.0, 12.0),
            Size::Sm => (24.0, 12.0),
            Size::Base => (32.0, 16.0),
            Size::Lg => (40.0, 16.0),
        };
        let natural = field_width(font).0 + pr;
        let aria = self.label.clone().unwrap_or_else(|| "Sensitive value".into());
        let invalid = self.error.is_some();
        let has_value = !self.edit.text.is_empty();
        let masked = has_value && !self.revealed;
        let toggle = |to: bool| self.reveal.as_ref().map(|f| f(to));
        let hide = toggle(false);
        let hide_to_mask = hide.clone().map(|hide| {
            let key = self.key.clone();
            TxHandler::from_erased(move |s, tx| {
                hide.call(s, tx);
                if has_value {
                    let ring = tx.focus_visible();
                    tx.focus_in(key.clone(), "mask", ring);
                }
            })
        });

        let mut container = ringed(
            row().key(self.key.clone()).w_full().h(h).px(pad).items_center().radius(radius).fill(k.control),
            1.0,
            if invalid { k.danger } else { k.line },
            &[],
        )
        .focus_within_flat()
        .focus_within_ring(1.5, 0.0, if invalid { k.danger } else { k.focus_soft() })
        .hover_group();
        if masked && !self.disabled {
            container = container.cursor(Cursor::Pointer);
        } else if self.disabled {
            container = container.cursor(Cursor::NotAllowed);
        }
        let (flens, fkey) = (Rc::clone(&self.ui.lens), self.key.clone());
        // A browser puts the caret at the start of a field that has not had it, and back at its last place otherwise.
        let visited = format!("sensitive-visited:{}", self.key);
        let left_key = visited.clone();
        let hide_on_leave = if self.revealed && has_value { hide.clone() } else { None };
        container = container.on_focus_within_change_handler(BoolHandler::from_erased(move |mut s, inside, tx| {
            let ui = flens(s.reborrow());
            let was = ui.is_sensitive_focus(&fkey);
            ui.set_sensitive_focus(&fkey, inside);
            if !inside && !masked {
                ui.set_flag(&left_key, true);
            }
            if !inside
                && was
                && let Some(hide) = &hide_on_leave
            {
                hide.call(s, tx);
            }
        }));
        if self.revealed
            && has_value
            && let Some(away) = hide.clone()
        {
            container = container.on_focus_lost_handler(away);
        }
        let (hlens, hkey) = (Rc::clone(&self.ui.lens), self.key.clone());
        container = container.on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, _| {
            hlens(s.reborrow()).set_sensitive_hover(&hkey, on);
        }));
        let focused = self.ui.is_sensitive_focus(&self.key);
        let hovered = self.ui.is_sensitive_hover(&self.key);
        let ring = |corners| {
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners(corners).focus_ring(2.0, 0.0, k.brand).inert()
        };

        if masked {
            // The whole field reveals the value. Only the part before the eye changes its words under the pointer.
            let mut mask = el()
                .key("mask")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .unselectable()
                .focus_ring(0.0, 0.0, Color::TRANSPARENT)
                .role("button")
                .label(format!("{aria}, masked."))
                .aria_disabled(self.disabled)
                .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Pointer });
            if !self.disabled {
                let show = toggle(true);
                let (key, read_only, lens) = (self.key.clone(), self.read_only, Rc::clone(&self.ui.lens));
                let edit_lens = self.edit_lens.clone();
                mask = mask
                    .focusable(true)
                    .press_on_return()
                    .press_brightness(if k.dark { 0.90 } else { 0.92 })
                    .press_motion(PRESS_DOWN, PRESS_UP)
                    .on_press(TxHandler::from_erased(move |mut s, tx| {
                        if let Some(show) = &show {
                            show.call(s.reborrow(), tx);
                        }
                        if !read_only {
                            if !lens(s.reborrow()).flag(&visited) {
                                if let Some(edit_lens) = &edit_lens {
                                    edit_lens.call(s.reborrow()).set_selection(0, 0);
                                }
                                lens(s.reborrow()).set_flag(&visited, true);
                            }
                            tx.focus_in(key.clone(), "value", false);
                        } else {
                            lens(s.reborrow()).set_sensitive_focus(&key, false);
                            tx.blur();
                        }
                    }));
            } else {
                mask = mask.focusable(true).tab_index(-1);
            }
            let mut bullet = say("••••••••", font, k.text_default).a11y_hidden();
            let mut reveal_word = None;
            if !self.disabled {
                bullet = bullet
                    .group_opacity(if focused { 0.0 } else { 1.0 }, 0.0)
                    .group_motion(Anim::INSTANT, Anim::INSTANT);
                reveal_word = Some(
                    say("Click to reveal", font, k.text_subtle)
                        .absolute(0.0, 0.0)
                        .a11y_hidden()
                        .group_opacity(if focused { 1.0 } else { 0.0 }, 1.0)
                        .group_motion(Anim::INSTANT, Anim::INSTANT),
                );
            }
            let mut words = row()
                .pin(Some(0.0), Some(0.0), Some(pr), Some(0.0))
                .items_center()
                .px(pad)
                .child(el().child(bullet).children(reveal_word));
            if !self.disabled {
                words = words.hover_group().hover_motion(Anim::INSTANT, Anim::INSTANT);
            }
            mask = mask.child(words);
            let mut spacer = row().w(natural).grow(1.0).shrink();
            if self.disabled {
                let dots = "•".repeat(self.edit.text.chars().count());
                spacer = spacer.child(say(dots, font, k.text_subtle).a11y_hidden());
            }
            container = container.child(spacer).child(mask);
        } else {
            let ink = if self.disabled { k.text_subtle } else { k.text_default };
            let mut field = bare(self.edit, font, k, &self.placeholder)
                .key("value")
                .label(aria.clone())
                .color(ink)
                .w(natural)
                .grow(1.0)
                .shrink()
                .pr(pr)
                .disabled(self.disabled)
                .read_only(self.read_only);
            if !self.revealed {
                if let Some(show) = toggle(true) {
                    field = field.on_input_change_handler(show);
                }
            } else if let Some(hide) = hide_to_mask {
                field = field.on_input_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                    let escape = ev.key == Key::Escape;
                    if escape {
                        hide.call(s, tx);
                    }
                    escape
                }));
            }
            container = container.child(wired(field, self.wire));
        }

        if !self.disabled {
            let shown = self.revealed;
            let mut eye = row()
                .key("toggle")
                .role("button")
                .label(if shown { "Hide value" } else { "Reveal value" })
                .focusable(true)
                .tab_index(if shown { 0 } else { -1 })
                .radius(4.0)
                .no_focus_ring()
                .children(keyboard_rings(ring([4.0; 4])))
                .hover_group()
                .hover_motion(Anim::INSTANT, Anim::INSTANT)
                .cursor(Cursor::Pointer)
                .pin(None, Some((h - icon_size) / 2.0), Some(pad), None)
                .size(icon_size, icon_size)
                .child(
                    glyph(if shown { &icons::EYE_SLASH } else { &icons::EYE }, icon_size, k.text_subtle)
                        .group_color(k.text_default)
                        .group_focus_within("toggle"),
                );
            eye = crate::base::browser_outline(eye, 4.0, false, k);
            if shown {
                eye = eye
                    .press_on_return()
                    .press_scale(0.92)
                    .press_brightness(if k.dark { 0.82 } else { 0.78 })
                    .press_motion(PRESS_DOWN, PRESS_UP);
                if let Some(hide) = hide.clone() {
                    let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
                    eye = eye.on_press(TxHandler::from_erased(move |mut s, tx| {
                        lens(s.reborrow()).set_sensitive_focus(&key, true);
                        hide.call(s.reborrow(), tx);
                        if has_value {
                            tx.focus_in(key.clone(), "mask", false);
                        }
                    }));
                }
            } else {
                eye = eye.opacity(0.0).inert();
            }
            container = container.child(eye);
        }

        if has_value && !self.disabled {
            let done = self.ui.is_copied(&self.key);
            let (lens, id, value) = (Rc::clone(&self.ui.lens), self.key.clone(), self.edit.text.clone());
            let then = self.on_copy;
            let motion = rune::Curve::tween_proportional(FAST, EASE);
            let visible = self.edit.focused || focused || hovered;
            let opacity = self.ui.sensitive_copy_opacity(&self.key, visible);
            let copy = row()
                .key("copy")
                .role("button")
                .label(if done { "Copied" } else { "Copy to clipboard" })
                .live_region(LiveRegion::Polite)
                .focusable(true)
                .press_on_return()
                .pin(None, Some(-21.0), Some(8.0), None)
                .animated_changes()
                .opacity(if visible { 1.0 } else { 0.0015 })
                .live_opacity(opacity.smooth_with(motion))
                .px(8.0)
                .py(2.0)
                .corners([6.0, 6.0, 0.0, 0.0])
                .fill(k.brand)
                .hover_brightness(1.2)
                .no_focus_ring()
                // The ring reaches under the fill, so the page does not shine through between them.
                .children(keyboard_rings(
                    el().pin(Some(0.5), Some(0.5), Some(0.5), Some(0.5))
                        .corners([5.5, 5.5, 0.0, 0.0])
                        .focus_ring(2.5, 0.0, k.brand)
                        .inert(),
                ))
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    lens(s.reborrow()).copy_shown(id.clone(), value.clone(), COPIED_SECS, None, then.clone(), tx);
                }))
                .child(say(if done { "Copied" } else { "Copy" }, XS, k.text_on_brand));
            container = container.child(press_emphasis(copy, k, true));
        }

        match self.label {
            Some(label) => {
                let key = format!("{}-label-tooltip", self.key);
                let mut field = Field::new(label, container).error(self.error).fit();
                if let Some((layer, text)) = self.tooltip {
                    field = field.label_tooltip(self.ui, layer, key, text);
                }
                match self.description {
                    Some(text) => field.description(text).build(k),
                    None => field.build(k),
                }
            }
            None => container,
        }
    }
}
