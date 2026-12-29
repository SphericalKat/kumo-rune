//! Charts, drawn with Rune's shapes.

use rune::{Color, El, Family, TextStyle, text};

mod color;
pub mod geo;
mod globe;
pub mod legend;
pub(crate) mod maps;
pub(crate) mod motion;
pub(crate) mod pie;
mod sankey;
pub(crate) mod scene;
pub mod timeseries;

pub use color::{ChartPalette, MapColors, Semantic, Sequential, TextColor};
pub use geo::{GeoView, MapFeature, MapGeoJson, MapProjection};
pub use globe::{GlobeMap, GlobeMarker, GlobeState};
pub use legend::{ChartLegend, LegendItem};
pub use maps::{BubbleMap, ChoroplethMap, MapTooltip};
pub use pie::{PieChart, PieSlice, PieTooltipParams};
pub use sankey::{
    ChartTooltip, LinkColor, NodeLabelLayout, SankeyChart, SankeyLink, SankeyNode, SankeyTooltipParams, TooltipValue,
};
pub use timeseries::{
    ChartKind, FollowCursor, MarkerLineStyle, TimeseriesChart, TimeseriesData, TimeseriesMarker, TimeseriesThreshold,
    TooltipMode,
};

/// The Arial font ECharts draws canvas text with.
pub(crate) fn arial(size: f32, weight: f32, line_height: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Arial")).lh(line_height)
}

pub(crate) fn arial_shift(style: TextStyle) -> f32 {
    let (up, down) = (0.9052734, 0.2119141);
    let (up, down, line) = (up * style.size, down * style.size, style.line_px());
    let browser = up.round() + ((line - up.round() - down.round()) / 2.0).floor();
    browser - ((line - up - down) / 2.0 + up)
}

pub(crate) fn arial_text(words: impl Into<String>, style: TextStyle, color: Color) -> El {
    text(words.into()).font(style).color(color).offset(0.0, arial_shift(style))
}

/// The width of one line of text.
pub(crate) fn measure_text(words: &str, style: TextStyle) -> f32 {
    rune::text::measure(words, &[], style, None).0
}

/// Formats a number with commas, as `Number.toLocaleString` does.
pub fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let rounded = (value * 1000.0).round() / 1000.0;
    let negative = rounded < 0.0;
    let abs = rounded.abs();
    let mut whole = abs.trunc() as u64;
    let mut frac = ((abs - abs.trunc()) * 1000.0).round() as u32;
    if frac >= 1000 {
        whole += 1;
        frac -= 1000;
    }
    let mut buf = [0u8; 27];
    let mut pos = buf.len();
    let mut digits = 0usize;
    let mut n = whole;
    loop {
        if digits > 0 && digits.is_multiple_of(3) {
            pos -= 1;
            buf[pos] = b',';
        }
        pos -= 1;
        buf[pos] = b'0' + (n % 10) as u8;
        n /= 10;
        digits += 1;
        if n == 0 {
            break;
        }
    }
    let int_part = std::str::from_utf8(&buf[pos..]).unwrap_or("");
    let sign = if negative && (whole != 0 || frac != 0) { "-" } else { "" };
    let mut out = String::with_capacity(sign.len() + int_part.len() + if frac != 0 { 4 } else { 0 });
    out.push_str(sign);
    out.push_str(int_part);
    if frac != 0 {
        let fbuf = [b'.', b'0' + (frac / 100) as u8, b'0' + ((frac / 10) % 10) as u8, b'0' + (frac % 10) as u8];
        let mut len = 4;
        while len > 1 && fbuf[len - 1] == b'0' {
            len -= 1;
        }
        if let Ok(frac_str) = std::str::from_utf8(&fbuf[..len]) {
            out.push_str(frac_str);
        }
    }
    out
}
