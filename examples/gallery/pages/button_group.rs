use kumo_rune::{Button, ButtonGroup, ButtonVariant, Dropdown, DropdownItem, Size, Theme, icons};
use rune::{El, row};

use super::Demos;

pub struct State {
    open: [bool; 12],
}

impl Default for State {
    fn default() -> State {
        State { open: [false; 12] }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.button_group
}

fn split(label: &str, key: &str, variant: ButtonVariant, size: Size, disabled: bool, caret_disabled: bool, items: &[&str], s: &crate::State, k: &'static Theme, layer: &mut Vec<El>, index: usize) -> El {
    let deploy = Button::new(label).variant(variant).size(size).disabled(disabled);
    let caret = Button::icon_only(&icons::CARET_DOWN, "More deploy options").variant(variant).size(size).disabled(caret_disabled);
    let open = state_from(s).open[index];
    let mut m = Dropdown::new(format!("bg-menu-{index}"), "Deploy options", open)
        .on_open_change(move |s: &mut crate::State, open| state(s).open[index] = open);
    for item in items {
        m = m.item(DropdownItem::new(*item));
    }
    ButtonGroup::new(label)
        .track(&s.ui, key)
        .child(deploy)
        .dropdown(m, caret)
        .build_with(k, layer)
}

fn state_from(s: &crate::State) -> &State {
    &s.pages.button_group
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let split_basic = split(
        "Deploy",
        "bg-basic",
        ButtonVariant::Primary,
        Size::Base,
        false,
        false,
        &["Deploy to staging", "Deploy and tail logs", "Schedule deploy…"],
        s,
        k,
        layer,
        0,
    );
    let split_primary = split(
        "Deploy",
        "bg-split",
        ButtonVariant::Primary,
        Size::Base,
        false,
        false,
        &["Deploy to staging", "Deploy and tail logs", "Schedule deploy…"],
        s,
        k,
        layer,
        1,
    );
    let split_secondary = split(
        "Save",
        "bg-save",
        ButtonVariant::Secondary,
        Size::Base,
        false,
        false,
        &["Save as draft", "Save and publish", "Save a copy…"],
        s,
        k,
        layer,
        2,
    );
    let sizes = row().items_center().gap(16.0).children([Size::Sm, Size::Base, Size::Lg].into_iter().enumerate().map(
        |(n, size)| {
            split(
                "Deploy",
                &format!("bg-size-{n}"),
                ButtonVariant::Primary,
                size,
                false,
                false,
                &["Deploy to staging", "Schedule deploy…"],
                s,
                k,
                layer,
                3 + n,
            )
        },
    ));
    let mut disabled_groups = Vec::new();
    for (n, variant) in [ButtonVariant::Primary, ButtonVariant::Secondary, ButtonVariant::Destructive].into_iter().enumerate() {
        disabled_groups.push(split(
            "Deploy",
            &format!("bg-disabled-{n}"),
            variant,
            Size::Base,
            true,
            true,
            &["Deploy to staging"],
            s,
            k,
            layer,
            6 + n,
        ));
    }
    disabled_groups.push(split(
        "Deploy",
        "bg-disabled-mixed",
        ButtonVariant::Primary,
        Size::Base,
        false,
        true,
        &["Deploy to staging"],
        s,
        k,
        layer,
        9,
    ));
    let disabled = row().items_center().gap(16.0).children(disabled_groups);
    vec![
        ("Basic", split_basic),
        ("Split", split_primary),
        ("Secondary", split_secondary),
        ("Sizes", sizes),
        ("Disabled", disabled),
    ]
}
