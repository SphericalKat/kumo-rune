use kumo_rune::{ChartPalette, PieChart, PieSlice, Theme};
use rune::El;

use super::Demos;

#[derive(Default)]
pub struct State {}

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
    let custom = PieChart::new(&s.ui, "pie-1", custom_slices).height(400.0).animation_duration(1000.0).build(k);

    let _ = ChartPalette::color(0, k);
    vec![("Pie Chart", pie), ("Custom Tooltip Chart", custom)]
}
