use std::sync::OnceLock;

use kumo_rune::{Grid, GridVariant, Text, Theme, surface, type_};
use rune::{El, col, el, text};

use super::Demos;

#[derive(Default)]
pub struct State {}

fn width() -> f32 {
    static WIDTH: OnceLock<f32> = OnceLock::new();
    *WIDTH.get_or_init(|| {
        let args: Vec<String> = std::env::args().collect();
        args.iter()
            .position(|a| a == "--size")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.split('x').next())
            .and_then(|s| s.parse().ok())
            .unwrap_or(1088.0)
    })
}

fn label(words: &str, k: &Theme) -> El {
    text(words).font(type_::MD.lh(20.0)).color(k.text_subtle).offset(0.0, 0.18)
}

fn card_item(title: &str, description: &str, k: &Theme) -> El {
    let body = col()
        .w_full()
        .padding(16.0)
        .child(Text::new(title).medium().build(k))
        .child(col().mt(4.0).child(Text::new(description).secondary().build(k)));
    surface(body, k)
}

fn number_item(number: &str, k: &Theme) -> El {
    surface(col().w_full().padding(16.0).items_center().child(Text::new(number).build(k)), k)
}

fn section(title: &str, grid: El, k: &Theme) -> El {
    col().child(label(title, k)).child(grid.mt(8.0))
}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let w = width();
    let basic = el().w_fit().child(
        Grid::new(GridVariant::TwoUp)
            .child(card_item("Item 1", "First grid item", k))
            .child(card_item("Item 2", "Second grid item", k))
            .build(w, k),
    );
    let variants = col()
        .gap(32.0)
        .child(section(
            "variant=\"2up\"",
            Grid::new(GridVariant::TwoUp).gap(12.0).children(["1", "2"].map(|n| number_item(n, k))).build(w, k),
            k,
        ))
        .child(section(
            "variant=\"3up\"",
            Grid::new(GridVariant::ThreeUp).gap(12.0).children(["1", "2", "3"].map(|n| number_item(n, k))).build(w, k),
            k,
        ))
        .child(section(
            "variant=\"4up\"",
            Grid::new(GridVariant::FourUp)
                .gap(12.0)
                .children(["1", "2", "3", "4"].map(|n| number_item(n, k)))
                .build(w, k),
            k,
        ));
    let asymmetric = col()
        .gap(32.0)
        .child(section(
            "variant=\"2-1\" (66% / 33%)",
            Grid::new(GridVariant::TwoOne)
                .gap(12.0)
                .child(card_item("Main Content", "Two-thirds width", k))
                .child(card_item("Sidebar", "One-third width", k))
                .build(w, k),
            k,
        ))
        .child(section(
            "variant=\"1-2\" (33% / 66%)",
            Grid::new(GridVariant::OneTwo)
                .gap(12.0)
                .child(card_item("Sidebar", "One-third width", k))
                .child(card_item("Main Content", "Two-thirds width", k))
                .build(w, k),
            k,
        ));
    let pair = |gap: Option<f32>| {
        let mut grid = Grid::new(GridVariant::SideBySide);
        if let Some(gap) = gap {
            grid = grid.gap(gap);
        }
        grid.children(["1", "2"].map(|n| number_item(n, k))).build(w, k)
    };
    let gaps = col()
        .gap(32.0)
        .child(section("gap=\"none\"", pair(Some(0.0)), k))
        .child(section("gap=\"sm\"", pair(Some(12.0)), k))
        .child(section("gap=\"base\" (default, responsive)", pair(None), k))
        .child(section("gap=\"lg\"", pair(Some(32.0)), k));
    let divider = el().w_fit().child(
        Grid::new(GridVariant::FourUp)
            .mobile_divider(true)
            .children(
                ["1", "2", "3", "4"].map(|n| card_item(&format!("Item {n}"), "Has divider on mobile", k)),
            )
            .build(w, k),
    );
    vec![
        ("Basic", basic),
        ("Variants", variants),
        ("Asymmetric", asymmetric),
        ("Gaps", gaps),
        ("Mobile Divider", divider),
    ]
}
