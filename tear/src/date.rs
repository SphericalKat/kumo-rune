use std::cell::Cell;

use kumo_rune::{DatePicker, DatePickerState, DateValue, Theme};
use rune::{Cx, El, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

fn day(d: u8) -> DateValue {
    DateValue::new(2026, 12, d).unwrap()
}

pub struct State {
    picker: DatePickerState,
    seen: Cell<Option<(u8, u8)>>,
}

fn init() -> State {
    State { picker: DatePickerState::with_range_focus(None, day(12)), seen: Cell::new(None) }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let picker = DatePicker::new("date", &s.picker, |s: &mut State| &mut s.picker)
        .today(day(25))
        .between(day(10), day(22))
        .unavailable(|d| d == day(15))
        .build(k);
    kumo_rune::root(col().w_full().h_full().padding(40.0).items_start().child(picker), Vec::new())
}

fn focused_day(app: &App<State>) -> Option<u8> {
    app.focus().and_then(|e| {
        e.key.as_deref().and_then(|k| k.strip_prefix("date-day-2026-12-")).and_then(|d| d.parse::<u8>().ok())
    })
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let range = s.picker.selected_range().map(|r| (r.start.day(), r.end.day()));
    let before = s.seen.replace(range);
    if let Some((a, b)) = range {
        rule("range-is-ordered", a <= b, || format!("{a} to {b}"))?;
        rule("range-ends-are-in-limits", (10..=22).contains(&a) && (10..=22).contains(&b), || format!("{a} to {b}"))?;
        rule("range-ends-are-enabled", a != 15 && b != 15, || format!("{a} to {b}"))?;
    }
    let focused = s.picker.focused().day();
    rule("focused-day-is-enabled", (10..=22).contains(&focused) && focused != 15, || format!("focused day {focused}"))?;
    if let Some(key) = act.clicked()
        && let Some(d) = key.strip_prefix("date-day-2026-12-").and_then(|d| d.parse::<u8>().ok())
    {
        if d == 15 || !(10..=22).contains(&d) {
            rule("disabled-day-does-not-change-the-range", range == before, || {
                format!("clicked {d}, range went {before:?} to {range:?}")
            })?;
        } else if app.hit && s.picker.view_month().year == 2026 && s.picker.view_month().month == 12 {
            let follows = range.is_some_and(|(a, b)| a == d || b == d) || (range.is_none() && before == Some((d, d)));
            rule("clicking-a-day-moves-an-end-there", follows, || {
                format!("clicked {d}, range went {before:?} to {range:?}")
            })?;
        }
    }
    if matches!(act, Act::Key(k) if matches!(k.as_str(), "Left" | "Right" | "Up" | "Down" | "Home" | "End")) {
        if let Some(from) = focused_day(app) {
            let _ = from;
            rule("arrow-keys-move-to-an-enabled-day", (10..=22).contains(&focused) && focused != 15, || {
                format!("focused day is {focused}")
            })?;
        }
    }
    if matches!(act, Act::Key(k) if k == "Enter" || k == "Space") && focused_day(app).is_some() {
        rule("enter-selects-the-focused-day", range.is_none_or(|(a, b)| a == focused || b == focused), || {
            format!("focused {focused}, range {range:?}")
        })?;
    }
    if app.hit && act.clicked().is_some_and(|c| c.starts_with("date-day-2026-12-")) {
        let _ = before;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "date-picker",
        steps: 12,
        init,
        view,
        poll: None,
        note: |_| {},
        drags: &[],
        spots: &[
            "date-day-2026-12-10",
            "date-day-2026-12-11",
            "date-day-2026-12-12",
            "date-day-2026-12-14",
            "date-day-2026-12-15",
            "date-day-2026-12-16",
            "date-day-2026-12-21",
            "date-day-2026-12-22",
        ],
        keys: &["Tab", "BackTab", "Enter", "Space", "Left", "Right", "Up", "Down", "Home", "End"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
