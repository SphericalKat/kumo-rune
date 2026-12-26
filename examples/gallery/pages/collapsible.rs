use kumo_rune::{Button, Collapsible, Field, Input, Size, Text, Theme};
use rune::{El, TextEdit, col, row};

use super::Demos;

pub struct State {
    hero: bool,
    basic: bool,
    many: [bool; 3],
    custom: bool,
    kept: bool,
    name: TextEdit,
    form: bool,
    email: TextEdit,
    team: TextEdit,
    accordion: Option<usize>,
    disabled: bool,
    custom_default: bool,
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

const MANY: [(&str, &str, &str); 3] = [
    ("many-0", "What is Kumo?", "Kumo is Cloudflare's new design system."),
    ("many-1", "How do I use it?", "Install the components and import them into your project."),
    ("many-2", "Is it open source?", "Check the repository for license information."),
];

const ACCORDION: [(&str, &str, &str); 3] = [
    ("acc-0", "What is Kumo?", "Kumo is Cloudflare's new design system built on Base UI and Tailwind CSS v4."),
    (
        "acc-1",
        "How do I install it?",
        "Run `cargo add kumo-rune --git https://github.com/SphericalKat/kumo-rune --branch main` and use the components you need.",
    ),
    (
        "acc-2",
        "Is it accessible?",
        "Yes! Kumo is built on Base UI which provides excellent accessibility out of the box.",
    ),
];

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.collapsible
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.collapsible;
    let words = |t: &str| Text::new(t).build(k);
    let fold = |key: &str, title: &str, text: &str, open: bool, set: fn(&mut State, bool)| {
        Collapsible::new(&s.ui, key, title, words(text), open)
            .on_toggle(move |s: &mut crate::State, open| set(state(s), open))
            .build(k)
    };
    let kumo = "Kumo is Cloudflare's new design system.";
    let many = MANY.iter().enumerate().map(|(i, (key, title, text))| {
        Collapsible::new(&s.ui, *key, *title, words(text), page.many[i])
            .on_toggle(move |s: &mut crate::State, open| state(s).many[i] = open)
            .build(k)
    });
    let trigger = Button::new(if page.custom { "Hide details" } else { "Show details" }).size(Size::Sm).build(k);
    let details = words("This panel uses custom styling instead of the default border-left accent.");
    let custom = Collapsible::new(
        &s.ui,
        "custom",
        "Details",
        row().w_full().mt(12.0).padding(16.0).radius(8.0).fill(k.tint).child(details),
        page.custom,
    )
    .trigger(trigger)
    .plain_panel()
    .on_toggle(|s: &mut crate::State, open| state(s).custom = open);
    let kept = col()
        .gap(16.0)
        .child(words(
            "Type something below, then collapse and re-open \u{2014} your input is preserved because the panel stays \
             mounted.",
        ))
        .child(
            Field::new(
                "Name",
                Input::new(&page.name).placeholder("Type here\u{2026}").on_edit(|s| &mut state(s).name).build(k),
            )
            .build(k),
        );
    let email = Input::new(&page.email).placeholder("user@example.com").on_edit(|s| &mut state(s).email).build(k);
    let team = Input::new(&page.team).placeholder("Design engineering").on_edit(|s| &mut state(s).team).build(k);
    let form = col()
        .w_full()
        .max_w(384.0)
        .gap(16.0)
        .child(Field::new("Email", email).build(k))
        .child(Field::new("Team name", team).build(k))
        .child(Button::new("Save settings").with(El::w_fit).build(k));
    let accordion = ACCORDION.iter().enumerate().map(|(i, (key, title, text))| {
        Collapsible::new(&s.ui, *key, *title, words(text), page.accordion == Some(i))
            .on_toggle(move |s: &mut crate::State, open| state(s).accordion = open.then_some(i))
            .build(k)
    });
    vec![
        ("Default", col().w_full().child(fold("hero", "What is Kumo?", kumo, page.hero, |s, o| s.hero = o))),
        ("Basic", col().w_full().child(fold("collapsible", "What is Kumo?", kumo, page.basic, |s, o| s.basic = o))),
        ("Multiple Items", col().w_full().gap(8.0).children(many)),
        ("Custom Trigger", custom.build(k)),
        (
            "Keep Mounted",
            col().w_full().child(
                Collapsible::new(&s.ui, "kept", "Edit details", kept, page.kept)
                    .on_toggle(|s: &mut crate::State, open| state(s).kept = open)
                    .build(k),
            ),
        ),
        (
            "Form Controls",
            col().w_full().child(
                Collapsible::new(&s.ui, "form", "Contact settings", form, page.form)
                    .on_toggle(|s: &mut crate::State, open| state(s).form = open)
                    .build(k),
            ),
        ),
        ("Accordion", col().w_full().gap(8.0).children(accordion)),
        (
            "Disabled",
            col().w_full().child(
                Collapsible::new(&s.ui, "disabled", "What is Kumo?", words(kumo), page.disabled)
                    .disabled(true)
                    .on_toggle(|s: &mut crate::State, open| state(s).disabled = open)
                    .build(k),
            ),
        ),
        (
            "Custom Trigger with Default Panel",
            col().w_full().child(
                Collapsible::new(
                    &s.ui,
                    "custom-default",
                    "Details",
                    words("This panel keeps the default border-left accent under a custom trigger."),
                    page.custom_default,
                )
                .trigger(Button::new("Show details").size(Size::Sm).build(k))
                .on_toggle(|s: &mut crate::State, open| state(s).custom_default = open)
                .build(k),
            ),
        ),
    ]
}
