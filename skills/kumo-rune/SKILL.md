---
name: kumo-rune
description: Cloudflare Kumo design guidance for kumo-rune apps. Use when building or reviewing a Rust app with kumo-rune, styling pages, choosing typography or spacing, adding motion, or building dialogs and popups.
---

# kumo-rune design

Apply these rules when you build or review an app with kumo-rune.
Follow the **Good** examples and avoid the **Avoid** examples.
One Rune point equals one CSS pixel.

For dialogs, use `LayerDialog`.
`Dialog` copies a component that Kumo has deprecated.
For code snippets, use `Code` with `.lang(...)`.

In the examples, `s` is your state, `k` is the theme, `layer` is the list of popups, and `body` and `form` are elements of your own.

## Setup

- Add `kumo-rune = { git = "https://github.com/SphericalKat/kumo-rune", tag = "v0.2.0" }` to `Cargo.toml`. Add `rune` with the same `git` URL and `rev` as in kumo-rune's own `Cargo.toml`. `README.md` has the complete lines and a minimal app.
- Pass `fonts: type_::FONTS` and `families: type_::FAMILIES` in `AppSpec`. Call `.srgb_blend(true)` and `.font_smoothing(rune::FontSmoothing::Off)` on the app.
- Take `let k = Theme::of(cx.system_dark());` in `view` and pass `k` to every `.build(k)`.
- Keep one `Ui` in your state: `ui: Ui::new(|s: &mut State| &mut s.ui)`. Forward the poll hook: `fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool { s.ui.poll(clock, tx) }`.
- Make `let mut layer = Vec::new();` in every `view`. Pass `&mut layer` to each component that asks for it and to `toasts(&s.ui, k, &mut layer)`. Then return `kumo_rune::root(page, layer)`.
- Forward the window's `on_key_capture` hook to `s.ui.key_capture(event, tx)`. F6 then moves focus into the toasts and back. Without that call, F6 does nothing.
- Fill the page with `k.canvas`. `root` reads this fill to choose the highlight colour of selected text.
- Your state owns the open, selected, checked, and typed values. Pass them in, and change them in callbacks. `Ui` holds tooltips, toasts, and copy feedback. Components with a state of their own (`SelectState`, `SuggestState`, `PageState`, `TagInputState`, `DatePickerState`, `SidebarState`, `DeleteState`, `GlobeState`) take a reference and a closure that finds that state in yours.

## Rules

### `content-text-size` Use 14-point content text

Body text, buttons, data, and other controls use 14 points.
Keep 16 points and above for headings and subheadings.
`Text::new` uses 14 on 21.

```rust
// Good
Text::new("Content text").build(k)
// Avoid: Size::Lg is 16 points.
Text::new("Content text").size(Size::Lg).build(k)
```

### `heading-case` Use sentence case for headings

Do not capitalize every word of a heading, and do not set it in uppercase.
Product names keep their capitals.

```rust
// Good
Text::new("Recent requests").heading().level(2).build(k)
// Avoid
Text::new("Recent Requests").heading().level(2).build(k)
Text::new("RECENT REQUESTS").heading().level(2).build(k)
```

### `font-tracking` Leave the letter spacing alone

The `type_` styles have no extra tracking.
Do not add any.

```rust
// Good
text("Worker Metrics").font(type_::LG).color(k.text_default)
// Avoid
text("Worker Metrics").font(type_::LG.tracking(-0.5)).color(k.text_default)
```

### `font-weight` Use weight 600 for headings and 500 for bold inline text

`Text::heading` has weight 600 and `Text::bold` has weight 500.
Do not use weight 700.

```rust
// Good
Text::new("Account settings").heading().level(3).build(k)
Text::new("required").bold().build(k)
// Avoid
text("Account settings").font(TextStyle { weight: 700.0, ..type_::MD }).color(k.text_default)
```

### `related-text-spacing` Put related text closer together

Leave less space between a heading and its description than between them and the next block.

