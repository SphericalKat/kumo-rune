use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Align, Anim, AnyPressHandler, BoolHandler, Curve, DragHandler, El, HasPopup, IconSource, IntoPressHandler, Key,
    KeyEvent, KeyHandler, Phase, PointerButton, PointerHandler, ScrollSpec, Side, StateAccess, TextStyle, Tx,
    TxHandler, col, el, live::Property, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement};

use crate::base::{EASE, FAST, On, fade, glyph, on, popup_motion, recolor, row_fill, say, watch_window};
use crate::popup::{BRIDGE_WAIT, Bridge, Step, inside, menu_surface, pass_focus_on};
use crate::type_::{BASE, XS, weight};

const ITEM: TextStyle = BASE;
/// How long the pointer stays on a submenu's trigger before the submenu opens.
const SUBMENU_DELAY: f64 = 0.1;
/// How long after a press opened the menu its release over an item chooses that item.
const DRAG_PATIENCE: f64 = 0.2;

use crate::ui::{MenuMemory, Ui};
use crate::{Button, Theme, icons};

/// A trigger for a [`Dropdown`]: a built button, or any element.
pub trait IntoTrigger {
    fn into_trigger(self, k: &Theme) -> El;
}

impl IntoTrigger for El {
    fn into_trigger(self, _: &Theme) -> El {
        self
    }
}

impl IntoTrigger for Button {
    fn into_trigger(self, k: &Theme) -> El {
        self.build(k)
    }
}

/// The items of a submenu.
pub struct Submenu {
    entries: Vec<Entry>,
    open: Option<bool>,
    default_open: bool,
    toggle: Option<On<bool>>,
    disabled: bool,
    close_parent_on_esc: bool,
    open_on_hover: bool,
    delay: f64,
    close_delay: f64,
}

impl Default for Submenu {
    fn default() -> Submenu {
        Submenu {
            entries: Vec::new(),
            open: None,
            default_open: false,
            toggle: None,
            disabled: false,
            close_parent_on_esc: false,
            open_on_hover: true,
            delay: SUBMENU_DELAY,
            close_delay: 0.0,
        }
    }
}

impl Submenu {
    /// An empty submenu. Hover opens it after 0.1 seconds and its items stay closed until chosen.
    pub fn new() -> Submenu {
        Submenu::default()
    }

    /// Opens or closes the submenu from your state. Without it, the submenu keeps its own open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Starts with the submenu open.
    pub fn default_open(mut self) -> Self {
        self.default_open = true;
        self
    }

    /// Runs when the submenu opens or closes: `.on_open_change(|s: &mut App, open| s.sub = open)`.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    /// Stops opening the submenu and choosing its items.
    /// Stops choosing the row. Off by default.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Closes the whole menu, not only the submenu, when Escape is pressed inside it.
    pub fn close_parent_on_esc(mut self, close: bool) -> Self {
        self.close_parent_on_esc = close;
        self
    }

    /// Opens the submenu when the pointer rests on its trigger. On by default.
    pub fn open_on_hover(mut self, on: bool) -> Self {
        self.open_on_hover = on;
        self
    }

    /// Seconds the pointer rests on the trigger before the submenu opens. Defaults to 0.1.
    pub fn delay(mut self, seconds: f64) -> Self {
        self.delay = seconds.max(0.0);
        self
    }

    /// Seconds the submenu stays open after the pointer leaves it. Defaults to 0.
    pub fn close_delay(mut self, seconds: f64) -> Self {
        self.close_delay = seconds.max(0.0);
        self
    }

    /// Adds a command row to the menu.
    pub fn item(mut self, item: DropdownItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// A group label.
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.entries.push(Entry::Label { text: text.into(), inset: false });
        self
    }

    /// Draws a divider between rows.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// Items that pick one of several values.
    pub fn radio_group(mut self, items: impl IntoIterator<Item = DropdownItem>) -> Self {
        self.entries.push(Entry::RadioGroup(items.into_iter().collect()));
        self
    }
}

enum Entry {
    Item(DropdownItem),
    Label { text: String, inset: bool },
    Separator,
    RadioGroup(Vec<DropdownItem>),
    Submenu { trigger: DropdownItem, content: Submenu },
}

/// Settings of one submenu shared by its trigger, rows and keyboard.
#[derive(Clone)]
struct SubCtl {
    open: Option<bool>,
    toggle: Option<On<bool>>,
    close_parent_on_esc: bool,
    open_on_hover: bool,
    delay: f64,
    close_delay: f64,
}

/// One command of a [`Dropdown`].
pub struct DropdownItem {
    label: String,
    leading: Option<El>,
    icon: Option<IconSource>,
    href: Option<String>,
    shortcut: Option<String>,
    selected: bool,
    check: Option<bool>,
    radio: bool,
    danger: bool,
    disabled: bool,
    inset: bool,
    close_on_click: Option<bool>,
    toggle: Option<On<bool>>,
    press: Option<TxHandler>,
}

impl DropdownItem {
    /// A plain command row that closes the menu when chosen.
    pub fn new(label: impl Into<String>) -> DropdownItem {
        DropdownItem {
            label: label.into(),
            leading: None,
            icon: None,
            href: None,
            shortcut: None,
            selected: false,
            check: None,
            radio: false,
            danger: false,
            disabled: false,
            inset: false,
            close_on_click: None,
            toggle: None,
            press: None,
        }
    }

    /// A 16 point icon at the start of the row.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Any element at the start of the row.
    pub fn leading(mut self, e: El) -> Self {
        self.leading = Some(e);
        self
    }

    /// Makes the item a link to `url`.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.href = Some(url.into());
        self
    }

    /// A hint at the end of the row, such as `\u{2318}C`.
    pub fn shortcut(mut self, text: impl Into<String>) -> Self {
        self.shortcut = Some(text.into());
        self
    }

    /// Shows a tick after the label.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Makes the item a checkbox that shows its tick on the left.
    pub fn checkbox(mut self, checked: bool) -> Self {
        self.check = Some(checked);
        self
    }

    /// Makes the item one of a radio group, with a tick at the end when chosen.
    pub fn radio(mut self, selected: bool) -> Self {
        self.radio = true;
        self.selected = selected;
        self
    }

    /// Shows the row in the danger colour. Off by default.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Stops choosing the row. Off by default.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Lines the label up with items that have an icon.
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    /// Closes the menu when someone chooses this item. Plain items close by default; links, checkboxes and radios stay open.
    pub fn close_on_click(mut self, close: bool) -> Self {
        self.close_on_click = Some(close);
        self
    }

    /// Runs with the new value of a checkbox item.
    pub fn on_checked_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    /// Runs after the menu closes.
    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }
}

type Close = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;
type Highlight = Rc<dyn Fn(StateAccess<'_>, Option<&str>)>;

/// A menu of commands under a trigger.
pub struct Dropdown<'a> {
    ui: &'a Ui,
    key: String,
    open: bool,
    side: Side,
    align: Align,
    side_offset: f32,
    align_offset: f32,
    width: Option<f32>,
    match_width: bool,
    entries: Vec<Entry>,
    label: String,
    toggle: Option<On<bool>>,
    highlight_on_hover: bool,
    highlight: Option<Highlight>,
    open_on_hover: bool,
    delay: f64,
    close_delay: f64,
}

impl<'a> Dropdown<'a> {
    /// Screen readers read `label` as the menu's name. `key` must be unique in the window.
    pub fn new(ui: &'a Ui, key: impl Into<String>, label: impl Into<String>, open: bool) -> Dropdown<'a> {
        Dropdown {
            ui,
            key: key.into(),
            open,
            side: Side::Bottom,
            align: Align::End,
            side_offset: 8.0,
            align_offset: 0.0,
            width: None,
            match_width: false,
            entries: Vec::new(),
            label: label.into(),
            toggle: None,
            highlight_on_hover: true,
            highlight: None,
            open_on_hover: false,
            delay: SUBMENU_DELAY,
            close_delay: 0.0,
        }
    }

    /// Preferred side and alignment of the popup. Defaults to `BottomEnd`.
    pub fn placement(mut self, placement: Placement) -> Self {
        let (side, align) = placement.split();
        self.side = side;
        self.align = align;
        self
    }

    /// Preferred side of the trigger. Defaults to `Side::Bottom`.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Lines the popup up with the trigger's start, centre or end.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The space between the trigger and the popup.
    pub fn side_offset(mut self, points: f32) -> Self {
        self.side_offset = points;
        self
    }

    /// Shifts the popup along the trigger's edge.
    pub fn align_offset(mut self, points: f32) -> Self {
        self.align_offset = points;
        self
    }

    /// A fixed width for the menu in points. The repository list uses 208 for Kumo's `w-52`.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// Makes the popup as wide as its trigger.
    pub fn match_trigger_width(mut self) -> Self {
        self.match_width = true;
        self
    }

    /// Opens the menu when the pointer rests on its trigger. Off by default.
    pub fn open_on_hover(mut self, on: bool) -> Self {
        self.open_on_hover = on;
        self
    }

    /// Seconds the pointer rests on the trigger before a hover menu opens. Defaults to 0.1.
    pub fn delay(mut self, seconds: f64) -> Self {
        self.delay = seconds.max(0.0);
        self
    }

    /// Seconds a hover menu stays open after the pointer leaves it. Defaults to 0.
    pub fn close_delay(mut self, seconds: f64) -> Self {
        self.close_delay = seconds.max(0.0);
        self
    }

    /// Adds a command row to the menu.
    pub fn item(mut self, item: DropdownItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// A group label.
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.entries.push(Entry::Label { text: text.into(), inset: false });
        self
    }

    /// A group label lined up with items that have an icon.
    pub fn inset_label(mut self, text: impl Into<String>) -> Self {
        self.entries.push(Entry::Label { text: text.into(), inset: true });
        self
    }

    /// Draws a divider between rows.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// Items that pick one of several values.
    pub fn radio_group(mut self, items: impl IntoIterator<Item = DropdownItem>) -> Self {
        self.entries.push(Entry::RadioGroup(items.into_iter().collect()));
        self
    }

    /// A row that opens a submenu beside or below it.
    pub fn submenu(mut self, trigger: DropdownItem, content: Submenu) -> Self {
        self.entries.push(Entry::Submenu { trigger, content });
        self
    }

    /// Opens and closes the menu: `.on_open_change(|s: &mut App, open| s.menu = open)`.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub(crate) fn on_open_handler(mut self, toggle: crate::base::On<bool>) -> Self {
        self.toggle = Some(toggle);
        self
    }

