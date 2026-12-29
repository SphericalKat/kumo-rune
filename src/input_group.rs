use rune::EditLens;
use std::rc::Rc;

use rune::{BoolHandler, Color, Cursor, El, IconSource, TextEdit, TextStyle, Tx, col, el, row, text};

use crate::base::{Size, Wire, field_width, glyph, ringed, say, selection_color, still, tab_select, wired};
use crate::field::{FieldError, under_error};
use crate::input::{bare, field_line, field_setters};
use crate::type_::{BASE, XS};
use crate::{Button, Theme, Ui, icons};

/// One size of an input group.
struct Tokens {
    h: f32,
    outer: f32,
    seam: f32,
    radius: f32,
    font: TextStyle,
    icon: f32,
    addon_start: f32,
    addon_end: f32,
    button_start: f32,
    button_end: f32,
    suffix_pad: f32,
}

fn tokens(size: Size) -> Tokens {
    let h = size.points();
    match size {
        Size::Xs => Tokens {
            h,
            outer: 6.0,
            seam: 4.0,
            radius: 4.0,
            font: XS,
            icon: 10.0,
            addon_start: 6.0,
            addon_end: 6.0,
            button_start: 4.0,
            button_end: 4.0,
            suffix_pad: 6.0,
        },
        Size::Sm => Tokens {
            h,
            outer: 8.0,
            seam: 6.0,
            radius: 6.0,
            font: XS,
            icon: 13.0,
            addon_start: 6.0,
            addon_end: 6.0,
            button_start: 4.0,
            button_end: 4.0,
            suffix_pad: 8.0,
        },
        Size::Base => Tokens {
            h,
            outer: 12.0,
            seam: 8.0,
            radius: 8.0,
            font: BASE,
            icon: 18.0,
            addon_start: 8.0,
            addon_end: 8.0,
            button_start: 4.0,
            button_end: 4.0,
            suffix_pad: 12.0,
        },
        Size::Lg => Tokens {
            h,
            outer: 16.0,
            seam: 10.0,
            radius: 8.0,
            font: BASE,
            icon: 20.0,
            addon_start: 10.0,
            addon_end: 10.0,
            button_start: 6.0,
            button_end: 2.0,
            suffix_pad: 16.0,
        },
    }
}

/// How far a field before a suffix reaches over it, so that the caret after the last letter does not scroll the text.
const CARET_ROOM: f32 = 3.0;

fn compact(size: Size) -> Size {
    match size {
        Size::Xs | Size::Sm => Size::Xs,
        Size::Base => Size::Sm,
        Size::Lg => Size::Base,
    }
}

/// A text field with parts inside its surface: an icon, a suffix, a button.
/// A visible label comes from wrapping the group in a `Field`, as for `Input`.
///
/// ```
/// # use kumo_rune::{InputGroup, Theme};
/// # use rune::TextEdit;
/// struct App { domain: TextEdit }
/// let s = App { domain: TextEdit::default() };
/// InputGroup::new(&s.domain)
///     .suffix(".workers.dev")
///     .on_edit(|s: &mut App| &mut s.domain)
///     .build(Theme::light());
/// ```
pub struct InputGroup<'a> {
    pub(crate) edit: &'a TextEdit,
    placeholder: String,
    label: Option<String>,
    size: Size,
    invalid: bool,
    disabled: bool,
    start: Vec<El>,
    start_button: Option<Box<Button>>,
    end: Vec<El>,
    end_button: Option<Box<Button>>,
    end_action: Option<El>,
    buttons: Vec<Button>,
    suffix: Option<String>,
    ui: Option<&'a Ui>,
    ringless: bool,
    error: Option<FieldError>,
    lens: Option<EditLens>,
    wire: Vec<Wire>,
}

