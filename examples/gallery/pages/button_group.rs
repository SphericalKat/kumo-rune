use kumo_rune::{Button, ButtonGroup, ButtonVariant, Dropdown, DropdownItem, Size, Theme, icons};
use rune::{El, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: Basic
    basic_open: bool,
    // end
    // code: Split
    split_open: bool,
    // end
    // code: Secondary
    secondary_open: bool,
    // end
    // code: Sizes
    size_open: [bool; 3],
    // end
    // code: Disabled
    disabled_open: [bool; 4],
    // end
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic_menu = Dropdown::new(&s.ui, "bg-menu-0", "Deploy options", s.pages.button_group.basic_open)
        .item(DropdownItem::new("Deploy to staging"))
        .item(DropdownItem::new("Deploy and tail logs"))
        .item(DropdownItem::new("Schedule deploy…"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.basic_open = open);
    let basic = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-basic")
        .child(Button::new("Deploy").variant(ButtonVariant::Primary).size(Size::Base))
        .dropdown(
            basic_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options").variant(ButtonVariant::Primary).size(Size::Base),
        )
        .build_with(k, layer);
    // end

    // code: Split
    let split_menu = Dropdown::new(&s.ui, "bg-menu-1", "Deploy options", s.pages.button_group.split_open)
        .item(DropdownItem::new("Deploy to staging"))
        .item(DropdownItem::new("Deploy and tail logs"))
        .item(DropdownItem::new("Schedule deploy…"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.split_open = open);
    let split = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-split")
        .child(Button::new("Deploy").variant(ButtonVariant::Primary).size(Size::Base))
        .dropdown(
            split_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options").variant(ButtonVariant::Primary).size(Size::Base),
        )
        .build_with(k, layer);
    // end

    // code: Secondary
    let secondary_menu = Dropdown::new(&s.ui, "bg-menu-2", "Deploy options", s.pages.button_group.secondary_open)
        .item(DropdownItem::new("Save as draft"))
        .item(DropdownItem::new("Save and publish"))
        .item(DropdownItem::new("Save a copy…"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.secondary_open = open);
    let secondary = ButtonGroup::new("Save")
        .track(&s.ui, "bg-save")
        .child(Button::new("Save").variant(ButtonVariant::Secondary).size(Size::Base))
        .dropdown(
            secondary_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options").variant(ButtonVariant::Secondary).size(Size::Base),
        )
        .build_with(k, layer);
    // end

    // code: Sizes
    let small_menu = Dropdown::new(&s.ui, "bg-menu-3", "Deploy options", s.pages.button_group.size_open[0])
        .item(DropdownItem::new("Deploy to staging"))
        .item(DropdownItem::new("Schedule deploy…"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.size_open[0] = open);
    let small = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-size-0")
        .child(Button::new("Deploy").variant(ButtonVariant::Primary).size(Size::Sm))
        .dropdown(
            small_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options").variant(ButtonVariant::Primary).size(Size::Sm),
        )
        .build_with(k, layer);
    let base_menu = Dropdown::new(&s.ui, "bg-menu-4", "Deploy options", s.pages.button_group.size_open[1])
        .item(DropdownItem::new("Deploy to staging"))
        .item(DropdownItem::new("Schedule deploy…"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.size_open[1] = open);
    let base = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-size-1")
        .child(Button::new("Deploy").variant(ButtonVariant::Primary).size(Size::Base))
        .dropdown(
            base_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options").variant(ButtonVariant::Primary).size(Size::Base),
        )
        .build_with(k, layer);
    let large_menu = Dropdown::new(&s.ui, "bg-menu-5", "Deploy options", s.pages.button_group.size_open[2])
        .item(DropdownItem::new("Deploy to staging"))
        .item(DropdownItem::new("Schedule deploy…"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.size_open[2] = open);
    let large = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-size-2")
        .child(Button::new("Deploy").variant(ButtonVariant::Primary).size(Size::Lg))
        .dropdown(
            large_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options").variant(ButtonVariant::Primary).size(Size::Lg),
        )
        .build_with(k, layer);
    let sizes = row().items_center().gap(16.0).child(small).child(base).child(large);
    // end

    // code: Disabled
    let primary_menu = Dropdown::new(&s.ui, "bg-menu-6", "Deploy options", s.pages.button_group.disabled_open[0])
        .item(DropdownItem::new("Deploy to staging"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.disabled_open[0] = open);
    let disabled_primary = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-disabled-0")
        .child(Button::new("Deploy").variant(ButtonVariant::Primary).size(Size::Base).disabled(true))
        .dropdown(
            primary_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options")
                .variant(ButtonVariant::Primary)
                .size(Size::Base)
                .disabled(true),
        )
        .build_with(k, layer);
    let secondary_disabled_menu = Dropdown::new(&s.ui, "bg-menu-7", "Deploy options", s.pages.button_group.disabled_open[1])
        .item(DropdownItem::new("Deploy to staging"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.disabled_open[1] = open);
    let disabled_secondary = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-disabled-1")
        .child(Button::new("Deploy").variant(ButtonVariant::Secondary).size(Size::Base).disabled(true))
        .dropdown(
            secondary_disabled_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options")
                .variant(ButtonVariant::Secondary)
                .size(Size::Base)
                .disabled(true),
        )
        .build_with(k, layer);
    let destructive_menu = Dropdown::new(&s.ui, "bg-menu-8", "Deploy options", s.pages.button_group.disabled_open[2])
        .item(DropdownItem::new("Deploy to staging"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.disabled_open[2] = open);
    let disabled_destructive = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-disabled-2")
        .child(Button::new("Deploy").variant(ButtonVariant::Destructive).size(Size::Base).disabled(true))
        .dropdown(
            destructive_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options")
                .variant(ButtonVariant::Destructive)
                .size(Size::Base)
                .disabled(true),
        )
        .build_with(k, layer);
    let mixed_menu = Dropdown::new(&s.ui, "bg-menu-9", "Deploy options", s.pages.button_group.disabled_open[3])
        .item(DropdownItem::new("Deploy to staging"))
        .on_open_change(|s: &mut crate::State, open| s.pages.button_group.disabled_open[3] = open);
    let disabled_mixed = ButtonGroup::new("Deploy")
        .track(&s.ui, "bg-disabled-mixed")
        .child(Button::new("Deploy").variant(ButtonVariant::Primary).size(Size::Base))
        .dropdown(
            mixed_menu,
            Button::icon_only(&icons::CARET_DOWN, "More deploy options")
                .variant(ButtonVariant::Primary)
                .size(Size::Base)
                .disabled(true),
        )
        .build_with(k, layer);
    let disabled = row()
        .items_center()
        .gap(16.0)
        .child(disabled_primary)
        .child(disabled_secondary)
        .child(disabled_destructive)
        .child(disabled_mixed);
    // end

    vec![
        ("Basic", basic),
        ("Split", split),
        ("Secondary", secondary),
        ("Sizes", sizes),
        ("Disabled", disabled),
    ]
}
