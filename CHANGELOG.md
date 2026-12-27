# Changelog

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
