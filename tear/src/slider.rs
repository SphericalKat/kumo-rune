use std::cell::Cell;

use kumo_rune::{Slider, Theme};
use rune::{Cx, El, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    volume: f32,
    low: f32,
    high: f32,
    locked: f32,
    before: Cell<(f32, f32, f32)>,
}

fn init() -> State {
    State { volume: 50.0, low: 20.0, high: 60.0, locked: 50.0, before: Cell::new((50.0, 20.0, 60.0)) }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let volume = Slider::new("vol", "Volume", s.volume)
        .step(1.0)
        .width(240.0)
        .on_change(|s: &mut State, v| {
            s.before.set((s.volume, s.low, s.high));
            s.volume = v;
        })
        .build(k);
    let range = Slider::range("range", "Range", s.low, s.high)
        .step(1.0)
        .width(240.0)
        .on_range_change(|s: &mut State, low, high| {
            s.before.set((s.volume, s.low, s.high));
            s.low = low;
            s.high = high;
        })
        .build(k);
    let locked = Slider::new("locked", "Locked", s.locked)
        .disabled(true)
        .width(240.0)
        .on_change(|s: &mut State, v| {
            s.before.set((s.volume, s.low, s.high));
            s.locked = v;
        })
        .build(k);
    let page = col().w_full().h_full().padding(40.0).gap(30.0).items_start().child(volume).child(range).child(locked);
    kumo_rune::root(page, Vec::new())
}

fn focused_name(app: &App<State>) -> Option<String> {
    app.focus().and_then(|e| e.accessible_name.or(e.label).or(e.text))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let (pv, pl, ph) = s.before.replace((s.volume, s.low, s.high));
    rule("volume-in-limits", (0.0..=100.0).contains(&s.volume), || format!("{}", s.volume))?;
    rule("range-in-limits", 0.0 <= s.low && s.low <= s.high && s.high <= 100.0, || format!("{} to {}", s.low, s.high))?;
    rule(
        "values-are-whole",
        close(s.volume, s.volume.round()) && close(s.low, s.low.round()) && close(s.high, s.high.round()),
        || format!("{} {} {}", s.volume, s.low, s.high),
    )?;
    rule("disabled-slider-keeps-its-value", close(s.locked, 50.0), || format!("{}", s.locked))?;
    let name = focused_name(app);
    if let Act::Key(k) = act {
        let volume = app.had_focus("Volume");
        let low = app.had_focus("Minimum");
        let high = app.had_focus("Maximum");
        if k == "PageUp" || k == "ShiftUp" || k == "ShiftRight" {
            if volume {
                rule("volume-grows-by-ten", close(s.volume, (pv + 10.0).min(100.0)) || close(s.volume, 100.0), || {
                    format!("{pv} to {}", s.volume)
                })?;
            }
            if low {
                rule("low-grows-by-ten-to-high", close(s.low, (pl + 10.0).min(ph)) || close(s.low, ph), || {
                    format!("{pl} to {} (high {ph})", s.low)
                })?;
            }
            if high {
                rule("high-grows-by-ten", close(s.high, (ph + 10.0).min(100.0)) || close(s.high, 100.0), || {
                    format!("{ph} to {}", s.high)
                })?;
            }
        }
        if k == "PageDown" || k == "ShiftDown" || k == "ShiftLeft" {
            if volume {
                rule("volume-shrinks-by-ten", close(s.volume, (pv - 10.0).max(0.0)) || close(s.volume, 0.0), || {
                    format!("{pv} to {}", s.volume)
                })?;
            }
            if low {
                rule("low-shrinks-by-ten", close(s.low, (pl - 10.0).max(0.0)) || close(s.low, 0.0), || {
                    format!("{pl} to {}", s.low)
                })?;
            }
            if high {
                rule("high-shrinks-by-ten-to-low", close(s.high, (ph - 10.0).max(pl)) || close(s.high, pl), || {
                    format!("{ph} to {} (low {pl})", s.high)
                })?;
            }
        }
        if k == "ShiftHome" {
            if volume {
                rule("volume-shift-home-goes-to-min", close(s.volume, 0.0), || format!("{}", s.volume))?;
            }
            if low {
                rule("low-shift-home-goes-to-min", close(s.low, 0.0), || format!("{}", s.low))?;
            }
            if high {
                rule("high-shift-home-stops-at-low", close(s.high, pl), || format!("{ph} to {} (low {pl})", s.high))?;
            }
        }
        if k == "ShiftEnd" {
            if volume {
                rule("volume-shift-end-goes-to-max", close(s.volume, 100.0), || format!("{}", s.volume))?;
            }
            if low {
                rule("low-shift-end-stops-at-high", close(s.low, ph), || format!("{pl} to {} (high {ph})", s.low))?;
            }
            if high {
                rule("high-shift-end-goes-to-max", close(s.high, 100.0), || format!("{}", s.high))?;
            }
        }
        if matches!(k.as_str(), "Left" | "Right" | "Up" | "Down" | "Home" | "End") {
            if volume {
                let want = match k.as_str() {
                    "Left" | "Down" => (pv - 1.0).max(0.0),
                    "Right" | "Up" => (pv + 1.0).min(100.0),
                    "Home" => 0.0,
                    _ => 100.0,
                };
                rule(
                    "volume-arrow-step",
                    close(s.volume, want) || close(s.volume, if want < pv { 0.0 } else { 100.0 }),
                    || format!("{pv} on {k} to {}", s.volume),
                )?;
            }
            if low && matches!(k.as_str(), "Left" | "Down" | "Home") {
                let want = match k.as_str() {
                    "Home" => 0.0,
                    _ => (pl - 1.0).max(0.0),
                };
                rule("low-arrow-stays-under-high", close(s.low, want) || close(s.low, 0.0), || {
                    format!("{pl} on {k} to {}", s.low)
                })?;
            }
            if high && matches!(k.as_str(), "Right" | "Up" | "End") {
                let want = match k.as_str() {
                    "End" => 100.0,
                    _ => (ph + 1.0).min(100.0),
                };
                rule("high-arrow-stays-above-low", close(s.high, want) || close(s.high, 100.0), || {
                    format!("{ph} on {k} to {}", s.high)
                })?;
            }
        }
        let _ = name;
        if app.had_focus("Locked") {
            rule("locked-slider-ignores-keys", close(s.locked, 50.0), || format!("{}", s.locked))?;
        }
    }
    if app.hit && matches!(act, Act::Click(_) | Act::SlowClick(_)) && act.clicked() == Some("Locked") {
        rule("clicking-a-disabled-slider-changes-nothing", close(s.locked, 50.0), || format!("{}", s.locked))?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "slider",
        steps: 12,
        init,
        view,
        poll: None,
        note: |_| {},
        drags: &[],
        spots: &["Volume", "Minimum", "Maximum", "Locked"],
        keys: &[
            "Tab",
            "BackTab",
            "Left",
            "Right",
            "Up",
            "Down",
            "Home",
            "End",
            "PageUp",
            "PageDown",
            "ShiftLeft",
            "ShiftRight",
            "ShiftUp",
            "ShiftDown",
            "ShiftHome",
            "ShiftEnd",
        ],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
