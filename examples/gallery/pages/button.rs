use kumo_rune::{Badge, BadgeVariant, Button, ButtonVariant, Size, Theme, icons, say};
use rune::{El, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = row().items_center().gap(8.0)
        .child(Button::new("Button").build(k))
        .child(Button::icon_only(&icons::PLUS, "Add").build(k));
    // end

    // code: Primary
    let primary = Button::new("Primary").primary().build(k);
    // end

    // code: Secondary
    let secondary = Button::new("Secondary").build(k);
    // end

    // code: Ghost
    let ghost = Button::new("Ghost").ghost().build(k);
    // end

    // code: Destructive
    let destructive = Button::new("Destructive").destructive().build(k);
    // end

    // code: Outline
    let outline = Button::new("Outline").outline().build(k);
    // end

    // code: Secondary Destructive
    let secondary_destructive = Button::new("Secondary Destructive").variant(ButtonVariant::SecondaryDestructive).build(k);
    // end

    // code: Sizes
    let sizes = row().items_center().gap(12.0).children([
        Button::new("Extra Small").size(Size::Xs).build(k),
        Button::new("Small").size(Size::Sm).build(k),
        Button::new("Base").size(Size::Base).build(k),
        Button::new("Large").size(Size::Lg).build(k),
    ]);
    // end

    // code: With Icon
    let with_icon = Button::new("Create Worker").icon(&icons::PLUS).build(k);
    // end

    // code: Icon Only
    let icon_only = row().items_center().gap(12.0)
        .child(Button::icon_only(&icons::PLUS, "Add item").build(k))
        .child(Button::icon_only(&icons::PLUS, "Add item").circle().build(k));
    // end

    // code: Loading
    let loading = Button::new("Loading...").primary().loading(true).build(k);
    // end

    // code: Disabled
    let disabled = Button::new("Disabled").disabled(true).build(k);
    // end

    // code: Title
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
    // end

    // code: Link as Button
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
    // end

    // code: Link Tooltip
    let link_tooltip = Button::new("Read Link docs")
        .variant(ButtonVariant::Secondary)
        .href("/components/link")
        .title("Opens the Link component docs")
        .build_with(&s.ui, "btn-link-tooltip", k, layer);
    // end

    // code: Disabled Link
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
    // end

    // code: Own Content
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
    // end

    vec![
        ("Basic", basic),
        ("Primary", primary),
        ("Secondary", secondary),
        ("Ghost", ghost),
        ("Destructive", destructive),
        ("Outline", outline),
        ("Secondary Destructive", secondary_destructive),
        ("Sizes", sizes),
        ("With Icon", with_icon),
        ("Icon Only", icon_only),
        ("Loading", loading),
        ("Disabled", disabled),
        ("Title", title),
        ("Link as Button", links),
        ("Link Tooltip", link_tooltip),
        ("Disabled Link", disabled_links),
        ("Own Content", own_content),
    ]
}