    /// Highlights rows under the pointer. On by default.
    pub fn highlight_item_on_hover(mut self, on: bool) -> Self {
        self.highlight_on_hover = on;
        self
    }

    /// Runs with the label of the highlighted row, or `None` when no row is highlighted.
    pub fn on_item_highlighted<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.highlight = Some(Rc::new(move |s: StateAccess<'_>, item| f(s.downcast::<S>(), item)));
        self
    }

    /// Draws the trigger; an open menu goes into `layer`.
    pub fn build(self, trigger: impl IntoTrigger, k: &Theme, layer: &mut Vec<El>) -> El {
        let key = self.key.clone();
        let content_key = headless::content_key(&key);
        let anchor_key = headless::trigger_key(&key);
        let lens = Rc::clone(&self.ui.lens);
        let memory = self.ui.menus.get(&key).cloned().unwrap_or_default();
        let visible = self.ui.is_visible(&key);
        let highlight = self.highlight.clone();
        let highlight_on_hover = self.highlight_on_hover;
        let open_on_hover = self.open_on_hover;
        let hover_delay = self.delay;
        let close_delay = self.close_delay;
        let subs = Rc::new(sub_controls(&self.entries));

        // Measures the window so the popup's landing point and origin are known before it opens.
        let bounds_key = format!("{key}-bounds");
        let (bl, bk, bb) = (Rc::clone(&lens), key.clone(), bounds_key.clone());
        layer.push(el().key(bounds_key).absolute(0.0, 0.0).w_full().h_full().inert().a11y_hidden().on_layout_any(
            move |_, tx| {
                let (lens, key, bounds) = (Rc::clone(&bl), bk.clone(), bb.clone());
                tx.read_layout_erased(bounds, move |s, rect, _| {
                    if let Some(r) = rect {
                        (lens)(s).menus.entry(key.clone()).or_default().window = Some((r[2], r[3]));
                    }
                });
            },
        ));

        let mut trig = trigger.into_trigger(k).focusable(true).press_on_down().press_on_return();
        let visibility = {
            let (lens, key) = (Rc::clone(&lens), key.clone());
            BoolHandler::from_erased(move |s, on, tx| {
                lens(s).set_visible(&key, on);
                tx.instant();
                tx.request_poll();
            })
        };
        trig = pass_focus_on(trig.on_visible_handler(visibility), self.ui);
        let (tl, tk, ta) = (Rc::clone(&lens), key.clone(), anchor_key.clone());
        trig = trig.on_layout_any(move |_, tx| {
            let (lens, key, anchor) = (Rc::clone(&tl), tk.clone(), ta.clone());
            tx.read_layout_erased(anchor, move |s, rect, _| {
                if let Some(r) = rect {
                    (lens)(s).menus.entry(key.clone()).or_default().trigger_rect = Some(r);
                }
            });
        });

        let first_id = first_id(&self.entries);
        let last_id = interactive_count(&self.entries).checked_sub(1).map(|at| at.to_string());
        let default_sub = default_sub_id(&self.entries);
        let all_subs = sub_ids(&self.entries);
        let hover_open = self.ui.popups.pop_hover_open(&key);
        let app_open = self.open && visible;
        let open = (self.open || hover_open) && visible;
        let height_est = estimate_height(&self.entries);
        let room = memory
            .trigger_rect
            .zip(memory.window)
            .map(|([_, y, _, h], (_, wh))| (y - self.side_offset - 5.0).max(wh - y - h - self.side_offset - 5.0));
        let margin = if room.is_some_and(|room| height_est > room) { 4.5 } else { 5.0 };
        let w_est = memory.popup_rect.map(|r| r[2]).unwrap_or(144.0);
        let h_est = memory.popup_rect.map(|r| r[3]).unwrap_or(height_est);
        let placement = Placement::from_parts(self.side, self.align);
        let resolved = memory.trigger_rect.zip(memory.window).map(|(a, win)| {
            FloatingPlacement::new(placement).gap(self.side_offset).margin(margin).compute(
                edges(a),
                (w_est, h_est),
                win,
            )
        });
        let side = resolved.map_or(self.side, |r| r.side);
        let align = resolved.map_or(self.align, |r| r.align);
        let toggle = self.toggle.clone();
        let close = closer(toggle.as_ref(), &lens, &key, &anchor_key, false, highlight.clone());
        let escape_close = closer(toggle.as_ref(), &lens, &key, &anchor_key, true, highlight.clone());
        if let Some(toggle) = toggle.clone() {
            let (lens_p, key_p, toggle_p) = (Rc::clone(&lens), key.clone(), toggle.clone());
            let content = content_key.clone();
            let first = first_id.as_ref().map(|id| format!("{content_key}-item-{id}"));
            let (default_p, subs_p) = (default_sub.clone(), all_subs.clone());
            let pressed_open = app_open;
            trig = trig.on_press(TxHandler::from_erased(move |mut s, tx| {
                let by_keys = tx.by_keys() || tx.focus_visible();
                let (hovered, stick) = {
                    let ui = (lens_p)(s.reborrow());
                    let h = ui.popups.pop_hover_open(&key_p);
                    let mode = ui.flag(&hover_mode_flag(&key_p));
                    let opened = ui.menus.get(&key_p).map_or(0.0, |m| m.opened_at);
                    let stick = h && mode && tx.clock() - opened < 0.5;
                    ui.popups.pop_hover_clear(&key_p);
                    ui.set_flag(&hover_mode_flag(&key_p), false);
                    ui.set_flag(&hover_report_flag(&key_p), false);
                    ui.set_flag(&hover_close_flag(&key_p), false);
                    if let Some(m) = ui.menus.get_mut(&key_p) {
                        if m.bridge.is_some() && m.sub.is_none() {
                            m.bridge = None;
                        }
                        m.leaving = false;
                    }
                    (h, stick)
                };
                if stick {
                    toggle_p(true).call(s, tx);
                    return;
                }
                let was_open = pressed_open || hovered;
                {
                    let m = (lens_p)(s.reborrow()).menus.entry(key_p.clone()).or_default();
                    m.reset();
                    m.by_keys = by_keys;
                    m.ring = by_keys;
                    m.opened_at = tx.clock();
                }
                for id in &subs_p {
                    (lens_p)(s.reborrow()).set_flag(&sub_report_flag(&key_p, id), false);
                    (lens_p)(s.reborrow()).set_flag(&sub_natural_flag(&key_p, id), false);
                }
                if !was_open && let Some(id) = &default_p {
                    (lens_p)(s.reborrow()).menus.entry(key_p.clone()).or_default().open_sub(id, false);
                    (lens_p)(s.reborrow()).set_flag(&sub_report_flag(&key_p, id), true);
                }
                if tx.by_keys() {
                    tx.instant();
                }
                if !was_open {
                    let target = if let Some(id) = &default_p {
                        format!("{content}-item-{id}")
                    } else {
                        first.clone().filter(|_| by_keys).unwrap_or_else(|| content.clone())
                    };
                    tx.focus_when_shown(target, by_keys);
                }
                toggle_p(!was_open).call(s, tx);
            }));

            let (lens_k, key_k, prefix) = (Rc::clone(&lens), key.clone(), content_key.clone());
            let (first, last, toggle_k) = (first_id.clone(), last_id.clone(), toggle.clone());
            let (default_k, subs_k) = (default_sub.clone(), all_subs.clone());
            let esc_k = escape_close.clone();
            trig = trig.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                if open {
                    if matches!(ev.key, Key::Escape)
                        && let Some(esc) = &esc_k
                    {
                        esc(s, tx);
                        return true;
                    }
                    return false;
                }
                let up = match &ev.key {
                    Key::Down => false,
                    Key::Up => true,
                    _ => return false,
                };
                let target = if let Some(id) = &default_k {
                    Some(id.clone())
                } else if up {
                    last.clone()
                } else {
                    first.clone()
                };
                {
                    let ui = (lens_k)(s.reborrow());
                    ui.popups.pop_hover_clear(&key_k);
                    ui.set_flag(&hover_mode_flag(&key_k), false);
                    ui.set_flag(&hover_report_flag(&key_k), false);
                    ui.set_flag(&hover_close_flag(&key_k), false);
                    let m = ui.menus.entry(key_k.clone()).or_default();
                    m.reset();
                    m.by_keys = true;
                    m.ring = true;
                    m.from_up = up;
                }
                for id in &subs_k {
                    (lens_k)(s.reborrow()).set_flag(&sub_report_flag(&key_k, id), false);
                    (lens_k)(s.reborrow()).set_flag(&sub_natural_flag(&key_k, id), false);
                }
                if let Some(id) = &default_k {
                    (lens_k)(s.reborrow()).menus.entry(key_k.clone()).or_default().open_sub(id, false);
                    (lens_k)(s.reborrow()).set_flag(&sub_report_flag(&key_k, id), true);
                }
                tx.instant();
                toggle_k(true).call(s.reborrow(), tx);
                if let Some(id) = target {
                    tx.focus_when_shown(format!("{prefix}-item-{id}"), true);
                }
                true
            }));
        }

        if open_on_hover {
            let (pl, pk, pressed_open_key) = (Rc::clone(&lens), key.clone(), open);
            trig = trig.on_pointer_move_local_handler(PointerHandler::from_erased(move |mut s, p, tx: &mut Tx| {
                let at = [p.window_x, p.window_y];
                let (moved, already) = {
                    let ui = (pl)(s.reborrow());
                    ui.set_flag(&hover_close_flag(&pk), false);
                    let already = ui.popups.pop_hover_open(&pk);
                    let m = ui.menus.entry(pk.clone()).or_default();
                    let old = m.pointer;
                    let d2 = (at[0] - old[0]).powi(2) + (at[1] - old[1]).powi(2);
                    m.pointer = at;
                    if m.bridge.is_some() && m.sub.is_none() {
                        m.bridge = None;
                    }
                    m.leaving = false;
                    (d2 >= 2.0, already)
                };
                if moved && !pressed_open_key && !already {
                    (pl)(s.reborrow()).popups.pop_hover_enter(&pk, hover_delay, tx);
                }
                tx.live_only();
            }));
            let (hl, hk, hclose) = (Rc::clone(&lens), key.clone(), close.clone());
            trig = trig.on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
                if on {
                    {
                        let ui = (hl)(s.reborrow());
                        ui.set_flag(&hover_close_flag(&hk), false);
                        if let Some(m) = ui.menus.get_mut(&hk) {
                            if m.bridge.is_some() && m.sub.is_none() {
                                m.bridge = None;
                            }
                            m.leaving = false;
                        }
                    }
                    tx.live_only();
                } else {
                    let mut close_now = false;
                    {
                        let ui = (hl)(s.reborrow());
                        let open_internal = ui.popups.pop_hover_open(&hk);
                        if !open_internal {
                            ui.popups.pop_hover_leave(&hk, 0.0, tx);
                            if let Some(m) = ui.menus.get_mut(&hk)
                                && m.bridge.is_some()
                                && m.sub.is_none()
                            {
                                m.bridge = None;
                            }
                        } else {
                            let mode = ui.flag(&hover_mode_flag(&hk)) || open_internal;
                            let has_sub = ui.menus.get(&hk).is_some_and(|m| m.sub.is_some());
                            if mode && !has_sub {
                                let (from, rects) = {
                                    let m = ui.menus.get(&hk).unwrap();
                                    (m.pointer, m.trigger_rect.zip(m.popup_rect))
                                };
                                let mut bridge = Bridge::new(from);
                                let step = rects.map_or(Step::Close, |(a, panel)| {
                                    bridge.step(from, true, tx.clock(), side, a, panel)
                                });
                                ui.set_flag(&hover_close_flag(&hk), false);
                                match step {
                                    Step::Stay => {
                                        if let Some(m) = ui.menus.get_mut(&hk) {
                                            m.bridge = Some(bridge);
                                        }
                                    }
                                    Step::Wait => {
                                        if let Some(m) = ui.menus.get_mut(&hk) {
                                            m.bridge = Some(bridge);
                                        }
                                        ui.after_flag(&hover_close_flag(&hk), true, BRIDGE_WAIT + close_delay, tx);
                                    }
                                    Step::Close => {
                                        if let Some(m) = ui.menus.get_mut(&hk) {
                                            m.bridge = None;
                                        }
                                        if close_delay <= 0.0 {
                                            close_now = true;
                                        } else {
                                            ui.after_flag(&hover_close_flag(&hk), true, close_delay, tx);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if close_now {
                        if let Some(c) = &hclose {
                            c(s, tx);
                        } else {
                            let ui = (hl)(s.reborrow());
                            ui.popups.pop_hover_clear(&hk);
                            ui.set_flag(&hover_close_flag(&hk), false);
                            ui.menus.entry(hk.clone()).or_default().reset();
                        }
                    } else {
                        tx.live_only();
                    }
                }
            }));
        }

        let mut pop = headless::Popover::new(key.clone())
            .open(open)
            .role("menu")
            .label(self.label)
            .has_popup(Some(HasPopup::Menu))
            .modal(false)
            .floating(
                FloatingPlacement::new(Placement::from_parts(self.side, self.align))
                    .gap(self.side_offset)
                    .margin(margin),
            );
        if open {
            let default_target = if memory.by_keys && memory.active.is_none() {
                if memory.from_up { last_id.clone() } else { first_id.clone() }
            } else {
                None
            };
            let ctx = Ctx {
                lens: &lens,
                ui: self.ui,
                top_key: &key,
                memory: &memory,
                close: close.as_ref(),
                escape_close: escape_close.as_ref(),
                k,
                in_sub: false,
                default_target: default_target.as_deref(),
                highlight_on_hover,
                highlight: highlight.clone(),
                side,
                close_delay,
                subs: Rc::clone(&subs),
            };
            let iconed = has_icons(&self.entries);
            let count = interactive_count(&self.entries);
            let mut rows = Vec::new();
            let mut sub_layers = Vec::new();
            let mut wires = Wires::default();
            build_rows(self.entries, &content_key, &ctx, iconed, count, &mut rows, &mut sub_layers, &mut wires);

            let view = col()
                .w_full()
                .shrink()
                .min_h(0.0)
                .radius(8.0)
                .scroll(ScrollSpec::default())
                .child(col().w_full().padding(6.0).children(rows));
            let mut surface = menu_surface(k.control, k)
                .focus_group()
                .focus_group_wrap(true)
                .focusable(true)
                .tab_index(-1)
                .no_focus_ring()
                .child(view);
            if let Some(width) = self.width {
                surface = surface.w(width);
            }
            if self.match_width {
                let w = memory.trigger_rect.map(|r| r[2]).unwrap_or(0.0);
                if w > 0.0 {
                    surface = surface.w(w).min_w(144.0);
                }
            }
            let Wires { sub_triggers, presses: items } = wires;
            let keys = Keys {
                lens: Rc::clone(&lens),
                key: key.clone(),
                trigger: anchor_key.clone(),
                sub_triggers,
                escape_close,
                close: close.clone(),
            };
            surface = surface.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                keys.top_key(s.reborrow(), ev, tx)
            }));
            if let Some(close) = &close {
                surface = close_outside(surface, &lens, &key, close);
            }
            let (sl, sk, sc) = (Rc::clone(&lens), key.clone(), content_key.clone());
            surface = surface.on_layout_any(move |_, tx| {
                let (lens, key, content) = (Rc::clone(&sl), sk.clone(), sc.clone());
                tx.read_layout_erased(content, move |s, rect, _| {
                    if let Some(r) = rect {
                        (lens)(s).menus.entry(key.clone()).or_default().popup_rect = Some(r);
                    }
                });
            });

            let (ox, oy) = origin(side, align, self.side_offset, w_est, h_est);
            surface = popup_motion(surface.origin(ox, oy), 0.95);
            let (dx, dy) = cross_offset(side, align, self.align_offset);
            let surface = if dx != 0.0 || dy != 0.0 { surface.offset(dx, dy) } else { surface };
            let (ph_lens, ph_key, ph_close) = (Rc::clone(&lens), key.clone(), close.clone());
            let surface = surface
                .on_pointer_move_local_handler(pointer_tracker(
                    &lens,
                    &key,
                    close.clone(),
                    side,
                    close_delay,
                    Rc::clone(&subs),
                ))
                .on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx: &mut Tx| {
                    if on {
                        {
                            let ui = (ph_lens)(s.reborrow());
                            ui.set_flag(&hover_close_flag(&ph_key), false);
                            if let Some(m) = ui.menus.get_mut(&ph_key) {
                                if m.bridge.is_some() && m.sub.is_none() {
                                    m.bridge = None;
                                }
                                m.leaving = false;
                            }
                        }
                        tx.live_only();
                    } else {
                        let mut close_now = false;
                        {
                            let ui = (ph_lens)(s.reborrow());
                            let mode = ui.flag(&hover_mode_flag(&ph_key)) || ui.popups.pop_hover_open(&ph_key);
                            let sub_open = ui.menus.get(&ph_key).is_some_and(|m| m.sub.is_some());
                            if mode && !sub_open && !tx.is_hovered(&anchor_key) {
                                if close_delay <= 0.0 {
                                    close_now = true;
                                } else {
                                    ui.set_flag(&hover_close_flag(&ph_key), false);
                                    ui.after_flag(&hover_close_flag(&ph_key), true, close_delay, tx);
                                    tx.live_only();
                                }
                            }
                        }
                        if close_now {
                            if let Some(c) = &ph_close {
                                c(s, tx);
                            } else {
                                let ui = (ph_lens)(s.reborrow());
                                ui.popups.pop_hover_clear(&ph_key);
                                ui.set_flag(&hover_close_flag(&ph_key), false);
                                ui.menus.entry(ph_key.clone()).or_default().reset();
                            }
                        }
                    }
                }));
            let shields: Vec<El> = shield(memory.trigger_rect, memory.window)
                .into_iter()
                .map(|e| {
                    e.on_pointer_move_local_handler(pointer_tracker(
                        &lens,
                        &key,
                        close.clone(),
                        side,
                        close_delay,
                        Rc::clone(&subs),
                    ))
                })
                .collect();
            layer.extend(shields);
            if hover_open && !self.ui.flag(&hover_report_flag(&key)) {
                let (hl, hk, h_report, h_mode, h_close_flag, h_toggle, h_content) = (
                    Rc::clone(&lens),
                    key.clone(),
                    hover_report_flag(&key),
                    hover_mode_flag(&key),
                    hover_close_flag(&key),
                    toggle.clone(),
                    content_key.clone(),
                );
                layer.push(
                    el().key(format!("{key}-hover-open"))
                        .absolute(0.0, 0.0)
                        .size(0.0, 0.0)
                        .inert()
                        .a11y_hidden()
                        .on_mount_handler(TxHandler::from_erased(move |mut s, tx| {
                            (hl)(s.reborrow()).set_flag(&h_report, true);
                            (hl)(s.reborrow()).set_flag(&h_mode, true);
                            (hl)(s.reborrow()).set_flag(&h_close_flag, false);
                            (hl)(s.reborrow()).menus.entry(hk.clone()).or_default().opened_at = tx.clock();
                            if let Some(t) = &h_toggle {
                                t(true).call(s.reborrow(), tx);
                            }
                            tx.focus_when_shown(h_content.clone(), false);
                        })),
                );
            }
            if self.ui.flag(&hover_close_flag(&key)) {
                let (hl, hk, h_flag, h_mode, h_report, h_close) = (
                    Rc::clone(&lens),
                    key.clone(),
                    hover_close_flag(&key),
                    hover_mode_flag(&key),
                    hover_report_flag(&key),
                    close.clone(),
                );
                layer.push(
                    el().key(format!("{key}-hover-close"))
                        .absolute(0.0, 0.0)
                        .size(0.0, 0.0)
                        .inert()
                        .a11y_hidden()
                        .on_mount_handler(TxHandler::from_erased(move |mut s, tx| {
                            (hl)(s.reborrow()).set_flag(&h_flag, false);
                            if let Some(c) = &h_close {
                                c(s, tx);
                            } else {
                                let ui = (hl)(s.reborrow());
                                ui.popups.pop_hover_clear(&hk);
                                ui.set_flag(&h_mode, false);
                                ui.set_flag(&h_report, false);
                                ui.menus.entry(hk.clone()).or_default().reset();
                            }
                        })),
                );
            }
            pop = pop.content(surface);
            if let Some(close) = &close {
                trig = drag_from_trigger(trig, &lens, &key, items, close);
            }
            let anchor = pop.trigger(trig).build(layer);
            if memory.sub.is_some() && memory.sub_hovered {
                let sub_shields: Vec<El> = shield(memory.sub_rect(), memory.window)
                    .into_iter()
                    .map(|e| {
                        e.on_pointer_move_local_handler(pointer_tracker(
                            &lens,
                            &key,
                            close.clone(),
                            side,
                            close_delay,
                            Rc::clone(&subs),
                        ))
                    })
                    .collect();
                layer.extend(sub_shields);
            }
            layer.append(&mut sub_layers);
            return anchor;
        }
        if let Some(close) = &close {
            trig = drag_from_trigger(trig, &lens, &key, Vec::new(), close);
        }
        pop.trigger(trig).build(layer)
    }
}

