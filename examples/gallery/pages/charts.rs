use kumo_rune::{ChartLegend, ChartPalette, Semantic, Size, Text, Theme};
use rune::{Color, El, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: LargeItem
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let warning = ChartPalette::semantic(Semantic::Warning, k);
    let default = col()
        .items_start()
        .child(Text::new("Active State").size(Size::Sm).bold().build(k))
        .child(
            row().mt(16.0).gap(16.0).children([
                ChartLegend::large("Requests", neutral, "1,234").unit("req/s").build(k).border_sides([0.0, 1.0, 0.0, 0.0], k.hairline),
                ChartLegend::large("Storage", attention, "56").unit("GB").build(k).border_sides([0.0, 1.0, 0.0, 0.0], k.hairline),
                ChartLegend::large("Warnings", warning, "128").build(k),
            ]),
        )
        .child(Text::new("Inactive State").size(Size::Sm).bold().build(k).mt(48.0))
        .child(
            row().mt(16.0).gap(16.0).children([
                ChartLegend::large("Requests", neutral, "1,234").unit("req/s").inactive(true).build(k).border_sides([0.0, 1.0, 0.0, 0.0], k.hairline),
                ChartLegend::large("Storage", attention, "56").unit("GB").inactive(true).build(k).border_sides([0.0, 1.0, 0.0, 0.0], k.hairline),
                ChartLegend::large("Warnings", warning, "128").inactive(true).build(k),
            ]),
        )
        .child(Text::new("Loading state").size(Size::Sm).bold().build(k).mt(48.0))
        .child(row().mt(16.0).gap(16.0).child(ChartLegend::large("", Color::TRANSPARENT, "").loading(true).build(k)));
    // end

    // code: SmallItem
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let warning = ChartPalette::semantic(Semantic::Warning, k);
    let compact = col()
        .items_start()
        .child(Text::new("Active State").size(Size::Sm).bold().build(k))
        .child(
            row().mt(16.0).gap(16.0).children([
                ChartLegend::small("Requests", neutral, "1,234").build(k),
                ChartLegend::small("Storage", attention, "56").build(k),
                ChartLegend::small("Warnings", warning, "128").build(k),
            ]),
        )
        .child(Text::new("Inactive State").size(Size::Sm).bold().build(k).mt(48.0))
        .child(
            row().mt(16.0).gap(16.0).children([
                ChartLegend::small("Requests", neutral, "1,234").inactive(true).build(k),
                ChartLegend::small("Storage", attention, "56").inactive(true).build(k),
                ChartLegend::small("Warnings", warning, "128").inactive(true).build(k),
            ]),
        )
        .child(Text::new("Loading state").size(Size::Sm).bold().build(k).mt(48.0))
        .child(row().mt(16.0).gap(16.0).child(ChartLegend::small("", Color::TRANSPARENT, "").loading(true).build(k)));
    // end

    vec![("LargeItem", default), ("SmallItem", compact)]
}
