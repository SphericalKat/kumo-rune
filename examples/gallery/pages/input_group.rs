use kumo_rune::type_::SM;
use kumo_rune::{Button, ButtonVariant, Field, InputGroup, Label, Loader, Size, Theme, Tooltip, Ui, focus_from_label, icons};
use rune::{El, Side, Span, TextEdit, col, el, rich};

use super::Demos;

pub struct State {
    value: TextEdit,
    icons: TextEdit,
    text: [TextEdit; 3],
    show: bool,
    pw_secure: TextEdit,
    pw_plain: TextEdit,
    search: TextEdit,
    tooltip: TextEdit,
    kbd: TextEdit,
    loading: TextEdit,
    suffix: [TextEdit; 2],
    sizes: [TextEdit; 4],
    states_show: bool,
    states_error: TextEdit,
    states_disabled: TextEdit,
    states_optional: TextEdit,
    states_desc: TextEdit,
    error_content: TextEdit,
    error_extra: [TextEdit; 7],
}

impl Default for State {
    fn default() -> State {
        State {
            value: TextEdit::new("kumo"),
            icons: TextEdit::default(),
            text: Default::default(),
            show: false,
            pw_secure: TextEdit::new("password").secure(),
            pw_plain: TextEdit::new("password"),
            search: TextEdit::new("search"),
            tooltip: TextEdit::default(),
            kbd: TextEdit::default(),
            loading: TextEdit::new("kumo"),
            suffix: [TextEdit::new("kumo"), TextEdit::new("kumo")],
            sizes: Default::default(),
            states_show: false,
            states_error: TextEdit::new("invalid-email"),
            states_disabled: TextEdit::default(),
            states_optional: TextEdit::default(),
            states_desc: TextEdit::default(),
            error_extra: Default::default(),
            error_content: TextEdit::default(),
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.input_group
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
    let style = SM.lh(13.0 * 1.375);
    rune::text(text).font(style).color(k.text_subtle).wrap()
}

fn error(text: &str, k: &Theme) -> El {
    let style = SM.lh(13.0 * 1.375);
    rune::text(text).font(style).color(k.text_danger).wrap()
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

fn kbd(keys: &str, k: &Theme) -> El {
    let style = rune::TextStyle::new(12.25, 400.0).lh(18.375).mono();
    el()
        .px(6.0)
        .py(2.0)
        .radius(4.0)
        .fill(k.control)
        .child(rune::text(keys).font(style).color(k.text_subtle))
}

fn icon_button(icon: impl Into<rune::IconSource>, name: &str, k: &Theme) -> Button {
    Button::icon_only(icon, name)
        .ghost()
        .size(Size::Sm)
        .icon_size(18.0)
        .ink(k.text_subtle)
        .focus_ring(1.5, k.focus.alpha(k.focus.a * 0.5))
        .with(|e| e.layer_opacity(1.0))
}

/// A name that is checked 1.5 seconds after the last change. The home page shows it too.
pub fn subdomain(
    ui: &Ui,
    key: &'static str,
    edit: &TextEdit,
    access: impl for<'a> Fn(&'a mut crate::State) -> &'a mut TextEdit + Copy + 'static,
    k: &'static Theme,
) -> El {
    let mut group = InputGroup::new(edit).with(|e| e.max_len(20)).label("Subdomain").suffix(".workers.dev").ui(ui).on_edit(access).on_change(
        move |s: &mut crate::State, tx| {
            let empty = access(s).text.is_empty();
            s.ui.set_flag(key, !empty);
            if !empty {
                s.ui.after_flag(key, false, 1.5, tx);
            }
        },
    );
    if !edit.text.is_empty() {
        group = if ui.flag(key) {
            group.end(Loader::new().size_points(18.0).color(k.text_subtle).build(k))
        } else {
            group.end_icon(&icons::CHECK_CIRCLE_DUOTONE, k.text_success)
        };
    }
    el().w(288.0).child(group.build(k))
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.input_group;
    let mut out: Demos = Vec::new();

    // 0 InputGroup
    out.push(("Input Group", subdomain(&s.ui, "group-loading", &page.value, |s| &mut state(s).value, k)));

    // 1 Icons
    let group = InputGroup::new(&page.icons)
        .label("Link")
        .placeholder("Paste a link...")
        .start_icon(&icons::LINK, k)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).icons)
        .build(k);
    out.push(("Icons", el().w(256.0).child(group)));

