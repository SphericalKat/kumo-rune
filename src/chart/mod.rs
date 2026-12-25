//! Charts, drawn with Rune's shapes.

mod color;
pub mod geo;
mod globe;
pub mod legend;
mod maps;
pub(crate) mod motion;
mod pie;
mod sankey;
pub mod timeseries;

pub use color::{ChartPalette, MapColors, Semantic, Sequential, TextColor};
pub use geo::{GeoView, MapFeature, MapGeoJson, MapProjection};
pub use globe::{GlobeMap, GlobeMarker, GlobeState};
pub use legend::{ChartLegend, LegendItem};
pub use maps::{BubbleMap, ChoroplethMap, MapTooltip};
pub use pie::{PieChart, PieSlice, PieTooltipParams};
pub use sankey::{
    ChartTooltip, LinkColor, NodeLabelLayout, SankeyChart, SankeyLink, SankeyNode, SankeyTooltipParams, TooltipValue,
    format_number,
};
pub use timeseries::{
    ChartKind, FollowCursor, MarkerLineStyle, TimeseriesChart, TimeseriesData, TimeseriesMarker, TimeseriesThreshold,
    TooltipMode,
};
