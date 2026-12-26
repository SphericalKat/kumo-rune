//! What Kumo animates. Every line comes from Kumo's source, never from ours.
//!
//! The paths are ours: `*-panel` is any part whose key ends in "-panel".

use std::sync::LazyLock;

use crate::motion::{Ease, Frame, Goal, Keys, Move, What};

mod artifacts;
mod controls;
mod layout;
mod popups;

pub static KUMO: LazyLock<Vec<&'static Move>> =
    LazyLock::new(|| [popups::MOVES, controls::MOVES, layout::MOVES, artifacts::MOVES].into_iter().flatten().collect());

/// Tailwind's `ease-out`.
const OUT: Ease = Ease(0.0, 0.0, 0.2, 1.0);
/// CSS `ease-out`.
const CSS_OUT: Ease = Ease(0.0, 0.0, 0.58, 1.0);
/// Tailwind `ease-[cubic-bezier(0.2,0,0,1)]` in the Artifacts block.
const MORPH: Ease = Ease(0.2, 0.0, 0.0, 1.0);
/// `--default-transition-timing-function`.
const DEFAULT: Ease = Ease(0.4, 0.0, 0.2, 1.0);
/// layer-dialog.tsx:310.
const DRAWER: Ease = Ease(0.32, 0.72, 0.0, 1.0);
/// `--sidebar-easing`.
const SIDEBAR: Ease = Ease(0.77, 0.0, 0.175, 1.0);
/// toast.tsx:415.
const TOAST: Ease = Ease(0.22, 1.0, 0.36, 1.0);

type Value = fn(&Frame, usize, bool) -> f32;

const fn popup(at: &'static str, what: What, keys: Keys, goal: Value) -> Move {
    Move { at, what, ms: 150.0, out: 150.0, wait: 0.0, ease: DEFAULT, keys, goal: Goal::At(goal), enters: true }
}

const fn control(at: &'static str, what: What, ms: f64, goal: Value) -> Move {
    Move { at, what, ms, out: ms, wait: 0.0, ease: OUT, keys: Keys::Same, goal: Goal::At(goal), enters: false }
}

const fn timed(at: &'static str, what: What, ms: f64, ease: Ease) -> Move {
    Move { at, what, ms, out: ms, wait: 0.0, ease, keys: Keys::Same, goal: Goal::Timed, enters: false }
}

fn shown(_: &Frame, _: usize, there: bool) -> f32 {
    f32::from(there)
}

/// Ours keeps a tooltip that goes at once for a moment, see `Frame::is_cut`.
fn tip_shown(f: &Frame, i: usize, there: bool) -> f32 {
    f32::from(there && !f.is_cut(i))
}

fn scale_95(_: &Frame, _: usize, there: bool) -> f32 {
    if there { 1.0 } else { 0.95 }
}

fn scale_90(_: &Frame, _: usize, there: bool) -> f32 {
    if there { 1.0 } else { 0.9 }
}

fn open(f: &Frame, i: usize, _: bool) -> f32 {
    f32::from(!f.parts[i].inert)
}
