//! Kumo colours, copied from Kumo v2.22.0 (commit `e300bc4e`), and the colour-based theme engine.

pub(crate) mod color_math;
mod engine;
mod presets;
mod scheme;

pub use engine::ThemeEngine;
pub use presets::{ThemeFamily, ThemePreset};
pub use scheme::{ChartTheme, ColorScheme, ColorSchemePair, ContrastLevel, Polarity, SyntaxTheme};

use std::sync::LazyLock;

use rune::{Color, oklch, oklch_wide, oklcha};

/// Every Kumo colour for one colour scheme.
///
/// Take [`Theme::light`] or [`Theme::dark`], derive one with [`Theme::from_scheme`] or [`ThemeEngine`],
/// or build your own with struct update syntax.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Whether the theme uses dark colours.
    pub dark: bool,
    /// The page behind everything.
    pub canvas: Color,
    /// A layer above the canvas: secondary card parts, table heads.
    pub elevated: Color,
    /// A sunken track: tabs, sliders.
    pub recessed: Color,
    /// The surface of cards, buttons and dialogs.
    pub base: Color,
    /// Hovered and highlighted rows.
    pub tint: Color,
    /// The opposite of the surface: checked boxes, tooltips on sliders.
    pub contrast: Color,
    /// Tags and slider ranges.
    pub overlay: Color,
    /// The surface of inputs and menus.
    pub control: Color,
    /// The fill colour of pressed controls.
    pub interact: Color,
    /// The fill colour of secondary controls.
    pub fill: Color,
    /// The fill of a small control under the pointer.
    pub fill_hover: Color,
    /// The 1-point ring around surfaces.
    pub line: Color,
    /// Quieter dividers.
    pub hairline: Color,
    /// The ring of a focused field.
    pub focus: Color,
    /// The primary colour.
    pub brand: Color,
    /// The main text colour.
    pub text_default: Color,
    /// The colour of emphasised text.
    pub text_strong: Color,
    /// The colour of secondary text.
    pub text_subtle: Color,
    /// The colour of disabled text.
    pub text_inactive: Color,
    /// The colour of placeholder text.
    pub text_placeholder: Color,
    /// The text colour on dark fills.
    pub text_inverse: Color,
    /// The colour of links.
    pub text_link: Color,
    /// The colour of informational text.
    pub text_info: Color,
    /// The colour of success text.
    pub text_success: Color,
    /// The colour of warning text.
    pub text_warning: Color,
    /// The colour of danger text.
    pub text_danger: Color,
    /// The foreground ink colour on [`Theme::brand`] emphasis surfaces.
    pub text_on_brand: Color,
    /// The foreground ink colour on [`Theme::danger`] emphasis surfaces.
    pub text_on_danger: Color,
    /// The foreground ink colour on [`Theme::info`] emphasis surfaces.
    pub text_on_info: Color,
    /// The foreground ink colour on [`Theme::success`] emphasis surfaces.
    pub text_on_success: Color,
    /// The foreground ink colour on [`Theme::warning`] emphasis surfaces.
    pub text_on_warning: Color,
    /// The background colour of secondary banners.
    pub banner_secondary: Color,
    /// The foreground ink colour on [`Theme::banner_secondary`] emphasis surfaces.
    pub text_on_banner_secondary: Color,
    /// The colour of informational accents.
    pub info: Color,
    /// The background colour of informational panels.
    pub info_tint: Color,
    /// The colour of success accents.
    pub success: Color,
    /// The background colour of success panels.
    pub success_tint: Color,
    /// The colour of warning accents.
    pub warning: Color,
    /// The background colour of warning panels.
    pub warning_tint: Color,
    /// The colour of danger accents.
    pub danger: Color,
    /// The background colour of danger panels.
    pub danger_tint: Color,
    /// The background colour of inverted badges.
    pub badge_inverted: Color,
    /// The text colour of inverted badges.
    pub badge_inverted_text: Color,
    /// The background colour of secondary badges.
    pub badge_secondary: Color,
    /// The text colour of secondary badges.
    pub badge_secondary_text: Color,
    /// The background colour of neutral badges.
    pub badge_neutral: Color,
    /// The background colour of red badges.
    pub badge_red: Color,
    /// The background colour of orange badges.
    pub badge_orange: Color,
    /// The background colour of green badges.
    pub badge_green: Color,
    /// The background colour of teal badges.
    pub badge_teal: Color,
    /// The background colour of blue badges.
    pub badge_blue: Color,
    /// The background colour of purple badges.
    pub badge_purple: Color,
    /// The background colour of subtle teal badges.
    pub badge_teal_subtle: Color,
    /// The text colour of neutral badges.
    pub badge_neutral_text: Color,
    /// The text colour of red badges.
    pub badge_red_text: Color,
    /// The text colour of orange badges.
    pub badge_orange_text: Color,
    /// The text colour of green badges.
    pub badge_green_text: Color,
    /// The text colour of teal badges.
    pub badge_teal_text: Color,
    /// The text colour of blue badges.
    pub badge_blue_text: Color,
    /// The text colour of purple badges.
    pub badge_purple_text: Color,
    /// The track colour of a switch that is on.
    pub switch_on: Color,
    /// The ring colour of a switch that is on.
    pub switch_on_ring: Color,
    /// The thumb colour of a switch that is on.
    pub switch_on_thumb: Color,
    /// The track colour of a switch that is off.
    pub switch_off: Color,
    /// The ring colour of a switch that is off.
    pub switch_off_ring: Color,
    /// The neutral track colour of a switch that is on.
    pub switch_neutral_on: Color,
    /// The neutral ring colour of a switch that is on.
    pub switch_neutral_on_ring: Color,
    /// The neutral thumb colour of a switch that is on.
    pub switch_neutral_on_thumb: Color,
    /// The neutral track colour of a switch that is off.
    pub switch_neutral_off: Color,
    /// The edge colour of raised elements.
    pub shadow_edge: Color,
    /// The colour of drop shadows.
    pub shadow_drop: Color,
    /// The top edge colour of tooltip arrows.
    pub arrow_edge: Color,
    /// The stroke colour of tooltip arrows.
    pub arrow_stroke: Color,
    /// The colour of loading skeletons.
    pub skeleton: Color,
    /// The shimmer ink colour of loading skeletons.
    pub skeleton_shimmer: Color,
    /// The colour of keyboard focus outlines.
    pub focus_outline: Color,
    /// The halo colour behind keyboard focus outlines.
    pub focus_outline_halo: Color,
    /// The text selection highlight colour inside inputs.
    pub selection: Color,
    /// The text selection highlight colour across the page.
    pub selection_page: Color,
    /// The fill colour for highlighted lines in code blocks.
    pub code_highlight: Color,
    /// The text colour of code without a token colour.
    pub code_text: Color,
    /// The colour of code keywords set by hand.
    pub code_keyword: Color,
    /// The colour of code function names set by hand.
    pub code_function: Color,
    /// The colour of code parameters set by hand.
    pub code_parameter: Color,
    /// The colour of code constants set by hand.
    pub code_constant: Color,
    /// How much of the text colour a link underline keeps.
    pub link_line: f32,
    /// The chart, pie, sankey, and map colour palette.
    pub chart: ChartTheme,
    /// Optional syntax highlighting palette overriding Kumo's Shiki tables.
    pub syntax: Option<SyntaxTheme>,
    /// The fixed words that the library shows, in the language of the app.
    pub words: &'static Words,
}

