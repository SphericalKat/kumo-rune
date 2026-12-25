//! Text styles and the Inter font files.

use rune::TextStyle;

/// Inter, as Kumo loads it. Pass these to [`rune::AppSpec::fonts`].
pub static FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/inter-latin-wght-normal.woff2"),
    include_bytes!("../assets/fonts/inter-latin-ext-wght-normal.woff2"),
];

/// The sans and mono families. Pass these to [`rune::AppSpec::families`].
///
/// On the web, the browser draws the mono family with its own fonts. This works only if you build Rune without the
/// feature `embedded-mono`, which is part of its defaults: otherwise the built-in IBM Plex Mono takes its place. Set
/// `default-features = false` and list the other features you need.
pub const FAMILIES: (&str, &str) = ("Inter", "Menlo, Monaco, Consolas, Liberation Mono, Courier New, ui-monospace");

const FEATURES: &str = "'cv02' 1, 'cv03' 1, 'cv04' 1, 'calt' 1";
const TABULAR: &str = "'cv02' 1, 'cv03' 1, 'cv04' 1, 'calt' 1, 'tnum' 1";

pub(crate) const fn sans(size: f32, line_height: f32) -> TextStyle {
    TextStyle::new(size, 400.0).lh(line_height).features(FEATURES)
}

/// 12 on 16.
pub const XS: TextStyle = sans(12.0, 16.0);
/// 13 on 18.57.
pub const SM: TextStyle = sans(13.0, 13.0 * 1.25 / 0.875);
/// 14 on 21, the default.
pub const BASE: TextStyle = sans(14.0, 21.0);
/// 16 on 24.
pub const MD: TextStyle = sans(16.0, 24.0);
/// 20 on 28.
pub const LG: TextStyle = sans(20.0, 28.0);
/// 24 on 32.
pub const XL: TextStyle = sans(24.0, 32.0);
/// 30 on 36.
pub const XXL: TextStyle = sans(30.0, 36.0);
/// Monospaced 13 on 18.57.
pub const MONO: TextStyle = TextStyle::new(13.0, 400.0).lh(13.0 * 1.25 / 0.875).mono();
/// Monospaced 14 on 21.
pub(crate) const MONO_LG: TextStyle = TextStyle::new(14.0, 400.0).lh(21.0).mono();

pub(crate) const fn weight(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}

pub(crate) const fn tabular(style: TextStyle) -> TextStyle {
    style.features(TABULAR)
}
