use kumo_rune::{Button, Theme, Tooltip, icons};
use rune::{El, Side, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

const LONG: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco.";

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let mut icon = |group: &str, key: &str, text: &str, icon: &'static rune::Icon, label: &str| {
        Tooltip::new(&s.ui, key, text).group(group).build(Button::icon_only(icon, label).build(k), k, layer)
    };
    let hero = icon("tip-hero", "tip-hero", "Add new item", &icons::PLUS, "Add new item");
    let basic = icon("tip-basic", "tip-basic", "Add", &icons::PLUS, "Add");
    let multiple = row()
        .gap(8.0)
        .child(icon("tip-multi", "tip-multi-add", "Add", &icons::PLUS, "Add"))
        .child(icon("tip-multi", "tip-multi-lang", "Change language", &icons::TRANSLATE, "Change language"));
    let mut edge = |key: &str, label: &str| {
        Tooltip::new(&s.ui, key, LONG)
            .group("tip-overflow")
            .side(Side::Bottom)
            .build(Button::new(label).build(k), k, layer)
    };
    let overflow = row()
        .w_full()
        .justify_between()
        .child(edge("tip-overflow-left", "Near left edge"))
        .child(edge("tip-overflow-center", "Centered"))
        .child(edge("tip-overflow-right", "Near right edge"));
    let delay = row()
        .gap(16.0)
        .child(
            Tooltip::new(&s.ui, "tip-delay-1s", "Opens after 1 second")
                .group("tip-delay")
                .delay(1.0)
                .build(Button::new("1s open delay").build(k), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-delay-close", "Stays open 500ms after leaving")
                .group("tip-delay")
                .close_delay(0.5)
                .build(Button::new("500ms close delay").build(k), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-delay-instant", "Instant open, stays 1s")
                .group("tip-delay")
                .delay(0.0)
                .close_delay(1.0)
                .build(Button::new("Instant + 1s close").build(k), k, layer),
        );
    vec![
        ("Default", hero),
        ("Basic", basic),
        ("Multiple Items", multiple),
        ("Long Content", overflow),
        ("Delay Control", delay),
    ]
}
