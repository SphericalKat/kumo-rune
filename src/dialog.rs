use std::rc::Rc;

use rune::{
    Anim, Curve, Drag, DragHandler, Edge, El, IconSource, IntoPressHandler, LayoutHandler, Phase, ScrollSpec,
    Transition, Tx, TxHandler, col, el, row,
};
use rune_headless as headless;

use crate::base::{
    DRAWER, EASE, EASE_OUT, ModalLayer, On, SHADOW_DIALOG, SHADOW_XS, Size, fade, glyph, ringed, say_pretty,
};
use crate::type_::{BASE, LG, MD, XL, weight};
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

/// A question or a form over the window.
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
    viewport: (f32, f32),
    trigger_key: Option<String>,
    ui: Option<&'a Ui>,
}

impl<'a> Dialog<'a> {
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
            viewport: (1024.0, 768.0),
            trigger_key: None,
            ui: None,
        }
    }

    /// The window's [`Ui`], so a closing dialog scales from its panel's centre.
    pub fn ui(mut self, ui: &'a Ui) -> Self {
        self.ui = Some(ui);
        self
    }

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

    /// The window size, for the responsive bounds.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
        self
    }

    /// The key of the control that opened this dialog.
    pub fn trigger_key(mut self, key: impl Into<String>) -> Self {
        self.trigger_key = Some(key.into());
        self
    }

    pub fn build(mut self, k: &Theme, layer: &mut Vec<El>) {
        if !self.open {
            if let Some(ui) = self.ui {
                ui.closing_shield(&self.key, layer);
            }
            return;
        }
        let on_close = self.close.take().map(|close| {
            if let Some(ui) = self.ui {
                let (lens, key) = (Rc::clone(&ui.lens), self.key.clone());
                TxHandler::from_erased(move |mut s, tx| {
                    lens(s.reborrow()).begin_close(&key, 0.15, tx);
                    close.call(s, tx);
                })
            } else {
                close
            }
        });
        let (w, h) = self.viewport;
        let desktop = w >= 640.0;
        let top = if desktop { 64.0 } else { 32.0 };
        let cap_h = (h - if desktop { 96.0 } else { 64.0 }).max(0.0);
        let width = self.max_width.map_or_else(|| self.size.width(), |m| m.min(self.size.width()));
        let max_w = width.min((w - 32.0).max(0.0));
        let has_icon = self.icon.is_some();
        let content = self.content.unwrap_or_else(|| {
            let title_style = if has_icon { weight(LG, 600.0) } else { weight(XL, 600.0) };
            let title = say_pretty(self.title.clone(), title_style, k.text_default).wrap().role("heading").level(2);
            let mut close = Button::icon_only(&icons::X, "Close");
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
            dialog = dialog.role("alertdialog").click_outside(false);
        }
        if let Some(text) = self.text {
            dialog = dialog.description(text);
        }
        let view = col().w_full().shrink().min_h(0.0).scroll(ScrollSpec::default()).child(content);
        let mut panel = ringed(
            col()
                .w_full()
                .max_w(max_w)
                .shrink()
                .min_h(0.0)
                .max_h(cap_h)
                .radius(12.0)
                .fill(k.base)
                .child(focus_anchor())
                .child(view),
            1.0,
            k.line,
            SHADOW_DIALOG,
        );
        let exact = (w - max_w) / 2.0;
        let delta = exact.round() - exact;
        panel = panel.offset(delta, 0.0);
        if let Some(lens) = self.ui.map(|ui| Rc::clone(&ui.lens)) {
            let key = self.key.clone();
            panel = panel.on_layout_handler(LayoutHandler::from_erased(move |mut s, rect: [f32; 4], _tx: &mut Tx| {
                lens(s.reborrow()).set_panel_rect(&key, rect);
            }));
        }
        let anchor = self.ui.and_then(|ui| ui.panel_rect(&self.key)).map_or([0.5, 0.5], |r| {
            [((r[0] + r[2] / 2.0) / w).clamp(0.0, 1.0), ((r[1] + r[3] / 2.0) / h).clamp(0.0, 1.0)]
        });
        let place = col().w_full().h_full().items_center().px(16.0).pt(top);
        let curve = Curve::tween(0.15, EASE);
        mount_with(
            dialog,
            panel,
            Transition::scale(0.9),
            curve,
            curve,
            place,
            on_close,
            self.key.clone(),
            self.trigger_key,
            RootExit::Scale(anchor),
            k,
            layer,
        );
    }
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

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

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

    pub fn on_menu_open<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.menu_toggle = Some(crate::base::on(f));
        self
    }
}

/// A dialog with a raised page inside a tinted frame.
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
    viewport: (f32, f32),
    trigger_key: Option<String>,
    still: bool,
}

