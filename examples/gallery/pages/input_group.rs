use kumo_rune::type_::SM;
use kumo_rune::{Button, ButtonVariant, Field, InputGroup, Loader, Size, Theme, Tooltip, Ui, icons};
use rune::{El, Side, Span, TextEdit, col, el, rich};

use super::Demos;

pub struct State {
    // code: Input Group
    value: TextEdit,
    // end
    // code: Icons
    icons: TextEdit,
    // end
    // code: Text
    text: [TextEdit; 3],
    // end
    // code: Buttons
    show: bool,
    pw_secure: TextEdit,
    pw_plain: TextEdit,
    search: TextEdit,
    // end
    // code: Tooltip Button
    tooltip: TextEdit,
    // end
    // code: Kbd
    kbd: TextEdit,
    // end
    // code: Loading
    loading: TextEdit,
    // end
    // code: Suffix
    suffix: [TextEdit; 2],
    // end
    // code: Sizes
    sizes: [TextEdit; 4],
    // end
    // code: States
    states_show: bool,
    states_error: TextEdit,
    states_disabled: TextEdit,
    states_optional: TextEdit,
    states_desc: TextEdit,
    // end
    // code: Error Content
    error_content: TextEdit,
    // end
    // code: Error With Buttons | Error Sizes | Error Without Label
    error_extra: [TextEdit; 7],
    // end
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

// code: Kbd
fn kbd(keys: &str, k: &Theme) -> El {
    let style = rune::TextStyle::new(12.25, 400.0).lh(18.375).mono();
    el()
        .px(6.0)
        .py(2.0)
        .radius(4.0)
        .fill(k.control)
        .child(rune::text(keys).font(style).color(k.text_subtle))
}
// end

// code: Tooltip Button
fn icon_button(icon: impl Into<rune::IconSource>, name: &str, k: &Theme) -> Button {
    Button::icon_only(icon, name)
        .ghost()
        .size(Size::Sm)
        .icon_size(18.0)
        .ink(k.text_subtle)
        .focus_ring(1.5, k.focus.alpha(k.focus.a * 0.5))
        .with(|e| e.layer_opacity(1.0))
}
// end

// code: Input Group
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
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Input Group
    let input_group = subdomain(
        &s.ui,
        "group-loading",
        &s.pages.input_group.value,
        |s: &mut crate::State| &mut s.pages.input_group.value,
        k,
    );
    // end

