use std::cell::{Cell, RefCell};

use kumo_rune::{Select, SelectState, Theme, Ui};
use rune::{Cx, El, Key, KeyEvent, KeyHandler, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

const FRUIT: [(&str, &str, bool); 5] = [
    ("a", "Apple", false),
    ("b", "Banana", false),
    ("d", "Date", true),
    ("g", "Grape", false),
    ("u", "Blueberry", false),
];

pub struct State {
    ui: Ui,
    single: Option<&'static str>,
    single_open: SelectState,
    changes: u32,
    last_choice: Option<&'static str>,
    seen_changes: Cell<u32>,
    seen_single: Cell<Option<&'static str>>,
    many: Vec<&'static str>,
    many_open: SelectState,
    toggles: u32,
    last_toggle: Option<(&'static str, bool, bool)>,
    seen_toggles: Cell<u32>,
    typed: RefCell<Option<(String, f64)>>,
    clock: Cell<f64>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        single: Some("a"),
        single_open: SelectState::new(),
        changes: 0,
        last_choice: None,
        seen_changes: Cell::new(0),
        seen_single: Cell::new(Some("a")),
        many: Vec::new(),
        many_open: SelectState::new(),
        toggles: 0,
        last_toggle: None,
        seen_toggles: Cell::new(0),
        typed: RefCell::new(None),
        clock: Cell::new(0.0),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.clock.set(clock);
    s.ui.poll(clock, tx)
}

fn typing_on(single: bool) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev: &KeyEvent, _| {
        let s = s.downcast::<State>();
        if let Key::Text(text) = &ev.key {
            let open = if single { s.single_open.is_open() } else { s.many_open.is_open() };
            if !open {
                let now = s.clock.get();
                let mut typed = s.typed.borrow_mut();
                match typed.as_mut() {
                    Some((prefix, at)) if now - *at <= 0.75 => {
                        prefix.push_str(text);
                    }
                    _ => *typed = Some((text.clone(), now)),
                }
                if let Some((_, at)) = typed.as_mut() {
                    *at = now;
                }
            }
        }
        false
    })
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let single = Select::new(&s.ui, "fruit", &s.single_open, |s: &mut State| &mut s.single_open)
        .label("Fruit")
        .placeholder("Pick a fruit")
        .current(s.single)
        .width(220.0)
        .on_change(|s: &mut State, id| {
            s.changes += 1;
            s.last_choice = FRUIT.iter().find(|f| f.0 == id).map(|f| f.0);
            s.single = s.last_choice;
        })
        .options(
            FRUIT.iter().map(|(id, label, disabled)| kumo_rune::SelectOption::new(*id, *label).disabled(*disabled)),
        )
        .build(k, &mut layer)
        .chain_on_key_preview_handler(typing_on(true));
    let many = Select::new(&s.ui, "toppings", &s.many_open, |s: &mut State| &mut s.many_open)
        .label("Toppings")
        .placeholder("Pick toppings")
        .width(220.0)
        .multiple(true)
        .selected(s.many.iter().copied())
        .on_toggle(|s: &mut State, id| {
            let id = if id == "r" {
                "r"
            } else if id == "g" {
                "g"
            } else {
                "b"
            };
            let before = s.many.contains(&id);
            if let Some(at) = s.many.iter().position(|x| *x == id) {
                s.many.remove(at);
            } else {
                s.many.push(id);
            }
            s.toggles += 1;
            s.last_toggle = Some((id, before, !before));
        })
        .option("r", "Red")
        .option("g", "Green")
        .options([kumo_rune::SelectOption::new("b", "Blue").disabled(true)]);
    let many = many.build(k, &mut layer).chain_on_key_preview_handler(typing_on(false));
    let page = col().w_full().h_full().padding(40.0).gap(40.0).items_start().child(single).child(many);
    kumo_rune::root(page, layer)
}

