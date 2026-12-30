# Changelog

## 0.3.2 - 2026-12-30

### Changed

- Updated Rune to upstream `dev` revision `62f289c9937e2d771f27555d52579517a1354d0c` (including merged Rune PR #12024) and removed the temporary GitHub Pages workflow patch.
- Eliminated redundant view commits during scrolling and steady layout using `Tx::live_only()` across `Tooltip`, `Popover`, `Dropdown`, `Select`, `Autocomplete`, `Combobox`, `Flow`, charts, `toasts`, `LayerDialog`, and `Sidebar`.
- Flattened nested popup `read_layout_erased` callbacks into single-frame sibling reads, switched pixel-edge snapping in `base.rs` to `f64` with DPR refresh for `ChartMemory`, stored node-local `Flow` anchor offsets, and added `perf_tests` verified against Rune's `live_only` auditor.
- Moved gallery demo-code verification out of normal startup into `cargo test --examples` (keeping `GALLERY_CHECK=1`), bounded the gallery source cache to an 8-page LRU, gated map polling to the Maps page, and made `site_spacing` mutate in place.

## 0.3.1 - 2026-12-29

### Added

- Polarity-aware press feedback across interactive controls (buttons, tabs, checkboxes, radios, switches, sliders, dropdown/select/palette items, table rows, links, and Artifacts controls) with crisp `#FFFFFF` primary/destructive labels and unscaled focus rings.

### Changed

- Fused `root()` tree post-processing (`colors_at_once`, `selectable_texts`, `take_watches`, and `still_layer`) into single in-place passes that let Rune inherit `Spring::NONE` without per-node cold-slab allocations, and added bounded caches for OKLab button gradients and `base.rs` color/opacity live maps.
- Added bounded caches and eliminated quadratic paths across charts and maps (`GlobeMap` graticule/land-hatch cache, `ChoroplethMap` and `BubbleMap` projected geometry and bounding-box hit testing, `GeoView` rect cache, `TimeseriesChart` shared `Rc` series and binary search, single-pass `SankeyChart` hover updates, and shared zero-alloc `format_number`).
- Added bounded caches and reduced cloning across `Code` and `artifacts` (hash-keyed highlight cache with shared pre-sorted `Rc<[Span]>`, zero-alloc `FileTree` natural sorting and cached directory trees, cached `ArtifactsDiffLines` rows with binary-searched token slicing, cached `ArtifactsMarkdown` parsing with single-pass table cells, borrowed `FileData` views, and lazy closed-menu construction).
- Broke the `base` to `button` import cycle and deduplicated shared chart helpers into `src/chart/mod.rs`.

### Fixed

- Stopped chart animation deadlines (`Scene`, `Slices`, `Bubbles`) from re-arming after animations end, and stopped unmounted loading `TimeseriesChart`, unmounted/paused `GlobeMap`, and stale hover `Dropdown` menus from spinning in `poll`.
- Added `Tx::live_only()` across no-op pointer, hover, focus, layout, drag, and `Flow` handlers (including `toasts`, charts, `CommandPalettePanel`, `Select`, `Suggest`, `Tooltip`, `Popover`, `Dialog`, `Sidebar`, `Slider`, `DatePicker`, and `watch_focus`/`watch_presses`) to eliminate unnecessary full view commits.
- Lazy-loaded `world.txt` on the gallery Maps page instead of parsing it at startup.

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