impl<'a> InputGroup<'a> {
    /// A group bound to `edit`.
    pub fn new(edit: &'a TextEdit) -> InputGroup<'a> {
        InputGroup {
            edit,
            placeholder: String::new(),
            label: None,
            size: Size::Base,
            invalid: false,
            disabled: false,
            start: Vec::new(),
            start_button: None,
            end: Vec::new(),
            end_button: None,
            end_action: None,
            buttons: Vec::new(),
            suffix: None,
            ui: None,
            ringless: false,
            error: None,
            lens: None,
            wire: Vec::new(),
        }
    }

    field_setters!();

    /// No border of its own, for a toolbar that draws one around all its tools.
    pub(crate) fn ringless(mut self) -> Self {
        self.ringless = true;
        self
    }

    /// The control height and spacing.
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
        let size = tokens(self.size).icon;
        self.start(glyph(icon, size, k.text_subtle))
    }

    /// Quiet text before the text, such as `@`.
    pub fn start_text(self, text: impl Into<String>, k: &Theme) -> Self {
        let font = tokens(self.size).font;
        self.start(say(text, font, k.text_subtle).unselectable())
    }

    /// A small button in the addon before the text.
    pub fn start_button(mut self, button: Button) -> Self {
        self.start_button = Some(Box::new(button));
        self
    }

    /// An element after the text.
    pub fn end(mut self, e: El) -> Self {
        self.end.push(e);
        self
    }

    /// An icon after the text.
    pub fn end_icon(self, icon: impl Into<IconSource>, color: Color) -> Self {
        let size = tokens(self.size).icon;
        self.end(glyph(icon, size, color))
    }

    /// Quiet text after the text, such as a domain.
    pub fn end_text(self, text: impl Into<String>, k: &Theme) -> Self {
        let font = tokens(self.size).font;
        self.end(say(text, font, k.text_subtle).unselectable())
    }

    /// A small button in the addon after the text.
    pub fn end_button(mut self, button: Button) -> Self {
        self.end_button = Some(Box::new(button));
        self
    }

    /// A finished button in the addon after the text, such as one wrapped in a tooltip.
    pub fn end_action(mut self, e: El) -> Self {
        self.end_action = Some(e);
        self
    }

    /// A button beside the input that keeps its own border and size.
    pub fn button(mut self, button: Button) -> Self {
        self.buttons.push(button);
        self
    }

