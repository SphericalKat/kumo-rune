# kumo-rune

kumo-rune is a Rust component library that draws Cloudflare's Kumo design system (https://kumo-ui.com/) with Rune (https://github.com/anomalyco/rune), a GPU-rendered Rust UI framework.
The components and theme copy Kumo v2.22.0 (commit `e300bc4e`), which Cloudflare publishes under the MIT license.
This is an unofficial port.
It is not affiliated with Cloudflare.

See every component, with its demos, in the [gallery](https://sphericalkat.github.io/kumo-rune/).
The [changelog](CHANGELOG.md) lists the changes in each version.

## Add it to your app

kumo-rune is not published on crates.io.
Use it as a git dependency, because Rune is also a git dependency.

Your app must use the same Rune `git` URL and `rev` as kumo-rune.
Otherwise Cargo builds two copies of Rune, and the Rune types in your app do not match the types in kumo-rune.
The Rune revision in kumo-rune 0.3.1 is `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`.

Add these lines to your `Cargo.toml`:

```toml
[dependencies]
kumo-rune = { git = "https://github.com/SphericalKat/kumo-rune", tag = "v0.3.1" }
rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
```

Use Rust 1.99.1.
The repository's `rust-toolchain.toml` selects channel `1.99.1`, the `clippy` and `rustfmt` components, and the `wasm32-unknown-unknown` target.

## Minimal app

Save this code as `src/main.rs`:

```rust
use kumo_rune::{Button, LayerDialog, Switch, Text, Theme, Toast, Ui, toasts, type_};
use rune::{App, AppSpec, Cx, El, KeyEvent, Tx, col};

struct State {
    ui: Ui,
    dialog_open: bool,
    notify: bool,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        dialog_open: false,
        notify: false,
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn capture_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    s.ui.key_capture(event, tx)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();

    let page = col()
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(16.0)
        .fill(k.canvas)
        .items_start()
        .child(Text::new("Kumo for Rune").heading().level(1).build(k))
        .child(
            Button::new("Open dialog")
                .primary()
                .on_press(|s: &mut State| s.dialog_open = true)
                .build(k),
        )
        .child(
            Button::new("Show toast")
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.ui.toast(Toast::new("Saved"), tx);
                })
                .build(k),
        )
        .child(
            Switch::new("Notify", s.notify)
                .text()
                .on_change(|s: &mut State, on| s.notify = on)
                .build(k),
        );

    let body = Text::new("The dialog sits in the layer.").build(k);
    LayerDialog::new(&s.ui, "example-dialog", "Example", body, s.dialog_open)
        .on_close(|s: &mut State| s.dialog_open = false)
        .build(k, &mut layer);
    toasts(&s.ui, k, &mut layer);

    kumo_rune::root(page, layer)
}

fn main() {
    App::new(AppSpec::<State> {
        fonts: type_::FONTS,
        families: type_::FAMILIES,
        poll: Some(poll),
        ..AppSpec::new("Kumo for Rune", (640.0, 480.0), init, view)
    })
    .on_key_capture(capture_key)
    .srgb_blend(true)
    .font_smoothing(rune::FontSmoothing::Off)
    .run();
}
```

The parts of this app:

- `type_::FONTS` and `type_::FAMILIES` load the Inter fonts and set the sans and mono families.
- `Theme::of(cx.system_dark())` takes the light or the dark theme, as the system asks.
- `layer` collects the popups. `kumo_rune::root(page, layer)` draws them over `page`.
- `Ui` holds what the components remember between frames: tooltips, toasts, copy feedback, and more. Keep one per window, and call `Ui::poll` from `AppSpec::poll`.
- `srgb_blend(true)` and `font_smoothing(rune::FontSmoothing::Off)` make text and see-through colours look as they do in a browser.
- `capture_key` passes key events to `s.ui.key_capture(event, tx)` from the app's `on_key_capture` hook. F6 then moves focus into the toasts and back. Without that call, F6 does nothing. While no toast shows, `key_capture` returns `false` and leaves F6 to your app.

## State and popups

Your app owns the open, selected, checked, and typed values.
A component reads them from your state and calls your callback with the next value.
For example, `LayerDialog` takes `open` and `on_close`, `Switch` takes `on` and `on_change`, and `Tabs` takes `selected` and `on_change`.

Some components also have a state of their own, such as `SelectState`, `DatePickerState`, `PageState`, `TagInputState`, `SuggestState`, `SidebarState`, `DeleteState`, and `GlobeState`.
Keep that state in yours.
Pass a reference to it and a closure that finds it: `|s: &mut State| &mut s.select`.

A component that opens a popup takes `layer: &mut Vec<El>` in `build`.
Make one `layer` in every `view`, pass it to all of these components, and give it to `kumo_rune::root`.
Build a dialog in every `view`, also while it is closed.
It then plays its closing animation as Kumo does.

People can select the text of a page and of its popups, as on a web page.
Text in buttons, links, and other things to press is left out.
Call `.unselectable()` on an element to leave out its text too.

## Options for common needs

Each builder has more options than the list below.
Run `cargo doc --open` in your project to see them all.

- **Translation:** set `Theme::words` to a `Words` value. `Words::ENGLISH` holds the built-in English text.
- **Themes:** pick a built-in `ThemePreset` (24 presets) or adaptive `ThemeFamily` (14 paired light/dark families via `family.theme(dark)`), or derive a contrast-checked `Theme` from a `ColorScheme` with `Theme::from_scheme` or `ThemeEngine` (`contrast`, `surface_elevation`, `accent_tint_strength`, `words`). Pass the theme to `kumo_rune::root_themed` so page text selection uses `k.selection_page`.
- **Focus:** `initial_focus` and `final_focus` on `Dialog`, `LayerDialog`, and `Popover` choose the control that takes focus when the popup opens and closes. `Dropdown` has `final_focus` too.
- **Hover menus:** `open_on_hover` on `Dropdown` and `Popover`. On `Dropdown`, `delay` and `close_delay` set the seconds. On `Popover`, `open_on_hover` takes the delay. A `Submenu` opens on hover by default.
- **Submenus:** `open` and `on_open_change` keep a submenu's state in your app. `close_parent_on_esc` closes the whole menu on Escape.
- **Popover placement:** `side`, `align`, `gap`, `align_offset`, `arrow`, and `anchor` on `Popover`. `side` and `align` also work on `Tooltip`, and `track_cursor_axis` makes it follow the pointer.
- **Dialog dismissal:** `disable_pointer_dismissal` keeps a dialog open after a press outside it. `modal` sets what the page behind does. `swipe_direction` sets how a phone sheet closes.
- **Lists:** `side`, `align`, and `align_offset` on `Select`, `Autocomplete`, and `Combobox` place the list. The list opens above its field when there is no room below, and never beside it.
- **Highlights:** `highlight_item_on_hover` and `on_item_highlighted` on `Select` and `Dropdown`.
- **Fields:** `.with(|e| e.on_submit(...))` and `.with(|e| e.on_focus_change(...))` on `Input`, `InputArea`, and `InputGroup`.
- **Dates:** `iso_weeks` on `DatePicker` numbers weeks by ISO 8601, the international standard, with Monday as the first day. `day_state_labels` sets the words for today and the selected day.
- **Toasts:** `priority` sets how a screen reader announces a toast. `on_close` runs when the toast starts to close.
- **Artifacts:** `refresh_interval` on `Artifacts`. `render_code` and `get_href` on `ArtifactsOptions` draw a file's code and give places their addresses.

**Audio and video in Artifacts:** the block plays audio and video files with Rune's player.
The operating system decodes each file, so the formats depend on the platform.

- **macOS:** MP3, WAV, M4A, FLAC, AAC, Ogg, MP4, MOV, and M4V play. WebM audio plays too. WebM video shows the file card.
- **Windows:** the codecs that Media Foundation has installed decide what plays.
- **Linux:** install GStreamer 1.0 first. On Debian and Ubuntu, install `gstreamer1.0-plugins-base`, `gstreamer1.0-plugins-good`, `gstreamer1.0-plugins-bad`, and `gstreamer1.0-libav`.

A file that the player cannot play shows its file card. The card has an Open button when the app sets `open`.

## Use the design skill

`skills/kumo-rune/SKILL.md` holds design rules for coding agents, with an example in Rust for each rule.
It follows the `kumo-design` skill that Cloudflare publishes for Kumo.
Run this command in your project to add it:

```sh
npx skills add https://github.com/SphericalKat/kumo-rune/tree/main/skills/kumo-rune
```

You can also copy the folder `skills/kumo-rune` into the skills folder of your agent.
For Claude Code, that is `.claude/skills/`.

## Components

### Actions

| Component | Description |
| --- | --- |
| `Button` | A button with a label, an icon, or both. |
| `ButtonGroup` | A row of joined buttons. |
| `Toolbar` | Buttons, links and fields joined in one bar. |

### Forms

| Component | Description |
| --- | --- |
| `Checkbox` | A box to tick, with optional mixed and invalid states. |
| `CheckboxGroup` | A set of checkboxes under one legend. |
| `RadioGroup` | One choice from a few, in list, card, or segmented appearance. |
| `Switch` | An on/off switch. |
| `SwitchGroup` | A set of switches under one legend. |
| `Field` | A label, a control, and a description or error under it. |
| `Label` | The name of a control, with an optional note and trailing element. |
| `Input` | A single-line text field. |
| `InputArea` | A text field with several lines and a corner handle to resize it. It can also grow with its text. |
| `InputGroup` | A text field with parts inside its frame: an icon, a suffix, or a button. |
| `SensitiveInput` | A field that hides its value until someone shows it. |
| `TagInput` | A field that turns what you type into tags. |
| `Slider` | A number, or a range between two numbers, on a track. |
| `DatePicker` | A calendar month where someone chooses a day, several days, or a range of days. |
| `Select` | One choice, or several, from a list that opens at the field. |
| `Autocomplete` | A text field that suggests ways to finish what you type. |
| `Combobox` | One choice, or several, from a long list that you search by typing. |

### Text and data

| Component | Description |
| --- | --- |
| `Text` | Text in Kumo's sizes and colours. It wraps, or ends with an ellipsis after one line. |
| `Link` | A text link that opens a URL or runs a press handler. |
| `Badge` | A small label for a state or a count. |
| `StatusDot` | A 7-point dot that shows a state. |
| `Banner` | A message across the width of its parent. |
| `LayerCard` | A card with a quiet header and a raised body. |
| `Meter` | A bar that shows how much of a limit is used. |
| `ClipboardText` | Text with a button that copies it. It can hide the text. |
| `InlineCopyText` | A short value that copies itself when pressed, with an icon on hover or keyboard focus. |
| `Code` | A block of code with syntax colours. It can show line numbers, marked lines, and a copy button. |
| `HighlightedText` | Text with the matches of a search marked. |
| `Empty` | A placeholder to show when there is nothing to list. |
| `Grid` | A grid of children in columns, chosen by the available width. |
| `Column` | One column of a `Table`. |
| `Table` | Rows and columns of data. |
| `Flow` | A diagram of steps, branches and connectors. |
| `Loader` | A turning ring for work without a known end. |
| `SkeletonLine` | A placeholder for one line of text. |
| `CloudflareLogo` | The Cloudflare logo. |
| `PoweredByCloudflare` | A badge that links to Cloudflare. |

### Navigation

| Component | Description |
| --- | --- |
| `Breadcrumbs` | A trail of links that shows where a page sits in the app. |
| `Tabs` | A row of pages, one of them open. |
| `Pagination` | Buttons and a field that move between pages. |
| `Collapsible` | A title that folds its content away. |
| `TableOfContents` | Links to the headings of a page. |
| `Sidebar` | The navigation beside a page, and a drawer in a narrow window. Its parts start with `Sidebar`: `SidebarHeader`, `SidebarContent`, `SidebarFooter`, `SidebarGroup`, `SidebarMenu`, `SidebarMenuButton`, `SidebarTrigger`, and more. |

### Popups

| Component | Description |
| --- | --- |
| `Dialog` | A modal dialog: a question or a form over the window. Kumo has deprecated it: use `LayerDialog`. |
| `LayerDialog` | A dialog with a raised page inside a tinted frame. |
| `Popover` | A small panel beside its trigger. |
| `Tooltip` | A name or a hint that shows while the pointer rests on a control, or while the keyboard focuses it. |
| `Toast` | A short message in the corner of the window. |
| `CommandPalette` | A window-wide search for commands and pages. |
| `CommandPaletteDialog` | A modal dialog that holds a command palette or another view. |
| `CommandPalettePanel` | A command palette panel without the dialog around it, for swapping views in one dialog. |
| `Dropdown` | A menu of commands under a trigger. |

### Charts

| Component | Description |
| --- | --- |
| `ChartLegend` | Legend items for charts, large and stacked or small and inline. |
| `TimeseriesChart` | A time-series line or stacked bar chart. |
| `PieChart` | A pie chart drawn from named slices. |
| `SankeyChart` | A Sankey diagram of flows between nodes. |
| `BubbleMap` | A map with a bubble at each row's longitude and latitude, sized by value. |
| `ChoroplethMap` | A map that shades regions by value, joining rows to features by a property name. |
| `GlobeMap` | A globe with hatched land and markers. It can turn by itself. |

### Blocks

| Component | Description |
| --- | --- |
| `PageHeader` | The top of a page: where it is, what it is, and its tabs. |
| `ResourceListPage` | A page that lists resources, with help beside the list in wide windows. |
| `DeleteResource` | A dialog that asks for the name of a resource before it deletes it. |
| `Artifacts` | A browser for repositories: files, commits, comparisons, and tokens. It is in the module `artifacts`. |

### Helpers

| Component | Description |
| --- | --- |
| `kbd` | One key, or keys pressed together. |
| `surface` | A plain panel with a ring and a small shadow that clips its content to its corners. |
| `pressable` | Runs a press handler from any element and adds Kumo's focus ring. |
| `search_input` | A one-line field that shows a magnifying glass. |
| `toasts` | Draws the toasts of a `Ui` in the bottom right corner. Show one with `Ui::toast`. |
| `root` | The root of a window: your page with its popups over it. |
| `root_themed` | Like `root`, using a `Theme`'s `selection_page` highlight for page text selection. |
| `say` | Text in any style, with the baseline and line breaks of a browser. |
| `say_pretty` | As `say`, but the last line of a paragraph is not one short word. |
| `format_number` | A number as text, with commas between the thousands. |
| `cloudflare_logo_svg` | The SVG source of the Cloudflare logo. |
| `highlight` | The syntax tokens of a piece of code. |

The crate also exports the `Theme`, the `icons`, the text styles in `type_`, and the types that these components take.
Run `cargo doc --open` in your project to see all of them.

## Differences from Kumo

kumo-rune matches Kumo's looks and behavior except for the points below.
These are the differences an app is likely to meet.
Our working comparison table has the full list and measurements.

### Not included

- `Menubar` and `DateRangePicker`: Kumo deprecates them. Use `Tabs` and `DatePicker` with `DatePickerState::new_range`.
- Kumo's general `Chart`, which takes arbitrary ECharts options. Use the charts listed above.
- `KumoLocaleProvider`. Set `Theme::words` instead to translate the built-in words of all components at once.
- `Checkbox.Group` `allValues`: Kumo passes it on, but it has no effect. There is no parent checkbox or remembered selection.
- `grid` on `Autocomplete` and `Combobox`, and `inline` on `Autocomplete`: not built. Kumo's own list does not work with them.
- `orientation` on `DropdownMenu`: not built. Kumo's menu rows stay vertical.
- `thumbAlignment="edge-client-only"` on `Slider`: not built. Use `Edge` or `Center`.
- React-only props: `actionsRef`, `inputRef`, `container`, `as`, `trackHash`, `useFilter` and `ShikiProvider`. Your app does the same another way.
- Artifacts shows an HTML or PDF file as a file card with an Open button. Kumo shows the file in a frame.
- Artifacts shows a Download button for a PDF larger than 50 MiB only when your app sets `on_download`.

### Choices that protect data or keyboard users

- `SensitiveInput` hides a copied value when focus moves away. Its focus returns to the field after the eye button hides it.
- In a narrow window, the closed `Sidebar` drawer is skipped by Tab. Its button says "Expand sidebar" while the drawer is closed.
- `Code` shows its copy button when the button has keyboard focus.
- Tab reaches `TableOfContents` entries that only have a click handler.
- Components follow the system setting for reduced motion.
- Escape closes `CommandPalette` and returns focus to the control that opened it. Kumo leaves focus on the page body.
- Artifacts keeps your place after "Try again" loads a file. Focus moves to that file's row in the tree.
- A dialog with trap focus keeps the page readable to screen readers. Kumo marks the page `aria-hidden`.
- While you type, `Autocomplete` and `Combobox` complete only a label that starts with the typed text, and they select the rest. Kumo appends the rest, so typing "a" and then "p" gives "Applep" and empties the list.

### Code colours

`Code` uses Rune's `rune-highlights` crate instead of Shiki, so token boundaries and some colours differ from Kumo.
On held-out sample files, about 12.1 to 14.1 % of characters differ in light colour and 9.0 to 11.6 % in dark colour.

### Press feedback

Interactive controls animate pressed feedback with a 60 ms ease-out press-down and 140 ms ease-out release curve (polarity-aware fills, ink shifts, and 0.92x press scale on bare icon buttons, choice boxes, and switch thumbs; zero scale on bordered or joined buttons).
Real Kumo v2.22.0 only defines pressed styling on `LayerDialog`'s scrollbar thumb (`active:opacity-30`).

### Caused by Rune

Rune's rendering and input layer cause a few small differences:

- `Tabs` does not bounce at its ends on a trackpad.
- A `Sidebar` row lights on pointer movement, not while a still pointer sits over scrolling content.
- `InputGroup` scrolling is by parts of a pixel; full fields scroll by a whole pixel.
- An outline `Button` that turns off under the pointer fades from its normal text colour.
- `Slider` values and `DatePicker` days sit on whole pixels instead of soft-edged subpixels.
- `CloudflareLogo` edges differ by up to a tenth of a level.
- A focus ring does not appear after Shift alone, and it waits for a second click after any other key.
- Chinese, Japanese, and Korean text uses the system's chosen fonts.
- Selected text has slightly rounded corners and covers padding in a `Badge`.
- Link buttons and the ends of an `InputGroup` cannot be selected.
- Copied text separates paragraphs with a line break instead of an empty line.
- Long press or right click opens Rune's own menu, which can copy the text.
- A finger swipe on a page that cannot scroll selects text under the finger.
- Motion starts in the frame of the input. Kumo's first change comes one to three frames later.
- A shadow beside a popup is up to 3 levels darker on a 255 scale than in Kumo.
- A Sankey link with a slight slope changes smoothly. Kumo steps it in quarters of a pixel, so the difference is up to a quarter of a pixel.
- Select all before anything is selected selects nothing. Kumo selects the whole page. After a click or drag in a panel's text, select all selects that panel.
- Tab on the last stop of a `Combobox` or `Autocomplete` goes to the first stop. Kumo leaves the page for the browser's address bar.
- Keyboard focus rings are shared across windows. A key press in one window can show a ring on a control in an inactive window.
- A press on a disabled toolbar input focuses it and draws the focus ring, though no text can be edited. Kumo ignores the press.
- Numerals of other scripts in `DatePicker`, such as Devanagari, use Rune's fallback font. The digits look different from Kumo's.
- Rune does not break a line after a hyphen before a digit. A text such as `2026-10-26` stays on one line where Kumo may break it.
- Rune cannot grow or scroll the page. A popover that fits on neither side moves into the window.
- Links to another site open in a new tab on the web. Links inside the app stay in the tab.

### The gallery

The gallery follows Kumo's site, with these differences:

- The closed `Collapsible` title on the home page stays left instead of centred.
- `PageHeader` follows the library source rather than the website's tighter copy.
- `Flow` nodes are 40 points high, as in an app, instead of the website's 35.5.
- Search finds every page, and Cmd+Enter opens a page in place in a native window.
- The second bar of the menu icon ends 0.03 pixels beside the original.
- The Theme dropdown lists `Mode` (`Light`/`Dark`/`System`) plus 14 `Color Scheme` (`ThemeFamily`) options instead of Kumo's 3-item menu (`GALLERY_THEME=<slug>` selects a preset or family on launch), and the sidebar includes a top-level Themes page for live theme previews and custom seed palettes.

### Kumo guide pages

- Kumo's guide pages Components vs Blocks, CLI, Figma Resources, Design skill, Registry and Streaming UI are not in kumo-rune. They cover the npm and React packages. kumo-rune has its own design skill, see "Use the design skill".
- The guide pages Installation, Colors, Accessibility, Changelog and Contributing are not in this repository yet.

## Browser builds

In a browser, an animation that starts from a click or a key can skip its first part, up to a quarter of a second.
The cause is a fault in Rune, [issue 12021](https://github.com/anomalyco/rune/issues/12021), and it lasts until Rune fixes that issue.
Native apps are not affected.

For a web app, use this dependency block in `Cargo.toml`.
It leaves Rune's default fonts off, including `embedded-mono`, so fixed-width text uses the browser's Menlo instead of Rune's built-in IBM Plex Mono.

```toml
[dependencies]
kumo-rune = { git = "https://github.com/SphericalKat/kumo-rune", tag = "v0.3.1" }
rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75", default-features = false, features = [
    "a11y-tree", "aat", "accessibility", "animated", "animated-icons",
    "app-drag", "autohint", "bmp", "cpu-boot", "css-grid",
    "devtools", "full-runtime", "gif", "headless", "icc",
    "ico", "icons", "jpeg", "json", "jspi",
    "layer-effects", "media", "memory-inspect", "partial-damage", "png",
    "retained-paint", "spellcheck", "svg", "svg-raster", "svg-text",
    "terminal-grid", "text-edit", "text-full", "text-selection", "tt-hinting",
    "uber-shaders", "virtual-list", "web-browser", "web-video", "webp",
    "wgsl-compiler",
] }
```

Link the web build with a 2 MiB stack.
Rune's layout and commit recurse through deep element trees, and the WebAssembly default is 1 MiB.
Add these lines to `.cargo/config.toml` in your project:

```toml
[target.wasm32-unknown-unknown]
rustflags = ["-C", "link-arg=-zstack-size=2097152"]
```

Serve `highlights.wasm` beside `app.js`.
Copy `crates/rune-highlights/vendor/highlights.wasm` from Rune's repository into that folder.
Until it loads, `Code` blocks show plain text; they redraw with colours when it arrives.

## Run the gallery

Run the gallery from the repository root:

```sh
cargo run --example gallery
```

## License and credits

kumo-rune is licensed under the MIT license.
See `LICENSE`.

kumo-rune copies code, colours, and icons from Kumo v2.22.0 (commit `e300bc4e`), licensed under MIT by Cloudflare, Inc.
The Inter fonts come from the Inter project under the SIL Open Font License 1.1.
Most icons come from Phosphor Icons under the MIT license.
The file type icons of `Artifacts` come from Pierre under the MIT license.
Parts of the charts are ported from Apache ECharts (Apache License 2.0) and d3-geo (ISC license).
Parts of the popups and of the date picker are ported from Base UI, Floating UI, and React DayPicker, all under the MIT license.
kumo-rune depends on Rune, licensed under the MIT license by Anomaly.
See `THIRD_PARTY.md` for the full notices.

Cloudflare and the Cloudflare logo are trademarks of Cloudflare, Inc.
The MIT license does not grant rights to the Cloudflare name or logo.
