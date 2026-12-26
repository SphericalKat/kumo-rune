# Color-Based Theme Engine Specification for `kumo-rune`

## 1. Goals & Invariants

1. **Bit-exact Kumo default parity**: `Theme::light()`, `Theme::dark()`, and `Theme::of(dark)` MUST remain bit-exact with Kumo v2.22.0 (commit `e300bc4e`). Every new field added to `Theme` stores Kumo's exact existing hardcoded value in `LIGHT` and `DARK`.
2. **Backwards compatibility**: Existing callers using `Theme::of(cx.system_dark())`, `Theme::light()`, `Theme::dark()`, and struct update syntax (`Theme { words: &GERMAN, ..*Theme::light() }`) continue to compile and behave identically without modification.
3. **Developer-chosen color schemes**: Developers can theme the entire UI kit from:
   - a built-in preset (`ThemePreset` or paired `ThemeFamily`),
   - a named palette constructor on `ColorScheme` (Catppuccin Mocha/Macchiato/Frappé/Latte, Nord/Nord Light, Tokyo Night/Day, Gruvbox Dark/Light, Rosé Pine/Dawn, Solarized Dark/Light, Dracula),
   - a minimal 3-color seed (`ColorScheme::from_seed(background, foreground, accent)`), or
   - a fully customized `ColorScheme` with optional surface, border, and semantic/palette overrides passed through `ThemeEngine`.
4. **Perceptually uniform derivation & WCAG contrast**:
   - All derived surfaces, hovers, borders, tints, switch tracks, shadows, chart palettes, and syntax palettes are derived in OKLab/OKLCH and gamut-mapped cleanly via `Color::from_oklab_mapped`.
   - Foreground ink colors on `brand`, `danger`, `info`, `warning`, `banner_secondary`, and solid `badge_*` fills are automatically chosen for contrast so pastel accents (such as Catppuccin Mocha Blue `#89b4fa` and Nord Frost `#88c0d0`) remain legible instead of rendering white-on-pastel.
   - `ContrastLevel::Standard` enforces WCAG 2.1 AA (`4.5:1` normal text, `3.0:1` UI/large elements). `ContrastLevel::High` enforces AAA (`7.0:1` normal text, `4.5:1` UI/large elements).
5. **Zero-allocation `Copy` types & no `unsafe`**: `Theme`, `ColorScheme`, `ColorSchemePair`, `ChartTheme`, `SyntaxTheme`, `Polarity`, `ContrastLevel`, `ThemePreset`, and `ThemeFamily` are all `Clone, Copy, Debug, PartialEq` (with `Eq` on enums). `#![forbid(unsafe_code)]` holds across the crate.
6. **Complete kit coverage**: Colors propagate through UI components (`Button`, `Badge`, `Banner`, `SensitiveInput`, `Loader`, `Artifacts`), syntax highlighting (`Code`), charts/maps (`ChartPalette`, `TimeseriesChart`, `PieChart`, `SankeyChart`, `BubbleMap`, `ChoroplethMap`, `GlobeMap`), focus outlines, text selection highlights, and the gallery shell.

---

## 2. Public API Design

Module layout: replace `src/theme.rs` with:
- `src/theme/mod.rs` — `Theme`, `Words`, `LIGHT`, `DARK`, `Theme::light/dark/of/from_scheme`, re-exports.
- `src/theme/color_math.rs` — OKLab/OKLCH helpers, sRGB-blend compositing, WCAG luminance/contrast, ink selection, lightness solver.
- `src/theme/scheme.rs` — `Polarity`, `ContrastLevel`, `ColorScheme`, `ColorSchemePair`, `SyntaxTheme`, `ChartTheme`.
- `src/theme/engine.rs` — `ThemeEngine` and all derivation logic.
- `src/theme/presets.rs` — Built-in `ColorScheme` constructors, `ThemePreset`, `ThemeFamily`, and `LazyLock<Theme>` caches.

Re-exported from `src/lib.rs`:
`ChartTheme`, `ColorScheme`, `ColorSchemePair`, `ContrastLevel`, `Polarity`, `SyntaxTheme`, `Theme`, `ThemeEngine`, `ThemeFamily`, `ThemePreset`, `Words`, and `root_themed`.

### 2.1 `Polarity` and `ContrastLevel`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    Light,
    Dark,
}

impl Polarity {
    pub const fn is_dark(self) -> bool {
        matches!(self, Polarity::Dark)
    }

