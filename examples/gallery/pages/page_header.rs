use kumo_rune::{Breadcrumbs, Button, PageHeader, Size, Tabs, Theme, icons};
use rune::El;

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: Hero
    hero: usize,
    // end
    // code: With Tabs
    with_tabs: usize,
    // end
    // code: With Actions
    with_actions: usize,
    // end
    // code: Complete Example
    complete: usize,
    // end
}

// code: Hero | Basic | With Icons | With Tabs | With Actions | With Title | With Title and Description | Complete Example
fn idle(_: &mut crate::State) {}
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Hero
    let hero = PageHeader::new(Breadcrumbs::new().icon_link(&icons::HOUSE, "Workers & Pages", idle).page("cloudflare-dev-platform"))
        .tabs(
            Tabs::new(&s.ui, "page-header-hero", "Page Header", s.pages.page_header.hero)
                .tab("Overview")
                .tab("Metrics")
                .tab("Deployments")
                .tab("Bindings")
                .tab("Observability")
                .tab("Settings")
                .on_change(|s: &mut crate::State, i| s.pages.page_header.hero = i),
        )
        .action(Button::new("Edit code").icon(&icons::CODE).with(|e| e.h(32.0)).build(k))
        .action(Button::new("Visit").icon(&icons::GLOBE).primary().with(|e| e.h(32.0)).build(k))
        .build(k, layer)
        .w_full();
    // end

    // code: Basic
    let basic = PageHeader::new(Breadcrumbs::new().link("Home", idle).page("Dashboard")).build(k, layer);
    // end

    // code: With Icons
    let with_icons =
        PageHeader::new(Breadcrumbs::new().icon_link(&icons::HOUSE, "Home", idle).icon_page(&icons::GEAR, "Settings")).build(k, layer);
    // end

    // code: With Tabs
    let with_tabs = PageHeader::new(Breadcrumbs::new().link("Home", idle).page("Settings"))
        .tabs(
            Tabs::new(&s.ui, "page-header-tabs", "Page Header", s.pages.page_header.with_tabs)
                .tab("General")
                .tab("Security")
                .tab("Notifications")
                .on_change(|s: &mut crate::State, i| s.pages.page_header.with_tabs = i),
        )
        .build(k, layer);
    // end

    // code: With Actions
    let with_actions = PageHeader::new(Breadcrumbs::new().link("Home", idle).link("Projects", idle).page("My Project"))
        .tabs(
            Tabs::new(&s.ui, "page-header-actions", "Page Header", s.pages.page_header.with_actions)
                .tab("Overview")
                .tab("Settings")
                .on_change(|s: &mut crate::State, i| s.pages.page_header.with_actions = i),
        )
        .action(Button::new("Deploy").primary().build(k))
        .build(k, layer);
    // end

    // code: With Title
    let with_title = PageHeader::new(Breadcrumbs::new().link("Home", idle).link("Products", idle).page("Page title"))
        .title("Page title")
        .build(k, layer);
    // end

    // code: With Title and Description
    let with_description = PageHeader::new(Breadcrumbs::new().link("Home", idle).link("Products", idle).page("Page title"))
        .title("Page title")
        .description(
            "Action-led, value-oriented description of what this page does. Optional second sentence with use cases or \
             prerequisites.",
        )
        .build(k, layer);
    // end

    // code: Complete Example
    let complete = PageHeader::new(Breadcrumbs::new().link("Home", idle).link("Products", idle).page("Page title"))
        .title("Page title")
        .description("Action-led, value-oriented description of what this page does.")
        .tabs(
            Tabs::new(&s.ui, "page-header-complete", "Page Header", s.pages.page_header.complete)
                .tab("Overview")
                .tab("Analytics")
                .tab("Settings")
                .on_change(|s: &mut crate::State, i| s.pages.page_header.complete = i),
        )
        .action(Button::new("Export").outline().size(Size::Sm).build(k))
        .action(Button::new("New Item").primary().size(Size::Sm).icon(&icons::PLUS).icon_size(16.0).build(k))
        .build(k, layer);
    // end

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
