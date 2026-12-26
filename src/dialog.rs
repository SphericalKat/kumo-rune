use std::cell::Cell;
use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Curve, Drag, DragHandler, Edge, El, ElementInfo, IconSource, IntoPressHandler, LayoutHandler,
    Phase, PointerHandler, ScrollSpec, Transition, Tx, TxHandler, col, el, live::Property, row,
};
use rune_headless as headless;

use crate::base::{
    DRAWER, EASE, EASE_OUT, FAST, ModalLayer, Modality, On, SHADOW_DIALOG, SHADOW_XS, Size, fade, glyph, on,
    page_highlight, recolor, ringed, say, say_pretty, selectable_texts, settled, still, watch_keys,
};
use crate::sheet_swipe::{Swipe, close_unless_moved};
use crate::type_::{BASE, LG, MD, XL, weight};
use crate::ui::Sheet;
use crate::{Button, ButtonGroup, ButtonVariant, Dropdown, DropdownItem, Theme, Ui, icons};

/// How wide a [`Dialog`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSize {
    /// 288 points.
    Sm,
    /// 384 points.
    #[default]
    Base,
    /// 512 points.
    Lg,
    /// 768 points.
    Xl,
}

impl DialogSize {
    fn width(self) -> f32 {
        match self {
            DialogSize::Sm => 288.0,
            DialogSize::Base => 384.0,
            DialogSize::Lg => 512.0,
            DialogSize::Xl => 768.0,
        }
    }
}

/// A modal dialog: a question or a form over the window.
///
/// ```
/// # use kumo_rune::{Dialog, Theme};
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Dialog::new("saved", "Saved", false).text("Your changes are safe.").build(k, &mut layer);
/// ```
pub struct Dialog<'a> {
    key: String,
    open: bool,
    size: DialogSize,
    title: String,
    text: Option<String>,
    body: Option<El>,
    actions: Vec<Button>,
    alert: bool,
    close: Option<TxHandler>,
    icon: Option<(IconSource, bool)>,
    max_width: Option<f32>,
    content: Option<El>,
    viewport: Option<(f32, f32)>,
    trigger_key: Option<String>,
    initial_focus: Option<String>,
    final_focus: Option<String>,
    ui: Option<&'a Ui>,
    on_open_change_complete: Option<On<bool>>,
    disable_pointer: bool,
    modality: Modality,
}

