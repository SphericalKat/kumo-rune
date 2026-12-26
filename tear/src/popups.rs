use std::cell::Cell;

use kumo_rune::{
    Button, Dialog, Dropdown, DropdownItem, Popover, Select, SelectState, Theme, Tooltip, Ui, icons, root,
};
use rune::{Cx, El, Tx, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    menu: bool,
    ran: u32,
    popover: bool,
    dialog: bool,
    select: SelectState,
    version: Option<String>,
    page_clicks: u32,
    seen_page_clicks: Cell<u32>,
    clock: Cell<f64>,
    action_at: Cell<f64>,
    closed_at: Cell<Option<f64>>,
    was_open: Cell<bool>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        menu: false,
        ran: 0,
        popover: false,
        dialog: false,
        select: SelectState::new(),
        version: None,
        page_clicks: 0,
        seen_page_clicks: Cell::new(0),
        clock: Cell::new(0.0),
        action_at: Cell::new(0.0),
        closed_at: Cell::new(None),
        was_open: Cell::new(false),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.clock.set(clock);
    s.ui.poll(clock, tx)
}

fn page(children: Vec<El>, layer: Vec<El>) -> El {
    root(row().w_full().h_full().padding(80.0).gap(40.0).items_start().children(children), layer)
}

fn popups(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let menu = Dropdown::new(&s.ui, "menu", "Menu", s.menu)
        .item(DropdownItem::new("One").on_press(|s: &mut State| s.ran += 1))
        .item(DropdownItem::new("Two").disabled(true))
        .item(DropdownItem::new("Three").on_press(|s: &mut State| s.ran += 1))
        .on_open_change(|s: &mut State, on| s.menu = on)
        .build(Button::new("Menu"), k, &mut layer);
    let popover = Popover::new(&s.ui, "pop", s.popover)
        .title("Title")
        .content(Button::new("Inside").build(k))
        .on_open_change(|s: &mut State, open| s.popover = open)
        .build(Button::new("Popover").build(k), k, &mut layer);
    let tip =
        Tooltip::new(&s.ui, "tip", "Add it").build(Button::icon_only(&icons::PLUS, "Add").build(k), k, &mut layer);
    page(vec![menu, popover, tip], layer)
}

fn check_popups(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let menu = app.at("One").is_some();
    rule("menu-shows-when-open", s.menu == menu, || format!("open is {}, items on screen is {menu}", s.menu))?;
    let inside = app.at("Inside").is_some();
    rule("popover-shows-when-open", s.popover == inside, || format!("open is {}, on screen is {inside}", s.popover))?;
    if matches!(act, Act::Key(k) if k == "Escape") {
        let (menu_before, pop_before, tip_before) = (app.had("One"), app.had("Inside"), app.had("Add it"));
        // Kumo treats the trigger of an open Popover like its inside, and leaves the Tooltip to the next Escape.
        let in_pop = pop_before && (app.had_focus("Inside") || app.had_focus("Popover"));
        let on_tip = app.had_focus("Add") && tip_before;
        if menu_before && !in_pop && !on_tip {
            rule("escape-closes-menu", !s.menu, || "the menu stays open after Escape".into())?;
        }
        if in_pop {
            rule("escape-closes-the-popover-under-focus", !s.popover, || {
                "the popover stays open with focus inside it".into()
            })?;
            if tip_before {
                rule("escape-leaves-the-tooltip", app.at("Add it").is_some(), || {
                    "the tooltip closed with the popover".into()
                })?;
            }
        } else if pop_before && !on_tip {
            rule("escape-closes-popover", !s.popover, || "the popover stays open after Escape".into())?;
        }
        if on_tip {
            rule("escape-hides-the-focused-tooltip", app.at("Add it").is_none(), || {
                "the focused tooltip stays after Escape".into()
            })?;
            if pop_before {
                rule("escape-leaves-the-popover", s.popover, || "the popover closed with the tooltip".into())?;
            }
        } else if tip_before && !in_pop {
            rule("escape-hides-tooltip", app.at("Add it").is_none(), || "the tooltip stays after Escape".into())?;
        }
        let open = |menu: bool, pop: bool, tip: bool| usize::from(menu) + usize::from(pop) + usize::from(tip);
        let left = open(s.menu, s.popover, app.at("Add it").is_some());
        let closed = open(menu_before, pop_before, tip_before).saturating_sub(left);
        rule("one-escape-closes-one-layer", closed <= 1, || format!("{closed} layers closed with one Escape"))?;
    }
    if app.hit && matches!(act, Act::Move(_)) {
        let on_add = matches!(act, Act::Move(spot) if spot == "Add");
        let shown = app.at("Add it").is_some();
        rule("tooltip-leaves", on_add || !shown || app.is_focused("Add"), || {
            "the tooltip stays after the pointer left".into()
        })?;
    }
    Ok(())
}

