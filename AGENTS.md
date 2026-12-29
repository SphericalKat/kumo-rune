# kumo-rune

A Rust port of Kumo, Cloudflare's React design system, on the UI library Rune.
The goal is parity: the same looks, states, behavior and animation as the original. 1 Rune point = 1 CSS pixel.
Read this file before each task.

## Source of truth

- Take every value and behavior from the component source in Kumo's repository (`packages/kumo/src`).
  The examples on Kumo's home page are hand-written and differ from the real components: their breadcrumbs use "/", the component uses a chevron.
- Base UI, under Kumo, defines keyboard, focus and popup behavior. Read its source for those.
- A difference from Kumo stays only after the user says yes to it.
  Ask before you settle one, also when you think it is an improvement or a limit of Rune.
  After the yes, list it in `README.md` under "Differences from Kumo".

## Parity check

A component is done when each of these matches real Kumo, in light and dark:

- a still of every demo on its docs page;
- every state: hover, pressed, focus by click, focus by keyboard, disabled, open, selected, error;
- every visual transition between those states, in both directions;
- its behavior in a page: scrolled out of view, under a dialog, inside a dialog.

"Merged" does not mean "done".
Done needs a recording of Kumo and ours side by side for every state and transition of the component.

`GALLERY_PAGE=<slug> GALLERY_DEMO=<index>` makes the gallery show one demo alone, for captures.

## Every visual transition is animated

Take it as given that Kumo animates every visual change: position, size, colour, opacity, blur, rotation, shadow.
A change that lands at once in ours is a bug, unless Kumo's source shows that it lands at once there too.
Ours uses the same property, duration, delay and curve.

Stills prove nothing about motion.
A Collapsible that matched in both end states still slid its title sideways while it opened.

Check every transition in at least one of these ways, and name the way in your report:

- By source: find it in Kumo (`transition*`, `duration-*`, `ease-*`, `animate-*`, `data-starting-style`, `data-ending-style`, keyframes) and in Base UI, and give the line of ours that does the same.
- By frames: record both sides through the change, and compare position, size, colour and opacity over time.

Record frames in the web build of the gallery, because that is what people look at.
Record twice: right after other motion, and after the page has been still for two seconds.
A Switch that animated in the native build jumped to its end in the web build after a pause.

## Release

Push each checked version to `main` at once, without asking.
Do not push other branches.
Update `CHANGELOG.md` with the release entry before tagging a release.
Do not tag a release until the user has seen the recordings and said yes.

## Rune gotchas

- `kumo_rune::root` turns off Rune's automatic layout animation, because Kumo never animates layout by itself.
  A part that moves calls `.animated_changes()` and names its motion (`opacity_motion`, `animated_height_auto`).
  Give its children `.frame_motion(Anim::INSTANT)` when they must stay still.
- Set motion on the element. `tx.motion_curve` animates the whole window.
- Create text with `say` from `src/base.rs`. It places the baseline as a browser does; for other text, add `.offset(0.0, browser_shift(style))`.
- An element with opacity 0.001 or less takes no pointer input.
- `on_escape` on an inert element never fires.
