use rune::{Color, El, IconSource, ScrollSpec, TxHandler, col, el, row};
use rune_headless::{self as headless, FloatingPlacement, Placement};

use crate::base::{SHADOW_LG, glyph, popup_motion, ringed, say, still};
use crate::popup::{menu_row, menu_surface};
use crate::type_::{BASE, weight};
use crate::{Button, Theme, icons};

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