pub fn popups_model() -> Model<State> {
    Model {
        id: "popups",
        steps: 10,
        init,
        view: popups,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note: |_| {},
        drags: &[],
        spots: &["Menu", "One", "Two", "Popover", "Inside", "Add"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Down"],
        texts: &[],
        pastes: &[],
        waits: &[800],
        wheels: &[],
        check: check_popups,
    }
}

fn dialogs(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let open = Button::new("Open").on_press(|s: &mut State| s.dialog = true).build(k);
    let mut inner = Vec::new();
    let select = Select::new(&s.ui, "version", &s.select, |s: &mut State| &mut s.select)
        .name("Version")
        .option("a", "Alpha")
        .option("b", "Beta")
        .current(s.version.as_deref())
        .on_change(|s: &mut State, id| s.version = Some(id.to_owned()))
        .build(k, &mut inner);
    let tip = Tooltip::new(&s.ui, "tip", "Help").build(Button::icon_only(&icons::INFO, "Info").build(k), k, &mut inner);
    Dialog::new("dialog", "Settings", s.dialog)
        .body(row().gap(8.0).child(select).child(tip))
        .action(Button::new("Save").on_press(|s: &mut State| s.dialog = false))
        .on_close(|s: &mut State| s.dialog = false)
        .ui(&s.ui)
        .build(k, &mut layer);
    layer.extend(inner);
    let page_button = Button::new("Page").on_press(|s: &mut State| s.page_clicks += 1).build(k);
    page(vec![open, page_button], layer)
}

fn note_dialogs(s: &State) {
    s.seen_page_clicks.set(s.page_clicks);
    s.action_at.set(s.clock.get());
    if s.was_open.get() && !s.dialog {
        s.closed_at.set(Some(s.clock.get()));
    }
    s.was_open.set(s.dialog);
}

fn check_dialogs(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let before_page_clicks = s.seen_page_clicks.get();
    let shown = app.at("Save").is_some();
    rule("dialog-shows-when-open", s.dialog == shown, || format!("open is {}, on screen is {shown}", s.dialog))?;
    if !app.had("Save") && s.dialog {
        rule("opening-focuses-the-first-control", app.is_focused("Close"), || {
            format!("focus is on {:?}, not the first control Close", app.focus().map(|e| e.path))
        })?;
    }
    if matches!(act, Act::Key(k) if k == "Enter") && app.had_focus("Close") && app.had("Save") {
        rule("enter-on-the-first-control-closes-the-dialog", !s.dialog, || "Enter left the dialog open".into())?;
        rule(
            "closing-by-enter-returns-focus-to-the-opener",
            app.focus().and_then(|e| e.label).as_deref() == Some("Open"),
            || format!("focus went to {:?}", app.focus().map(|e| e.path)),
        )?;
    }
    if s.dialog {
        let focus = app.focus();
        rule("dialog-holds-focus", !app.is_focused("Open") && focus.is_some(), || {
            format!("focus is on {:?}", focus.as_ref().map(|e| &e.path))
        })?;
    } else {
        rule("list-goes-with-dialog", app.at("Alpha").is_none(), || "the select list outlives the dialog".into())?;
        rule("tooltip-goes-with-dialog", app.at("Help").is_none(), || "the tooltip outlives the dialog".into())?;
        let by_key = matches!(act, Act::Key(k) if k == "Escape") && app.had("Save");
        rule(
            "dialog-returns-focus",
            !by_key || app.focus().is_none_or(|e| e.label.as_deref() == Some("Open")),
            || format!("focus went to {:?}", app.focus().map(|e| e.path)),
        )?;
    }
    let chosen =
        act.clicked().filter(|_| app.hit).and_then(|s| [("Alpha", "a"), ("Beta", "b")].into_iter().find(|o| o.0 == s));
    if let Some((label, id)) = chosen {
        rule("choice-is-kept", s.version.as_deref() == Some(id), || format!("chose {label}, got {:?}", s.version))?;
        rule("choice-keeps-dialog-open", s.dialog, || "choosing an option closed the dialog".into())?;
    }
    if act.clicked() == Some("Page") {
        if app.had("Cancel") || app.had("Save") {
            rule("page-behind-an-open-dialog-does-not-press", s.page_clicks == before_page_clicks, || {
                format!("page clicks went {before_page_clicks} to {}", s.page_clicks)
            })?;
        } else if app.had("Page") && !s.dialog && s.closed_at.get().is_some_and(|at| s.action_at.get() - at >= 0.2) {
            rule("page-click-after-close-reaches-button", s.page_clicks == before_page_clicks + 1, || {
                format!("page clicks stayed {before_page_clicks} 200 ms after the dialog closed")
            })?;
        }
    }
    Ok(())
}

pub fn dialogs_model() -> Model<State> {
    Model {
        id: "dialogs",
        steps: 10,
        init,
        view: dialogs,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note: note_dialogs,
        drags: &[],
        spots: &["Open", "Save", "Close", "Version", "Alpha", "Beta", "Info", "Page"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Down"],
        texts: &[],
        pastes: &[],
        waits: &[200, 800],
        wheels: &[],
        check: check_dialogs,
    }
}