impl<'a> Dialog<'a> {
    /// Build it while `open` is false too, so that it can play its exit.
    pub fn new(key: impl Into<String>, title: impl Into<String>, open: bool) -> Dialog<'a> {
        Dialog {
            key: key.into(),
            open,
            size: DialogSize::Base,
            title: title.into(),
            text: None,
            body: None,
            actions: Vec::new(),
            alert: false,
            close: None,
            icon: None,
            max_width: None,
            content: None,
            viewport: None,
            trigger_key: None,
            initial_focus: None,
            final_focus: None,
            ui: None,
            on_open_change_complete: None,
            disable_pointer: false,
            modality: Modality::Modal,
        }
    }

    /// The window's [`Ui`], so that nothing below reacts to presses while the dialog closes.
    pub fn ui(mut self, ui: &'a Ui) -> Self {
        self.ui = Some(ui);
        self
    }

    /// Keeps the dialog open on a press outside it. Escape and the close button still close it.
    pub fn disable_pointer_dismissal(mut self, disabled: bool) -> Self {
        self.disable_pointer = disabled;
        self
    }

    /// Sets how the page outside behaves. `Modality::Modal` (`true`) blocks the page, traps Tab, and locks page scroll.
    /// `Modality::TrapFocus` (`"trap-focus"`) blocks the page and traps Tab, but the wheel still scrolls the page.
    /// `Modality::NonModal` (`false`) keeps a scrim, lets the wheel scroll the page, and closes the dialog when focus moves
    /// out of it. A press on the scrim closes it too. `disable_pointer_dismissal` stops both closes.
    pub fn modal(mut self, modality: Modality) -> Self {
        self.modality = modality;
        self
    }

    /// Runs with `true` when the opening motion ends, and with `false` when the closing motion ends.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change_complete = Some(on(f));
        self
    }

    /// The panel width. 384 points by default; `max_width` and the window can make it narrower.
    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// Quiet text under the title.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// An element under the text.
    pub fn body(mut self, e: El) -> Self {
        self.body = Some(e);
        self
    }

    /// A button at the bottom. The last one is at the right edge.
    pub fn action(mut self, button: Button) -> Self {
        self.actions.push(button);
        self
    }

    /// Makes someone answer: a press outside doesn't close it.
    pub fn alert(mut self) -> Self {
        self.alert = true;
        self
    }

    /// Runs on Escape, on the close button and on a press outside.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    /// A round danger icon before the title, as an alert asks.
    pub fn leading_icon(mut self, icon: impl Into<IconSource>, filled: bool) -> Self {
        self.icon = Some((icon.into(), filled));
        self
    }

    /// Caps the panel's width on desktop.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Replaces the built-in header, text, body and actions with your own content.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self
    }

    /// The size to fit the dialog to. The window's, unless you set it.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = Some((width, height));
        self
    }

    /// The key of the control that opened this dialog.
    pub fn trigger_key(mut self, key: impl Into<String>) -> Self {
        self.trigger_key = Some(key.into());
        self
    }

    /// Focuses the control with this key when the dialog opens. A keyboard open also shows its focus ring.
    /// Without it, the dialog focuses its first control.
    pub fn initial_focus(mut self, key: impl Into<String>) -> Self {
        self.initial_focus = Some(key.into());
        self
    }

    /// Returns focus to the control with this key when the closing motion ends, instead of the trigger.
    /// Without the control, the focus goes back to the trigger.
    pub fn final_focus(mut self, key: impl Into<String>) -> Self {
        self.final_focus = Some(key.into());
        self
    }

    pub fn build(mut self, k: &Theme, layer: &mut Vec<El>) {
        let (w, h) = self.viewport.or_else(rune::memo::window_size).unwrap_or((1024.0, 768.0));
        let desktop = w >= 640.0;
        let top = if desktop { 64.0 } else { 32.0 };
        let place = col().w_full().h_full().items_center().px(16.0).pt(top);
        let curve = Curve::tween_proportional(0.15, EASE);
        let done = self.on_open_change_complete.take();
        let place = place.children(settled(&self.key, self.open, curve, curve, done.as_ref()));
        if !self.open {
            layer.push(closed(place, self.key.clone(), self.trigger_key));
            if let Some(ui) = self.ui {
                ui.closing_shield(&self.key, 0.15, true, self.final_focus.clone(), layer);
            }
            return;
        }
        let on_close = self.close.take();
        let cap_h = (h - if desktop { 96.0 } else { 64.0 }).max(0.0);
        let width = self.max_width.map_or_else(|| self.size.width(), |m| m.min(self.size.width()));
        let max_w = width.min((w - 32.0).max(0.0));
        let has_icon = self.icon.is_some();
        let content = self.content.unwrap_or_else(|| {
            let title_style = if has_icon { weight(LG, 600.0) } else { weight(XL, 600.0) };
            let title = say_pretty(self.title.clone(), title_style, k.text_default).wrap().role("heading").level(2);
            let mut close = Button::icon_only(&icons::X, k.words.layer_dialog_close);
            if let Some(f) = &on_close {
                close = close.on_press(f.clone());
            }
            let mut inner = col().w_full().padding(32.0);
            if let Some((_icon, filled)) = self.icon {
                let ink = if filled { k.danger } else { k.text_danger };
                let mark = if filled { &icons::WARNING_FILL } else { &icons::WARNING };
                let badge = row()
                    .size(40.0, 40.0)
                    .center()
                    .radius(20.0)
                    .fill(fade(k.danger, 0.2))
                    .child(glyph(mark, 20.0, ink));
                inner =
                    inner.child(row().w_full().items_center().gap(12.0).mb(16.0).child(badge).child(title.shrink()));
            } else {
                let head = row().w_full().items_start().justify_between().gap(16.0).mb(16.0).child(title.shrink());
                inner = inner.child(if self.alert { head } else { head.child(close.build(k)) });
            }
            let has_text = self.text.is_some();
            inner = inner.children(self.text.clone().map(|t| say_pretty(t, MD, k.text_subtle).wrap()));
            inner = inner.children(self.body.map(|b| if has_text { b.mt(16.0) } else { b }));
            if !self.actions.is_empty() {
                let actions = self.actions.into_iter().map(|b| b.build(k));
                inner = inner.child(row().w_full().justify_end().gap(8.0).mt(32.0).children(actions));
            }
            inner
        });
        let mut dialog = headless::Dialog::new(self.key.clone()).label(self.title.clone()).open(true);
        if self.alert {
            dialog = dialog.role("alertdialog");
        }
        if self.alert || self.disable_pointer {
            dialog = dialog.click_outside(false);
        }
        let modality = if self.alert { Modality::Modal } else { self.modality };
        if let Some(text) = self.text {
            dialog = dialog.description(text);
        }
        let content_key = format!("{}-content", headless::dialog_key(&self.key));
        let view = still(col())
            .key(content_key.clone())
            .selection_group(true)
            .w_full()
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .child(content);
        let helper = match self.initial_focus.take() {
            Some(key) => Some(focus_on_open(Some(key), true, Some(content_key))),
            None if modality == Modality::NonModal => Some(focus_on_open(None, false, Some(content_key))),
            None => None,
        };
        let card = col().w_full().max_w(max_w).shrink().min_h(0.0).max_h(cap_h).radius(12.0).fill(k.base).child(view);
        let card = match helper {
            Some(helper) => card.child(helper),
            None => card,
        };
        let panel = ringed(card, 1.0, k.line, SHADOW_DIALOG);
        let panel = match self.ui {
            Some(ui) => {
                let (lens, key) = (Rc::clone(&ui.lens), self.key.clone());
                let panel = ui.watch_dialog(&self.key, panel, 0.15, EASE);
                panel.on_layout_handler(LayoutHandler::from_erased(move |mut s, rect: [f32; 4], _tx: &mut Tx| {
                    lens(s.reborrow()).set_panel_rect(&key, rect);
                }))
            }
            None => panel,
        };
        mount_with(
            dialog,
            panel,
            Transition::scale(0.9),
            curve,
            curve,
            true,
            place,
            on_close,
            modality,
            !self.disable_pointer,
            self.ui.map(|ui| ui.scrim_pan(&self.key)),
            self.ui.map(|ui| Rc::clone(&ui.lens)),
            self.key.clone(),
            self.trigger_key,
            k,
            layer,
        );
    }
}

