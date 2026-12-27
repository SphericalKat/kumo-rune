//! Perceptual OKLab/OKLCH colour math, sRGB alpha compositing, and WCAG 2.1 contrast helpers.

use rune::Color;

/// Converts a [`Color`] to OKLCH `[L, C, H_deg, alpha]` with hue normalized to `[0.0, 360.0)`.
pub(crate) fn to_oklch(c: Color) -> [f32; 4] {
    let [l, a, b, alpha] = c.to_oklab();
    let chroma = (a * a + b * b).sqrt();
    let h_deg = b.atan2(a).to_degrees().rem_euclid(360.0);
    let h_deg = if h_deg >= 360.0 { 0.0 } else { h_deg };
    [l, chroma, h_deg, alpha]
}

/// Converts OKLCH `[l, c, h_deg, alpha]` to a gamut-mapped [`Color`].
pub(crate) fn from_oklch(l: f32, c: f32, h_deg: f32, alpha: f32) -> Color {
    let (sin, cos) = h_deg.to_radians().sin_cos();
    let c = c.max(0.0);
    Color::from_oklab_mapped([l.clamp(0.0, 1.0), c * cos, c * sin, alpha.clamp(0.0, 1.0)])
}

/// Linearly interpolates between `a` and `b` in OKLab space, clamped to `t ∈ [0.0, 1.0]`.
pub(crate) fn mix_oklab(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let la = a.to_oklab();
    let lb = b.to_oklab();
    Color::from_oklab_mapped(std::array::from_fn(|i| la[i] + (lb[i] - la[i]) * t))
}

/// Shifts the OKLCH lightness of `c` by `delta_l`, clamped to `[0.0, 1.0]`.
pub(crate) fn shift_lightness(c: Color, delta_l: f32) -> Color {
    let [l, ch, h, a] = to_oklch(c);
    from_oklch((l + delta_l).clamp(0.0, 1.0), ch, h, a)
}

/// Returns `true` when `c` is below the WCAG midpoint luminance (`0.1791`), where black and white have equal contrast.
pub(crate) fn is_dark_color(c: Color) -> bool {
    c.luminance() < 0.1791
}

