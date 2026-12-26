use kumo_rune::type_::{BASE, SM};
use kumo_rune::{Field, Input, Label, Size, Theme};
use rune::{El, Span, TextEdit, col, rich, row};

use super::Demos;

// code: Element Label
fn weight(style: rune::TextStyle, weight: f32) -> rune::TextStyle {
    rune::TextStyle { weight, ..style }
}
// end

pub struct State {
    // code: Basic
    basic: TextEdit,
    // end
    // code: With Label
    with_label: TextEdit,
    // end
    // code: Error String
    error_string: TextEdit,
    // end
    // code: Error Object
    error_object: TextEdit,
    // end
    // code: Sizes
    size_xs: TextEdit,
    size_sm: TextEdit,
    size_base: TextEdit,
    size_lg: TextEdit,
    // end
    // code: Disabled
    disabled: TextEdit,
    // end
    // code: Optional Field
    optional: TextEdit,
    // end
    // code: Label Tooltip
    tooltip: TextEdit,
    // end
    // code: Element Label
    node_label: TextEdit,
    // end
    // code: Controlled (onChange)
    on_change: TextEdit,
    // end
    // code: Controlled (onValueChange)
    on_value_change: TextEdit,
    // end
    // code: Bare
    bare: TextEdit,
    // end
    // code: Error Without Label
    hostname: TextEdit,
    path: TextEdit,
    // end
    // code: Types
    type_email: TextEdit,
    type_password: TextEdit,
    type_age: TextEdit,
    type_phone: TextEdit,
    // end
    // code: Password Manager Ignore
    pmi_default: TextEdit,
    pmi_ignore: TextEdit,
    // end
    // code: Error Content
    error_content: TextEdit,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            basic: TextEdit::default(),
            with_label: TextEdit::default(),
            error_string: TextEdit::new("invalid-email"),
            error_object: TextEdit::new("short").secure(),
            size_xs: TextEdit::default(),
            size_sm: TextEdit::default(),
            size_base: TextEdit::default(),
            size_lg: TextEdit::default(),
            disabled: TextEdit::default(),
            optional: TextEdit::default(),
            tooltip: TextEdit::default(),
            node_label: TextEdit::default(),
            on_change: TextEdit::default(),
            on_value_change: TextEdit::default(),
            bare: TextEdit::default(),
            hostname: TextEdit::new("not a host"),
            path: TextEdit::new("missing-slash"),
            type_email: TextEdit::default(),
            type_password: TextEdit::default(),
            type_age: TextEdit::default(),
            type_phone: TextEdit::default(),
            pmi_default: TextEdit::default(),
            pmi_ignore: TextEdit::default(),
            error_content: TextEdit::default(),
        }
    }
}

// code: Error Content
/// An error message with one word in bold, as the Kumo page writes it.
fn message(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let full = format!("{before}{strong}{after}");
    let start = before.len();
    rich(full, vec![Span::new(start, start + strong.len()).weight(700.0)])
        .font(SM.lh(13.0 * 1.375))
        .color(k.text_danger)
        .wrap()
}
// end