    // 2 Text
    let g1 = InputGroup::new(&page.text[0])
        .label("Username")
        .placeholder("username")
        .start_text("@", k)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).text[0])
        .build(k);
    let g2 = InputGroup::new(&page.text[1])
        .label("Email")
        .placeholder("email")
        .end_text("@example.com", k)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).text[1])
        .build(k);
    let g3 = InputGroup::new(&page.text[2])
        .label("API path")
        .placeholder("endpoint")
        .start_text("/api/", k)
        .end_text(".json", k)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).text[2])
        .build(k);
    out.push(("Text", col().w(256.0).gap(16.0).child(g1).child(g2).child(g3)));

    // 3 Buttons
    let show = page.show;
    let eye = Button::icon_only(
        if show { &icons::EYE_SLASH } else { &icons::EYE },
        if show { "Hide password" } else { "Show password" },
    )
    .ink(k.text_subtle)
    .on_press(|s: &mut crate::State| state(s).show = !state(s).show);
    let edit = if show { &page.pw_plain } else { &page.pw_secure };
    let g1 = InputGroup::new(edit)
        .label("Password")
        .end_button(eye)
        .ui(&s.ui)
        .on_edit(|s| {
            if state(s).show {
                &mut state(s).pw_plain
            } else {
                &mut state(s).pw_secure
            }
        })
        .build(k);
    let clear = Button::icon_only(&icons::X, "Clear search").on_press(|s: &mut crate::State| {
        state(s).search.clear();
    });
    let search = Button::new("Search").variant(ButtonVariant::Secondary).on_press(|_: &mut crate::State| {});
    let mut g2 = InputGroup::new(&page.search)
        .label("Search")
        .placeholder("Search")
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).search)
        .button(search);
    if !page.search.text.is_empty() {
        g2 = g2.end_button(clear);
    }
    let g2 = g2.build(k);
    out.push(("Buttons", col().w(256.0).gap(16.0).child(g1).child(g2)));

    // 4 Tooltip Button
    let button = icon_button(&icons::QUESTION, "Query language help", k).build(k);
    let trigger = Tooltip::new(&s.ui, "group-tooltip", "Query language help").side(Side::Bottom).build(button, k, layer);
    let group = InputGroup::new(&page.tooltip)
        .label("Search")
        .placeholder("Search with query language...")
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .end_action(trigger)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).tooltip)
        .build(k);
    out.push(("Tooltip Button", el().w(288.0).child(group)));

    // 5 Kbd
    let group = InputGroup::new(&page.kbd)
        .label("Search")
        .placeholder("Search...")
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .end(kbd("⌘K", k))
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).kbd)
        .build(k);
    out.push(("Kbd", el().w(256.0).child(group)));

    // 6 Loading
    let group = InputGroup::new(&page.loading)
        .label("kumo")
        .end(Loader::new().size_points(18.0).color(k.text_subtle).build(k))
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).loading)
        .build(k);
    out.push(("Loading", el().w(256.0).child(group)));

    // 7 Suffix
    let ok = InputGroup::new(&page.suffix[0])
        .label("Subdomain")
        .suffix(".workers.dev").with(|e| e.max_len(20))
        .end_icon(&icons::CHECK_CIRCLE_DUOTONE, k.text_success)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).suffix[0])
        .build(k);
    let bad = InputGroup::new(&page.suffix[1])
        .label("Subdomain")
        .invalid(true)
        .suffix(".workers.dev").with(|e| e.max_len(20))
        .end_icon(&icons::X_CIRCLE_DUOTONE, k.text_danger)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).suffix[1])
        .build(k);
    let f1 = field(
        Some(label(&s.ui, "group-label", "Subdomain", false, None, k, layer)),
        ok,
        None,
    );
    let f2 = field(
        Some(label(&s.ui, "group-label", "Subdomain", false, None, k, layer)),
        bad,
        Some(error("This subdomain is unavailable", k)),
    );
    out.push(("Suffix", col().w(288.0).gap(16.0).child(f1).child(f2)));

    // 8 Sizes
    let names = ["Extra Small", "Small", "Base (default)", "Large"];
    let placeholders = ["Extra small input", "Small input", "Base input", "Large input"];
    let sizes = [Size::Xs, Size::Sm, Size::Base, Size::Lg];
    let size_fields: Vec<El> = sizes
        .iter()
        .enumerate()
        .map(|(i, &size)| {
            let edit = &page.sizes[i];
            let help = Button::icon_only(&icons::QUESTION, "Help").ink(k.text_subtle);
            let group = match i {
                0 => InputGroup::new(edit).on_edit(|s| &mut state(s).sizes[0]),
                1 => InputGroup::new(edit).on_edit(|s| &mut state(s).sizes[1]),
                2 => InputGroup::new(edit).on_edit(|s| &mut state(s).sizes[2]),
                _ => InputGroup::new(edit).on_edit(|s| &mut state(s).sizes[3]),
            };
            let g = group
                .label(names[i])
                .placeholder(placeholders[i])
                .size(size)
                .start_icon(&icons::MAGNIFYING_GLASS, k)
                .end_button(help)
                .ui(&s.ui)
                .build(k);
            field(Some(label(&s.ui, "group-label", names[i], false, None, k, layer)), g, None)
        })
        .collect();
    out.push(("Sizes", col().w(256.0).gap(16.0).children(size_fields)));

    // 9 States
    let err = InputGroup::new(&page.states_error)
        .label("Error State")
        .end_text("@example.com", k)
        .error("Please enter a valid email address")
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).states_error)
        .build(k);
    let err_field = field(Some(label(&s.ui, "group-label", "Error State", false, None, k, layer)), err, None);
    let disabled = InputGroup::new(&page.states_disabled)
        .label("Disabled")
        .placeholder("Search...")
        .disabled(true)
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .ui(&s.ui)
        .build(k);
    let disabled_field = field(
        Some(label(&s.ui, "group-label", "Disabled", false, None, k, layer)),
        disabled,
        None,
    );
    let optional = InputGroup::new(&page.states_optional)
        .label("Optional Field")
        .placeholder("0.00")
        .start_text("$", k)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).states_optional)
        .build(k);
    let optional_field = field(
        Some(label(&s.ui, "group-label", "Optional Field", true, None, k, layer)),
        optional,
        None,
    );
    let show = page.states_show;
    let eye = Button::icon_only(
        if show { &icons::EYE_SLASH } else { &icons::EYE },
        if show { "Hide password" } else { "Show password" },
    )
    .ink(k.text_subtle)
    .on_press(|s: &mut crate::State| state(s).states_show = !state(s).states_show);
    let desc = InputGroup::new(&page.states_desc)
        .label("With Description")
        .placeholder("Password")
        .end_button(eye)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).states_desc)
        .build(k);
    let desc_field = field(
        Some(label(
            &s.ui,
            "group-label-tooltip",
            "With Description",
            false,
            Some("Your password is stored securely"),
            k,
            layer,
        )),
        desc,
        Some(note("Must be at least 8 characters", k)),
    );
    out.push((
        "States",
        col()
            .w(256.0)
            .gap(16.0)
            .child(err_field)
            .child(disabled_field)
            .child(optional_field)
            .child(desc_field),
    ));

    // Error Content: the group draws the red ring and shows the message with a bold word under it.
    let content = InputGroup::new(&page.error_content)
        .placeholder("my-worker")
        .suffix(".workers.dev")
        .error(message("This ", "subdomain", " is unavailable.", k))
        .on_edit(|s| &mut state(s).error_content)
        .build(k);
    let content = Field::new("Worker subdomain", content).build(k);
    out.push(("Error Content", col().w(320.0).child(content)));

    // Error With Buttons: a group with its own buttons keeps grey edges and shows only the message, as Kumo does.
    let hybrid = InputGroup::new(&page.error_extra[0])
        .placeholder("name")
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .button(Button::new("Go"))
        .error("Enter a name")
        .on_edit(|s| &mut state(s).error_extra[0])
        .build(k);
    let individual = InputGroup::new(&page.error_extra[1])
        .placeholder("name")
        .button(Button::new("Go"))
        .error("Enter a name")
        .on_edit(|s| &mut state(s).error_extra[1])
        .build(k);
    out.push((
        "Error With Buttons",
        col()
            .w(320.0)
            .gap(16.0)
            .child(Field::new("Hybrid", hybrid).build(k))
            .child(Field::new("Individual", individual).build(k)),
    ));

    // Error Sizes: the message keeps the same size and gap at every size of the group.
    let sizes_error = [Size::Xs, Size::Sm, Size::Base, Size::Lg].into_iter().enumerate().map(|(i, size)| {
        let group = InputGroup::new(&page.error_extra[2 + i])
            .size(size)
            .placeholder("Bad value")
            .error("Bad value")
            .on_edit(move |s: &mut crate::State| &mut state(s).error_extra[2 + i])
            .build(k);
        Field::new(["Xs", "Sm", "Base", "Lg"][i], group).build(k)
    });
    out.push(("Error Sizes", col().w(320.0).gap(16.0).children(sizes_error)));

    // Error Without Label: the group keeps the message even without a label, as Input does.
    let no_label = InputGroup::new(&page.error_extra[6])
        .placeholder("my-worker")
        .error("This subdomain is unavailable")
        .on_edit(|s| &mut state(s).error_extra[6])
        .build(k);
    out.push(("Error Without Label", col().w(320.0).child(no_label)));

    out
}
