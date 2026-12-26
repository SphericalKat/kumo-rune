//! Perceptual theme derivation engine converting a [`ColorScheme`] into a complete [`Theme`].

use rune::Color;

use crate::theme::color_math::{
    best_contrast_pair, composite_over, contrast_ratio, ensure_contrast, ensure_contrast_multi, from_oklch,
    is_dark_color, mix_oklab, shift_lightness,
};
use crate::theme::{ChartTheme, ColorScheme, ContrastLevel, SyntaxTheme, Theme, Words};

/// Builder that derives a contrast-checked [`Theme`] from a [`ColorScheme`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeEngine {
    scheme: ColorScheme,
    contrast: ContrastLevel,
    surface_elevation: f32,
    accent_tint_strength: f32,
    words: &'static Words,
}

impl ThemeEngine {
    /// Creates an engine using default settings (`ContrastLevel::Standard`, elevation `1.0`, tint `0.0`, English).
    pub fn new(scheme: ColorScheme) -> Self {
        Self {
            scheme,
            contrast: ContrastLevel::Standard,
            surface_elevation: 1.0,
            accent_tint_strength: 0.0,
            words: &Words::ENGLISH,
        }
    }

    /// Sets the target WCAG 2.1 contrast level.
    pub fn contrast(mut self, level: ContrastLevel) -> Self {
        self.contrast = level;
        self
    }

    /// Scales the lightness separation between derived neutral surfaces, clamped to `[0.5, 2.0]`.
    pub fn surface_elevation(mut self, factor: f32) -> Self {
        self.surface_elevation = factor.clamp(0.5, 2.0);
        self
    }

    /// Blends a subtle amount of the accent hue into neutral surfaces, clamped to `[0.0, 0.25]`.
    pub fn accent_tint_strength(mut self, strength: f32) -> Self {
        self.accent_tint_strength = strength.clamp(0.0, 0.25);
        self
    }

    /// Sets the localized fixed words table used by components.
    pub fn words(mut self, words: &'static Words) -> Self {
        self.words = words;
        self
    }