struct Keys {
    lens: Lens<Ui>,
    key: String,
    trigger: String,
    sub_triggers: Vec<(String, String, Option<String>, SubCtl)>,
    escape_close: Option<Close>,
    close: Option<Close>,
}

/// What the rows of a menu and its submenus hand to the menu itself.
#[derive(Default)]
struct Wires {
    /// Each submenu trigger's element, its id, the first item of its submenu and its settings.
    sub_triggers: Vec<(String, String, Option<String>, SubCtl)>,
    /// What each item does, by its element's key.
    presses: Vec<(String, TxHandler)>,
}

impl Keys {
    fn top_key(&self, mut s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
        m.ring = true;
        let memory = m.clone();
        match &ev.key {
            Key::PageUp | Key::PageDown => true,
            Key::Tab => tab_out(&self.lens, &self.trigger, self.close.as_ref(), s, ev, tx),
            Key::Right => {
                let Some(focused) = tx.focused().map(str::to_owned) else { return false };
                let Some((_, id, first, ctl)) =
                    self.sub_triggers.iter().find(|(k, _, _, _)| *k == focused || focused.ends_with(&format!("/{k}")))
                else {
                    return false;
                };
                let was_open = ctl.open.unwrap_or(memory.sub.as_deref() == Some(id.as_str()));
                {
                    let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
                    m.sub = Some(id.clone());
                    m.active = Some(id.clone());
                    m.by_keys = false;
                    m.sub_hovered = false;
                }
                if !was_open {
                    (self.lens)(s.reborrow()).set_flag(&sub_report_flag(&self.key, id), true);
                    (self.lens)(s.reborrow()).set_flag(&sub_natural_flag(&self.key, id), true);
                    if let Some(t) = &ctl.toggle {
                        t(true).call(s.reborrow(), tx);
                    }
                }
                tx.instant();
                if let Some(first) = first {
                    tx.focus_when_shown(first.clone(), true);
                }
                true
            }
            Key::Left => {
                let Some(sub) = memory.sub.clone() else { return false };
                let found = self
                    .sub_triggers
                    .iter()
                    .find(|(_, id, _, _)| *id == sub)
                    .map(|(k, _, _, c)| (k.clone(), c.clone()));
                let was_open = found.as_ref().is_some_and(|(_, c)| c.open.unwrap_or(true));
                {
                    let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
                    m.sub = None;
                    m.active = Some(sub.clone());
                }
                if let Some((trigger_key, ctl)) = found {
                    if was_open {
                        (self.lens)(s.reborrow()).set_flag(&sub_report_flag(&self.key, &sub), false);
                        if let Some(t) = &ctl.toggle {
                            t(false).call(s.reborrow(), tx);
                        }
                    }
                    tx.instant();
                    tx.focus(trigger_key, true);
                }
                true
            }
            Key::Escape if memory.sub.is_some() => {
                let sub = memory.sub.clone().unwrap_or_default();
                let found = self
                    .sub_triggers
                    .iter()
                    .find(|(_, id, _, _)| *id == sub)
                    .map(|(k, _, _, c)| (k.clone(), c.clone()));
                if found.as_ref().is_some_and(|(_, c)| c.close_parent_on_esc)
                    && let Some(close) = &self.escape_close
                {
                    close(s, tx);
                    return true;
                }
                let was_open = found.as_ref().is_some_and(|(_, c)| c.open.unwrap_or(true));
                {
                    let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
                    m.sub = None;
                    m.active = Some(sub.clone());
                }
                if let Some((trigger_key, ctl)) = found {
                    if was_open {
                        (self.lens)(s.reborrow()).set_flag(&sub_report_flag(&self.key, &sub), false);
                        if let Some(t) = &ctl.toggle {
                            t(false).call(s.reborrow(), tx);
                        }
                    }
                    tx.instant();
                    tx.focus(trigger_key, true);
                }
                true
            }
            Key::Escape => {
                if let Some(close) = &self.escape_close {
                    close(s, tx);
                    return true;
                }
                false
            }
            _ => false,
        }
    }
}

