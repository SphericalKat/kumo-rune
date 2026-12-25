//! Volume, range and disabled sliders: keys, pointer drags and collision.

use std::cell::Cell;

use kumo_rune::{Slider, Theme};
use rune::{Cx, El, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

/// Body width of the sliders in this model, and the thumb width (`src/slider.rs` THUMB).
const WIDTH: f32 = 240.0;
const THUMB: f32 = 16.0;

pub struct State {
    volume: f32,
    low: f32,
    high: f32,
    locked: f32,
    /// Volume, low, high, locked before the action.
    before: Cell<(f32, f32, f32, f32)>,
}

fn init() -> State {
    State { volume: 50.0, low: 20.0, high: 60.0, locked: 50.0, before: Cell::new((50.0, 20.0, 60.0, 50.0)) }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let volume = Slider::new("vol", "Volume", s.volume)
        .step(1.0)
        .width(WIDTH)
        .on_change(|s: &mut State, v| s.volume = v)
        .build(k);
    let range = Slider::range("range", "Range", s.low, s.high)
        .step(1.0)
        .width(WIDTH)
        .on_range_change(|s: &mut State, low, high| {
            s.low = low;
            s.high = high;
        })
        .build(k);
    let locked = Slider::new("locked", "Locked", s.locked)
        .disabled(true)
        .width(WIDTH)
        .on_change(|s: &mut State, v| s.locked = v)
        .build(k);
    let page = col().w_full().h_full().padding(40.0).gap(30.0).items_start().child(volume).child(range).child(locked);
    kumo_rune::root(page, Vec::new())
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn moved_by(app: &App<State>, spot: &str, by: i32) -> Option<f32> {
    let before = app.had_element(spot)?.rect[0];
    let after = app.at(spot)?.rect[0];
    Some(after - before - by as f32)
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let (pv, pl, ph, plock) = s.before.get();
    rule("volume-in-limits", (0.0..=100.0).contains(&s.volume), || format!("{}", s.volume))?;
    rule("range-in-limits", 0.0 <= s.low && s.low <= s.high && s.high <= 100.0, || format!("{} to {}", s.low, s.high))?;
    rule(
        "values-are-whole",
        close(s.volume, s.volume.round()) && close(s.low, s.low.round()) && close(s.high, s.high.round()),
        || format!("{} {} {}", s.volume, s.low, s.high),
    )?;
    rule("disabled-slider-keeps-its-value", close(s.locked, plock), || format!("{plock} to {}", s.locked))?;
    if let Act::Drag(spot, off, by) = act {
        let by = *by;
        match spot.as_str() {
            "Volume" => {
                if by == 0 {
                    rule("press-beside-the-middle-keeps-the-value", close(s.volume, pv), || {
                        format!("pressed {off} px from the middle, volume went {pv} to {}", s.volume)
                    })?;
                } else {
                    let moved_right = by > 0;
                    let good = if moved_right { s.volume >= pv } else { s.volume <= pv };
                    rule("drag-moves-the-value-with-the-pointer", good, || {
                        format!("dragged {by} px from {pv}, got {}", s.volume)
                    })?;
                    if let Some(miss) = moved_by(app, "Volume", by) {
                        rule("drag-moves-the-thumb-by-the-pulled-distance", miss.abs() <= 1.5, || {
                            format!("dragged {by} px, the thumb missed by {miss:.1} px")
                        })?;
                    }
                }
            }
            "Minimum" if by == 0 => {
                rule("press-beside-the-middle-keeps-the-value", close(s.low, pl) && close(s.high, ph), || {
                    format!("pressed {off} px from the middle, range went {pl}..{ph} to {}..{}", s.low, s.high)
                })?;
            }
            "Maximum" if by == 0 => {
                rule("press-beside-the-middle-keeps-the-value", close(s.low, pl) && close(s.high, ph), || {
                    format!("pressed {off} px from the middle, range went {pl}..{ph} to {}..{}", s.low, s.high)
                })?;
            }
            "Minimum" => {
                let good = if by > 0 { s.low >= pl } else { s.low <= pl };
                rule("drag-moves-the-value-with-the-pointer", good, || {
                    format!("dragged {by} px from {pl}, got {}", s.low)
                })?;
                let high = ph.max(s.low);
                rule("dragging-one-thumb-past-the-other-pushes-it", close(s.high, high), || {
                    format!("dragged low from {pl}..{ph} to {}, high is {}, want {high}", s.low, s.high)
                })?;
                if let Some(miss) = moved_by(app, "Minimum", by) {
                    rule("drag-moves-the-thumb-by-the-pulled-distance", miss.abs() <= 1.5, || {
                        format!("dragged {by} px, the low thumb missed by {miss:.1} px")
                    })?;
                }
            }
            "Maximum" => {
                let good = if by > 0 { s.high >= ph } else { s.high <= ph };
                rule("drag-moves-the-value-with-the-pointer", good, || {
                    format!("dragged {by} px from {ph}, got {}", s.high)
                })?;
                let low = pl.min(s.high);
                rule("dragging-one-thumb-past-the-other-pushes-it", close(s.low, low), || {
                    format!("dragged high from {pl}..{ph} to {}, low is {}, want {low}", s.high, s.low)
                })?;
                if let Some(miss) = moved_by(app, "Maximum", by) {
                    rule("drag-moves-the-thumb-by-the-pulled-distance", miss.abs() <= 1.5, || {
                        format!("dragged {by} px, the high thumb missed by {miss:.1} px")
                    })?;
                }
            }
            _ => {}
        }
    }
    if let Act::Key(k) = act {
        let volume = app.had_focus("Volume");
        let low = app.had_focus("Minimum");
        let high = app.had_focus("Maximum");
        if k == "PageUp" || k == "ShiftUp" || k == "ShiftRight" {
            if volume {
                rule("volume-grows-by-ten", close(s.volume, (pv + 10.0).min(100.0)), || {
                    format!("{pv} to {}", s.volume)
                })?;
            }
            if low {
                rule("low-grows-by-ten-to-high", close(s.low, (pl + 10.0).min(ph)), || {
                    format!("{pl} to {} (high {ph})", s.low)
                })?;
            }
            if high {
                rule("high-grows-by-ten", close(s.high, (ph + 10.0).min(100.0)), || format!("{ph} to {}", s.high))?;
            }
        }
        if k == "PageDown" || k == "ShiftDown" || k == "ShiftLeft" {
            if volume {
                rule("volume-shrinks-by-ten", close(s.volume, (pv - 10.0).max(0.0)), || {
                    format!("{pv} to {}", s.volume)
                })?;
            }
            if low {
                rule("low-shrinks-by-ten", close(s.low, (pl - 10.0).max(0.0)), || format!("{pl} to {}", s.low))?;
            }
            if high {
                rule("high-shrinks-by-ten-to-low", close(s.high, (ph - 10.0).max(pl)), || {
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
                rule("volume-arrow-step", close(s.volume, want), || format!("{pv} on {k} to {}", s.volume))?;
            }
            if low && matches!(k.as_str(), "Left" | "Down" | "Home") {
                let want = match k.as_str() {
                    "Home" => 0.0,
                    _ => (pl - 1.0).max(0.0),
                };
                rule("low-arrow-stays-under-high", close(s.low, want), || format!("{pl} on {k} to {}", s.low))?;
            }
            if high && matches!(k.as_str(), "Right" | "Up" | "End") {
                let want = match k.as_str() {
                    "End" => 100.0,
                    _ => (ph + 1.0).min(100.0),
                };
                rule("high-arrow-stays-above-low", close(s.high, want), || format!("{ph} on {k} to {}", s.high))?;
            }
        }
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
        note: |s| s.before.set((s.volume, s.low, s.high, s.locked)),
        drags: &[
            ("Volume", 0, 40),
            ("Volume", 5, 0),
            ("Minimum", 0, 110),
            ("Minimum", 4, 0),
            ("Maximum", 0, -110),
            ("Maximum", -4, 0),
            ("Minimum", 0, -40),
            ("Maximum", 0, 40),
        ],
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
