use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use rune::AnimExt;
use rune::{
    BoolHandler, Color, Cursor, Curve, El, Icon, IconSource, IntoPressHandler, ScrollSpec, Shape, Side, Transition, Tx,
    TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Placement};
use crate::base::{EASE, POPUP, SHADOW_LG, SHADOW_MD, glyph, popup_motion, ringed, say, still};


use crate::type_::{BASE, SM, weight};
use crate::ui::{Arrow, Ui};
use crate::{Button, Theme, icons};

const ARROW_FILL: &str = "M9.66437 2.60207L4.80758 6.97318C4.07308 7.63423 3.11989 8 2.13172 8H0V10H20V8H18.5349C17.5468 8 16.5936 7.63423 15.8591 6.97318L11.0023 2.60207C10.622 2.2598 10.0447 2.25979 9.66437 2.60207Z";
const ARROW_EDGE: &str = "M8.99542 1.85876C9.75604 1.17425 10.9106 1.17422 11.6713 1.85878L16.5281 6.22989C17.0789 6.72568 17.7938 7.00001 18.5349 7.00001L15.89 7L11.0023 2.60207C10.622 2.2598 10.0447 2.2598 9.66436 2.60207L4.77734 7L2.13171 7.00001C2.87284 7.00001 3.58774 6.72568 4.13861 6.22989L8.99542 1.85876Z";
const ARROW_STROKE: &str = "M10.3333 3.34539L5.47654 7.71648C4.55842 8.54279 3.36693 9 2.13172 9H0V8H2.13172C3.11989 8 4.07308 7.63423 4.80758 6.97318L9.66437 2.60207C10.0447 2.25979 10.622 2.2598 11.0023 2.60207L15.8591 6.97318C16.5936 7.63423 17.5468 8 18.5349 8H20V9H18.5349C17.2998 9 16.1083 8.54278 15.1901 7.71648L10.3333 3.34539Z";

/// The panel of a tooltip or a popover, with an arrow that follows the trigger.
fn arrowed(panel: El, ui: &Ui, key: &str, content_key: String, side: Side, radius: f32, k: &Theme) -> El {
    let shape = Shape::new()
        .fill_svg(ARROW_FILL, k.base)
        .fill_svg(ARROW_EDGE, k.arrow_edge)
        .fill_svg(ARROW_STROKE, k.arrow_stroke);
    let arrow = el().size(20.0, 10.0).shape(shape).inert().a11y_hidden();
    let placed = ui.arrows.get(key).copied();
    let side = placed.map_or(side, |a| a.side);
    let along = placed.map(|a| a.along);
    let holder = match side {
        Side::Top | Side::Bottom => {
            let arrow = if side == Side::Top { arrow.rotate(PI) } else { arrow };
            let line = row().h(10.0).child(match along {
                Some(x) => arrow.absolute(x - 10.0, 0.0),
                None => arrow,
            });
            let line = if along.is_none() { line.justify_center() } else { line };
            let (top, bottom) = if side == Side::Top { (None, Some(-8.0)) } else { (Some(-8.0), None) };
            line.pin(Some(0.0), top, Some(0.0), bottom)
        }
        Side::Left | Side::Right => {
            let arrow = arrow.rotate(if side == Side::Left { FRAC_PI_2 } else { -FRAC_PI_2 });
            let line = col().w(20.0).child(match along {
                Some(y) => arrow.absolute(0.0, y - 5.0),
                None => arrow,
            });
            let line = if along.is_none() { line.justify_center() } else { line };
            let (left, right) = if side == Side::Left { (None, Some(-13.0)) } else { (Some(-13.0), None) };
            line.pin(left, Some(0.0), right, Some(0.0))
        }
    };
    let ring = if k.dark { -1.0 } else { 0.0 };
    let edge = el()
        .pin(Some(-1.0 - ring), Some(-1.0 - ring), Some(-1.0 - ring), Some(-1.0 - ring))
        .radius(radius + 1.0 + ring)
        .border(1.0, k.line)
        .inert();
    let (lens, id) = (Rc::clone(&ui.lens), key.to_owned());
    let trigger = headless::trigger_key(key);
    let mut panel = panel.radius(radius).fill(k.base).shadow_outside();
    for shadow in SHADOW_MD {
        panel = panel.box_shadow(*shadow);
    }
    panel.key(content_key).child(edge).child(holder).on_layout_any(move |rect, tx: &mut Tx| {
        let (lens, id) = (Rc::clone(&lens), id.clone());
        tx.read_layout_erased(trigger.clone(), move |s, anchor, _| {
            let Some(anchor) = anchor else { return };
            let arrow = land(anchor, rect);
            let ui = lens(s);
            if ui.arrows.get(&id) != Some(&arrow) {
                ui.arrows.insert(id, arrow);
            }
        });
    })
}