/// Tab closes the whole menu and goes on from the trigger. Shift+Tab stops at the trigger.
fn tab_out(
    lens: &Lens<Ui>,
    trigger: &str,
    close: Option<&Close>,
    mut s: StateAccess<'_>,
    ev: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    let Some(close) = close else { return false };
    close(s.reborrow(), tx);
    lens(s).popups.leaving = !ev.mods.shift;
    tx.focus(trigger.to_owned(), true);
    true
}

#[allow(clippy::too_many_arguments)]
fn drive_pointer(
    lens: &Lens<Ui>,
    key: &str,
    at: [f32; 2],
    close: Option<Close>,
    side: Side,
    close_delay: f64,
    subs: Rc<HashMap<String, SubCtl>>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) -> bool {
    let mut sub_closed = false;
    let mut touched = false;
    let mut root_close: Option<f64> = None;
    let close_flag = hover_close_flag(key);
    {
        let ui = lens(s.reborrow());
        let root_mode = ui.flag(&hover_mode_flag(key)) || ui.popups.pop_hover_open(key);
        let m = ui.menus.entry(key.to_owned()).or_default();
        m.pointer = at;
        if m.bridge.is_some() {
            if let Some(id) = m.sub.clone() {
                if m.sub_panel.is_some_and(|(r, _)| inside(at, r)) {
                    m.bridge = None;
                    touched = true;
                    if m.sub_due.as_ref().is_some_and(|(s, _)| s.is_empty()) {
                        m.sub_due = None;
                    }
                } else {
                    let cd = subs.get(&id).map_or(0.0, |c| c.close_delay);
                    m.leaving = false;
                    touched = true;
                    if m.travel(false, tx, cd) {
                        sub_closed = true;
                    }
                }
            } else if root_mode {
                let leaving = std::mem::take(&mut m.leaving);
                touched = true;
                if let (Some(a), Some(panel)) = (m.trigger_rect, m.popup_rect) {
                    if let Some(bridge) = &mut m.bridge {
                        match bridge.step(at, leaving, tx.clock(), side, a, panel) {
                            Step::Stay => root_close = Some(-1.0),
                            Step::Wait => root_close = Some(BRIDGE_WAIT + close_delay),
                            Step::Close => {
                                m.bridge = None;
                                root_close = Some(close_delay);
                            }
                        }
                    }
                } else {
                    m.bridge = None;
                    root_close = Some(close_delay);
                }
            } else {
                m.bridge = None;
            }
        } else if root_mode && m.sub.is_none() {
            let inside_menu =
                m.popup_rect.is_some_and(|r| inside(at, r)) || m.trigger_rect.is_some_and(|r| inside(at, r));
            if !inside_menu {
                touched = true;
                root_close = Some(close_delay);
            }
        }
    }
    let mut changed = sub_closed;
    if sub_closed {
        let mem = lens(s.reborrow()).menus.entry(key.to_owned()).or_default().clone();
        highlight_under(&mem, key, tx);
    }
    if let Some(secs) = root_close {
        if secs < 0.0 {
            lens(s.reborrow()).set_flag(&close_flag, false);
        } else if secs <= 0.0 {
            if let Some(c) = &close {
                c(s, tx);
                return true;
            }
            let ui = lens(s.reborrow());
            ui.popups.pop_hover_clear(key);
            ui.set_flag(&close_flag, false);
            ui.menus.entry(key.to_owned()).or_default().reset();
            changed = true;
        } else {
            let ui = lens(s.reborrow());
            ui.set_flag(&close_flag, false);
            ui.after_flag(&close_flag, true, secs, tx);
        }
    }
    changed || touched || root_close.is_some()
}

fn pointer_tracker(
    lens: &Lens<Ui>,
    key: &str,
    close: Option<Close>,
    side: Side,
    close_delay: f64,
    subs: Rc<HashMap<String, SubCtl>>,
) -> PointerHandler {
    let (lens, key) = (Rc::clone(lens), key.to_owned());
    PointerHandler::from_erased(move |mut s, p, tx: &mut Tx| {
        if !drive_pointer(
            &lens,
            &key,
            [p.window_x, p.window_y],
            close.clone(),
            side,
            close_delay,
            Rc::clone(&subs),
            s.reborrow(),
            tx,
        ) {
            tx.live_only();
        }
    })
}

/// Takes the pointer from everything around `hole`, so that only the open menu and its trigger react to it.
fn shield(hole: Option<[f32; 4]>, window: Option<(f32, f32)>) -> Vec<El> {
    let part = || el().role("presentation").unselectable().hit();
    let Some(([x, y, w, h], (ww, wh))) = hole.zip(window) else {
        return vec![part().absolute(0.0, 0.0).w_full().h_full()];
    };
    let (right, bottom) = (x + w, y + h);
    [[0.0, 0.0, ww, y], [0.0, bottom, ww, wh - bottom], [0.0, y, x, h], [right, y, ww - right, h]]
        .into_iter()
        .filter(|[_, _, w, h]| *w > 0.0 && *h > 0.0)
        .map(|[x, y, w, h]| part().absolute(x, y).w(w).h(h))
        .collect()
}

