use kumo_rune::type_::SM;
use kumo_rune::{Button, TagInput, TagInputState, Theme, say};
use rune::{El, Span, col, rich, row};

use super::Demos;

pub struct State {
    recipients: TagInputState,
    labels: TagInputState,
    groups: TagInputState,
    topics: TagInputState,
    submitted: Option<Vec<String>>,
    teams: TagInputState,
    spanish: TagInputState,
    error_content: TagInputState,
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

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.tag_input
}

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

fn json(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|v| format!("\"{v}\"")).collect();
    format!("[{}]", items.join(","))
}

/// An error message with one word in bold, as the Kumo page writes it.
fn message(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let full = format!("{before}{strong}{after}");
    let start = before.len();
    rich(full, vec![Span::new(start, start + strong.len()).weight(700.0)])
        .font(SM.lh(13.0 * 1.375))
        .color(k.text_danger)
        .wrap()
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.tag_input;
    let recipients = TagInput::new("recipients", &page.recipients, |s: &mut crate::State| &mut state(s).recipients)
        .label("Recipients")
        .description("Paste comma- or newline-separated email addresses.")
        .placeholder("name@example.com")
        .validate_value(|value, _| is_email(value))
        .build(k);
    let labels = TagInput::new("labels", &page.labels, |s: &mut crate::State| &mut state(s).labels)
        .label("Labels")
        .description("Accepts any non-empty value.")
        .placeholder("Add a label")
        .build(k);
    let groups = TagInput::new("groups", &page.groups, |s: &mut crate::State| &mut state(s).groups)
        .label("Access groups")
        .description("A maximum of three groups.")
        .placeholder("Type a group name")
        .max_values(3)
        .build(k);
    let form = col()
        .w_full()
        .max_w(448.0)
        .gap(12.0)
        .child(
            TagInput::new("topics", &page.topics, |s: &mut crate::State| &mut state(s).topics)
                .label("Topics")
                .description("Add at least one topic, then submit.")
                .placeholder("Add a topic")
                .build(k),
        )
        .child(row().items_center().gap(12.0).child(
            Button::new("Submit")
                .primary()
                .on_press(|s: &mut crate::State| {
                    let page = state(s);
                    if !page.topics.tags.is_empty() {
                        page.submitted = Some(page.topics.tags.clone());
                    }
                })
                .build(k),
        ).children(page.submitted.as_ref().map(|values| {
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
        })));
    let read_only = TagInput::new("teams", &page.teams, |s: &mut crate::State| &mut state(s).teams)
        .label("Assigned teams")
        .description("Managed by your organization's administrator.")
        .read_only(true)
        .build(k);
    let spanish = TagInput::new("spanish", &page.spanish, |s: &mut crate::State| &mut state(s).spanish)
        .label("Etiquetas")
        .placeholder("Agregar una etiqueta")
        .max_values(3)
        .input_label("Agregar etiqueta")
        .remove_label(|value| format!("Eliminar {value}"))
        .invalid_label(|value| format!("{value} no es valido."))
        .max_label(|max| format!("Maximo de {max} etiquetas."))
        .build(k);
    let error_content = col().w(320.0).child(
        TagInput::new("error-content", &page.error_content, |s: &mut crate::State| &mut state(s).error_content)
            .label("Recipients")
            .placeholder("name@example.com")
            .error(message("Each address must end in ", "example.com", ".", k))
            .build(k),
    );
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