// code: Element Label
fn rich_label(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let start = before.len();
    let end = start + strong.len();
    let full = format!("{before}{strong}{after}");
    let style = weight(BASE, 500.0);
    rich(full, vec![Span::new(start, end).weight(700.0)])
        .font(style)
        .color(k.text_default)
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = Field::new(
        "Email",
        Input::new(&s.pages.input.basic)
            .placeholder("you@example.com")
            .label("Email")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.basic)
            .build(k),
    )
    .description("We'll never share your email")
    .build(k);
    // end

    // code: With Label
    let with_label = Field::new(
        "Username",
        Input::new(&s.pages.input.with_label)
            .placeholder("Choose a username")
            .label("Username")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.with_label)
            .build(k),
    )
    .description("3-20 characters, alphanumeric only")
    .build(k);
    // end

    // code: Error String
    let error_string = Field::new(
        "Email",
        Input::new(&s.pages.input.error_string)
            .placeholder("you@example.com")
            .label("Email")
            .invalid(true)
            .read_only(true)
            .on_edit(|s: &mut crate::State| &mut s.pages.input.error_string)
            .build(k),
    )
    .error("Please enter a valid email address")
    .build(k);
    // end

    // code: Error Object
    let error_object = Field::new(
        "Password",
        Input::new(&s.pages.input.error_object)
            .label("Password")
            .invalid(true)
            .read_only(true)
            .on_edit(|s: &mut crate::State| &mut s.pages.input.error_object)
            .build(k),
    )
    .build(k);
    // end

    // code: Sizes
    let xs = Input::new(&s.pages.input.size_xs)
        .placeholder("Extra small input")
        .label("Extra Small")
        .size(Size::Xs)
        .on_edit(|s: &mut crate::State| &mut s.pages.input.size_xs)
        .build(k);
    let sm = Input::new(&s.pages.input.size_sm)
        .placeholder("Small input")
        .label("Small")
        .size(Size::Sm)
        .on_edit(|s: &mut crate::State| &mut s.pages.input.size_sm)
        .build(k);
    let base = Input::new(&s.pages.input.size_base)
        .placeholder("Base input (default)")
        .label("Base")
        .size(Size::Base)
        .on_edit(|s: &mut crate::State| &mut s.pages.input.size_base)
        .build(k);
    let lg = Input::new(&s.pages.input.size_lg)
        .placeholder("Large input")
        .label("Large")
        .size(Size::Lg)
        .on_edit(|s: &mut crate::State| &mut s.pages.input.size_lg)
        .build(k);
    let sizes = col()
        .w_fit()
        .gap(16.0)
        .child(Field::new("Extra Small", xs).build(k))
        .child(Field::new("Small", sm).build(k))
        .child(Field::new("Base", base).build(k))
        .child(Field::new("Large", lg).build(k));
    // end

    // code: Disabled
    let disabled = Field::new(
        "Disabled field",
        Input::new(&s.pages.input.disabled)
            .placeholder("Cannot edit")
            .label("Disabled field")
            .disabled(true)
            .on_edit(|s: &mut crate::State| &mut s.pages.input.disabled)
            .build(k),
    )
    .build(k);
    // end

    // code: Optional Field
    let optional = Field::new(
        "Phone Number",
        Input::new(&s.pages.input.optional)
            .placeholder("+1 (555) 000-0000")
            .label("Phone Number")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.optional)
            .build(k),
    )
    .required(false)
    .build(k);
    // end

    // code: Label Tooltip
    let label_tooltip = Field::new(
        "API Key",
        Input::new(&s.pages.input.tooltip)
            .placeholder("sk_live_...")
            .label("API Key")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.tooltip)
            .build(k),
    )
    .label_tooltip(&s.ui, layer, "input-label-tooltip", "Find this in your dashboard under Settings > API Keys")
    .build(k);
    // end

    // code: Element Label
    let label_content = row().items_center().gap(4.0).child(rich_label("Email for ", "billing", "", k));
    let element_label = Field::with_label(
        Label::new("").content(label_content),
        Input::new(&s.pages.input.node_label)
            .placeholder("billing@company.com")
            .label("Email for billing")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.node_label)
            .build(k),
    )
    .build(k);
    // end

    // code: Controlled (onChange)
    let on_change_desc = if s.pages.input.on_change.text.is_empty() {
        "Uses e.target.value".to_owned()
    } else {
        format!("Value: {}", s.pages.input.on_change.text)
    };
    let on_change = Field::new(
        "With onChange",
        Input::new(&s.pages.input.on_change)
            .placeholder("Type something...")
            .label("With onChange")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.on_change)
            .on_change(|_: &mut crate::State, _| {})
            .build(k),
    )
    .description(on_change_desc)
    .build(k);
    // end

    // code: Controlled (onValueChange)
    let on_value_desc = if s.pages.input.on_value_change.text.is_empty() {
        "Receives the value directly".to_owned()
    } else {
        format!("Value: {}", s.pages.input.on_value_change.text)
    };
    let on_value_change = Field::new(
        "With onValueChange",
        Input::new(&s.pages.input.on_value_change)
            .placeholder("Type something...")
            .label("With onValueChange")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.on_value_change)
            .on_change(|_: &mut crate::State, _| {})
            .build(k),
    )
    .description(on_value_desc)
    .build(k);
    // end

    // code: Bare
    let bare = Input::new(&s.pages.input.bare)
        .placeholder("Search...")
        .label("Search products")
        .on_edit(|s: &mut crate::State| &mut s.pages.input.bare)
        .build(k);
    // end

    // code: Error Without Label
    let hostname = Field::new(
        "",
        Input::new(&s.pages.input.hostname)
            .placeholder("example.com")
            .label("Hostname")
            .invalid(true)
            .read_only(true)
            .on_edit(|s: &mut crate::State| &mut s.pages.input.hostname)
            .build(k),
    )
    .error("Please enter a valid hostname")
    .build(k);
    let path = Field::new(
        "",
        Input::new(&s.pages.input.path)
            .placeholder("/api/v1/users")
            .label("Path")
            .invalid(true)
            .read_only(true)
            .on_edit(|s: &mut crate::State| &mut s.pages.input.path)
            .build(k),
    )
    .error("Path must start with /")
    .build(k);
    let error_without_label = col().w_fit().gap(16.0).child(hostname).child(path);
    // end

    // code: Types
    let email = Field::new(
        "Email",
        Input::new(&s.pages.input.type_email)
            .placeholder("you@example.com")
            .label("Email")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.type_email)
            .build(k),
    )
    .build(k);
    let password = Field::new(
        "Password",
        Input::new(&s.pages.input.type_password)
            .placeholder("••••••••")
            .label("Password")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.type_password)
            .build(k),
    )
    .build(k);
    let age = Field::new(
        "Age",
        Input::new(&s.pages.input.type_age)
            .placeholder("18")
            .label("Age")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.type_age)
            .build(k),
    )
    .build(k);
    let phone = Field::new(
        "Phone",
        Input::new(&s.pages.input.type_phone)
            .placeholder("+1 (555) 000-0000")
            .label("Phone")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.type_phone)
            .build(k),
    )
    .build(k);
    let types = col().w_fit().gap(16.0).child(email).child(password).child(age).child(phone);
    // end

    // code: Password Manager Ignore
    let pmi_default = Field::new(
        "API Key (default)",
        Input::new(&s.pages.input.pmi_default)
            .placeholder("sk_live_...")
            .label("API Key (default)")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.pmi_default)
            .build(k),
    )
    .build(k);
    let pmi_ignore = Field::new(
        "API Key (passwordManagerIgnore)",
        Input::new(&s.pages.input.pmi_ignore)
            .placeholder("sk_live_...")
            .label("API Key (passwordManagerIgnore)")
            .on_edit(|s: &mut crate::State| &mut s.pages.input.pmi_ignore)
            .build(k),
    )
    .build(k);
    let pmi = col().w_fit().gap(16.0).child(pmi_default).child(pmi_ignore);
    // end

    // code: Error Content
    let error_content = col().w(320.0).child(
        Field::new(
            "Email",
            Input::new(&s.pages.input.error_content)
                .label("Email")
                .placeholder("you@example.com")
                .error(message("Please enter a valid ", "email", " address.", k))
                .on_edit(|s: &mut crate::State| &mut s.pages.input.error_content)
                .build(k),
        )
        .build(k),
    );
    // end

    vec![
        ("Basic", col().w_fit().child(basic)),
        ("With Label", col().w_fit().child(with_label)),
        ("Error String", col().w_fit().child(error_string)),
        ("Error Object", col().w_fit().child(error_object)),
        ("Sizes", col().w_fit().child(sizes)),
        ("Disabled", col().w_fit().child(disabled)),
        ("Optional Field", col().w_fit().child(optional)),
        ("Label Tooltip", col().w_fit().child(label_tooltip)),
        ("Element Label", col().w_fit().child(element_label)),
        ("Controlled (onChange)", col().w_fit().child(on_change)),
        ("Controlled (onValueChange)", col().w_fit().child(on_value_change)),
        ("Bare", col().w_fit().child(bare)),
        ("Error Without Label", col().w_fit().child(error_without_label)),
        ("Types", col().w_fit().child(types)),
        ("Password Manager Ignore", col().w_fit().child(pmi)),
        ("Error Content", col().w_fit().child(error_content)),
    ]
}
