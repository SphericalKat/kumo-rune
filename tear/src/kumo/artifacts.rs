//! What Kumo's Artifacts block animates, and nothing else.

use super::*;

pub const MOVES: &[Move] = &[
    // dropdown.tsx:235, as the repository and file menus use: 150 ms on the default curve,
    // from scale 0.95, at once after a key (Base UI utils/popups/store.mjs:421).
    popup("*-menu-content", What::Opacity, Keys::Either, shown),
    popup("*-menu-content", What::Scale, Keys::Either, scale_95),
    // file-tree.tsx:433, `transition-transform motion-reduce:transition-none`, no duration, so
    // kumo-binding.css:32 gives 100 ms on the default curve. A quarter turn starts and ends with
    // the same box width (1), so a goal at 1 would look finished on the first frame; hold its time.
    timed("artifacts-tree-row-*/#0/#0", What::HalfTurn, 100.0, DEFAULT),
    // artifacts-shared.tsx:959, the explorer's morph: 200 ms on cubic-bezier(0.2, 0, 0, 1).
    timed("artifacts-path-bar-finder", What::Width, 200.0, MORPH),
    timed("artifacts-path-bar-finder", What::Fill, 200.0, MORPH),
    timed("artifacts-path-bar-finder-face", What::Opacity, 200.0, MORPH),
    timed("artifacts-path-bar-finder-face-focus", What::Opacity, 200.0, MORPH),
    // artifacts-shared.tsx:1077, `transition-opacity duration-150`.
    timed("artifacts-path-bar-finder-input", What::Opacity, 150.0, DEFAULT),
    // artifacts-shared.tsx:1091, `transition-[opacity,transform,width] duration-150 ease-out`.
    timed("artifacts-path-bar-finder-cancel", What::Opacity, 150.0, OUT),
    timed("artifacts-path-bar-finder-cancel", What::Width, 150.0, OUT),
    // `scale-75` while the finder is closed. Tailwind sets `scale`, which the transition does not name, so it jumps, as
    // live Kumo does.
    timed("artifacts-path-bar-finder-cancel", What::Scale, 0.0, OUT),
    // layer-dialog.tsx, as `outer-scrim`.
    // artifacts-files.tsx:674 and artifacts-repo-browser.tsx:1271: opacity, 150 ms delay then
    // 75 ms on the default curve. Tear's Move has no delay and the watcher samples sparsely while
    // Rune reports nothing moving, so no rule can hold these two yet; see sweep.md.
    // artifacts-repo-browser.tsx:821 and :1332, BRANCH_MOTION: 200 ms on cubic-bezier(0.2, 0, 0, 1).
    timed("artifacts-path-bar-ref-inset", What::Width, 200.0, MORPH),
    // artifacts-repo-browser.tsx:1312, `transition-transform duration-200 ease-in-out`;
    // Tailwind's ease-in-out is cubic-bezier(0.4, 0, 0.2, 1).
    timed("artifacts-path-bar-sidebar-divider", What::X, 200.0, DEFAULT),
    // artifacts-repo-browser.tsx:1270 and :1289, `transition-[opacity,visibility] delay-150 duration-75` on the way back
    // to Files, and no transition on the way to Commits. The slot is empty on Commits. In the narrow bar, which no
    // model shows, it has no transition.
    returning("artifacts-path-bar-sidebar", |f, i, _| f32::from(f.child_stays(i))),
    // artifacts-files.tsx:672, the same around the finder.
    returning("artifacts-path-bar-controls-content", finder_shown),
    // artifacts-tabs-mark: components/tabs/tabs.tsx:313, `transition-all duration-200` on the
    // indicator, which moves in X, changes Width, and takes its colour (`bg-kumo-brand`) in Fill.
    timed("artifacts-tabs-mark-*", What::X, 200.0, DEFAULT),
    timed("artifacts-tabs-mark-*", What::Width, 200.0, DEFAULT),
    timed("artifacts-tabs-mark-*", What::Fill, 200.0, DEFAULT),
    // artifacts-repo-browser.tsx:267 RepoSwitcher is a DropdownMenu, so dropdown.tsx:235 applies:
    // 150 ms, `scale-95` and opacity, as the other menus.
    popup("artifacts-header-switcher-content", What::Opacity, Keys::Either, shown),
    popup("artifacts-header-switcher-content", What::Scale, Keys::Either, scale_95),
    // artifacts-actions.tsx:491 ForkDialog is a LayerDialog. The model tells the block that the window is 768 points wide,
    // so the `sm:` values apply: layer-dialog.tsx:310 for the backdrop, :332 for the panel, 200 ms both ways and 8 points
    // up from below.
    desktop("*-fork-dialog-scrim", What::Opacity, shown),
    desktop("*-fork-dialog-dialog", What::Opacity, shown),
    desktop("*-fork-dialog-dialog", What::Y, |f, i, there| {
        let (part, up) = (&f.parts[i], f.parts[i].parent.map_or(0.0, |p| f.parts[p].goal[1]));
        part.goal[1] - up + if there { 0.0 } else { 8.0 }
    }),
];

/// The file controls are hidden while the finder is open (artifacts-files.tsx:672, `finderOpen` alone). A dialog makes
/// the whole page inert, its parent included, and does not open the finder, so only an inert part under a live parent
/// counts as hidden.
fn finder_shown(f: &Frame, i: usize, _: bool) -> f32 {
    let part = &f.parts[i];
    f32::from(!(part.inert && part.parent.is_some_and(|p| !f.parts[p].inert)))
}

/// A part of the path bar that hides at once, waits 150 ms on the way back and fades in 75 ms.
const fn returning(at: &'static str, goal: Value) -> Move {
    Move {
        at,
        what: What::Opacity,
        ms: 75.0,
        out: 0.0,
        wait: 150.0,
        ease: DEFAULT,
        keys: Keys::Same,
        goal: Goal::At(goal),
        enters: false,
    }
}

/// A part of a LayerDialog in a window of at least 640 points.
const fn desktop(at: &'static str, what: What, goal: Value) -> Move {
    Move {
        at,
        what,
        ms: 200.0,
        out: 200.0,
        wait: 0.0,
        ease: DRAWER,
        keys: Keys::Same,
        goal: Goal::At(goal),
        enters: true,
    }
}