```rust
// Good
col()
    .gap(24.0)
    .items_start()
    .child(
        col()
            .gap(6.0)
            .child(Text::new("Web Analytics").heading().level(3).build(k))
            .child(Text::new("Measure site traffic without changing your code.").build(k)),
    )
    .child(Button::new("Configure").build(k))
// Avoid: every gap is 16 points.
col()
    .gap(16.0)
    .items_start()
    .child(Text::new("Web Analytics").heading().level(3).build(k))
    .child(Text::new("Measure site traffic without changing your code.").build(k))
    .child(Button::new("Configure").build(k))
```

### `text-spacing` Optically align the spacing around text

A line of text is higher than its letters.
Make the vertical padding around text a little smaller than the horizontal padding.
`LayerCard` sets its own padding.

```rust
// Good
surface(col().px(20.0).py(16.0).child(body), k)
// Avoid
surface(col().padding(20.0).child(body), k)
```

### `hover-color-transitions` Change hover colours at once

A colour that fades in under the pointer makes an interface feel slow.
`kumo_rune::root` makes hover colours land at once, so do not add `.hover_motion(...)`.

```rust
// Good
row().px(12.0).py(8.0).radius(8.0).hover_fill(k.tint).child(body)
// Avoid
row()
    .px(12.0)
    .py(8.0)
    .radius(8.0)
    .hover_fill(k.tint)
    .hover_motion(Curve::tween(0.3, Easing::EASE_OUT), Curve::tween(0.3, Easing::EASE_OUT))
    .child(body)
```

### `shadow-borders` Do not put a border on an element with a drop shadow

Draw the edge as a ring: a shadow with a spread of 1 point and no blur.
`surface` and the components do this.
On an element of your own, add the ring as the last shadow.

```rust
// Good
surface(col().px(20.0).py(16.0).child(body), k)
col()
    .px(20.0)
    .py(16.0)
    .radius(8.0)
    .fill(k.base)
    .shadow_outside()
    .box_shadow(Shadow { y: 4.0, blur: 6.0, spread: -1.0, color: k.shadow_drop, ..Shadow::default() })
    .box_shadow(Shadow { spread: 1.0, color: k.line, ..Shadow::default() })
    .child(body)
// Avoid
col()
    .px(20.0)
    .py(16.0)
    .radius(8.0)
    .fill(k.base)
    .border(1.0, k.line)
    .box_shadow(Shadow { y: 4.0, blur: 6.0, spread: -1.0, color: k.shadow_drop, ..Shadow::default() })
    .child(body)
```

### `concentric-border-radius` Use concentric border radii

When two edges are 8 points apart or less, the outer radius is the inner radius plus the padding.

```rust
// Good
col().radius(12.0).padding(4.0).fill(k.recessed).child(col().radius(8.0).padding(12.0).fill(k.base).child(body))
// Avoid
col().radius(12.0).padding(4.0).fill(k.recessed).child(col().radius(12.0).padding(12.0).fill(k.base).child(body))
```

### `icon-alignment` Align icons with the first line of text

Give the icon a box as high as one line of text and centre it there.
The icon then stays on the first line when the text wraps.
A text in a row wraps only when it may shrink, so give it `.grow(1.0)` or `.shrink()`.

```rust
// Good
row()
    .w_full()
    .items_start()
    .gap(8.0)
    .child(row().h(type_::BASE.line_px()).items_center().child(icon(&icons::INFO, 16.0).color(k.text_subtle)))
    .child(Text::new("Text that may wrap onto multiple lines").build(k).grow(1.0))
// Avoid: the icon sits at the middle of the wrapped text.
row()
    .w_full()
    .items_center()
    .gap(8.0)
    .child(icon(&icons::INFO, 16.0).color(k.text_subtle))
    .child(Text::new("Text that may wrap onto multiple lines").build(k).grow(1.0))
```

### `inline-monospace-size` Use the smaller monospaced text inside a sentence

Monospaced letters look larger than Inter at the same size.
`Text::mono` is 13 points, so it fits beside 14-point text.

