use kumo_rune::{Theme, icons, type_};
use rune::{Color, El, Shadow, TextStyle, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

fn body_style() -> TextStyle {
    type_::MD.lh(20.0)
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

fn words(text: impl Into<String>, style: TextStyle, color: Color) -> El {
    let text: String = text.into();
    rune::text(text).font(style).color(color).offset(0.0, shift(style))
}

fn shift(style: TextStyle) -> f32 {
    let (up, down) = if style.family == rune::Family::Mono { (0.928, 0.236) } else { (0.96875, 0.2412) };
    let (up, down, line) = (up * style.size, down * style.size, style.line_px());
    let browser = up.round() + ((line - up.round() - down.round()) / 2.0).floor();
    browser - ((line - up - down) / 2.0 + up)
}

fn code(text: &str, k: &Theme) -> El {
    col().w_full().child(words(text, type_::MONO.lh(20.0), k.text_subtle).nowrap())
}

fn heading(text: &str, level: u32, k: &Theme) -> El {
    words(text, bold(body_style()), k.text_default).role("heading").level(level)
}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let title = |text: &str| words(text, bold(type_::XXL), k.text_default).role("heading").level(1);
    let icon = rune::icon(&icons::DATABASE, 32.0).color(k.text_subtle).a11y_hidden();
    let page = |head: El, body: El| {
        col().w_full().min_h(400.0).fill(k.overlay).child(
            col().w_full().max_w(1400.0).padding(24.0).child(head).child(body),
        )
    };
    let heading_row = |icon: Option<El>, text: &str| {
        col().child(row().mb(6.0).items_center().gap(6.0).children(icon).child(title(text)))
    };
    let basic = page(
        heading_row(Some(icon.clone()), "Databases"),
        col().w_full().child(surface(
            24.0,
            words("Main content area - your resource list would go here", body_style(), k.text_default),
            k,
        )),
    );
    let quick = surface(
        16.0,
        col()
            .w_full()
            .child(heading("Quick Start", 3, k).mb(8.0))
            .child(words("Generate an API key to authenticate your requests", type_::SM, k.text_subtle).mb(12.0))
            .child(code("curl -H \"Authorization: Bearer YOUR_API_KEY\" https://api.example.com", k)),
        k,
    );
    let usage = page(
        heading_row(None, "API Keys"),
        col()
            .w_full()
            .gap(24.0)
            .child(quick)
            .child(surface(24.0, words("API keys list would appear here", body_style(), k.text_default), k)),
    );
    let kv_surface = |name: &str, age: &str| {
        surface(
            24.0,
            col()
                .w_full()
                .child(heading(name, 4, k).mb(8.0))
                .child(words(age, type_::SM, k.text_subtle)),
            k,
        )
    };
    let usage_example = surface(
        16.0,
        col()
            .w_full()
            .child(heading("Usage Example", 3, k).mb(8.0))
            .child(code(
                "// Read from KV\nconst value = await KV.get('key');\n\n// Write to KV\nawait KV.put('key', 'value');",
                k,
            )),
        k,
    );
    let learn_more = surface(
        16.0,
        col()
            .w_full()
            .child(heading("Learn More", 3, k).mb(8.0))
            .child(words(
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
    vec![("Complete Example", complete), ("Basic", basic), ("With Usage Sidebar", usage)]
}
