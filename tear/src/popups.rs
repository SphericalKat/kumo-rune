use kumo_rune::{
    Button, Dialog, Dropdown, DropdownItem, Popover, Select, SelectState, Text, Theme, Toast, Tooltip, Ui, icons, root,
    toasts,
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
    toasts: u32,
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
        toasts: 0,
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn page(children: Vec<El>, layer: Vec<El>) -> El {
    root(row().w_full().h_full().padding(80.0).gap(40.0).items_start().children(children), layer)
}

fn popups(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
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
        let aged = app.had("One");
        rule("escape-closes-menu", !s.menu, || "the menu stays open after Escape".into())?;
        rule("escape-closes-popover", aged || !s.popover, || "the popover stays open after Escape".into())?;
        rule("escape-hides-tooltip", !app.had("Add it") || app.had("Inside") || app.at("Add it").is_none(), || {
            "the tooltip stays after Escape".into()
        })?;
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
        spots: &["Menu", "One", "Two", "Popover", "Inside", "Add"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Down"],
        texts: &[],
        pastes: &[],
        waits: &[800],
        wheels: &[],
        check: check_popups,
    }
}

fn dialogs(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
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
    page(vec![open, Text::new("Page").build(k)], layer)
}

fn check_dialogs(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let shown = app.at("Save").is_some();
    rule("dialog-shows-when-open", s.dialog == shown, || format!("open is {}, on screen is {shown}", s.dialog))?;
    if s.dialog {
        let focus = app.focus();
        rule("dialog-holds-focus", !app.is_focused("Open") && focus.is_some(), || {
            format!("focus is on {:?}", focus.as_ref().map(|e| &e.path))
        })?;
    } else {
        rule("list-goes-with-dialog", app.at("Alpha").is_none(), || "the select list outlives the dialog".into())?;
        rule("tooltip-goes-with-dialog", app.at("Help").is_none(), || "the tooltip outlives the dialog".into())?;
        let by_key = matches!(act, Act::Key(k) if k == "Escape");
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
    Ok(())
}

pub fn dialogs_model() -> Model<State> {
    Model {
        id: "dialogs",
        steps: 10,
        init,
        view: dialogs,
        poll: Some(poll),
        spots: &["Open", "Save", "Close", "Version", "Alpha", "Beta", "Info"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Down"],
        texts: &[],
        pastes: &[],
        waits: &[800],
        wheels: &[],
        check: check_dialogs,
    }
}

fn toast_page(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let mut layer = Vec::new();
    let add = Button::new("Add").on_press(|s: &mut State, tx: &mut Tx| {
        s.toasts += 1;
        s.ui.toast(Toast::new(format!("Toast {}", s.toasts)).seconds(Some(2.0)), tx);
    });
    let copy = kumo_rune::ClipboardText::new(&s.ui, "clip", "hello").build(k, &mut layer);
    toasts(&s.ui, k, &mut layer);
    page(vec![add.build(k), copy], layer)
}

fn check_toasts(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let shown = app.count("status");
    rule("three-toasts-at-most", shown <= 3, || format!("{shown} toasts"))?;
    let held = app.rt.pointer().is_some_and(|(x, y)| x > 200.0 && y > 250.0) || app.is_focused("Close");
    if matches!(act, Act::Wait(ms) if *ms >= 4000) && !held {
        rule("toasts-go-away", shown == 0, || format!("{shown} toasts stay after 4 seconds"))?;
        rule("copied-goes-away", app.at("Copied").is_none(), || "Copied stays after 4 seconds".into())?;
    }
    if act.clicked() == Some("Copy to clipboard") && app.hit {
        rule("copy-copies", app.copied.as_deref() == Some("hello"), || format!("clipboard got {:?}", app.copied))?;
    }
    Ok(())
}

pub fn toasts_model() -> Model<State> {
    Model {
        id: "toasts",
        steps: 12,
        init,
        view: toast_page,
        poll: Some(poll),
        spots: &["Add", "Toast 1", "Toast 2", "Close", "Copy to clipboard"],
        keys: &["Tab", "Enter", "Escape"],
        texts: &[],
        pastes: &[],
        waits: &[1000, 4000],
        wheels: &[],
        check: check_toasts,
    }
}