/// The way a phone sheet of a [`LayerDialog`] follows a finger and closes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwipeDirection {
    /// The sheet follows the finger down, and a swipe down past half its height closes it.
    #[default]
    Down,
    /// The sheet follows the finger up, and a swipe up past half its height closes it.
    Up,
    /// The sheet follows the finger left, and a swipe left past half its width closes it.
    Left,
    /// The sheet follows the finger right, and a swipe right past half its width closes it.
    Right,
}

/// How wide a [`LayerDialog`] is on desktop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerDialogSize {
    /// 448 points.
    Sm,
    /// 576 points.
    #[default]
    Base,
    /// 672 points.
    Lg,
    /// 768 points.
    Xl,
}

impl LayerDialogSize {
    fn max_width(self) -> f32 {
        match self {
            LayerDialogSize::Sm => 448.0,
            LayerDialogSize::Base => 576.0,
            LayerDialogSize::Lg => 672.0,
            LayerDialogSize::Xl => 768.0,
        }
    }
}

/// Where a [`LayerDialog`] sits on desktop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerDialogAlign {
    /// Centered vertically.
    #[default]
    Center,
    /// Near the top of the window.
    Top,
}

/// The one main action in a [`LayerDialog`].
pub struct LayerDialogAction {
    label: String,
    accessible_label: Option<String>,
    variant: ButtonVariant,
    loading: bool,
    disabled: bool,
    press: Option<TxHandler>,
    menu: Vec<DropdownItem>,
    menu_label: String,
    menu_open: bool,
    menu_toggle: Option<On<bool>>,
}

impl LayerDialogAction {
    pub fn new(label: impl Into<String>) -> LayerDialogAction {
        LayerDialogAction {
            label: label.into(),
            accessible_label: None,
            variant: ButtonVariant::Primary,
            loading: false,
            disabled: false,
            press: None,
            menu: Vec::new(),
            menu_label: "More actions".into(),
            menu_open: false,
            menu_toggle: None,
        }
    }

    /// What assistive technology reads, when the visible label alone is not enough.
    pub fn accessible_label(mut self, label: impl Into<String>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// A red action for an irreversible outcome.
    pub fn destructive(mut self) -> Self {
        self.variant = ButtonVariant::Destructive;
        self
    }

    /// Shows a spinner and stops presses while work is pending.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Dims the button and stops its press. The menu caret disables only when every menu item is disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs when someone presses the action button.
    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }

    /// Related actions in a menu beside the button.
    pub fn menu(mut self, label: impl Into<String>, open: bool, items: impl IntoIterator<Item = DropdownItem>) -> Self {
        self.menu_label = label.into();
        self.menu_open = open;
        self.menu.extend(items);
        self
    }

    /// Runs with the menu's new open state.
    pub fn on_menu_open<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.menu_toggle = Some(crate::base::on(f));
        self
    }
}

/// A dialog with a raised page inside a tinted frame.
///
/// Your app keeps the open flag and one `Ui` between frames.
///
/// ```
/// # use kumo_rune::{LayerDialog, LayerDialogAction, Text, Theme, Ui};
/// struct App { ui: Ui, open: bool }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui), open: false };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let body = Text::new("Update the Worker settings.").build(k);
/// let _ = LayerDialog::new(&app.ui, "edit-worker", "Edit Worker", body, app.open)
///     .description("Changes apply on the next request.")
///     .action(LayerDialogAction::new("Save").on_press(|s: &mut App| s.open = false))
///     .on_close(|s: &mut App| s.open = false)
///     .build(k, &mut layer);
/// ```
pub struct LayerDialog<'a> {
    ui: &'a Ui,
    key: String,
    open: bool,
    title: String,
    description: Option<String>,
    description_el: Option<El>,
    body: El,
    close: Option<TxHandler>,
    size: LayerDialogSize,
    align: LayerDialogAlign,
    alert: bool,
    dismiss_disabled: bool,
    dismiss_label: Option<String>,
    close_label: Option<String>,
    action: Option<LayerDialogAction>,
    viewport: Option<(f32, f32)>,
    trigger_key: Option<String>,
    initial_focus: Option<String>,
    final_focus: Option<String>,
    still: bool,
    on_open_change_complete: Option<On<bool>>,
    disable_pointer: bool,
    modality: Modality,
    swipe: SwipeDirection,
}

impl<'a> LayerDialog<'a> {
    /// Build it while `open` is false too, so that it can play its exit.
    pub fn new(ui: &'a Ui, key: impl Into<String>, title: impl Into<String>, body: El, open: bool) -> LayerDialog<'a> {
        LayerDialog {
            ui,
            key: key.into(),
            open,
            title: title.into(),
            description: None,
            description_el: None,
            body,
            close: None,
            size: LayerDialogSize::Base,
            align: LayerDialogAlign::Center,
            alert: false,
            dismiss_disabled: false,
            dismiss_label: None,
            close_label: None,
            action: None,
            viewport: None,
            initial_focus: None,
            trigger_key: None,
            final_focus: None,
            still: false,
            on_open_change_complete: None,
            disable_pointer: false,
            modality: Modality::Modal,
            swipe: SwipeDirection::Down,
        }
    }

    /// Quiet text under the title. It is also read as the dialog's description and folds away when the
    /// header condenses.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// A description built from your own elements.
    pub fn description_el(mut self, e: El) -> Self {
        self.description_el = Some(e);
        self
    }

    /// Runs on Escape, on the close button and on a press outside.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    /// The panel width on desktop. 576 points by default. On a phone the dialog fills the width.
    pub fn size(mut self, size: LayerDialogSize) -> Self {
        self.size = size;
        self
    }

    /// Where the dialog sits on desktop. Center by default; Top puts it 64 points from the top. On a
    /// phone it always sits at the bottom.
    pub fn align(mut self, align: LayerDialogAlign) -> Self {
        self.align = align;
        self
    }

    /// A confirmation that needs an explicit choice: no handle, no outside press.
    pub fn alert(mut self, alert: bool) -> Self {
        self.alert = alert;
        self
    }

    /// Blocks Close, Escape, the backdrop and the swipe while work is pending.
    pub fn dismiss_disabled(mut self, disabled: bool) -> Self {
        self.dismiss_disabled = disabled;
        self
    }

    /// Text of the automatic dismiss button. Defaults to `Words::layer_dialog_close`, or
    /// `Words::layer_dialog_cancel` in an alert.
    pub fn dismiss_label(mut self, label: impl Into<String>) -> Self {
        self.dismiss_label = Some(label.into());
        self
    }

    /// The accessible label of the header close button. Defaults to `Words::layer_dialog_close`. The button
    /// only shows when there is no action.
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// The main action in the footer. It adds the dismiss button and replaces the header close button.
    pub fn action(mut self, action: LayerDialogAction) -> Self {
        self.action = Some(action);
        self
    }

    /// The size to fit the dialog to. The window's, unless you set it.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = Some((width, height));
        self
    }