/// The fixed words that the library shows, such as "(optional)" and "Close".
///
/// Copy [`Words::ENGLISH`] with struct update syntax and change the words you need:
///
/// ```
/// # use kumo_rune::{Theme, Words};
/// static GERMAN: Words = Words { label_optional: "(optional)", ..Words::ENGLISH };
/// let k = Theme { words: &GERMAN, ..*Theme::light() };
/// assert_eq!(k.words.label_optional, "(optional)");
/// ```
#[derive(Debug, PartialEq)]
pub struct Words {
    /// The accessible name of a breadcrumb trail.
    pub breadcrumbs_label: &'static str,
    /// The accessible name of the copy button in a breadcrumb trail.
    pub breadcrumbs_copy: &'static str,
    /// The tooltip of the copy button in a breadcrumb trail.
    pub breadcrumbs_copy_tooltip: &'static str,
    /// The text after a label that is not required.
    pub label_optional: &'static str,
    /// The accessible name of the information button after a label.
    pub label_tooltip: &'static str,
    /// The accessible name of the close button of a dialog or layer dialog.
    pub layer_dialog_close: &'static str,
    /// The text of the cancel button of a layer dialog alert.
    pub layer_dialog_cancel: &'static str,
}

impl Words {
    /// The English words that the built-in themes use.
    pub const ENGLISH: Words = Words {
        breadcrumbs_label: "breadcrumb",
        breadcrumbs_copy: "Copy",
        breadcrumbs_copy_tooltip: "Click to copy",
        label_optional: "(optional)",
        label_tooltip: "More information",
        layer_dialog_close: "Close",
        layer_dialog_cancel: "Cancel",
    };
}

