# kumo-rune

kumo-rune is a Rust component library that draws Cloudflare's Kumo design system (https://kumo-ui.com/) with Rune (https://github.com/anomalyco/rune), a GPU-rendered Rust UI framework.
The components and theme copy Kumo v2.22.0 (commit `e300bc4e`), which Cloudflare publishes under the MIT license.
This is an unofficial port.
It is not affiliated with Cloudflare.

## Add it to your app

kumo-rune is not published on crates.io.
Use it as a git dependency, because Rune is also a git dependency.

Your app must use the same Rune `git` URL and `rev` as kumo-rune.
Otherwise Cargo builds two copies of Rune, and the Rune types in your app do not match the types in kumo-rune.
The Rune revision in kumo-rune `0.2.0` is `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`.

Add these lines to your `Cargo.toml`:

```toml
[dependencies]
kumo-rune = { git = "https://github.com/SphericalKat/kumo-rune", tag = "v0.2.0" }
rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
```

Use Rust 1.99.1.
The repository's `rust-toolchain.toml` selects channel `1.99.1`, the `clippy` and `rustfmt` components, and the `wasm32-unknown-unknown` target.

## Minimal app

Save this code as `src/main.rs`:

```rust
use kumo_rune::{Button, LayerDialog, Switch, Text, Theme, Toast, Ui, toasts, type_};
use rune::{App, AppSpec, Cx, El, Tx, col};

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

## State and popups

Your app owns the open, selected, checked, and typed values.
A component reads them from your state and calls your callback with the next value.
For example, `LayerDialog` takes `open` and `on_close`, `Switch` takes `on` and `on_change`, and `Tabs` takes `selected` and `on_change`.

Some components also have a state of their own, such as `SelectState`, `DatePickerState`, `PageState`, `TagInputState`, `SuggestState`, and `SidebarState`.
Keep that state in yours.
Pass a reference to it and a closure that finds it: `|s: &mut State| &mut s.select`.

A component that opens a popup takes `layer: &mut Vec<El>` in `build`.
Make one `layer` in every `view`, pass it to all of these components, and give it to `kumo_rune::root`.
Build a dialog in every `view`, also while it is closed.
It then plays its closing animation as Kumo does.

People can select the text of a page and of its popups, as on a web page.
Text in buttons, links, and other things to press is left out.
Call `.unselectable()` on an element to leave out its text too.

## Use the design skill

`skills/kumo-rune/SKILL.md` holds design rules for coding agents, with an example in Rust for each rule.
It follows the `kumo-design` skill that Cloudflare publishes for Kumo.
Run this command in your project to add it:

```sh
npx skills add https://github.com/SphericalKat/kumo-rune/tree/v0.2.0/skills/kumo-rune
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
| `Empty` | What to show when there is nothing to list. |
| `Grid` | Children in columns, chosen by the available width. |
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
| `Breadcrumbs` | Where a page sits in the app. |
| `Tabs` | A row of pages, one of them open. |
| `Pagination` | Buttons and a field that move between pages. |
| `Collapsible` | A title that folds its content away. |
| `TableOfContents` | Links to the headings of a page. |
| `Sidebar` | The navigation beside a page, and a drawer in a narrow window. Its parts start with `Sidebar`: `SidebarHeader`, `SidebarContent`, `SidebarFooter`, `SidebarGroup`, `SidebarMenu`, `SidebarMenuButton`, `SidebarTrigger`, and more. |

### Popups

| Component | Description |
| --- | --- |
| `Dialog` | A question or a form over the window. Kumo has deprecated it: use `LayerDialog`. |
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
| `say` | Text in any style, with the baseline and line breaks of a browser. |
| `say_pretty` | As `say`, but the last line of a paragraph is not one short word. |
| `format_number` | A number as text, with commas between the thousands. |
| `cloudflare_logo_svg` | The SVG source of the Cloudflare logo. |
| `highlight` | The syntax tokens of a piece of code. |

The crate also exports the `Theme`, the `icons`, the text styles in `type_`, and the types that these components take.
Run `cargo doc --open` in your project to see all of them.

## Differences from Kumo

