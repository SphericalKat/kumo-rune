//! What Kumo animates. Every line comes from Kumo's source, never from ours.

use crate::motion::{Ease, Frame, Keys, Move, What};

/// Tailwind's `ease-out`.
const OUT: Ease = Ease(0.0, 0.0, 0.2, 1.0);
/// `--default-transition-timing-function`.
const DEFAULT: Ease = Ease(0.4, 0.0, 0.2, 1.0);

fn shown(f: &Frame, i: usize) -> f32 {
    if f.parts[i].leaving { 0.0 } else { 1.0 }
}

fn open(f: &Frame, i: usize) -> f32 {
    if f.parts[i].inert { 0.0 } else { 1.0 }
}

const fn popup(at: &'static str, what: What, goal: fn(&Frame, usize) -> f32, start: f32) -> Move {
    Move { at, what, ms: 150.0, ease: DEFAULT, keys: Keys::Either, goal, start: Some(start) }
}

const fn control(at: &'static str, what: What, ms: f64, goal: fn(&Frame, usize) -> f32) -> Move {
    Move { at, what, ms, ease: OUT, keys: Keys::Same, goal, start: None }
}

pub const KUMO: &[Move] = &[
    // collapsible.tsx:216, `transition-[height,opacity] duration-100 ease-out`
    control("fold*-panel", What::Height, 100.0, |f, i| open(f, i) * f.child(i).map_or(0.0, |c| c.goal[3])),
    control("fold*-panel", What::Opacity, 100.0, open),
    // collapsible.tsx:174, `transition-transform duration-100 ease-out`
    control("fold*-trigger/#1", What::HalfTurn, 100.0, |f, i| {
        f.parts[i].parent.map_or(0.0, |p| f32::from(f.parts[p].expanded == Some(true)))
    }),
    // switch.tsx:348, `transition-all duration-150 ease-out`
    control("track/thumb", What::X, 150.0, |f, i| f.parts[i].goal[0] - f.parts[f.parts[i].parent.unwrap_or(i)].goal[0]),
    // switch.tsx:334, `transition-colors duration-150 ease-out`
    control("track", What::Fill, 150.0, |f, i| {
        let thumb = f.parts.iter().find(|p| p.parent == Some(i) && p.path.ends_with("/thumb"));
        thumb.map_or(0.0, |t| f32::from(t.goal[0] > f.parts[i].goal[0] + 1.0))
    }),
    // popover.tsx:194, `transition-[transform,scale,opacity] duration-150`, `scale-90`, `opacity-0`
    popup("pop*-content", What::Opacity, shown, 0.0),
    popup("pop*-content", What::Scale, |f, i| 0.9 + 0.1 * shown(f, i), 0.9),
];