impl<'a> LayerDialog<'a> {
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
            viewport: (1024.0, 768.0),
            trigger_key: None,
            still: false,
        }
    }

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

    pub fn size(mut self, size: LayerDialogSize) -> Self {
        self.size = size;
        self
    }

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

    /// Text of the automatic dismiss button. "Close", or "Cancel" in an alert.
    pub fn dismiss_label(mut self, label: impl Into<String>) -> Self {
        self.dismiss_label = Some(label.into());
        self
    }

    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    pub fn action(mut self, action: LayerDialogAction) -> Self {
        self.action = Some(action);
        self
    }

    /// The window size, for the responsive sheet and height cap.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
        self
    }

    /// The key of the control that opened this dialog.
    pub fn trigger_key(mut self, key: impl Into<String>) -> Self {
        self.trigger_key = Some(key.into());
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
        if !self.open {
            return;
        }
        let (w, h) = self.viewport;
        let desktop = w >= 640.0;
        let condensed = self.ui.condensed(&self.key);
        let close_label = self.close_label.take().unwrap_or_else(|| "Close".into());
        let dismiss_label =
            self.dismiss_label.take().unwrap_or_else(|| if self.alert { "Cancel".into() } else { "Close".into() });
        let ui_lens = Rc::clone(&self.ui.lens);
        let ui_key = self.key.clone();
        let close = self.close.take().map(|close| {
            let lens = Rc::clone(&ui_lens);
            let key = ui_key.clone();
            TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).clear_dialog(&key);
                close.call(s, tx);
            })
        });
        let drag_y = self.ui.sheet_drag(&self.key);

        let px = if desktop { 18.0 } else { 16.0 };
        let desc_el = self
            .description_el
            .take()
            .or_else(|| self.description.clone().map(|d| say_pretty(d, BASE, k.text_subtle).wrap()));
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
            let curve = Curve::tween(0.2, EASE_OUT);
            col()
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
        let viewport_key = format!("{}-viewport", self.key);
        let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
        let scroller = col()
            .key(viewport_key)
            .w_full()
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .on_scroll_offset_handler(move |mut s, pos, _tx| {
                let ui = lens(s.reborrow());
                ui.set_scroll_pos(&key, [pos.offset[1], pos.max[1], pos.viewport[1]]);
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
                }
            })
            .child(content);
        let mut body_view = col().w_full().shrink().min_h(0.0).child(scroller);
        if let Some([offset, max, viewport]) = self.ui.scroll_pos(&self.key)
            && max > 0.5
            && viewport > 12.0
        {
            let track = (viewport - 12.0).max(1.0);
            let thumb = (track * viewport / (viewport + max)).max(1.0).min(track);
            let y = (offset / max).clamp(0.0, 1.0) * (track - thumb);
            let bar = el().pin(None, Some(6.0), Some(2.0), Some(6.0)).w(8.0).inert().a11y_hidden().child(
                el().pin(Some(1.0), Some(y), None, None).w(6.0).h(thumb).radius(3.0).fill(k.contrast.alpha(0.1)),
            );
            body_view = body_view.child(bar);
        }
        let mut primary = col().w_full().grow(1.0).shrink().min_h(0.0).clip_rounded(8.0).child(head).child(body_view);
        let mut dismiss = Button::new(dismiss_label).disabled(self.dismiss_disabled);
        if let Some(close) = &close {
            dismiss = dismiss.on_press(close.clone());
        }
        let hover = fade(k.fill, 0.5);
        dismiss = if desktop { dismiss.ghost().with(move |e| e.hover_fill(hover)) } else { dismiss };
        let action_el = self.action.take().map(|a| build_action(a, self.ui, &self.key, k, layer));
        let mut card_actions = None;
        if let Some(primary_action) = action_el {
            let actions =
                row().w_full().items_center().justify_between().gap(8.0).child(dismiss.build(k)).child(primary_action);
            if desktop {
                card_actions = Some(actions.shrink().pt(7.0));
            } else {
                let footer =
                    actions.shrink().px(16.0).py(16.0).border_sides([1.0, 0.0, 0.0, 0.0], k.hairline).border_layout();
                primary = primary.child(footer);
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
            .child(focus_anchor());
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
            card = card.child(handle);
        }
        // The clip sits inside the ring, or it would cut the ring off.
        card = card.child(ringed(
            col().w_full().grow(1.0).shrink().min_h(0.0).radius(8.0).fill(k.base).child(primary),
            1.0,
            k.fill,
            &[],
        ));
        if let Some(actions) = card_actions {
            card = card.child(actions);
        }
        let exact = (w - max_w) / 2.0;
        let delta = if desktop { exact.round() - exact } else { 0.0 };
        card = card.offset(delta, drag_y);
        if !desktop
            && !self.alert
            && !self.dismiss_disabled
            && let Some(close_handler) = close.clone()
        {
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            let sheet_h = self.ui.panel_rect(&self.key).map_or(0.0, |r| r[3]);
            card = card.offset_motion(Anim::INSTANT).on_drag_handler(DragHandler::from_erased(
                move |mut s, d: &mut Drag, tx: &mut Tx| {
                    let ui = lens(s.reborrow());
                    let travel = (d.dy - 16.0).max(0.0);
                    match d.phase {
                        Phase::Down => ui.set_sheet_drag(&key, 0.0),
                        Phase::Move => ui.set_sheet_drag(&key, travel),
                        Phase::Up => {
                            let dismiss = travel > sheet_h * 0.5;
                            ui.set_sheet_drag(&key, 0.0);
                            if dismiss {
                                close_handler.call(s, tx);
                            }
                        }
                    }
                },
            ));
        }
        let mut dialog = headless::Dialog::new(self.key.clone()).label(self.title.clone()).open(true);
        if self.alert {
            dialog = dialog.role("alertdialog").click_outside(false);
        }
        if self.dismiss_disabled {
            dialog = dialog.close_disabled(true);
        }
        if let Some(desc) = self.description.clone() {
            dialog = dialog.description(desc);
        }
        let place = if desktop {
            let base = col().w_full().h_full().items_center().px(16.0);
            match self.align {
                LayerDialogAlign::Center => base.justify_center().py(24.0),
                LayerDialogAlign::Top => base.justify_start().pt(64.0).pb(24.0),
            }
        } else {
            col().w_full().h_full().items_center().justify_end()
        };
        let enter = if desktop { Curve::tween(0.2, DRAWER) } else { Curve::tween(0.45, DRAWER) };
        let exit = if desktop { Curve::tween(0.2, DRAWER) } else { Curve::tween(0.4, DRAWER) };
        let (enter, exit) =
            if self.still { (Curve::tween(0.0, DRAWER), Curve::tween(0.0, DRAWER)) } else { (enter, exit) };
        let from = if desktop {
            Transition::offset(0.0, 8.0).combined(Transition::opacity())
        } else {
            Transition::move_edge(Edge::Bottom).fade_last(0.001)
        };
        let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
        let card = card.on_layout_handler(LayoutHandler::from_erased(move |mut s, rect: [f32; 4], _tx: &mut Tx| {
            lens(s.reborrow()).set_panel_rect(&key, rect);
        }));
        let root_exit = if desktop {
            RootExit::Offset { dy: 8.0, opaque: false }
        } else {
            RootExit::Offset { dy: self.ui.panel_rect(&self.key).map_or(0.0, |r| r[3]), opaque: true }
        };
        mount_with(
            dialog,
            card.transition(from).transition_motion(enter, exit).transition_opacity_motion(enter, exit),
            from,
            enter,
            exit,
            place,
            close,
            self.key.clone(),
            self.trigger_key.clone(),
            root_exit,
            k,
            layer,
        );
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

fn focus_anchor() -> El {
    el().pin(Some(0.0), Some(0.0), None, None)
        .size(1.0, 1.0)
        .role("none")
        .focusable(true)
        .autofocus()
        .no_focus_ring()
        .a11y_hidden()
}

enum RootExit {
    Scale([f32; 2]),
    Offset { dy: f32, opaque: bool },
}

/// Puts a panel over the window.
#[expect(clippy::too_many_arguments, reason = "one call with the panel and its motion")]
fn mount_with(
    mut dialog: headless::Dialog,
    panel: El,
    from: Transition,
    enter: Curve,
    exit: Curve,
    place: El,
    close: Option<TxHandler>,
    id: String,
    owner: Option<String>,
    root_exit: RootExit,
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let scrim = el()
        .fill(k.recessed.alpha(0.8))
        .transition(Transition::opacity())
        .transition_motion(enter, exit)
        .transition_opacity_motion(enter, exit);
    if let Some(close) = close {
        dialog = dialog.on_close_handler(close);
    }
    if let Some(owner) = &owner {
        dialog = dialog.focus_return(owner.clone());
    }
    let start = layer.len();
    dialog
        .content(panel.transition(from).transition_motion(enter, exit).transition_opacity_motion(enter, exit))
        .scrim(scrim)
        .layer_box(place)
        .build(layer);
    let root_from = match root_exit {
        RootExit::Scale(anchor) => Transition::scale_anchor(0.9, rune::Vec2::new(anchor[0], anchor[1])),
        RootExit::Offset { dy, opaque: true } => Transition::offset(0.0, dy).fade_last(0.001),
        RootExit::Offset { dy, opaque: false } => Transition::offset(0.0, dy).combined(Transition::opacity()),
    };
    let root_transition = Transition::asymmetric(Transition::identity(), root_from);
    let pushed: Vec<El> = layer.drain(start..).collect();
    let last = pushed.len();
    for (i, e) in pushed.into_iter().enumerate() {
        let scrim = i + 1 < last;
        let e = e.data(ModalLayer { id: id.clone(), owner: owner.clone(), scrim });
        layer.push(if scrim {
            e
        } else {
            e.transition(root_transition).transition_motion(enter, exit).transition_opacity_motion(enter, exit)
        });
    }
}
