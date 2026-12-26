use kumo_rune::type_::SM;
use kumo_rune::{Button, SensitiveInput, Size, Text, Theme};
use rune::{El, Span, TextEdit, col, rich, row};

use super::Demos;

pub struct State {
    // code: Default
    api_key: TextEdit,
    api_revealed: bool,
    // end
    // code: Sizes
    sizes: [TextEdit; 4],
    size_revealed: [bool; 4],
    // end
    // code: Controlled
    controlled: TextEdit,
    controlled_revealed: bool,
    serial: u64,
    // end
    // code: States
    error_key: TextEdit,
    error_revealed: bool,
    disabled_key: TextEdit,
    disabled_revealed: bool,
    readonly_key: TextEdit,
    readonly_revealed: bool,
    described_key: TextEdit,
    described_revealed: bool,
    // end
    // code: Placeholder and Tooltip
    placeholder_key: TextEdit,
    placeholder_revealed: bool,
    // end
    // code: Error Content
    error_content_key: TextEdit,
    error_content_revealed: bool,
    // end
}

fn secret() -> TextEdit {
    TextEdit::new("secret-api-key-123")
}

impl Default for State {
    fn default() -> State {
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

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Default
    let hero = col().w(320.0).child(
        SensitiveInput::new(&s.ui, "api-key", &s.pages.sensitive_input.api_key, s.pages.sensitive_input.api_revealed)
            .label("API Key")
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.api_revealed = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.api_key)
            .build(k),
    );
    // end

    // code: Sizes
    let sizes = col().gap(16.0).children([
        row().items_center().gap(8.0).child(Text::new("xs").size(Size::Sm).secondary().build(k).w(48.0)).child(
            SensitiveInput::new(
                &s.ui,
                "size-xs",
                &s.pages.sensitive_input.sizes[0],
                s.pages.sensitive_input.size_revealed[0],
            )
            .label("xs size")
            .size(Size::Xs)
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.size_revealed[0] = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.sizes[0])
            .build(k),
        ),
        row().items_center().gap(8.0).child(Text::new("sm").size(Size::Sm).secondary().build(k).w(48.0)).child(
            SensitiveInput::new(
                &s.ui,
                "size-sm",
                &s.pages.sensitive_input.sizes[1],
                s.pages.sensitive_input.size_revealed[1],
            )
            .label("sm size")
            .size(Size::Sm)
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.size_revealed[1] = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.sizes[1])
            .build(k),
        ),
        row().items_center().gap(8.0).child(Text::new("base").size(Size::Sm).secondary().build(k).w(48.0)).child(
            SensitiveInput::new(
                &s.ui,
                "size-base",
                &s.pages.sensitive_input.sizes[2],
                s.pages.sensitive_input.size_revealed[2],
            )
            .label("base size")
            .size(Size::Base)
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.size_revealed[2] = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.sizes[2])
            .build(k),
        ),
        row().items_center().gap(8.0).child(Text::new("lg").size(Size::Sm).secondary().build(k).w(48.0)).child(
            SensitiveInput::new(
                &s.ui,
                "size-lg",
                &s.pages.sensitive_input.sizes[3],
                s.pages.sensitive_input.size_revealed[3],
            )
            .label("lg size")
            .size(Size::Lg)
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.size_revealed[3] = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.sizes[3])
            .build(k),
        ),
    ]);
    // end

    // code: Controlled
    let controlled = col()
        .w(320.0)
        .gap(16.0)
        .child(
            SensitiveInput::new(
                &s.ui,
                "controlled",
                &s.pages.sensitive_input.controlled,
                s.pages.sensitive_input.controlled_revealed,
            )
            .label("Controlled Secret")
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.controlled_revealed = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.controlled)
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
                        s.pages.sensitive_input.controlled.text.clone(),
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
                        s.pages.sensitive_input.serial += 1;
                        s.pages.sensitive_input.controlled =
                            TextEdit::new(format!("new-secret-{}", s.pages.sensitive_input.serial));
                    })
                    .build(k),
                Button::new("Clear")
                    .size(Size::Sm)
                    .on_press(|s: &mut crate::State| s.pages.sensitive_input.controlled = TextEdit::default())
                    .build(k),
            ]),
        );
    // end

    // code: States
    let states = col()
        .w(320.0)
        .gap(16.0)
        .child(
            SensitiveInput::new(
                &s.ui,
                "error-key",
                &s.pages.sensitive_input.error_key,
                s.pages.sensitive_input.error_revealed,
            )
            .label("Error State")
            .error("This API key is not valid")
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.error_revealed = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.error_key)
            .build(k),
        )
        .child(
            SensitiveInput::new(
                &s.ui,
                "disabled-key",
                &s.pages.sensitive_input.disabled_key,
                s.pages.sensitive_input.disabled_revealed,
            )
            .label("Disabled")
            .disabled(true)
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.disabled_revealed = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.disabled_key)
            .build(k),
        )
        .child(
            SensitiveInput::new(
                &s.ui,
                "readonly-key",
                &s.pages.sensitive_input.readonly_key,
                s.pages.sensitive_input.readonly_revealed,
            )
            .label("Read-only")
            .read_only(true)
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.readonly_revealed = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.readonly_key)
            .build(k),
        )
        .child(
            SensitiveInput::new(
                &s.ui,
                "described-key",
                &s.pages.sensitive_input.described_key,
                s.pages.sensitive_input.described_revealed,
            )
            .label("With Description")
            .description("Keep this value secure and don't share it")
            .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.described_revealed = on)
            .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.described_key)
            .build(k),
        );
    // end

    // code: Placeholder and Tooltip
    let placeholder = col().w(320.0).child(
        SensitiveInput::new(
            &s.ui,
            "placeholder-key",
            &s.pages.sensitive_input.placeholder_key,
            s.pages.sensitive_input.placeholder_revealed,
        )
        .label("API Key")
        .placeholder("sk_live_…")
        .label_tooltip(&mut *layer, "Used to authenticate API requests.")
        .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.placeholder_revealed = on)
        .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.placeholder_key)
        .build(k),
    );
    // end

    // code: Error Content
    let error_message = rich("This API key is not valid.".to_owned(), vec![Span::new(5, 12).weight(700.0)])
        .font(SM.lh(13.0 * 1.375))
        .color(k.text_danger)
        .wrap();
    let error_content = col().w(320.0).child(
        SensitiveInput::new(
            &s.ui,
            "error-content-key",
            &s.pages.sensitive_input.error_content_key,
            s.pages.sensitive_input.error_content_revealed,
        )
        .label("API Key")
        .error(error_message)
        .on_reveal(|s: &mut crate::State, on| s.pages.sensitive_input.error_content_revealed = on)
        .on_edit(|s: &mut crate::State| &mut s.pages.sensitive_input.error_content_key)
        .build(k),
    );
    // end

    vec![
        ("Default", hero),
        ("Sizes", sizes),
        ("Controlled", controlled),
        ("States", states),
        ("Placeholder and Tooltip", placeholder),
        ("Error Content", error_content),
    ]
}
