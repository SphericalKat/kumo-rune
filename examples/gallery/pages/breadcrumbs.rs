use kumo_rune::{Breadcrumbs, Theme, icons};
use rune::El;

use super::{Demos, width};

#[derive(Default)]
pub struct State {}

fn idle(_: &mut crate::State) {}

pub fn demos(s: &crate::State, _: f32, _: f32, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let compact = width() < 640.0;
    let with_icons = Breadcrumbs::new()
        .compact(compact)
        .icon_link(&icons::HOUSE, "Home", idle)
        .link("Projects", idle)
        .page("Current Project")
        .build_with_layer(k, layer);
    let basic = || {
        Breadcrumbs::new()
            .compact(compact)
            .link("Home", idle)
            .link("Docs", idle)
            .page("Breadcrumbs")
            .build(k)
    };
    let loading = Breadcrumbs::new()
        .compact(compact)
        .icon_link(&icons::HOUSE, "Home", idle)
        .link("Docs", idle)
        .loading()
        .build_with_layer(k, layer);
    let root = Breadcrumbs::new().compact(compact).icon_page(&icons::HOUSE, "Worker Analytics").build_with_layer(k, layer);
    let clipboard = Breadcrumbs::new()
        .compact(compact)
        .link("Home", idle)
        .page("Breadcrumbs")
        .copies(&s.ui, "breadcrumbs-copy", "#")
        .build_with_layer(k, layer);
    vec![
        ("With Icons", with_icons),
        ("Breadcrumbs", basic()),
        ("Breadcrumbs", basic()),
        ("Loading", loading),
        ("Root", root),
        ("With Clipboard", clipboard),
    ]
}
