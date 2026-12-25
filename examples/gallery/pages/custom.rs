use kumo_rune::{ChartPalette, ChartTooltip, PieChart, PieSlice, PieTooltipParams, Theme};
use rune::{Color, El, Family, TextStyle, col, row, text};

use super::Demos;

#[derive(Default)]
pub struct State {}

fn arial(size: f32, weight: f32, lh: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Arial")).lh(lh)
}

fn measure(words: &str, style: TextStyle) -> f32 {
    rune::text::measure(words, &[], style, None).0
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let pie_slices = vec![
        PieSlice::new("Series A", 101.0),
        PieSlice::new("Series B", 202.0),
        PieSlice::new("Series C", 303.0),
        PieSlice::new("Series D", 404.0),
        PieSlice::new("Series E", 505.0),
    ];
    let pie = PieChart::new(&s.ui, "pie-0", pie_slices).height(400.0).animation_duration(2000.0).build(k);

    let custom_slices = vec![
        PieSlice::new("Series A", 101.0),
        PieSlice::new("Series B", 202.0),
        PieSlice::new("<img src=x onerror=alert('XSS')>", 150.0),
        PieSlice::new("Series C", 303.0),
        PieSlice::new("Series D", 404.0),
    ];
    let dark = k.dark;
    let formatter = move |params: PieTooltipParams| -> Option<ChartTooltip> {
        let (fg, _) = if dark { (Color::srgb(0xb3b4b7), Color::srgb(0x3a3e44)) } else { (Color::srgb(0x6d6e73), Color::srgb(0xffffff)) };
        let name_style = arial(14.0, 600.0, 21.0);
        let normal = arial(14.0, 400.0, 21.0);
        let bold = arial(14.0, 700.0, 21.0);
        let small = arial(12.0, 400.0, 21.0);
        let value_text = if params.value.fract() == 0.0 {
            format!("{:.0}", params.value)
        } else {
            params.value.to_string()
        };
        let percent = format!("{}% of total", params.percent.round() as i64);
        let space = measure(" ", normal);
        let value_label = "Value:";
        let value_w = measure(value_label, normal) + space + measure(&value_text, bold);
        let name_w = measure(&params.name, name_style);
        let percent_w = measure(&percent, small);
        let width = name_w.max(value_w).max(percent_w);
        let content = col()
            .padding(8.0)
            .w(width + 16.0)
            .child(text(params.name).font(name_style).color(fg).mb(4.0))
            .child(
                row()
                    .child(text(value_label).font(normal).color(fg))
                    .child(text(value_text).font(bold).color(fg).ml(space)),
            )
            .child(text(percent).font(small).color(fg).opacity(0.7).mt(4.0));
        Some(ChartTooltip::new(content, width + 16.0 + 22.0, 71.0 + 16.0 + 22.0))
    };
    let custom = PieChart::new(&s.ui, "pie-1", custom_slices)
        .height(400.0)
        .animation_duration(1000.0)
        .tooltip_formatter(formatter)
        .build(k);

    let _ = ChartPalette::color(0, k);
    vec![("Pie Chart", pie), ("Custom Tooltip Chart", custom)]
}
