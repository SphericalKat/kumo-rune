//! Volume, range and disabled sliders: keys, pointer drags and collision.

use std::cell::Cell;

use kumo_rune::{Slider, Theme};
use rune::{Cx, El, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

const WIDTH: f32 = 240.0;
/// Track distance a thumb travels from 0 to 100 in this model (live slider check, $T/live/slider.mjs).
const TRACK: f32 = 220.0;

pub struct State {
    volume: f32,
    low: f32,
    high: f32,
    locked: f32,
    /// Volume, low, high, locked before the action.
    before: Cell<(f32, f32, f32, f32)>,
    /// 0 when the low thumb was used last, 1 for high.
    last: Cell<u8>,
}

fn init() -> State {
    State {
        volume: 50.0,
        low: 20.0,
        high: 60.0,
        locked: 50.0,
        before: Cell::new((50.0, 20.0, 60.0, 50.0)),
        last: Cell::new(0),
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let volume = Slider::new("vol", "Volume", s.volume)
        .step(1.0)
        .width(WIDTH)
        .on_change(|s: &mut State, v| s.volume = v)
        .build(k);
    let range = Slider::range("range", "Range", s.low, s.high)
        .step(1.0)
        .width(WIDTH)
        .on_range_change(|s: &mut State, low, high| {
            let (ol, oh) = (s.low, s.high);
            s.low = low;
            s.high = high;
            let eps = 0.01;
            let low_moved = (low - ol).abs() > eps;
            let high_moved = (high - oh).abs() > eps;
            if low_moved && !high_moved {
                s.last.set(0);
            } else if high_moved && !low_moved {
                s.last.set(1);
            } else if low_moved && high_moved && (ol - oh).abs() > eps {
                s.last.set(if low > ol { 0 } else { 1 });
            }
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

fn want_value(old: f32, by: i32) -> f32 {
    (old + by as f32 * 100.0 / TRACK).clamp(0.0, 100.0).round()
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
        let focus_low = app.had_focus("range-low") || app.had_focus("Minimum");
        let focus_high = app.had_focus("range-high") || app.had_focus("Maximum");
        match spot.as_str() {
            "Volume" | "vol" => {
                if by == 0 {
                    rule("press-beside-the-middle-keeps-the-value", close(s.volume, pv), || {
                        format!("pressed {off} px from the middle, volume went {pv} to {}", s.volume)
                    })?;
                } else {
                    let want = want_value(pv, by);
                    rule("drag-moves-the-value-with-the-pointer", close(s.volume, want), || {
                        format!("dragged {by} px from {pv}, want {want}, got {}", s.volume)
                    })?;
                }
            }
            "range-low" | "range-high" | "Minimum" | "Maximum" => {
                let named_low = matches!(spot.as_str(), "range-low" | "Minimum");
                if by == 0 {
                    rule("press-beside-the-middle-keeps-the-value", close(s.low, pl) && close(s.high, ph), || {
                        format!("pressed {off} px from the middle, range went {pl}..{ph} to {}..{}", s.low, s.high)
                    })?;
                } else {
                    // Base UI push: with both thumbs on one value the last used thumb lies on top
                    // and takes the press; it keeps focus, so focus before the action names it.
                    let _ = (focus_low, focus_high);
                    let moves_low = if (pl - ph).abs() < 0.01 { s.last.get() == 0 } else { named_low };
                    let (want_low, want_high) = if moves_low {
                        let low = want_value(pl, by);
                        (low, ph.max(low))
                    } else {
                        let high = want_value(ph, by);
                        (pl.min(high), high)
                    };
                    rule(
                        "drag-moves-the-value-with-the-pointer",
                        close(s.low, want_low) && close(s.high, want_high),
                        || {
                            format!(
                                "dragged {by} px from {pl}..{ph} ({} moves), want {want_low}..{want_high}, got {}..{}",
                                if moves_low { "low" } else { "high" },
                                s.low,
                                s.high
                            )
                        },
                    )?;
                    let (old, want, key) = if moves_low {
                        (pl, want_low, if named_low { spot.clone() } else { "range-low".into() })
                    } else {
                        (ph, want_high, if named_low { spot.clone() } else { "range-high".into() })
                    };
                    let _ = key;
                    let spot_moved = if moves_low {
                        if app.had_element(spot).is_some() && matches!(spot.as_str(), "range-low" | "Minimum") {
                            spot.clone()
                        } else {
                            "range-low".to_string()
                        }
                    } else if app.had_element(spot).is_some() && matches!(spot.as_str(), "range-high" | "Maximum") {
                        spot.clone()
                    } else {
                        "range-high".to_string()
                    };
                    if let (Some(before), Some(after)) =
                        (app.had_element(&spot_moved).map(|e| e.rect[0]), app.at(&spot_moved).map(|e| e.rect[0]))
                    {
                        let should = (want - old) / 100.0 * TRACK;
                        let missed = (after - before) - should;
                        rule("drag-moves-the-thumb-by-the-pulled-distance", missed.abs() <= 1.5, || {
                            format!(
                                "dragged {by} px from {old} to {want}, thumb moved {:.1} px, want {should:.1}",
                                after - before
                            )
                        })?;
                    }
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
            ("range-low", 0, 110),
            ("range-low", 4, 0),
            ("range-high", 0, -110),
            ("range-high", -4, 0),
            ("range-low", 0, -40),
            ("range-high", 0, 40),
        ],
        spots: &["Volume", "Minimum", "Maximum", "range-low", "range-high", "Locked"],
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
