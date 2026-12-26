use kumo_rune::{Grid, GridVariant, Text, Theme, surface, type_};
use rune::{El, col, el, text};

use super::Demos;

#[derive(Default)]
pub struct State {}

// code: Variants | Asymmetric | Gaps
fn label(words: &str, k: &Theme) -> El {
    text(words).font(type_::MD.lh(19.5)).color(k.text_subtle).offset(0.0, 0.18)
}
// end

// code: Basic | Asymmetric | Mobile Divider
fn card_item(title: &str, description: &str, k: &Theme) -> El {
    let body = col()
        .w_full()
        .padding(16.0)
        .child(Text::new(title).bold().build(k))
        .child(col().mt(4.0).child(Text::new(description).secondary().build(k)));
    surface(body, k)
}
// end

// code: Variants | Gaps
fn number_item(number: &str, k: &Theme) -> El {
    surface(col().w_full().padding(16.0).items_center().child(Text::new(number).build(k)), k)
}
// end

// code: Variants | Asymmetric | Gaps
fn section(title: &str, grid: El, k: &Theme) -> El {
    col().child(label(title, k)).child(grid.mt(8.0))
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic | Variants | Asymmetric | Gaps | Mobile Divider
    let w = s.window.get().0;
    // end

    // code: Basic
    let basic = el().w_fit().child(
        Grid::new(GridVariant::TwoUp)
            .child(card_item("Item 1", "First grid item", k))
            .child(card_item("Item 2", "Second grid item", k))
            .build(w, k),
    );
    // end

    // code: Variants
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
    // end

    // code: Asymmetric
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
    // end

    // code: Gaps
    let gap_none =
        Grid::new(GridVariant::SideBySide).gap(0.0).children(["1", "2"].map(|n| number_item(n, k))).build(w, k);
    let gap_sm =
        Grid::new(GridVariant::SideBySide).gap(12.0).children(["1", "2"].map(|n| number_item(n, k))).build(w, k);
    let gap_base = Grid::new(GridVariant::SideBySide).children(["1", "2"].map(|n| number_item(n, k))).build(w, k);
    let gap_lg =
        Grid::new(GridVariant::SideBySide).gap(32.0).children(["1", "2"].map(|n| number_item(n, k))).build(w, k);
    let gaps = col()
        .gap(32.0)
        .child(section("gap=\"none\"", gap_none, k))
        .child(section("gap=\"sm\"", gap_sm, k))
        .child(section("gap=\"base\" (default, responsive)", gap_base, k))
        .child(section("gap=\"lg\"", gap_lg, k));
    // end

    // code: Mobile Divider
    let divider = el().w_fit().child(
        Grid::new(GridVariant::FourUp)
            .mobile_divider(true)
            .children(["1", "2", "3", "4"].map(|n| card_item(&format!("Item {n}"), "Has divider on mobile", k)))
            .build(w, k),
    );
    // end

    vec![
        ("Basic", basic),
        ("Variants", variants),
        ("Asymmetric", asymmetric),
        ("Gaps", gaps),
        ("Mobile Divider", divider),
    ]
}
