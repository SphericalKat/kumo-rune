use kumo_rune::type_::SM;
use kumo_rune::{Button, SensitiveInput, Size, Text, Theme};
use rune::{El, Span, TextEdit, col, rich, row};

use super::Demos;

pub struct State {
    api_key: TextEdit,
    api_revealed: bool,
    sizes: [TextEdit; 4],
    size_revealed: [bool; 4],
    controlled: TextEdit,
    controlled_revealed: bool,
    serial: u64,
    error_key: TextEdit,
    error_revealed: bool,
    disabled_key: TextEdit,
    disabled_revealed: bool,
    readonly_key: TextEdit,
    readonly_revealed: bool,
    described_key: TextEdit,
    described_revealed: bool,
    placeholder_key: TextEdit,
    placeholder_revealed: bool,
    error_content_key: TextEdit,
    error_content_revealed: bool,
}

impl Default for State {
    fn default() -> State {
        let secret = || TextEdit::new("secret-api-key-123");
        State {
            api_key: TextEdit::new("sk_live_abc123xyz789"),
            api_revealed: false,
            sizes: [secret(), secret(), secret(), secret()],
            size_revealed: [false; 4],
            controlled: TextEdit::new("my-secret-value"),
            controlled_revealed: false,
            serial: 1_750_000_000_000,
            error_key: TextEdit::new("invalid-key"),
            error_revealed: false,
            disabled_key: TextEdit::new("cannot-edit"),
            disabled_revealed: false,
            readonly_key: TextEdit::new("view-only-secret-key"),
            readonly_revealed: false,
            described_key: TextEdit::new("my-secret-value"),
            described_revealed: false,
            placeholder_key: TextEdit::default(),
            placeholder_revealed: false,
            error_content_key: TextEdit::new("invalid-key"),
            error_content_revealed: false,
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.sensitive_input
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

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.sensitive_input;
    let hero = col().w(320.0).child(
        SensitiveInput::new(&s.ui, "api-key", &page.api_key, page.api_revealed)
            .label("API Key")
            .on_reveal(|s: &mut crate::State, on| state(s).api_revealed = on)
            .on_edit(|s| &mut state(s).api_key)
            .build(k),
    );
    let sizes: [(&str, Size); 4] = [("xs", Size::Xs), ("sm", Size::Sm), ("base", Size::Base), ("lg", Size::Lg)];
    let sizes = col().gap(16.0).children(sizes.iter().enumerate().map(|(i, (name, size))| {
        row().items_center().gap(8.0).child(Text::new(*name).size(Size::Sm).secondary().build(k).w(48.0)).child(
            SensitiveInput::new(&s.ui, format!("size-{name}"), &page.sizes[i], page.size_revealed[i])
                .label(format!("{name} size"))
                .size(*size)
                .on_reveal(move |s: &mut crate::State, on| state(s).size_revealed[i] = on)
                .on_edit(move |s| &mut state(s).sizes[i])
                .build(k),
        )
    }));
    let controlled = col()
        .w(320.0)
        .gap(16.0)
        .child(
            SensitiveInput::new(&s.ui, "controlled", &page.controlled, page.controlled_revealed)
                .label("Controlled Secret")
                .on_reveal(|s: &mut crate::State, on| state(s).controlled_revealed = on)
                .on_edit(|s| &mut state(s).controlled)
                .build(k),
        )
        .child(
            row().h(18.57).items_start().child(Text::new("Current value: ").size(Size::Sm).secondary().build(k)).child(
                row()
                    .h(19.0)
                    .mt(0.5)
                    .px(6.0)
                    .items_center()
                    .radius(4.0)
                    .fill(k.base)
                    .border(1.0, k.hairline)
                    .border_layout()
                    .child(kumo_rune::say(
                        page.controlled.text.clone(),
                        rune::TextStyle::new(11.375, 400.0).lh(16.25).mono(),
                        k.text_default,
                    )),
            ),
        )
        .child(
            row().gap(8.0).children([
                Button::new("Change value")
                    .primary()
                    .size(Size::Sm)
                    .on_press(|s: &mut crate::State| {
                        let page = state(s);
                        page.serial += 1;
                        page.controlled = TextEdit::new(format!("new-secret-{}", page.serial));
                    })
                    .build(k),
                Button::new("Clear")
                    .size(Size::Sm)
                    .on_press(|s: &mut crate::State| state(s).controlled = TextEdit::default())
                    .build(k),
            ]),
        );
    let states = col()
        .w(320.0)
        .gap(16.0)
        .child(
            SensitiveInput::new(&s.ui, "error-key", &page.error_key, page.error_revealed)
                .label("Error State")
                .error("This API key is not valid")
                .on_reveal(|s: &mut crate::State, on| state(s).error_revealed = on)
                .on_edit(|s| &mut state(s).error_key)
                .build(k),
        )
        .child(
            SensitiveInput::new(&s.ui, "disabled-key", &page.disabled_key, page.disabled_revealed)
                .label("Disabled")
                .disabled(true)
                .on_reveal(|s: &mut crate::State, on| state(s).disabled_revealed = on)
                .on_edit(|s| &mut state(s).disabled_key)
                .build(k),
        )
        .child(
            SensitiveInput::new(&s.ui, "readonly-key", &page.readonly_key, page.readonly_revealed)
                .label("Read-only")
                .read_only(true)
                .on_reveal(|s: &mut crate::State, on| state(s).readonly_revealed = on)
                .on_edit(|s| &mut state(s).readonly_key)
                .build(k),
        )
        .child(
            SensitiveInput::new(&s.ui, "described-key", &page.described_key, page.described_revealed)
                .label("With Description")
                .description("Keep this value secure and don't share it")
                .on_reveal(|s: &mut crate::State, on| state(s).described_revealed = on)
                .on_edit(|s| &mut state(s).described_key)
                .build(k),
        );
    let placeholder = col().w(320.0).child(
        SensitiveInput::new(&s.ui, "placeholder-key", &page.placeholder_key, page.placeholder_revealed)
            .label("API Key")
            .placeholder("sk_live_…")
            .label_tooltip(&mut *layer, "Used to authenticate API requests.")
            .on_reveal(|s: &mut crate::State, on| state(s).placeholder_revealed = on)
            .on_edit(|s| &mut state(s).placeholder_key)
            .build(k),
    );
    let error_content = col().w(320.0).child(
        SensitiveInput::new(
            &s.ui,
            "error-content-key",
            &page.error_content_key,
            page.error_content_revealed,
        )
        .label("API Key")
        .error(message("This ", "API key", " is not valid.", k))
        .on_reveal(|s: &mut crate::State, on| state(s).error_content_revealed = on)
        .on_edit(|s| &mut state(s).error_content_key)
        .build(k),
    );
    vec![
        ("Default", hero),
        ("Sizes", sizes),
        ("Controlled", controlled),
        ("States", states),
        ("Placeholder and Tooltip", placeholder),
        ("Error Content", error_content),
    ]
}
