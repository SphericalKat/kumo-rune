use kumo_rune::{Button, Collapsible, Field, Input, Size, Text, Theme};
use rune::{El, TextEdit, col, row};

use super::Demos;

pub struct State {
    // code: Default
    hero: bool,
    // end
    // code: Basic
    basic: bool,
    // end
    // code: Multiple Items
    many: [bool; 3],
    // end
    // code: Custom Trigger
    custom: bool,
    // end
    // code: Keep Mounted
    kept: bool,
    name: TextEdit,
    // end
    // code: Form Controls
    form: bool,
    email: TextEdit,
    team: TextEdit,
    // end
    // code: Accordion
    accordion: Option<usize>,
    // end
    // code: Disabled
    disabled: bool,
    // end
    // code: Custom Trigger with Default Panel
    custom_default: bool,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            hero: true,
            basic: false,
            many: [false; 3],
            custom: false,
            kept: true,
            name: TextEdit::default(),
            form: true,
            email: TextEdit::default(),
            team: TextEdit::default(),
            accordion: Some(0),
            disabled: false,
            custom_default: false,
        }
    }
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Default
    let hero = col().w_full().child(
        Collapsible::new(
            &s.ui,
            "hero",
            "What is Kumo?",
            Text::new("Kumo is Cloudflare's new design system.").build(k),
            s.pages.collapsible.hero,
        )
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.hero = open)
        .build(k),
    );
    // end

    // code: Basic
    let basic = col().w_full().child(
        Collapsible::new(
            &s.ui,
            "collapsible",
            "What is Kumo?",
            Text::new("Kumo is Cloudflare's new design system.").build(k),
            s.pages.collapsible.basic,
        )
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.basic = open)
        .build(k),
    );
    // end

    // code: Multiple Items
    let many = col().w_full().gap(8.0).children([
        Collapsible::new(
            &s.ui,
            "many-0",
            "What is Kumo?",
            Text::new("Kumo is Cloudflare's new design system.").build(k),
            s.pages.collapsible.many[0],
        )
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.many[0] = open)
        .build(k),
        Collapsible::new(
            &s.ui,
            "many-1",
            "How do I use it?",
            Text::new("Install the components and import them into your project.").build(k),
            s.pages.collapsible.many[1],
        )
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.many[1] = open)
        .build(k),
        Collapsible::new(
            &s.ui,
            "many-2",
            "Is it open source?",
            Text::new("Check the repository for license information.").build(k),
            s.pages.collapsible.many[2],
        )
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.many[2] = open)
        .build(k),
    ]);
    // end

    // code: Custom Trigger
    let custom = Collapsible::new(
        &s.ui,
        "custom",
        "Details",
        row()
            .w_full()
            .mt(12.0)
            .padding(16.0)
            .radius(8.0)
            .fill(k.tint)
            .child(Text::new("This panel uses custom styling instead of the default border-left accent.").build(k)),
        s.pages.collapsible.custom,
    )
    .trigger(
        Button::new(if s.pages.collapsible.custom { "Hide details" } else { "Show details" }).size(Size::Sm).build(k),
    )
    .plain_panel()
    .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.custom = open)
    .build(k);
    // end

    // code: Keep Mounted
    let kept_body = col()
        .gap(16.0)
        .child(Text::new(
            "Type something below, then collapse and re-open \u{2014} your input is preserved because the panel stays \
             mounted.",
        )
        .build(k))
        .child(
            Field::new(
                "Name",
                Input::new(&s.pages.collapsible.name)
                    .placeholder("Type here\u{2026}")
                    .on_edit(|s: &mut crate::State| &mut s.pages.collapsible.name)
                    .build(k),
            )
            .build(k),
        );
    let kept = col().w_full().child(
        Collapsible::new(&s.ui, "kept", "Edit details", kept_body, s.pages.collapsible.kept)
            .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.kept = open)
            .build(k),
    );
    // end

    // code: Form Controls
    let form_body = col()
        .w_full()
        .max_w(384.0)
        .gap(16.0)
        .child(
            Field::new(
                "Email",
                Input::new(&s.pages.collapsible.email)
                    .placeholder("user@example.com")
                    .on_edit(|s: &mut crate::State| &mut s.pages.collapsible.email)
                    .build(k),
            )
            .build(k),
        )
        .child(
            Field::new(
                "Team name",
                Input::new(&s.pages.collapsible.team)
                    .placeholder("Design engineering")
                    .on_edit(|s: &mut crate::State| &mut s.pages.collapsible.team)
                    .build(k),
            )
            .build(k),
        )
        .child(Button::new("Save settings").with(El::w_fit).build(k));
    let form = col().w_full().child(
        Collapsible::new(&s.ui, "form", "Contact settings", form_body, s.pages.collapsible.form)
            .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.form = open)
            .build(k),
    );
    // end

    // code: Accordion
    let accordion = col().w_full().gap(8.0).children([
        Collapsible::new(
            &s.ui,
            "acc-0",
            "What is Kumo?",
            Text::new("Kumo is Cloudflare's new design system built on Base UI and Tailwind CSS v4.").build(k),
            s.pages.collapsible.accordion == Some(0),
        )
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.accordion = open.then_some(0))
        .build(k),
        Collapsible::new(
            &s.ui,
            "acc-1",
            "How do I install it?",
            Text::new(
                "Run `cargo add kumo-rune --git https://github.com/SphericalKat/kumo-rune --branch main` and use the components you need.",
            )
            .build(k),
            s.pages.collapsible.accordion == Some(1),
        )
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.accordion = open.then_some(1))
        .build(k),
        Collapsible::new(
            &s.ui,
            "acc-2",
            "Is it accessible?",
            Text::new("Yes! Kumo is built on Base UI which provides excellent accessibility out of the box.").build(k),
            s.pages.collapsible.accordion == Some(2),
        )
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.accordion = open.then_some(2))
        .build(k),
    ]);
    // end

    // code: Disabled
    let disabled = col().w_full().child(
        Collapsible::new(
            &s.ui,
            "disabled",
            "What is Kumo?",
            Text::new("Kumo is Cloudflare's new design system.").build(k),
            s.pages.collapsible.disabled,
        )
        .disabled(true)
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.disabled = open)
        .build(k),
    );
    // end

    // code: Custom Trigger with Default Panel
    let custom_default = col().w_full().child(
        Collapsible::new(
            &s.ui,
            "custom-default",
            "Details",
            Text::new("This panel keeps the default border-left accent under a custom trigger.").build(k),
            s.pages.collapsible.custom_default,
        )
        .trigger(Button::new("Show details").size(Size::Sm).build(k))
        .on_toggle(|s: &mut crate::State, open| s.pages.collapsible.custom_default = open)
        .build(k),
    );
    // end

    vec![
        ("Default", hero),
        ("Basic", basic),
        ("Multiple Items", many),
        ("Custom Trigger", custom),
        ("Keep Mounted", kept),
        ("Form Controls", form),
        ("Accordion", accordion),
        ("Disabled", disabled),
        ("Custom Trigger with Default Panel", custom_default),
    ]
}
