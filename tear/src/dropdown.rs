use std::cell::Cell;

use kumo_rune::{Button, Dropdown, DropdownItem, Submenu, Theme, Ui};
use rune::{Cx, El, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    menu: bool,
    ran: u32,
    runs_seen: Cell<u32>,
    bold: bool,
    bold_seen: Cell<bool>,
    size: usize,
    size_seen: Cell<usize>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        menu: false,
        ran: 0,
        runs_seen: Cell::new(0),
        bold: false,
        bold_seen: Cell::new(false),
        size: 0,
        size_seen: Cell::new(0),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let trigger = Dropdown::new(&s.ui, "menu", "Menu", s.menu)
        .item(DropdownItem::new("Cut").on_press(|s: &mut State| s.ran += 1))
        .item(DropdownItem::new("Paste").disabled(true).on_press(|s: &mut State| s.ran += 1))
        .submenu(
            DropdownItem::new("Share"),
            Submenu::new()
                .item(DropdownItem::new("Email").on_press(|s: &mut State| s.ran += 1))
                .item(DropdownItem::new("Sms").disabled(true).on_press(|s: &mut State| s.ran += 1))
                .item(DropdownItem::new("Copy link").on_press(|s: &mut State| s.ran += 1)),
        )
        .radio_group([
            DropdownItem::new("Small").radio(s.size == 0).on_press(|s: &mut State| s.size = 0),
            DropdownItem::new("Medium").radio(false).disabled(true).on_press(|s: &mut State| s.size = 2),
            DropdownItem::new("Large").radio(s.size == 1).on_press(|s: &mut State| s.size = 1),
        ])
        .item(DropdownItem::new("Bold").checkbox(s.bold).on_checked_change(|s: &mut State, on| s.bold = on))
        .on_open_change(|s: &mut State, open| s.menu = open)
        .build(Button::new("Menu"), k, &mut layer);
    let page = col().w_full().h_full().padding(40.0).items_start().child(trigger);
    kumo_rune::root(page, layer)
}

fn focused_name(app: &App<State>) -> Option<String> {
    app.focus().and_then(|e| e.accessible_name.or(e.label).or(e.key))
}

/// Live Kumo: the arrow that leaves the submenu's entry closes the submenu, also while the pointer rests on that entry.
fn leaves_submenu(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let on_row = app.focus().and_then(|e| e.key).is_some_and(|k| k.starts_with("menu-content-item-"));
    let away = on_row && focused_name(app).as_deref() != Some("Share");
    let arrow = matches!(act, Act::Key(k) if k == "Up" || k == "Down");
    rule("an-arrow-off-the-entry-closes-its-submenu", !arrow || !away || app.at("Email").is_none(), || {
        format!("the submenu stays while the focus is on {:?}", focused_name(app))
    })
}