    pub const fn from_dark(dark: bool) -> Self {
        if dark { Polarity::Dark } else { Polarity::Light }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContrastLevel {
    /// WCAG 2.1 AA: 4.5:1 normal text, 3.0:1 UI/large elements.
    #[default]
    Standard,
    /// WCAG 2.1 AAA: 7.0:1 normal text, 4.5:1 UI/large elements.
    High,
}
```

### 2.2 `ColorScheme` and `ColorSchemePair`

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorScheme {
    pub name: &'static str,
    pub polarity: Polarity,
    pub background: Color,
    pub foreground: Color,
    pub accent: Color,
    pub surface: Option<Color>,
    pub elevated: Option<Color>,
    pub recessed: Option<Color>,
    pub overlay: Option<Color>,
    pub border: Option<Color>,
    pub muted_foreground: Option<Color>,
    pub link: Option<Color>,
    pub info: Option<Color>,
    pub success: Option<Color>,
    pub warning: Option<Color>,
    pub danger: Option<Color>,
    pub orange: Option<Color>,
    pub teal: Option<Color>,
    pub purple: Option<Color>,
    pub pink: Option<Color>,
}
```

Constructors:
- `ColorScheme::from_seed(background: Color, foreground: Color, accent: Color) -> Self`
  - Auto-detects `polarity`: `Polarity::from_dark(background.luminance() < 0.1791)`.
  - Sets `name: "Custom"`. All optional overrides are `None`.
- `ColorScheme::new(name: &'static str, polarity: Polarity, background: Color, foreground: Color, accent: Color) -> Self`
  - All optional overrides are `None`.

Builder methods (all `const fn` where possible, taking `mut self` and returning `Self`):
- `.with_name(name: &'static str) -> Self`
- `.with_polarity(polarity: Polarity) -> Self`
- `.with_accent(accent: Color) -> Self`
- `.with_surface(color: Color) -> Self`
- `.with_elevated(color: Color) -> Self`
- `.with_recessed(color: Color) -> Self`
- `.with_overlay(color: Color) -> Self`
- `.with_border(color: Color) -> Self`
- `.with_muted_foreground(color: Color) -> Self`
- `.with_link(color: Color) -> Self`
- `.with_info(color: Color) -> Self`
- `.with_success(color: Color) -> Self`
- `.with_warning(color: Color) -> Self`
- `.with_danger(color: Color) -> Self`
- `.with_orange(color: Color) -> Self`
- `.with_teal(color: Color) -> Self`
- `.with_purple(color: Color) -> Self`
- `.with_pink(color: Color) -> Self`

Built-in constructors on `ColorScheme` (implemented in `src/theme/presets.rs`):
- `catppuccin_latte()`, `catppuccin_frappe()`, `catppuccin_macchiato()`, `catppuccin_mocha()`
- `nord_light()`, `nord()`
- `tokyo_night_day()`, `tokyo_night()`
- `gruvbox_light()`, `gruvbox_dark()`
- `rose_pine_dawn()`, `rose_pine()`
- `solarized_light()`, `solarized_dark()`
- `dracula()`

Paired schemes:
```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorSchemePair {
    pub light: ColorScheme,
    pub dark: ColorScheme,
}

impl ColorSchemePair {
    pub const fn new(light: ColorScheme, dark: ColorScheme) -> Self { ... }
    pub fn theme(&self, dark: bool) -> Theme {
        Theme::from_scheme(if dark { self.dark } else { self.light })
    }
    pub fn engine(&self, dark: bool) -> ThemeEngine {
        ThemeEngine::new(if dark { self.dark } else { self.light })
    }
}
```

### 2.3 `ThemeEngine` and `Theme::from_scheme`

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeEngine {
    scheme: ColorScheme,
    contrast: ContrastLevel,
    surface_elevation: f32,
    accent_tint_strength: f32,
    words: &'static Words,
}

impl ThemeEngine {
    pub fn new(scheme: ColorScheme) -> Self {
        Self {
            scheme,
            contrast: ContrastLevel::Standard,
            surface_elevation: 1.0,
            accent_tint_strength: 0.0,
            words: &Words::ENGLISH,
        }
    }

    pub fn contrast(mut self, level: ContrastLevel) -> Self { ... }
    pub fn surface_elevation(mut self, factor: f32) -> Self {
        // clamped to [0.5, 2.0]
        ...
    }
    pub fn accent_tint_strength(mut self, strength: f32) -> Self {
        // clamped to [0.0, 0.25]
        ...
    }
    pub fn words(mut self, words: &'static Words) -> Self { ... }
    pub fn build(&self) -> Theme { ... }
}

impl Theme {
    pub fn from_scheme(scheme: ColorScheme) -> Theme {
        ThemeEngine::new(scheme).build()
    }
}
```

### 2.4 `SyntaxTheme` and `ChartTheme`

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SyntaxTheme {
    pub text: Color,
    pub comment: Color,
    pub keyword: Color,
    pub operator: Color,
    pub function: Color,
    pub type_name: Color,
    pub string: Color,
    pub number: Color,
    pub constant: Color,
    pub variable: Color,
    pub parameter: Color,
    pub property: Color,
    pub tag: Color,
    pub attribute: Color,
    pub punctuation: Color,
    pub diff_plus: Color,
    pub diff_minus: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartTheme {
    pub series: [Color; 6],
    pub attention: Color,
    pub warning: Color,
    pub success: Color,
    pub neutral: Color,
    pub disabled: Color,
    pub skeleton: Color,
    pub sequential: [Color; 5],
    pub text_primary: Color,
    pub text_secondary: Color,
    pub axis_line: Color,
    pub grid_line: Color,
    pub marker_label_bg: Color,
    pub pie_halo: Color,
    pub pie_label: Color,
    pub sankey_link_gray: Color,
    pub sankey_tooltip_text: Color,
    pub sankey_tooltip_bg: Color,
    pub map_area: Color,
    pub map_scale: [Color; 5],
}
```

### 2.5 New Fields on `Theme`

Added to `Theme` (all `pub`), keeping existing fields untouched:
- Contrast ink tokens for emphasis surfaces & banners:
  - `pub text_on_brand: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub text_on_danger: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub text_on_info: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub text_on_success: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub text_on_warning: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub banner_secondary: Color` (Kumo light & dark: `oklch(0.371, 0.0, 0.0)`)
  - `pub text_on_banner_secondary: Color` (Kumo light & dark: `Color::WHITE`)
- Contrast ink tokens for solid badges:
  - `pub badge_neutral_text: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub badge_red_text: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub badge_orange_text: Color` (Kumo light & dark: `Color::BLACK`)
  - `pub badge_green_text: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub badge_teal_text: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub badge_blue_text: Color` (Kumo light & dark: `Color::WHITE`)
  - `pub badge_purple_text: Color` (Kumo light & dark: `Color::WHITE`)
- Focus, selection, code highlight, and shimmer tokens:
  - `pub focus_outline: Color` (Kumo light: `Color::srgb_u8(0, 95, 204)`, dark: `Color::srgb_u8(153, 200, 255)`)
  - `pub focus_outline_halo: Color` (Kumo light: `Color::srgb_u8(255, 255, 255)`, dark: `Color::srgb_u8(16, 16, 16)`)
  - `pub selection: Color` (Kumo light: `Color::srgb(0xb3d7fe)`, dark: `Color::srgb(0x365373)`)
  - `pub selection_page: Color` (Kumo light: `Color::srgb(0x80bcfd).alpha(0.6)`, dark: `Color::srgb(0x3e638b).alpha(0.8)`)
  - `pub code_highlight: Color` (Kumo light: `Color::BLACK.alpha(0.05)`, dark: `Color::WHITE.alpha(0.08)`)
  - `pub skeleton_shimmer: Color` (Kumo light: `Color::BLACK`, dark: `Color::WHITE`)
- Sub-palettes:
  - `pub chart: ChartTheme` (Kumo light & dark: exact existing constants from `src/chart/color.rs`, `timeseries.rs` — including `marker_label_bg` at alpha `0.5` — `pie.rs`, and `sankey.rs`)
  - `pub syntax: Option<SyntaxTheme>` (Kumo light & dark: `None`, so exact Shiki per-language tables in `src/code.rs` are used)

### 2.6 `ThemePreset` and `ThemeFamily`

24 built-in presets:
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePreset {
    KumoLight,
    KumoDark,
    CatppuccinLatte,
    CatppuccinFrappe,
    CatppuccinMacchiato,
    CatppuccinMocha,
    NordLight,
    Nord,
    NordDeep,
    NordFrostLight,
    NordFrost,
    NordAuroraLight,
    NordAurora,
    NordHighContrastLight,
    NordHighContrast,
    TokyoNightDay,
    TokyoNight,
    GruvboxLight,
    GruvboxDark,
    RosePineDawn,
    RosePine,
    SolarizedLight,
    SolarizedDark,
    Dracula,
}
```
Methods:
- `pub const fn all() -> &'static [ThemePreset]`
- `pub const fn name(self) -> &'static str`
- `pub const fn slug(self) -> &'static str`
  - Slugs: `"kumo-light"`, `"kumo-dark"`, `"catppuccin-latte"`, `"catppuccin-frappe"`, `"catppuccin-macchiato"`, `"catppuccin-mocha"`, `"nord-light"`, `"nord"`, `"nord-deep"`, `"nord-frost-light"`, `"nord-frost"`, `"nord-aurora-light"`, `"nord-aurora"`, `"nord-high-contrast-light"`, `"nord-high-contrast"`, `"tokyo-night-day"`, `"tokyo-night"`, `"gruvbox-light"`, `"gruvbox-dark"`, `"rose-pine-dawn"`, `"rose-pine"`, `"solarized-light"`, `"solarized-dark"`, `"dracula"`.
- `pub fn from_slug(slug: &str) -> Option<ThemePreset>`
- `pub const fn polarity(self) -> Polarity`
- `pub fn scheme(self) -> Option<ColorScheme>` (`None` for `KumoLight`/`KumoDark`, `Some(...)` for all others)
- `pub fn theme(self) -> &'static Theme` (cached in `LazyLock<Theme>`, returning `Theme::light()` / `Theme::dark()` for Kumo variants)

14 theme families:
```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeFamily {
    #[default]
    Kumo,
    Catppuccin,
    CatppuccinFrappe,
    CatppuccinMacchiato,
    Nord,
    NordDeep,
    NordFrost,
    NordAurora,
    NordHighContrast,
    TokyoNight,
    Gruvbox,
    RosePine,
    Solarized,
    Dracula,
}
```
Methods:
- `pub const fn all() -> &'static [ThemeFamily]`
- `pub const fn name(self) -> &'static str`
- `pub const fn slug(self) -> &'static str`
  - Slugs: `"kumo"`, `"catppuccin"`, `"catppuccin-frappe"`, `"catppuccin-macchiato"`, `"nord"`, `"nord-deep"`, `"nord-frost"`, `"nord-aurora"`, `"nord-high-contrast"`, `"tokyo-night"`, `"gruvbox"`, `"rose-pine"`, `"solarized"`, `"dracula"`.
- `pub fn from_slug(slug: &str) -> Option<ThemeFamily>`
- `pub const fn light_preset(self) -> ThemePreset`
  - `Kumo -> KumoLight`
  - `Catppuccin | CatppuccinFrappe | CatppuccinMacchiato -> CatppuccinLatte`
  - `Nord | NordDeep -> NordLight`
  - `NordFrost -> NordFrostLight`
  - `NordAurora -> NordAuroraLight`
  - `NordHighContrast -> NordHighContrastLight`
  - `TokyoNight -> TokyoNightDay`
  - `Gruvbox -> GruvboxLight`
  - `RosePine -> RosePineDawn`
  - `Solarized -> SolarizedLight`
  - `Dracula -> KumoLight`
- `pub const fn dark_preset(self) -> ThemePreset`
  - `Kumo -> KumoDark`
  - `Catppuccin -> CatppuccinMocha`
  - `CatppuccinFrappe -> CatppuccinFrappe`
  - `CatppuccinMacchiato -> CatppuccinMacchiato`
  - `Nord -> Nord`
  - `NordDeep -> NordDeep`
  - `NordFrost -> NordFrost`
  - `NordAurora -> NordAurora`
  - `NordHighContrast -> NordHighContrast`
  - `TokyoNight -> TokyoNight`
  - `Gruvbox -> GruvboxDark`
  - `RosePine -> RosePine`
  - `Solarized -> SolarizedDark`
  - `Dracula -> Dracula`
- `pub fn theme(self, dark: bool) -> &'static Theme`

### 2.7 `kumo_rune::root_themed`

```rust
pub fn root_themed(page: rune::El, layer: Vec<rune::El>, k: &Theme) -> rune::El
```
Uses `k.selection_page` as the text-selection highlight. `kumo_rune::root` remains unchanged for backwards compatibility and shares an internal `root_with_highlight` helper.

---

## 3. Color Math (`src/theme/color_math.rs`)

All functions work on `rune::Color` (which stores linear sRGB in `r`, `g`, `b` and straight alpha in `a`).

- `pub(crate) fn to_oklch(c: Color) -> [f32; 4]` — returns `[L, C, H_deg, alpha]` using `c.to_oklab()`. Hue is normalized to `[0.0, 360.0)`.
- `pub(crate) fn from_oklch(l: f32, c: f32, h_deg: f32, alpha: f32) -> Color` — converts to OKLab and uses `Color::from_oklab_mapped([l, a, b, alpha])`.
- `pub(crate) fn mix_oklab(a: Color, b: Color, t: f32) -> Color` — linear interpolation in OKLab clamped `t ∈ [0, 1]`, gamut-mapped via `Color::from_oklab_mapped`.
- `pub(crate) fn shift_lightness(c: Color, delta_l: f32) -> Color` — shifts OKLCH lightness clamped to `[0.0, 1.0]`, keeping chroma & hue and gamut-mapping.
- `pub(crate) fn set_lightness(c: Color, l: f32) -> Color` — sets OKLCH lightness clamped to `[0.0, 1.0]`.
- `pub(crate) fn with_chroma_cap(c: Color, max_c: f32) -> Color` — caps OKLCH chroma.
- `pub(crate) fn is_dark_color(c: Color) -> bool` — `c.luminance() < 0.1791` (WCAG midpoint where black and white have equal ~4.58:1 contrast).
- `pub(crate) fn srgb_encode(lin: f32) -> f32` and `srgb_decode(s: f32) -> f32` — standard IEC 61966-2-1 transfer functions.
- `pub(crate) fn composite_over(fg: Color, bg: Color) -> Color` — sRGB-space alpha compositing (matching Rune's `.srgb_blend(true)` mode), returning an opaque color when `bg` is opaque.
- `pub(crate) fn contrast_ratio(a: Color, b: Color) -> f32` — exact WCAG 2.1 ratio `(l1 + 0.05) / (l2 + 0.05)` using `c.luminance()`.
- `pub(crate) fn best_contrast_pair(bg: Color, dark_candidate: Color, light_candidate: Color) -> Color` — returns whichever candidate has higher WCAG contrast ratio against `bg`.
- `pub(crate) fn ensure_contrast(fg: Color, bg: Color, min_ratio: f32, prefer_darker: bool) -> Color` — if `contrast_ratio(fg, bg) >= min_ratio`, returns `fg`; otherwise binary-searches OKLCH lightness in the preferred direction (`[0, L]` or `[L, 1]`) over 16 iterations, falling back to the opposite direction or pure black/white if the preferred direction cannot reach `min_ratio`.
- `pub(crate) fn harmonize_hue(base: Color, target: Color, amount: f32) -> Color` — shifts `base`'s OKLCH hue toward `target`'s hue by `amount` along the shortest angular path.

---

## 4. Derivation Rules (`src/theme/engine.rs`)

Given `scheme`, `contrast`, `surface_elevation` (`e` clamped `[0.5, 2.0]`), `accent_tint_strength` (`t` clamped `[0.0, 0.25]`), and `words`:

- Target ratios:
  - `Standard`: `text_min = 4.5`, `ui_min = 3.0`
  - `High`: `text_min = 7.0`, `ui_min = 4.5`
- Helper `tint_surface(c)`: if `t > 0.0`, `mix_oklab(c, accent, t * 0.25)` else `c` (preserving polarity/lightness).
- `dark = scheme.polarity.is_dark()`
- Neutral surfaces:
  - `canvas = tint_surface(scheme.background)`
  - `bg_l = to_oklch(canvas)[0]`
  - Direction `dir = if dark { 1.0 } else { -1.0 }`
  - `base`: `scheme.surface.map(tint_surface).unwrap_or_else(|| shift_lightness(canvas, dir * 0.045 * e))`
  - `elevated`: `scheme.elevated.map(tint_surface).unwrap_or_else(|| shift_lightness(canvas, if dark { 0.025 * e } else { -0.015 * e }))`
  - `recessed`: `scheme.recessed.map(tint_surface).unwrap_or_else(|| shift_lightness(canvas, if dark { 0.035 * e } else { -0.025 * e }))`
  - `control`: `scheme.surface.map(tint_surface).unwrap_or_else(|| shift_lightness(canvas, if dark { 0.065 * e } else { 0.015 * e }))`
  - `overlay`: `scheme.overlay.map(tint_surface).unwrap_or_else(|| if dark { shift_lightness(base, 0.065 * e) } else { canvas })`
  - `tint`: `mix_oklab(base, scheme.foreground, if dark { 0.12 } else { 0.05 })`
  - `fill`: `mix_oklab(canvas, scheme.foreground, if dark { 0.18 } else { 0.10 })`
  - `fill_hover`: `mix_oklab(canvas, scheme.foreground, if dark { 0.24 } else { 0.06 })`
  - `interact`: `mix_oklab(canvas, scheme.foreground, if dark { 0.26 } else { 0.16 })`
  - `contrast`: `ensure_contrast(scheme.foreground, canvas, text_min, !dark)`
  - `line`: `scheme.border.unwrap_or_else(|| if dark { mix_oklab(base, scheme.foreground, 0.20) } else { scheme.foreground.alpha(0.12) })`
  - `hairline`: `if let Some(b) = scheme.border { mix_oklab(canvas, b, 0.72) } else { mix_oklab(canvas, scheme.foreground, if dark { 0.15 } else { 0.08 }) }`
  - `focus`: `ensure_contrast(scheme.foreground, canvas, text_min, !dark)`
- Brand & text:
  - `brand`: `scheme.accent`
- `text_default`: `ensure_contrast_multi(scheme.foreground, &[canvas, base, control, recessed], text_min, !dark)` (picks the minimal OKLCH lightness shift in `!dark` direction so `contrast >= text_min` against all four neutral surfaces; falls back cleanly to max-contrast ink if no single lightness satisfies all four).
  - `text_strong`: `ensure_contrast_multi(shift_lightness(scheme.foreground, if dark { 0.04 } else { -0.04 }), &[canvas, base, control, recessed], text_min, !dark)`
  - `text_subtle`: `ensure_contrast_multi(scheme.muted_foreground.unwrap_or_else(|| mix_oklab(base, text_default, if dark { 0.68 } else { 0.62 })), &[canvas, base], text_min, !dark)` — guarantees AA `4.5:1` in `Standard` and AAA `7.0:1` in `High` (lifting Dracula's `#6272a4`, Tokyo Night Day's `#6172b0`, Solarized Light's `#657b83`, Catppuccin Latte's `#6c6f85`, and Rosé Pine Dawn's `#797593` appropriately).
  - `text_placeholder`: `mix_oklab(control, text_default, 0.50)`
  - `text_inactive`: `mix_oklab(canvas, text_default, if dark { 0.30 } else { 0.22 })`
  - `text_inverse`: `best_contrast_pair(contrast, canvas, shift_lightness(canvas, if dark { -0.05 } else { 0.05 }))` refined with `ensure_contrast(..., contrast, text_min, !is_dark_color(contrast))`
- Semantic hues (fallbacks derived harmonically via OKLCH when scheme leaves them `None`):
  - `info`: `scheme.info.unwrap_or_else(|| from_oklch(if dark { 0.68 } else { 0.56 }, 0.16, 255.0, 1.0))`
  - `success`: `scheme.success.unwrap_or_else(|| from_oklch(if dark { 0.72 } else { 0.55 }, 0.15, 152.0, 1.0))`
  - `warning`: `scheme.warning.unwrap_or_else(|| from_oklch(if dark { 0.76 } else { 0.70 }, 0.15, 70.0, 1.0))`
  - `danger`: `scheme.danger.unwrap_or_else(|| from_oklch(if dark { 0.66 } else { 0.55 }, 0.19, 25.0, 1.0))`
  - `orange`: `scheme.orange.unwrap_or_else(|| shift_lightness(from_oklch(0.75, 0.16, 55.0, 1.0), if dark { 0.02 } else { -0.02 }))`
  - `teal`: `scheme.teal.unwrap_or_else(|| from_oklch(if dark { 0.72 } else { 0.52 }, 0.10, 185.0, 1.0))`
  - `purple`: `scheme.purple.unwrap_or_else(|| from_oklch(if dark { 0.68 } else { 0.50 }, 0.18, 300.0, 1.0))`
  - `pink`: `scheme.pink.unwrap_or_else(|| from_oklch(if dark { 0.72 } else { 0.58 }, 0.16, 350.0, 1.0))`
  - `link`: `scheme.link.unwrap_or(info)`
- Semantic text (each contrast-checked against `base` and its tint composited on `base`):
  - `text_link = ensure_contrast(link, canvas, text_min, !dark)`
  - `text_info = ensure_contrast(info, composite_over(info_tint, base), text_min, !dark)`
  - `text_success = ensure_contrast(success, composite_over(success_tint, base), text_min, !dark)`
  - `text_warning = ensure_contrast(warning, composite_over(warning_tint, base), text_min, !dark)`
  - `text_danger = ensure_contrast(danger, composite_over(danger_tint, base), text_min, !dark)`
- Semantic tints:
  - `info_tint = info.alpha(if dark { 0.18 } else { 0.14 })`
  - `success_tint = success.alpha(if dark { 0.18 } else { 0.14 })`
  - `warning_tint = warning.alpha(if dark { 0.18 } else { 0.15 })`
  - `danger_tint = danger.alpha(if dark { 0.18 } else { 0.14 })`
- Emphasis & banner ink helper `ink_on(bg)`:
  - Picks between dark candidate (`Color::BLACK` or darkened `canvas`) and light candidate (`Color::WHITE`) via `best_contrast_pair(bg, dark_cand, light_cand)`, then runs `ensure_contrast(picked, bg, text_min, !is_dark_color(bg))` (note: on unshifted mid-luminance fills `L ∈ [0.093, 0.293]`, pure black/white cannot mathematically reach AAA `7.0:1`, so `ink_on` maximizes contrast by returning `Color::BLACK` or `Color::WHITE` rather than mutating the brand/semantic fill).
  - For emphasis button gradients, `ink_on_gradient(tone)` evaluates both `tone` and the resting gradient top `mix_oklab(tone, Color::WHITE, 0.15)` and picks whichever of `(dark_cand, light_cand)` yields the higher `min(contrast(ink, tone), contrast(ink, top))` (preferring `light_cand` when both meet `4.5:1`).
  - `text_on_brand = ink_on_gradient(brand)`
  - `text_on_danger = ink_on_gradient(danger)`
  - `text_on_info = ink_on_gradient(info)`
  - `text_on_success = ink_on_gradient(success)`
  - `text_on_warning = ink_on_gradient(warning)`
  - `banner_secondary = if dark { mix_oklab(base, text_default, 0.25) } else { shift_lightness(text_default, 0.22) }`
  - `text_on_banner_secondary = ink_on_gradient(banner_secondary)`
- Badges:
  - `badge_inverted = contrast`
  - `badge_inverted_text = ink_on(badge_inverted)`
  - `badge_secondary = recessed`
  - `badge_secondary_text = ensure_contrast(text_default, badge_secondary, text_min, !dark)`
  - `badge_neutral = mix_oklab(canvas, text_default, if dark { 0.45 } else { 0.55 })`
  - `badge_red = danger`
  - `badge_orange = orange`
  - `badge_green = success`
  - `badge_teal = teal`
  - `badge_blue = info`
  - `badge_purple = purple`
  - `badge_teal_subtle = ensure_contrast(teal, base, text_min, !dark)`
  - `badge_*_text = ink_on(badge_*)` for all 7 (`neutral`, `red`, `orange`, `green`, `teal`, `blue`, `purple`).
- Switches:
  - `switch_on = brand`
  - `switch_on_ring = shift_lightness(brand, if dark { 0.08 } else { -0.08 })`
  - `switch_on_thumb = ink_on(switch_on)`
  - `switch_off = fill`
  - `switch_off_ring = interact`
  - `switch_neutral_on = if dark { base } else { text_subtle }`
  - `switch_neutral_on_ring = if dark { interact } else { shift_lightness(text_subtle, -0.12) }`
  - `switch_neutral_on_thumb = if dark { text_subtle } else { Color::WHITE }`
  - `switch_neutral_off = if dark { base } else { Color::TRANSPARENT }`
- Shadows, arrows, skeleton, focus, selection, code highlight:
  - `shadow_edge = if dark { Color::WHITE.alpha(0.10) } else { Color::BLACK.alpha(0.12) }`
  - `shadow_drop = if dark { Color::BLACK.alpha(0.32) } else { Color::BLACK.alpha(0.08) }`
  - `arrow_edge = if dark { Color::TRANSPARENT } else { line }`
  - `arrow_stroke = if dark { line } else { Color::TRANSPARENT }`
  - `skeleton = mix_oklab(canvas, text_default, if dark { 0.09 } else { 0.06 })`
  - `skeleton_shimmer = if dark { Color::WHITE } else { Color::BLACK }`
  - `focus_outline = ensure_contrast(brand, canvas, ui_min, !dark)`
  - `focus_outline_halo = canvas`
  - `selection = mix_oklab(canvas, brand, if dark { 0.35 } else { 0.25 })`
  - `selection_page = mix_oklab(canvas, brand, if dark { 0.40 } else { 0.30 }).alpha(if dark { 0.72 } else { 0.55 })`
  - `code_highlight = if dark { Color::WHITE.alpha(0.08) } else { Color::BLACK.alpha(0.05) }`
- `SyntaxTheme` (stored as `Some(syntax)`):
  - `text = text_default`
  - `comment = ensure_contrast(mix_oklab(base, text_default, 0.50), base, 3.0, !dark)`
  - `keyword = ensure_contrast(purple, base, text_min, !dark)`
  - `operator = ensure_contrast(teal, base, text_min, !dark)`
  - `function = ensure_contrast(info, base, text_min, !dark)`
  - `type_name = ensure_contrast(warning, base, text_min, !dark)`
  - `string = ensure_contrast(success, base, text_min, !dark)`
  - `number = ensure_contrast(orange, base, text_min, !dark)`
  - `constant = ensure_contrast(pink, base, text_min, !dark)`
  - `variable = text_default`
  - `parameter = ensure_contrast(danger, base, text_min, !dark)`
  - `property = ensure_contrast(link, base, text_min, !dark)`
  - `tag = ensure_contrast(danger, base, text_min, !dark)`
  - `attribute = ensure_contrast(warning, base, text_min, !dark)`
  - `punctuation = ensure_contrast(text_subtle, base, 3.0, !dark)`
  - `diff_plus = ensure_contrast(success, base, text_min, !dark)`
  - `diff_minus = ensure_contrast(danger, base, text_min, !dark)`
  - Also map legacy `code_text = syntax.text`, `code_keyword = syntax.keyword`, `code_function = syntax.function`, `code_parameter = syntax.parameter`, `code_constant = syntax.constant`.
- `ChartTheme`:
  - `series = [info, warning, pink, purple, teal, orange]`
  - `attention = danger`, `warning`, `success`
  - `neutral = mix_oklab(canvas, info, if dark { 0.45 } else { 0.35 })`
  - `disabled = mix_oklab(canvas, text_default, 0.35)`
  - `skeleton = mix_oklab(canvas, text_default, 0.20)`
  - `sequential`: 5 steps interpolated in OKLab from `mix_oklab(canvas, info, 0.14)` through `info` to `mix_oklab(info, text_default, if dark { 0.65 } else { 0.55 })`
  - `text_primary = text_subtle`
  - `text_secondary = text_placeholder`
  - `axis_line = mix_oklab(canvas, text_default, if dark { 0.55 } else { 0.45 })`
  - `grid_line = text_primary.alpha(0.2)`
  - `marker_label_bg = canvas.alpha(0.7)`
  - `pie_halo = canvas`
  - `pie_label = text_default`
  - `sankey_link_gray = mix_oklab(canvas, text_default, 0.28)`
  - `sankey_tooltip_text = text_default`
  - `sankey_tooltip_bg = overlay`
  - `map_area = mix_oklab(canvas, text_default, if dark { 0.14 } else { 0.10 })`
  - `map_scale`: 5 steps from `mix_oklab(canvas, brand, 0.20)` through `brand` to `mix_oklab(brand, text_default, if dark { 0.55 } else { 0.50 })`

---

## 5. Built-in Official Palettes (`src/theme/presets.rs`)

| Preset | Polarity | Background | Foreground | Accent | Surface / Elevated / Recessed / Overlay | Border | Muted | Semantic (Info / Success / Warning / Danger / Orange / Teal / Purple / Pink) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Catppuccin Latte | Light | `#eff1f5` | `#4c4f69` | `#1e66f5` | `#e6e9ef` / `#dce0e8` / `#ccd0da` / `#e6e9ef` | `#bcc0cc` | `#6c6f85` | `#209fb5` / `#40a02b` / `#df8e1d` / `#d20f39` / `#fe640b` / `#179299` / `#8839ef` / `#ea76cb` |
| Catppuccin Frappé | Dark | `#303446` | `#c6d0f5` | `#8caaee` | `#292c3c` / `#414559` / `#232634` / `#414559` | `#51576d` | `#a5adce` | `#85c1dc` / `#a6d189` / `#e5c890` / `#e78284` / `#ef9f76` / `#81c8be` / `#ca9ee6` / `#f4b8e4` |
| Catppuccin Macchiato | Dark | `#24273a` | `#cad3f5` | `#8aadf4` | `#1e2030` / `#363a4f` / `#181926` / `#363a4f` | `#494d64` | `#a5adcb` | `#7dc4e4` / `#a6da95` / `#eed49f` / `#ed8796` / `#f5a97f` / `#8bd5ca` / `#c6a0f6` / `#f5bde6` |
| Catppuccin Mocha | Dark | `#1e1e2e` | `#cdd6f4` | `#89b4fa` | `#181825` / `#313244` / `#11111b` / `#313244` | `#45475a` | `#a6adc8` | `#74c7ec` / `#a6e3a1` / `#f9e2af` / `#f38ba8` / `#fab387` / `#94e2d5` / `#cba6f7` / `#f5c2e7` |
| Nord Light | Light | `#eceff4` | `#2e3440` | `#5e81ac` | `#e5e9f0` / `#e5e9f0` / `#d8dee9` / `#eceff4` | `#d8dee9` | `#4c566a` | `#5e81ac` / `#a3be8c` / `#ebcb8b` / `#bf616a` / `#d08770` / `#8fbcbb` / `#b48ead` / `#b48ead` |
| Nord | Dark | `#2e3440` | `#eceff4` | `#88c0d0` | `#3b4252` / `#434c5e` / `#242933` / `#434c5e` | `#4c566a` | `#d8dee9` | `#81a1c1` / `#a3be8c` / `#ebcb8b` / `#bf616a` / `#d08770` / `#8fbcbb` / `#b48ead` / `#b48ead` |
| Nord Deep | Dark | `#191d24` | `#eceff4` | `#88c0d0` | `#1e222a` / `#242933` / `#13161c` / `#242933` | `#3b4252` | `#d8dee9` | `#81a1c1` / `#a3be8c` / `#ebcb8b` / `#bf616a` / `#d08770` / `#8fbcbb` / `#b48ead` / `#b48ead` |
| Nord Frost Light | Light | `#eceff4` | `#2e3440` | `#5e81ac` | `#e5e9f0` / `#dfe5ee` / `#d8dee9` / `#eceff4` | `#c8d3e3` | `#4c566a` | `#81a1c1` / `#a3be8c` / `#ebcb8b` / `#bf616a` / `#d08770` / `#8fbcbb` / `#b48ead` / `#b48ead` |
| Nord Frost | Dark | `#2e3440` | `#eceff4` | `#81a1c1` | `#3b4252` / `#434c5e` / `#242933` / `#434c5e` | `#4c566a` | `#d8dee9` | `#88c0d0` / `#a3be8c` / `#ebcb8b` / `#bf616a` / `#d08770` / `#8fbcbb` / `#b48ead` / `#b48ead` |
| Nord Aurora Light | Light | `#eceff4` | `#2e3440` | `#b48ead` | `#e5e9f0` / `#e5e9f0` / `#d8dee9` / `#eceff4` | `#d8dee9` | `#4c566a` | `#5e81ac` / `#a3be8c` / `#ebcb8b` / `#bf616a` / `#d08770` / `#8fbcbb` / `#b48ead` / `#bf616a` |
| Nord Aurora | Dark | `#2e3440` | `#eceff4` | `#b48ead` | `#3b4252` / `#434c5e` / `#242933` / `#434c5e` | `#4c566a` | `#d8dee9` | `#88c0d0` / `#a3be8c` / `#ebcb8b` / `#bf616a` / `#d08770` / `#8fbcbb` / `#b48ead` / `#d08770` |
| Nord High Contrast Light | Light | `ColorScheme::nord_light()` with `ContrastLevel::High` | | | | | | |
| Nord High Contrast | Dark | `ColorScheme::nord()` with `ContrastLevel::High` | | | | | | |
| Tokyo Night Day | Light | `#e1e2e7` | `#3760bf` | `#2e7de9` | `#d5d6db` / `#e9e9ec` / `#c4c8da` / `#e9e9ec` | `#a1a6c5` | `#6172b0` | `#007197` / `#587539` / `#8c6c3e` / `#f52a65` / `#b15c00` / `#118c74` / `#9854f1` / `#d20065` |
| Tokyo Night | Dark | `#1a1b26` | `#c0caf5` | `#7aa2f7` | `#24283b` / `#292e42` / `#16161e` / `#292e42` | `#3b4261` | `#a9b1d6` | `#7dcfff` / `#9ece6a` / `#e0af68` / `#f7768e` / `#ff9e64` / `#73daca` / `#bb9af7` / `#ff007c` |
| Gruvbox Light | Light | `#fbf1c7` | `#3c3836` | `#076678` | `#f2e5bc` / `#ebdbb2` / `#d5c4a1` / `#ebdbb2` | `#bdae93` | `#665c54` | `#076678` / `#79740e` / `#b57614` / `#9d0006` / `#af3a03` / `#427b58` / `#8f3f71` / `#b16286` |
| Gruvbox Dark | Dark | `#282828` | `#ebdbb2` | `#83a598` | `#3c3836` / `#504945` / `#1d2021` / `#3c3836` | `#665c54` | `#bdae93` | `#83a598` / `#b8bb26` / `#fabd2f` / `#fb4934` / `#fe8019` / `#8ec07c` / `#d3869b` / `#d3869b` |
| Rosé Pine Dawn | Light | `#faf4ed` | `#575279` | `#286983` | `#fffaf3` / `#f2e9e1` / `#dfdad9` / `#fffaf3` | `#cecacd` | `#797593` | `#56949f` / `#286983` / `#ea9d34` / `#b4637a` / `#d7827e` / `#56949f` / `#907aa9` / `#d7827e` |
| Rosé Pine | Dark | `#191724` | `#e0def4` | `#c4a7e7` | `#1f1d2e` / `#26233a` / `#14121d` / `#26233a` | `#403d52` | `#908caa` | `#9ccfd8` / `#31748f` / `#f6c177` / `#eb6f92` / `#ebbcba` / `#9ccfd8` / `#c4a7e7` / `#eb6f92` |
| Solarized Light | Light | `#fdf6e3` | `#586e75` | `#268bd2` | `#eee8d5` / `#eee8d5` / `#e3dcc5` / `#fdf6e3` | `#93a1a1` | `#657b83` | `#268bd2` / `#859900` / `#b58900` / `#dc322f` / `#cb4b16` / `#2aa198` / `#6c71c4` / `#d33682` |
| Solarized Dark | Dark | `#002b36` | `#839496` | `#268bd2` | `#073642` / `#0b404e` / `#00212b` / `#073642` | `#586e75` | `#93a1a1` | `#268bd2` / `#859900` / `#b58900` / `#dc322f` / `#cb4b16` / `#2aa198` / `#6c71c4` / `#d33682` |
| Dracula | Dark | `#282a36` | `#f8f8f2` | `#bd93f9` | `#21222c` / `#44475a` / `#1e1f29` / `#383a59` | `#6272a4` | `#6272a4` | `#8be9fd` / `#50fa7b` / `#f1fa8c` / `#ff5555` / `#ffb86c` / `#8be9fd` / `#bd93f9` / `#ff79c6` |

(Note: `ThemeEngine` enforces `text_subtle >= 4.5:1` on `canvas`/`base` in `Standard` mode, so lower-contrast muted colors such as Dracula `#6272a4`, Tokyo Night Day `#6172b0`, Rosé Pine Dawn `#797593`, Solarized Light `#657b83`, and Catppuccin Latte `#6c6f85` are automatically lifted to meet AA. Similarly, `text_default` is checked against `canvas`, `base`, `control`, and `recessed` so presets like Solarized Dark, Solarized Light, and Tokyo Night Day maintain legibility and primary/secondary hierarchy across all neutral surfaces.)

---

## 6. Component & Integration Migration List

| File | Change |
| --- | --- |
| `src/lib.rs` | Export new theme types; add `pub fn root_themed(page, layer, k)` using `k.selection_page`. |
| `src/base.rs` | `browser_outline`, `browser_outline_for`, `selection_color`, `pressable_text` read `k.focus_outline`, `k.focus_outline_halo`, `k.selection`, `k.selection_page`. |
| `src/button.rs` | `Primary` -> `k.text_on_brand`, `Destructive` -> `k.text_on_danger`. For `.tone(c)`, match `k.info` -> `k.text_on_info`, `k.success` -> `k.text_on_success`, `k.warning` -> `k.text_on_warning`, `k.danger` -> `k.text_on_danger`, `k.brand` -> `k.text_on_brand` (preserving exact `Color::WHITE` for Kumo defaults in `Toast`), and use `best_contrast_pair(c, Color::BLACK, Color::WHITE)` only for arbitrary caller-supplied tones. |
| `src/display/badge.rs` | Replace `Color::WHITE` / `Color::BLACK` with `k.badge_*_text`. |
| `src/display/banner.rs` | `BannerVariant::Secondary => k.banner_secondary`; `BannerActionVariant::Primary` ink -> `k.text_on_info` / `k.text_on_warning` / `k.text_on_danger` / `k.text_on_banner_secondary`. |
| `src/display/mod.rs` | `browser_focus(k)` -> `k.focus_outline`. |
| `src/display/breadcrumbs.rs` | Halo -> `k.focus_outline_halo`. |
| `src/sensitive.rs` | Copy button text -> `k.text_on_brand`. |
| `src/dialog.rs` | Selection highlight -> `k.selection_page`. |
| `src/flow.rs` | Selection highlight -> `k.selection_page`. |
| `src/loader.rs` | Shimmer ink -> `k.skeleton_shimmer`. |
| `src/artifacts/commits.rs` | `initials_color` uses `k.badge_*_text`. |
| `src/artifacts/files.rs` | `primary_trailing_button` text/icon -> `k.text_on_brand`. |
| `src/code.rs` | Highlight line fill -> `k.code_highlight`. When `k.syntax` is `Some(syn)`, map `rune_highlights::Token` names to `SyntaxTheme` via prefix/name matching (`keyword*` -> `keyword`, `operator` -> `operator`, `function*`/`constructor` -> `function`, `type*`/`enum`/`namespace`/`variant`/`selector.class`/`selector.id` -> `type_name`, `string*`/`link_uri` -> `string`, `number` -> `number`, `constant*`/`boolean`/`preproc` -> `constant`, `variable.parameter`/`variable.jsdoc` -> `parameter`, `variable*` -> `variable`, `property*` -> `property`, `tag*` -> `tag`, `attribute*`/`label`/`selector.pseudo`/`title`/`link_text` -> `attribute`, `punctuation*` -> `punctuation`, `comment*` -> `comment`, `diff.plus` -> `diff_plus`, `diff.minus` -> `diff_minus`, fallback -> `text`). Key `CacheEntry` on `syntax: Option<SyntaxTheme>` (plus `lang`, `dark`, `code`) so switching between any two themes updates colors immediately. |
| `src/chart/color.rs` | All `ChartPalette` methods read `k.chart`. |
| `src/chart/timeseries.rs` | `axis_line`, `grid_line`, `marker_label_bg`, and hover-dot interior (`k.chart.pie_halo`) read `k.chart`; pass theme stamp to `ChartMemory::scheme`. |
| `src/chart/pie.rs` | `halo`, `label_color` read `k.chart`; dark override uses `if dark == k.dark { *k } else { *Theme::of(dark) }`. |
| `src/chart/sankey.rs` | `LinkColor::Gray`, `tooltip_colors` read `k.chart`; dark override uses `if dark == k.dark { *k } else { *Theme::of(dark) }`. |
| `src/chart/maps.rs` | Dark override uses `if dark == k.dark { *k } else { *Theme::of(dark) }`. |
| `src/chart/globe.rs` | Dark override uses `if dark == k.dark { *k } else { *Theme::of(dark) }`. |
| `src/ui.rs` | `ChartMemory::scheme` takes a `ThemeStamp` (`dark`, `canvas`, `brand`, `series: [Color; 6]`) so switching between any two themes (including dark-to-dark or custom engine options) triggers a chart reset cleanly. |
| `examples/gallery/main.rs` | Add `family: ThemeFamily` + `preset_override: Option<ThemePreset>` (from `GALLERY_THEME`); update all 3 `kumo_rune::root(...)` call sites to `kumo_rune::root_themed(..., k)`. |
| `examples/gallery/shell.rs` | `browser_focus(k)` -> `k.focus_outline`; expand `theme_toggle` dropdown with Mode (`Light`/`Dark`/`System`) and Color Scheme (`ThemeFamily::all()`). |
