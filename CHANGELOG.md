# Changelog

## 0.3.0 - 2026-12-27

### Added

- OKLab/OKLCH color-scheme theme engine (`ColorScheme`, `ColorSchemePair`, `ThemeEngine`, `ContrastLevel`, `Polarity`, `SyntaxTheme`, `ChartTheme`, and `Theme::from_scheme`) with automatic WCAG AA/AAA contrast enforcement while keeping `Theme::light()` and `Theme::dark()` bit-exact with Kumo v2.22.0.
- 24 cached `ThemePreset`s and 14 paired `ThemeFamily`s, including Catppuccin, Nord (Light, Dark, Deep, Frost, Aurora, High Contrast), Tokyo Night, Gruvbox, Rosé Pine, Solarized, and Dracula.
- `root_themed` to apply theme selection, focus, and syntax/chart palettes across the entire component kit.
- Theme switcher (`Mode` and `Color Scheme`) in the gallery header, `GALLERY_THEME=<slug>` launch selection, and a dedicated **Themes** page in the gallery sidebar.

### Fixed

- Opening the home grid from every home link in the gallery.
- Closing the navigation drawer when Home or any page link is pressed.

## 0.2.0 - 2026-12-27

### Added

- Phone sheets for dialogs, the sidebar, and Artifacts.
- Audio and video playback in Artifacts, with a player that matches Chrome's controls.
- Rust syntax highlighting in `Code`, and highlighting for more languages through `rune-highlights`.
- Timeseries chart, Sankey chart, and bubble and choropleth maps.
- Dropdown submenus, open-on-hover delays, and a close-on-click option for each item.
- Date picker options: hidden days, reversed years, paged navigation, a first day of the week, and your own text in each day.
- Toolbar options: disabled, vertical, loop, and focusable when disabled.
- `on_open_change_complete` on dialogs, popovers, dropdowns, and lists.
- `Theme::words` to translate the built-in words of every component.
- Text selection on touch and mouse, as on a web page.
- Artifacts repository browser, commit history, file view, diffs, and image and SVG previews.
- A docs site with search and the Rust code for each demo at https://sphericalkat.github.io/kumo-rune/.

### Changed

- Charts move to new data with animation, as Kumo does.
- Web builds need Rune pull request 12024 for timed motion.

### Fixed

- Popovers and tooltips place themselves from the trigger's scrolled position and stay inside the window.
- Tooltips and popovers fade when a click closes them, and close at once on Escape.
- Dropdown menus close at once when their trigger scrolls away, and submenus grow again.
- Focus rings show after keyboard use in Select and Dropdown menus.
- Combobox keeps typing after a choice, and shows the label of the current value.
- Tabs keep the entry tab after the tabs change.
- Copy buttons fade over 150 ms, and the copied hint shows only after the clipboard accepts the text.
- Artifacts shortens file names by width, leaves full screen when the window shrinks, and animates the finder when it reopens.
- A click or release on a field label focuses its control.

## 0.1.0 - 2026-12-25

### Added

- First release: components, theme, and gallery that copy Kumo v2.22.0.