impl Theme {
    /// The static light theme.
    pub fn light() -> &'static Theme {
        &LIGHT
    }

    /// The static dark theme.
    pub fn dark() -> &'static Theme {
        &DARK
    }

    /// The theme for the system's colour scheme: `Theme::of(cx.system_dark())`.
    pub fn of(dark: bool) -> &'static Theme {
        if dark { Theme::dark() } else { Theme::light() }
    }

    /// Derives a complete [`Theme`] from a [`ColorScheme`] using the default [`ThemeEngine`] settings.
    pub fn from_scheme(scheme: ColorScheme) -> Theme {
        ThemeEngine::new(scheme).build()
    }

    pub(crate) fn focus_soft(&self) -> Color {
        self.focus.alpha(self.focus.a * 0.5)
    }
}

#[expect(clippy::approx_constant, reason = "a lightness, not Euler's constant")]
static LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme {
    dark: false,
    canvas: oklch(0.9875, 0.0, 0.0),
    elevated: oklch(0.98, 0.0, 0.0),
    recessed: oklch(0.965, 0.0, 0.0),
    base: Color::srgb(0xffffff),
    tint: oklch(0.97, 0.0, 0.0),
    contrast: oklch(0.12, 0.0, 0.0),
    overlay: oklch(0.9875, 0.0, 0.0),
    control: Color::srgb(0xffffff),
    interact: oklch(0.87, 0.0, 0.0),
    fill: oklch(0.922, 0.0, 0.0),
    fill_hover: oklch(0.965, 0.0, 0.0),
    line: oklcha(0.145, 0.0, 0.0, 0.1),
    hairline: oklch(0.935, 0.0, 0.0),
    focus: oklch(0.15, 0.0, 0.0),
    brand: oklch_wide(0.5772, 0.2324, 260.0),
    text_default: oklch(0.205, 0.0, 0.0),
    text_strong: oklch(0.145, 0.0, 0.0),
    text_subtle: oklch(0.556, 0.0, 0.0),
    text_inactive: oklch(0.87, 0.0, 0.0),
    text_placeholder: oklch(0.708, 0.0, 0.0),
    text_inverse: oklch(0.97, 0.0, 0.0),
    text_link: oklch(0.424, 0.199, 265.638),
    text_info: oklch(0.424, 0.199, 265.638),
    text_success: oklch_wide(0.432, 0.095, 166.913),
    text_warning: oklch_wide(0.597, 0.144, 57.5),
    text_danger: oklch_wide(0.505, 0.213, 27.518),
    text_on_brand: Color::WHITE,
    text_on_danger: Color::WHITE,
    text_on_info: Color::WHITE,
    text_on_success: Color::WHITE,
    text_on_warning: Color::WHITE,
    banner_secondary: oklch(0.371, 0.0, 0.0),
    text_on_banner_secondary: Color::WHITE,
    info: oklch_wide(0.623, 0.214, 259.815),
    info_tint: oklcha(0.932, 0.032, 255.6, 0.45),
    success: oklch_wide(0.596, 0.145, 163.225),
    success_tint: oklcha(0.962, 0.043, 156.7, 0.57),
    warning: oklch_wide(0.739, 0.177, 58.2),
    warning_tint: oklcha(0.931, 0.107, 94.6, 0.2),
    danger: oklch_wide(0.637, 0.237, 25.331),
    danger_tint: oklcha(0.936, 0.032, 17.7, 0.42),
    badge_inverted: oklch(0.145, 0.0, 0.0),
    badge_inverted_text: Color::srgb(0xffffff),
    badge_secondary: oklch(0.965, 0.0, 0.0),
    badge_secondary_text: oklch(0.269, 0.0, 0.0),
    badge_neutral: oklch(0.556, 0.0, 0.0),
    badge_red: oklch_wide(0.577, 0.245, 27.325),
    badge_orange: oklch(0.815, 0.197, 76.0),
    badge_green: oklch_wide(0.596, 0.145, 163.225),
    badge_teal: oklch(0.549, 0.096, 184.565),
    badge_blue: oklch(0.546, 0.245, 262.881),
    badge_purple: oklch(0.558, 0.288, 302.321),
    badge_teal_subtle: oklch_wide(0.437, 0.078, 188.216),
    badge_neutral_text: Color::WHITE,
    badge_red_text: Color::WHITE,
    badge_orange_text: Color::BLACK,
    badge_green_text: Color::WHITE,
    badge_teal_text: Color::WHITE,
    badge_blue_text: Color::WHITE,
    badge_purple_text: Color::WHITE,
    switch_on: oklch_wide(0.623, 0.214, 259.815),
    switch_on_ring: oklch(0.546, 0.245, 262.881),
    switch_on_thumb: Color::srgb(0xffffff),
    switch_off: oklch(0.922, 0.0, 0.0),
    switch_off_ring: oklch(0.87, 0.0, 0.0),
    switch_neutral_on: oklch(0.556, 0.0, 0.0),
    switch_neutral_on_ring: oklch(0.439, 0.0, 0.0),
    switch_neutral_on_thumb: Color::srgb(0xffffff),
    switch_neutral_off: Color::TRANSPARENT,
    shadow_edge: oklcha(0.0, 0.0, 0.0, 0.12),
    shadow_drop: oklcha(0.0, 0.0, 0.0, 0.08),
    arrow_edge: oklcha(0.145, 0.0, 0.0, 0.1),
    arrow_stroke: Color::TRANSPARENT,
    skeleton: Color::srgb(0xf3f4f6),
    skeleton_shimmer: Color::BLACK,
    focus_outline: Color::srgb_u8(0, 95, 204),
    focus_outline_halo: Color::srgb_u8(255, 255, 255),
    selection: Color::srgb(0xb3d7fe),
    selection_page: Color::srgb(0x80bcfd).alpha(0.6),
    code_highlight: Color::BLACK.alpha(0.05),
    code_text: Color::srgb(0x24292e),
    code_keyword: Color::srgb(0xd73a49),
    code_function: Color::srgb(0x6f42c1),
    code_parameter: Color::srgb(0xe36209),
    code_constant: Color::srgb(0x005cc5),
    link_line: 0.35,
    chart: ChartTheme {
        series: [0x4290F0, 0xF5B647, 0xE8649D, 0x8D58EE, 0x50C3B6, 0xD37536].map(Color::srgb),
        attention: Color::srgb(0xFC574A),
        warning: Color::srgb(0xF8A054),
        success: Color::srgb(0x00A63E),
        neutral: Color::srgb(0xB9D6FF),
        disabled: Color::srgb(0xCBCBCB),
        skeleton: Color::srgb(0xDDDDDD),
        sequential: [0xE1EAF4, 0x8EBCF6, 0x4290F0, 0x0E58B4, 0x03254F].map(Color::srgb),
        text_primary: Color::srgb(0x6B7280),
        text_secondary: Color::srgb(0x9CA3AF),
        axis_line: Color::srgb(0x54555A),
        grid_line: Color::srgb(0x6B7280).alpha(0.2),
        marker_label_bg: Color::srgb(0xFFFFFF).alpha(0.5),
        pie_halo: Color::WHITE,
        pie_label: Color::srgb(0x333333),
        sankey_link_gray: Color::srgb(0xd1d5db),
        sankey_tooltip_text: Color::srgb(0x6d6e73),
        sankey_tooltip_bg: Color::srgb(0xffffff),
        map_area: Color::srgb(0xE5E7EB),
        map_scale: [0xC8DEFB, 0x8FBDF6, 0x4290F0, 0x1E60BE, 0x0A3A7A].map(Color::srgb),
    },
    syntax: None,
    words: &Words::ENGLISH,
});