/// Closes the menu when a press lands outside it and its trigger.
fn close_outside(surface: El, lens: &Lens<Ui>, key: &str, close: &Close) -> El {
    let (lens, key, close) = (Rc::clone(lens), key.to_owned(), Rc::clone(close));
    surface.on_any_press_handler(AnyPressHandler::from_erased(move |mut s, button, p, tx| {
        let m = lens(s.reborrow()).menus.entry(key.clone()).or_default();
        if button == PointerButton::Primary && !m.covers([p.window_x, p.window_y]) {
            close(s, tx);
        }
    }))
}

/// Lets one press open the menu, travel to an item and choose it as it ends.
fn drag_from_trigger(trigger: El, lens: &Lens<Ui>, key: &str, presses: Vec<(String, TxHandler)>, close: &Close) -> El {
    let (lens, key, close, presses) = (Rc::clone(lens), key.to_owned(), Rc::clone(close), Rc::new(presses));
    trigger.touch_drag_axis(true).on_drag_handler(DragHandler::from_erased(move |mut s, d, tx| {
        let at = d.window;
        let m = lens(s.reborrow()).menus.entry(key.clone()).or_default();
        m.pointer = at;
        if d.phase == Phase::Down || d.touch() {
            return;
        }
        let up = d.phase == Phase::Up;
        if up && !m.covers(at) {
            close(s, tx);
            return;
        }
        let patient = tx.clock() - m.opened_at > DRAG_PATIENCE;
        let menu = if m.sub_panel.is_some_and(|(r, _)| m.sub.is_some() && inside(at, r)) {
            format!("{key}-sub-{}", m.sub.clone().unwrap_or_default())
        } else {
            headless::content_key(&key)
        };
        let presses = Rc::clone(&presses);
        tx.element_at_in_erased(menu.clone(), at[0], at[1], move |s, picked, tx| {
            let row = picked.and_then(|p| row_key(&menu, p.path()));
            if !up {
                tx.focus(row.unwrap_or(menu), false);
            } else if patient && let Some((_, press)) = presses.iter().find(|(k, _)| Some(k) == row.as_ref()) {
                press.call(s, tx);
            }
        });
    }))
}

/// The key of the menu row that the element path `path` runs through.
fn row_key(menu: &str, path: &str) -> Option<String> {
    let start = format!("{menu}-item-");
    path.split('/').find(|part| part.starts_with(&start)).map(str::to_owned)
}

impl MenuMemory {
    fn reset(&mut self) {
        self.active = None;
        self.sub = None;
        self.by_keys = false;
        self.from_up = false;
        self.under = None;
        self.lit = None;
        self.sub_due = None;
        self.sub_hovered = false;
        self.bridge = None;
    }

    /// Whether a point is on the trigger, the menu or its open submenu.
    fn covers(&self, at: [f32; 2]) -> bool {
        let sub = self.sub_panel.filter(|_| self.sub.is_some()).map(|(r, _)| r);
        [self.trigger_rect, self.popup_rect, sub].into_iter().flatten().any(|r| inside(at, r))
    }

    /// The box of the open submenu's trigger.
    fn sub_rect(&self) -> Option<[f32; 4]> {
        self.sub.as_ref().and_then(|id| self.sub_rects.get(id)).copied()
    }

    fn open_sub(&mut self, id: &str, hovered: bool) {
        self.sub = Some(id.to_owned());
        self.active = Some(id.to_owned());
        self.sub_due = None;
        self.sub_hovered = hovered;
        self.bridge = None;
        self.sub_panel = None;
    }

    fn close_sub(&mut self) {
        self.sub = None;
        self.sub_hovered = false;
        self.sub_due = None;
        self.bridge = None;
    }

    /// Follows the pointer on its way from a submenu's trigger to the submenu. Reports whether it strayed.
    fn travel(&mut self, leaving: bool, tx: &mut Tx, close_delay: f64) -> bool {
        let (at, now) = (self.pointer, tx.clock());
        let placed = self.sub_rect().zip(self.sub_panel);
        let Some(bridge) = &mut self.bridge else { return false };
        bridge.close_at = None;
        let step = placed.map_or(Step::Stay, |(a, (p, side))| bridge.step(at, leaving, now, side, a, p));
        match step {
            Step::Stay => {
                if self.sub_due.as_ref().is_some_and(|(s, _)| s.is_empty()) {
                    self.sub_due = None;
                }
                false
            }
            Step::Wait => {
                let due = now + BRIDGE_WAIT + close_delay;
                self.sub_due = Some((String::new(), due));
                tx.wake_at(due);
                false
            }
            Step::Close => {
                if close_delay <= 0.0 {
                    self.close_sub();
                    true
                } else {
                    let due = now + close_delay;
                    self.sub_due = Some((String::new(), due));
                    self.bridge = None;
                    tx.wake_at(due);
                    false
                }
            }
        }
    }
}

/// Highlights the row that the closed submenu's shield kept from the pointer.
fn highlight_under(m: &MenuMemory, key: &str, tx: &mut Tx) {
    let (menu, ring) = (headless::content_key(key), m.ring);
    tx.animated();
    tx.element_at_in_erased(menu.clone(), m.pointer[0], m.pointer[1], move |_, picked, tx| {
        if let Some(row) = picked.and_then(|p| row_key(&menu, p.path())) {
            tx.focus(row, ring);
        }
    });
}

/// Opens the submenus whose delay has passed, and closes those the pointer did not reach.
pub(crate) fn poll(menus: &mut HashMap<String, MenuMemory>, clock: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    for (key, m) in menus.iter_mut() {
        if let Some((id, due)) = m.sub_due.clone() {
            if due <= clock {
                if id.is_empty() {
                    m.close_sub();
                    highlight_under(m, key, tx);
                    changed = true;
                } else {
                    let row = format!("{}-item-{}", headless::content_key(key), id);
                    let lit = m.lit.as_deref() == Some(row.as_str());
                    let previous = m.active.clone();
                    m.open_sub(&id, true);
                    if !lit {
                        m.active = previous;
                    }
                    tx.animated();
                    changed = true;
                }
            } else {
                tx.wake_at(due);
            }
        }
        match m.bridge.as_ref().and_then(|b| b.close_at) {
            Some(due) if due <= clock => {
                m.close_sub();
                highlight_under(m, key, tx);
                changed = true;
            }
            Some(due) => tx.wake_at(due),
            None => {}
        }
    }
    changed
}

struct Ctx<'a> {
    lens: &'a Lens<Ui>,
    ui: &'a Ui,
    top_key: &'a str,
    memory: &'a MenuMemory,
    close: Option<&'a Close>,
    escape_close: Option<&'a Close>,
    k: &'a Theme,
    in_sub: bool,
    default_target: Option<&'a str>,
    highlight_on_hover: bool,
    highlight: Option<Highlight>,
    side: Side,
    close_delay: f64,
    subs: Rc<HashMap<String, SubCtl>>,
}

