use kumo_rune::{Theme, icons, say, type_};
use rune::{Color, El, Shadow, TextStyle, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

// code: Basic | With Usage Sidebar | Complete Example
fn body_style() -> TextStyle {
    type_::MD.lh(19.5)
}

fn bold(style: TextStyle) -> TextStyle {
    TextStyle { weight: 600.0, ..style }
}

fn surface(pad: f32, content: El, k: &Theme) -> El {
    let drop =
        Shadow { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.05 }, inset: false };
    let ring = Shadow { spread: 1.0, color: k.line, ..Shadow::default() };
    col().w_full().fill(k.base).padding(pad).child(content).shadow_outside().box_shadow(ring).box_shadow(drop)
}
// end

// code: With Usage Sidebar | Complete Example
fn code(text: &str, k: &Theme) -> El {
    col().w_full().child(say(text, type_::MONO.lh(20.0), k.text_subtle).nowrap())
}

fn heading(text: &str, level: u32, k: &Theme) -> El {
    say(text, bold(body_style()), k.text_default).role("heading").level(level)
}
// end

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic | With Usage Sidebar | Complete Example
    let title = |text: &str| say(text, bold(type_::XXL), k.text_default).role("heading").level(1);
    let page = |head: El, body: El| {
        col().w_full().min_h(400.0).fill(k.overlay).child(
            col().w_full().max_w(1400.0).padding(24.0).child(head).child(body),
        )
    };
    let heading_row = |icon: Option<El>, text: &str| {
        col().child(row().mb(6.0).items_center().gap(6.0).children(icon).child(title(text)))
    };
    // end

    // code: Basic | Complete Example
    let icon = rune::icon(&icons::DATABASE, 32.0).color(k.text_subtle).a11y_hidden();
    // end

    // code: Basic
    let basic = page(
        heading_row(Some(icon.clone()), "Databases"),
        col().w_full().child(surface(
            24.0,
            say("Main content area - your resource list would go here", body_style(), k.text_default),
            k,
        )),
    );
    // end

    // code: With Usage Sidebar
    let quick = surface(
        16.0,
        col()
            .w_full()
            .child(heading("Quick Start", 3, k).mb(8.0))
            .child(say("Generate an API key to authenticate your requests", type_::SM, k.text_subtle).mb(12.0))
            .child(code("curl -H \"Authorization: Bearer YOUR_API_KEY\" https://api.example.com", k)),
        k,
    );
    let usage = page(
        heading_row(None, "API Keys"),
        col()
            .w_full()
            .gap(24.0)
            .child(quick)
            .child(surface(24.0, say("API keys list would appear here", body_style(), k.text_default), k)),
    );
    // end

    // code: Complete Example
    let kv_surface = |name: &str, age: &str| {
        surface(
            24.0,
            col()
                .w_full()
                .child(heading(name, 4, k).mb(8.0))
                .child(say(age, type_::SM, k.text_subtle)),
            k,
        )
    };
    let usage_example = surface(
        16.0,
        col()
            .w_full()
            .child(heading("Usage Example", 3, k).mb(8.0))
            .child(code(
                "// Add the crate to Cargo.toml\nkumo-rune = { git = \"https://github.com/SphericalKat/kumo-rune\", branch = \"main\" }\n\n// Build a primary button\nlet save = Button::new(\"Save\").primary().build(k);",
                k,
            )),
        k,
    );
    let learn_more = surface(
        16.0,
        col()
            .w_full()
            .child(heading("Learn More", 3, k).mb(8.0))
            .child(say(
                "Check out our documentation to learn more about KV storage.",
                type_::SM,
                k.text_subtle,
            )),
        k,
    );
    let complete = page(
        heading_row(Some(icon), "KV Namespaces"),
        col()
            .w_full()
            .gap(24.0)
            .child(col().w_full().gap(16.0).child(usage_example).child(learn_more.mt(24.0)))
            .child(
                col()
                    .w_full()
                    .gap(16.0)
                    .child(kv_surface("production-kv", "Created 2 days ago"))
                    .child(kv_surface("staging-kv", "Created 1 week ago")),
            ),
    );
    // end

    vec![("Complete Example", complete), ("Basic", basic), ("With Usage Sidebar", usage)]
}