/// Encodes a linear sRGB channel value (`[0.0, 1.0]`) using the IEC 61966-2-1 transfer function.
pub(crate) fn srgb_encode(lin: f32) -> f32 {
    let v = lin.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// Decodes a gamma-encoded sRGB channel value (`[0.0, 1.0]`) to linear sRGB using the IEC 61966-2-1 transfer function.
pub(crate) fn srgb_decode(s: f32) -> f32 {
    let v = s.clamp(0.0, 1.0);
    if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// Alpha-composites `fg` over `bg` in gamma-encoded sRGB space (matching Rune's `.srgb_blend(true)` mode).
pub(crate) fn composite_over(fg: Color, bg: Color) -> Color {
    let af = fg.a.clamp(0.0, 1.0);
    let ab = bg.a.clamp(0.0, 1.0);
    let out_a = af + ab * (1.0 - af);
    if out_a <= 0.0 {
        return Color::TRANSPARENT;
    }
    let blend = |fc: f32, bc: f32| {
        let sf = srgb_encode(fc);
        let sb = srgb_encode(bc);
        srgb_decode((sf * af + sb * ab * (1.0 - af)) / out_a)
    };
    Color { r: blend(fg.r, bg.r), g: blend(fg.g, bg.g), b: blend(fg.b, bg.b), a: out_a }
}

/// Exact WCAG 2.1 contrast ratio `(L1 + 0.05) / (L2 + 0.05)` between `fg` and `bg`, compositing translucent `fg` over `bg`.
pub(crate) fn contrast_ratio(fg: Color, bg: Color) -> f32 {
    let effective_fg = if fg.a < 1.0 { composite_over(fg, bg) } else { fg };
    let la = effective_fg.luminance().max(0.0);
    let lb = bg.luminance().max(0.0);
    let (l1, l2) = if la >= lb { (la, lb) } else { (lb, la) };
    (l1 + 0.05) / (l2 + 0.05)
}

/// Returns whichever of `dark_candidate` or `light_candidate` achieves the higher WCAG contrast ratio against `bg`.
pub(crate) fn best_contrast_pair(bg: Color, dark_candidate: Color, light_candidate: Color) -> Color {
    if contrast_ratio(dark_candidate, bg) > contrast_ratio(light_candidate, bg) {
        dark_candidate
    } else {
        light_candidate
    }
}

fn search_direction(fg: Color, bgs: &[Color], min_ratio: f32, darker: bool) -> Option<Color> {
    let [l, ch, h, a] = to_oklch(fg);
    let meets_all = |c: Color| bgs.iter().all(|&bg| contrast_ratio(c, bg) >= min_ratio);
    let end_l = if darker { 0.0 } else { 1.0 };
    if !meets_all(from_oklch(end_l, ch, h, a)) {
        return None;
    }
    let (mut lo, mut hi) = if darker { (0.0, l) } else { (l, 1.0) };
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        let cand = from_oklch(mid, ch, h, a);
        if meets_all(cand) {
            if darker {
                lo = mid;
            } else {
                hi = mid;
            }
        } else if darker {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Some(from_oklch(if darker { lo } else { hi }, ch, h, a))
}

/// Adjusts `fg`'s OKLCH lightness so its contrast against `bg` is at least `min_ratio`.
///
/// Searches in the preferred direction (`prefer_darker`) over 16 binary-search iterations, falling back to the
/// opposite direction, raising alpha for translucent inputs, or opaque black/white if unreachable.
pub(crate) fn ensure_contrast(fg: Color, bg: Color, min_ratio: f32, prefer_darker: bool) -> Color {
    ensure_contrast_multi(fg, &[bg], min_ratio, prefer_darker)
}

/// Adjusts `fg`'s OKLCH lightness so its contrast against every background in `bgs` is at least `min_ratio`.
///
/// Searches in the preferred direction (`prefer_darker`) over 16 binary-search iterations, falling back to the
/// opposite direction, raising alpha when `fg.a < 1.0`, or whichever of opaque black/white yields the highest
/// minimum contrast across `bgs`.
pub(crate) fn ensure_contrast_multi(fg: Color, bgs: &[Color], min_ratio: f32, prefer_darker: bool) -> Color {
    if bgs.is_empty() || bgs.iter().all(|&bg| contrast_ratio(fg, bg) >= min_ratio) {
        return fg;
    }
    if let Some(c) = search_direction(fg, bgs, min_ratio, prefer_darker) {
        return c;
    }
    if let Some(c) = search_direction(fg, bgs, min_ratio, !prefer_darker) {
        return c;
    }
    if fg.a < 1.0 {
        let opaque = fg.alpha(1.0);
        if bgs.iter().all(|&bg| contrast_ratio(opaque, bg) >= min_ratio) {
            let mut lo = fg.a.clamp(0.0, 1.0);
            let mut hi = 1.0;
            for _ in 0..16 {
                let mid = (lo + hi) * 0.5;
                let cand = fg.alpha(mid);
                if bgs.iter().all(|&bg| contrast_ratio(cand, bg) >= min_ratio) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            return fg.alpha(hi);
        }
        if let Some(c) = search_direction(opaque, bgs, min_ratio, prefer_darker) {
            return c;
        }
        if let Some(c) = search_direction(opaque, bgs, min_ratio, !prefer_darker) {
            return c;
        }
    }
    let min_contrast = |c: Color| bgs.iter().fold(f32::INFINITY, |acc, &bg| acc.min(contrast_ratio(c, bg)));
    if min_contrast(Color::BLACK) > min_contrast(Color::WHITE) { Color::BLACK } else { Color::WHITE }
}

/// Shifts `base`'s OKLCH hue toward `target`'s hue by `amount` (`[0.0, 1.0]`) along the shortest angular path.
pub(crate) fn harmonize_hue(base: Color, target: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    let [l, c, h_base, a] = to_oklch(base);
    let [_, c_target, h_target, _] = to_oklch(target);
    if c < 1e-4 || c_target < 1e-4 {
        return base;
    }
    let diff = (h_target - h_base + 540.0).rem_euclid(360.0) - 180.0;
    let h_new = (h_base + diff * amount).rem_euclid(360.0);
    let h_new = if h_new >= 360.0 { 0.0 } else { h_new };
    from_oklch(l, c, h_new, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn oklch_round_trip() {
        let samples = [
            Color::srgb(0x4290f0),
            Color::srgb(0xf5b647),
            Color::srgb(0xe8649d),
            Color::srgb(0x1e1e2e),
            Color::srgb(0xeff1f5),
            Color::BLACK,
            Color::WHITE,
        ];
        for c in samples {
            let [l, ch, h, a] = to_oklch(c);
            let back = from_oklch(l, ch, h, a);
            assert!(approx(c.r, back.r, 1e-3), "r mismatch for {c:?} vs {back:?}");
            assert!(approx(c.g, back.g, 1e-3), "g mismatch for {c:?} vs {back:?}");
            assert!(approx(c.b, back.b, 1e-3), "b mismatch for {c:?} vs {back:?}");
            assert!(approx(c.a, back.a, 1e-4));
            assert!((0.0..360.0).contains(&h), "hue out of range: {h}");
        }
    }

    #[test]
    fn srgb_transfer_round_trip() {
        for i in 0..=255 {
            let s = i as f32 / 255.0;
            let round = srgb_encode(srgb_decode(s));
            assert!(approx(s, round, 1e-5), "srgb round-trip failed at {s}: {round}");
        }
        assert!(approx(srgb_encode(0.0), 0.0, 1e-6));
        assert!(approx(srgb_encode(1.0), 1.0, 1e-6));
    }

    #[test]
    fn wcag_contrast_ratios() {
        assert!(approx(contrast_ratio(Color::BLACK, Color::WHITE), 21.0, 1e-2));
        assert!(approx(contrast_ratio(Color::WHITE, Color::BLACK), 21.0, 1e-2));
        assert!(approx(contrast_ratio(Color::srgb(0x767676), Color::WHITE), 4.54, 0.05));
        assert!(approx(contrast_ratio(Color::srgb(0x333333), Color::srgb(0x333333)), 1.0, 1e-5));
    }

    #[test]
    fn is_dark_midpoint() {
        assert!(is_dark_color(Color::BLACK));
        assert!(!is_dark_color(Color::WHITE));
        assert!(is_dark_color(Color::srgb(0x1e1e2e)));
        assert!(!is_dark_color(Color::srgb(0xeff1f5)));
    }

    #[test]
    fn ensure_contrast_reaches_target_and_falls_back() {
        let bg = Color::WHITE;
        let low = Color::srgb(0xbbbbbb);
        let fixed = ensure_contrast(low, bg, 4.5, true);
        assert!(contrast_ratio(fixed, bg) >= 4.5, "got {}", contrast_ratio(fixed, bg));

        // Preferred direction impossible (cannot lighten past white on white), falls back to darker.
        let fixed_fallback = ensure_contrast(low, bg, 4.5, false);
        assert!(contrast_ratio(fixed_fallback, bg) >= 4.5, "got {}", contrast_ratio(fixed_fallback, bg));

        // Unreachable AAA on mid-grey falls back to pure black or white.
        let mid = Color::srgb(0x767676);
        let extreme = ensure_contrast(mid, mid, 7.0, true);
        assert!(extreme == Color::BLACK || extreme == Color::WHITE);
    }

    #[test]
    fn ensure_contrast_multi_satisfies_all_surfaces() {
        let bgs = [Color::srgb(0xffffff), Color::srgb(0xf2f2f2), Color::srgb(0xe5e5e5)];
        let fg = Color::srgb(0x999999);
        let fixed = ensure_contrast_multi(fg, &bgs, 4.5, true);
        for bg in bgs {
            assert!(contrast_ratio(fixed, bg) >= 4.5, "ratio {} on {bg:?}", contrast_ratio(fixed, bg));
        }
    }

    #[test]
    fn harmonize_hue_shortest_path() {
        let a = from_oklch(0.65, 0.15, 350.0, 1.0);
        let b = from_oklch(0.65, 0.15, 10.0, 1.0);
        let h = to_oklch(harmonize_hue(a, b, 0.5))[2];
        assert!(h < 5.0 || h > 355.0, "expected hue near 0, got {h}");
        // Achromatic base is returned unchanged.
        assert_eq!(harmonize_hue(Color::srgb(0x808080), b, 0.5), Color::srgb(0x808080));
    }

    #[test]
    fn composite_over_opaque_bg() {
        let fg = Color::BLACK.alpha(0.5);
        let bg = Color::WHITE;
        let out = composite_over(fg, bg);
        assert!(approx(out.a, 1.0, 1e-6));
        assert!(approx(srgb_encode(out.r), 0.5, 1e-4));
        assert!(approx(srgb_encode(out.g), 0.5, 1e-4));
        assert!(approx(srgb_encode(out.b), 0.5, 1e-4));
    }

    #[test]
    fn oklch_hue_clamps_tiny_negative_wraparound() {
        let c = Color::from_oklab_mapped([0.5, 0.1, -1e-7, 1.0]);
        let h = to_oklch(c)[2];
        assert!((0.0..360.0).contains(&h), "expected hue in [0, 360), got {h}");
    }

    #[test]
    fn translucent_foreground_contrast_is_composited() {
        let bg = Color::srgb(0x111111);
        let fg = Color::WHITE.alpha(0.20);
        let ratio = contrast_ratio(fg, bg);
        assert!(ratio < 2.5, "expected composited contrast < 2.5, got {ratio}");

        let fixed = ensure_contrast(fg, bg, 4.5, false);
        assert!(contrast_ratio(fixed, bg) >= 4.5, "expected fixed contrast >= 4.5, got {}", contrast_ratio(fixed, bg));
    }
}
