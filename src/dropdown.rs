use std::cell::RefCell;
use std::rc::Rc;

use rune::{
    Align, Anim, BoolHandler, Curve, DragHandler, El, HasPopup, IconSource, IntoPressHandler, Key, KeyEvent,
    KeyHandler, Phase, PointerHandler, ScrollSpec, Side, StateAccess, TextStyle, Tx, TxHandler, col, el,
    live::Property, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement};

use crate::base::{
    Anchor, Beneath, EASE, FAST, HolderLeave, On, POPUP, close_at_once, close_on_outside_press, fade, glyph, on,
    popup_holder, popup_motion, recolor, row_fill, row_fill_press, say, settle_at_once, settled, watch_window,
};
use crate::popup::{inside, menu_surface, pass_focus_on};
use crate::type_::{BASE, XS, weight};

const ITEM: TextStyle = BASE;
/// How long the pointer stays on a submenu's trigger before the submenu opens.
const SUBMENU_DELAY: f64 = 0.1;
/// How long after a press opened the menu its release over an item chooses that item.
const DRAG_PATIENCE: f64 = 0.2;

pub(crate) mod hover;
pub(crate) use hover::poll;

use crate::ui::{MenuMemory, Ui};
use crate::{Button, Theme, icons};
use hover::{
    Row, close_root, highlight_under, hover_mounts, perform_leave, pointer_watcher, report_sub, report_sub_at_once,
    sub_sync_el,
};

/// A trigger for a [`Dropdown`]: a built button, or any element.
pub trait IntoTrigger {
    /// Draws the trigger. An `El` is used as it is; a `Button` is built with the theme.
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
#[derive(Default)]
pub struct Submenu {
    entries: Vec<Entry>,
    ctl: SubCtl,
}

impl Submenu {
    /// Whether the menu should open this submenu at once when it opens.
    pub(crate) fn seeded(&self) -> bool {
        self.ctl.default_open && self.ctl.open != Some(false)
    }

    /// An empty submenu. Hover opens it after 0.1 seconds and its items stay closed until chosen.
    pub fn new() -> Submenu {
        Submenu::default()
    }

    /// Places the submenu next to another element (by key) or a rect instead of its trigger.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.ctl.anchor = Some(anchor.into());
        self
    }

