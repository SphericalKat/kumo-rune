use std::rc::Rc;
use std::time::Duration;

use rune::{
    Align, BoolHandler, El, HasPopup, IconSource, IntoPressHandler, Key, KeyEvent, KeyHandler, ScrollSpec, Side,
    StateAccess, TextStyle, Tx, TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement};

use crate::base::{On, fade, glyph, on, popup_motion, say};
use crate::popup::menu_surface;
use crate::type_::{BASE, XS, weight};

const ITEM: TextStyle = BASE;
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
#[derive(Default)]
pub struct Submenu {
    entries: Vec<Entry>,
}

impl Submenu {
    pub fn new() -> Submenu {
        Submenu::default()
    }

    pub fn item(mut self, item: DropdownItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// A group label.
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.entries.push(Entry::Label { text: text.into(), inset: false });
        self
    }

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
    Submenu { trigger: DropdownItem, entries: Vec<Entry> },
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
    toggle: Option<On<bool>>,
    press: Option<TxHandler>,
}

impl DropdownItem {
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

    /// Shows a tick after the label.
    pub fn checked(self, checked: bool) -> Self {
        self.selected(checked)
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

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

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
        }
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        let (side, align) = placement.split();
        self.side = side;
        self.align = align;
        self
    }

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

    /// A group label.
    pub fn heading(self, text: impl Into<String>) -> Self {
        self.label(text)
    }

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
        self.entries.push(Entry::Submenu { trigger, entries: content.entries });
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

    pub fn build(self, trigger: impl IntoTrigger, k: &Theme, layer: &mut Vec<El>) -> El {
        let key = self.key.clone();
        let content_key = headless::content_key(&key);
        let anchor_key = headless::trigger_key(&key);
        let lens = Rc::clone(&self.ui.lens);
        let memory = self.ui.menus.get(&key).cloned().unwrap_or_default();
        let visible = self.ui.is_visible(&key);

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
        trig = trig.on_visible_handler(visibility);
        let (tl, tk, ta) = (Rc::clone(&lens), key.clone(), anchor_key.clone());
        trig = trig.on_layout_any(move |_, tx| {
            let (lens, key, anchor) = (Rc::clone(&tl), tk.clone(), ta.clone());
            tx.read_layout_erased(anchor, move |s, rect, _| {
                if let Some(r) = rect {
                    (lens)(s).menus.entry(key.clone()).or_default().trigger_rect = Some(r);
                }
            });
        });

        let ids = enabled_ids(&self.entries);
        let first_id = ids.first().cloned();
        let last_id = ids.last().cloned();
        let open = self.open && visible;
        let toggle = self.toggle.clone();
        if let Some(toggle) = toggle.clone() {
            let (lens_p, key_p, toggle_p) = (Rc::clone(&lens), key.clone(), toggle.clone());
            trig = trig.on_press(TxHandler::from_erased(move |mut s, tx| {
                let by_keys = tx.by_keys() || tx.focus_visible();
                {
                    let m = (lens_p)(s.reborrow()).menus.entry(key_p.clone()).or_default();
                    m.by_keys = by_keys;
                    m.from_up = false;
                    m.active = None;
                    m.sub = None;
                }
                toggle_p(!open).call(s, tx);
            }));

            let (lens_k, key_k, prefix) = (Rc::clone(&lens), key.clone(), content_key.clone());
            let (first, last, toggle_k) = (first_id.clone(), last_id.clone(), toggle.clone());
            trig = trig.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                if open {
                    return false;
                }
                let up = match &ev.key {
                    Key::Down => false,
                    Key::Up => true,
                    _ => return false,
                };
                let target = if up { last.clone() } else { first.clone() };
                {
                    let m = (lens_k)(s.reborrow()).menus.entry(key_k.clone()).or_default();
                    m.by_keys = true;
                    m.from_up = up;
                    m.active = None;
                    m.sub = None;
                }
                toggle_k(true).call(s.reborrow(), tx);
                if let Some(id) = target {
                    tx.focus_when_shown(format!("{prefix}-item-{id}"), true);
                }
                true
            }));
        }

        let close = closer(toggle.as_ref(), &lens, &key, &anchor_key, false);
        let escape_close = closer(toggle.as_ref(), &lens, &key, &anchor_key, true);
        let mut pop = headless::Popover::new(key.clone())
            .open(open)
            .role("menu")
            .label(self.label)
            .has_popup(Some(HasPopup::Menu))
            .trigger(trig)
            .floating(
                FloatingPlacement::new(Placement::from_parts(self.side, self.align))
                    .gap(self.side_offset)
                    .margin(5.0)
                    .round(true),
            );
        if let Some(close) = &close {
            let close = Rc::clone(close);
            pop = pop.on_close_handler(TxHandler::from_erased(move |mut s, tx| close(s.reborrow(), tx)));
        }

        if open {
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
                k,
                in_sub: false,
                default_target: default_target.as_deref(),
            };
            let iconed = has_icons(&self.entries);
            let count = interactive_count(&self.entries);
            let height = estimate_height(&self.entries);
            let mut rows = Vec::new();
            let mut sub_layers = Vec::new();
            let mut sub_triggers = Vec::new();
            build_rows(self.entries, &content_key, &ctx, iconed, count, &mut rows, &mut sub_layers, &mut sub_triggers);

            let view = col()
                .w_full()
                .shrink()
                .min_h(0.0)
                .radius(8.0)
                .scroll(ScrollSpec::default())
                .child(col().w_full().padding(6.0).children(rows));
            let mut surface =
                menu_surface(k.control, k).focus_group().focus_group_wrap(true).no_focus_ring().child(view);
            if let Some(width) = self.width {
                surface = surface.w(width);
            }
            if self.match_width {
                let w = memory.trigger_rect.map(|r| r[2]).unwrap_or(0.0);
                if w > 0.0 {
                    surface = surface.w(w).min_w(144.0);
                }
            }
            let keys = Keys { lens: Rc::clone(&lens), key: key.clone(), sub_triggers, close: escape_close };
            surface = surface.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                keys.top_key(s.reborrow(), ev, tx)
            }));
            let (sl, sk, sc) = (Rc::clone(&lens), key.clone(), content_key.clone());
            surface = surface.on_layout_any(move |_, tx| {
                let (lens, key, content) = (Rc::clone(&sl), sk.clone(), sc.clone());
                tx.read_layout_erased(content, move |s, rect, _| {
                    if let Some(r) = rect {
                        (lens)(s).menus.entry(key.clone()).or_default().popup_rect = Some(r);
                    }
                });
            });

            let w_est = memory.popup_rect.map(|r| r[2]).unwrap_or(144.0);
            let h_est = memory.popup_rect.map(|r| r[3]).unwrap_or(height);
            let placement = Placement::from_parts(self.side, self.align);
            let resolved = memory.trigger_rect.zip(memory.window).map(|(a, win)| {
                FloatingPlacement::new(placement).gap(self.side_offset).margin(5.0).round(true).compute(
                    edges(a),
                    (w_est, h_est),
                    win,
                )
            });
            let side = resolved.map_or(self.side, |r| r.side);
            let align = resolved.map_or(self.align, |r| r.align);
            let (ox, oy) = origin(side, align, self.side_offset, w_est, h_est);
            surface = popup_motion(surface.origin(ox, oy), 0.95);
            let (dx, dy) = cross_offset(side, align, self.align_offset);
            let surface = if dx != 0.0 || dy != 0.0 { surface.offset(dx, dy) } else { surface };
            pop = pop.content(surface);
            layer.append(&mut sub_layers);
        }
        pop.build(layer)
    }
}

