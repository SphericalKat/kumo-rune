//! Chart colours, copied from Kumo's `Color.ts`.

use rune::Color;

use crate::Theme;

/// A named status or severity colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Semantic {
    /// Chooses the attention option.
    Attention,
    /// Chooses the warning option.
    Warning,
    /// Chooses the success option.
    Success,
    /// Chooses the neutral option.
    Neutral,
    /// Chooses the disabled option.
    Disabled,
    /// Chooses the skeleton option.
    Skeleton,
}

/// A named sequential scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sequential {
    /// Chooses the blues option.
    Blues,
}

/// A text colour role for chart labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextColor {
    /// Chooses the primary option.
    Primary,
    /// Chooses the secondary option.
    Secondary,
}

/// Colours for map charts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapColors {
    /// The colour for area.
    pub area: Color,
    /// The colour for bubble.
    pub bubble: Color,
    /// The scale entries in order.
    pub scale: [Color; 5],
}

const LIGHT: [u32; 6] = [0x4290F0, 0xF5B647, 0xE8649D, 0x8D58EE, 0x50C3B6, 0xD37536];
const DARK: [u32; 6] = [0x4290F0, 0xEEB720, 0xE8649D, 0x8D58EE, 0x50C3B6, 0xD37536];
const SEQUENTIAL_LIGHT: [u32; 5] = [0xE1EAF4, 0x8EBCF6, 0x4290F0, 0x0E58B4, 0x03254F];
const SEQUENTIAL_DARK: [u32; 5] = [0x03254F, 0x0E58B4, 0x4290F0, 0xA6BFDD, 0xE1EAF4];
const MAP_SCALE_LIGHT: [u32; 5] = [0xC8DEFB, 0x8FBDF6, 0x4290F0, 0x1E60BE, 0x0A3A7A];
const MAP_SCALE_DARK: [u32; 5] = [0x26456C, 0x2C68BE, 0x4290F0, 0x79AEF4, 0xBBD6FA];

/// Kumo's chart palette: series colours, semantic colours and scales.
///
/// The palette is fixed for a theme; the app can ask for colours each frame and keeps nothing between them.
///
/// ```
/// # use kumo_rune::{ChartPalette, Semantic, Sequential, Theme};
/// let k = Theme::light();
/// let series = ChartPalette::color(0, k);
/// let errors = ChartPalette::semantic(Semantic::Attention, k);
/// let steps = ChartPalette::sequential(Sequential::Blues, k);
/// # let _ = (series, errors, steps);
/// ```
pub struct ChartPalette;

impl ChartPalette {
    /// The categorical colour for a series, wrapping after six colours.
    pub fn color(index: usize, k: &Theme) -> Color {
        let table = if k.dark { DARK } else { LIGHT };
        Color::srgb(table[index % table.len()])
    }

    /// The colour for a semantic role.
    pub fn semantic(name: Semantic, k: &Theme) -> Color {
        let hex = match (name, k.dark) {
            (Semantic::Attention, _) => 0xFC574A,
            (Semantic::Warning, _) => 0xF8A054,
            (Semantic::Success, _) => 0x00A63E,
            (Semantic::Neutral, false) => 0xB9D6FF,
            (Semantic::Neutral, true) => 0x8EC5FF,
            (Semantic::Disabled, false) => 0xCBCBCB,
            (Semantic::Disabled, true) => 0x878787,
            (Semantic::Skeleton, false) => 0xDDDDDD,
            (Semantic::Skeleton, true) => 0x5C5C5C,
        };
        Color::srgb(hex)
    }

    /// Every step of a sequential scale, low to high.
    pub fn sequential(_scale: Sequential, k: &Theme) -> [Color; 5] {
        let table = if k.dark { SEQUENTIAL_DARK } else { SEQUENTIAL_LIGHT };
        table.map(Color::srgb)
    }

    /// A text colour for chart labels.
    pub fn text(role: TextColor, k: &Theme) -> Color {
        let hex = match (role, k.dark) {
            (TextColor::Primary, false) => 0x6B7280,
            (TextColor::Secondary, false) => 0x9CA3AF,
            (TextColor::Primary, true) => 0x9CA3AF,
            (TextColor::Secondary, true) => 0x6B7280,
        };
        Color::srgb(hex)
    }

    /// The colours for map charts.
    pub fn map_colors(k: &Theme) -> MapColors {
        MapColors {
            area: Color::srgb(if k.dark { 0x2B2C31 } else { 0xE5E7EB }),
            bubble: Self::color(0, k),
            scale: (if k.dark { MAP_SCALE_DARK } else { MAP_SCALE_LIGHT }).map(Color::srgb),
        }
    }
}