    /// The key of the control that opened this dialog.
    pub fn trigger_key(mut self, key: impl Into<String>) -> Self {
        self.trigger_key = Some(key.into());
        self
    }

    /// Focuses the control with this key when the dialog opens. A keyboard open also shows its focus ring.
    /// Without it, the panel takes the focus, so that a screen reader reads its name and description.
    pub fn initial_focus(mut self, key: impl Into<String>) -> Self {
        self.initial_focus = Some(key.into());
        self
    }

    /// Returns focus to the control with this key when the closing motion ends, instead of the trigger.
    /// Without the control, the focus goes back to the trigger.
    pub fn final_focus(mut self, key: impl Into<String>) -> Self {
        self.final_focus = Some(key.into());
        self
    }

    /// Keeps the dialog open on a press outside it. Escape and the close button still close it.
    pub fn disable_pointer_dismissal(mut self, disabled: bool) -> Self {
        self.disable_pointer = disabled;
        self
    }

    /// Sets the direction in which a finger moves the phone sheet to close it. `SwipeDirection::Down` by default.
    /// The sheet follows the finger after 20 points, and it moves back when the swipe does not reach half its size.
    pub fn swipe_direction(mut self, direction: SwipeDirection) -> Self {
        self.swipe = direction;
        self
    }

    /// Sets how the page outside behaves. `Modality::Modal` (`true`) blocks the page, traps Tab, and locks page scroll.
    /// `Modality::TrapFocus` (`"trap-focus"`) blocks the page and traps Tab, but the wheel still scrolls the page.
    /// `Modality::NonModal` (`false`) keeps a scrim, lets the wheel scroll the page, and closes the dialog when focus moves
    /// out of it. A press on the scrim closes it too. `disable_pointer_dismissal` stops both closes.
    /// An alert is always `Modality::Modal`.
    pub fn modal(mut self, modality: Modality) -> Self {
        self.modality = modality;
        self
    }

