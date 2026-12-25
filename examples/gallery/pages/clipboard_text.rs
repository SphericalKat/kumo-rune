use kumo_rune::{ClipboardText, Theme};
use rune::{El, Side, col};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let ui = &s.ui;
    vec![
        ("Basic", ClipboardText::new(ui, "basic", "0c239dd2").build(k, layer)),
        ("Short", ClipboardText::new(ui, "short", "abc123").build(k, layer)),
        ("API Key", ClipboardText::new(ui, "api-key", "sk_live_51H8...").build(k, layer)),
        (
            "Masked",
            col().w_full().max_w(320.0).child(
                ClipboardText::new(ui, "masked", "sk_live_51H8_abc123").masked(true).build(k, layer),
            ),
        ),
        (
            "Alternate text to copy",
            ClipboardText::new(ui, "alternate", "sk_live_***********")
                .copies("sk_live_51H8_abc123")
                .build(k, layer),
        ),
        (
            "Long",
            ClipboardText::new(ui, "long", "https://example.com/very/long/url/path").build(k, layer),
        ),
        (
            "With tooltip",
            ClipboardText::new(ui, "tooltip", "npx kumo add button")
                .tooltip("Copy", "Copied!", Side::Top)
                .build(k, layer),
        ),
    ]
}
