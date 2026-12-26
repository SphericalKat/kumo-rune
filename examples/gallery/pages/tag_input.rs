use kumo_rune::type_::SM;
use kumo_rune::{Button, TagInput, TagInputState, Theme, say};
use rune::{El, Span, col, rich, row};

use super::Demos;

pub struct State {
    // code: Default
    recipients: TagInputState,
    // end
    // code: Unrestricted
    labels: TagInputState,
    // end
    // code: Limited
    groups: TagInputState,
    // end
    // code: Form
    topics: TagInputState,
    submitted: Option<Vec<String>>,
    // end
    // code: Read Only
    teams: TagInputState,
    // end
    // code: Localization
    spanish: TagInputState,
    // end
    // code: Error Content
    error_content: TagInputState,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            recipients: TagInputState::new(["ava@cloudflare.com"]),
            labels: TagInputState::new(["frontend", "priority"]),
            groups: TagInputState::new(["alpha"]),
            topics: TagInputState::new(Vec::<String>::new()),
            submitted: None,
            teams: TagInputState::new(["billing", "dns", "workers"]),
            spanish: TagInputState::new(["uno"]),
            error_content: TagInputState::default(),
        }
    }
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Default
    fn is_email(value: &str) -> bool {
        let mut parts = value.split('@');
        let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
            return false;
        };
        if local.is_empty() || domain.contains(char::is_whitespace) {
            return false;
        }
        match domain.rsplit_once('.') {
            Some((left, right)) => !left.is_empty() && !right.is_empty(),
            None => false,
        }
    }
    // end

    // code: Default
    let recipients = TagInput::new("recipients", &s.pages.tag_input.recipients, |s: &mut crate::State| {
        &mut s.pages.tag_input.recipients
    })
    .label("Recipients")
    .description("Paste comma- or newline-separated email addresses.")
    .placeholder("name@example.com")
    .validate_value(|value, _| is_email(value))
    .build(k);
    // end

    // code: Unrestricted
    let labels = TagInput::new("labels", &s.pages.tag_input.labels, |s: &mut crate::State| &mut s.pages.tag_input.labels)
        .label("Labels")
        .description("Accepts any non-empty value.")
        .placeholder("Add a label")
        .build(k);
    // end

    // code: Limited
    let groups = TagInput::new("groups", &s.pages.tag_input.groups, |s: &mut crate::State| &mut s.pages.tag_input.groups)
        .label("Access groups")
        .description("A maximum of three groups.")
        .placeholder("Type a group name")
        .max_values(3)
        .build(k);
    // end

    // code: Form
    let topics = TagInput::new("topics", &s.pages.tag_input.topics, |s: &mut crate::State| &mut s.pages.tag_input.topics)
        .label("Topics")
        .description("Add at least one topic, then submit.")
        .placeholder("Add a topic")
        .build(k);
    let submit = Button::new("Submit")
        .primary()
        .on_press(|s: &mut crate::State| {
            if !s.pages.tag_input.topics.tags.is_empty() {
                s.pages.tag_input.submitted = Some(s.pages.tag_input.topics.tags.clone());
            }
        })
        .build(k);
    let submitted = s.pages.tag_input.submitted.as_ref().map(|values| {
        row()
            .px(6.0)
            .py(2.0)
            .items_center()
            .radius(4.0)
            .fill(k.control)
            .border(1.0, k.hairline)
            .border_layout()
            .child(say(
                format!("topics: {}", json(values)),
                rune::TextStyle::new(14.0, 500.0).lh(20.0).mono(),
                k.text_subtle,
            ))
    });
    let form = col()
        .w_full()
        .max_w(448.0)
        .gap(12.0)
        .child(topics)
        .child(row().items_center().gap(12.0).child(submit).children(submitted));
    // end

    // code: Form
    fn json(values: &[String]) -> String {
        let items: Vec<String> = values.iter().map(|v| format!("\"{v}\"")).collect();
        format!("[{}]", items.join(","))
    }
    // end

    // code: Read Only
    let read_only = TagInput::new("teams", &s.pages.tag_input.teams, |s: &mut crate::State| &mut s.pages.tag_input.teams)
        .label("Assigned teams")
        .description("Managed by your organization's administrator.")
        .read_only(true)
        .build(k);
    // end

    // code: Localization
    let spanish = TagInput::new("spanish", &s.pages.tag_input.spanish, |s: &mut crate::State| &mut s.pages.tag_input.spanish)
        .label("Etiquetas")
        .placeholder("Agregar una etiqueta")
        .max_values(3)
        .input_label("Agregar etiqueta")
        .remove_label(|value| format!("Eliminar {value}"))
        .invalid_label(|value| format!("{value} no es valido."))
        .max_label(|max| format!("Maximo de {max} etiquetas."))
        .build(k);
    // end

    // code: Error Content
    let before = "Each address must end in ";
    let strong = "example.com";
    let message = rich(
        format!("{before}{strong}."),
        vec![Span::new(before.len(), before.len() + strong.len()).weight(700.0)],
    )
    .font(SM.lh(13.0 * 1.375))
    .color(k.text_danger)
    .wrap();
    let error_content = col().w(320.0).child(
        TagInput::new("error-content", &s.pages.tag_input.error_content, |s: &mut crate::State| {
            &mut s.pages.tag_input.error_content
        })
        .label("Recipients")
        .placeholder("name@example.com")
        .error(message)
        .build(k),
    );
    // end

    vec![
        ("Default", recipients),
        ("Unrestricted", labels),
        ("Limited", groups),
        ("Form", form),
        ("Read Only", read_only),
        ("Localization", spanish),
        ("Error Content", error_content),
    ]
}
