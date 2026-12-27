//! Chart colours, copied from Kumo's `Color.ts`.

use rune::Color;

use crate::Theme;

/// A named status or severity colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Semantic {
    Attention,
    Warning,
    Success,
    Neutral,
    Disabled,
    Skeleton,
}

/// A named sequential scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sequential {
    Blues,
}

/// A text colour role for chart labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextColor {
    Primary,
    Secondary,
}

/// Colours for map charts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapColors {
    /// The fill for regions without data, and for the land of a globe.
    pub area: Color,
    /// The bubble and globe marker fill: the first series colour.
    pub bubble: Color,
    /// Five choropleth steps, from the lowest value to the highest.
    pub scale: [Color; 5],
}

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
        k.chart.series[index % k.chart.series.len()]
    }

    /// The colour for a semantic role.
    pub fn semantic(name: Semantic, k: &Theme) -> Color {
        match name {
            Semantic::Attention => k.chart.attention,
            Semantic::Warning => k.chart.warning,
            Semantic::Success => k.chart.success,
            Semantic::Neutral => k.chart.neutral,
            Semantic::Disabled => k.chart.disabled,
            Semantic::Skeleton => k.chart.skeleton,
        }
    }

    /// Every step of a sequential scale, low to high.
    pub fn sequential(_scale: Sequential, k: &Theme) -> [Color; 5] {
        k.chart.sequential
    }

    /// A text colour for chart labels.
    pub fn text(role: TextColor, k: &Theme) -> Color {
        match role {
            TextColor::Primary => k.chart.text_primary,
            TextColor::Secondary => k.chart.text_secondary,
        }
    }

    /// The colours for map charts.
    pub fn map_colors(k: &Theme) -> MapColors {
        MapColors { area: k.chart.map_area, bubble: Self::color(0, k), scale: k.chart.map_scale }
    }
}
