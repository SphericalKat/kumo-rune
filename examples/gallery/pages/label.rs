use kumo_rune::{Checkbox, Field, Input, Label, Select, SelectState, Theme, type_};
use rune::{El, Span, TextEdit, col, el, rich};

use super::{Demos, GERMAN};

pub struct State {
    // code: Optional Field
    phone: TextEdit,
    // end
    // code: With Tooltip
    api_key: TextEdit,
    // end
    // code: Element Label Content
    agree: bool,
    // end
    // code: Form with Mixed Fields
    full_name: TextEdit,
    email: TextEdit,
    company: TextEdit,
    country: SelectState,
    chosen: Option<String>,
    // end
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

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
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
    // end

    // As wide as a browser makes the field on this screen.
    // code: Optional Field
    let width = if s.scale < 1.5 { 190.0 } else { 183.0 };
    let phone = Input::new(&s.pages.label.phone)
        .placeholder("+1 555-0000")
        .on_edit(|s: &mut crate::State| &mut s.pages.label.phone)
        .build(k);
    let optional_field = el().w(width).child(Field::new("Phone Number", phone).required(false).build(k));
    // end

    // code: With Tooltip
    let width = if s.scale < 1.5 { 190.0 } else { 183.0 };
    let api_key = Input::new(&s.pages.label.api_key)
        .placeholder("sk_live_...")
        .on_edit(|s: &mut crate::State| &mut s.pages.label.api_key)
        .build(k);
    let tooltip_field = el().w(width).child(
        Field::new("API Key", api_key)
            .label_tooltip(&s.ui, layer, "label-api-tip", "Find this in your dashboard settings under API > Keys")
            .build(k),
    );
    // end

    // code: Element Label Content
    let before = "I agree to the ";
    let terms = "Terms of Service";
    let label =
        rich(format!("{before}{terms}"), vec![Span::new(before.len(), before.len() + terms.len()).weight(700.0)])
            .font(type_::BASE)
            .color(k.text_default)
            .offset(0.0, 0.40715);
    let react_node = Checkbox::new(format!("{before}{terms}"), s.pages.label.agree)
        .content(label)
        .on_change(|s: &mut crate::State, on| s.pages.label.agree = on)
        .build(k);
    // end

    // code: Form with Mixed Fields
    let width = if s.scale < 1.5 { 190.0 } else { 183.0 };
    let full_name = Input::new(&s.pages.label.full_name)
        .placeholder("John Doe")
        .on_edit(|s: &mut crate::State| &mut s.pages.label.full_name)
        .build(k);
    let email = Input::new(&s.pages.label.email)
        .placeholder("john@example.com")
        .on_edit(|s: &mut crate::State| &mut s.pages.label.email)
        .build(k);
    let company = Input::new(&s.pages.label.company)
        .placeholder("Acme Inc.")
        .on_edit(|s: &mut crate::State| &mut s.pages.label.company)
        .build(k);
    let country =
        Select::new(&s.ui, "label-country", &s.pages.label.country, |s: &mut crate::State| &mut s.pages.label.country)
            .name("Country")
            .placeholder("Select a country")
            .option("us", "United States")
            .option("uk", "United Kingdom")
            .option("ca", "Canada")
            .current(s.pages.label.chosen.as_deref())
            .on_change(|s: &mut crate::State, id| s.pages.label.chosen = Some(id.to_owned()))
            .build(k, layer);
    let form = col()
        .w(width)
        .gap(16.0)
        .child(Field::new("Full Name", full_name).build(k))
        .child(
            Field::new("Email", email)
                .label_tooltip(&s.ui, layer, "label-email-tip", "We'll send your receipt here")
                .build(k),
        )
        .child(Field::new("Company", company).required(false).build(k))
        .child(Field::new("Country", country).build(k));
    // end

    // code: Standalone Label
    let standalone =
        col().gap(12.0).child(Label::new("Default").build(k)).child(Label::new("Optional").optional().build(k)).child(
            Label::new("With Tooltip").tooltip(&s.ui, layer, "label-standalone-tip", "Important field").build(k),
        );
    // end

    // code: German words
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
    // end

    vec![
        ("Basic", basic),
        ("Optional Field", optional_field),
        ("With Tooltip", tooltip_field),
        ("Element Label Content", react_node),
        ("Form with Mixed Fields", form),
        ("Standalone Label", standalone),
        ("German words", german),
    ]
}