#[allow(clippy::too_many_arguments)]
fn build_rows(
    entries: Vec<Entry>,
    prefix: &str,
    ctx: &Ctx<'_>,
    iconed: bool,
    count: usize,
    rows: &mut Vec<El>,
    sub_layers: &mut Vec<El>,
    wires: &mut Wires,
) {
    let mut at = 0usize;
    for entry in entries {
        match entry {
            Entry::Separator => {
                rows.push(el().h(1.0).my(4.0).mx(-4.0).fill(ctx.k.hairline).role("separator"));
            }
            Entry::Label { text, inset } => {
                let e = row()
                    .px(8.0)
                    .py(6.0)
                    .pl(if iconed || inset { 32.0 } else { 8.0 })
                    .child(say(text, weight(ITEM, 600.0), ctx.k.text_default).a11y_hidden());
                rows.push(e);
            }
            Entry::Item(item) => {
                let id = at.to_string();
                at += 1;
                let active = is_active(ctx, &id, at - 1);
                let key_el = format!("{prefix}-item-{id}");
                let lit = ctx.memory.lit.as_ref() == Some(&key_el);
                let visual = item_visual(&item, iconed, lit, ctx.k);
                let mut mi = headless::MenuItem::new(id.clone(), item.label.clone()).visual(visual);
                if let Some(checked) = item.check {
                    mi = mi.checked(checked);
                } else if item.radio {
                    mi = mi.radio(item.selected);
                }
                let mut e = mi.build_menu_item(key_el.clone(), active).position_in_set(at, count).press_on_return();
                let label = item.label.clone();
                if item.disabled {
                    rows.push(track_focus(e.aria_disabled(true), ctx, &key_el, &id, &label, None));
                    continue;
                }
                e = bind_hover(e, ctx, prefix, &id, &label, None);
                let keep_open = match item.close_on_click {
                    Some(close) => !close,
                    None => item.check.is_some() || item.radio || item.href.is_some(),
                };
                let close = if keep_open { None } else { ctx.close.cloned() };
                let toggle = item.toggle.clone();
                let checked = item.check.unwrap_or(false);
                let press = item.press.clone();
                let (hl_lens, hl_key, hl_row, hl_cb, hl_label) =
                    (Rc::clone(ctx.lens), ctx.top_key.to_owned(), key_el.clone(), ctx.highlight.clone(), label);
                let press = TxHandler::from_erased(move |mut s, tx| {
                    {
                        let m = (hl_lens)(s.reborrow()).menus.entry(hl_key.clone()).or_default();
                        if m.lit.as_deref() != Some(hl_row.as_str()) {
                            m.lit = Some(hl_row.clone());
                            if let Some(h) = &hl_cb {
                                h(s.reborrow(), Some(hl_label.as_str()));
                            }
                        }
                    }
                    if let Some(close) = &close {
                        if tx.by_keys() {
                            tx.instant();
                        }
                        close(s.reborrow(), tx);
                    }
                    if let Some(t) = &toggle {
                        t(!checked).call(s.reborrow(), tx);
                    }
                    if let Some(p) = &press {
                        p.call(s, tx);
                    }
                });
                wires.presses.push((key_el, press.clone()));
                rows.push(e.on_press(press));
            }
            Entry::RadioGroup(items) => {
                let mut group = col().role("group").w_full();
                for item in items {
                    let id = at.to_string();
                    at += 1;
                    let active = is_active(ctx, &id, at - 1);
                    let key_el = format!("{prefix}-item-{id}");
                    let lit = ctx.memory.lit.as_ref() == Some(&key_el);
                    let visual = item_visual(&item, iconed, lit, ctx.k);
                    let mi = headless::MenuItem::new(id.clone(), item.label.clone()).visual(visual);
                    let mut e = mi
                        .radio(item.selected)
                        .build_menu_item(key_el.clone(), active)
                        .position_in_set(at, count)
                        .press_on_return();
                    let label = item.label.clone();
                    if item.disabled {
                        e = track_focus(e.aria_disabled(true), ctx, &key_el, &id, &label, None);
                    } else {
                        e = bind_hover(e, ctx, prefix, &id, &label, None);
                        let close = if item.close_on_click == Some(true) { ctx.close.cloned() } else { None };
                        let press = item.press.clone();
                        if close.is_some() || press.is_some() || !ctx.highlight_on_hover {
                            let (hl_lens, hl_key, hl_row, hl_cb, hl_label) = (
                                Rc::clone(ctx.lens),
                                ctx.top_key.to_owned(),
                                key_el.clone(),
                                ctx.highlight.clone(),
                                label,
                            );
                            let wrapped = TxHandler::from_erased(move |mut s, tx| {
                                {
                                    let m = (hl_lens)(s.reborrow()).menus.entry(hl_key.clone()).or_default();
                                    if m.lit.as_deref() != Some(hl_row.as_str()) {
                                        m.lit = Some(hl_row.clone());
                                        if let Some(h) = &hl_cb {
                                            h(s.reborrow(), Some(hl_label.as_str()));
                                        }
                                    }
                                }
                                if let Some(close) = &close {
                                    close(s.reborrow(), tx);
                                }
                                if let Some(press) = &press {
                                    press.call(s, tx);
                                }
                            });
                            wires.presses.push((key_el.clone(), wrapped.clone()));
                            e = e.on_press(wrapped);
                        }
                    }
                    group = group.child(e);
                }
                rows.push(group);
            }
            Entry::Submenu { trigger, content } => {
                let Submenu {
                    entries,
                    open: ctl_open,
                    default_open: _,
                    toggle: ctl_toggle,
                    disabled: ctl_disabled,
                    close_parent_on_esc,
                    open_on_hover,
                    delay,
                    close_delay,
                } = content;
                let mut trigger = trigger;
                if ctl_disabled {
                    trigger.disabled = true;
                }
                let id = at.to_string();
                at += 1;
                let memory_open = !ctx.in_sub && ctx.memory.sub.as_deref() == Some(id.as_str());
                let is_open = ctl_open.unwrap_or(memory_open);
                let ctl = SubCtl {
                    open: ctl_open,
                    toggle: ctl_toggle.clone(),
                    close_parent_on_esc,
                    open_on_hover,
                    delay,
                    close_delay,
                };
                let active = is_active(ctx, &id, at - 1);
                let key_el = format!("{prefix}-item-{id}");
                let lit = ctx.memory.lit.as_ref() == Some(&key_el);
                let visual = subtrigger_visual(&trigger, iconed, lit, is_open, ctx.k);
                let mi = headless::MenuItem::new(id.clone(), trigger.label.clone())
                    .has_popup(HasPopup::Menu)
                    .expanded(is_open)
                    .visual(visual);
                let mut e = mi.build_menu_item(key_el.clone(), active).position_in_set(at, count).press_on_return();
                let label = trigger.label.clone();
                if trigger.disabled {
                    rows.push(track_focus(e.aria_disabled(true), ctx, &key_el, &id, &label, None));
                    continue;
                }
                let report_flag = sub_report_flag(ctx.top_key, &id);
                let natural_flag = sub_natural_flag(ctx.top_key, &id);
                if memory_open && ctx.memory.sub_hovered && !ctx.ui.flag(&natural_flag) {
                    let (rl, flag) = (Rc::clone(ctx.lens), natural_flag.clone());
                    sub_layers.push(
                        el().key(format!("{prefix}-sub-{id}-natural"))
                            .absolute(0.0, 0.0)
                            .size(0.0, 0.0)
                            .inert()
                            .a11y_hidden()
                            .on_mount_handler(TxHandler::from_erased(move |mut s, _| {
                                (rl)(s.reborrow()).set_flag(&flag, true);
                            })),
                    );
                }
                if memory_open != ctx.ui.flag(&report_flag) {
                    let (rl, flag, cb, want) =
                        (Rc::clone(ctx.lens), report_flag.clone(), ctl.toggle.clone(), memory_open);
                    sub_layers.push(
                        el().key(format!("{prefix}-sub-{id}-report-{memory_open}"))
                            .absolute(0.0, 0.0)
                            .size(0.0, 0.0)
                            .inert()
                            .a11y_hidden()
                            .on_mount_handler(TxHandler::from_erased(move |mut s, tx| {
                                (rl)(s.reborrow()).set_flag(&flag, want);
                                if let Some(t) = &cb {
                                    t(want).call(s, tx);
                                }
                            })),
                    );
                }
                let first_id = first_id(&entries);
                let (rl, rk, rkey, rid) = (Rc::clone(ctx.lens), ctx.top_key.to_owned(), key_el.clone(), id.clone());
                e = e.on_layout_any(move |_, tx| {
                    let (lens, key, element, id) = (Rc::clone(&rl), rk.clone(), rkey.clone(), rid.clone());
                    tx.read_layout_erased(element, move |s, rect, _| {
                        if let Some(r) = rect {
                            (lens)(s).menus.entry(key.clone()).or_default().sub_rects.insert(id, r);
                        }
                    });
                });
                e = bind_hover(e, ctx, prefix, &id, &label, Some(&ctl));
                let sub_key = format!("{}-sub-{id}", ctx.top_key);
                let first_key = first_id.clone().map(|f| format!("{sub_key}-item-{f}"));
                let (lens, top_key, sub_id, first) =
                    (Rc::clone(ctx.lens), ctx.top_key.to_owned(), id.clone(), first_key.clone());
                let (hl_lens, hl_key, hl_row, hl_cb, hl_label) =
                    (Rc::clone(ctx.lens), ctx.top_key.to_owned(), key_el.clone(), ctx.highlight.clone(), label);
                let (p_ctl, p_flag, p_natural) = (ctl.clone(), report_flag.clone(), natural_flag.clone());
                e = e.on_press(TxHandler::from_erased(move |mut s, tx| {
                    let by_keys = tx.by_keys() || tx.focus_visible();
                    {
                        let m = (hl_lens)(s.reborrow()).menus.entry(hl_key.clone()).or_default();
                        if m.lit.as_deref() != Some(hl_row.as_str()) {
                            m.lit = Some(hl_row.clone());
                            if let Some(h) = &hl_cb {
                                h(s.reborrow(), Some(hl_label.as_str()));
                            }
                        }
                    }
                    let (was_open, now_open) = {
                        let m = (lens)(s.reborrow()).menus.entry(top_key.clone()).or_default();
                        let was = p_ctl.open.unwrap_or(m.sub.as_deref() == Some(sub_id.as_str()));
                        let now = if was && by_keys { false } else { was || !was };
                        if now != was {
                            if now {
                                m.open_sub(&sub_id, false);
                            } else {
                                m.close_sub();
                            }
                        }
                        m.by_keys = false;
                        (was, now)
                    };
                    if now_open != was_open {
                        (hl_lens)(s.reborrow()).set_flag(&p_flag, now_open);
                        if now_open {
                            (hl_lens)(s.reborrow()).set_flag(&p_natural, true);
                        }
                        if let Some(t) = &p_ctl.toggle {
                            t(now_open).call(s, tx);
                        }
                    }
                    if by_keys {
                        tx.instant();
                        if let Some(first) = first.as_ref().filter(|_| now_open && !was_open) {
                            tx.focus_when_shown(first.clone(), true);
                        }
                    }
                }));
                if is_open {
                    submenu_popup(ctx, &sub_key, &key_el, &id, entries, sub_layers, wires, &ctl);
                }
                wires.sub_triggers.push((key_el, id, first_key, ctl));
                rows.push(e);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn submenu_popup(
    ctx: &Ctx<'_>,
    sub_key: &str,
    trigger_key: &str,
    sub_id: &str,
    entries: Vec<Entry>,
    sub_layers: &mut Vec<El>,
    wires: &mut Wires,
    ctl: &SubCtl,
) {
    let iconed = has_icons(&entries);
    let count = interactive_count(&entries);
    let height = estimate_height(&entries);
    let sub_ctx = Ctx {
        lens: ctx.lens,
        ui: ctx.ui,
        top_key: ctx.top_key,
        memory: ctx.memory,
        close: ctx.close,
        escape_close: ctx.escape_close,
        k: ctx.k,
        in_sub: true,
        default_target: None,
        highlight_on_hover: ctx.highlight_on_hover,
        highlight: None,
        side: ctx.side,
        close_delay: ctx.close_delay,
        subs: Rc::clone(&ctx.subs),
    };
    let mut rows = Vec::new();
    let mut nested = Vec::new();
    build_rows(entries, sub_key, &sub_ctx, iconed, count, &mut rows, &mut nested, wires);
    let view = col()
        .w_full()
        .shrink()
        .min_h(0.0)
        .radius(8.0)
        .scroll(ScrollSpec::default())
        .child(col().w_full().padding(6.0).children(rows));
    let mut surface = menu_surface(ctx.k.control, ctx.k)
        .focus_group()
        .focus_group_wrap(true)
        .focusable(true)
        .tab_index(-1)
        .no_focus_ring()
        .child(view)
        .key(sub_key.to_owned())
        .role("menu");
    let (lens, top_key, sub_id, trig, close) =
        (Rc::clone(ctx.lens), ctx.top_key.to_owned(), sub_id.to_owned(), trigger_key.to_owned(), ctx.close.cloned());
    let root_close = ctx.escape_close.or(ctx.close).cloned();
    let (s_ctl, s_flag) = (ctl.clone(), sub_report_flag(ctx.top_key, &sub_id));
    let (s_natural, root_trig) = (sub_natural_flag(ctx.top_key, &sub_id), headless::trigger_key(ctx.top_key));
    let key_sub_id = sub_id.clone();
    surface = surface.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
        {
            let m = (lens)(s.reborrow()).menus.entry(top_key.clone()).or_default();
            m.ring = true;
        }
        match &ev.key {
            Key::PageUp | Key::PageDown => true,
            Key::Tab => tab_out(&lens, &headless::trigger_key(&top_key), close.as_ref(), s, ev, tx),
            Key::Escape if s_ctl.close_parent_on_esc => {
                if let Some(close) = &root_close {
                    close(s, tx);
                }
                true
            }
            Key::Left | Key::Escape => {
                let was_open = {
                    let m = (lens)(s.reborrow()).menus.entry(top_key.clone()).or_default();
                    let open = s_ctl.open.unwrap_or(m.sub.as_deref() == Some(key_sub_id.as_str()));
                    if m.sub.as_deref() == Some(key_sub_id.as_str()) {
                        m.close_sub();
                    }
                    m.active = Some(key_sub_id.clone());
                    open
                };
                let natural = (lens)(s.reborrow()).flag(&s_natural);
                if was_open {
                    (lens)(s.reborrow()).set_flag(&s_flag, false);
                    if let Some(t) = &s_ctl.toggle {
                        t(false).call(s.reborrow(), tx);
                    }
                }
                tx.instant();
                tx.focus(if natural { trig.clone() } else { root_trig.clone() }, true);
                true
            }
            _ => false,
        }
    }));
    let (w_est, h_est) = (144.0, height);
    let trigger_rect = ctx.memory.sub_rect();
    let resolved = trigger_rect.zip(ctx.memory.window).map(|(a, win)| {
        FloatingPlacement::new(Placement::RightStart).gap(2.0).margin(5.0).compute(edges(a), (w_est, h_est), win)
    });
    let side = resolved.map_or(Side::Right, |r| r.side);
    let align = resolved.map_or(Align::Start, |r| r.align);
    let vertical = matches!(side, Side::Top | Side::Bottom);
    let gap = if vertical { 8.0 } else { 2.0 };
    let align_offset = if vertical { 0.0 } else { -6.0 };
    let placement = resolved.map_or(Placement::RightStart, |r| r.placement);
    let (ox, oy) = origin(side, align, gap, w_est, h_est);
    surface = popup_motion(surface.origin(ox, oy), 0.95);
    let (dx, dy) = cross_offset(side, align, align_offset);
    let surface = if dx != 0.0 || dy != 0.0 { surface.offset(dx, dy) } else { surface };
    let (lens, key, content) = (Rc::clone(ctx.lens), ctx.top_key.to_owned(), sub_key.to_owned());
    let surface = surface.on_layout_any(move |_, tx| {
        let (lens, key) = (Rc::clone(&lens), key.clone());
        tx.read_layout_erased(content.clone(), move |s, rect, _| {
            if let Some(mut r) = rect {
                r[0] += dx;
                r[1] += dy;
                lens(s).menus.entry(key).or_default().sub_panel = Some((r, side));
            }
        });
    });
    let (lens, key, ctl_w) = (Rc::clone(ctx.lens), ctx.top_key.to_owned(), ctl.clone());
    let surface = watch_window(
        surface,
        PointerHandler::from_erased(move |mut s, p, tx: &mut Tx| {
            let mut closed = false;
            let mut touched = false;
            {
                let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
                m.pointer = [p.window_x, p.window_y];
                let over_panel = m.sub_panel.is_some_and(|(r, _)| inside(m.pointer, r));
                if over_panel {
                    if m.sub_due.as_ref().is_some_and(|(s, _)| s.is_empty()) {
                        m.sub_due = None;
                        touched = true;
                    }
                    if m.bridge.is_some() {
                        m.bridge = None;
                        touched = true;
                    }
                } else if m.bridge.is_some() {
                    touched = true;
                    closed = m.travel(false, tx, ctl_w.close_delay);
                }
            }
            if closed {
                let mem = (lens)(s.reborrow()).menus.entry(key.clone()).or_default().clone();
                highlight_under(&mem, &key, tx);
            } else if !touched {
                tx.live_only();
            }
        }),
    );
    let (hl, hk, hid, hctl, hflag, htrig) = (
        Rc::clone(ctx.lens),
        ctx.top_key.to_owned(),
        sub_id.to_owned(),
        ctl.clone(),
        sub_report_flag(ctx.top_key, &sub_id),
        trigger_key.to_owned(),
    );
    let surface = surface.on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
        if on {
            {
                let ui = (hl)(s.reborrow());
                let m = ui.menus.entry(hk.clone()).or_default();
                if m.sub_due.as_ref().is_some_and(|(s, _)| s.is_empty()) {
                    m.sub_due = None;
                }
                if m.bridge.is_some() && m.sub.as_deref() == Some(hid.as_str()) && m.sub_hovered {
                    m.bridge = None;
                }
            }
            tx.live_only();
        } else {
            let (is_open, hovered) = {
                let ui = (hl)(s.reborrow());
                let m = ui.menus.entry(hk.clone()).or_default();
                (m.sub.as_deref() == Some(hid.as_str()), m.sub_hovered)
            };
            if !is_open || !hovered {
                return;
            }
            if tx.is_hovered(&htrig) {
                return;
            }
            let cd = hctl.close_delay;
            let mut closed_now = false;
            {
                let ui = (hl)(s.reborrow());
                let m = ui.menus.entry(hk.clone()).or_default();
                if cd <= 0.0 {
                    m.close_sub();
                    closed_now = true;
                } else {
                    let due = tx.clock() + cd;
                    m.sub_due = Some((String::new(), due));
                    tx.wake_at(due);
                }
            }
            if closed_now {
                let was_open = hctl.open.unwrap_or(true);
                if was_open {
                    (hl)(s.reborrow()).set_flag(&hflag, false);
                    if let Some(t) = &hctl.toggle {
                        t(false).call(s.reborrow(), tx);
                    }
                }
                let mem = (hl)(s.reborrow()).menus.entry(hk.clone()).or_default().clone();
                highlight_under(&mem, &hk, tx);
            } else {
                tx.animated();
            }
        }
    }));
    let placed = FloatingPlacement::new(placement).gap(gap).margin(5.0).apply(surface, trigger_key);
    sub_layers.push(placed);
}

