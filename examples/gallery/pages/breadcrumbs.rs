use kumo_rune::{Breadcrumbs, Theme, icons};
use rune::El;

use super::{Demos, GERMAN};

#[derive(Default)]
pub struct State {}

fn idle(_: &mut crate::State) {}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let compact = s.window.get().0 < 640.0;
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
    let de = Theme { words: &GERMAN, ..*k };
    let translated = Breadcrumbs::new()
        .compact(compact)
        .link("Start", idle)
        .page("Projekt")
        .copies(&s.ui, "breadcrumbs-de-copy", "#")
        .build(&de, layer);
    let own_name = Breadcrumbs::new().compact(compact).link("Start", idle).page("Projekt").aria_label("Pfad").build(&de, layer);
    vec![
        ("With Icons", with_icons),
        ("Breadcrumbs", basic().build(k, layer)),
        ("Breadcrumbs", basic().build(k, layer)),
        ("Loading", loading),
        ("Root", root),
        ("With Clipboard", clipboard),
        ("German words", translated),
        ("Own name", own_name),
    ]
}
