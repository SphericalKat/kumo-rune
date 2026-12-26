use kumo_rune::type_::{BASE, SM};
use kumo_rune::{Button, Input, Label, Size, Theme, Tooltip, Ui, focus_from_label, icons};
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

fn label(
    ui: &Ui,
    key: &str,
    text: &str,
    optional: bool,
    tooltip: Option<&str>,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let mut l = Label::new(text);
    if optional {
        l = l.optional();
    }
    if let Some(tip) = tooltip {
        let button = Button::icon_only(&icons::INFO, "More information")
            .ghost()
            .size(Size::Xs)
            .icon_size(14.0)
            .build(k);
        l = l.trailing(Tooltip::new(ui, key, tip).build(button, k, layer));
    }
    l.build(k).unselectable()
}

fn field(label: Option<El>, control: El, under: Option<El>) -> El {
    let label = label.map(|l| focus_from_label(l, &control));
    col().gap(8.0).children(label).child(control).children(under)
}

fn note(text: &str, k: &Theme) -> El {
    rune::text(text).font(SM.lh(13.0 * 1.375)).color(k.text_subtle).wrap()
}

fn error(text: &str, k: &Theme) -> El {
    rune::text(text).font(SM.lh(13.0 * 1.375)).color(k.text_danger).wrap()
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
    out.push((
        "Basic",
        field(
            Some(label(&s.ui, "input-label", "Email", false, None, k, layer)),
            control,
            Some(note("We'll never share your email", k)),
        ),
    ));

    // 1 With Label
    let control = Input::new(&page.with_label)
        .placeholder("Choose a username")
        .label("Username")
        .on_edit(|s| &mut state(s).with_label)
        .build(k);
    out.push((
        "With Label",
        field(
            Some(label(&s.ui, "input-label", "Username", false, None, k, layer)),
            control,
            Some(note("3-20 characters, alphanumeric only", k)),
        ),
    ));

    // 2 Error String
    let control = Input::new(&page.error_string)
        .placeholder("you@example.com")
        .label("Email")
        .invalid(true)
        .read_only(true)
        .on_edit(|s| &mut state(s).error_string)
        .build(k);
    out.push((
        "Error String",
        field(
            Some(label(&s.ui, "input-label", "Email", false, None, k, layer)),
            control,
            Some(error("Please enter a valid email address", k)),
        ),
    ));

    // 3 Error Object
    let control = Input::new(&page.error_object)
        .label("Password")
        .invalid(true)
        .read_only(true)
        .on_edit(|s| &mut state(s).error_object)
        .build(k);
    out.push((
        "Error Object",
        field(Some(label(&s.ui, "input-label", "Password", false, None, k, layer)), control, None),
    ));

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
    let fields: Vec<El> = controls
        .into_iter()
        .enumerate()
        .map(|(i, c)| field(Some(label(&s.ui, "input-label", labels[i], false, None, k, layer)), c, None))
        .collect();
    out.push(("Sizes", col().w_fit().gap(16.0).children(fields)));

    // 5 Disabled
    let control = Input::new(&page.disabled)
        .placeholder("Cannot edit")
        .label("Disabled field")
        .disabled(true)
        .on_edit(|s| &mut state(s).disabled)
        .build(k);
    out.push((
        "Disabled",
        field(Some(label(&s.ui, "input-label", "Disabled field", false, None, k, layer)), control, None),
    ));

    // 6 Optional Field
    let control = Input::new(&page.optional)
        .placeholder("+1 (555) 000-0000")
        .label("Phone Number")
        .on_edit(|s| &mut state(s).optional)
        .build(k);
    out.push((
        "Optional Field",
        field(Some(label(&s.ui, "input-label", "Phone Number", true, None, k, layer)), control, None),
    ));

    // 7 Label Tooltip
    let control = Input::new(&page.tooltip)
        .placeholder("sk_live_...")
        .label("API Key")
        .on_edit(|s| &mut state(s).tooltip)
        .build(k);
    out.push((
        "Label Tooltip",
        field(
            Some(label(
                &s.ui,
                "input-label-tooltip",
                "API Key",
                false,
                Some("Find this in your dashboard under Settings > API Keys"),
                k,
                layer,
            )),
            control,
            None,
        ),
    ));

    // 8 React Node Label
    let control = Input::new(&page.node_label)
        .placeholder("billing@company.com")
        .label("Email for billing")
        .on_edit(|s| &mut state(s).node_label)
        .build(k);
    let l = row().items_center().gap(4.0).child(rich_label("Email for ", "billing", "", k));
    out.push(("React Node Label", field(Some(l), control, None)));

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
    out.push((
        "Controlled (onChange)",
        field(Some(label(&s.ui, "input-label", "With onChange", false, None, k, layer)), control, Some(note(&desc, k))),
    ));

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
    out.push((
        "Controlled (onValueChange)",
        field(
            Some(label(&s.ui, "input-label", "With onValueChange", false, None, k, layer)),
            control,
            Some(note(&desc, k)),
        ),
    ));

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
            .child(field(None, first, Some(error("Please enter a valid hostname", k))))
            .child(field(None, second, Some(error("Path must start with /", k)))),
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
            field(Some(label(&s.ui, "input-label", name, false, None, k, layer)), c, None)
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
            .child(field(Some(label(&s.ui, "input-label", "API Key (default)", false, None, k, layer)), p1, None))
            .child(field(
                Some(label(&s.ui, "input-label", "API Key (passwordManagerIgnore)", false, None, k, layer)),
                p2,
                None,
            )),
    ));

    // 15 Error Content
    let content = Input::new(&page.error_content)
        .label("Email")
        .placeholder("you@example.com")
        .error(message("Please enter a valid ", "email", " address.", k))
        .on_edit(|s| &mut state(s).error_content)
        .build(k);
    let content = field(Some(label(&s.ui, "input-label", "Email", false, None, k, layer)), content, None);
    out.push(("Error Content", col().w(320.0).child(content)));

    out
}
