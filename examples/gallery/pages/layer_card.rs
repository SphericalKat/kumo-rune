use kumo_rune::{Badge, BadgeVariant, Button, Input, LayerCard, Size, Tabs, Text, Theme, icons, say, type_};
use rune::{Align, El, GridTrack, TextEdit, TextStyle, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: Filter Toolbar with Small Tabs
    filter: usize,
    search: TextEdit,
    // end
}

const ORIGINS: [(&str, u32, u32, &str); 3] = [
    ("challenges.cloudflare.com", 1, 0, "95.4ms"),
    ("Unknown", 19, 7, "463.7ms"),
    ("api.example.com", 42, 3, "128.1ms"),
];

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Default
    let hero = LayerCard::with_header(
        row()
            .w_full()
            .items_center()
            .justify_between()
            .child(say("Next Steps", TextStyle { weight: 500.0, ..type_::BASE }, k.text_subtle).wrap())
            .child(
                Button::icon_only(&icons::ARROW_RIGHT, "Go to next steps")
                    .ghost()
                    .size(Size::Sm)
                    .icon_size(16.0)
                    .build(k),
            ),
        say("Get started with Kumo", type_::BASE, k.text_default).wrap(),
    )
    .build(k);
    // end

    // code: Basic Card
    let basic = LayerCard::new(
        "Getting Started",
        Text::new("Quick start guide for new users").size(Size::Sm).secondary().build(k).wrap(),
        k,
    )
    .width(250.0)
    .build(k);
    // end

    // code: Surface-style Card
    let surface = LayerCard::surface(
        col()
            .padding(16.0)
            .child(Text::new("Quick start guide for new users").size(Size::Sm).secondary().build(k).wrap()),
        k,
    )
    .w(250.0);
    // end

    // code: Multiple Cards
    let multiple = row().gap(16.0).children([
        LayerCard::new("Components", Text::new("Browse all components").size(Size::Sm).build(k).wrap(), k)
            .width(200.0)
            .build(k),
        LayerCard::new("Examples", Text::new("View code examples").size(Size::Sm).build(k).wrap(), k)
            .width(200.0)
            .build(k),
    ]);
    // end

    // code: Filter Toolbar with Small Tabs
    let filter = s.pages.layer_card.filter;
    let search = s.pages.layer_card.search.text.to_lowercase();
    let rows: Vec<_> = ORIGINS
        .into_iter()
        .filter(|(origin, s2xx, s4xx, _)| {
            if filter == 1 && *s2xx == 0 {
                return false;
            }
            if filter == 3 && *s4xx == 0 {
                return false;
            }
            search.is_empty() || origin.to_lowercase().contains(&search)
        })
        .collect();
    let tracks = [GridTrack::fr(1.0), GridTrack::auto(), GridTrack::auto()];
    let header = el()
        .grid_columns(&tracks)
        .gaps(0.0, 16.0)
        .px(4.0)
        .pb(8.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.fill)
        .border_layout()
        .child(Text::new("Origin").size(Size::Xs).bold().secondary().build(k))
        .child(Text::new("Requests").size(Size::Xs).bold().secondary().build(k).w(112.0).align(Align::End))
        .child(Text::new("Duration").size(Size::Xs).bold().secondary().build(k).w(80.0).align(Align::End));
    let count = rows.len();
    let table_rows = rows.into_iter().enumerate().map(|(i, (origin, s2xx, s4xx, duration))| {
        let badges = row()
            .w(112.0)
            .items_center()
            .justify_end()
            .gap(6.0)
            .children((s2xx > 0).then(|| Badge::new(format!("2xx {s2xx}"), BadgeVariant::Success).build(k)))
            .children((s4xx > 0).then(|| Badge::new(format!("4xx {s4xx}"), BadgeVariant::Error).build(k)));
        let line = el()
            .grid_columns(&tracks)
            .gaps(0.0, 16.0)
            .items_center()
            .px(4.0)
            .py(10.0)
            .child(Text::new(origin).size(Size::Sm).bold().build(k).truncate().shrink())
            .child(badges)
            .child(Text::new(duration).size(Size::Sm).secondary().build(k).w(80.0).align(Align::End));
        if i + 1 < count { line.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout() } else { line }
    });
    let table = col().mx(-4.0).child(header).children(table_rows);
    let footer = el()
        .mx(-4.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.fill)
        .border_layout()
        .pt(8.0)
        .child(Text::new(format!("Showing {} of {}", count, ORIGINS.len())).size(Size::Xs).secondary().build(k));
    let toolbar = row()
        .w_full()
        .items_center()
        .gap(12.0)
        .mb(8.0)
        .child(
            el().grow(1.0).shrink().min_w(0.0).child(
                Input::new(&s.pages.layer_card.search)
                    .size(Size::Sm)
                    .placeholder("Filter origins\u{2026}")
                    .label("Filter origins")
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_card.search)
                    .build(k)
                    .w_full(),
            ),
        )
        .child(
            Tabs::new(&s.ui, "layer-card-filter", "Filter origins status", filter)
                .tab("All")
                .tab("2xx")
                .tab("3xx")
                .tab("4xx")
                .tab("5xx")
                .size(Size::Sm)
                .on_change(|s: &mut crate::State, i| s.pages.layer_card.filter = i)
                .build(k),
        );
    let body = col().w_full().gap(8.0).child(toolbar).child(table).child(footer);
    let filter_card = LayerCard::new("Subrequests", body, k).max_width(540.0).build(k);
    // end

    // code: Test IDs
    let test_id = LayerCard::new(
        "Getting Started",
        Text::new("Quick start guide for new users").size(Size::Sm).secondary().build(k).wrap(),
        k,
    )
    .width(250.0)
    .build(k);
    // end

    vec![
        ("Default", hero),
        ("Basic Card", basic),
        ("Surface-style Card", surface),
        ("Multiple Cards", multiple),
        ("Filter Toolbar with Small Tabs", filter_card),
        ("Test IDs", test_id),
    ]
}
