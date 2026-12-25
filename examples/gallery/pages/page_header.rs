use kumo_rune::{Breadcrumbs, Button, PageHeader, Size, Tabs, Theme, icons};
use rune::El;

use super::Demos;

#[derive(Default)]
pub struct State {
    hero: usize,
    with_tabs: usize,
    with_actions: usize,
    complete: usize,
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.page_header
}

fn idle(_: &mut crate::State) {}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.page_header;
    let house = |label: &str| Breadcrumbs::new().icon_link(&icons::HOUSE, label, idle);
    let links = || Breadcrumbs::new().link("Home", idle);
    let hero = PageHeader::new(
        house("Workers & Pages").page("cloudflare-dev-platform"),
    )
    .tabs(
        Tabs::new(&s.ui, "page-header-hero", "Page Header", page.hero)
            .tab("Overview")
            .tab("Metrics")
            .tab("Deployments")
            .tab("Bindings")
            .tab("Observability")
            .tab("Settings")
            .on_change(|s: &mut crate::State, i| state(s).hero = i),
    )
    .action(Button::new("Edit code").icon(&icons::CODE).with(|e| e.h(32.0)).build(k))
    .action(Button::new("Visit").icon(&icons::GLOBE).primary().with(|e| e.h(32.0)).build(k))
    .build(k, layer)
    .w_full();
    let basic = PageHeader::new(links().page("Dashboard")).build(k, layer);
    let with_icons = PageHeader::new(house("Home").icon_page(&icons::GEAR, "Settings")).build(k, layer);
    let with_tabs = PageHeader::new(links().page("Settings"))
        .tabs(
            Tabs::new(&s.ui, "page-header-tabs", "Page Header", page.with_tabs)
                .tab("General")
                .tab("Security")
                .tab("Notifications")
                .on_change(|s: &mut crate::State, i| state(s).with_tabs = i),
        )
        .build(k, layer);
    let with_actions = PageHeader::new(links().link("Projects", idle).page("My Project"))
        .tabs(
            Tabs::new(&s.ui, "page-header-actions", "Page Header", page.with_actions)
                .tab("Overview")
                .tab("Settings")
                .on_change(|s: &mut crate::State, i| state(s).with_actions = i),
        )
        .action(Button::new("Deploy").primary().build(k))
        .build(k, layer);
    let products = || links().link("Products", idle).page("Page title");
    let with_title = PageHeader::new(products()).title("Page title").build(k, layer);
    let with_description = PageHeader::new(products())
        .title("Page title")
        .description(
            "Action-led, value-oriented description of what this page does. Optional second sentence with use cases or \
             prerequisites.",
        )
        .build(k, layer);
    let complete = PageHeader::new(products())
        .title("Page title")
        .description("Action-led, value-oriented description of what this page does.")
        .tabs(
            Tabs::new(&s.ui, "page-header-complete", "Page Header", page.complete)
                .tab("Overview")
                .tab("Analytics")
                .tab("Settings")
                .on_change(|s: &mut crate::State, i| state(s).complete = i),
        )
        .action(Button::new("Export").outline().size(Size::Sm).build(k))
        .action(Button::new("New Item").primary().size(Size::Sm).icon(&icons::PLUS).icon_size(16.0).build(k))
        .build(k, layer);
    vec![
        ("Hero", hero),
        ("Basic", basic),
        ("With Icons", with_icons),
        ("With Tabs", with_tabs),
        ("With Actions", with_actions),
        ("With Title", with_title),
        ("With Title and Description", with_description),
        ("Complete Example", complete),
    ]
}