```rust
// Good
row()
    .gap(4.0)
    .items_baseline()
    .child(Text::new("Edit").build(k))
    .child(Text::new("wrangler.toml").mono().build(k))
    .child(Text::new("to continue.").build(k))
// Avoid
text("wrangler.toml").font(type_::BASE.mono()).color(k.text_default)
```

### `sticky-borders` Separate sticky elements with a border

Content scrolls under a sticky element.
A bottom border shows where the element ends.

```rust
// Good
row()
    .sticky_top(0.0)
    .w_full()
    .px(24.0)
    .py(12.0)
    .fill(k.canvas)
    .border_sides([0.0, 0.0, 1.0, 0.0], k.line)
    .child(body)
// Avoid
row().sticky_top(0.0).w_full().px(24.0).py(12.0).fill(k.canvas).child(body)
```

### `collapse-content-size` Keep content at its full size while it collapses

Text that follows a shrinking box wraps again on every frame.
`Collapsible` clips its content and leaves the size of the content alone.
A `Collapsible` with a `.trigger(...)` of your own opens and closes at once.
In a panel of your own, give the content a fixed width and add `.frame_motion(Anim::INSTANT)`.

```rust
// Good
Collapsible::new(&s.ui, "advanced", "Advanced", body, s.open)
    .on_toggle(|s: &mut State, open| s.open = open)
    .build(k)
col()
    .animated_changes()
    .clip_x()
    .w(if s.open { 256.0 } else { 0.0 })
    .frame_motion(Curve::tween_proportional(0.2, Easing::EASE_OUT))
    .child(col().w(256.0).frame_motion(Anim::INSTANT).child(body))
// Avoid
col().animated_changes().w(if s.open { 256.0 } else { 0.0 }).child(col().w_full().child(body))
```

### `layer-card-nesting` Do not nest `LayerCard`

A `LayerCard` frames its body.
A second card inside it draws a second frame.

```rust
// Good
col()
    .gap(8.0)
    .child(Text::new("Recent requests").heading().level(3).build(k))
    .child(LayerCard::new("Last hour", body, k).build(k))
// Avoid
LayerCard::new("Recent requests", LayerCard::new("Last hour", body, k).build(k), k).build(k)
```

### `dialog-rendering` Build dialogs in every view, open or not

Pass your flag as `open` and always call `build`.
Do not wrap the call in `if`: the dialog then closes with another motion, and it cannot turn back when someone opens it again halfway.

For two dialogs on top of each other, call `LayerDialog::new(&s.ui, key, ...)` with a different `key` and open flag for each, and call `.build(k, layer)` for both in every view.
Pass the same `layer` to both.
The top dialog takes Escape and presses first, and closing it returns focus to the dialog below.
Set `.trigger_key(...)` on a dialog opened from a button so its focus returns there.

```rust
// Good
LayerDialog::new(&s.ui, "edit-worker", "Edit Worker", form, s.open)
    .description("Update this Worker's settings.")
    .on_close(|s: &mut State| s.open = false)
    .action(LayerDialogAction::new("Save").on_press(|s: &mut State| s.open = false))
    .build(k, layer);
// Avoid
if s.open {
    LayerDialog::new(&s.ui, "edit-worker", "Edit Worker", form, true)
        .on_close(|s: &mut State| s.open = false)
        .build(k, layer);
}
```

### `toast-focus` Make toasts reachable with F6

Call `s.ui.key_capture(event, tx)` from the app's `on_key_capture` hook.
F6 moves focus into the toasts and returns it to where it was.
Without that call, F6 does nothing.
While no toast shows, `key_capture` returns `false` and leaves F6 to your app.

```rust
fn capture_key(s: &mut State, event: &rune::KeyEvent, tx: &mut Tx) -> bool {
    s.ui.key_capture(event, tx)
}
```

### `input-events` Check a field on Enter or when focus leaves it

