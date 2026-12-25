use kumo_rune::{ChartLegend, ChartPalette, Semantic, Size, Text, Theme};
use rune::{Color, El, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

fn heading(text: &str, k: &Theme) -> El {
    Text::new(text).size(Size::Sm).medium().build(k)
}

fn large_items(k: &Theme, inactive: bool) -> Vec<El> {
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let warning = ChartPalette::semantic(Semantic::Warning, k);
    let items = [
        ChartLegend::large("Requests", neutral, "1,234").unit("req/s"),
        ChartLegend::large("Storage", attention, "56").unit("GB"),
        ChartLegend::large("Warnings", warning, "128"),
    ];
    items
        .into_iter()
        .enumerate()
        .map(|(i, item)| {
            let mut built = item.inactive(inactive).build(k);
            if i < 2 {
                built = built.border_sides([0.0, 1.0, 0.0, 0.0], k.hairline);
            }
            built
        })
        .collect()
}

fn small_items(k: &Theme, inactive: bool) -> Vec<El> {
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let warning = ChartPalette::semantic(Semantic::Warning, k);
    [
        ChartLegend::small("Requests", neutral, "1,234"),
        ChartLegend::small("Storage", attention, "56"),
        ChartLegend::small("Warnings", warning, "128"),
    ]
    .into_iter()
    .map(|item| item.inactive(inactive).build(k))
    .collect()
}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let default = col()
        .w_full()
        .items_start()
        .child(heading("Active State", k))
        .child(row().mt(16.0).gap(16.0).children(large_items(k, false)))
        .child(heading("Inactive State", k).mt(48.0))
        .child(row().mt(16.0).gap(16.0).children(large_items(k, true)))
        .child(heading("Loading state", k).mt(48.0))
        .child(
            row()
                .mt(16.0)
                .gap(16.0)
                .child(ChartLegend::large("", Color::TRANSPARENT, "").loading(true).build(k)),
        );

    let compact = col()
        .w_full()
        .items_start()
        .child(heading("Active State", k))
        .child(row().mt(16.0).gap(16.0).children(small_items(k, false)))
        .child(heading("Inactive State", k).mt(48.0))
        .child(row().mt(16.0).gap(16.0).children(small_items(k, true)))
        .child(heading("Loading state", k).mt(48.0))
        .child(
            row()
                .mt(16.0)
                .gap(16.0)
                .child(ChartLegend::small("", Color::TRANSPARENT, "").loading(true).build(k)),
        );

    vec![
        ("LargeItem", col().w_full().items_start().child(default)),
        ("SmallItem", col().w_full().items_start().child(compact)),
    ]
}
