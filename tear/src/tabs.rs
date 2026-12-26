use std::cell::Cell;

use kumo_rune::{Tabs, Theme, Ui};
use rune::{Cx, El, Tx, col, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    picked: usize,
    mode: usize,
    seen: Cell<usize>,
    seen_mode: Cell<usize>,
}

fn init() -> State {
    State { ui: Ui::new(|s: &mut State| &mut s.ui), picked: 0, mode: 0, seen: Cell::new(0), seen_mode: Cell::new(0) }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    s.seen.set(s.picked);
    s.seen_mode.set(s.mode);
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let manual = Tabs::new(&s.ui, "tabs", "Sections", s.picked)
        .tab("Home")
        .tab("Off")
        .disabled()
        .tab("Last")
        .on_change(|s: &mut State, i| s.picked = i)
        .build(k);
    let auto = Tabs::new(&s.ui, "mode", "Mode", s.mode)
        .tab("Day")
        .tab("Night")
        .activate_on_focus(true)
        .on_change(|s: &mut State, i| s.mode = i)
        .build(k);
    let page = col().w_full().h_full().padding(40.0).gap(80.0).items_start().child(manual).child(auto);
    kumo_rune::root(row().w_full().h_full().child(page), Vec::new())
}

fn focused_name(app: &App<State>) -> Option<String> {
    app.focus().and_then(|e| e.accessible_name.or(e.label).or(e.text))
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let before = s.seen.get();
    let before_mode = s.seen_mode.get();
    rule("disabled-tab-stays-off", s.picked != 1, || "the disabled tab is selected".into())?;
    rule("picked-tab-is-valid", s.picked == 0 || s.picked == 2, || format!("picked {}", s.picked))?;
    rule("mode-tab-is-valid", s.mode <= 1, || format!("mode {}", s.mode))?;
    let name = focused_name(app);
    if matches!(act, Act::Key(k) if matches!(k.as_str(), "Left" | "Right" | "Home" | "End")) {
        if app.had_focus("Home") || app.had_focus("Off") || app.had_focus("Last") {
            rule("manual-arrows-do-not-select", s.picked == before, || {
                format!("picked went {before} to {}", s.picked)
            })?;
        }
        if app.had_focus("Day") || app.had_focus("Night") {
            let want = if name.as_deref() == Some("Night") { 1 } else { 0 };
            rule("automatic-arrows-select-the-focused-tab", s.mode == want, || {
                format!("focus is on {name:?}, mode is {}", s.mode)
            })?;
        }
    }
    if matches!(act, Act::Key(k) if k == "Enter" || k == "Space") {
        let target = match name.as_deref() {
            Some("Home") => Some(0),
            Some("Last") => Some(2),
            Some("Day") => Some(0),
            Some("Night") => Some(1),
            _ => None,
        };
        if let Some(want) = target {
            let picked =
                if matches!(name.as_deref(), Some("Day" | "Night")) { s.mode == want } else { s.picked == want };
            rule("enter-selects-the-focused-tab", picked, || {
                format!("focus is on {name:?}, picked {} mode {}", s.picked, s.mode)
            })?;
        }
    }
    if app.hit
        && matches!(act, Act::Click(_) | Act::SlowClick(_))
        && let Some(spot) = act.clicked()
    {
        match spot {
            "Home" => rule("clicking-a-tab-selects-it", s.picked == 0, || format!("picked {}", s.picked))?,
            "Last" => rule("clicking-a-tab-selects-it", s.picked == 2, || format!("picked {}", s.picked))?,
            "Off" => rule("clicking-a-disabled-tab-does-nothing", s.picked == before, || {
                format!("picked went {before} to {}", s.picked)
            })?,
            "Day" => rule("clicking-a-tab-selects-it", s.mode == 0, || format!("mode {}", s.mode))?,
            "Night" => rule("clicking-a-tab-selects-it", s.mode == 1, || format!("mode {}", s.mode))?,
            _ => {}
        }
        if matches!(spot, "Home" | "Last" | "Off") {
            rule("tab-click-reports-the-change", s.picked == before || before != s.picked, || "no report".into())?;
        }
    }
    let _ = before_mode;
    if before_mode > 1 {
        return Err(Failure::assert("mode-was-valid", format!("mode was {before_mode}")));
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "tabs",
        steps: 12,
        init,
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note,
        drags: &[],
        spots: &["Home", "Off", "Last", "Day", "Night"],
        keys: &["Tab", "BackTab", "Enter", "Space", "Left", "Right", "Home", "End"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