    /// Quiet text that follows what you type, such as a domain.
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.suffix = Some(text.into());
        self
    }

    /// Tracks focus so a hybrid group can swap its border colour.
    pub fn ui(mut self, ui: &'a Ui) -> Self {
        self.ui = Some(ui);
        self
    }

    /// Shows `error` under the group and draws its ring red. Pass text, an `El` for rich content, or an
    /// `Option` of either. An empty message shows nothing.
    pub fn error(mut self, error: impl Into<FieldError>) -> Self {
        self.error = error.into().present();
        self.invalid |= self.error.is_some();
        self
    }

    pub fn build(mut self, k: &Theme) -> El {
        let error = self.error.take();
        let control = self.build_control(k);
        framed(control, error, k)
    }

    /// The group as a toolbar item: it has no border of its own.
    pub(crate) fn in_toolbar(mut self, corners: [f32; 4], bar_disabled: bool, k: &Theme) -> El {
        let error = self.error.take();
        let control = self.ringless().build_control_inner(bar_disabled, k).corners(corners);
        framed(control, error, k).grow(1.0).min_w(0.0)
    }

    fn build_control(self, k: &Theme) -> El {
        self.build_control_inner(false, k)
    }

    fn build_control_inner(self, buttons_disabled: bool, k: &Theme) -> El {
        let t = tokens(self.size);
        let name = self.label.unwrap_or_else(|| self.placeholder.clone());
        let has_start = !self.start.is_empty() || self.start_button.is_some();
        let has_end = !self.end.is_empty() || self.end_button.is_some() || self.end_action.is_some();
        let has_addon = has_start || has_end;
        let hybrid = !self.buttons.is_empty() && has_addon;
        let individual = !self.buttons.is_empty() && !has_addon;
        let group_key = format!("group-{:x}", self.edit as *const TextEdit as usize);
        let focused = self.ui.is_some_and(|ui| ui.focus_within(&group_key));

        let line = field_line(self.edit, t.font);
        let fitted = t.font.lh(line);
        let mut field = bare(self.edit, fitted, k, &self.placeholder)
            .label(name)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .color(if self.disabled { k.text_inactive } else { k.text_default })
            .caret_color(if self.disabled { k.text_inactive } else { k.text_default })
            .selection_color(selection_color(k));
        field = match self.lens.clone() {
            Some(lens) => {
                field.on_edit_handler(lens.clone()).chain_on_focus_within_change_handler(tab_select(lens, true))
            }
            None => field.select_all_on_focus(true),
        };
        field = wired(field, self.wire);
        let pl = if has_start { t.seam } else { t.outer };
        let pr = if self.suffix.is_some() {
            0.0
        } else if has_end {
            t.seam
        } else {
            t.outer
        };
        let field = if self.suffix.is_some() {
            field.pl(pl).pr(pr)
        } else {
            field.pl(pl).pr(pr).w(field_width(t.font).0 + pl + pr).grow(1.0).shrink()
        };
        let has_suffix = self.suffix.is_some();
        let value = self.edit.text.clone();
        let placeholder = self.placeholder.clone();
        let sized = |field: El, height: f32| -> El {
            let field = field.h(height).pt((height - line) / 2.0);
            if !has_suffix {
                return field;
            }
            let hidden = |s: String| text(s).font(t.font).color(Color::TRANSPARENT).h(0.0).a11y_hidden();
            // `field-sizing: content` makes the field as wide as its text, and one point wide when that is empty.
            let sizer = col().h(0.0).min_w(pl + 1.0).pl(pl).child(hidden(if value.is_empty() {
                placeholder.clone()
            } else {
                value.clone()
            }));
            el().h(height).shrink().min_w(0.0).child(sizer).child(field.pin(
                Some(0.0),
                Some(0.0),
                Some(-CARET_ROOM),
                Some(0.0),
            ))
        };

        let addon = |els: Vec<El>, pad: (f32, f32)| row().items_center().gap(6.0).pl(pad.0).pr(pad.1).children(els);

        let lock_buttons = self.disabled || buttons_disabled;
        let start_button_el = self.start_button.map(|b| {
            let mut b = (*b).ghost().size(compact(self.size)).icon_size(t.icon);
            if lock_buttons {
                b = b.disabled(true);
            }
            b.focus_ring(1.5, k.focus_soft()).with(|e| e.layer_opacity(1.0)).build(k)
        });
        let start_contains_button = start_button_el.is_some();
        let start_pad = if start_contains_button { t.button_start } else { t.addon_start };
        let mut start_els = self.start;
        if let Some(button) = start_button_el {
            start_els.push(button);
        }
        let start_addon = has_start.then(|| addon(start_els, (start_pad, 0.0)));
        let end_button_el = self.end_button.map(|b| {
            let mut b = (*b).ghost().size(compact(self.size)).icon_size(t.icon);
            if lock_buttons {
                b = b.disabled(true);
            }
            b.focus_ring(1.5, k.focus_soft()).with(|e| e.layer_opacity(1.0)).build(k)
        });
        let contains_button = end_button_el.is_some() || self.end_action.is_some();
        let end_pad = if contains_button { t.button_end } else { t.addon_end };
        let mut end_els = self.end;
        if let Some(button) = end_button_el {
            end_els.push(button);
        }
        if let Some(action) = self.end_action {
            end_els.push(action);
        }
        let end_addon = has_end.then(|| addon(end_els, (0.0, end_pad)));

        // It starts at its own width and the space after it grows, so a long value shrinks field and suffix alike.
        let suffix = self.suffix.map(|text| {
            let suffix = row()
                .items_center()
                .shrink()
                .min_w(0.0)
                .pr(t.suffix_pad)
                .child(say(text, t.font, k.text_subtle).truncate().shrink().unselectable());
            [suffix, el().grow(1.0)]
        });

        let root_row =
            || row().w_full().h(t.h).radius(t.radius).fill(k.control).items_center().gap(0.0).cursor(Cursor::Text);
        // Kumo draws no red edge on a group with buttons: its error ring has no width there.
        let edge = if focused { k.focus_soft() } else { k.line };
        let root = if hybrid {
            let mut zone = row()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(t.h)
                .corners([t.radius, 0.0, 0.0, t.radius])
                .fill(k.control)
                .border(1.0, edge)
                .border_layout()
                .items_center()
                .gap(0.0)
                .cursor(Cursor::Text);
            let inner_h = t.h - 2.0;
            let field = sized(field, inner_h);
            if let Some(s) = start_addon {
                zone = zone.child(s);
            }
            zone = zone.child(field);
            if let Some(s) = suffix {
                zone = zone.children(s);
            }
            if let Some(e) = end_addon {
                zone = zone.child(e);
            }
            let zone = match self.ui {
                Some(ui) => {
                    let lens = Rc::clone(&ui.lens);
                    let key = group_key.clone();
                    zone.on_focus_within_change_handler(BoolHandler::from_erased(move |s, inside, _| {
                        lens(s).set_focus_within(&key, inside);
                    }))
                }
                None => zone,
            };
            let mut root = root_row().child(zone);
            let last = self.buttons.len() - 1;
            for (i, b) in self.buttons.into_iter().enumerate() {
                root = root.child(direct_button(b, self.size, lock_buttons, i == last, k));
            }
            root
        } else if individual {
            let mut root = root_row();
            let field_box = row()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(t.h)
                .corners([t.radius, 0.0, 0.0, 0.0])
                .border(1.0, edge)
                .border_layout()
                .items_center()
                .cursor(Cursor::Text);
            let inner_h = t.h - 2.0;
            let mut input = sized(field, inner_h);
            if let Some(s) = suffix {
                input = input.grow(1.0);
                root = root.child(
                    field_box.child(row().grow(1.0).shrink().min_w(0.0).items_center().child(input).children(s)),
                );
            } else {
                root = root.child(field_box.child(input));
            }
            let last = self.buttons.len() - 1;
            for (i, b) in self.buttons.into_iter().enumerate() {
                root = root.child(direct_button(b, self.size, lock_buttons, i == last, k));
            }
            root
        } else {
            let mut e = root_row();
            let rest = if self.invalid { k.danger } else { k.line };
            let focus = if self.invalid { k.danger } else { k.focus_soft() };
            e = still(if self.ringless { e } else { ringed(e, 1.0, rest, &[]) })
                .focus_within_flat()
                .focus_within_ring(1.5, 0.0, focus);
            let field = sized(field, t.h);
            if let Some(s) = start_addon {
                e = e.child(s);
            }
            e = e.child(field);
            if let Some(s) = suffix {
                e = e.children(s);
            }
            if let Some(a) = end_addon {
                e = e.child(a);
            }
            e
        };
        if self.disabled { root.layer_opacity(0.5) } else { root }
    }
}

/// The group with its message under it, when there is one.
fn framed(control: El, error: Option<FieldError>, k: &Theme) -> El {
    match error {
        Some(error) => under_error(control, error, k),
        None => control,
    }
}

fn direct_button(mut b: Button, size: Size, disabled: bool, last: bool, k: &Theme) -> El {
    b = b.size(size).icon_size(tokens(size).icon);
    if disabled {
        b = b.disabled(true);
    }
    let line = k.line;
    let focus = k.focus_soft();
    b.joined(true, !last)
        .ringless()
        .focus_ring(0.0, Color::TRANSPARENT)
        .with(move |e| e.ml(-1.0).border(1.0, line).border_layout().focus_border(focus).layer_opacity(1.0))
        .build(k)
}

/// A one-line field that shows a magnifying glass.
pub fn search_input<'a>(edit: &'a TextEdit, k: &Theme) -> InputGroup<'a> {
    InputGroup::new(edit).start_icon(&icons::MAGNIFYING_GLASS, k)
}
