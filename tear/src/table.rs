use std::cell::Cell;

use kumo_rune::{CheckCell, CheckHead, Column, Table, Text, Theme};
use rune::{Cx, El, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    a: bool,
    b: bool,
    c: bool,
    before: Cell<(bool, bool, bool)>,
}

fn init() -> State {
    State { a: false, b: false, c: false, before: Cell::new((false, false, false)) }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let all = s.a && s.c;
    let mixed = s.a != s.c;
    let head = CheckHead::new(all).indeterminate(mixed).on_change(|s: &mut State, on| {
        s.before.set((s.a, s.b, s.c));
        s.a = on;
        s.c = on;
    });
    let table = Table::new("People", [Column::check(head), Column::new("Name")])
        .row([
            CheckCell::new(s.a)
                .label("Select Alpha")
                .on_change(|s: &mut State, on| {
                    s.before.set((s.a, s.b, s.c));
                    s.a = on;
                })
                .build(k),
            Text::new("Alpha").build(k),
        ])
        .row([
            CheckCell::new(s.b)
                .disabled(true)
                .label("Select Beta")
                .on_change(|s: &mut State, on| {
                    s.before.set((s.a, s.b, s.c));
                    s.b = on;
                })
                .build(k),
            Text::new("Beta").build(k),
        ])
        .row([
            CheckCell::new(s.c)
                .label("Select Gamma")
                .on_change(|s: &mut State, on| {
                    s.before.set((s.a, s.b, s.c));
                    s.c = on;
                })
                .build(k),
            Text::new("Gamma").build(k),
        ])
        .build(k);
    kumo_rune::root(col().w_full().h_full().padding(40.0).items_start().child(table), Vec::new())
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let changed = match act {
        Act::Click(_) | Act::SlowClick(_) => {
            app.hit && matches!(act.clicked(), Some("Select Alpha" | "Select Gamma" | "Select all rows"))
        }
        Act::Key(k) if k == "Space" => {
            (app.had_focus("Select Alpha") || app.had_focus("Select Gamma") || app.had_focus("Select all rows"))
                && !app.at("Select Alpha").is_some_and(|e| e.disabled)
        }
        _ => false,
    };
    let now = (s.a, s.b, s.c);
    let (pa, pb, pc) = if changed { s.before.replace(now) } else { now };
    s.before.set(now);
    rule("disabled-row-stays-unselected", !s.b && !pb, || format!("a {} b {} c {}", s.a, s.b, s.c))?;
    let header_want = !(pa && pc);
    let clicked = act.clicked().filter(|_| app.hit);
    if matches!(act, Act::Click(_) | Act::SlowClick(_)) {
        match act.clicked() {
            Some("Select Alpha") if app.hit => {
                rule("alpha-checkbox-toggles", s.a != pa, || format!("{pa} to {}", s.a))?
            }
            Some("Select Gamma") if app.hit => {
                rule("gamma-checkbox-toggles", s.c != pc, || format!("{pc} to {}", s.c))?
            }
            Some("Select Beta") => rule("beta-checkbox-does-nothing", !s.b && s.a == pa && s.c == pc, || {
                format!("a {} b {} c {}", s.a, s.b, s.c)
            })?,
            Some("Select all rows") if app.hit => {
                rule(
                    "header-selects-or-clears-enabled-rows",
                    s.a == header_want && s.c == header_want && !s.b,
                    || format!("want {header_want}, got a {} b {} c {}", s.a, s.b, s.c),
                )?;
            }
            _ => {}
        }
    }
    let _ = clicked;
    if matches!(act, Act::Key(k) if k == "Space") {
        if app.had_focus("Select Alpha") {
            rule("space-toggles-alpha", s.a != pa, || format!("{pa} to {}", s.a))?;
        }
        if app.had_focus("Select Gamma") {
            rule("space-toggles-gamma", s.c != pc, || format!("{pc} to {}", s.c))?;
        }
        if app.had_focus("Select all rows") {
            rule("space-toggles-the-header", s.a == header_want && s.c == header_want, || {
                format!("want {header_want}, got a {} c {}", s.a, s.c)
            })?;
        }
        if app.had_focus("Select Beta") {
            rule("space-does-nothing-to-the-disabled-row", !s.b && s.a == pa && s.c == pc, || {
                format!("a {} b {} c {}", s.a, s.b, s.c)
            })?;
        }
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "table-select",
        steps: 12,
        init,
        view,
        poll: None,
        note: |_| {},
        drags: &[],
        spots: &["Select all rows", "Select Alpha", "Select Beta", "Select Gamma"],
        keys: &["Tab", "BackTab", "Space", "Enter"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
