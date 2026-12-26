use kumo_rune::{ClipboardText, ClipboardTooltip, Theme};
use rune::{El, Side, col};

use super::Demos;

#[derive(Default)]
pub struct State;

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = ClipboardText::new(&s.ui, "basic", "0c239dd2").build(k, layer);
    // end

    // code: Short
    let short = ClipboardText::new(&s.ui, "short", "abc123").build(k, layer);
    // end

    // code: API Key
    let api_key = ClipboardText::new(&s.ui, "api-key", "sk_live_51H8...").build(k, layer);
    // end

    // code: Masked
    let masked = col()
        .w_full()
        .max_w(320.0)
        .child(ClipboardText::new(&s.ui, "masked", "sk_live_51H8_abc123").masked(true).build(k, layer));
    // end

    // code: Alternate text to copy
    let alternate =
        ClipboardText::new(&s.ui, "alternate", "sk_live_***********").copies("sk_live_51H8_abc123").build(k, layer);
    // end

    // code: Long
    let long = ClipboardText::new(&s.ui, "long", "https://example.com/very/long/url/path").build(k, layer);
    // end

    // code: With tooltip
    let tooltip = ClipboardText::new(&s.ui, "tooltip", "npx kumo add button")
        .tooltip("Copy", "Copied!", Side::Top)
        .build(k, layer);
    // end

    // code: With tooltip defaults
    let tooltip_defaults = ClipboardText::new(&s.ui, "tooltip-defaults", "npx kumo add button")
        .with_tooltip(ClipboardTooltip::new())
        .build(k, layer);
    // end

    // code: With tooltip copied text
    let tooltip_copied = ClipboardText::new(&s.ui, "tooltip-copied", "npx kumo add button")
        .with_tooltip(ClipboardTooltip::new().copied_text("Copied!"))
        .build(k, layer);
    // end

    // code: With tooltip on the bottom
    let tooltip_bottom = ClipboardText::new(&s.ui, "tooltip-bottom", "npx kumo add button")
        .with_tooltip(ClipboardTooltip::new().side(Side::Bottom))
        .build(k, layer);
    // end

    vec![
        ("Basic", basic),
        ("Short", short),
        ("API Key", api_key),
        ("Masked", masked),
        ("Alternate text to copy", alternate),
        ("Long", long),
        ("With tooltip", tooltip),
        ("With tooltip defaults", tooltip_defaults),
        ("With tooltip copied text", tooltip_copied),
        ("With tooltip on the bottom", tooltip_bottom),
    ]
}
