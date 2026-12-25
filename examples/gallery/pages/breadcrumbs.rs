use kumo_rune::{Breadcrumbs, Theme, icons};
use rune::El;

use super::{Demos, width};

#[derive(Default)]
pub struct State {}

fn idle(_: &mut crate::State) {}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let compact = width() < 640.0;
    let with_icons = Breadcrumbs::new()
        .compact(compact)
        .icon_link(&icons::HOUSE, "Home", idle)
        .link("Projects", idle)
        .page("Current Project")
        .build(k, layer);
    let basic = || Breadcrumbs::new().compact(compact).link("Home", idle).link("Docs", idle).page("Breadcrumbs");
    let loading = Breadcrumbs::new()
        .compact(compact)
        .icon_link(&icons::HOUSE, "Home", idle)
        .link("Docs", idle)
        .loading()
        .build(k, layer);
    let root = Breadcrumbs::new().compact(compact).icon_page(&icons::HOUSE, "Worker Analytics").build(k, layer);
    let clipboard = Breadcrumbs::new()
        .compact(compact)
        .link("Home", idle)
        .page("Breadcrumbs")
        .copies(&s.ui, "breadcrumbs-copy", "#")
        .build(k, layer);
    vec![
        ("With Icons", with_icons),
        ("Breadcrumbs", basic().build(k, layer)),
        ("Breadcrumbs", basic().build(k, layer)),
        ("Loading", loading),
        ("Root", root),
        ("With Clipboard", clipboard),
    ]
}