    /// Runs with `true` when the opening motion ends, and with `false` when the closing motion ends.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change_complete = Some(on(f));
        self
    }

    /// Opens and closes without motion.
    pub(crate) fn still(mut self) -> Self {
        self.still = true;
        self
    }

    /// A full-width divider between sections of the body.
    pub fn separator(k: &Theme, desktop: bool) -> El {
        el().h(1.0).my(16.0).mx(if desktop { -18.0 } else { -16.0 }).fill(k.hairline).role("separator")
    }

    pub fn build(mut self, k: &Theme, layer: &mut Vec<El>) {
        let (w, h) = self.viewport.or_else(rune::memo::window_size).unwrap_or((1024.0, 768.0));
        let desktop = w >= 640.0;
        let place = col().w_full().h_full().items_center();
        let place = match self.align {
            _ if !desktop => place.justify_end(),
            LayerDialogAlign::Center => place.px(16.0).justify_center().py(24.0),
            LayerDialogAlign::Top => place.px(16.0).justify_start().pt(64.0).pb(24.0),
        };
        let leaving = self.ui.sheet(&self.key).leaving;
        let enter =
            if desktop { Curve::tween_proportional(0.2, DRAWER) } else { Curve::tween_proportional(0.45, DRAWER) };
        let exit = Curve::tween_proportional(if desktop { 0.2 } else { leaving.unwrap_or(0.4) }, DRAWER);
        let (enter, exit) = if self.still { (Anim::INSTANT, Anim::INSTANT) } else { (enter, exit) };
        let done = self.on_open_change_complete.take();
        let place = place.children(settled(&self.key, self.open, enter, exit, done.as_ref()));
        if !self.open {
            layer.push(closed(place, self.key.clone(), self.trigger_key));
            let seconds = if desktop { 0.2 } else { self.ui.sheet(&self.key).leaving.unwrap_or(0.4) as f64 };
            self.ui.closing_shield(&self.key, seconds, false, self.final_focus.clone(), layer);
            return;
        }
        let condensed = self.ui.condensed(&self.key);
        let close_label = self.close_label.take().unwrap_or_else(|| k.words.layer_dialog_close.into());
        let dismiss_label = self.dismiss_label.take().unwrap_or_else(|| {
            if self.alert { k.words.layer_dialog_cancel.into() } else { k.words.layer_dialog_close.into() }
        });
        let close = self.close.take();
        let sheet = self.ui.sheet(&self.key);

        let px = if desktop { 18.0 } else { 16.0 };
        let desc_el =
            self.description_el.take().or_else(|| self.description.clone().map(|d| say(d, BASE, k.text_subtle).wrap()));
        let desc = desc_el.map(|d| {
            let clip_key = format!("{}-desc", self.key);
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            let text = col().w_full().pt(4.0).child(d);
            let clip = col().key(clip_key).w_full().clip_y().frame_motion(Anim::INSTANT).child(text).on_layout_handler(
                LayoutHandler::from_erased(move |mut s, rect: [f32; 4], _tx: &mut Tx| {
                    let ui = lens(s.reborrow());
                    if !ui.condensed(&key) && rect[3] > ui.desc_h(&key) + 0.01 {
                        ui.set_desc_h(&key, rect[3]);
                    }
                }),
            );
            let curve = Curve::tween_proportional(0.2, EASE_OUT);
            col()
                .key(format!("{}-fold", self.key))
                .w_full()
                .animated_changes()
                .animated_height_auto(!condensed, curve)
                .opacity(if condensed { 0.0 } else { 1.0 })
                .opacity_motion(curve)
                .child(clip)
        });
        let words = col()
            .grow(1.0)
            .shrink()
            .child(say_pretty(self.title.clone(), weight(MD, 500.0), k.text_default).wrap().role("heading").level(2))
            .children(desc);
        let mut head = row()
            .w_full()
            .shrink()
            .items_start()
            .justify_between()
            .gap(16.0)
            .px(px)
            .py(16.0)
            .corners([8.0, 8.0, 0.0, 0.0])
            .fill(k.base)
            .child(words);
        if self.action.is_none() {
            let mut b = Button::icon_only(&icons::X, close_label)
                .ghost()
                .icon_size(if desktop { 15.0 } else { 18.0 })
                .disabled(self.dismiss_disabled);
            if let Some(close) = &close {
                b = b.on_press(close.clone());
            }
            b = if desktop {
                b.size(Size::Sm).with(|e| e.radius(8.0).mt(-6.0).mr(-6.0))
            } else {
                b.size(Size::Lg).with(|e| e.mt(-8.0).mb(-8.0).mr(-8.0))
            };
            head = head.child(b.build(k));
        }
        let content = col().w_full().pt(2.0).px(px).pb(if desktop { 18.0 } else { 16.0 }).child(self.body);
        let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
        let scroller = col()
            .key(viewport_key(&self.key))
            .w_full()
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .on_scroll_offset_handler(move |mut s, pos, tx| {
                let ui = lens(s.reborrow());
                ui.set_scroll_pos(&key, [pos.offset[1], pos.max[1], pos.viewport[1]], tx);
                let scrolled = pos.offset[1] > 8.0;
                let now = ui.condensed(&key);
                let next = if !scrolled {
                    false
                } else if now {
                    true
                } else {
                    pos.max[1] - ui.desc_h(&key) > 16.0
                };
                if next != now {
                    ui.set_condensed(&key, next);
                    tx.animated();
                }
            })
            .child(content);
        let body_view = col().w_full().shrink().min_h(0.0).child(scroller).children(scrollbar(self.ui, &self.key, k));
        // On a phone the sheet slides in under a resting pointer: Kumo's bar waits for a move there. On desktop the dialog opens in place under it.
        let body_view = if desktop {
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            body_view.on_hover_change_handler(BoolHandler::from_erased(move |s, on, _| lens(s).set_bar_hover(&key, on)))
        } else {
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            let enter = PointerHandler::from_erased(move |s, _, _| lens(s).set_bar_hover(&key, true));
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            let leave = BoolHandler::from_erased(move |s, on, _| {
                if !on {
                    lens(s).set_bar_hover(&key, false);
                }
            });
            body_view.on_pointer_move_local_handler(enter).on_hover_change_handler(leave)
        };
        // On a phone a swipe on the head, the handle or the footer moves the sheet. In the body, only a swipe that the content cannot scroll does.
        let swipe = (!desktop && !self.alert && !self.dismiss_disabled && close.is_some())
            .then(|| Swipe::new(self.ui, &self.key, self.swipe));
        let claim = |el: El, scroll: [f32; 2]| match &swipe {
            Some(swipe) => swipe.claim(el, scroll),
            None => el,
        };
        let room = self.ui.scroll_pos(&self.key).map_or([0.0, 0.0], |[offset, max, _]| [offset, max]);
        let primary = still(col())
            .selection_group(true)
            .w_full()
            .shrink()
            .min_h(0.0)
            .radius(8.0)
            .clip_rounded(8.0)
            .fill(k.base)
            .child(claim(head, [0.0, 0.0]))
            .child(claim(body_view, room));
        // The phone card takes a swipe, which would keep every text in it out of the selection.
        let mut primary = selectable_texts(primary, page_highlight(k.dark));
        let mut dismiss = Button::new(dismiss_label).disabled(self.dismiss_disabled);
        if let Some(close) = &close {
            dismiss = dismiss.on_press(close.clone());
        }
        let hover = fade(k.fill, 0.5);
        dismiss = if desktop { dismiss.ghost().with(move |e| e.hover_fill(hover)) } else { dismiss };
        let action_el = self.action.take().map(|a| build_action(a, self.ui, &self.key, k, layer));
        let mut card_actions = None;
        if let Some(primary_action) = action_el {
            let actions = still(row())
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .child(dismiss.build(k))
                .child(primary_action);
            if desktop {
                card_actions = Some(actions.shrink().pt(7.0));
            } else {
                let footer =
                    actions.shrink().px(16.0).py(16.0).border_sides([1.0, 0.0, 0.0, 0.0], k.hairline).border_layout();
                primary = primary.child(claim(footer, [0.0, 0.0]));
            }
        }
        let cap_h = if desktop {
            match self.align {
                LayerDialogAlign::Center => (h - 48.0).max(0.0),
                LayerDialogAlign::Top => (h - 88.0).max(0.0),
            }
        } else {
            h * 0.85
        };
        let max_w = self.size.max_width();
        let mut card = col()
            .w_full()
            .max_w(if desktop { max_w } else { w })
            .shrink()
            .min_h(0.0)
            .max_h(cap_h)
            .padding(6.0)
            .fill(k.elevated)
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .child(match self.initial_focus.clone() {
                Some(key) => focus_on_open(Some(key), true, Some(headless::dialog_key(&self.key))),
                None => focus_on_open(Some(headless::dialog_key(&self.key)), false, None),
            });
        if desktop {
            card = ringed(card.radius(12.0), 1.0, k.line, SHADOW_DIALOG);
        } else {
            card = card
                .radius(0.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], k.hairline)
                .border_layout()
                .box_shadow(SHADOW_XS[0]);
        }
        if !desktop && !self.alert {
            let handle = row()
                .w_full()
                .shrink()
                .justify_center()
                .pt(6.0)
                .pb(12.0)
                .child(el().size(40.0, 4.0).radius(2.0).fill(k.fill).a11y_hidden());
            card = card.child(claim(handle, [0.0, 0.0]));
        }
        // The clip would cut off the ring, so the ring is on an element around it.
        let ring = col().w_full().grow(1.0).shrink().min_h(0.0).radius(8.0).child(primary);
        card = card.child(ringed(still(ring), 1.0, k.fill, &[]));
        if let Some(actions) = card_actions {
            card = card.child(actions);
        }
        let (dx, dy) = sheet_offset(self.swipe, &sheet);
        card = card.offset(dx, dy);
        if !desktop
            && !self.alert
            && !self.dismiss_disabled
            && let Some(close_handler) = close.clone()
        {
            let back = if sheet.swiping || sheet.leaving.is_some() {
                Anim::INSTANT
            } else {
                Curve::tween_proportional(0.45, DRAWER)
            };
            card = card.offset_motion(back);
            // The swipe that closes the sheet sets how it leaves, so the sheet closes one build later.
            if sheet.leaving.is_some() {
                let leave = TxHandler::from_erased(move |s, tx| {
                    tx.animated();
                    close_handler.call(s, tx);
                });
                card = card.child(el().key("leaving").size(0.0, 0.0).a11y_hidden().on_mount_handler(leave));
            }
        }
        let mut dialog = headless::Dialog::new(self.key.clone()).label(self.title.clone()).open(true);
        if self.alert {
            dialog = dialog.role("alertdialog");
        }
        if self.alert || self.disable_pointer {
            dialog = dialog.click_outside(false);
        }
        let modality = if self.alert { Modality::Modal } else { self.modality };
        if self.dismiss_disabled {
            dialog = dialog.close_disabled(true);
        }
        if let Some(desc) = self.description.clone() {
            dialog = dialog.description(desc);
        }
        let from = if desktop {
            Transition::offset(0.0, 8.0).combined(Transition::opacity())
        } else {
            let from = Transition::move_edge(Edge::Bottom).fade_last(0.001);
            let height = self.ui.panel_rect(&self.key).map(|r| r[3]);
            match height.filter(|_| sheet.leaving.is_some()) {
                Some(height) => {
                    let (_, dy) = sheet_offset(self.swipe, &sheet);
                    Transition::asymmetric(from, Transition::offset(0.0, (height - dy).max(0.0)).fade_last(0.001))
                }
                None => from,
            }
        };
        let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
        let card = card.on_layout_handler(LayoutHandler::from_erased(move |mut s, rect: [f32; 4], _tx: &mut Tx| {
            lens(s.reborrow()).set_panel_rect(&key, rect);
        }));
        let card = self.ui.watch_dialog(&self.key, card, if desktop { 0.2 } else { 0.45 }, DRAWER);
        mount_with(
            dialog,
            card,
            from,
            enter,
            exit,
            false,
            place,
            close.filter(|_| !self.dismiss_disabled),
            modality,
            !self.disable_pointer,
            Some(self.ui.scrim_pan(&self.key)),
            Some(Rc::clone(&self.ui.lens)),
            self.key.clone(),
            self.trigger_key.clone(),
            k,
            layer,
        );
    }
}