static DARK: LazyLock<Theme> = LazyLock::new(|| Theme {
    dark: true,
    canvas: oklch(0.1, 0.0, 0.0),
    elevated: oklch(0.12, 0.0, 0.0),
    recessed: oklch(0.15, 0.0, 0.0),
    base: oklch(0.17, 0.0, 0.0),
    tint: oklch(0.269, 0.0, 0.0),
    contrast: oklch(0.985, 0.0, 0.0),
    overlay: oklch(0.269, 0.0, 0.0),
    control: oklch(0.205, 0.0, 0.0),
    interact: oklch(0.371, 0.0, 0.0),
    fill: oklch(0.269, 0.0, 0.0),
    fill_hover: oklch(0.371, 0.0, 0.0),
    line: oklch(0.32, 0.0, 0.0),
    hairline: oklch(0.269, 0.0, 0.0),
    focus: oklch(0.935, 0.0, 0.0),
    brand: oklch_wide(0.51948, 0.2324, 260.0),
    text_default: oklch(0.97, 0.0, 0.0),
    text_strong: oklch(0.985, 0.0, 0.0),
    text_subtle: oklch(0.708, 0.0, 0.0),
    text_inactive: oklch(0.439, 0.0, 0.0),
    text_placeholder: oklch(0.556, 0.0, 0.0),
    text_inverse: oklch(0.205, 0.0, 0.0),
    text_link: oklch_wide(0.707, 0.165, 254.624),
    text_info: oklch(0.707, 0.165, 254.624),
    text_success: oklch(0.905, 0.093, 164.15),
    text_warning: oklch(0.75, 0.183, 55.934),
    text_danger: oklch(0.704, 0.191, 22.216),
    text_on_brand: Color::WHITE,
    text_on_danger: Color::WHITE,
    text_on_info: Color::WHITE,
    text_on_success: Color::WHITE,
    text_on_warning: Color::WHITE,
    banner_secondary: oklch(0.371, 0.0, 0.0),
    text_on_banner_secondary: Color::WHITE,
    info: oklch_wide(0.623, 0.214, 259.815),
    info_tint: oklcha(0.38, 0.145, 265.5, 0.22),
    success: oklch_wide(0.765, 0.177, 163.223),
    success_tint: oklcha(0.393, 0.096, 152.3, 0.2),
    warning: oklch(0.645, 0.168, 50.0),
    warning_tint: oklcha(0.353, 0.079, 65.0, 0.37),
    danger: oklch_wide(0.577, 0.245, 27.325),
    danger_tint: oklcha(0.429, 0.176, 28.7, 0.17),
    badge_inverted: Color::srgb(0xffffff),
    badge_inverted_text: Color::srgb(0x000000),
    badge_secondary: oklch(0.269, 0.0, 0.0),
    badge_secondary_text: oklch(0.922, 0.0, 0.0),
    badge_neutral: oklch(0.439, 0.0, 0.0),
    badge_red: oklch_wide(0.505, 0.213, 27.518),
    badge_orange: oklch(0.815, 0.197, 76.0),
    badge_green: oklch_wide(0.508, 0.118, 165.612),
    badge_teal: oklch_wide(0.511, 0.096, 186.391),
    badge_blue: oklch(0.488, 0.243, 264.376),
    badge_purple: oklch_wide(0.496, 0.265, 301.924),
    badge_teal_subtle: oklch(0.91, 0.096, 180.426),
    badge_neutral_text: Color::WHITE,
    badge_red_text: Color::WHITE,
    badge_orange_text: Color::BLACK,
    badge_green_text: Color::WHITE,
    badge_teal_text: Color::WHITE,
    badge_blue_text: Color::WHITE,
    badge_purple_text: Color::WHITE,
    switch_on: oklch(0.546, 0.245, 262.881),
    switch_on_ring: oklch_wide(0.623, 0.214, 259.815),
    switch_on_thumb: oklch_wide(0.809, 0.105, 251.813),
    switch_off: oklch(0.371, 0.0, 0.0),
    switch_off_ring: oklch(0.439, 0.0, 0.0),
    switch_neutral_on: oklch(0.17, 0.0, 0.0),
    switch_neutral_on_ring: oklch(0.371, 0.0, 0.0),
    switch_neutral_on_thumb: oklch(0.708, 0.0, 0.0),
    switch_neutral_off: oklch(0.17, 0.0, 0.0),
    shadow_edge: oklcha(1.0, 0.0, 0.0, 0.1),
    shadow_drop: oklcha(0.0, 0.0, 0.0, 0.3),
    arrow_edge: Color::TRANSPARENT,
    arrow_stroke: oklch(0.32, 0.0, 0.0),
    skeleton: Color::srgb_u8(255, 255, 255).alpha(0.06),
    skeleton_shimmer: Color::WHITE,
    focus_outline: Color::srgb_u8(153, 200, 255),
    focus_outline_halo: Color::srgb_u8(16, 16, 16),
    selection: Color::srgb(0x365373),
    selection_page: Color::srgb(0x3e638b).alpha(0.8),
    code_highlight: Color::WHITE.alpha(0.08),
    code_text: Color::srgb(0xffffff),
    code_keyword: Color::srgb(0xa0a0a0),
    code_function: Color::srgb(0xffc799),
    code_parameter: Color::srgb(0xffffff),
    code_constant: Color::srgb(0xffc799),
    link_line: 0.65,
    chart: ChartTheme {
        series: [0x4290F0, 0xEEB720, 0xE8649D, 0x8D58EE, 0x50C3B6, 0xD37536].map(Color::srgb),
        attention: Color::srgb(0xFC574A),
        warning: Color::srgb(0xF8A054),
        success: Color::srgb(0x00A63E),
        neutral: Color::srgb(0x8EC5FF),
        disabled: Color::srgb(0x878787),
        skeleton: Color::srgb(0x5C5C5C),
        sequential: [0x03254F, 0x0E58B4, 0x4290F0, 0xA6BFDD, 0xE1EAF4].map(Color::srgb),
        text_primary: Color::srgb(0x9CA3AF),
        text_secondary: Color::srgb(0x6B7280),
        axis_line: Color::srgb(0xCBCBCE),
        grid_line: Color::srgb(0x9CA3AF).alpha(0.2),
        marker_label_bg: Color::srgb(0x000000).alpha(0.5),
        pie_halo: Color::BLACK,
        pie_label: Color::srgb(0xcccccc),
        sankey_link_gray: Color::srgb(0xd1d5db),
        sankey_tooltip_text: Color::srgb(0xb3b4b7),
        sankey_tooltip_bg: Color::srgb(0x3a3e44),
        map_area: Color::srgb(0x2B2C31),
        map_scale: [0x26456C, 0x2C68BE, 0x4290F0, 0x79AEF4, 0xBBD6FA].map(Color::srgb),
    },
    syntax: None,
    words: &Words::ENGLISH,
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kumo_defaults_preserve_exact_parity() {
        let light = Theme::light();
        let dark = Theme::dark();

        assert!(!light.dark);
        assert!(dark.dark);
        assert_eq!(Theme::of(false), light);
        assert_eq!(Theme::of(true), dark);

        // Emphasis & banner ink tokens.
        assert_eq!(light.text_on_brand, Color::WHITE);
        assert_eq!(light.text_on_danger, Color::WHITE);
        assert_eq!(light.text_on_info, Color::WHITE);
        assert_eq!(light.text_on_success, Color::WHITE);
        assert_eq!(light.text_on_warning, Color::WHITE);
        assert_eq!(light.banner_secondary, oklch(0.371, 0.0, 0.0));
        assert_eq!(light.text_on_banner_secondary, Color::WHITE);
        assert_eq!(dark.text_on_brand, Color::WHITE);
        assert_eq!(dark.text_on_danger, Color::WHITE);
        assert_eq!(dark.text_on_info, Color::WHITE);
        assert_eq!(dark.text_on_success, Color::WHITE);
        assert_eq!(dark.text_on_warning, Color::WHITE);
        assert_eq!(dark.banner_secondary, oklch(0.371, 0.0, 0.0));
        assert_eq!(dark.text_on_banner_secondary, Color::WHITE);

        // Badge ink tokens.
        assert_eq!(light.badge_neutral_text, Color::WHITE);
        assert_eq!(light.badge_red_text, Color::WHITE);
        assert_eq!(light.badge_orange_text, Color::BLACK);
        assert_eq!(light.badge_green_text, Color::WHITE);
        assert_eq!(light.badge_teal_text, Color::WHITE);
        assert_eq!(light.badge_blue_text, Color::WHITE);
        assert_eq!(light.badge_purple_text, Color::WHITE);
        assert_eq!(dark.badge_neutral_text, Color::WHITE);
        assert_eq!(dark.badge_red_text, Color::WHITE);
        assert_eq!(dark.badge_orange_text, Color::BLACK);
        assert_eq!(dark.badge_green_text, Color::WHITE);
        assert_eq!(dark.badge_teal_text, Color::WHITE);
        assert_eq!(dark.badge_blue_text, Color::WHITE);
        assert_eq!(dark.badge_purple_text, Color::WHITE);

        // Focus, selection, highlight, shimmer.
        assert_eq!(light.focus_outline, Color::srgb_u8(0, 95, 204));
        assert_eq!(light.focus_outline_halo, Color::srgb_u8(255, 255, 255));
        assert_eq!(light.selection, Color::srgb(0xb3d7fe));
        assert_eq!(light.selection_page, Color::srgb(0x80bcfd).alpha(0.6));
        assert_eq!(light.code_highlight, Color::BLACK.alpha(0.05));
        assert_eq!(light.skeleton_shimmer, Color::BLACK);

        assert_eq!(dark.focus_outline, Color::srgb_u8(153, 200, 255));
        assert_eq!(dark.focus_outline_halo, Color::srgb_u8(16, 16, 16));
        assert_eq!(dark.selection, Color::srgb(0x365373));
        assert_eq!(dark.selection_page, Color::srgb(0x3e638b).alpha(0.8));
        assert_eq!(dark.code_highlight, Color::WHITE.alpha(0.08));
        assert_eq!(dark.skeleton_shimmer, Color::WHITE);

        // Chart constants & syntax.
        assert_eq!(light.chart.marker_label_bg, Color::srgb(0xFFFFFF).alpha(0.5));
        assert_eq!(dark.chart.marker_label_bg, Color::srgb(0x000000).alpha(0.5));
        assert_eq!(light.chart.pie_halo, Color::WHITE);
        assert_eq!(dark.chart.pie_halo, Color::BLACK);
        assert_eq!(light.chart.sankey_link_gray, Color::srgb(0xd1d5db));
        assert_eq!(dark.chart.sankey_link_gray, Color::srgb(0xd1d5db));
        assert!(light.syntax.is_none());
        assert!(dark.syntax.is_none());
    }
}
