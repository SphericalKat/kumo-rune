use kumo_rune::{Button, ButtonGroup, ButtonVariant, Dropdown, DropdownItem, Size, Theme, icons};
use rune::{El, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    open: [bool; 12],
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.button_group
}

struct Split<'a> {
    label: &'a str,
    key: &'a str,
    variant: ButtonVariant,
    size: Size,
    disabled: bool,
    caret_disabled: bool,
    items: &'a [&'a str],
    index: usize,
}

impl Split<'_> {
    fn build(self, s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
        let deploy = Button::new(self.label).variant(self.variant).size(self.size).disabled(self.disabled);
        let caret = Button::icon_only(&icons::CARET_DOWN, "More deploy options")
            .variant(self.variant)
            .size(self.size)
            .disabled(self.caret_disabled);
        let open = state_from(s).open[self.index];
        let index = self.index;
        let mut menu = Dropdown::new(&s.ui, format!("bg-menu-{index}"), "Deploy options", open)
            .on_open_change(move |s: &mut crate::State, open| state(s).open[index] = open);
        for item in self.items {
            menu = menu.item(DropdownItem::new(*item));
        }
        ButtonGroup::new(self.label)
            .track(&s.ui, self.key)
            .child(deploy)
            .dropdown(menu, caret)
            .build_with(k, layer)
    }
}

fn state_from(s: &crate::State) -> &State {
    &s.pages.button_group
}

pub fn demos(s: &crate::State, _: f32, _: f32, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let deploy_items = &["Deploy to staging", "Deploy and tail logs", "Schedule deploy…"];
    let split_basic = Split {
        label: "Deploy",
        key: "bg-basic",
        variant: ButtonVariant::Primary,
        size: Size::Base,
        disabled: false,
        caret_disabled: false,
        items: deploy_items,
        index: 0,
    }
    .build(s, k, layer);
    let split_primary = Split {
        label: "Deploy",
        key: "bg-split",
        variant: ButtonVariant::Primary,
        size: Size::Base,
        disabled: false,
        caret_disabled: false,
        items: deploy_items,
        index: 1,
    }
    .build(s, k, layer);
    let split_secondary = Split {
        label: "Save",
        key: "bg-save",
        variant: ButtonVariant::Secondary,
        size: Size::Base,
        disabled: false,
        caret_disabled: false,
        items: &["Save as draft", "Save and publish", "Save a copy…"],
        index: 2,
    }
    .build(s, k, layer);
    let sizes = row().items_center().gap(16.0).children([Size::Sm, Size::Base, Size::Lg].into_iter().enumerate().map(
        |(n, size)| {
            Split {
                label: "Deploy",
                key: &format!("bg-size-{n}"),
                variant: ButtonVariant::Primary,
                size,
                disabled: false,
                caret_disabled: false,
                items: &["Deploy to staging", "Schedule deploy…"],
                index: 3 + n,
            }
            .build(s, k, layer)
        },
    ));
    let mut disabled_groups = Vec::new();
    for (n, variant) in [ButtonVariant::Primary, ButtonVariant::Secondary, ButtonVariant::Destructive]
        .into_iter()
        .enumerate()
    {
        disabled_groups.push(
            Split {
                label: "Deploy",
                key: &format!("bg-disabled-{n}"),
                variant,
                size: Size::Base,
                disabled: true,
                caret_disabled: true,
                items: &["Deploy to staging"],
                index: 6 + n,
            }
            .build(s, k, layer),
        );
    }
    disabled_groups.push(
        Split {
            label: "Deploy",
            key: "bg-disabled-mixed",
            variant: ButtonVariant::Primary,
            size: Size::Base,
            disabled: false,
            caret_disabled: true,
            items: &["Deploy to staging"],
            index: 9,
        }
        .build(s, k, layer),
    );
    let disabled = row().items_center().gap(16.0).children(disabled_groups);
    vec![
        ("Basic", split_basic),
        ("Split", split_primary),
        ("Secondary", split_secondary),
        ("Sizes", sizes),
        ("Disabled", disabled),
    ]
}