    // code: Icons
    let icons_demo = el().w(256.0).child(
        InputGroup::new(&s.pages.input_group.icons)
            .label("Link")
            .placeholder("Paste a link...")
            .start_icon(&icons::LINK, k)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_group.icons)
            .build(k),
    );
    // end

    // code: Text
    let username = InputGroup::new(&s.pages.input_group.text[0])
        .label("Username")
        .placeholder("username")
        .start_text("@", k)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.text[0])
        .build(k);
    let email = InputGroup::new(&s.pages.input_group.text[1])
        .label("Email")
        .placeholder("email")
        .end_text("@example.com", k)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.text[1])
        .build(k);
    let api_path = InputGroup::new(&s.pages.input_group.text[2])
        .label("API path")
        .placeholder("endpoint")
        .start_text("/api/", k)
        .end_text(".json", k)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.text[2])
        .build(k);
    let text_demo = col().w(256.0).gap(16.0).child(username).child(email).child(api_path);
    // end

    // code: Buttons
    let show = s.pages.input_group.show;
    let eye = Button::icon_only(
        if show { &icons::EYE_SLASH } else { &icons::EYE },
        if show { "Hide password" } else { "Show password" },
    )
    .ink(k.text_subtle)
    .on_press(|s: &mut crate::State| s.pages.input_group.show = !s.pages.input_group.show);
    let edit = if show { &s.pages.input_group.pw_plain } else { &s.pages.input_group.pw_secure };
    let password = InputGroup::new(edit)
        .label("Password")
        .end_button(eye)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| {
            if s.pages.input_group.show {
                &mut s.pages.input_group.pw_plain
            } else {
                &mut s.pages.input_group.pw_secure
            }
        })
        .build(k);
    let clear = Button::icon_only(&icons::X, "Clear search").on_press(|s: &mut crate::State| {
        s.pages.input_group.search.clear();
    });
    let search_button = Button::new("Search").variant(ButtonVariant::Secondary).on_press(|_: &mut crate::State| {});
    let mut search = InputGroup::new(&s.pages.input_group.search)
        .label("Search")
        .placeholder("Search")
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.search)
        .button(search_button);
    if !s.pages.input_group.search.text.is_empty() {
        search = search.end_button(clear);
    }
    let search = search.build(k);
    let buttons_demo = col().w(256.0).gap(16.0).child(password).child(search);
    // end

    // code: Tooltip Button
    let button = icon_button(&icons::QUESTION, "Query language help", k).build(k);
    let trigger = Tooltip::new(&s.ui, "group-tooltip", "Query language help").side(Side::Bottom).build(button, k, layer);
    let tooltip = InputGroup::new(&s.pages.input_group.tooltip)
        .label("Search")
        .placeholder("Search with query language...")
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .end_action(trigger)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.tooltip)
        .build(k);
    let tooltip_demo = el().w(288.0).child(tooltip);
    // end

    // code: Kbd
    let kbd_group = InputGroup::new(&s.pages.input_group.kbd)
        .label("Search")
        .placeholder("Search...")
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .end(kbd("⌘K", k))
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.kbd)
        .build(k);
    let kbd_demo = el().w(256.0).child(kbd_group);
    // end

    // code: Loading
    let loading_group = InputGroup::new(&s.pages.input_group.loading)
        .label("kumo")
        .end(Loader::new().size_points(18.0).color(k.text_subtle).build(k))
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.loading)
        .build(k);
    let loading_demo = el().w(256.0).child(loading_group);
    // end

    // code: Suffix
    let ok = InputGroup::new(&s.pages.input_group.suffix[0])
        .label("Subdomain")
        .suffix(".workers.dev")
        .with(|e| e.max_len(20))
        .end_icon(&icons::CHECK_CIRCLE_DUOTONE, k.text_success)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.suffix[0])
        .build(k);
    let bad = InputGroup::new(&s.pages.input_group.suffix[1])
        .label("Subdomain")
        .invalid(true)
        .suffix(".workers.dev")
        .with(|e| e.max_len(20))
        .end_icon(&icons::X_CIRCLE_DUOTONE, k.text_danger)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.suffix[1])
        .build(k);
    let f1 = Field::new("Subdomain", ok).build(k);
    let f2 = Field::new("Subdomain", bad).error("This subdomain is unavailable").build(k);
    let suffix_demo = col().w(288.0).gap(16.0).child(f1).child(f2);
    // end

    // code: Sizes
    let sizes_demo = col()
        .w(256.0)
        .gap(16.0)
        .child(Field::new(
            "Extra Small",
            InputGroup::new(&s.pages.input_group.sizes[0])
                .label("Extra Small")
                .placeholder("Extra small input")
                .size(Size::Xs)
                .start_icon(&icons::MAGNIFYING_GLASS, k)
                .end_button(Button::icon_only(&icons::QUESTION, "Help").ink(k.text_subtle))
                .ui(&s.ui)
                .on_edit(|s: &mut crate::State| &mut s.pages.input_group.sizes[0])
                .build(k),
        ).build(k))
        .child(Field::new(
            "Small",
            InputGroup::new(&s.pages.input_group.sizes[1])
                .label("Small")
                .placeholder("Small input")
                .size(Size::Sm)
                .start_icon(&icons::MAGNIFYING_GLASS, k)
                .end_button(Button::icon_only(&icons::QUESTION, "Help").ink(k.text_subtle))
                .ui(&s.ui)
                .on_edit(|s: &mut crate::State| &mut s.pages.input_group.sizes[1])
                .build(k),
        ).build(k))
        .child(Field::new(
            "Base (default)",
            InputGroup::new(&s.pages.input_group.sizes[2])
                .label("Base (default)")
                .placeholder("Base input")
                .size(Size::Base)
                .start_icon(&icons::MAGNIFYING_GLASS, k)
                .end_button(Button::icon_only(&icons::QUESTION, "Help").ink(k.text_subtle))
                .ui(&s.ui)
                .on_edit(|s: &mut crate::State| &mut s.pages.input_group.sizes[2])
                .build(k),
        ).build(k))
        .child(Field::new(
            "Large",
            InputGroup::new(&s.pages.input_group.sizes[3])
                .label("Large")
                .placeholder("Large input")
                .size(Size::Lg)
                .start_icon(&icons::MAGNIFYING_GLASS, k)
                .end_button(Button::icon_only(&icons::QUESTION, "Help").ink(k.text_subtle))
                .ui(&s.ui)
                .on_edit(|s: &mut crate::State| &mut s.pages.input_group.sizes[3])
                .build(k),
        ).build(k));
    // end

    // code: States
    let error = InputGroup::new(&s.pages.input_group.states_error)
        .label("Error State")
        .end_text("@example.com", k)
        .error("Please enter a valid email address")
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.states_error)
        .build(k);
    let error_field = Field::new("Error State", error).build(k);
    let disabled = InputGroup::new(&s.pages.input_group.states_disabled)
        .label("Disabled")
        .placeholder("Search...")
        .disabled(true)
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .ui(&s.ui)
        .build(k);
    let disabled_field = Field::new("Disabled", disabled).build(k);
    let optional = InputGroup::new(&s.pages.input_group.states_optional)
        .label("Optional Field")
        .placeholder("0.00")
        .start_text("$", k)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.states_optional)
        .build(k);
    let optional_field = Field::new("Optional Field", optional).required(false).build(k);
    let show = s.pages.input_group.states_show;
    let eye = Button::icon_only(
        if show { &icons::EYE_SLASH } else { &icons::EYE },
        if show { "Hide password" } else { "Show password" },
    )
    .ink(k.text_subtle)
    .on_press(|s: &mut crate::State| s.pages.input_group.states_show = !s.pages.input_group.states_show);
    let desc = InputGroup::new(&s.pages.input_group.states_desc)
        .label("With Description")
        .placeholder("Password")
        .end_button(eye)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.states_desc)
        .build(k);
    let desc_field = Field::new("With Description", desc)
        .label_tooltip(&s.ui, layer, "group-label-tooltip", "Your password is stored securely")
        .description("Must be at least 8 characters")
        .build(k);
    let states_demo = col()
        .w(256.0)
        .gap(16.0)
        .child(error_field)
        .child(disabled_field)
        .child(optional_field)
        .child(desc_field);
    // end

    // Error Content: the group draws the red ring and shows the message with a bold word under it.
    // code: Error Content
    let content = InputGroup::new(&s.pages.input_group.error_content)
        .placeholder("my-worker")
        .suffix(".workers.dev")
        .error(message("This ", "subdomain", " is unavailable.", k))
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.error_content)
        .build(k);
    let content = Field::new("Worker subdomain", content).build(k);
    let error_content_demo = col().w(320.0).child(content);
    // end

    // Error With Buttons: a group with its own buttons keeps grey edges and shows only the message, as Kumo does.
    // code: Error With Buttons
    let hybrid = InputGroup::new(&s.pages.input_group.error_extra[0])
        .placeholder("name")
        .start_icon(&icons::MAGNIFYING_GLASS, k)
        .button(Button::new("Go"))
        .error("Enter a name")
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.error_extra[0])
        .build(k);
    let individual = InputGroup::new(&s.pages.input_group.error_extra[1])
        .placeholder("name")
        .button(Button::new("Go"))
        .error("Enter a name")
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.error_extra[1])
        .build(k);
    let error_buttons_demo = col()
        .w(320.0)
        .gap(16.0)
        .child(Field::new("Hybrid", hybrid).build(k))
        .child(Field::new("Individual", individual).build(k));
    // end

    // Error Sizes: the message keeps the same size and gap at every size of the group.
    // code: Error Sizes
    let error_sizes_demo = col()
        .w(320.0)
        .gap(16.0)
        .child(Field::new(
            "Xs",
            InputGroup::new(&s.pages.input_group.error_extra[2])
                .size(Size::Xs)
                .placeholder("Bad value")
                .error("Bad value")
                .on_edit(|s: &mut crate::State| &mut s.pages.input_group.error_extra[2])
                .build(k),
        ).build(k))
        .child(Field::new(
            "Sm",
            InputGroup::new(&s.pages.input_group.error_extra[3])
                .size(Size::Sm)
                .placeholder("Bad value")
                .error("Bad value")
                .on_edit(|s: &mut crate::State| &mut s.pages.input_group.error_extra[3])
                .build(k),
        ).build(k))
        .child(Field::new(
            "Base",
            InputGroup::new(&s.pages.input_group.error_extra[4])
                .size(Size::Base)
                .placeholder("Bad value")
                .error("Bad value")
                .on_edit(|s: &mut crate::State| &mut s.pages.input_group.error_extra[4])
                .build(k),
        ).build(k))
        .child(Field::new(
            "Lg",
            InputGroup::new(&s.pages.input_group.error_extra[5])
                .size(Size::Lg)
                .placeholder("Bad value")
                .error("Bad value")
                .on_edit(|s: &mut crate::State| &mut s.pages.input_group.error_extra[5])
                .build(k),
        ).build(k));
    // end

    // Error Without Label: the group keeps the message even without a label, as Input does.
    // code: Error Without Label
    let no_label = InputGroup::new(&s.pages.input_group.error_extra[6])
        .placeholder("my-worker")
        .error("This subdomain is unavailable")
        .on_edit(|s: &mut crate::State| &mut s.pages.input_group.error_extra[6])
        .build(k);
    let error_no_label_demo = col().w(320.0).child(no_label);
    // end

    // A field fills its parent, so each demo hugs its content, as the stage did before.
    vec![
        ("Input Group", input_group),
        ("Icons", icons_demo),
        ("Text", text_demo),
        ("Buttons", buttons_demo),
        ("Tooltip Button", tooltip_demo),
        ("Kbd", kbd_demo),
        ("Loading", loading_demo),
        ("Suffix", suffix_demo),
        ("Sizes", sizes_demo),
        ("States", states_demo),
        ("Error Content", error_content_demo),
        ("Error With Buttons", error_buttons_demo),
        ("Error Sizes", error_sizes_demo),
        ("Error Without Label", error_no_label_demo),
    ]
    .into_iter()
    .map(|(name, demo)| (name, col().w_fit().child(demo)))
    .collect()
}
