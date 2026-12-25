use kumo_rune::{Badge, BadgeVariant, StatusDot, Theme, icons, say, type_};
use rune::{El, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, _: f32, _: f32, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let badge = |label: &str, variant| Badge::new(label, variant).build(k);
    let semantic = || {
        row()
            .flex_wrap()
            .items_center()
            .gap(8.0)
            .children([
                badge("Primary", BadgeVariant::Primary),
                badge("Secondary", BadgeVariant::Secondary),
                badge("Error", BadgeVariant::Error),
                badge("Success", BadgeVariant::Success),
                badge("Warning", BadgeVariant::Warning),
                badge("Info", BadgeVariant::Info),
                badge("Outline", BadgeVariant::Outline),
                badge("Beta", BadgeVariant::Beta),
            ])
    };
    let color = row()
        .flex_wrap()
        .items_center()
        .gap(8.0)
        .children([
            badge("Neutral", BadgeVariant::Neutral),
            badge("Red", BadgeVariant::Red),
            badge("Green", BadgeVariant::Green),
            badge("Orange", BadgeVariant::Orange),
            badge("Teal", BadgeVariant::Teal),
            badge("Blue", BadgeVariant::Blue),
            badge("Purple", BadgeVariant::Purple),
        ]);
    let dot = row()
        .flex_wrap()
        .items_center()
        .gap(8.0)
        .children([
            Badge::dot("Healthy", StatusDot::Success).build(k),
            Badge::dot("Warning", StatusDot::Warning).build(k),
            Badge::dot("Error", StatusDot::Error).build(k),
            Badge::dot("Neutral", StatusDot::Neutral).build(k),
        ]);
    let sentence = row()
        .items_center()
        .gap(8.0)
        .child(say("Workers", type_::MD.lh(20.0), k.text_default))
        .child(Badge::new("New", BadgeVariant::Secondary).build(k));
    let icon = Badge::new("Verified", BadgeVariant::Success).icon(&icons::CHECK_CIRCLE).build(k);
    let link = kumo_rune::Link::new("View changelog", "/changelog")
        .variant(kumo_rune::LinkVariant::Plain)
        .font(type_::MD)
        .content(Badge::new("View changelog", BadgeVariant::Outline).build(k))
        .pill()
        .key("badge-link")
        .build(k);
    vec![
        ("Semantic Variants", semantic()),
        ("Semantic Variants", semantic()),
        ("Color Variants", color),
        ("Dot", dot),
        ("In Sentence", sentence),
        ("Icon", icon),
        ("Link", link),
    ]
}