struct Keys {
    lens: Lens<Ui>,
    key: String,
    sub_triggers: Vec<(String, String, Option<String>)>,
    close: Option<Close>,
}

impl Keys {
    fn top_key(&self, mut s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let memory = (self.lens)(s.reborrow()).menus.get(&self.key).cloned().unwrap_or_default();
        match &ev.key {
            Key::Right => {
                let Some(focused) = tx.focused().map(str::to_owned) else { return false };
                let Some((_, id, first)) =
                    self.sub_triggers.iter().find(|(k, _, _)| *k == focused || focused.ends_with(&format!("/{k}")))
                else {
                    return false;
                };
                {
                    let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
                    m.sub = Some(id.clone());
                    m.active = Some(id.clone());
                    m.by_keys = false;
                }
                if let Some(first) = first {
                    tx.focus_when_shown(first.clone(), true);
                }
                true
            }
            Key::Left => {
                let Some(sub) = memory.sub.clone() else { return false };
                let trigger = self.sub_triggers.iter().find(|(_, id, _)| *id == sub).map(|(k, _, _)| k.clone());
                {
                    let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
                    m.sub = None;
                    m.active = Some(sub);
                }
                if let Some(trigger) = trigger {
                    tx.focus(trigger, true);
                }
                true
            }
            Key::Escape if memory.sub.is_some() => {
                let sub = memory.sub.clone().unwrap_or_default();
                let trigger = self.sub_triggers.iter().find(|(_, id, _)| *id == sub).map(|(k, _, _)| k.clone());
                {
                    let m = (self.lens)(s.reborrow()).menus.entry(self.key.clone()).or_default();
                    m.sub = None;
                    m.active = Some(sub);
                }
                if let Some(trigger) = trigger {
                    tx.focus(trigger, true);
                }
                true
            }
            Key::Escape => {
                if let Some(close) = &self.close {
                    close(s, tx);
                    return true;
                }
                false
            }
            _ => false,
        }
    }
}

