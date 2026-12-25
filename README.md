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
The Rune revision in kumo-rune `0.1.0` is `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`.

Add these lines to your `Cargo.toml`:

```toml
[dependencies]
kumo-rune = { git = "https://github.com/SphericalKat/kumo-rune", tag = "v0.1.0" }
rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
```

Use Rust 1.99.1.
The repository's `rust-toolchain.toml` selects channel `1.99.1`, the `clippy` and `rustfmt` components, and the `wasm32-unknown-unknown` target.

## Minimal app

Save this code as `src/main.rs`:

```rust
use kumo_rune::{Button, Dialog, Switch, Theme, Toast, Ui, toasts, type_};
use rune::{App, AppSpec, Cx, El, Tx, col, text};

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
        .child(text("Kumo for Rune").font(type_::XL).color(k.text_default))
        .child(
            Button::new("Open dialog")
                .primary()
                .on_press(|s: &mut State| s.dialog_open = true)
                .build(k),
        )
        .child(
            Button::new("Show toast")
                .on_press(|s: &mut State, tx: &mut Tx| s.ui.toast(Toast::new("Saved"), tx))
                .build(k),
        )
        .child(
            Switch::new("Notify", s.notify)
                .text()
                .on_change(|s: &mut State, on| s.notify = on)
                .build(k),
        );

    Dialog::new("example-dialog", "Saved", s.dialog_open)
        .text("The dialog sits in the layer.")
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

This app sets up the library in the same way as the gallery example:

- `type_::FONTS` and `type_::FAMILIES` load the bundled Inter fonts and set the sans and mono families.
- `Theme::of(cx.system_dark())` selects the light or dark Kumo theme from the system colour scheme.
- `layer` collects overlays from `Dialog`, `toasts`, and other components that open popups.
- `kumo_rune::root(page, layer)` places `layer` over `page`.
- `Ui::new` creates the window state for tooltips, toasts, and copy feedback.
- Set `AppSpec::poll` to a function that returns `Ui::poll(clock, tx)`.
- `srgb_blend(true)` and `font_smoothing(rune::FontSmoothing::Off)` match the gallery's render settings.

## State and layers

Your app owns the open, selected, checked, and typed state, and it passes callbacks to components.
Components read those values from your state and call your callbacks with the next value.
For example, `Dialog` takes `open` and `on_close`, `Switch` takes `on` and `on_change`, and `Tabs` takes `selected` and `on_change`.
Components that hold internal interaction state, such as `Select`, `DatePicker`, `Pagination`, `TagInput`, `Autocomplete`, `Combobox`, and `CommandPalette`, take a reference to that state and an accessor closure that returns it from your app state.

Components that open popups take a `layer: &mut Vec<El>` argument.
`Dialog`, `LayerDialog`, and `toasts` also take `layer`.
These components push their overlay elements into the vector.
Pass the vector to `kumo_rune::root(page, layer)` so the overlays draw over the page.

Keep one `Ui` value in your state.
It holds the open tooltip, the toasts, and the last copy.
Forward the window's poll hook to `Ui::poll`.

## Components

| Component | Description |
| --- | --- |
| `Button` | A button with a label, an icon, or both. |
| `ButtonGroup` | A row of joined buttons. |
| `Checkbox` | A box to tick, with optional mixed and invalid states. |
| `RadioGroup` | One choice from a few, in list, card, or segmented appearance. |
| `Switch` | An on/off switch. |
| `ClipboardText` | Text with a button that copies it and confirms the copy through `Ui`. |
| `DatePicker` | A calendar month for one day or a range of days. |
| `Dialog` | A question or a form over the window. |
| `LayerDialog` | A dialog with a raised page inside a tinted frame. |
| `Text` | Text in Kumo's sizes and colours. |
| `Link` | A text link that opens a URL or runs a press handler. |
| `Badge` | A small label for a state or a count. |
| `StatusDot` | A 7-point dot that shows a state. |
| `Banner` | A message across the width of its parent. |
| `LayerCard` | A card with a quiet header and a raised body. |
| `Meter` | A bar that shows how much of a limit is used. |
| `Breadcrumbs` | Where a page sits in the app. |
| `Code` | A block of code with token colours for the 18 languages Kumo bundles. |
| `Empty` | What to show when there is nothing to list. |
| `Grid` | Children in equal columns, chosen by the available width. |
| `Column` | One column of a `Table`. |
| `Table` | Rows and columns of data. |
| `TableOfContents` | Links to the headings of a page. |
| `Flow` | Steps joined by arrows, with optional parallel nodes. |
| `CloudflareLogo` | The Cloudflare logo. |
| `Field` | A label, description, and error message around a control. |
| `Label` | The name of a control, with an optional note and trailing element. |
| `Input` | A single-line text field. |
| `InputArea` | A text field with several lines. |
| `InputGroup` | A text field with parts inside its surface: an icon, a suffix, or a button. |
| `SensitiveInput` | A field that hides its value until someone reveals it. |
| `TagInput` | A field that turns what you type into tags. |
| `Toolbar` | Buttons and fields joined in one bar. |
| `Loader` | A turning ring for work without a known end. |
| `SkeletonLine` | A placeholder for one line of text. |
| `Tabs` | A row of pages, one of them open. |
| `Pagination` | Buttons and a field that move between pages. |
| `Collapsible` | A title that folds its content away. |
| `Dropdown` | A menu of commands under a button. |
| `DropdownItem` | One item in a `Dropdown`. |
| `Popover` | A small panel beside its trigger. |
| `Select` | One choice from a list that opens under the field. |
| `Tooltip` | A name or a hint that shows on hover or keyboard focus. |
| `Slider` | A number, or a range between two numbers, on a track. |
| `Autocomplete` | A text field that suggests ways to finish what you type. |
| `Combobox` | One choice from a long list that you search by typing. |
| `CommandPalette` | A window-wide search for commands and pages. |
| `Toast` | A short message in the corner of the window. Show it with `Ui::toast`, and draw it with `toasts`. |
| `toasts` | Draws the toasts of a `Ui` in the bottom right corner. |
| `kbd` | One key, or keys pressed together. |
| `surface` | A plain surface with a ring and a small shadow. |
| `pressable` | Runs a press handler from any element and adds Kumo's focus ring. |
| `search_input` | An `InputGroup` with the search icon. |

The crate also exports `Size`, `Theme`, `Ui`, `root`, the `icons` and `type_` modules, and these supporting types: `ButtonVariant`, `RadioAppearance`, `BadgeVariant`, `BannerVariant`, `LinkVariant`, `GridVariant`, `Token`, `ToastVariant`, `TagInputState`, `PageState`, `SuggestState`, `DatePickerState`, `DateRange`, `DateValue`, `Placement`, `SelectOption`, and `SelectState`.

## Differences from Kumo

kumo-rune does not include these Kumo components:

- Sidebar
- Chart
- Menubar
- InlineCopyText
- the DateRangePicker field

On a two-thumb `Slider`, clicking the track does not move a thumb.
An `InputArea` has no corner handle to resize it.
Code blocks colour their tokens with Rune's highlighter, `rune-highlights`, not with Shiki.
Token boundaries follow Rune's lexers, and the colours come from one table.
On held-out sample files, about 12.1 to 14.1 % of the characters differ in light colour and 9.0 to 11.6 % in dark colour.
The highlighter shows plain text until `highlights.wasm` loads on the web, as Kumo does while Shiki loads.
On the web, serve `highlights.wasm` next to `app.js`.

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
The icons come from Phosphor Icons under the MIT license.
kumo-rune depends on Rune, licensed under the MIT license by Anomaly.
See `THIRD_PARTY.md` for the full notices.

Cloudflare and the Cloudflare logo are trademarks of Cloudflare, Inc.
The MIT license does not grant rights to the Cloudflare name or logo.
