use kumo_rune::type_::{BASE, SM};
use kumo_rune::{Field, Input, Label, Size, Theme};
use rune::{El, Span, TextEdit, col, rich, row};

use super::Demos;

fn weight(style: rune::TextStyle, weight: f32) -> rune::TextStyle {
    rune::TextStyle { weight, ..style }
}

pub struct State {
    basic: TextEdit,
    with_label: TextEdit,
    error_string: TextEdit,
    error_object: TextEdit,
    sizes: [TextEdit; 4],
    disabled: TextEdit,
    optional: TextEdit,
    tooltip: TextEdit,
    node_label: TextEdit,
    on_change: TextEdit,
    on_value_change: TextEdit,
    bare: TextEdit,
    error_no_label: [TextEdit; 2],
    types: [TextEdit; 4],
    pmi: [TextEdit; 2],
    error_content: TextEdit,
}

impl Default for State {
    fn default() -> State {
        State {
            basic: TextEdit::default(),
            with_label: TextEdit::default(),
            error_string: TextEdit::new("invalid-email"),
            error_object: TextEdit::new("short").secure(),
            sizes: Default::default(),
            disabled: TextEdit::default(),
            optional: TextEdit::default(),
            tooltip: TextEdit::default(),
            node_label: TextEdit::default(),
            on_change: TextEdit::default(),
            on_value_change: TextEdit::default(),
            bare: TextEdit::default(),
            error_no_label: [TextEdit::new("not a host"), TextEdit::new("missing-slash")],
            types: Default::default(),
            pmi: Default::default(),
            error_content: TextEdit::default(),
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.input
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

fn rich_label(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let start = before.len();
    let end = start + strong.len();
    let full = format!("{before}{strong}{after}");
    let style = weight(BASE, 500.0);
    rich(full, vec![Span::new(start, end).weight(700.0)])
        .font(style)
        .color(k.text_default)
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.input;
    let mut out: Demos = Vec::new();

    // 0 Basic
    let control = Input::new(&page.basic)
        .placeholder("you@example.com")
        .label("Email")
        .on_edit(|s| &mut state(s).basic)
        .build(k);
    out.push(("Basic", Field::new("Email", control).description("We'll never share your email").build(k)));

    // 1 With Label
    let control = Input::new(&page.with_label)
        .placeholder("Choose a username")
        .label("Username")
        .on_edit(|s| &mut state(s).with_label)
        .build(k);
    out.push((
        "With Label",
        Field::new("Username", control).description("3-20 characters, alphanumeric only").build(k),
    ));

    // 2 Error String
    let control = Input::new(&page.error_string)
        .placeholder("you@example.com")
        .label("Email")
        .invalid(true)
        .read_only(true)
        .on_edit(|s| &mut state(s).error_string)
        .build(k);
    out.push(("Error String", Field::new("Email", control).error("Please enter a valid email address").build(k)));

    // 3 Error Object
    let control = Input::new(&page.error_object)
        .label("Password")
        .invalid(true)
        .read_only(true)
        .on_edit(|s| &mut state(s).error_object)
        .build(k);
    out.push(("Error Object", Field::new("Password", control).build(k)));

    // 4 Sizes
    let labels = ["Extra Small", "Small", "Base", "Large"];
    let placeholders = ["Extra small input", "Small input", "Base input (default)", "Large input"];
    let sizes = [Size::Xs, Size::Sm, Size::Base, Size::Lg];
    let controls: Vec<El> = sizes
        .iter()
        .enumerate()
        .map(|(i, &size)| {
            let edit = &page.sizes[i];
            let input = match i {
                0 => Input::new(edit).on_edit(|s| &mut state(s).sizes[0]),
                1 => Input::new(edit).on_edit(|s| &mut state(s).sizes[1]),
                2 => Input::new(edit).on_edit(|s| &mut state(s).sizes[2]),
                _ => Input::new(edit).on_edit(|s| &mut state(s).sizes[3]),
            };
            input.placeholder(placeholders[i]).label(labels[i]).size(size).build(k)
        })
        .collect();
    let fields: Vec<El> = controls.into_iter().enumerate().map(|(i, c)| Field::new(labels[i], c).build(k)).collect();
    out.push(("Sizes", col().w_fit().gap(16.0).children(fields)));

    // 5 Disabled
    let control = Input::new(&page.disabled)
        .placeholder("Cannot edit")
        .label("Disabled field")
        .disabled(true)
        .on_edit(|s| &mut state(s).disabled)
        .build(k);
    out.push(("Disabled", Field::new("Disabled field", control).build(k)));

    // 6 Optional Field
    let control = Input::new(&page.optional)
        .placeholder("+1 (555) 000-0000")
        .label("Phone Number")
        .on_edit(|s| &mut state(s).optional)
        .build(k);
    out.push(("Optional Field", Field::new("Phone Number", control).required(false).build(k)));

    // 7 Label Tooltip
    let control = Input::new(&page.tooltip)
        .placeholder("sk_live_...")
        .label("API Key")
        .on_edit(|s| &mut state(s).tooltip)
        .build(k);
    out.push((
        "Label Tooltip",
        Field::new("API Key", control)
            .label_tooltip(&s.ui, layer, "input-label-tooltip", "Find this in your dashboard under Settings > API Keys")
            .build(k),
    ));

    // 8 React Node Label
    let control = Input::new(&page.node_label)
        .placeholder("billing@company.com")
        .label("Email for billing")
        .on_edit(|s| &mut state(s).node_label)
        .build(k);
    let l = row().items_center().gap(4.0).child(rich_label("Email for ", "billing", "", k));
    out.push(("React Node Label", Field::with_label(Label::new("").content(l), control).build(k)));

    // 9 Controlled onChange
    let desc = if page.on_change.text.is_empty() {
        "Uses e.target.value".to_owned()
    } else {
        format!("Value: {}", page.on_change.text)
    };
    let control = Input::new(&page.on_change)
        .placeholder("Type something...")
        .label("With onChange")
        .on_edit(|s| &mut state(s).on_change)
        .on_change(|_: &mut crate::State, _| {})
        .build(k);
    out.push(("Controlled (onChange)", Field::new("With onChange", control).description(desc).build(k)));

    // 10 Controlled onValueChange
    let desc = if page.on_value_change.text.is_empty() {
        "Receives the value directly".to_owned()
    } else {
        format!("Value: {}", page.on_value_change.text)
    };
    let control = Input::new(&page.on_value_change)
        .placeholder("Type something...")
        .label("With onValueChange")
        .on_edit(|s| &mut state(s).on_value_change)
        .on_change(|_: &mut crate::State, _| {})
        .build(k);
    out.push(("Controlled (onValueChange)", Field::new("With onValueChange", control).description(desc).build(k)));

    // 11 Bare
    let control = Input::new(&page.bare)
        .placeholder("Search...")
        .label("Search products")
        .on_edit(|s| &mut state(s).bare)
        .build(k);
    out.push(("Bare", control));

    // 12 Error Without Label
    let first = Input::new(&page.error_no_label[0])
        .placeholder("example.com")
        .label("Hostname")
        .invalid(true)
        .read_only(true)
        .on_edit(|s| &mut state(s).error_no_label[0])
        .build(k);
    let second = Input::new(&page.error_no_label[1])
        .placeholder("/api/v1/users")
        .label("Path")
        .invalid(true)
        .read_only(true)
        .on_edit(|s| &mut state(s).error_no_label[1])
        .build(k);
    out.push((
        "Error Without Label",
        col()
            .w_fit()
            .gap(16.0)
            .child(Field::new("", first).error("Please enter a valid hostname").build(k))
            .child(Field::new("", second).error("Path must start with /").build(k)),
    ));

    // 13 Types
    let types = [
        ("Email", "you@example.com"),
        ("Password", "••••••••"),
        ("Age", "18"),
        ("Phone", "+1 (555) 000-0000"),
    ];
    let type_fields: Vec<El> = types
        .iter()
        .enumerate()
        .map(|(i, (name, ph))| {
            let edit = &page.types[i];
            let input = match i {
                0 => Input::new(edit).on_edit(|s| &mut state(s).types[0]),
                1 => Input::new(edit).on_edit(|s| &mut state(s).types[1]),
                2 => Input::new(edit).on_edit(|s| &mut state(s).types[2]),
                _ => Input::new(edit).on_edit(|s| &mut state(s).types[3]),
            };
            let c = input.placeholder(*ph).label(*name).build(k);
            Field::new(*name, c).build(k)
        })
        .collect();
    out.push(("Types", col().w_fit().gap(16.0).children(type_fields)));

    // 14 Password Manager Ignore
    let p1 = Input::new(&page.pmi[0])
        .placeholder("sk_live_...")
        .label("API Key (default)")
        .on_edit(|s| &mut state(s).pmi[0])
        .build(k);
    let p2 = Input::new(&page.pmi[1])
        .placeholder("sk_live_...")
        .label("API Key (passwordManagerIgnore)")
        .on_edit(|s| &mut state(s).pmi[1])
        .build(k);
    out.push((
        "Password Manager Ignore",
        col()
            .w_fit()
            .gap(16.0)
            .child(Field::new("API Key (default)", p1).build(k))
            .child(Field::new("API Key (passwordManagerIgnore)", p2).build(k)),
    ));

    // 15 Error Content
    let content = Input::new(&page.error_content)
        .label("Email")
        .placeholder("you@example.com")
        .error(message("Please enter a valid ", "email", " address.", k))
        .on_edit(|s| &mut state(s).error_content)
        .build(k);
    let content = Field::new("Email", content).build(k);
    out.push(("Error Content", col().w(320.0).child(content)));

    // A field fills its parent, so each demo hugs its content, as the stage did before.
    out.into_iter().map(|(name, demo)| (name, col().w_fit().child(demo))).collect()
}
