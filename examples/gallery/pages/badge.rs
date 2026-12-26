use kumo_rune::{Badge, BadgeVariant, StatusDot, Theme, icons, say, type_};
use rune::{El, row};

use super::Demos;

#[derive(Default)]
pub struct State;

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Color Variants
    let color = row().flex_wrap().items_center().gap(8.0).children([
        Badge::new("Neutral", BadgeVariant::Neutral).build(k),
        Badge::new("Red", BadgeVariant::Red).build(k),
        Badge::new("Green", BadgeVariant::Green).build(k),
        Badge::new("Orange", BadgeVariant::Orange).build(k),
        Badge::new("Teal", BadgeVariant::Teal).build(k),
        Badge::new("Blue", BadgeVariant::Blue).build(k),
        Badge::new("Purple", BadgeVariant::Purple).build(k),
    ]);
    // end

    // code: Dot
    let dot = row().flex_wrap().items_center().gap(8.0).children([
        Badge::dot("Healthy", StatusDot::Success).build(k),
        Badge::dot("Warning", StatusDot::Warning).build(k),
        Badge::dot("Error", StatusDot::Error).build(k),
        Badge::dot("Neutral", StatusDot::Neutral).build(k),
    ]);
    // end

    // code: In Sentence
    let sentence = row()
        .items_center()
        .gap(8.0)
        .child(say("Workers", type_::MD.lh(20.0), k.text_default))
        .child(Badge::new("New", BadgeVariant::Secondary).build(k));
    // end

    // code: Icon
    let icon = Badge::new("Verified", BadgeVariant::Success).icon(&icons::CHECK_CIRCLE).build(k);
    // end

    // code: Link
    let link = kumo_rune::Link::new("View changelog", "/changelog")
        .variant(kumo_rune::LinkVariant::Plain)
        .font(type_::MD)
        .content(Badge::new("View changelog", BadgeVariant::Outline).build(k))
        .pill()
        .key("badge-link")
        .build(k);
    // end

    vec![
        ("Semantic Variants", semantic_variants(k)),
        ("Semantic Variants", semantic_variants(k)),
        ("Color Variants", color),
        ("Dot", dot),
        ("In Sentence", sentence),
        ("Icon", icon),
        ("Link", link),
    ]
}

// code: Semantic Variants | Semantic Variants #2
fn semantic_variants(k: &Theme) -> El {
    row().flex_wrap().items_center().gap(8.0).children([
        Badge::new("Primary", BadgeVariant::Primary).build(k),
        Badge::new("Secondary", BadgeVariant::Secondary).build(k),
        Badge::new("Error", BadgeVariant::Error).build(k),
        Badge::new("Success", BadgeVariant::Success).build(k),
        Badge::new("Warning", BadgeVariant::Warning).build(k),
        Badge::new("Info", BadgeVariant::Info).build(k),
        Badge::new("Outline", BadgeVariant::Outline).build(k),
        Badge::new("Beta", BadgeVariant::Beta).build(k),
    ])
}
// end