fn is_active(ctx: &Ctx<'_>, id: &str, at: usize) -> bool {
    if ctx.in_sub {
        return ctx.memory.active.as_deref() == Some(id);
    }
    ctx.memory.active.as_deref() == Some(id)
        || ctx.default_target == Some(id)
        || (ctx.memory.active.is_none() && ctx.default_target.is_none() && at == 0)
}

/// Moves the highlight with the pointer. The focus is the highlight, and off the rows it goes to the menu itself.
fn bind_hover(e: El, ctx: &Ctx<'_>, menu: &str, id: &str, label: &str, sub: Option<&SubCtl>) -> El {
    let row = format!("{menu}-item-{id}");
    let opens_sub = sub.is_some();
    let e = track_focus(e, ctx, &row, id, label, opens_sub.then_some(id));
    let (lens, key, menu, id, in_sub, hover_on, cb, ctl) = (
        Rc::clone(ctx.lens),
        ctx.top_key.to_owned(),
        menu.to_owned(),
        id.to_owned(),
        ctx.in_sub,
        ctx.highlight_on_hover,
        ctx.highlight.clone(),
        sub.cloned(),
    );
    let (pl, pk, pclose, pside, pdelay, psubs) =
        (Rc::clone(&lens), key.clone(), ctx.close.cloned(), ctx.side, ctx.close_delay, Rc::clone(&ctx.subs));
    let e = e.on_pointer_move_local_handler(PointerHandler::from_erased(move |mut s, p, tx: &mut Tx| {
        if !drive_pointer(
            &pl,
            &pk,
            [p.window_x, p.window_y],
            pclose.clone(),
            pside,
            pdelay,
            Rc::clone(&psubs),
            s.reborrow(),
            tx,
        ) {
            tx.live_only();
        }
    }));
    e.on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
        let sub_open = {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            !in_sub && m.sub.as_deref() == Some(id.as_str())
        };
        if on {
            {
                let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
                if m.sub_due.as_ref().is_some_and(|(s, _)| s.is_empty()) {
                    m.sub_due = None;
                }
                m.under = Some(row.clone());
                if hover_on {
                    m.active = Some(id.clone());
                }
                if !in_sub && !sub_open {
                    m.close_sub();
                    m.sub_due = None;
                    if let Some(c) = &ctl
                        && c.open_on_hover
                    {
                        let due = tx.clock() + c.delay;
                        m.sub_due = Some((id.clone(), due));
                        tx.wake_at(due);
                    }
                }
                m.bridge = None;
                if hover_on {
                    tx.focus(row.clone(), m.ring);
                }
            }
        } else {
            let mut report_none = false;
            {
                let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
                if m.under.as_ref() == Some(&row) {
                    m.under = None;
                    if m.sub_due.as_ref().is_some_and(|(sid, _)| sid == &id) {
                        m.sub_due = None;
                    }
                    let over_row = tx.hovered().is_some_and(|k| k.contains("-item-"));
                    if hover_on {
                        tx.focus(menu.clone(), m.ring);
                        if !over_row && m.lit.as_deref() == Some(row.as_str()) {
                            m.lit = None;
                            report_none = true;
                        }
                    }
                    if sub_open && m.sub_hovered && ctl.is_some() {
                        let close_delay = ctl.as_ref().map_or(0.0, |c| c.close_delay);
                        m.bridge = Some(Bridge::new(m.pointer));
                        m.travel(true, tx, close_delay);
                    }
                }
            }
            if report_none && let Some(h) = &cb {
                h(s, None);
            }
        }
    }))
}