/// Reads the side a popup landed on from the two rectangles.
fn land(anchor: [f32; 4], popup: [f32; 4]) -> Arrow {
    let [ax, ay, aw, ah] = anchor;
    let [x, y, w, h] = popup;
    let (cx, cy) = (ax + aw / 2.0, ay + ah / 2.0);
    let vertical = |side| Arrow { side, along: (cx - x).clamp(16.0, (w - 16.0).max(16.0)) };
    let horizontal = |side| Arrow { side, along: (cy - y).clamp(12.0, (h - 12.0).max(12.0)) };
    if y + h <= ay + 1.0 {
        vertical(Side::Top)
    } else if y >= ay + ah - 1.0 {
        vertical(Side::Bottom)
    } else if x + w <= ax + 1.0 {
        horizontal(Side::Left)
    } else {
        horizontal(Side::Right)
    }
}

fn centered(side: Side) -> Placement {
    Placement::from_parts(side, rune::Align::Center)
}

/// A name or a hint that shows while the pointer rests on a control, or while the keyboard focuses it.
pub struct Tooltip<'a> {
    ui: &'a Ui,
    key: String,
    text: String,
    side: Side,
    open: bool,
}

impl<'a> Tooltip<'a> {
    /// `key` must be unique in the window.
    pub fn new(ui: &'a Ui, key: impl Into<String>, text: impl Into<String>) -> Tooltip<'a> {
        Tooltip { ui, key: key.into(), text: text.into(), side: Side::Top, open: false }
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Keeps the tooltip open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn build(self, trigger: El, k: &Theme, layer: &mut Vec<El>) -> El {
        let state = self.ui.tip.as_ref().filter(|(key, _)| *key == self.key);
        let open = self.open || state.is_some();
        let from_keys = self.open || state.is_some_and(|(_, keys)| *keys);
        let set = |lens: &headless::Lens<Ui>, keyboard: bool| {
            let (lens, key) = (Rc::clone(lens), self.key.clone());
            BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
                let ui = lens(s);
                if on && (!keyboard || tx.focus_visible()) {
                    ui.tip = Some((key.clone(), keyboard));
                } else if !on && ui.tip.as_ref().is_some_and(|(k, _)| *k == key) {
                    ui.tip = None;
                }
            })
        };
        let (escape, press) = (set(&self.ui.lens, false), set(&self.ui.lens, false));
        let mut trigger = trigger.chain_on_pressing_change_handler(BoolHandler::from_erased(move |s, down, tx| {
            if down {
                press.call(s, false, tx);
            }
        }));
        if state.is_some() {
            // The panel takes no input, so Rune sends it no Escape.
            trigger = trigger.chain_on_escape_handler(TxHandler::from_erased(move |s, tx| escape.call(s, false, tx)));
        }
        let content = open.then(|| {
            let panel = col().px(10.0).py(6.0).child(say(self.text.clone(), SM, k.text_default)).inert();
            let panel = arrowed(panel, self.ui, &self.key, headless::tooltip_key(&self.key), self.side, 6.0, k);
            let curve = Curve::tween(POPUP, EASE);
            let delay = if from_keys { 0.0 } else { 0.6 };
            panel.transition(Transition::scale(0.9)).transition_motion(curve.delay(delay), curve)
        });
        let mut tip = headless::Tooltip::new(self.key.clone())
            .label(self.text.clone())
            .open(open)
            .trigger(trigger)
            .floating(FloatingPlacement::new(centered(self.side)).gap(10.0).fit(false))
            .on_trigger_hover_handler(set(&self.ui.lens, false))
            .on_trigger_focus_handler(set(&self.ui.lens, true));
        if let Some(content) = content {
            tip = tip.content(content);
        }
        tip.build(layer)
    }
}

