use kumo_rune::{Button, ButtonVariant, Size, Theme, icons};
use rune::{El, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(s: &crate::State, _: f32, _: f32, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let basic = row().items_center().gap(8.0)
        .child(Button::new("Button").build(k))
        .child(Button::icon_only(&icons::PLUS, "Add").build(k));
    let sizes = row().items_center().gap(12.0).children([
        Button::new("Extra Small").size(Size::Xs).build(k),
        Button::new("Small").size(Size::Sm).build(k),
        Button::new("Base").size(Size::Base).build(k),
        Button::new("Large").size(Size::Lg).build(k),
    ]);
    let icon_only = row().items_center().gap(12.0)
        .child(Button::icon_only(&icons::PLUS, "Add item").build(k))
        .child(Button::icon_only(&icons::PLUS, "Add item").circle().build(k));
    let title = row().items_center().gap(12.0)
        .child(Button::new("Create Worker").title("Create a new Worker").build_with(&s.ui, "btn-title-create", k, layer))
        .child(
            Button::icon_only(&icons::PLUS, "Add item")
                .title("Add item")
                .build_with(&s.ui, "btn-title-add", k, layer),
        )
        .child(
            Button::new("Create Worker")
                .disabled(true)
                .title("You need edit access to create a Worker")
                .build_with(&s.ui, "btn-title-disabled", k, layer),
        );
    let links = row().items_center().gap(12.0)
        .child(Button::new("Read Link docs").variant(ButtonVariant::Secondary).href("/components/link").build(k))
        .child(
            Button::new("Cloudflare Docs")
                .ghost()
                .href("https://developers.cloudflare.com")
                .icon(&icons::ARROW_SQUARE_OUT)
                .external(true)
                .build(k),
        );
    let link_tooltip = Button::new("Read Link docs")
        .variant(ButtonVariant::Secondary)
        .href("/components/link")
        .title("Opens the Link component docs")
        .build_with(&s.ui, "btn-link-tooltip", k, layer);
    let disabled_links = row().items_center().gap(12.0)
        .child(
            Button::new("Disabled link")
                .variant(ButtonVariant::Secondary)
                .href("/components/link")
                .disabled(true)
                .build(k),
        )
        .child(
            Button::new("Disabled with tooltip")
                .variant(ButtonVariant::Secondary)
                .href("/components/link")
                .disabled(true)
                .title("You need edit access to continue")
                .build_with(&s.ui, "btn-link-disabled-tooltip", k, layer),
        );
    vec![
        ("Basic", basic),
        ("Primary", Button::new("Primary").primary().build(k)),
        ("Secondary", Button::new("Secondary").build(k)),
        ("Ghost", Button::new("Ghost").ghost().build(k)),
        ("Destructive", Button::new("Destructive").destructive().build(k)),
        ("Outline", Button::new("Outline").outline().build(k)),
        ("Secondary Destructive", Button::new("Secondary Destructive").variant(ButtonVariant::SecondaryDestructive).build(k)),
        ("Sizes", sizes),
        ("With Icon", Button::new("Create Worker").icon(&icons::PLUS).build(k)),
        ("Icon Only", icon_only),
        ("Loading", Button::new("Loading...").primary().loading(true).build(k)),
        ("Disabled", Button::new("Disabled").disabled(true).build(k)),
        ("Title", title),
        ("Link as Button", links),
        ("Link Tooltip", link_tooltip),
        ("Disabled Link", disabled_links),
    ]
}
