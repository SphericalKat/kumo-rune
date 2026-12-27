//! Perceptual theme derivation engine converting a [`ColorScheme`] into a complete [`Theme`].

use rune::Color;

use crate::theme::color_math::{
    best_contrast_pair, composite_over, contrast_ratio, ensure_contrast, ensure_contrast_multi, from_oklch,
    harmonize_hue, is_dark_color, mix_oklab, shift_lightness, to_oklch,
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
        self.surface_elevation = if factor.is_finite() { factor.clamp(0.5, 2.0) } else { 1.0 };
        self
    }

    /// Blends a subtle amount of the accent hue into neutral surfaces, clamped to `[0.0, 0.25]`.
    pub fn accent_tint_strength(mut self, strength: f32) -> Self {
        self.accent_tint_strength = if strength.is_finite() { strength.clamp(0.0, 0.25) } else { 0.0 };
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
        let tint_surface = |c: Color| if t > 0.0 { mix_oklab(c, s.accent, t * 0.25).alpha(c.a) } else { c };

        // Neutral surfaces (resolved to opaque backgrounds before mixing or contrast checks).
        let canvas = tint_surface(s.background);
        let polarity_backdrop = if dark { Color::BLACK } else { Color::WHITE };
        let canvas_bg = if canvas.a < 1.0 { composite_over(canvas, polarity_backdrop) } else { canvas };
        let resolve_surface = |c: Color| if c.a < 1.0 { composite_over(c, canvas_bg) } else { c };

        let base = s
            .surface
            .map(tint_surface)
            .unwrap_or_else(|| shift_lightness(canvas_bg, if dark { 0.045 * e } else { 0.015 * e }));
        let elevated = s
            .elevated
            .map(tint_surface)
            .unwrap_or_else(|| shift_lightness(canvas_bg, if dark { 0.025 * e } else { -0.015 * e }));
        let recessed = s
            .recessed
            .map(tint_surface)
            .unwrap_or_else(|| shift_lightness(canvas_bg, if dark { 0.035 * e } else { -0.025 * e }));
        let control = s
            .surface
            .map(tint_surface)
            .unwrap_or_else(|| shift_lightness(canvas_bg, if dark { 0.065 * e } else { 0.025 * e }));
        let overlay = s
            .overlay
            .map(tint_surface)
            .unwrap_or_else(|| if dark { shift_lightness(resolve_surface(base), 0.065 * e) } else { canvas_bg });

        let base_bg = resolve_surface(base);
        let elevated_bg = resolve_surface(elevated);
        let recessed_bg = resolve_surface(recessed);
        let control_bg = resolve_surface(control);
        let overlay_bg = resolve_surface(overlay);

        // Text hierarchy is rescued against the neutral surfaces first so derived fills/borders stay visible.
        let base_surfaces = [canvas_bg, base_bg, elevated_bg, recessed_bg, control_bg, overlay_bg];
        let text_default_0 = ensure_contrast_multi(s.foreground, &base_surfaces, text_min, !dark);
        let text_default_0_opaque = resolve_surface(text_default_0);

        let tint = mix_oklab(base_bg, text_default_0_opaque, if dark { 0.12 } else { 0.05 });
        let tint_bg = resolve_surface(tint);
        let neutral_surfaces = [canvas_bg, base_bg, elevated_bg, recessed_bg, control_bg, overlay_bg, tint_bg];

        let mut text_default = ensure_contrast_multi(text_default_0, &neutral_surfaces, text_min, !dark);
        let mut text_default_opaque = resolve_surface(text_default);
        let text_subtle = ensure_contrast_multi(
            s.muted_foreground
                .unwrap_or_else(|| mix_oklab(base_bg, text_default_opaque, if dark { 0.68 } else { 0.62 })),
            &neutral_surfaces,
            text_min,
            !dark,
        );
        // Keep primary text visually distinct from secondary text when both hit the contrast floor.
        let l_def = to_oklch(text_default_opaque)[0];
        let l_sub = to_oklch(resolve_surface(text_subtle))[0];
        let gap = if dark { l_def - l_sub } else { l_sub - l_def };
        if gap < 0.035 {
            let delta = if dark { 0.035 - gap } else { -(0.035 - gap) };
            text_default =
                ensure_contrast_multi(shift_lightness(text_default, delta), &neutral_surfaces, text_min, !dark);
            text_default_opaque = resolve_surface(text_default);
        }
        let text_strong = ensure_contrast_multi(
            shift_lightness(text_default, if dark { 0.04 } else { -0.04 }),
            &neutral_surfaces,
            text_min,
            !dark,
        );

        let fill = mix_oklab(canvas_bg, text_default_opaque, if dark { 0.18 } else { 0.10 });
        let fill_hover = mix_oklab(canvas_bg, text_default_opaque, if dark { 0.24 } else { 0.06 });
        let interact = mix_oklab(canvas_bg, text_default_opaque, if dark { 0.26 } else { 0.16 });
        let contrast = ensure_contrast(text_default_opaque, canvas_bg, text_min, !dark);
        let line = s.border.unwrap_or_else(|| {
            if dark { mix_oklab(base_bg, text_default_opaque, 0.20) } else { text_default_opaque.alpha(0.12) }
        });
        let hairline = if let Some(b) = s.border {
            mix_oklab(canvas_bg, resolve_surface(b), 0.72)
        } else {
            mix_oklab(canvas_bg, text_default_opaque, if dark { 0.15 } else { 0.08 })
        };
        let focus = ensure_contrast(text_default_opaque, canvas_bg, text_min, !dark);

        let text_placeholder = mix_oklab(control_bg, text_default_opaque, 0.50);
        let text_inactive = mix_oklab(canvas_bg, text_default_opaque, if dark { 0.30 } else { 0.22 });
        let inv_cand =
            best_contrast_pair(contrast, canvas_bg, shift_lightness(canvas_bg, if dark { -0.05 } else { 0.05 }));
        let text_inverse = ensure_contrast(inv_cand, contrast, text_min, !is_dark_color(contrast));

        // Brand meets UI contrast against `canvas` and `base` so focus rings and ON switch tracks satisfy WCAG 1.4.11.
        let accent = resolve_surface(s.accent);
        let brand = ensure_contrast_multi(accent, &[canvas_bg, base_bg], ui_min, !dark);

        // Semantic hues (derived harmonically in OKLCH when omitted).
        let harmonize = |c: Color| harmonize_hue(c, accent, 0.10);
        let info = s
            .info
            .map(resolve_surface)
            .unwrap_or_else(|| harmonize(from_oklch(if dark { 0.68 } else { 0.56 }, 0.16, 255.0, 1.0)));
        let success = s
            .success
            .map(resolve_surface)
            .unwrap_or_else(|| harmonize(from_oklch(if dark { 0.72 } else { 0.55 }, 0.15, 152.0, 1.0)));
        let warning = s
            .warning
            .map(resolve_surface)
            .unwrap_or_else(|| harmonize(from_oklch(if dark { 0.76 } else { 0.70 }, 0.15, 70.0, 1.0)));
        let danger = s
            .danger
            .map(resolve_surface)
            .unwrap_or_else(|| harmonize(from_oklch(if dark { 0.66 } else { 0.55 }, 0.19, 25.0, 1.0)));
        let orange = s.orange.map(resolve_surface).unwrap_or_else(|| {
            harmonize(shift_lightness(from_oklch(0.75, 0.16, 55.0, 1.0), if dark { 0.02 } else { -0.02 }))
        });
        let teal = s
            .teal
            .map(resolve_surface)
            .unwrap_or_else(|| harmonize(from_oklch(if dark { 0.72 } else { 0.52 }, 0.10, 185.0, 1.0)));
        let purple = s
            .purple
            .map(resolve_surface)
            .unwrap_or_else(|| harmonize(from_oklch(if dark { 0.68 } else { 0.50 }, 0.18, 300.0, 1.0)));
        let pink = s
            .pink
            .map(resolve_surface)
            .unwrap_or_else(|| harmonize(from_oklch(if dark { 0.72 } else { 0.58 }, 0.16, 350.0, 1.0)));
        let link = s.link.map(resolve_surface).unwrap_or(info);

        // Semantic tints (slightly lighter under `ContrastLevel::High` so semantic text reaches AAA 7.0:1).
        let (tint_alpha, warn_tint_alpha) = match (self.contrast, dark) {
            (ContrastLevel::High, true) => (0.12, 0.12),
            (ContrastLevel::High, false) => (0.10, 0.11),
            (ContrastLevel::Standard, true) => (0.18, 0.18),
            (ContrastLevel::Standard, false) => (0.14, 0.15),
        };
        let info_tint = info.alpha(tint_alpha);
        let success_tint = success.alpha(tint_alpha);
        let warning_tint = warning.alpha(warn_tint_alpha);
        let danger_tint = danger.alpha(tint_alpha);

        // Semantic text checked against `canvas`, `base`, and its tint composited over both (plus `control` for info toasts).
        let text_link = ensure_contrast_multi(link, &[canvas_bg, base_bg], text_min, !dark);
        let info_toast_bg = composite_over(info_tint.alpha(info_tint.a * 0.5), control_bg);
        let text_info = ensure_contrast_multi(
            info,
            &[
                canvas_bg,
                base_bg,
                control_bg,
                composite_over(info_tint, canvas_bg),
                composite_over(info_tint, base_bg),
                info_toast_bg,
            ],
            text_min,
            !dark,
        );
        let text_success = ensure_contrast_multi(
            success,
            &[canvas_bg, base_bg, composite_over(success_tint, canvas_bg), composite_over(success_tint, base_bg)],
            text_min,
            !dark,
        );
        let text_warning = ensure_contrast_multi(
            warning,
            &[canvas_bg, base_bg, composite_over(warning_tint, canvas_bg), composite_over(warning_tint, base_bg)],
            text_min,
            !dark,
        );
        let text_danger = ensure_contrast_multi(
            danger,
            &[canvas_bg, base_bg, composite_over(danger_tint, canvas_bg), composite_over(danger_tint, base_bg)],
            text_min,
            !dark,
        );

        // Emphasis and badge ink helpers.
        let ink_on = |bg: Color| best_contrast_pair(resolve_surface(bg), Color::BLACK, Color::WHITE);
        let ink_on_gradient = |tone: Color| {
            let tone = resolve_surface(tone);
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
        let banner_secondary = if dark {
            mix_oklab(base_bg, text_default_opaque, 0.25)
        } else {
            shift_lightness(text_default_opaque, 0.22)
        };
        let text_on_banner_secondary = ink_on_gradient(banner_secondary);

        // Badges.
        let badge_inverted = contrast;
        let badge_inverted_text = ink_on(badge_inverted);
        let badge_secondary = recessed;
        let badge_secondary_text = ensure_contrast(text_default, recessed_bg, text_min, !dark);
        let badge_neutral = mix_oklab(canvas_bg, text_default_opaque, if dark { 0.45 } else { 0.55 });
        let badge_red = danger;
        let badge_orange = orange;
        let badge_green = success;
        let badge_teal = teal;
        let badge_blue = info;
        let badge_purple = purple;
        let badge_teal_subtle = ensure_contrast_multi(teal, &[canvas_bg, base_bg], text_min, !dark);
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
        let skeleton = mix_oklab(canvas_bg, text_default_opaque, if dark { 0.09 } else { 0.06 });
        let skeleton_shimmer = if dark { Color::WHITE } else { Color::BLACK };
        let focus_outline = ensure_contrast_multi(brand, &[canvas_bg, base_bg], ui_min, !dark);
        let focus_outline_halo = canvas_bg;
        let selection = mix_oklab(canvas_bg, brand, if dark { 0.35 } else { 0.25 });
        let selection_page =
            mix_oklab(canvas_bg, brand, if dark { 0.40 } else { 0.30 }).alpha(if dark { 0.72 } else { 0.55 });
        let code_highlight = if dark { Color::WHITE.alpha(0.08) } else { Color::BLACK.alpha(0.05) };

        // Syntax theme checked against both `canvas` and `base`.
        let code_surfaces = [canvas_bg, base_bg];
        let syntax = SyntaxTheme {
            text: text_default,
            comment: ensure_contrast_multi(
                mix_oklab(base_bg, text_default_opaque, 0.50),
                &code_surfaces,
                ui_min,
                !dark,
            ),
            keyword: ensure_contrast_multi(purple, &code_surfaces, text_min, !dark),
            operator: ensure_contrast_multi(teal, &code_surfaces, text_min, !dark),
            function: ensure_contrast_multi(info, &code_surfaces, text_min, !dark),
            type_name: ensure_contrast_multi(warning, &code_surfaces, text_min, !dark),
            string: ensure_contrast_multi(success, &code_surfaces, text_min, !dark),
            number: ensure_contrast_multi(orange, &code_surfaces, text_min, !dark),
            constant: ensure_contrast_multi(pink, &code_surfaces, text_min, !dark),
            variable: text_default,
            parameter: ensure_contrast_multi(danger, &code_surfaces, text_min, !dark),
            property: ensure_contrast_multi(link, &code_surfaces, text_min, !dark),
            tag: ensure_contrast_multi(danger, &code_surfaces, text_min, !dark),
            attribute: ensure_contrast_multi(warning, &code_surfaces, text_min, !dark),
            punctuation: ensure_contrast_multi(text_subtle, &code_surfaces, ui_min, !dark),
            diff_plus: ensure_contrast_multi(success, &code_surfaces, text_min, !dark),
            diff_minus: ensure_contrast_multi(danger, &code_surfaces, text_min, !dark),
        };

        // Chart theme.
        let seq_low = mix_oklab(canvas_bg, info, 0.14);
        let seq_high = mix_oklab(info, text_default_opaque, if dark { 0.65 } else { 0.55 });
        let map_low = mix_oklab(canvas_bg, brand, 0.20);
        let map_high = mix_oklab(brand, text_default_opaque, if dark { 0.55 } else { 0.50 });
        let chart = ChartTheme {
            series: [info, warning, pink, purple, teal, orange],
            attention: danger,
            warning,
            success,
            neutral: mix_oklab(canvas_bg, info, if dark { 0.45 } else { 0.35 }),
            disabled: mix_oklab(canvas_bg, text_default_opaque, 0.35),
            skeleton: mix_oklab(canvas_bg, text_default_opaque, 0.20),
            sequential: [seq_low, mix_oklab(seq_low, info, 0.5), info, mix_oklab(info, seq_high, 0.5), seq_high],
            text_primary: text_subtle,
            text_secondary: text_placeholder,
            axis_line: mix_oklab(canvas_bg, text_default_opaque, if dark { 0.55 } else { 0.45 }),
            grid_line: text_subtle.alpha(0.2),
            marker_label_bg: canvas_bg.alpha(0.7),
            pie_halo: canvas,
            pie_label: text_default,
            sankey_link_gray: mix_oklab(canvas_bg, text_default_opaque, 0.28),
            sankey_tooltip_text: text_default,
            sankey_tooltip_bg: overlay,
            map_area: mix_oklab(canvas_bg, text_default_opaque, if dark { 0.14 } else { 0.10 }),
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

    fn assert_theme_contrast(t: &Theme, text_min: f32, ui_min: f32) {
        let resolve =
            |c: Color| if c.a < 1.0 { composite_over(c, if t.dark { Color::BLACK } else { Color::WHITE }) } else { c };
        let canvas = resolve(t.canvas);
        let resolve_on_canvas = |c: Color| if c.a < 1.0 { composite_over(c, canvas) } else { c };
        let neutrals = [
            canvas,
            resolve_on_canvas(t.base),
            resolve_on_canvas(t.elevated),
            resolve_on_canvas(t.recessed),
            resolve_on_canvas(t.control),
            resolve_on_canvas(t.overlay),
            resolve_on_canvas(t.tint),
        ];
        for bg in neutrals {
            assert!(
                contrast_ratio(t.text_default, bg) >= text_min,
                "text_default {}",
                contrast_ratio(t.text_default, bg)
            );
            assert!(contrast_ratio(t.text_strong, bg) >= text_min, "text_strong {}", contrast_ratio(t.text_strong, bg));
            assert!(contrast_ratio(t.text_subtle, bg) >= text_min, "text_subtle {}", contrast_ratio(t.text_subtle, bg));
        }
        let base = resolve_on_canvas(t.base);
        for bg in [canvas, base] {
            assert!(contrast_ratio(t.brand, bg) >= ui_min, "brand {}", contrast_ratio(t.brand, bg));
            assert!(
                contrast_ratio(t.focus_outline, bg) >= ui_min,
                "focus_outline {}",
                contrast_ratio(t.focus_outline, bg)
            );
            assert!(contrast_ratio(t.text_link, bg) >= text_min, "text_link {}", contrast_ratio(t.text_link, bg));
            assert!(
                contrast_ratio(t.badge_teal_subtle, bg) >= text_min,
                "badge_teal_subtle {}",
                contrast_ratio(t.badge_teal_subtle, bg)
            );
        }
        for (fg, tint) in [
            (t.text_info, t.info_tint),
            (t.text_success, t.success_tint),
            (t.text_warning, t.warning_tint),
            (t.text_danger, t.danger_tint),
        ] {
            for bg in [canvas, base, composite_over(tint, canvas), composite_over(tint, base)] {
                assert!(contrast_ratio(fg, bg) >= text_min, "semantic text {}", contrast_ratio(fg, bg));
            }
        }
        let syn = t.syntax.expect("derived theme should include syntax palette");
        for bg in [canvas, base] {
            for fg in [
                syn.keyword,
                syn.operator,
                syn.function,
                syn.type_name,
                syn.string,
                syn.number,
                syn.constant,
                syn.parameter,
                syn.property,
                syn.tag,
                syn.attribute,
                syn.diff_plus,
                syn.diff_minus,
            ] {
                assert!(contrast_ratio(fg, bg) >= text_min, "syntax token {}", contrast_ratio(fg, bg));
            }
            assert!(contrast_ratio(syn.comment, bg) >= ui_min, "comment {}", contrast_ratio(syn.comment, bg));
            assert!(
                contrast_ratio(syn.punctuation, bg) >= ui_min,
                "punctuation {}",
                contrast_ratio(syn.punctuation, bg)
            );
        }
    }

    #[test]
    fn seed_light_and_dark_meet_aa_contrast() {
        let light = ColorScheme::from_seed(Color::srgb(0xfafafa), Color::srgb(0x1f2328), Color::srgb(0x0969da));
        assert_eq!(light.polarity, Polarity::Light);
        let lt = Theme::from_scheme(light);
        assert!(!lt.dark);
        assert_theme_contrast(&lt, 4.5, 3.0);

        let dark = ColorScheme::from_seed(Color::srgb(0x0d1117), Color::srgb(0xc9d1d9), Color::srgb(0x58a6ff));
        assert_eq!(dark.polarity, Polarity::Dark);
        let dt = Theme::from_scheme(dark);
        assert!(dt.dark);
        assert_theme_contrast(&dt, 4.5, 3.0);
    }

    #[test]
    fn high_contrast_enforces_aaa_on_neutral_surfaces() {
        let scheme = ColorScheme::from_seed(Color::srgb(0x1e1e2e), Color::srgb(0xcdd6f4), Color::srgb(0x89b4fa));
        let t = ThemeEngine::new(scheme).contrast(ContrastLevel::High).build();
        assert_theme_contrast(&t, 7.0, 4.5);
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

    #[test]
    fn light_seed_preserves_surface_hierarchy() {
        for bg in [Color::srgb(0xfafafa), Color::WHITE] {
            let scheme = ColorScheme::from_seed(bg, Color::srgb(0x1f2328), Color::srgb(0x0969da));
            let t = Theme::from_scheme(scheme);
            let l_rec = to_oklch(t.recessed)[0];
            let l_elev = to_oklch(t.elevated)[0];
            let l_canvas = to_oklch(t.canvas)[0];
            let l_base = to_oklch(t.base)[0];
            let l_ctrl = to_oklch(t.control)[0];
            assert!(
                l_rec < l_elev && l_elev <= l_canvas && l_canvas <= l_base && l_base <= l_ctrl,
                "expected recessed ({l_rec}) < elevated ({l_elev}) <= canvas ({l_canvas}) <= base ({l_base}) <= control ({l_ctrl})"
            );
        }
    }

    #[test]
    fn low_contrast_foreground_keeps_neutral_fills_visible() {
        let scheme = ColorScheme::from_seed(Color::srgb(0x111111), Color::srgb(0x181818), Color::srgb(0x4f8cff));
        let t = Theme::from_scheme(scheme);
        assert_theme_contrast(&t, 4.5, 3.0);
        for (name, c) in [("tint", t.tint), ("fill", t.fill), ("interact", t.interact), ("hairline", t.hairline)] {
            assert!(
                (to_oklch(c)[0] - to_oklch(t.canvas)[0]).abs() > 0.02,
                "expected {name} to stay distinct from canvas"
            );
        }
    }

    #[test]
    fn translucent_overrides_maintain_contrast() {
        let dark_surface = ColorScheme::from_seed(Color::srgb(0x111111), Color::srgb(0xeeeeee), Color::srgb(0x4f8cff))
            .with_surface(Color::WHITE.alpha(0.06));
        assert_theme_contrast(&Theme::from_scheme(dark_surface), 4.5, 3.0);

        let dark_muted = ColorScheme::from_seed(Color::srgb(0x111111), Color::srgb(0xeeeeee), Color::srgb(0x4f8cff))
            .with_muted_foreground(Color::WHITE.alpha(0.20));
        assert_theme_contrast(&Theme::from_scheme(dark_muted), 4.5, 3.0);

        let translucent_bg = ColorScheme::new(
            "Translucent",
            Polarity::Dark,
            Color::srgb(0x111111).alpha(0.8),
            Color::srgb(0xeeeeee),
            Color::srgb(0x4f8cff),
        );
        assert_theme_contrast(&Theme::from_scheme(translucent_bg), 4.5, 3.0);
    }

    #[test]
    fn nan_and_infinite_builder_values_fall_back_safely() {
        let scheme = ColorScheme::from_seed(Color::srgb(0xfafafa), Color::srgb(0x1f2328), Color::srgb(0x0969da));
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let t = ThemeEngine::new(scheme).surface_elevation(v).accent_tint_strength(v).build();
            assert!(!is_dark_color(t.canvas) && !is_dark_color(t.base));
            assert_theme_contrast(&t, 4.5, 3.0);
        }
    }
}