struct Ctx<'a> {
    lens: &'a Lens<Ui>,
    top_key: &'a str,
    memory: &'a MenuMemory,
    close: Option<&'a Close>,
    k: &'a Theme,
    in_sub: bool,
    default_target: Option<&'a str>,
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
    sub_triggers: &mut Vec<(String, String, Option<String>)>,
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
                let visual = item_visual(&item, iconed, ctx.k);
                let mut mi =
                    headless::MenuItem::new(id.clone(), item.label.clone()).disabled(item.disabled).visual(visual);
                if let Some(checked) = item.check {
                    mi = mi.checked(checked);
                } else if item.radio {
                    mi = mi.radio(item.selected);
                }
                let mut e = mi.build_menu_item(key_el, active).position_in_set(at, count).press_on_return();
                if item.disabled {
                    rows.push(e);
                    continue;
                }
                e = bind_hover(e, ctx.lens, ctx.top_key, &id, ctx.in_sub);
                let keep_open = item.check.is_some() || item.radio;
                let close = if keep_open { None } else { ctx.close.cloned() };
                let toggle = item.toggle.clone();
                let checked = item.check.unwrap_or(false);
                let press = item.press.clone();
                e = e.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if let Some(close) = &close {
                        close(s.reborrow(), tx);
                    }
                    if let Some(t) = &toggle {
                        t(!checked).call(s.reborrow(), tx);
                    }
                    if let Some(p) = &press {
                        p.call(s, tx);
                    }
                }));
                rows.push(e);
            }
            Entry::RadioGroup(items) => {
                let mut group = col().role("group").w_full();
                for item in items {
                    let id = at.to_string();
                    at += 1;
                    let active = is_active(ctx, &id, at - 1);
                    let key_el = format!("{prefix}-item-{id}");
                    let visual = item_visual(&item, iconed, ctx.k);
                    let mi =
                        headless::MenuItem::new(id.clone(), item.label.clone()).disabled(item.disabled).visual(visual);
                    let mut e = mi
                        .radio(item.selected)
                        .build_menu_item(key_el, active)
                        .position_in_set(at, count)
                        .press_on_return();
                    if !item.disabled {
                        e = bind_hover(e, ctx.lens, ctx.top_key, &id, ctx.in_sub);
                        let press = item.press.clone();
                        e = e.on_press(TxHandler::from_erased(move |s, tx| {
                            if let Some(p) = &press {
                                p.call(s, tx);
                            }
                        }));
                    }
                    group = group.child(e);
                }
                rows.push(group);
            }
            Entry::Submenu { trigger, entries } => {
                let id = at.to_string();
                at += 1;
                let is_open = !ctx.in_sub && ctx.memory.sub.as_deref() == Some(id.as_str());
                let active = is_active(ctx, &id, at - 1);
                let key_el = format!("{prefix}-item-{id}");
                let visual = subtrigger_visual(&trigger, iconed, is_open, ctx.k);
                let mi = headless::MenuItem::new(id.clone(), trigger.label.clone())
                    .disabled(trigger.disabled)
                    .has_popup(HasPopup::Menu)
                    .expanded(is_open)
                    .visual(visual);
                let mut e = mi.build_menu_item(key_el.clone(), active).position_in_set(at, count).press_on_return();
                if trigger.disabled {
                    rows.push(e);
                    continue;
                }
                let first_id = enabled_ids(&entries).first().cloned();
                let (rl, rk, rkey) = (Rc::clone(ctx.lens), ctx.top_key.to_owned(), key_el.clone());
                e = e.on_layout_any(move |_, tx| {
                    let (lens, key, element) = (Rc::clone(&rl), rk.clone(), rkey.clone());
                    tx.read_layout_erased(element, move |s, rect, _| {
                        if let Some(r) = rect {
                            (lens)(s).menus.entry(key.clone()).or_default().sub_rect = Some(r);
                        }
                    });
                });
                let (lens, top_key, sub_id) = (Rc::clone(ctx.lens), ctx.top_key.to_owned(), id.clone());
                e = e.hover_delays(Duration::from_millis(100), Duration::ZERO).on_hover_change_handler(
                    BoolHandler::from_erased(move |mut s, inside, _| {
                        if !inside {
                            return;
                        }
                        let m = (lens)(s.reborrow()).menus.entry(top_key.clone()).or_default();
                        m.active = Some(sub_id.clone());
                        m.sub = Some(sub_id.clone());
                        m.by_keys = false;
                    }),
                );
                let sub_key = format!("{}-sub-{id}", ctx.top_key);
                let first_key = first_id.clone().map(|f| format!("{sub_key}-item-{f}"));
                let (lens, top_key, sub_id, first) =
                    (Rc::clone(ctx.lens), ctx.top_key.to_owned(), id.clone(), first_key.clone());
                e = e.on_press(TxHandler::from_erased(move |mut s, tx| {
                    let by_keys = tx.by_keys() || tx.focus_visible();
                    let now_open = {
                        let m = (lens)(s.reborrow()).menus.entry(top_key.clone()).or_default();
                        let was = m.sub.as_deref() == Some(sub_id.as_str());
                        if was {
                            m.sub = None;
                        } else {
                            m.sub = Some(sub_id.clone());
                            m.active = Some(sub_id.clone());
                        }
                        m.by_keys = false;
                        !was
                    };
                    if now_open
                        && by_keys
                        && let Some(first) = &first
                    {
                        tx.focus_when_shown(first.clone(), true);
                    }
                }));
                if is_open {
                    submenu_popup(ctx, &sub_key, &key_el, &id, entries, sub_layers, sub_triggers);
                }
                sub_triggers.push((key_el, id, first_key));
                rows.push(e);
            }
        }
    }
}