/// A scrim that closes the dialog on a press. It stays under the panel and lets Tab leave, unlike a modal scrim.
fn non_modal_scrim(
    key: &str,
    close: Option<TxHandler>,
    pan: Option<Rc<Cell<bool>>>,
    lens: Option<&headless::Lens<Ui>>,
    k: &Theme,
) -> El {
    let scrim = el()
        .key(format!("{key}-scrim"))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(k.recessed.alpha(0.8))
        .a11y_hidden()
        .wheel_passes_below();
    match close {
        Some(close) => {
            let close = match lens {
                Some(lens) => not_on_panel(close, key, lens),
                None => close,
            };
            close_unless_moved(scrim, pan, close)
        }
        None => scrim,
    }
}

fn viewport_key(key: &str) -> String {
    format!("{key}-viewport")
}

/// The scrollbar over the content of the dialog with `key`. It shows while the pointer is there or the content scrolls.
fn scrollbar(ui: &Ui, key: &str, k: &Theme) -> Option<El> {
    let [offset, max, viewport] = ui.scroll_pos(key).filter(|[_, max, viewport]| *max > 0.5 && *viewport > 30.0)?;
    let track = viewport - 12.0;
    let size = (track * viewport / (viewport + max)).max(16.0);
    let room = track - size - 2.0;
    let fade = Curve::tween_proportional(FAST, EASE);
    let thumb = el()
        .key(format!("{key}-thumb"))
        .pin(Some(1.0), Some(1.0 + (offset / max).clamp(0.0, 1.0) * room), None, None)
        .w(6.0)
        .h(size)
        .radius(3.0)
        .fill(k.contrast.alpha(0.1))
        .hover_fill(k.contrast.alpha(0.2))
        .press_fill(k.contrast.alpha(0.3))
        .hover_motion(fade, fade)
        .press_motion(fade, fade);
    let viewport_key = viewport_key(key);
    let bar = el()
        .key(format!("{key}-scrollbar"))
        .pin(None, Some(6.0), Some(2.0), Some(6.0))
        .w(8.0)
        .a11y_hidden()
        .animated_changes()
        .opacity(if ui.bar_shown(key) { 1.0 } else { 0.0 })
        .opacity_motion(fade)
        .on_drag_handler(DragHandler::from_erased(move |_, d: &mut Drag, tx: &mut Tx| {
            if d.phase == Phase::Down {
                // A press beside the thumb brings its middle there.
                let thumb = 1.0 + offset / max * room;
                let on_thumb = (thumb..thumb + size).contains(&d.start_y);
                d.data = if on_thumb { d.start_y - thumb } else { size / 2.0 };
            }
            let at = ((d.y - 1.0 - d.data) / room).clamp(0.0, 1.0);
            tx.scroll_to_instant(viewport_key.clone(), 0.0, at * max);
        }))
        .child(still(thumb));
    Some(bar)
}