### Not included

- `Menubar` and `DateRangePicker`: Kumo has deprecated them. Use `Tabs`, and `DatePicker` with `DatePickerState::new_range`.
- Kumo's general `Chart`, which takes any ECharts options. Use the charts in the table above.
- Syntax colours for all of Kumo's languages. `Code` knows TypeScript, TSX, JavaScript, JSX, JSON, JSONC, Bash, CSS, and Markdown.
- `KumoLocaleProvider`, which translates the built-in words of all components at once. Pass your words to each component, for example with `.labels(...)`.

### Done another way

These points differ so that everyone can use the component, or so that a secret does not stay on the screen.

| Component | Kumo | kumo-rune |
| --- | --- | --- |
| `SensitiveInput` | A copied value stays readable after you click elsewhere. | The value hides. |
| `SensitiveInput` | After you hide the value with the eye button, focus stays on that button, which is then invisible. | Focus goes to the field. |
| `SensitiveInput` | The eye button shows the browser's outline and Kumo's ring. | It shows Kumo's ring. |
| `Sidebar`, narrow window | The Tab key goes through the closed drawer. | Tab skips it. |
| `Sidebar`, narrow window | The button says "Collapse sidebar" while the drawer is closed. | It says "Expand sidebar". |
| `Code` | The copy button is invisible when it has keyboard focus. | It shows. |
| `TableOfContents` | Tab skips entries that only have a click handler. | Tab stops at them. |
| All | Some components ignore the system setting for reduced motion. | All of them follow it. |

### Caused by Rune

| Component | Kumo | kumo-rune |
| --- | --- | --- |
| `Tabs` | The row bounces at its ends on a trackpad. | It stops. |
| `Sidebar` | A row that scrolls under a still pointer lights up. | It lights up when the pointer moves. |
| `InputGroup` | A full field scrolls by whole pixels. | It scrolls by parts of a pixel. |
| `Button`, outline | When it turns off under the pointer, its text fades from the hover colour. | The text fades from the normal colour. |
| `Link`, dark theme | The hover colour is `rgb(57, 114, 183)`, the resting underline `rgb(27, 52, 82)`. | They are `rgb(57, 114, 179)` and `rgb(26, 50, 77)`. |
| `Slider`, `DatePicker` | The value label and the days can sit between two pixels, with soft edges. | They sit on whole pixels. |
| `CloudflareLogo` | The browser smooths the edges. | Some edge pixels are up to a tenth lighter or darker. |
| Focus ring | It shows after Shift alone, and stays on a click right after Tab. | It does neither. After any other key, it stays on the second click. |
| Chinese, Japanese, and Korean text | The browser chooses the fonts. | The system chooses them. |
| Selected text | The highlight has square corners. | The corners are rounded by about a point. |
| Selected text in a `Badge` | The highlight covers the words. | It covers the padding too. |
| Selected text in link buttons and in the ends of an `InputGroup` | You can select it. | You cannot. |
| Copied text | An empty line separates two paragraphs. | A line break separates them. |
| Text, long press or right click | The menu of the phone or the browser opens. | Rune's own menu opens. It has a command to copy. |
| Text, finger swipe on a page that cannot scroll | Nothing is selected. | The text under the finger is selected. |

### The gallery and Kumo's website

The gallery in this repository looks like https://kumo-ui.com/, with these exceptions:

- On the home page, the title of the closed `Collapsible` stays on the left. On the website it is centred and jumps when it opens.
- `PageHeader` follows the source of the library. The website shows a copy with other letter spacing and a lighter line.
- `Flow` nodes are 40 points high, as in an app. The website sets another line height on that page, which makes them 35.5 pixels high.
- The search finds every page of the gallery, and Cmd+Enter opens a page in place in a native window.
- The second bar of the menu icon ends 0.03 pixels beside the original.

## Browser builds

In a browser, an animation that starts from a click or a key can skip its first part, up to a quarter of a second.
The cause is a fault in Rune, [issue 12021](https://github.com/anomalyco/rune/issues/12021), and it lasts until Rune fixes that issue.
Native apps are not affected.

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