fn submenu_popup(
    ctx: &Ctx<'_>,
    sub_key: &str,
    trigger_key: &str,
    sub_id: &str,
    entries: Vec<Entry>,
    sub_layers: &mut Vec<El>,
    sub_triggers: &mut Vec<(String, String, Option<String>)>,
) {
    let iconed = has_icons(&entries);
    let count = interactive_count(&entries);
    let height = estimate_height(&entries);
    let sub_ctx = Ctx {
        lens: ctx.lens,
        top_key: ctx.top_key,
        memory: ctx.memory,
        close: ctx.close,
        k: ctx.k,
        in_sub: true,
        default_target: None,
    };
    let mut rows = Vec::new();
    let mut nested = Vec::new();
    build_rows(entries, sub_key, &sub_ctx, iconed, count, &mut rows, &mut nested, sub_triggers);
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
        .no_focus_ring()
        .child(view)
        .key(sub_key.to_owned())
        .role("menu");
    let (lens, top_key, sub_id, trig) =
        (Rc::clone(ctx.lens), ctx.top_key.to_owned(), sub_id.to_owned(), trigger_key.to_owned());
    surface = surface.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| match &ev.key {
        Key::Left | Key::Escape => {
            {
                let m = (lens)(s.reborrow()).menus.entry(top_key.clone()).or_default();
                if m.sub.as_deref() == Some(sub_id.as_str()) {
                    m.sub = None;
                }
                m.active = Some(sub_id.clone());
            }
            tx.focus(trig.clone(), true);
            true
        }
        _ => false,
    }));
    let (sl, sk, ss) = (Rc::clone(ctx.lens), ctx.top_key.to_owned(), sub_key.to_owned());
    surface = surface.on_layout_any(move |_, tx| {
        let (lens, key, content) = (Rc::clone(&sl), sk.clone(), ss.clone());
        tx.read_layout_erased(content, move |s, rect, _| {
            if let Some(r) = rect {
                let m = (lens)(s).menus.entry(key.clone()).or_default();
                if m.sub.is_some() {
                    m.popup_rect = Some(r);
                }
            }
        });
    });
    let (w_est, h_est) = (144.0, height);
    let trigger_rect = ctx.memory.sub_rect;
    let resolved = trigger_rect.zip(ctx.memory.window).map(|(a, win)| {
        FloatingPlacement::new(Placement::RightStart).gap(2.0).margin(5.0).round(true).compute(
            edges(a),
            (w_est, h_est),
            win,
        )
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
    let placed = FloatingPlacement::new(placement).gap(gap).margin(5.0).round(true).apply(surface, trigger_key);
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

fn bind_hover(e: El, lens: &Lens<Ui>, top_key: &str, id: &str, in_sub: bool) -> El {
    let (lens, key, id) = (Rc::clone(lens), top_key.to_owned(), id.to_owned());
    e.on_hover_change_handler(BoolHandler::from_erased(move |mut s, inside, _| {
        if !inside {
            return;
        }
        let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
        m.active = Some(id.clone());
        if !in_sub && m.sub.as_deref().is_some_and(|sub| sub != id) {
            m.sub = None;
        }
    }))
}

fn item_visual(item: &DropdownItem, iconed: bool, k: &Theme) -> El {
    let ink = if item.danger { k.text_danger } else { k.text_default };
    let highlight = if item.danger { fade(k.danger, 0.05) } else { k.tint };
    let has_leading = item.leading.is_some() || item.icon.is_some();
    let mut visual = row()
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .unselectable()
        .radius(6.0)
        .focus_highlight(highlight)
        .focus_ring(2.0, 0.0, k.brand);
    if item.href.is_some() {
        visual = visual.href(item.href.clone().unwrap_or_default());
    }
    if item.check.is_some() || item.inset || (iconed && !has_leading) {
        visual = visual.pl(32.0);
    }
    if let Some(checked) = item.check {
        if checked {
            visual = visual.child(glyph(&icons::CHECK_BOLD, 12.0, ink).absolute(9.0, 10.5));
        }
        visual = visual.child(say(item.label.clone(), ITEM, ink).a11y_hidden());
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

fn subtrigger_visual(item: &DropdownItem, iconed: bool, open: bool, k: &Theme) -> El {
    let ink = k.text_default;
    let mut visual = row()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .pr(32.0)
        .unselectable()
        .radius(6.0)
        .focus_highlight(k.tint)
        .focus_ring(2.0, 0.0, k.brand);
    if open {
        visual = visual.fill(k.tint);
    }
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

fn closer(toggle: Option<&On<bool>>, lens: &Lens<Ui>, key: &str, trigger: &str, instant: bool) -> Option<Close> {
    let toggle = toggle?.clone();
    let (lens, key, trigger) = (Rc::clone(lens), key.to_owned(), trigger.to_owned());
    Some(Rc::new(move |mut s, tx| {
        {
            let m = (lens)(s.reborrow()).menus.entry(key.clone()).or_default();
            m.active = None;
            m.sub = None;
            m.by_keys = false;
            m.from_up = false;
        }
        if instant {
            tx.instant();
            tx.return_focus(trigger.clone(), true);
        }
        toggle(false).call(s, tx);
    }))
}

fn enabled_ids(entries: &[Entry]) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0usize;
    for e in entries {
        match e {
            Entry::Item(i) => {
                if !i.disabled {
                    out.push(at.to_string());
                }
                at += 1;
            }
            Entry::RadioGroup(items) => {
                for i in items {
                    if !i.disabled {
                        out.push(at.to_string());
                    }
                    at += 1;
                }
            }
            Entry::Submenu { trigger, .. } => {
                if !trigger.disabled {
                    out.push(at.to_string());
                }
                at += 1;
            }
            _ => {}
        }
    }
    out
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
