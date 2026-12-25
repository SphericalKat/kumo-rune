//! What Kumo's Artifacts block animates, and nothing else.

use super::*;

/// A folder caret turns 90 degrees with its folder. The angle reads as the box around the turned square, on the
/// first half of [`What::HalfTurn`]'s scale (`0.5` is a quarter turn).
fn quarter_turn(f: &Frame, i: usize) -> f32 {
    let mut at = Some(i);
    while let Some(j) = at {
        if let Some(expanded) = f.parts[j].expanded {
            return if expanded { 0.5 } else { 0.0 };
        }
        at = f.parts[j].parent;
    }
    0.0
}

pub const MOVES: &[Move] = &[
    // dropdown.tsx:235, as the repository and file menus use: 150 ms on the default curve,
    // from scale 0.95, at once after a key (Base UI utils/popups/store.mjs:421).
    popup("*-menu-content", What::Opacity, Keys::Either, shown),
    popup("*-menu-content", What::Scale, Keys::Either, scale_95),
    // file-tree.tsx:433, `transition-transform motion-reduce:transition-none`, no duration, so
    // kumo-binding.css:32 gives 100 ms on the default curve.
    Move {
        at: "artifacts-tree-row-*/#0/#0",
        what: What::HalfTurn,
        ms: 100.0,
        out: 100.0,
        ease: DEFAULT,
        keys: Keys::Same,
        goal: Goal::At(|f, i, _| quarter_turn(f, i)),
        enters: false,
    },
    // artifacts-shared.tsx:959, the explorer's morph: 200 ms on cubic-bezier(0.2, 0, 0, 1).
    timed("artifacts-path-bar-finder", What::Width, 200.0, DRAWER),
    timed("artifacts-path-bar-finder", What::Fill, 200.0, DRAWER),
    timed("artifacts-path-bar-finder-face", What::Opacity, 200.0, DRAWER),
    timed("artifacts-path-bar-finder-face-focus", What::Opacity, 200.0, DRAWER),
    // artifacts-shared.tsx:1077, `transition-opacity duration-150`.
    timed("artifacts-path-bar-finder-input", What::Opacity, 150.0, DEFAULT),
    // artifacts-shared.tsx:1091, `transition-[opacity,transform,width] duration-150 ease-out`.
    timed("artifacts-path-bar-finder-cancel", What::Opacity, 150.0, OUT),
    timed("artifacts-path-bar-finder-cancel", What::Width, 150.0, OUT),
    timed("artifacts-path-bar-finder-cancel", What::Scale, 150.0, OUT),
    // artifacts-files.tsx:674 and artifacts-repo-browser.tsx:1271: opacity, 150 ms delay then
    // 75 ms on the default curve. Tear's Move has no delay and the watcher samples sparsely while
    // Rune reports nothing moving, so no rule can hold these two yet; see sweep.md.
    // artifacts-repo-browser.tsx:821 and :1332, BRANCH_MOTION: 200 ms on cubic-bezier(0.2, 0, 0, 1).
    timed("artifacts-path-bar-ref-inset", What::Width, 200.0, DRAWER),
    // artifacts-repo-browser.tsx:1312, `transition-transform duration-200 ease-in-out`;
    // Tailwind's ease-in-out is cubic-bezier(0.4, 0, 0.2, 1).
    timed("artifacts-path-bar-sidebar-divider", What::X, 200.0, DEFAULT),
];
