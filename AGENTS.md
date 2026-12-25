# kumo-rune

A Rust port of Kumo, Cloudflare's React design system, on the UI library Rune.
The goal is parity: the same looks, states, behavior and animation as the original. 1 Rune point = 1 CSS pixel.

## Source of truth

- Take every value and behavior from the component source in Kumo's repository (`packages/kumo/src`).
  The examples on Kumo's home page are hand-written and differ from the real components: their breadcrumbs use "/", the component uses a chevron.
- Base UI, under Kumo, defines keyboard, focus and popup behavior. Read its source for those.
- Intended differences are listed in `README.md` under "Differences from Kumo". Add to that list when you create one.

## Parity check

A component is done when each of these matches real Kumo, in light and dark:

- a still of every demo on its docs page;
- every state: hover, pressed, focus by click, focus by keyboard, disabled, open, selected, error;
- every animation, frame by frame, in both directions: position, size and opacity of each moving part;
- its behavior in a page: scrolled out of view, under a dialog, inside a dialog.

End-state stills alone hide broken motion.
A Collapsible that matched in both end states still slid its title sideways while it opened.

`GALLERY_PAGE=<slug> GALLERY_DEMO=<index>` makes the gallery show one demo alone, for captures.

## Rune gotchas

- `kumo_rune::root` turns off Rune's automatic layout animation, because Kumo never animates layout by itself.
  A part that moves calls `.animated_changes()` and names its motion (`opacity_motion`, `animated_height_auto`).
  Give its children `.frame_motion(Anim::INSTANT)` when they must stay still.
- Set motion on the element. `tx.motion_curve` animates the whole window.
- Create text with `say` from `src/base.rs`. It places the baseline as a browser does; for other text, add `.offset(0.0, browser_shift(style))`.
- An element with opacity 0.001 or less takes no pointer input.
- `on_escape` on an inert element never fires.