    /// Derives a complete [`Theme`].
    pub fn build(&self) -> Theme {
        let s = self.scheme;
        let e = self.surface_elevation;
        let t = self.accent_tint_strength;
        let (text_min, ui_min) = match self.contrast {
            ContrastLevel::Standard => (4.5, 3.0),
            ContrastLevel::High => (7.0, 4.5),
        };
        let dark = s.polarity.is_dark();
        let tint_surface = |c: Color| if t > 0.0 { mix_oklab(c, s.accent, t * 0.25) } else { c };

        // Neutral surfaces.
        let canvas = tint_surface(s.background);
        let dir = if dark { 1.0 } else { -1.0 };
        let base = s.surface.map(tint_surface).unwrap_or_else(|| shift_lightness(canvas, dir * 0.045 * e));
        let elevated = s
            .elevated
            .map(tint_surface)
            .unwrap_or_else(|| shift_lightness(canvas, if dark { 0.025 * e } else { -0.015 * e }));
        let recessed = s
            .recessed
            .map(tint_surface)
            .unwrap_or_else(|| shift_lightness(canvas, if dark { 0.035 * e } else { -0.025 * e }));
        let control = s
            .surface
            .map(tint_surface)
            .unwrap_or_else(|| shift_lightness(canvas, if dark { 0.065 * e } else { 0.015 * e }));
        let overlay =
            s.overlay.map(tint_surface).unwrap_or_else(|| if dark { shift_lightness(base, 0.065 * e) } else { canvas });

        let tint = mix_oklab(base, s.foreground, if dark { 0.12 } else { 0.05 });
        let fill = mix_oklab(canvas, s.foreground, if dark { 0.18 } else { 0.10 });
        let fill_hover = mix_oklab(canvas, s.foreground, if dark { 0.24 } else { 0.06 });
        let interact = mix_oklab(canvas, s.foreground, if dark { 0.26 } else { 0.16 });
        let contrast = ensure_contrast(s.foreground, canvas, text_min, !dark);
        let line = s
            .border
            .unwrap_or_else(|| if dark { mix_oklab(base, s.foreground, 0.20) } else { s.foreground.alpha(0.12) });
        let hairline = if let Some(b) = s.border {
            mix_oklab(canvas, b, 0.72)
        } else {
            mix_oklab(canvas, s.foreground, if dark { 0.15 } else { 0.08 })
        };
        let focus = ensure_contrast(s.foreground, canvas, text_min, !dark);

        // Brand and text hierarchy.
        let brand = s.accent;
        let neutral_surfaces = [canvas, base, control, recessed];
        let text_default = ensure_contrast_multi(s.foreground, &neutral_surfaces, text_min, !dark);
        let text_strong = ensure_contrast_multi(
            shift_lightness(s.foreground, if dark { 0.04 } else { -0.04 }),
            &neutral_surfaces,
            text_min,
            !dark,
        );
        let text_subtle = ensure_contrast_multi(
            s.muted_foreground.unwrap_or_else(|| mix_oklab(base, text_default, if dark { 0.68 } else { 0.62 })),
            &[canvas, base],
            text_min,
            !dark,
        );
        let text_placeholder = mix_oklab(control, text_default, 0.50);
        let text_inactive = mix_oklab(canvas, text_default, if dark { 0.30 } else { 0.22 });
        let inv_cand = best_contrast_pair(contrast, canvas, shift_lightness(canvas, if dark { -0.05 } else { 0.05 }));
        let text_inverse = ensure_contrast(inv_cand, contrast, text_min, !is_dark_color(contrast));

        // Semantic hues (derived harmonically in OKLCH when omitted).
        let info = s.info.unwrap_or_else(|| from_oklch(if dark { 0.68 } else { 0.56 }, 0.16, 255.0, 1.0));
        let success = s.success.unwrap_or_else(|| from_oklch(if dark { 0.72 } else { 0.55 }, 0.15, 152.0, 1.0));
        let warning = s.warning.unwrap_or_else(|| from_oklch(if dark { 0.76 } else { 0.70 }, 0.15, 70.0, 1.0));
        let danger = s.danger.unwrap_or_else(|| from_oklch(if dark { 0.66 } else { 0.55 }, 0.19, 25.0, 1.0));
        let orange = s
            .orange
            .unwrap_or_else(|| shift_lightness(from_oklch(0.75, 0.16, 55.0, 1.0), if dark { 0.02 } else { -0.02 }));
        let teal = s.teal.unwrap_or_else(|| from_oklch(if dark { 0.72 } else { 0.52 }, 0.10, 185.0, 1.0));
        let purple = s.purple.unwrap_or_else(|| from_oklch(if dark { 0.68 } else { 0.50 }, 0.18, 300.0, 1.0));
        let pink = s.pink.unwrap_or_else(|| from_oklch(if dark { 0.72 } else { 0.58 }, 0.16, 350.0, 1.0));
        let link = s.link.unwrap_or(info);

        // Semantic tints.
        let info_tint = info.alpha(if dark { 0.18 } else { 0.14 });
        let success_tint = success.alpha(if dark { 0.18 } else { 0.14 });
        let warning_tint = warning.alpha(if dark { 0.18 } else { 0.15 });
        let danger_tint = danger.alpha(if dark { 0.18 } else { 0.14 });

        // Semantic text checked against its tint composited over `base` (or `canvas` for links).
        let text_link = ensure_contrast(link, canvas, text_min, !dark);
        let text_info = ensure_contrast(info, composite_over(info_tint, base), text_min, !dark);
        let text_success = ensure_contrast(success, composite_over(success_tint, base), text_min, !dark);
        let text_warning = ensure_contrast(warning, composite_over(warning_tint, base), text_min, !dark);
        let text_danger = ensure_contrast(danger, composite_over(danger_tint, base), text_min, !dark);

        // Emphasis and badge ink helpers.
        let ink_on = |bg: Color| {
            let picked = best_contrast_pair(bg, Color::BLACK, Color::WHITE);
            ensure_contrast(picked, bg, text_min, !is_dark_color(bg))
        };
        let ink_on_gradient = |tone: Color| {
            let w_tone = contrast_ratio(Color::WHITE, tone);
            let b_tone = contrast_ratio(Color::BLACK, tone);
            if w_tone >= 4.5 && b_tone < 4.5 {
                Color::WHITE
            } else if b_tone >= 4.5 && w_tone < 4.5 {
                Color::BLACK
            } else {
                let top = mix_oklab(tone, Color::WHITE, 0.15);
                let light_min = w_tone.min(contrast_ratio(Color::WHITE, top));
                let dark_min = b_tone.min(contrast_ratio(Color::BLACK, top));
                if light_min >= dark_min { Color::WHITE } else { Color::BLACK }
            }
        };

        let text_on_brand = ink_on_gradient(brand);
        let text_on_danger = ink_on_gradient(danger);
        let text_on_info = ink_on_gradient(info);
        let text_on_success = ink_on_gradient(success);
        let text_on_warning = ink_on_gradient(warning);
        let banner_secondary =
            if dark { mix_oklab(base, text_default, 0.25) } else { shift_lightness(text_default, 0.22) };
        let text_on_banner_secondary = ink_on_gradient(banner_secondary);

        // Badges.
        let badge_inverted = contrast;
        let badge_inverted_text = ink_on(badge_inverted);
        let badge_secondary = recessed;
        let badge_secondary_text = ensure_contrast(text_default, badge_secondary, text_min, !dark);
        let badge_neutral = mix_oklab(canvas, text_default, if dark { 0.45 } else { 0.55 });
        let badge_red = danger;
        let badge_orange = orange;
        let badge_green = success;
        let badge_teal = teal;
        let badge_blue = info;
        let badge_purple = purple;
        let badge_teal_subtle = ensure_contrast(teal, base, text_min, !dark);
        let badge_neutral_text = ink_on(badge_neutral);
        let badge_red_text = ink_on(badge_red);
        let badge_orange_text = ink_on(badge_orange);
        let badge_green_text = ink_on(badge_green);
        let badge_teal_text = ink_on(badge_teal);
        let badge_blue_text = ink_on(badge_blue);
        let badge_purple_text = ink_on(badge_purple);

        // Switches.
        let switch_on = brand;
        let switch_on_ring = shift_lightness(brand, if dark { 0.08 } else { -0.08 });
        let switch_on_thumb = ink_on(switch_on);
        let switch_off = fill;
        let switch_off_ring = interact;
        let switch_neutral_on = if dark { base } else { text_subtle };
        let switch_neutral_on_ring = if dark { interact } else { shift_lightness(text_subtle, -0.12) };
        let switch_neutral_on_thumb = if dark { text_subtle } else { Color::WHITE };
        let switch_neutral_off = if dark { base } else { Color::TRANSPARENT };

        // Shadows, arrows, skeleton, focus, selection, and code highlight.
        let shadow_edge = if dark { Color::WHITE.alpha(0.10) } else { Color::BLACK.alpha(0.12) };
        let shadow_drop = if dark { Color::BLACK.alpha(0.32) } else { Color::BLACK.alpha(0.08) };
        let arrow_edge = if dark { Color::TRANSPARENT } else { line };
        let arrow_stroke = if dark { line } else { Color::TRANSPARENT };
        let skeleton = mix_oklab(canvas, text_default, if dark { 0.09 } else { 0.06 });
        let skeleton_shimmer = if dark { Color::WHITE } else { Color::BLACK };
        let focus_outline = ensure_contrast(brand, canvas, ui_min, !dark);
        let focus_outline_halo = canvas;
        let selection = mix_oklab(canvas, brand, if dark { 0.35 } else { 0.25 });
        let selection_page =
            mix_oklab(canvas, brand, if dark { 0.40 } else { 0.30 }).alpha(if dark { 0.72 } else { 0.55 });
        let code_highlight = if dark { Color::WHITE.alpha(0.08) } else { Color::BLACK.alpha(0.05) };

        // Syntax theme.
        let syntax = SyntaxTheme {
            text: text_default,
            comment: ensure_contrast(mix_oklab(base, text_default, 0.50), base, 3.0, !dark),
            keyword: ensure_contrast(purple, base, text_min, !dark),
            operator: ensure_contrast(teal, base, text_min, !dark),
            function: ensure_contrast(info, base, text_min, !dark),
            type_name: ensure_contrast(warning, base, text_min, !dark),
            string: ensure_contrast(success, base, text_min, !dark),
            number: ensure_contrast(orange, base, text_min, !dark),
            constant: ensure_contrast(pink, base, text_min, !dark),
            variable: text_default,
            parameter: ensure_contrast(danger, base, text_min, !dark),
            property: ensure_contrast(link, base, text_min, !dark),
            tag: ensure_contrast(danger, base, text_min, !dark),
            attribute: ensure_contrast(warning, base, text_min, !dark),
            punctuation: ensure_contrast(text_subtle, base, 3.0, !dark),
            diff_plus: ensure_contrast(success, base, text_min, !dark),
            diff_minus: ensure_contrast(danger, base, text_min, !dark),
        };

        // Chart theme.
        let seq_low = mix_oklab(canvas, info, 0.14);
        let seq_high = mix_oklab(info, text_default, if dark { 0.65 } else { 0.55 });
        let map_low = mix_oklab(canvas, brand, 0.20);
        let map_high = mix_oklab(brand, text_default, if dark { 0.55 } else { 0.50 });
        let chart = ChartTheme {
            series: [info, warning, pink, purple, teal, orange],
            attention: danger,
            warning,
            success,
            neutral: mix_oklab(canvas, info, if dark { 0.45 } else { 0.35 }),
            disabled: mix_oklab(canvas, text_default, 0.35),
            skeleton: mix_oklab(canvas, text_default, 0.20),
            sequential: [seq_low, mix_oklab(seq_low, info, 0.5), info, mix_oklab(info, seq_high, 0.5), seq_high],
            text_primary: text_subtle,
            text_secondary: text_placeholder,
            axis_line: mix_oklab(canvas, text_default, if dark { 0.55 } else { 0.45 }),
            grid_line: text_subtle.alpha(0.2),
            marker_label_bg: canvas.alpha(0.7),
            pie_halo: canvas,
            pie_label: text_default,
            sankey_link_gray: mix_oklab(canvas, text_default, 0.28),
            sankey_tooltip_text: text_default,
            sankey_tooltip_bg: overlay,
            map_area: mix_oklab(canvas, text_default, if dark { 0.14 } else { 0.10 }),
            map_scale: [map_low, mix_oklab(map_low, brand, 0.5), brand, mix_oklab(brand, map_high, 0.5), map_high],
        };

        Theme {
            dark,
            canvas,
            elevated,
            recessed,
            base,
            tint,
            contrast,
            overlay,
            control,
            interact,
            fill,
            fill_hover,
            line,
            hairline,
            focus,
            brand,
            text_default,
            text_strong,
            text_subtle,
            text_inactive,
            text_placeholder,
            text_inverse,
            text_link,
            text_info,
            text_success,
            text_warning,
            text_danger,
            text_on_brand,
            text_on_danger,
            text_on_info,
            text_on_success,
            text_on_warning,
            banner_secondary,
            text_on_banner_secondary,
            info,
            info_tint,
            success,
            success_tint,
            warning,
            warning_tint,
            danger,
            danger_tint,
            badge_inverted,
            badge_inverted_text,
            badge_secondary,
            badge_secondary_text,
            badge_neutral,
            badge_red,
            badge_orange,
            badge_green,
            badge_teal,
            badge_blue,
            badge_purple,
            badge_teal_subtle,
            badge_neutral_text,
            badge_red_text,
            badge_orange_text,
            badge_green_text,
            badge_teal_text,
            badge_blue_text,
            badge_purple_text,
            switch_on,
            switch_on_ring,
            switch_on_thumb,
            switch_off,
            switch_off_ring,
            switch_neutral_on,
            switch_neutral_on_ring,
            switch_neutral_on_thumb,
            switch_neutral_off,
            shadow_edge,
            shadow_drop,
            arrow_edge,
            arrow_stroke,
            skeleton,
            skeleton_shimmer,
            focus_outline,
            focus_outline_halo,
            selection,
            selection_page,
            code_highlight,
            code_text: syntax.text,
            code_keyword: syntax.keyword,
            code_function: syntax.function,
            code_parameter: syntax.parameter,
            code_constant: syntax.constant,
            link_line: if dark { 0.65 } else { 0.35 },
            chart,
            syntax: Some(syntax),
            words: self.words,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Polarity;
    use crate::theme::color_math::to_oklch;

    #[test]
    fn seed_light_and_dark_meet_aa_contrast() {
        let light = ColorScheme::from_seed(Color::srgb(0xfafafa), Color::srgb(0x1f2328), Color::srgb(0x0969da));
        assert_eq!(light.polarity, Polarity::Light);
        let lt = Theme::from_scheme(light);
        assert!(!lt.dark);
        for bg in [lt.canvas, lt.base, lt.control, lt.recessed] {
            assert!(contrast_ratio(lt.text_default, bg) >= 4.5);
            assert!(contrast_ratio(lt.text_strong, bg) >= 4.5);
        }
        assert!(contrast_ratio(lt.text_subtle, lt.canvas) >= 4.5);
        assert!(contrast_ratio(lt.text_subtle, lt.base) >= 4.5);
        assert!(contrast_ratio(lt.focus_outline, lt.canvas) >= 3.0);
        assert!(lt.syntax.is_some());

        let dark = ColorScheme::from_seed(Color::srgb(0x0d1117), Color::srgb(0xc9d1d9), Color::srgb(0x58a6ff));
        assert_eq!(dark.polarity, Polarity::Dark);
        let dt = Theme::from_scheme(dark);
        assert!(dt.dark);
        for bg in [dt.canvas, dt.base, dt.control, dt.recessed] {
            assert!(contrast_ratio(dt.text_default, bg) >= 4.5);
            assert!(contrast_ratio(dt.text_strong, bg) >= 4.5);
        }
        assert!(contrast_ratio(dt.text_subtle, dt.canvas) >= 4.5);
        assert!(contrast_ratio(dt.text_subtle, dt.base) >= 4.5);
        assert!(contrast_ratio(dt.focus_outline, dt.canvas) >= 3.0);
        assert!(dt.syntax.is_some());
    }

    #[test]
    fn high_contrast_enforces_aaa_on_neutral_surfaces() {
        let scheme = ColorScheme::from_seed(Color::srgb(0x1e1e2e), Color::srgb(0xcdd6f4), Color::srgb(0x89b4fa));
        let t = ThemeEngine::new(scheme).contrast(ContrastLevel::High).build();
        for bg in [t.canvas, t.base, t.control, t.recessed] {
            assert!(contrast_ratio(t.text_default, bg) >= 7.0);
            assert!(contrast_ratio(t.text_strong, bg) >= 7.0);
        }
        assert!(contrast_ratio(t.text_subtle, t.canvas) >= 7.0);
        assert!(contrast_ratio(t.text_subtle, t.base) >= 7.0);
        assert!(contrast_ratio(t.focus_outline, t.canvas) >= 4.5);
    }

    #[test]
    fn pastel_accent_picks_dark_ink() {
        let scheme = ColorScheme::from_seed(Color::srgb(0x1e1e2e), Color::srgb(0xcdd6f4), Color::srgb(0x89b4fa));
        let t = Theme::from_scheme(scheme);
        assert_eq!(t.text_on_brand, Color::BLACK);
        assert_eq!(t.switch_on_thumb, Color::BLACK);
        assert!(contrast_ratio(t.text_on_brand, t.brand) >= 4.5);
    }

    #[test]
    fn surface_elevation_and_accent_tint_adjust_surfaces() {
        let scheme = ColorScheme::from_seed(Color::srgb(0x202020), Color::srgb(0xe8e8e8), Color::srgb(0xe05d44));
        let low_elev = ThemeEngine::new(scheme).surface_elevation(0.1).build();
        let high_elev = ThemeEngine::new(scheme).surface_elevation(5.0).build();
        let l_low = to_oklch(low_elev.base)[0] - to_oklch(low_elev.canvas)[0];
        let l_high = to_oklch(high_elev.base)[0] - to_oklch(high_elev.canvas)[0];
        assert!(l_high > l_low, "expected high elevation ({l_high}) > low elevation ({l_low})");

        let untinted = ThemeEngine::new(scheme).accent_tint_strength(0.0).build();
        let tinted = ThemeEngine::new(scheme).accent_tint_strength(1.0).build();
        assert!(to_oklch(tinted.canvas)[1] > to_oklch(untinted.canvas)[1]);
    }
}