/// Where a phone sheet sits from its place. A sheet that closes sideways snaps back on that axis, so it leaves downward.
fn sheet_offset(direction: SwipeDirection, sheet: &Sheet) -> (f32, f32) {
    match direction {
        SwipeDirection::Down => (0.0, sheet.y),
        SwipeDirection::Up => (0.0, -sheet.y),
        SwipeDirection::Left | SwipeDirection::Right if sheet.leaving.is_some() => (0.0, 0.0),
        SwipeDirection::Left => (-sheet.y, 0.0),
        SwipeDirection::Right => (sheet.y, 0.0),
    }
}

fn build_action(a: LayerDialogAction, ui: &Ui, key: &str, k: &Theme, layer: &mut Vec<El>) -> El {
    let variant = a.variant;
    let mut button = Button::new(a.label).variant(variant).loading(a.loading).disabled(a.disabled);
    if let Some(press) = a.press {
        button = button.on_press(press);
    }
    if let Some(label) = a.accessible_label {
        button = button.with(move |e| e.label(label.clone()));
    }
    if a.menu.is_empty() {
        return button.build(k);
    }
    let menu_disabled = a.disabled && a.menu.iter().all(DropdownItem::is_disabled);
    let caret = Button::icon_only(&icons::CARET_DOWN, a.menu_label.clone()).variant(variant).disabled(menu_disabled);
    let mut menu = Dropdown::new(ui, format!("{key}-menu"), a.menu_label.clone(), a.menu_open);
    if let Some(toggle) = a.menu_toggle {
        menu = menu.on_open_handler(toggle);
    }
    for item in a.menu {
        menu = menu.item(item);
    }
    let trigger = menu.build(caret, k, layer);
    row().w_fit().child(ButtonGroup::new(a.menu_label).child(button).build(k)).child(trigger)
}

/// Gives the focus to the control `target` when the dialog opens. The panel is the default target, so that a screen
/// reader reads its name and description.
///
/// Rune focuses a control inside the dialog, and never the panel while it holds a text field. This element takes that
/// focus and hands it on, so that no field gains and loses the focus. `keyboard_ring` shows the ring when the dialog
/// opened from the keyboard.
///
/// With `first_control`, a missing `target` leaves the focus on this element. It then gives the focus to the first
/// control of the dialog `scope`, as a browser does.
fn focus_on_open(target: Option<String>, keyboard_ring: bool, first_control: Option<String>) -> El {
    let has_target = target.is_some();
    let scope = first_control.clone();
    let mut helper = el()
        .pin(Some(0.0), Some(0.0), None, None)
        .size(1.0, 1.0)
        .focusable(true)
        .tab_index(-1)
        .autofocus()
        .no_focus_ring()
        .a11y_hidden()
        .on_mount_handler(TxHandler::any(move |tx| match &target {
            Some(target) => {
                let ring = keyboard_ring && tx.focus_visible();
                tx.focus(target.clone(), ring);
            }
            None => {
                if let Some(scope) = &first_control {
                    tx.focus_next_in(scope.clone(), false);
                }
            }
        }));
    if let (true, Some(scope)) = (has_target, scope) {
        helper = helper.on_focus_change_handler(BoolHandler::from_erased(move |_, on, tx| {
            if on {
                tx.focus_next_in(scope.clone(), false);
            }
        }));
    }
    helper
}