Add the handlers to the text element with `.with(...)`.
`on_submit` runs on Enter, and `on_focus_change` runs with `false` when focus leaves the field.
Use it to save or check a value when someone leaves the field.
For `TagInput` and `SensitiveInput`, call `.on_focus_within_change(...)` on the element that `build` returns.
Pass an error as text, an `El`, or an `Option` of either, with `.error(...)`, to show it under the field.

```rust
Input::new(&s.name)
    .on_edit(|s: &mut State| &mut s.name)
    .with(|e| e.on_submit(|s: &mut State, _tx| s.submitted = true))
    .with(|e| e.on_focus_change(|s: &mut State, focused, _tx| s.left = !focused))
    .build(k)
```

### `popup-focus` Choose where focus goes when a popup opens and closes

Use `initial_focus` to choose the control that takes focus when a dialog or popover opens.
A popover that opens on hover takes no focus.
Use `final_focus` to return focus to a control other than the trigger.
`Dropdown` has `final_focus` too.

```rust
LayerDialog::new(&s.ui, "rename", "Rename", form, s.open)
    .initial_focus("rename-name")
    .final_focus("rename-open")
    .build(k, layer);
```

### `popup-placement` Place a popover beside its trigger

Use `gap` for the distance from the trigger, and `align_offset` to shift the panel along the trigger's edge.
Use `arrow(false)` to hide the arrow, and `anchor` to place the panel next to another element.
A `Tooltip` follows the pointer with `track_cursor_axis`.
Lists (`Select`, `Autocomplete`, `Combobox`) take `side`, `align` and `align_offset` too.
A list opens above its field when there is no room below, and never beside it.

```rust
Popover::new(&s.ui, "help", s.help_open)
    .gap(6.0)
    .align_offset(4.0)
    .initial_focus("help-search")
    .build(Button::new("Help").build(k), k, layer)
```

### `menu-hover` Open a menu on hover, and control a submenu

Use `open_on_hover(true)` on a `Dropdown` to open its menu when the pointer rests on the trigger.
`delay` and `close_delay` set the seconds before the menu opens and before it closes.
A `Submenu` opens on hover by default.
Pass `open` and `on_open_change` to a `Submenu` to keep its state in your app.
Set `close_parent_on_esc(true)` on a `Submenu` so Escape closes the whole menu.

```rust
Dropdown::new(&s.ui, "more", "More", s.more)
    .open_on_hover(true)
    .delay(0.2)
    .build(Button::new("More").build(k), k, layer)
```

```rust
Submenu::new()
    .open(s.sub_open)
    .on_open_change(|s: &mut State, open| s.sub_open = open)
```

### `list-highlight` Control which option lights up in a select

Use `highlight_item_on_hover(false)` on a `Select` when options should not light up under the pointer.
`on_item_highlighted` runs with the id of the highlighted option, or `None`.
On a `Dropdown`, it runs with the label of the highlighted row.

```rust
Select::new(&s.ui, "fruit", &s.fruit, |s: &mut State| &mut s.fruit)
    .highlight_item_on_hover(false)
    .on_item_highlighted(|s: &mut State, id: Option<&str>| s.hovered = id.map(str::to_owned))
    .build(k, layer)
```

### `dialog-dismissal` Keep a dialog open after a press outside it

Use `disable_pointer_dismissal(true)` when a press outside the dialog would lose input, such as an unsaved form.
Escape and the close button still close the dialog.
Use `swipe_direction` on a `LayerDialog` to choose the way a phone sheet closes.

```rust
LayerDialog::new(&s.ui, "edit", "Edit", form, s.open)
    .disable_pointer_dismissal(true)
    .on_close(|s: &mut State| s.open = false)
    .build(k, layer);
```

### `toast-priority` Announce an urgent toast at once

Set `priority(ToastPriority::High)` on a toast that the user must see now, such as a failed save.
A screen reader then announces it at once.
Keep the default, `ToastPriority::Low`, for other toasts.

```rust
s.ui.toast(Toast::new("Save failed").priority(ToastPriority::High), tx);
```

### `translated-words` Translate the fixed words