/// A small panel beside its trigger.
pub struct Popover<'a> {
    ui: &'a Ui,
    key: String,
    open: bool,
    side: Side,
    title: Option<String>,
    description: Option<String>,
    content: Option<El>,
    close: Option<TxHandler>,
}

impl<'a> Popover<'a> {
    pub fn new(ui: &'a Ui, key: impl Into<String>, open: bool) -> Popover<'a> {
        Popover {
            ui,
            key: key.into(),
            open,
            side: Side::Bottom,
            title: None,
            description: None,
            content: None,
            close: None,
        }
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = Some(text.into());
        self
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// An element under the text.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self
    }

    /// Runs on Escape and on a press outside.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    pub fn build(self, trigger: El, k: &Theme, layer: &mut Vec<El>) -> El {
        let mut pop = headless::Popover::new(self.key.clone())
            .open(self.open)
            .trigger(trigger)
            .floating(FloatingPlacement::new(centered(self.side)).gap(8.0).fit(false));
        if let Some(close) = self.close {
            pop = pop.on_close_handler(close);
        }
        if self.open {
            let line = BASE.lh(24.0);
            let name = self.title.clone();
            let panel = col()
                .px(16.0)
                .py(12.0)
                .children(self.title.map(|t| say(t, weight(line, 500.0), k.text_default)))
                .children(self.description.map(|d| say(d, line, k.text_subtle)))
                .children(self.content);
            let panel = arrowed(panel, self.ui, &self.key, headless::content_key(&self.key), self.side, 8.0, k);
            pop = pop.content(popup_motion(panel, 0.9));
            if let Some(name) = name {
                pop = pop.label(name);
            }
        }
        pop.build(layer)
    }
}

/// The surface of a menu or a list of options.
pub(crate) fn menu_surface(fill: Color, k: &Theme) -> El {
    ringed(col().min_w(144.0).radius(8.0).fill(fill), 1.0, k.line, SHADOW_LG)
}

/// One row of a menu or a list of options.
pub(crate) fn menu_row(label: &str, ink: Color, disabled: bool) -> El {
    let e = still(row())
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .unselectable()
        .child(say(label, BASE, ink).a11y_hidden().grow(1.0).shrink());
    if disabled { e.layer_opacity(0.5) } else { e }
}

enum Entry {
    Item(DropdownItem),
    Heading(String),
    Separator,
}

/// One command of a [`Dropdown`].
pub struct DropdownItem {
    label: String,
    icon: Option<IconSource>,
    checked: Option<bool>,
    danger: bool,
    disabled: bool,
    press: Option<TxHandler>,
}

impl DropdownItem {
    pub fn new(label: impl Into<String>) -> DropdownItem {
        DropdownItem { label: label.into(), icon: None, checked: None, danger: false, disabled: false, press: None }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Makes the item one of several choices, with a tick on the chosen one.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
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

    /// Runs after the menu closes.
    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }
}

/// A menu of commands under a button.
pub struct Dropdown {
    key: String,
    open: bool,
    placement: Placement,
    entries: Vec<Entry>,
    label: String,
    toggle: Option<crate::base::On<bool>>,
}

