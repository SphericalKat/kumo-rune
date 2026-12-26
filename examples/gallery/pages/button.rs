use kumo_rune::{Badge, BadgeVariant, Button, ButtonVariant, Size, Theme, icons, say};
use rune::{El, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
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
    let own_content = col()
        .gap(8.0)
        .child(
            row()
                .flex_wrap()
                .items_center()
                .gap(8.0)
                .child(
                    Button::new("Save draft")
                        .content(|_, font, ink| {
                            row()
                                .items_center()
                                .gap(6.0)
                                .child(say("Save", font, ink))
                                .child(rune::icon(&icons::CHECK, 16.0).color(ink).a11y_hidden())
                                .child(say("draft", font, ink))
                        })
                        .build(k),
                )
                .child(
                    Button::new("3 unread notifications")
                        .icon(&icons::BELL)
                        .content(|k, _, _| Badge::new("3", BadgeVariant::Secondary).build(k))
                        .build(k),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .items_center()
                .gap(8.0)
                .child(Button::new("Secondary").content(|_, font, ink| say("Secondary", font, ink)).build(k))
                .child(Button::new("Primary").primary().content(|_, font, ink| say("Primary", font, ink)).build(k))
                .child(Button::new("Ghost").ghost().content(|_, font, ink| say("Ghost", font, ink)).build(k))
                .child(Button::new("Destructive").destructive().content(|_, font, ink| say("Destructive", font, ink)).build(k))
                .child(Button::new("Outline").outline().content(|_, font, ink| say("Outline", font, ink)).build(k))
                .child(
                    Button::new("Secondary Destructive")
                        .variant(ButtonVariant::SecondaryDestructive)
                        .content(|_, font, ink| say("Secondary Destructive", font, ink))
                        .build(k),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .items_center()
                .gap(12.0)
                .child(Button::new("Extra Small").size(Size::Xs).content(|_, font, ink| say("Extra Small", font, ink)).build(k))
                .child(Button::new("Small").size(Size::Sm).content(|_, font, ink| say("Small", font, ink)).build(k))
                .child(Button::new("Base").size(Size::Base).content(|_, font, ink| say("Base", font, ink)).build(k))
                .child(Button::new("Large").size(Size::Lg).content(|_, font, ink| say("Large", font, ink)).build(k)),
        )
        .child(
            row()
                .flex_wrap()
                .items_center()
                .gap(8.0)
                .child(Button::new("Loading...").primary().loading(true).content(|_, font, ink| say("Loading...", font, ink)).build(k))
                .child(Button::new("Disabled").disabled(true).content(|_, font, ink| say("Disabled", font, ink)).build(k))
                .child(Button::new("Disabled").destructive().disabled(true).content(|_, font, ink| say("Disabled", font, ink)).build(k)),
        );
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
        ("Own Content", own_content),
    ]
}