    /// Runs `f` with `true` when the submenu's opening motion ends, and with `false` when its closing motion ends.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.ctl.complete = Some(on(f));
        self
    }

    /// Opens or closes the submenu from your state. Without it, the submenu keeps its own open state.
    pub fn open(mut self, open: bool) -> Self {
        self.ctl.open = Some(open);
        self
    }

    /// Opens the submenu with its menu, unless `open` sets it to `false`.
    pub fn default_open(mut self) -> Self {
        self.ctl.default_open = true;
        self
    }

    /// Runs with `true` when the submenu opens and `false` when it closes.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.ctl.toggle = Some(on(f));
        self
    }

    /// Stops opening the submenu and choosing its items. Off by default.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.ctl.disabled = disabled;
        self
    }

    /// Closes the whole menu, not only the submenu, when Escape is pressed inside it.
    pub fn close_parent_on_esc(mut self, close: bool) -> Self {
        self.ctl.close_parent_on_esc = close;
        self
    }

    /// Opens the submenu when the pointer rests on its trigger. On by default.
    pub fn open_on_hover(mut self, on: bool) -> Self {
        self.ctl.hover_off = !on;
        self
    }

    /// Seconds the pointer rests on the trigger before the submenu opens. Defaults to 0.1.
    pub fn delay(mut self, seconds: f64) -> Self {
        self.ctl.delay = Some(seconds.max(0.0));
        self
    }

    /// Seconds the submenu stays open after the pointer leaves it. Defaults to 0.
    pub fn close_delay(mut self, seconds: f64) -> Self {
        self.ctl.close_delay = seconds.max(0.0);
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

pub(crate) enum Entry {
    Item(DropdownItem),
    Label {
        text: String,
        inset: bool,
    },
    /// Content above the items that takes no focus, and its estimated height.
    Header {
        content: El,
        height: f32,
    },
    Separator,
    RadioGroup(Vec<DropdownItem>),
    Submenu {
        trigger: DropdownItem,
        content: Submenu,
    },
}

/// The id of the first submenu that opens with the menu.
fn default_sub_id(entries: &[Entry]) -> Option<String> {
    let mut at = 0usize;
    for entry in entries {
        match entry {
            Entry::Item(_) | Entry::Submenu { .. } => {
                if let Entry::Submenu { content, .. } = entry
                    && content.seeded()
                {
                    return Some(at.to_string());
                }
                at += 1;
            }
            Entry::RadioGroup(items) => at += items.len(),
            Entry::Label { .. } | Entry::Header { .. } | Entry::Separator => {}
        }
    }
    None
}

/// Settings of one submenu shared by its trigger, rows and keyboard.
#[derive(Clone, Default)]
pub(crate) struct SubCtl {
    pub open: Option<bool>,
    anchor: Option<Anchor>,
    complete: Option<On<bool>>,
    toggle: Option<On<bool>>,
    close_parent_on_esc: bool,
    disabled: bool,
    default_open: bool,
    hover_off: bool,
    delay: Option<f64>,
    close_delay: f64,
}

impl SubCtl {
    fn hover_on(&self) -> bool {
        !self.hover_off
    }

    fn open_delay(&self) -> f64 {
        self.delay.unwrap_or(SUBMENU_DELAY)
    }
}

/// One command of a [`Dropdown`].
pub struct DropdownItem {
    label: String,
    leading: Option<El>,
    body: Option<El>,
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
            body: None,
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

    /// Shows `e` in place of the label, which stays the item's name for screen readers.
    pub(crate) fn body(mut self, e: El) -> Self {
        self.body = Some(e);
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

    /// Draws the label and icon in the danger colour, with a danger-tinted highlight.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Takes no press and reads as disabled to screen readers.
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

pub(crate) type Close = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;
type Highlight = Rc<dyn Fn(StateAccess<'_>, Option<&str>)>;

/// A menu of commands under a trigger.
///
/// Your app keeps whether the menu is open and any result between frames.
///
/// ```
/// # use kumo_rune::{Button, Dropdown, DropdownItem, Theme, Ui};
/// struct App { ui: Ui, open: bool, last: Option<String> }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui), open: false, last: None };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Dropdown::new(&app.ui, "actions", "Actions", app.open)
///     .item(DropdownItem::new("Rename").on_press(|s: &mut App| s.last = Some("Rename".into())))
///     .item(DropdownItem::new("Delete"))
///     .on_open_change(|s: &mut App, open| s.open = open)
///     .build(Button::new("Actions"), k, &mut layer);
/// ```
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
    anchor: Option<Anchor>,
    modal: bool,
    complete: Option<On<bool>>,
    focus_return: Option<String>,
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
            anchor: None,
            modal: true,
            complete: None,
            focus_return: None,
        }
    }

    /// Runs `f` with `true` when the opening motion ends, and with `false` when the closing motion ends.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.complete = Some(on(f));
        self
    }

    /// Places the menu next to another element (by key) or a rect `[x, y, width, height]` instead of its trigger.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = Some(anchor.into());
        self
    }

    /// Moves focus to the element with this key when the menu closes, instead of to the trigger.
    /// If no element has the key, focus goes to the trigger.
    pub fn final_focus(mut self, key: impl Into<String>) -> Self {
        self.focus_return = Some(key.into());
        self
    }

    /// Blocks pointer input outside the open menu when `true`, the default. A menu opened by hover is never modal.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Sets the side and align together. Bottom end by default.
    pub fn placement(mut self, placement: Placement) -> Self {
        let (side, align) = placement.split();
        self.side = side;
        self.align = align;
        self
    }

    /// The side the popup opens on. Bottom by default.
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

    pub(crate) fn header(mut self, content: El, height: f32) -> Self {
        self.entries.push(Entry::Header { content, height });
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
        let curve = Curve::tween_proportional(POPUP, EASE);
        let content_key = headless::content_key(&key);
        let anchor_key = headless::trigger_key(&key);
        let lens = Rc::clone(&self.ui.lens);
        let mem_ref = self.ui.menus.get(&key);
        let visible = self.ui.is_visible(&key);
        let highlight = self.highlight.clone();
        let app_open = self.open && visible;
        let hover_opened = mem_ref.is_some_and(|m| m.hover.opened);
        let open = (self.open || hover_opened) && visible;
        let by_keys = mem_ref.is_some_and(|m| m.by_keys);
        let closed_by_keys = mem_ref.is_some_and(|m| m.closed_by_keys);
        let sub_closed_by_keys = mem_ref.is_some_and(|m| m.sub_closed_by_keys);
        let trigger_rect = mem_ref.and_then(|m| m.trigger_rect);
        let anchor_rect = mem_ref.and_then(|m| m.anchor_rect);
        let popup_rect = mem_ref.and_then(|m| m.popup_rect);
        let window = mem_ref.and_then(|m| m.window).or_else(rune::memo::window_size);
        let enter: Anim = if open && by_keys { Anim::INSTANT } else { curve };
        // A menu whose trigger scrolled out of view closes at once; the other motion of that step keeps its own.
        let exit: Anim = if !open && (closed_by_keys || !visible) { Anim::INSTANT } else { curve };
        let first_id = first_id(&self.entries);
        let last_id = interactive_count(&self.entries).checked_sub(1).map(|at| at.to_string());
        let default_sub = default_sub_id(&self.entries);
        let placed = anchor_rect.or(trigger_rect);
        let placement = Placement::from_parts(self.side, self.align);
        let (margin, w_est, h_est, fp, side, align) = if open || self.open_on_hover {
            let height_est = estimate_height(&self.entries);
            let room = placed
                .zip(window)
                .map(|([_, y, _, h], (_, wh))| (y - self.side_offset - 5.0).max(wh - y - h - self.side_offset - 5.0));
            let margin = if room.is_some_and(|room| height_est > room) { 4.5 } else { 5.0 };
            let w_est = popup_rect.map(|r| r[2]).unwrap_or(144.0);
            let h_est = popup_rect.map(|r| r[3]).unwrap_or(height_est);
            let fp = FloatingPlacement::new(placement).gap(self.side_offset).margin(margin);
            let resolved = placed.zip(window).map(|(a, win)| fp.compute(edges(a), (w_est, h_est), win));
            let (side, align) = resolved.map_or((self.side, self.align), |r| (r.side, r.align));
            (margin, w_est, h_est, fp, side, align)
        } else {
            (
                5.0,
                144.0,
                0.0,
                FloatingPlacement::new(placement).gap(self.side_offset).margin(5.0),
                self.side,
                self.align,
            )
        };
        let _ = margin;
        let toggle = self.toggle.clone();
        let complete = self.complete.clone();
        let sub_reports: SubReports = Rc::new(RefCell::new(Vec::new()));
        let focus_return = self.focus_return.clone();
        let close = closer(
            toggle.as_ref(),
            complete.as_ref(),
            &sub_reports,
            &lens,
            &key,
            &anchor_key,
            focus_return.as_deref(),
            false,
            highlight.clone(),
        );
        let escape_close = closer(
            toggle.as_ref(),
            complete.as_ref(),
            &sub_reports,
            &lens,
            &key,
            &anchor_key,
            focus_return.as_deref(),
            true,
            highlight.clone(),
        );

        // Measures the window while open or hoverable so placement knows the viewport bounds.
        if open || self.open_on_hover {
            let bounds_key = format!("{key}-bounds");
            let (bl, bk, bb) = (Rc::clone(&lens), key.clone(), bounds_key.clone());
            layer.push(el().key(bounds_key).absolute(0.0, 0.0).w_full().h_full().inert().a11y_hidden().on_layout_any(
                move |_, tx| {
                    let (lens, key, bounds) = (Rc::clone(&bl), bk.clone(), bb.clone());
                    tx.read_layout_erased(bounds, move |s, rect, tx| {
                        let mut changed = false;
                        if let Some(r) = rect {
                            let slot = &mut (lens)(s).menus.entry(key.clone()).or_default().window;
                            if *slot != Some((r[2], r[3])) {
                                *slot = Some((r[2], r[3]));
                                changed = true;
                            }
                        }
                        if !open || !changed {
                            tx.live_only();
                        }
                    });
                    tx.live_only();
                },
            ));
        }

        let mut trig = trigger.into_trigger(k).focusable(true).press_on_down().press_on_return();
        let wants_open = self.open;
        let visibility = {
            let (lens, key) = (Rc::clone(&lens), key.clone());
            BoolHandler::from_erased(move |s, on, tx| {
                let ui = lens(s);
                let active = wants_open || ui.menus.get(&key).is_some_and(|m| m.hover.opened);
                let changed = ui.set_visible(&key, on);
                if !(active && changed) {
                    tx.live_only();
                }
            })
        };
        trig = pass_focus_on(trig.on_visible_handler(visibility), self.ui);
        let (tl, tk, ta) = (Rc::clone(&lens), key.clone(), anchor_key.clone());
        let target = self.anchor.clone();
        trig = trig.on_layout_any(move |_, tx| {
            let (lens, key, anchor) = (Rc::clone(&tl), tk.clone(), ta.clone());
            tx.read_layout_erased(anchor.clone(), {
                let (lens, key) = (Rc::clone(&lens), key.clone());
                move |s, rect, tx| {
                    let mut changed = false;
                    if let Some(r) = rect {
                        let slot = &mut (lens)(s).menus.entry(key.clone()).or_default().trigger_rect;
                        if *slot != Some(r) {
                            *slot = Some(r);
                            changed = true;
                        }
                    }
                    if !open || !changed {
                        tx.live_only();
                    }
                }
            });
            if let Some(target) = &target {
                track_anchor(target, &lens, &key, &anchor, open, tx, |m| &mut m.anchor_rect);
            }
            tx.live_only();
        });

        let w = MenuBuild {
            key: &key,
            content: &content_key,
            lens: &lens,
            toggle: toggle.as_ref(),
            complete: complete.as_ref(),
            sub_reports: &sub_reports,
            close: close.as_ref(),
            escape_close: escape_close.as_ref(),
            app_open,
            open,
            open_on_hover: self.open_on_hover,
            delay: self.delay,
            close_delay: self.close_delay,
            side,
            default_sub: default_sub.as_deref(),
            first_id: first_id.as_deref(),
            last_id: last_id.as_deref(),
        };
        trig = wire_keys(wire_press(wire_hover(trig, &w), &w), &w);

        let mut pop = headless::Popover::new(key.clone())
            .open(open)
            .role("menu")
            .label(self.label)
            .has_popup(Some(HasPopup::Menu))
            .modal(false)
            .floating(fp.clone());
        if let Some(target) = self.anchor.clone() {
            pop = pop.wrap_anchored(move |el| anchored_to(&fp, el, &target));
        }
        // While the menu is open, only a submenu can leave the holder.
        let exit_by_key = if open { sub_closed_by_keys } else { closed_by_keys || !visible };
        let mut popup: Vec<El> = Vec::new();
        if open {
            let memory = mem_ref.cloned().unwrap_or_default();
            let default_target = if memory.by_keys && memory.active.is_none() {
                if memory.from_up { last_id.clone() } else { first_id.clone() }
            } else {
                None
            };
            let ctx = Ctx {
                lens: &lens,
                top_key: &key,
                memory: &memory,
                close: close.as_ref(),
                escape_close: escape_close.as_ref(),
                k,
                in_sub: false,
                default_target: default_target.as_deref(),
                highlight_on_hover: self.highlight_on_hover,
                highlight: highlight.clone(),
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
            *sub_reports.borrow_mut() =
                sub_triggers.iter().map(|(_, id, _, c)| (id.clone(), c.toggle.clone(), c.complete.clone())).collect();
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
                tx.read_layout_erased(content, move |s, rect, tx| {
                    let mut changed = false;
                    if let Some(r) = rect {
                        let mem = (lens)(s).menus.entry(key.clone()).or_default();
                        if mem.popup_rect != Some(r) {
                            mem.popup_rect = Some(r);
                            changed = true;
                        }
                    }
                    if !changed {
                        tx.live_only();
                    }
                });
                tx.live_only();
            });
            let (ox, oy) = origin(side, align, self.side_offset, w_est, h_est);
            surface = popup_motion(surface.origin(ox, oy), 0.95, enter, exit);
            let (dx, dy) = cross_offset(side, align, self.align_offset);
            let surface = if dx != 0.0 || dy != 0.0 { surface.offset(dx, dy) } else { surface };
            let surface = watch_window(surface, pointer_watcher(&lens, &key, close.clone(), side, self.close_delay));
            if self.modal && !self.open_on_hover {
                popup.extend(shield(&anchor_key, memory.trigger_rect, window));
            }
            popup.extend(hover_mounts(
                &lens,
                &key,
                toggle.as_ref(),
                &content_key,
                close.as_ref(),
                &memory,
                self.ui.now,
            ));
            pop = pop.content(surface);
            if let Some(close) = &close {
                trig = drag_from_trigger(trig, &lens, &key, items, close);
            }
            let anchor =
                pop.trigger(trig).build(&mut popup).children(settled(&key, open, enter, exit, self.complete.as_ref()));
            if memory.sub.id.is_some() && memory.sub.hovered {
                let holes: Vec<[f32; 4]> = [memory.trigger_rect, memory.sub_rect()].into_iter().flatten().collect();
                popup.extend(shield_holes(&anchor_key, &holes, window));
            }
            popup.append(&mut sub_layers);
            // A page or a dialog that goes away takes the holder with it, so the holder leaves as the popup does.
            let leave = match (memory.popup_rect, window) {
                (Some([x, y, w, h]), Some((ww, wh))) if ww > 0.0 && wh > 0.0 => {
                    Some(HolderLeave { scale: 0.95, origin: [(x + ox * w) / ww, (y + oy * h) / wh], curve })
                }
                _ => None,
            };
            let holder = popup_holder(&key, exit_by_key, leave, popup);
            layer.push(holder.data(Beneath(anchor_key.clone())));
            return anchor;
        }
        if let Some(close) = &close {
            trig = drag_from_trigger(trig, &lens, &key, Vec::new(), close);
        }
        let anchor =
            pop.trigger(trig).build(&mut popup).children(settled(&key, open, enter, exit, self.complete.as_ref()));
        layer.push(popup_holder(&key, exit_by_key, None, popup).data(Beneath(anchor_key.clone())));
        anchor
    }
}

