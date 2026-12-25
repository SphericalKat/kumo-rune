//! Kumo's chart colours, copied from `Color.ts`.

use rune::Color;

use crate::Theme;

const LIGHT: [u32; 6] = [0x4290f0, 0xf5b647, 0xe8649d, 0x8d58ee, 0x50c3b6, 0xd37536];
const DARK: [u32; 6] = [0x4290f0, 0xeeb720, 0xe8649d, 0x8d58ee, 0x50c3b6, 0xd37536];

/// The colour of a chart series or node by position.
pub struct ChartPalette;

impl ChartPalette {
    /// The categorical colour for `index`, wrapping after six colours.
    pub fn color(index: usize, k: &Theme) -> Color {
        let colors = if k.dark { &DARK } else { &LIGHT };
        Color::srgb(colors[index % colors.len()])
    }

    /// The primary chart label colour.
    pub fn text_primary(k: &Theme) -> Color {
        if k.dark { Color::srgb(0x9ca3af) } else { Color::srgb(0x6b7280) }
    }

    /// The secondary chart label colour.
    pub fn text_secondary(k: &Theme) -> Color {
        if k.dark { Color::srgb(0x6b7280) } else { Color::srgb(0x9ca3af) }
    }

    /// A semantic chart colour.
    pub fn semantic(name: &str, k: &Theme) -> Color {
        match (name, k.dark) {
            ("Attention", _) => Color::srgb(0xfc574a),
            ("Warning", _) => Color::srgb(0xf8a054),
            ("Success", _) => Color::srgb(0x00a63e),
            ("Neutral", true) => Color::srgb(0x8ec5ff),
            ("Neutral", false) => Color::srgb(0xb9d6ff),
            ("Disabled", true) => Color::srgb(0x878787),
            ("Disabled", false) => Color::srgb(0xcbcbcb),
            ("Skeleton", true) => Color::srgb(0x5c5c5c),
            ("Skeleton", false) => Color::srgb(0xdddddd),
            _ => Color::srgb(0x666666),
        }
    }
}