Set `Theme::words` when the app is not in English.
Copy `Words::ENGLISH` with struct update syntax, and change only the words you need.

```rust
static FRENCH: Words = Words { label_optional: "(facultatif)", ..Words::ENGLISH };
let k = &Theme { words: &FRENCH, ..*Theme::light() };
```

### `date-iso-weeks` Show ISO weeks and day names

Use `iso_weeks(true)` on a `DatePicker` to number weeks by ISO 8601, the international standard for dates.
Each week then starts on Monday, and `week_starts_on` has no effect.
Use `day_state_labels(today, selected)` to set the words that a day's name adds for today and for the selected day.

```rust
DatePicker::new("due", &s.due, |s: &mut State| &mut s.due)
    .iso_weeks(true)
    .day_state_labels("today", "chosen")
    .build(k)
```

### `artifacts-refresh` Reload an Artifacts block on a timer

Use `refresh_interval(seconds)` on `Artifacts` to reload the current place while the window is visible.
It is off until you set it.
Set `render_code` on `ArtifactsOptions` to draw a file's code with your own renderer, and `get_href` to give repository places an address.

```rust
Artifacts::new(&s.ui, &s.artifacts, data, options, |s: &mut State| &mut s.artifacts)
    .refresh_interval(30.0)
    .build(k, layer)
```

## Rune rules

### Give motion to the element that moves

`kumo_rune::root` turns off Rune's automatic layout motion for the page.
An element that must move calls `.animated_changes()` and names its motion.
Use `Curve::tween_proportional` for a change that can turn around halfway: it goes back in the time it has used, as a CSS transition does.
Do not call `tx.motion_curve(...)`, which applies to every element that the change moves.

```rust
col()
    .animated_changes()
    .opacity(if s.open { 1.0 } else { 0.0 })
    .opacity_motion(Curve::tween_proportional(0.2, Easing::EASE_OUT))
    .child(body)
```

### Put every popup into `layer`

A component whose `build` takes `layer` puts its popup there: dialogs, menus, tooltips, selects, and others.
Make one `layer` in every `view`, pass it to all of them, and give it to `kumo_rune::root`.
A popup that is not in that list does not show.

```rust
Tooltip::new(&s.ui, "save-tip", "Save changes").build(Button::new("Save").build(k), k, layer)
```

### Take colours from `Theme` and text from `Text`

The fields of `k` fit light and dark: `k.canvas`, `k.elevated`, `k.recessed`, `k.base`, `k.tint`, `k.line`, `k.text_default`, `k.text_subtle`, and more.
`Text` sets Kumo's sizes and colours and puts the baseline where a browser puts it.
It wraps. Call `.truncate()` for one line.

```rust
col()
    .gap(4.0)
    .child(Text::new("api-gateway").bold().build(k))
    .child(Text::new("Deployed 5 minutes ago").secondary().build(k))
```

### Leave text selectable

`kumo_rune::root` lets people select the text of the page and of popups, except in buttons, links, and other things to press.
Call `.unselectable()` on text that belongs to a control you draw yourself.

```rust
row().unselectable().gap(8.0).child(Text::new("Drag to reorder").secondary().build(k))
```

### Give each stateful component its own key

`Ui` remembers tooltips, copies, menus, and folds by key.
Two components with the same key in one window share that memory.
In a list, put the ID of the row into the key.

```rust
ClipboardText::new(&s.ui, format!("copy-{}", s.id), s.id.clone()).build(k, layer)
```

### Turn hidden elements off

An element with an opacity of 0 takes no input, but it still does while it fades out.
Add `.inert()` as soon as you hide it.
Handlers inside an inert element do not run, so listen for Escape outside it.

```rust
col()
    .animated_changes()
    .opacity(0.0)
    .opacity_motion(Curve::tween_proportional(0.2, Easing::EASE_OUT))
    .inert()
    .a11y_hidden()
    .child(body)
```

Adapted from Cloudflare's `kumo-design` skill, which has the MIT license.