fn note(s: &State) {
    s.runs_seen.set(s.ran);
    s.bold_seen.set(s.bold);
    s.size_seen.set(s.size);
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    leaves_submenu(app, act)?;
    let s = &app.rt.state;
    let before_runs = s.runs_seen.get();
    let before_bold = s.bold_seen.get();
    let before_size = s.size_seen.get();
    let shown = app.at("Cut").is_some();
    rule("menu-shows-when-open", s.menu == shown, || format!("open is {}, menu on screen is {shown}", s.menu))?;
    rule("submenu-items-need-the-menu", !app.at("Email").is_some() || s.menu, || {
        "submenu items are on screen while the menu is closed".into()
    })?;
    if matches!(act, Act::Click(_) | Act::SlowClick(_)) {
        match act.clicked() {
            Some("Paste") => {
                rule("disabled-item-does-nothing", s.ran == before_runs && s.menu, || {
                    format!("ran went {before_runs} to {} and menu is {}", s.ran, s.menu)
                })?;
            }
            Some("Cut") | Some("Email") if app.hit => {
                rule("choosing-an-item-runs-it", s.ran == before_runs + 1, || {
                    format!("ran went {before_runs} to {}", s.ran)
                })?;
                rule("choosing-an-item-closes-the-menu", !s.menu, || "the menu stays open".into())?;
                rule("choosing-an-item-returns-focus", focused_name(app).as_deref() == Some("Menu"), || {
                    format!("focus is on {:?}", focused_name(app))
                })?;
            }
            Some("Sms") => {
                rule("disabled-submenu-item-does-nothing", s.ran == before_runs && s.menu, || {
                    format!("ran went {before_runs} to {}", s.ran)
                })?;
            }
            Some("Bold") if app.hit => {
                rule("checkbox-item-toggles", s.bold != before_bold, || {
                    format!("bold stayed {before_bold} (was {before_bold})")
                })?;
                rule("checkbox-item-keeps-the-menu-open", s.menu, || "the menu closed".into())?;
                rule("checkbox-item-does-not-run-a-command", s.ran == before_runs, || "Cut's action ran".into())?;
            }
            Some("Medium") => {
                rule("disabled-radio-item-changes-nothing", s.size == before_size && s.menu, || {
                    format!("chose disabled Medium, size went {before_size} to {}", s.size)
                })?;
            }
            Some("Small") | Some("Large") if app.hit => {
                let want = if act.clicked() == Some("Small") { 0 } else { 1 };
                rule("radio-item-chooses-the-value", s.size == want, || {
                    format!("chose {:?}, size is {} want {want}", act.clicked(), s.size)
                })?;
                rule("radio-item-keeps-the-menu-open", s.menu, || "the menu closed".into())?;
            }
            _ => {}
        }
    }
    if matches!(act, Act::Key(k) if k == "Enter") && app.had_focus("Email") {
        rule("enter-on-a-submenu-item-runs-it", s.ran == before_runs + 1, || {
            format!("ran went {before_runs} to {}", s.ran)
        })?;
        rule("enter-on-a-submenu-item-closes-the-menu", !s.menu, || "the menu stays open".into())?;
        rule("enter-on-a-submenu-item-returns-focus", focused_name(app).as_deref() == Some("Menu"), || {
            format!("focus is on {:?}", focused_name(app))
        })?;
    }
    if matches!(act, Act::Key(k) if k == "Right" && app.had_focus("Share")) {
        rule("right-opens-the-submenu", s.menu && app.at("Email").is_some(), || {
            "Right on Share did not show its items".into()
        })?;
    }
    if matches!(act, Act::Key(k) if k == "Left" && app.had("Email")) {
        rule("left-closes-the-submenu-only", s.menu && app.at("Email").is_none() && app.had("Cut"), || {
            format!("menu is {}, Email on screen is {}", s.menu, app.at("Email").is_some())
        })?;
    }
    if matches!(act, Act::Key(k) if k == "Escape") {
        if app.had("Email") {
            rule("escape-closes-the-submenu-first", s.menu && app.at("Email").is_none(), || {
                format!("menu is {}, Email stays {}", s.menu, app.at("Email").is_some())
            })?;
            rule("escape-from-submenu-focuses-its-trigger", focused_name(app).as_deref() == Some("Share"), || {
                format!("focus is on {:?}", focused_name(app))
            })?;
        } else if app.had("Cut") {
            rule("escape-closes-the-menu", !s.menu, || "the menu stays open".into())?;
            rule("escape-returns-focus-to-the-trigger", focused_name(app).as_deref() == Some("Menu"), || {
                format!("focus is on {:?}", focused_name(app))
            })?;
        }
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "dropdown",
        steps: 12,
        init,
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note,
        drags: &[],
        spots: &["Menu", "Cut", "Paste", "Share", "Email", "Sms", "Copy link", "Small", "Medium", "Large", "Bold"],
        keys: &["Tab", "BackTab", "Enter", "Space", "Escape", "Up", "Down", "Left", "Right"],
        texts: &[],
        pastes: &[],
        waits: &[300],
        wheels: &[],
        check,
    }
}
