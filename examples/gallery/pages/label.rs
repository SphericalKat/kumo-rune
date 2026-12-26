use kumo_rune::{Checkbox, Field, Input, Label, Select, SelectState, Theme, type_};
use rune::{El, Span, TextEdit, col, el, rich};

use super::{Demos, GERMAN};

pub struct State {
    phone: TextEdit,
    api_key: TextEdit,
    full_name: TextEdit,
    email: TextEdit,
    company: TextEdit,
    agree: bool,
    country: SelectState,
    chosen: Option<String>,
}

impl Default for State {
    fn default() -> State {
        State {
            phone: TextEdit::default(),
            api_key: TextEdit::default(),
            full_name: TextEdit::default(),
            email: TextEdit::default(),
            company: TextEdit::default(),
            agree: false,
            country: SelectState::new(),
            chosen: None,
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.label
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.label;

    let basic = col()
        .gap(16.0)
        .child(Label::new("Default Label").build(k))
        .child(Label::new("Optional Label").optional().build(k))
        .child(
            Label::new("Label with Tooltip")
                .tooltip(&s.ui, layer, "label-basic-tip", "More information about this field")
                .build(k),
        )
        .child(Label::new("Rótulo traduzido").note("(opcional)").build(k))
        .child(
            Label::new("Rótulo com dica")
                .tooltip(&s.ui, layer, "label-basic-pt-tip", "Mais informações sobre este campo")
                .build(k),
        );

    // As wide as a browser makes the field on this screen.
    let field = if s.scale < 1.5 { 190.0 } else { 183.0 };
    let phone = Input::new(&page.phone)
        .placeholder("+1 555-0000")
        .on_edit(|s: &mut crate::State| &mut state(s).phone)
        .build(k);
    let optional_field = el()
        .w(field)
        .child(Field::new("Phone Number", phone).required(false).build(k));

    let api_key = Input::new(&page.api_key)
        .placeholder("sk_live_...")
        .on_edit(|s: &mut crate::State| &mut state(s).api_key)
        .build(k);
    let tooltip_field = el().w(field).child(
        Field::new("API Key", api_key)
            .label_tooltip(
                &s.ui,
                layer,
                "label-api-tip",
                "Find this in your dashboard settings under API > Keys",
            )
            .build(k),
    );

    let before = "I agree to the ";
    let terms = "Terms of Service";
    let label = rich(
        format!("{before}{terms}"),
        vec![Span::new(before.len(), before.len() + terms.len()).weight(700.0)],
    )
    .font(type_::BASE)
    .color(k.text_default)
    .offset(0.0, 0.40715);
    let react_node = Checkbox::new(format!("{before}{terms}"), page.agree)
        .content(label)
        .on_change(|s: &mut crate::State, on| state(s).agree = on)
        .build(k);

    let full_name = Input::new(&page.full_name)
        .placeholder("John Doe")
        .on_edit(|s: &mut crate::State| &mut state(s).full_name)
        .build(k);
    let email = Input::new(&page.email)
        .placeholder("john@example.com")
        .on_edit(|s: &mut crate::State| &mut state(s).email)
        .build(k);
    let company = Input::new(&page.company)
        .placeholder("Acme Inc.")
        .on_edit(|s: &mut crate::State| &mut state(s).company)
        .build(k);
    let country = Select::new(&s.ui, "label-country", &page.country, |s: &mut crate::State| {
        &mut state(s).country
    })
    .name("Country")
    .placeholder("Select a country")
    .option("us", "United States")
    .option("uk", "United Kingdom")
    .option("ca", "Canada")
    .current(page.chosen.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).chosen = Some(id.to_owned()))
    .build(k, layer);
    let form = col()
        .w(field)
        .gap(16.0)
        .child(Field::new("Full Name", full_name).build(k))
        .child(
            Field::new("Email", email)
                .label_tooltip(&s.ui, layer, "label-email-tip", "We'll send your receipt here")
                .build(k),
        )
        .child(Field::new("Company", company).required(false).build(k))
        .child(Field::new("Country", country).build(k));

    let standalone = col()
        .gap(12.0)
        .child(Label::new("Default").build(k))
        .child(Label::new("Optional").optional().build(k))
        .child(
            Label::new("With Tooltip")
                .tooltip(&s.ui, layer, "label-standalone-tip", "Important field")
                .build(k),
        );

    let de = Theme { words: &GERMAN, ..*k };
    let german = col()
        .gap(12.0)
        .child(Label::new("Vorname").optional().build(&de))
        .child(Label::new("Mit Hinweis").tooltip(&s.ui, layer, "label-de-tip", "Wichtiges Feld").build(&de))
        .child(
            Label::new("Eigener Text")
                .optional()
                .optional_label("(freiwillig)")
                .tooltip(&s.ui, layer, "label-de-own-tip", "Eigener Hinweis")
                .tooltip_label("Eigene Info")
                .build(&de),
        );

    vec![
        ("Basic", basic),
        ("Optional Field", optional_field),
        ("With Tooltip", tooltip_field),
        ("ReactNode Label Content", react_node),
        ("Form with Mixed Fields", form),
        ("Standalone Label", standalone),
        ("German words", german),
    ]
}