/// Remembers the highlighted row, and shows the focus ring on it if the keyboard was used last.
fn track_focus(e: El, ctx: &Ctx<'_>, row: &str, id: &str, label: &str, sub_id: Option<&str>) -> El {
    let (lens, key, row, id, label, sub_row, cb) = (
        Rc::clone(ctx.lens),
        ctx.top_key.to_owned(),
        row.to_owned(),
        id.to_owned(),
        label.to_owned(),
        sub_id.map(str::to_owned),
        ctx.highlight.clone(),
    );
    e.chain_on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, tx: &mut Tx| {
        let mut report = false;
        {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            if on {
                let old = m.lit.clone();
                if old.as_deref() != Some(row.as_str()) {
                    m.lit = Some(row.clone());
                    let from_sub = old.as_deref().is_some_and(|l| l.contains("-sub-"));
                    let same_active = m.active.as_deref() == Some(id.as_str());
                    report = !(from_sub && same_active);
                }
                if m.ring && !tx.focus_visible() {
                    tx.focus(row.clone(), true);
                }
            } else if m.lit.as_ref() == Some(&row) {
                let keep = sub_row.as_ref().is_some_and(|id| m.sub.as_deref() == Some(id.as_str()));
                if !keep {
                    m.lit = None;
                }
            }
        }
        if report && let Some(h) = &cb {
            h(s, Some(label.as_str()));
        }
    }))
}

fn item_visual(item: &DropdownItem, iconed: bool, lit: bool, k: &Theme) -> El {
    let ink = if item.danger { k.text_danger } else { k.text_default };
    let highlight = if item.danger { fade(k.danger, 0.05) } else { k.tint };
    let has_leading = item.leading.is_some() || item.icon.is_some();
    let motion = if item.check.is_some() { Curve::tween_proportional(FAST, EASE) } else { Anim::INSTANT };
    let mut visual = row_fill(
        row().items_center().gap(8.0).px(8.0).py(6.0).unselectable().radius(6.0).focus_ring(2.0, 0.0, k.brand),
        lit,
        highlight,
        motion,
    );
    if item.href.is_some() {
        visual = visual.href(item.href.clone().unwrap_or_default());
    }
    if item.check.is_some() || item.inset || (iconed && !has_leading) {
        visual = visual.pl(32.0);
    }
    if let Some(checked) = item.check {
        // The label comes first: its place among the children must not change with the tick, or it is laid out anew.
        let follow = |e| recolor(e, Property::TextColor, ink, motion);
        visual = visual.child(follow(say(item.label.clone(), ITEM, ink).a11y_hidden()));
        if checked {
            visual = visual.child(follow(glyph(&icons::CHECK_BOLD, 12.0, ink)).absolute(9.0, 10.5));
        }
        return visual;
    }
    let mut inner = row().items_center().gap(8.0);
    if let Some(leading) = item.leading.clone() {
        inner = inner.child(leading);
    } else if let Some(icon) = &item.icon {
        inner = inner.child(glyph(icon.clone(), 16.0, ink));
    }
    inner = inner.child(say(item.label.clone(), ITEM, ink).a11y_hidden());
    let shortcut = item.shortcut.as_ref().map(|text| say(text.clone(), XS.tracking(1.2), fade(ink, 0.6)));
    let radio_check = (item.radio && item.selected).then(|| glyph(&icons::CHECK, 16.0, ink));
    let mut trailing = Vec::new();
    if item.selected && !item.radio {
        inner = inner.child(glyph(&icons::CHECK, 16.0, ink));
    }
    if let Some(check) = radio_check {
        trailing.push(check);
    }
    if let Some(shortcut) = shortcut {
        trailing.push(shortcut);
    }
    if trailing.is_empty() {
        visual = visual.child(inner);
    } else {
        visual = visual.justify_between().child(inner).children(trailing);
    }
    if item.disabled { visual.layer_opacity(0.5) } else { visual }
}

fn subtrigger_visual(item: &DropdownItem, iconed: bool, lit: bool, open: bool, k: &Theme) -> El {
    let ink = k.text_default;
    let mut visual = row_fill(
        row()
            .w_full()
            .items_center()
            .gap(8.0)
            .px(8.0)
            .py(6.0)
            .pr(32.0)
            .unselectable()
            .radius(6.0)
            .focus_ring(2.0, 0.0, k.brand),
        lit || open,
        k.tint,
        Anim::INSTANT,
    );
    let has_leading = item.leading.is_some() || item.icon.is_some();
    if let Some(leading) = item.leading.clone() {
        visual = visual.child(leading);
    } else if let Some(icon) = &item.icon {
        visual = visual.child(glyph(icon.clone(), 16.0, ink));
    }
    if item.inset || (iconed && !has_leading) {
        visual = visual.pl(32.0);
    }
    visual = visual
        .child(say(item.label.clone(), ITEM, ink).a11y_hidden())
        .child(glyph(&icons::CARET_RIGHT, 16.0, ink).pin(None, Some(8.5), Some(8.0), None));
    if item.disabled { visual.layer_opacity(0.5) } else { visual }
}

fn closer(
    toggle: Option<&On<bool>>,
    lens: &Lens<Ui>,
    key: &str,
    trigger: &str,
    instant: bool,
    highlight: Option<Highlight>,
) -> Option<Close> {
    let toggle = toggle?.clone();
    let (lens, key, trigger) = (Rc::clone(lens), key.to_owned(), trigger.to_owned());
    Some(Rc::new(move |mut s, tx| {
        let was_lit = {
            let ui = (lens)(s.reborrow());
            ui.popups.pop_hover_clear(&key);
            ui.set_flag(&hover_mode_flag(&key), false);
            ui.set_flag(&hover_report_flag(&key), false);
            ui.set_flag(&hover_close_flag(&key), false);
            let m = ui.menus.entry(key.clone()).or_default();
            let lit = m.lit.take();
            m.reset();
            lit
        };
        if was_lit.is_some()
            && let Some(h) = &highlight
        {
            h(s.reborrow(), None);
        }
        if instant {
            tx.instant();
            tx.return_focus(trigger.clone(), true);
        }
        toggle(false).call(s, tx);
    }))
}

fn interactive_count(entries: &[Entry]) -> usize {
    entries
        .iter()
        .map(|e| match e {
            Entry::Item(_) | Entry::Submenu { .. } => 1,
            Entry::RadioGroup(items) => items.len(),
            _ => 0,
        })
        .sum()
}

fn first_id(entries: &[Entry]) -> Option<String> {
    (interactive_count(entries) > 0).then(|| "0".to_owned())
}

fn sub_report_flag(key: &str, id: &str) -> String {
    format!("{key}-sub-{id}-reported")
}

fn sub_natural_flag(key: &str, id: &str) -> String {
    format!("{key}-sub-{id}-natural")
}

fn hover_mode_flag(key: &str) -> String {
    format!("{key}-hover-mode")
}

fn hover_report_flag(key: &str) -> String {
    format!("{key}-hover-report")
}

fn hover_close_flag(key: &str) -> String {
    format!("{key}-hover-close")
}

fn sub_controls(entries: &[Entry]) -> HashMap<String, SubCtl> {
    let mut out = HashMap::new();
    let mut at = 0usize;
    for entry in entries {
        match entry {
            Entry::Item(_) => at += 1,
            Entry::Submenu { content, .. } => {
                out.insert(
                    at.to_string(),
                    SubCtl {
                        open: content.open,
                        toggle: content.toggle.clone(),
                        close_parent_on_esc: content.close_parent_on_esc,
                        open_on_hover: content.open_on_hover,
                        delay: content.delay,
                        close_delay: content.close_delay,
                    },
                );
                at += 1;
            }
            Entry::RadioGroup(items) => at += items.len(),
            Entry::Label { .. } | Entry::Separator => {}
        }
    }
    out
}

fn default_sub_id(entries: &[Entry]) -> Option<String> {
    let mut at = 0usize;
    for entry in entries {
        match entry {
            Entry::Item(_) | Entry::Submenu { .. } => {
                if let Entry::Submenu { content, .. } = entry
                    && content.open != Some(false)
                    && content.default_open
                {
                    return Some(at.to_string());
                }
                at += 1;
            }
            Entry::RadioGroup(items) => at += items.len(),
            Entry::Label { .. } | Entry::Separator => {}
        }
    }
    None
}

fn sub_ids(entries: &[Entry]) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0usize;
    for entry in entries {
        match entry {
            Entry::Item(_) => at += 1,
            Entry::Submenu { .. } => {
                out.push(at.to_string());
                at += 1;
            }
            Entry::RadioGroup(items) => at += items.len(),
            Entry::Label { .. } | Entry::Separator => {}
        }
    }
    out
}

fn has_icons(entries: &[Entry]) -> bool {
    entries.iter().any(|e| match e {
        Entry::Item(i) => i.icon.is_some() || i.leading.is_some(),
        Entry::Submenu { trigger, .. } => trigger.icon.is_some() || trigger.leading.is_some(),
        Entry::RadioGroup(items) => items.iter().any(|i| i.icon.is_some() || i.leading.is_some()),
        _ => false,
    })
}

fn estimate_height(entries: &[Entry]) -> f32 {
    let mut h = 12.0;
    for e in entries {
        h += match e {
            Entry::Item(_) | Entry::Label { .. } | Entry::Submenu { .. } => 33.0,
            Entry::Separator => 9.0,
            Entry::RadioGroup(items) => 33.0 * items.len() as f32,
        };
    }
    h
}

/// Turns a laid-out `[x, y, w, h]` rect into edge points `[x0, y0, x1, y1]`.
fn edges(r: [f32; 4]) -> [f32; 4] {
    [r[0], r[1], r[0] + r[2], r[1] + r[3]]
}

/// Where the popup scales from: the point on its edge nearest the trigger.
fn origin(side: Side, align: Align, gap: f32, w: f32, h: f32) -> (f32, f32) {
    let along = |a: Align| match a {
        Align::Start => 0.0,
        Align::Center => 0.5,
        Align::End => 1.0,
    };
    match side {
        Side::Bottom => (along(align), -gap / h.max(1.0)),
        Side::Top => (along(align), 1.0 + gap / h.max(1.0)),
        Side::Right => (-gap / w.max(1.0), along(align)),
        Side::Left => (1.0 + gap / w.max(1.0), along(align)),
    }
}

/// The shift that applies a negative align offset on the side the popup lands.
fn cross_offset(side: Side, align: Align, align_offset: f32) -> (f32, f32) {
    if align_offset == 0.0 {
        return (0.0, 0.0);
    }
    let amount = if align == Align::End { -align_offset } else { align_offset };
    match side {
        Side::Top | Side::Bottom => (amount, 0.0),
        Side::Left | Side::Right => (0.0, amount),
    }
}
