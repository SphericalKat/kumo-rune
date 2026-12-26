use kumo_rune::{Breadcrumbs, Theme, icons};
use rune::El;

use super::{Demos, GERMAN};

#[derive(Default)]
pub struct State;

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: With Icons
    let with_icons = Breadcrumbs::new()
        .compact(s.window.get().0 < 640.0)
        .icon_link(&icons::HOUSE, "Home", |_: &mut crate::State| {})
        .link("Projects", |_: &mut crate::State| {})
        .page("Current Project")
        .build(k, layer);
    // end

    // code: Loading
    let loading = Breadcrumbs::new()
        .compact(s.window.get().0 < 640.0)
        .icon_link(&icons::HOUSE, "Home", |_: &mut crate::State| {})
        .link("Docs", |_: &mut crate::State| {})
        .loading()
        .build(k, layer);
    // end

    // code: Root
    let root = Breadcrumbs::new()
        .compact(s.window.get().0 < 640.0)
        .icon_page(&icons::HOUSE, "Worker Analytics")
        .build(k, layer);
    // end

    // code: With Clipboard
    let clipboard = Breadcrumbs::new()
        .compact(s.window.get().0 < 640.0)
        .link("Home", |_: &mut crate::State| {})
        .page("Breadcrumbs")
        .copies(&s.ui, "breadcrumbs-copy", "#")
        .build(k, layer);
    // end

    // code: German words | Own name
    let de = Theme { words: &GERMAN, ..*k };
    // end

    // code: German words
    let translated = Breadcrumbs::new()
        .compact(s.window.get().0 < 640.0)
        .link("Start", |_: &mut crate::State| {})
        .page("Projekt")
        .copies(&s.ui, "breadcrumbs-de-copy", "#")
        .build(&de, layer);
    // end

    // code: Own name
    let own_name = Breadcrumbs::new()
        .compact(s.window.get().0 < 640.0)
        .link("Start", |_: &mut crate::State| {})
        .page("Projekt")
        .aria_label("Pfad")
        .build(&de, layer);
    // end

    vec![
        ("With Icons", with_icons),
        ("Breadcrumbs", basic(s, k, layer)),
        ("Breadcrumbs", basic(s, k, layer)),
        ("Loading", loading),
        ("Root", root),
        ("With Clipboard", clipboard),
        ("German words", translated),
        ("Own name", own_name),
    ]
}

// code: Breadcrumbs | Breadcrumbs #2
fn basic(s: &crate::State, k: &Theme, layer: &mut Vec<El>) -> El {
    Breadcrumbs::new()
        .compact(s.window.get().0 < 640.0)
        .link("Home", |_: &mut crate::State| {})
        .link("Docs", |_: &mut crate::State| {})
        .page("Breadcrumbs")
        .build(k, layer)
}
// end