fn note(s: &State) {
    s.seen_changes.set(s.changes);
    s.seen_single.set(s.single);
    s.seen_toggles.set(s.toggles);
    if s.single_open.is_open() || s.many_open.is_open() {
        *s.typed.borrow_mut() = None;
    }
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let before_changes = s.seen_changes.get();
    let before_single = s.seen_single.get();
    let before_toggles = s.seen_toggles.get();
    rule("single-never-chooses-a-disabled-fruit", s.single != Some("d"), || "Date is disabled".into())?;
    rule("many-never-chooses-a-disabled-topping", !s.many.contains(&"b"), || format!("{:?}", s.many))?;
    rule("single-list-shows-when-open", s.single_open.is_open() == app.at("fruit-list").is_some(), || {
        format!("open is {}, list on screen {}", s.single_open.is_open(), app.at("fruit-list").is_some())
    })?;
    rule("many-list-shows-when-open", s.many_open.is_open() == app.at("toppings-list").is_some(), || {
        format!("open is {}, list on screen {}", s.many_open.is_open(), app.at("toppings-list").is_some())
    })?;
    if s.single_open.is_open() {
        let disabled = app.at("fruit-option-2");
        rule("disabled-option-is-marked-off", disabled.is_some_and(|e| e.disabled), || "Date is enabled".into())?;
    }
    if let Some(spot) = act.clicked() {
        if let Some(index) = spot.strip_prefix("fruit-option-").and_then(|n| n.parse::<usize>().ok()) {
            let (id, label, disabled) = FRUIT[index];
            if disabled {
                rule(
                    "clicking-a-disabled-fruit-changes-nothing",
                    s.single == before_single && s.changes == before_changes && s.single_open.is_open(),
                    || format!("clicked {label}, single went from {before_single:?} to {:?}", s.single),
                )?;
            } else if app.hit {
                rule("clicking-a-fruit-chooses-it", s.single == Some(id) && s.last_choice == Some(id), || {
                    format!("clicked {label}, single is {:?}", s.single)
                })?;
                rule("choosing-a-fruit-closes-the-list", !s.single_open.is_open(), || "the list stays open".into())?;
            }
        }
        if let Some(index) = spot.strip_prefix("toppings-option-").and_then(|n| n.parse::<usize>().ok()) {
            let id = ["r", "g", "b"][index];
            if id == "b" {
                rule(
                    "clicking-a-disabled-topping-changes-nothing",
                    s.toggles == before_toggles && !s.many.contains(&"b") && s.many_open.is_open(),
                    || format!("clicked disabled Blue, many is {:?}", s.many),
                )?;
            } else if app.hit {
                let flipped = s.toggles == before_toggles + 1
                    && s.last_toggle == Some((id, !s.many.contains(&id), s.many.contains(&id)));
                rule("clicking-a-topping-toggles-it", flipped, || {
                    format!("clicked {id}, toggles {}, last {:?}, many {:?}", s.toggles, s.last_toggle, s.many)
                })?;
                rule("a-multiple-list-stays-open", s.many_open.is_open(), || "the list closed after a toggle".into())?;
            }
        }
    }
    if let Act::Key(key) = act {
        if key == "Escape" {
            rule("escape-closes-the-single-list", !s.single_open.is_open(), || "the fruit list stays open".into())?;
            rule("escape-closes-the-many-list", !s.many_open.is_open(), || "the topping list stays open".into())?;
        }
        if (key == "Enter" || key == "Space") && app.had_focus("fruit-option-2") && app.had("fruit-list") {
            rule(
                "single-disabled-option-key-does-nothing",
                s.single == before_single && s.changes == before_changes && s.single_open.is_open(),
                || format!("{key} on disabled Date changed single from {before_single:?} to {:?}", s.single),
            )?;
        }
        if (key == "Enter" || key == "Space") && app.had_focus("toppings-option-2") && app.had("toppings-list") {
            rule(
                "many-disabled-option-key-does-nothing",
                s.toggles == before_toggles && !s.many.contains(&"b") && s.many_open.is_open(),
                || {
                    format!(
                        "{key} on disabled Blue changed toggles from {before_toggles} to {} and many {:?}",
                        s.toggles, s.many
                    )
                },
            )?;
        }
    }
    if let Act::Type(_) = act {
        let focused = app.had_focus("Fruit");
        let closed = !app.had("fruit-list");
        if focused && closed {
            let prefix = s.typed.borrow().as_ref().map(|(p, _)| p.clone()).unwrap_or_default();
            if prefix == "g" {
                rule("closed-typeahead-picks-a-fruit", s.single == Some("g"), || {
                    format!("typed g from closed, single is {:?}", s.single)
                })?;
                rule("closed-typeahead-keeps-the-list-closed", !s.single_open.is_open(), || "the list opened".into())?;
            }
            if prefix == "d" {
                rule("closed-typeahead-skips-disabled", s.single != Some("d"), || {
                    "typed d chose disabled Date".into()
                })?;
                rule("closed-typeahead-with-only-a-disabled-match-changes-nothing", s.single == before_single, || {
                    format!("single went from {before_single:?} to {:?}", s.single)
                })?;
            }
        }
        if app.had_focus("Toppings") && !app.had("toppings-list") {
            let prefix = s.typed.borrow().as_ref().map(|(p, _)| p.clone()).unwrap_or_default();
            if prefix == "r" {
                rule("multiple-typeahead-closed-adds-nothing", app.had("Red") || !s.many.contains(&"r"), || {
                    format!("{:?}", s.many)
                })?;
                rule("multiple-typeahead-stays-closed", !s.many_open.is_open(), || "the list opened".into())?;
            }
        }
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "select",
        steps: 14,
        init,
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note,
        drags: &[],
        spots: &[
            "Fruit",
            "Toppings",
            "fruit-option-0",
            "fruit-option-1",
            "fruit-option-2",
            "fruit-option-3",
            "fruit-option-4",
            "toppings-option-0",
            "toppings-option-1",
            "toppings-option-2",
        ],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Up", "Down", "Space", "Home", "End", "PageUp", "PageDown"],
        texts: &["b", "g", "d", "r", "z"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
