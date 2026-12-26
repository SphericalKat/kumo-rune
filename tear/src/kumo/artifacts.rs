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
    // `scale-75` while the finder is closed.
    timed("artifacts-path-bar-finder-cancel", What::Scale, 150.0, OUT),
    // layer-dialog.tsx, as `outer-scrim`.
    Move {
        at: "*-fork-dialog-scrim",
        what: What::Opacity,
        ms: 450.0,
        out: 400.0,
        ease: DRAWER,
        keys: Keys::Same,
        goal: Goal::At(shown),
        enters: true,
    },
    // artifacts-files.tsx:674 and artifacts-repo-browser.tsx:1271: opacity, 150 ms delay then
    // 75 ms on the default curve. Tear's Move has no delay and the watcher samples sparsely while
    // Rune reports nothing moving, so no rule can hold these two yet; see sweep.md.
    // artifacts-repo-browser.tsx:821 and :1332, BRANCH_MOTION: 200 ms on cubic-bezier(0.2, 0, 0, 1).
    timed("artifacts-path-bar-ref-inset", What::Width, 200.0, MORPH),
    // artifacts-repo-browser.tsx:1312, `transition-transform duration-200 ease-in-out`;
    // Tailwind's ease-in-out is cubic-bezier(0.4, 0, 0.2, 1).
    timed("artifacts-path-bar-sidebar-divider", What::X, 200.0, DEFAULT),
    // artifacts-repo-browser.tsx:1312 is the divider's lean; the sidebar's own wrapper is
    // `fileControl` at artifacts-repo-browser.tsx:1290 and the content in artifacts-files.tsx:674.
    // Kumo's returning state is `transition-[opacity,visibility] duration-75` with `delay-150`, and
    // the hidden state has no transition, so a hide is at once. `timed` starts its clock when the
    // value starts to change, so the delay does not show here.
    returning("artifacts-path-bar-sidebar"),
    returning("artifacts-path-bar-controls-content"),
    // artifacts-tabs-mark: components/tabs/tabs.tsx:313, `transition-all duration-200` on the
    // indicator, which moves in X, changes Width, and takes its colour (`bg-kumo-brand`) in Fill.
    timed("artifacts-tabs-mark-*", What::X, 200.0, DEFAULT),
    timed("artifacts-tabs-mark-*", What::Width, 200.0, DEFAULT),
    timed("artifacts-tabs-mark-*", What::Fill, 200.0, DEFAULT),
    // artifacts-repo-browser.tsx:267 RepoSwitcher is a DropdownMenu, so dropdown.tsx:235 applies:
    // 150 ms, `scale-95` and opacity, as the other menus.
    popup("artifacts-header-switcher-content", What::Opacity, Keys::Either, shown),
    popup("artifacts-header-switcher-content", What::Scale, Keys::Either, scale_95),
    // artifacts-actions.tsx:491 ForkDialog is a LayerDialog. The Tear window is 600 points wide,
    // under the 640 point `sm` breakpoint, so the phone sheet applies: layer-dialog.tsx:310 for
    // the backdrop and :332 for the sheet (translate only, 450 ms in, 400 ms out, DRAWER). The
    // sheet has no opacity change below `sm`. The goal is the same as `outer-dialog` in popups.rs.
    Move {
        at: "*-fork-dialog-dialog",
        what: What::Y,
        ms: 450.0,
        out: 400.0,
        ease: DRAWER,
        keys: Keys::Same,
        goal: Goal::At(|f, i, there| {
            let (part, up) = (&f.parts[i], f.parts[i].parent.map_or(0.0, |p| f.parts[p].goal[1]));
            part.goal[1] - up + if there { 0.0 } else { part.goal[3] }
        }),
        enters: true,
    },
];

/// The returning state of a path-bar part: opacity over 75 ms on the way in, at once on the way out.
const fn returning(at: &'static str) -> Move {
    Move {
        at,
        what: What::Opacity,
        ms: 75.0,
        out: 0.0,
        ease: DEFAULT,
        keys: Keys::Same,
        goal: Goal::Timed,
        enters: false,
    }
}