impl Dropdown {
    /// Screen readers read `label` as the menu's name.
    pub fn new(key: impl Into<String>, label: impl Into<String>, open: bool) -> Dropdown {
        Dropdown {
            key: key.into(),
            open,
            placement: Placement::BottomEnd,
            entries: Vec::new(),
            label: label.into(),
            toggle: None,
        }
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn item(mut self, item: DropdownItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    pub fn heading(mut self, text: impl Into<String>) -> Self {
        self.entries.push(Entry::Heading(text.into()));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// Opens and closes the menu: `.on_open_change(|s: &mut App, open| s.menu = open)`.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(crate::base::on(f));
        self
    }

    pub fn build(self, trigger: Button, k: &Theme, layer: &mut Vec<El>) -> El {
        let mut trigger = trigger.build(k).press_on_return();
        if let Some(toggle) = &self.toggle {
            trigger = trigger.on_press(toggle(!self.open));
        }
        let mut pop = headless::Popover::new(self.key.clone())
            .open(self.open)
            .role("menu")
            .label(self.label)
            .has_popup(Some(rune::HasPopup::Menu))
            .trigger(trigger)
            .floating(FloatingPlacement::new(self.placement).gap(8.0));
        let close = self.toggle.as_ref().map(|t| t(false));
        if let Some(close) = &close {
            pop = pop.on_close_handler(close.clone());
        }
        if self.open {
            let iconed = self.entries.iter().any(|e| matches!(e, Entry::Item(i) if i.icon.is_some()));
            let count = self.entries.iter().filter(|e| matches!(e, Entry::Item(_))).count();
            let mut rows = col().w_full().padding(6.0);
            let mut at = 0;
            for entry in self.entries {
                rows = rows.child(match entry {
                    Entry::Separator => el().h(1.0).my(4.0).mx(-4.0).fill(k.hairline).role("separator"),
                    Entry::Heading(text) => row().px(8.0).py(6.0).pl(if iconed { 32.0 } else { 8.0 }).child(say(
                        text,
                        weight(BASE, 600.0),
                        k.text_default,
                    )),
                    Entry::Item(item) => {
                        at += 1;
                        menu_item(item, &self.key, at - 1, count, iconed, close.clone(), k)
                    }
                });
            }
            let view = col().w_full().shrink().radius(8.0).scroll(ScrollSpec::default()).child(rows);
            let surface = menu_surface(k.control, k).focus_group().child(view);
            pop = pop.content(popup_motion(surface, 0.95));
        }
        pop.build(layer)
    }
}

fn menu_item(
    item: DropdownItem,
    key: &str,
    at: usize,
    count: usize,
    iconed: bool,
    close: Option<TxHandler>,
    k: &Theme,
) -> El {
    let ink = if item.danger { k.text_danger } else { k.text_default };
    let mut visual =
        menu_row(&item.label, ink, item.disabled).w_full().radius(6.0).focus_highlight(k.tint).no_focus_ring();
    if let Some(icon) = item.icon {
        visual = visual.pl(32.0).child(glyph(icon, 16.0, ink).absolute(8.0, 8.5));
    } else if iconed {
        visual = visual.pl(32.0);
    }
    if item.checked == Some(true) {
        visual = visual.child(glyph(&icons::CHECK, 16.0, ink));
    }
    let mut row = headless::MenuItem::new(at.to_string(), item.label).disabled(item.disabled).visual(visual);
    if let Some(checked) = item.checked {
        row = row.radio(checked);
    }
    let press = item.press;
    let e = row.build_menu_item(format!("{key}-item-{at}"), at == 0).position_in_set(at + 1, count).press_on_return();
    if item.disabled {
        return e;
    }
    e.on_press(TxHandler::from_erased(move |mut s, tx| {
        if let Some(close) = &close {
            close.call(s.reborrow(), tx);
        }
        if let Some(press) = &press {
            press.call(s, tx);
        }
    }))
}

/// A row of a select's or an autocomplete's list.
pub(crate) fn option_row(label: &str, selected: bool, disabled: bool, ink: Color) -> El {
    static CHECK: &Icon = &icons::CHECK;
    menu_row(label, ink, disabled)
        .mx(6.0)
        .radius(4.0)
        .cursor(Cursor::Pointer)
        .children(selected.then(|| glyph(CHECK, 14.0, ink)))
}