/// The shared settings of the trigger handlers.
struct MenuBuild<'a> {
    key: &'a str,
    content: &'a str,
    lens: &'a Lens<Ui>,
    toggle: Option<&'a On<bool>>,
    complete: Option<&'a On<bool>>,
    sub_reports: &'a SubReports,
    close: Option<&'a Close>,
    escape_close: Option<&'a Close>,
    app_open: bool,
    open: bool,
    open_on_hover: bool,
    delay: f64,
    close_delay: f64,
    side: Side,
    default_sub: Option<&'a str>,
    first_id: Option<&'a str>,
    last_id: Option<&'a str>,
}

fn wire_press(trig: El, w: &MenuBuild<'_>) -> El {
    let Some(toggle) = w.toggle.cloned() else { return trig };
    let complete = w.complete.cloned();
    let sub_reports = Rc::clone(w.sub_reports);
    let (lens, key, content) = (Rc::clone(w.lens), w.key.to_owned(), w.content.to_owned());
    let (first, def, pressed) =
        (w.first_id.map(|id| format!("{content}-item-{id}")), w.default_sub.map(str::to_owned), w.app_open);
    trig.on_press(TxHandler::from_erased(move |mut s, tx| {
        let by_keys = tx.by_keys();
        let (stick, was_open, open_sub) = {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            (m.sticky_hover(tx.clock()), pressed || m.hover.opened, m.sub.reported.clone())
        };
        if stick {
            (lens)(s.reborrow()).menus.entry(key.clone()).or_default().forget_hover();
            toggle(true).call(s, tx);
            return;
        }
        {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            m.reset_open(by_keys, false, tx.clock(), (!was_open).then_some(def.as_deref()).flatten());
            if was_open {
                m.hover.suppressed = true;
            }
            if was_open {
                m.by_keys = false;
                m.closed_by_keys = by_keys;
            }
        }
        if !was_open {
            let target = def.as_ref().map(|id| format!("{content}-item-{id}")).unwrap_or_else(|| {
                if by_keys { first.clone().unwrap_or_else(|| content.clone()) } else { content.clone() }
            });
            tx.focus_when_shown(target, by_keys);
        }
        if was_open {
            report_closed_sub(&sub_reports, open_sub, s.reborrow(), tx);
        }
        if tx.by_keys() {
            settle_at_once(!was_open, Some(&toggle), complete.as_ref(), s, tx);
        } else {
            toggle(!was_open).call(s, tx);
        }
    }))
}