/// The place of a closed dialog. It stays, so that the panel can leave it and turn back halfway.
fn closed(place: El, id: String, owner: Option<String>) -> El {
    place.key(headless::dialog_layer_key(&id)).absolute(0.0, 0.0).data(ModalLayer { id, owner, scrim: false })
}

/// Lets a panel enter and leave on its own, though [`crate::root`] tells the layers to change at once.
fn moving(panel: El, from: Transition, enter: Anim, exit: Anim) -> El {
    panel.animated_changes().transition(from).transition_motion(enter, exit).transition_opacity_motion(enter, exit)
}

/// Whether the focus is on the page: the focused element comes before the dialog's layer in tree order.
fn focus_on_page(elements: &[ElementInfo], layer_key: &str) -> bool {
    let Some(focused) = elements.iter().position(|e| e.focused) else { return false };
    let Some(layer) = elements.iter().position(|e| e.key.as_deref() == Some(layer_key)) else { return false };
    focused < layer
}

/// Skips a close from a press that lands on the panel. The scrim sits under the panel, but a press on
/// plain panel content reaches it, so the close must check the press point.
fn not_on_panel(close: TxHandler, key: &str, lens: &headless::Lens<Ui>) -> TxHandler {
    let (lens, key) = (Rc::clone(lens), key.to_owned());
    TxHandler::from_erased(move |mut s, tx| {
        let on_panel = match (lens(s.reborrow()).panel_rect(&key), tx.press_point()) {
            (Some([x, y, w, h]), Some(p)) => (x..=x + w).contains(&p.window_x) && (y..=y + h).contains(&p.window_y),
            _ => false,
        };
        if !on_panel {
            close.call(s, tx);
        }
    })
}

/// Puts a panel over the window.
#[expect(clippy::too_many_arguments, reason = "one call with the panel and its motion")]
fn mount_with(
    mut dialog: headless::Dialog,
    panel: El,
    from: Transition,
    enter: Anim,
    exit: Anim,
    fade_scrim: bool,
    place: El,
    close: Option<TxHandler>,
    modality: Modality,
    pointer: bool,
    pan: Option<Rc<Cell<bool>>>,
    lens: Option<headless::Lens<Ui>>,
    id: String,
    owner: Option<String>,
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let fill = k.recessed.alpha(0.8);
    let non_modal = modality == Modality::NonModal;
    let trap = modality == Modality::TrapFocus;
    if non_modal {
        // The scrim takes the press and closes unless the touch was a pan, so the dialog's own outside press stays off.
        dialog = dialog.modal(false).click_outside(false);
    }
    if trap {
        // Tab stays in the dialog, but the page outside its layer stays live, so the wheel scrolls it.
        dialog = dialog.click_outside(false).modal_scope(headless::dialog_layer_key(&id));
    }
    let mut scrim = el()
        .fill(fill)
        .transition(Transition::opacity())
        .transition_motion(enter, exit)
        .transition_opacity_motion(enter, exit);
    if trap {
        scrim = scrim.wheel_passes_below();
        if let (true, Some(close)) = (pointer, close.clone()) {
            scrim = close_unless_moved(scrim, pan.clone(), close);
        }
    }
    let scrim = if fade_scrim {
        let curve = Curve::tween_proportional(0.15, EASE);
        recolor(scrim.animated_changes(), Property::Fill, fill, curve)
    } else {
        scrim
    };
    // Rune drops `fade_last` when a panel leaves while its opacity still enters. A sheet enters solid, so this ends at once.
    let solid = from.removal.opacity_window != (0.0, 1.0);
    let mut panel = moving(panel, from, enter, exit);
    if solid {
        panel = panel.transition_opacity_motion(Anim::INSTANT, exit);
    }
    let mut panel = watch_keys(panel);
    if let (true, true, Some(leave)) = (non_modal, pointer, close.clone()) {
        let layer_key = headless::dialog_layer_key(&id);
        panel = panel.chain_on_focus_within_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
            if inside {
                return;
            }
            let (leave, layer_key) = (leave.clone(), layer_key.clone());
            // A focus that lands in a popup of the dialog, or goes nowhere, does not close. Focus on the page does.
            tx.read_elements_erased(move |s, elements, tx| {
                if focus_on_page(elements, &layer_key) {
                    leave.call(s, tx);
                }
            });
        }));
    }
    if let Some(close) = close.clone() {
        let owner = owner.clone();
        dialog = dialog.on_close_handler(TxHandler::from_erased(move |s, tx| {
            // Without this, the focus comes back without its ring after a key.
            if let Some(owner) = owner.as_ref().filter(|_| tx.by_keys()) {
                tx.return_focus(owner.clone(), true);
            }
            close.call(s, tx);
        }));
    }
    if let Some(owner) = &owner {
        dialog = dialog.focus_return(owner.clone());
    }
    let start = layer.len();
    if non_modal {
        layer.push(non_modal_scrim(&id, close.filter(|_| pointer), pan, lens.as_ref(), k));
    }
    let place = if non_modal || trap { place.wheel_passes_below() } else { place };
    dialog.content(panel).scrim(scrim).layer_box(place).build(layer);
    let pushed: Vec<El> = layer.drain(start..).collect();
    let last = pushed.len();
    for (i, e) in pushed.into_iter().enumerate() {
        layer.push(e.data(ModalLayer { id: id.clone(), owner: owner.clone(), scrim: i + 1 < last }));
    }
}