fn wire_keys(trig: El, w: &MenuBuild<'_>) -> El {
    let Some(toggle) = w.toggle.cloned() else { return trig };
    let complete = w.complete.cloned();
    let (lens, key, prefix, open, esc) =
        (Rc::clone(w.lens), w.key.to_owned(), w.content.to_owned(), w.open, w.escape_close.cloned());
    let (first, last, def) =
        (w.first_id.map(str::to_owned), w.last_id.map(str::to_owned), w.default_sub.map(str::to_owned));
    trig.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
        if open {
            let Some(esc) = esc.as_ref().filter(|_| matches!(ev.key, Key::Escape)) else { return false };
            esc(s, tx);
            return true;
        }
        let up = match ev.key {
            Key::Down => false,
            Key::Up => true,
            _ => return false,
        };
        let target = def.clone().or_else(|| if up { last.clone() } else { first.clone() });
        {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            m.reset_open(true, up, tx.clock(), def.as_deref());
        }
        settle_at_once(true, Some(&toggle), complete.as_ref(), s.reborrow(), tx);
        if let Some(id) = target {
            tx.focus_when_shown(format!("{prefix}-item-{id}"), true);
        }
        true
    }))
}

fn wire_hover(mut trig: El, w: &MenuBuild<'_>) -> El {
    if !w.open_on_hover {
        return trig;
    }
    let (lens, key, delay, open) = (Rc::clone(w.lens), w.key.to_owned(), w.delay, w.open);
    trig = trig.on_pointer_move_local_handler(PointerHandler::from_erased(move |mut s, p, tx: &mut Tx| {
        let at = [p.window_x, p.window_y];
        let due = (lens)(s.reborrow()).menus.entry(key.clone()).or_default().pointer_moved(at, tx.clock(), delay, open);
        match due {
            Some(due) => tx.wake_at(due),
            None => tx.live_only(),
        }
    }));
    let (hl, hk, hclose, side, cd) = (Rc::clone(w.lens), w.key.to_owned(), w.close.cloned(), w.side, w.close_delay);
    trig.on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
        if on {
            let m = (hl)(s.reborrow()).menus.entry(hk.clone()).or_default();
            m.hover.suppressed = false;
            m.hover.reach.back();
            tx.live_only();
            return;
        }
        let leave = {
            let m = (hl)(s.reborrow()).menus.entry(hk.clone()).or_default();
            m.hover.suppressed = false;
            m.trigger_left(tx.clock(), side, cd)
        };
        match leave {
            Some(leave) => {
                perform_leave(leave, s, tx, |s, tx| close_root(hclose.as_ref(), &hl, &hk, s, tx));
            }
            None => tx.live_only(),
        }
    }))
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
        let memory = {
            let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
            m.ring = true;
            m.clone()
        };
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
                let was_open = {
                    let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
                    m.right_sub(id, ctl.open, ctl.close_delay)
                };
                if !was_open {
                    report_sub_at_once(&self.lens, &self.key, id, true, ctl, s.reborrow(), tx);
                }
                if let Some(first) = first {
                    tx.focus_when_shown(first.clone(), true);
                }
                true
            }
            Key::Up | Key::Down if memory.sub.id.is_some() && !self.focus_in_submenu(tx) => {
                let sub = memory.sub.id.clone().unwrap_or_default();
                let found = self.sub_triggers.iter().find(|(_, id, _, _)| *id == sub).map(|(_, _, _, c)| c.clone());
                let was_open = found.as_ref().is_some_and(|c| c.open.unwrap_or(true));
                (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default().close_sub();
                if let (true, Some(ctl)) = (was_open, found) {
                    report_sub(&self.lens, &self.key, &sub, false, ctl.toggle.as_ref(), s.reborrow(), tx);
                }
                false
            }
            Key::Left | Key::Escape if memory.sub.id.is_some() => {
                let sub = memory.sub.id.clone().unwrap_or_default();
                let found = self
                    .sub_triggers
                    .iter()
                    .find(|(_, id, _, _)| *id == sub)
                    .map(|(k, _, _, c)| (k.clone(), c.clone()));
                if matches!(ev.key, Key::Escape)
                    && found.as_ref().is_some_and(|(_, c)| c.close_parent_on_esc)
                    && let Some(close) = &self.escape_close
                {
                    close(s, tx);
                    return true;
                }
                let was_open = found.as_ref().is_some_and(|(_, c)| c.open.unwrap_or(true));
                {
                    let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
                    m.close_sub_key(&sub);
                }
                if let Some((trigger_key, ctl)) = found {
                    if was_open {
                        report_sub_at_once(&self.lens, &self.key, &sub, false, &ctl, s.reborrow(), tx);
                    }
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

    /// Whether the focused row belongs to the open submenu, whose rows have keys under `{menu}-sub-`.
    fn focus_in_submenu(&self, tx: &Tx) -> bool {
        tx.focused().is_some_and(|f| f.contains(&format!("{}-sub-", self.key)))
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

/// Takes the pointer from everything around `hole`, so that only the open menu and its trigger react to it. The press
/// that closes the menu does nothing else. `trigger` is the key of the menu's trigger.
fn shield(trigger: &str, hole: Option<[f32; 4]>, window: Option<(f32, f32)>) -> Vec<El> {
    let part = || {
        let e = el().role("presentation").unselectable().hit().data(Beneath(trigger.to_owned()));
        e.on_press(TxHandler::any(|_| {})).focusable(false)
    };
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

/// Blocks the window except `holes`. The trigger is one hole, so a press on it still reaches the trigger.
fn shield_holes(trigger: &str, holes: &[[f32; 4]], window: Option<(f32, f32)>) -> Vec<El> {
    let part = || {
        let e = el().role("presentation").unselectable().hit().data(Beneath(trigger.to_owned()));
        e.on_press(TxHandler::any(|_| {})).focusable(false)
    };
    let Some((ww, wh)) = window else {
        return vec![part().absolute(0.0, 0.0).w_full().h_full()];
    };
    let mut ys = vec![0.0, wh];
    for [_, y, _, h] in holes {
        ys.push(y.clamp(0.0, wh));
        ys.push((y + h).clamp(0.0, wh));
    }
    ys.sort_by(f32::total_cmp);
    let mut out = Vec::new();
    for band in ys.windows(2) {
        let (y0, y1) = (band[0], band[1]);
        if y1 <= y0 {
            continue;
        }
        let mut cut: Vec<(f32, f32)> =
            holes.iter().filter(|[_, y, _, h]| *y < y1 && y + h > y0).map(|[x, _, w, _]| (*x, x + w)).collect();
        cut.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut left = 0.0_f32;
        let mut free = Vec::new();
        for (a, b) in cut {
            if a > left {
                free.push((left, a));
            }
            left = left.max(b);
        }
        if left < ww {
            free.push((left, ww));
        }
        out.extend(free.into_iter().map(|(a, b)| part().absolute(a, y0).w(b - a).h(y1 - y0)));
    }
    out
}

/// Closes the menu when a press lands outside it and its trigger.
fn close_outside(surface: El, lens: &Lens<Ui>, key: &str, close: &Close) -> El {
    let (outside_lens, outside_key) = (Rc::clone(lens), key.to_owned());
    let close = Rc::clone(close);
    close_on_outside_press(
        surface,
        move |mut s, at| !outside_lens(s.reborrow()).menus.entry(outside_key.clone()).or_default().covers(at),
        move |s, tx| close(s, tx),
    )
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
        let menu = if m.sub.panel.is_some_and(|(r, _)| m.sub.id.is_some() && inside(at, r)) {
            format!("{key}-sub-{}", m.sub.id.clone().unwrap_or_default())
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
pub(super) fn row_key(menu: &str, path: &str) -> Option<String> {
    let start = format!("{menu}-item-");
    path.split('/').find(|part| part.starts_with(&start)).map(str::to_owned)
}

struct Ctx<'a> {
    lens: &'a Lens<Ui>,
    top_key: &'a str,
    memory: &'a MenuMemory,
    close: Option<&'a Close>,
    escape_close: Option<&'a Close>,
    k: &'a Theme,
    in_sub: bool,
    default_target: Option<&'a str>,
    highlight_on_hover: bool,
    highlight: Option<Highlight>,
}

impl Ctx<'_> {
    /// Marks the row highlighted on press and calls on_item_highlighted when the highlight moves to it.
    fn lit_handler(&self, row: &str, label: &str) -> impl Fn(StateAccess<'_>, &mut Tx) + 'static {
        let (lens, key, row, label, cb) =
            (Rc::clone(self.lens), self.top_key.to_owned(), row.to_owned(), label.to_owned(), self.highlight.clone());
        move |mut s, _| {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            if m.lit.as_deref() != Some(row.as_str()) {
                m.lit = Some(row.clone());
                if let Some(h) = &cb {
                    h(s.reborrow(), Some(label.as_str()));
                }
            }
        }
    }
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
            Entry::Header { content, .. } => rows.push(content),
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
                let mi = if item.disabled { mi.disabled(true) } else { mi };
                let mut e = mi.build_menu_item(key_el.clone(), active).position_in_set(at, count).press_on_return();
                let label = item.label.clone();
                if item.disabled {
                    rows.push(track_focus(e, ctx, &key_el, &id, &label, None));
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
                let mark = ctx.lit_handler(&key_el, &label);
                let press = TxHandler::from_erased(move |mut s, tx| {
                    mark(s.reborrow(), tx);
                    if let Some(close) = &close {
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
                    let mi = if item.disabled { mi.disabled(true) } else { mi };
                    let mut e = mi
                        .radio(item.selected)
                        .build_menu_item(key_el.clone(), active)
                        .position_in_set(at, count)
                        .press_on_return();
                    let label = item.label.clone();
                    if item.disabled {
                        e = track_focus(e, ctx, &key_el, &id, &label, None);
                    } else {
                        e = bind_hover(e, ctx, prefix, &id, &label, None);
                        let close = if item.close_on_click == Some(true) { ctx.close.cloned() } else { None };
                        let press = item.press.clone();
                        if close.is_some() || press.is_some() || !ctx.highlight_on_hover {
                            let mark = ctx.lit_handler(&key_el, &label);
                            let wrapped = TxHandler::from_erased(move |mut s, tx| {
                                mark(s.reborrow(), tx);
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
                let Submenu { entries, ctl } = content;
                let mut trigger = trigger;
                if ctl.disabled {
                    trigger.disabled = true;
                }
                let id = at.to_string();
                at += 1;
                let memory_open = !ctx.in_sub && ctx.memory.sub.id.as_deref() == Some(id.as_str());
                let is_open = ctl.open.unwrap_or(memory_open);
                let active = is_active(ctx, &id, at - 1);
                let key_el = format!("{prefix}-item-{id}");
                let lit = ctx.memory.lit.as_ref() == Some(&key_el);
                let visual = subtrigger_visual(&trigger, iconed, lit, is_open, ctx.k);
                let mi = headless::MenuItem::new(id.clone(), trigger.label.clone())
                    .has_popup(HasPopup::Menu)
                    .expanded(is_open)
                    .visual(visual);
                let mi = if trigger.disabled { mi.disabled(true) } else { mi };
                let mut e = mi.build_menu_item(key_el.clone(), active).position_in_set(at, count).press_on_return();
                let label = trigger.label.clone();
                if trigger.disabled {
                    rows.push(track_focus(e, ctx, &key_el, &id, &label, None));
                    continue;
                }
                let reported = ctx.memory.sub.reported.as_deref() == Some(id.as_str());
                if memory_open != reported {
                    sub_layers.push(sub_sync_el(ctx.lens, ctx.top_key, prefix, &id, memory_open, ctl.toggle.clone()));
                }
                let first_id = first_id(&entries);
                let (rl, rk, rkey, rid) = (Rc::clone(ctx.lens), ctx.top_key.to_owned(), key_el.clone(), id.clone());
                e = e.on_layout_any(move |_, tx| {
                    let (lens, key, element, id) = (Rc::clone(&rl), rk.clone(), rkey.clone(), rid.clone());
                    tx.read_layout_erased(element, move |s, rect, tx| {
                        let mut changed = false;
                        if let Some(r) = rect {
                            let rects = &mut (lens)(s).menus.entry(key.clone()).or_default().sub_rects;
                            if rects.get(&id) != Some(&r) {
                                rects.insert(id, r);
                                changed = true;
                            }
                        }
                        if !changed {
                            tx.live_only();
                        }
                    });
                    tx.live_only();
                });
                let sub_host = format!("{}-sub-{id}", ctx.top_key);
                let curve = Curve::tween_proportional(POPUP, EASE);
                let sub_enter: Anim = if is_open && ctx.memory.sub_opened_by_keys { Anim::INSTANT } else { curve };
                let sub_exit: Anim = if !is_open && ctx.memory.sub_closed_by_keys { Anim::INSTANT } else { curve };
                e = e.children(settled(&sub_host, memory_open, sub_enter, sub_exit, ctl.complete.as_ref()));
                e = bind_hover(e, ctx, prefix, &id, &label, Some(&ctl));
                let sub_key = format!("{}-sub-{id}", ctx.top_key);
                let first_key = first_id.clone().map(|f| format!("{sub_key}-item-{f}"));
                let (lens, top_key, sub_id, first) =
                    (Rc::clone(ctx.lens), ctx.top_key.to_owned(), id.clone(), first_key.clone());
                let mark = ctx.lit_handler(&key_el, &label);
                let p_ctl = ctl.clone();
                e = e.on_press(TxHandler::from_erased(move |mut s, tx| {
                    let by_keys = tx.by_keys();
                    mark(s.reborrow(), tx);
                    // A hover menu opens its submenu by hover, so a mouse press on the row changes nothing, as in Kumo.
                    // Touch and keys still open it. The row keeps its highlight either way.
                    if p_ctl.hover_on() && !by_keys && !tx.touch_tap() {
                        return;
                    }
                    let (was_open, now_open) = {
                        let m = (lens)(s.reborrow()).menus.entry(top_key.clone()).or_default();
                        let (was, now) =
                            m.toggle_sub(&sub_id, p_ctl.open, by_keys, !p_ctl.hover_on(), p_ctl.close_delay);
                        (was, now)
                    };
                    if now_open != was_open && by_keys {
                        report_sub_at_once(&lens, &top_key, &sub_id, now_open, &p_ctl, s.reborrow(), tx);
                    } else if now_open != was_open {
                        report_sub(&lens, &top_key, &sub_id, now_open, p_ctl.toggle.as_ref(), s.reborrow(), tx);
                    }
                    if by_keys && let Some(first) = first.as_ref().filter(|_| now_open && !was_open) {
                        tx.focus_when_shown(first.clone(), true);
                    }
                }));
                if is_open {
                    submenu_popup(ctx, &sub_key, &key_el, &id, entries, sub_layers, wires, &ctl, (sub_enter, sub_exit));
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
    motion: (Anim, Anim),
) {
    let iconed = has_icons(&entries);
    let count = interactive_count(&entries);
    let height = estimate_height(&entries);
    let sub_ctx = Ctx {
        lens: ctx.lens,
        top_key: ctx.top_key,
        memory: ctx.memory,
        close: ctx.close,
        escape_close: ctx.escape_close,
        k: ctx.k,
        in_sub: true,
        default_target: None,
        highlight_on_hover: ctx.highlight_on_hover,
        highlight: None,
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
    let (s_ctl, root_trig) = (ctl.clone(), headless::trigger_key(ctx.top_key));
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
                let (was_open, natural) = {
                    let m = (lens)(s.reborrow()).menus.entry(top_key.clone()).or_default();
                    let open = s_ctl.open.unwrap_or(m.sub.id.as_deref() == Some(key_sub_id.as_str()));
                    let natural = m.sub.natural;
                    m.close_sub_key(&key_sub_id);
                    (open, natural)
                };
                if was_open {
                    report_sub_at_once(&lens, &top_key, &key_sub_id, false, &s_ctl, s.reborrow(), tx);
                }
                tx.focus(if natural { trig.clone() } else { root_trig.clone() }, true);
                true
            }
            _ => false,
        }
    }));
    let (w_est, h_est) = (144.0, height);
    let placed = ctx.memory.sub.anchor_rect.or(ctx.memory.sub_rect());
    let resolved = placed.zip(ctx.memory.window).map(|(a, win)| {
        FloatingPlacement::new(Placement::RightStart).gap(2.0).margin(5.0).compute(edges(a), (w_est, h_est), win)
    });
    let side = resolved.map_or(Side::Right, |r| r.side);
    let align = resolved.map_or(Align::Start, |r| r.align);
    let vertical = matches!(side, Side::Top | Side::Bottom);
    let gap = if vertical { 8.0 } else { 2.0 };
    let align_offset = if vertical { 0.0 } else { -6.0 };
    let placement = resolved.map_or(Placement::RightStart, |r| r.placement);
    let (ox, oy) = origin(side, align, gap, w_est, h_est);
    surface = popup_motion(surface.origin(ox, oy), 0.95, motion.0, motion.1);
    let (dx, dy) = cross_offset(side, align, align_offset);
    let surface = if dx != 0.0 || dy != 0.0 { surface.offset(dx, dy) } else { surface };
    let (lens, key, content) = (Rc::clone(ctx.lens), ctx.top_key.to_owned(), sub_key.to_owned());
    let target = ctl.anchor.clone().unwrap_or_else(|| Anchor::Key(trigger_key.to_owned()));
    let (tracked, trigger) = (target.clone(), trigger_key.to_owned());
    let surface = surface.on_layout_any(move |_, tx| {
        let (lens, key) = (Rc::clone(&lens), key.clone());
        tx.read_layout_erased(content.clone(), {
            let (lens, key) = (Rc::clone(&lens), key.clone());
            move |s, rect, tx| {
                let mut changed = false;
                if let Some(mut r) = rect {
                    r[0] += dx;
                    r[1] += dy;
                    let slot = &mut lens(s).menus.entry(key).or_default().sub.panel;
                    if *slot != Some((r, side)) {
                        *slot = Some((r, side));
                        changed = true;
                    }
                }
                if !changed {
                    tx.live_only();
                }
            }
        });
        if tracked != Anchor::Key(trigger.clone()) {
            track_anchor(&tracked, &lens, &key, &trigger, true, tx, |m| &mut m.sub.anchor_rect);
        }
        tx.live_only();
    });
    let panel = anchored_to(&FloatingPlacement::new(placement).gap(gap).margin(5.0), surface, &target);
    sub_layers.push(panel);
}

/// Places `el` against `target`, which replaces the trigger anchor that the popover set on it.
fn anchored_to(placement: &FloatingPlacement, el: El, target: &Anchor) -> El {
    match target {
        Anchor::Key(key) => placement.apply(el, key),
        Anchor::Rect(rect) => placement.apply_rect(el, *rect),
    }
}

/// Keeps the rect of a menu's anchor in `slot` of its memory, so placement follows the anchor.
fn track_anchor(
    target: &Anchor,
    lens: &Lens<Ui>,
    key: &str,
    trigger: &str,
    open: bool,
    tx: &mut Tx,
    slot: fn(&mut MenuMemory) -> &mut Option<[f32; 4]>,
) {
    let (lens, key) = (Rc::clone(lens), key.to_owned());
    match target {
        Anchor::Key(other) => tx.read_layout_erased(other.clone(), move |s, rect, tx| {
            let mut changed = false;
            if let Some(r) = rect {
                let dst = slot(lens(s).menus.entry(key.clone()).or_default());
                if *dst != Some(r) {
                    *dst = Some(r);
                    changed = true;
                }
            }
            if !open || !changed {
                tx.live_only();
            }
        }),
        Anchor::Rect(rect) => {
            let rect = *rect;
            tx.read_layout_erased(trigger.to_owned(), move |s, _, tx| {
                let dst = slot(lens(s).menus.entry(key.clone()).or_default());
                let changed = *dst != Some(rect);
                if changed {
                    *dst = Some(rect);
                }
                if !open || !changed {
                    tx.live_only();
                }
            });
        }
    }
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
    let timing = sub.map(|c| (c.hover_on(), c.open_delay(), c.close_delay));
    let (lens, key, menu, id, in_sub, hover_on, cb) = (
        Rc::clone(ctx.lens),
        ctx.top_key.to_owned(),
        menu.to_owned(),
        id.to_owned(),
        ctx.in_sub,
        ctx.highlight_on_hover,
        ctx.highlight.clone(),
    );
    e.on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
        let row_ref = Row { id: &id, row: &row, in_sub, opens_sub };
        let res = {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            let ring = m.ring;
            if on {
                let due = m.row_enter(row_ref, hover_on, timing, tx.clock());
                if hover_on {
                    tx.focus(row.clone(), ring);
                }
                if let Some(due) = due {
                    tx.wake_at(due);
                }
                None
            } else {
                let over_row = tx.hovered().is_some_and(|k| k.contains("-item-"));
                let res = m.row_leave(row_ref, hover_on, over_row, timing, tx.clock());
                if hover_on {
                    tx.focus(menu.clone(), ring);
                }
                Some(res)
            }
        };
        let Some(res) = res else { return };
        if res.report
            && let Some(h) = &cb
        {
            h(s.reborrow(), None);
        }
        if res.closed {
            let mem = (lens)(s.reborrow()).menus.entry(key.clone()).or_default().clone();
            highlight_under(&mem, &key, tx);
        }
        perform_leave(res.leave, s, tx, |_, _| {});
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
                report = m.lit_entered(&row, &id);
                if m.ring && !tx.focus_visible() {
                    tx.focus(row.clone(), true);
                }
            } else if m.lit.as_ref() == Some(&row) {
                m.lit_left(&row, sub_row.as_ref().is_some_and(|id| m.sub.id.as_deref() == Some(id.as_str())));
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
    let base = row().items_center().gap(8.0).px(8.0).py(6.0).unselectable().radius(6.0).focus_ring(2.0, 0.0, k.brand);
    let mut visual = if item.disabled {
        row_fill(base, lit, highlight, motion)
    } else {
        row_fill_press(base, lit, highlight, k.interact, motion)
    };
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
    let words = item.body.clone().unwrap_or_else(|| say(item.label.clone(), ITEM, ink));
    inner = inner.child(words.a11y_hidden());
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
    let base = row()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .pr(32.0)
        .unselectable()
        .radius(6.0)
        .focus_ring(2.0, 0.0, k.brand);
    let mut visual = if item.disabled {
        row_fill(base, lit || open, k.tint, Anim::INSTANT)
    } else {
        row_fill_press(base, lit || open, k.tint, k.interact, Anim::INSTANT)
    };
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

/// The `onOpenChange` and `onOpenChangeComplete` of a submenu, by its id, for a root close while it is open.
type SubCallbacks = (String, Option<On<bool>>, Option<On<bool>>);
type SubReports = Rc<RefCell<Vec<SubCallbacks>>>;

/// Reports an open submenu's close when its menu closes. Its settled element leaves with the menu, so it cannot report
/// the close itself. The report comes without motion, so the menu's own close motion still plays.
fn report_closed_sub(sub_reports: &SubReports, id: Option<String>, mut s: StateAccess<'_>, tx: &mut Tx) {
    let sub = id.and_then(|id| sub_reports.borrow().iter().find(|(k, _, _)| *k == id).cloned());
    if let Some((_, toggle, done)) = sub {
        if let Some(toggle) = toggle {
            toggle(false).call(s.reborrow(), tx);
        }
        if let Some(done) = done {
            done(false).call(s, tx);
        }
    }
}

/// Closes the menu. A close by keys, or the Escape close, has no motion, so it reports at once.
#[allow(clippy::too_many_arguments)]
fn closer(
    toggle: Option<&On<bool>>,
    complete: Option<&On<bool>>,
    sub_reports: &SubReports,
    lens: &Lens<Ui>,
    key: &str,
    trigger: &str,
    focus_return: Option<&str>,
    instant: bool,
    highlight: Option<Highlight>,
) -> Option<Close> {
    let toggle = toggle?.clone();
    let complete = complete.cloned();
    let sub_reports = Rc::clone(sub_reports);
    let (lens, key, trigger) = (Rc::clone(lens), key.to_owned(), trigger.to_owned());
    let focus_return = focus_return.map(str::to_owned);
    Some(Rc::new(move |mut s, tx| {
        let by_key = instant || tx.by_keys();
        let (was_lit, open_sub, opened_by_keys) = {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            let lit = m.lit.take();
            let open_sub = m.sub.reported.clone();
            let opened_by_keys = m.by_keys;
            m.reset();
            m.closed_by_keys = by_key;
            (lit, open_sub, opened_by_keys)
        };
        if was_lit.is_some()
            && let Some(h) = &highlight
        {
            h(s.reborrow(), None);
        }
        report_closed_sub(&sub_reports, open_sub, s.reborrow(), tx);
        if instant || tx.by_keys() {
            tx.return_focus(focus_return.clone().unwrap_or_else(|| trigger.clone()), true);
            close_at_once(&toggle, complete.as_ref(), s, tx);
        } else {
            if opened_by_keys {
                tx.return_focus(focus_return.clone().unwrap_or_else(|| trigger.clone()), true);
            } else if let Some(target) = &focus_return {
                tx.return_focus(target.clone(), tx.by_keys());
            }
            toggle(false).call(s, tx);
        }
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
            Entry::Header { height, .. } => *height,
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
