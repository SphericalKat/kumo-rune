use kumo_rune::{Button, Text, Theme, Tooltip, TrackCursorAxis, icons};
use rune::{El, Side, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: On Open Change
    opened: u32,
    closed: u32,
    last: Option<bool>,
    // end
    // code: On Open Change Complete
    ended: (u32, u32),
    last_end: Option<bool>,
    // end
}

const LONG: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco.";

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Default
    let hero = Tooltip::new(&s.ui, "tip-hero", "Add new item")
        .group("tip-hero")
        .build(Button::icon_only(&icons::PLUS, "Add new item").build(k), k, layer);
    // end

    // code: Basic
    let basic = Tooltip::new(&s.ui, "tip-basic", "Add")
        .group("tip-basic")
        .build(Button::icon_only(&icons::PLUS, "Add").build(k), k, layer);
    // end

    // code: Multiple Items
    let multiple = row()
        .gap(8.0)
        .child(
            Tooltip::new(&s.ui, "tip-multi-add", "Add")
                .group("tip-multi")
                .build(Button::icon_only(&icons::PLUS, "Add").build(k), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-multi-lang", "Change language")
                .group("tip-multi")
                .build(Button::icon_only(&icons::TRANSLATE, "Change language").build(k), k, layer),
        );
    // end

    // code: Long Content
    let overflow = row()
        .w_full()
        .justify_between()
        .child(
            Tooltip::new(&s.ui, "tip-overflow-left", LONG)
                .group("tip-overflow")
                .side(Side::Bottom)
                .build(Button::new("Near left edge").build(k), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-overflow-center", LONG)
                .group("tip-overflow")
                .side(Side::Bottom)
                .build(Button::new("Centered").build(k), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-overflow-right", LONG)
                .group("tip-overflow")
                .side(Side::Bottom)
                .build(Button::new("Near right edge").build(k), k, layer),
        );
    // end

    // code: Delay Control
    let delay = row()
        .gap(16.0)
        .child(
            Tooltip::new(&s.ui, "tip-delay-1s", "Opens after 1 second")
                .group("tip-delay")
                .delay(1.0)
                .build(Button::new("1s open delay").build(k), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-delay-close", "Stays open 500ms after leaving")
                .group("tip-delay")
                .close_delay(0.5)
                .build(Button::new("500ms close delay").build(k), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-delay-instant", "Instant open, stays 1s")
                .group("tip-delay")
                .delay(0.0)
                .close_delay(1.0)
                .build(Button::new("Instant + 1s close").build(k), k, layer),
        );
    // end

    // code: On Open Change
    let open_change = row()
        .gap(16.0)
        .child(
            Tooltip::new(&s.ui, "tip-open-change", "Reports each open change")
                .on_open_change(|s: &mut crate::State, open| {
                    if open {
                        s.pages.tooltip.opened += 1;
                    } else {
                        s.pages.tooltip.closed += 1;
                    }
                    s.pages.tooltip.last = Some(open);
                })
                .build(Button::new("Open change").build(k), k, layer),
        )
        .child(
            Text::new(format!(
                "Opened {}, closed {}. Last: {}",
                s.pages.tooltip.opened,
                s.pages.tooltip.closed,
                last(s.pages.tooltip.last)
            ))
            .build(k),
        );
    // end

    // code: On Open Change Complete
    let open_complete = row()
        .gap(16.0)
        .child(
            Tooltip::new(&s.ui, "tip-open-complete", "Reports each finished motion")
                .on_open_change_complete(|s: &mut crate::State, open| {
                    if open {
                        s.pages.tooltip.ended.0 += 1;
                    } else {
                        s.pages.tooltip.ended.1 += 1;
                    }
                    s.pages.tooltip.last_end = Some(open);
                })
                .build(Button::new("Open complete").build(k), k, layer),
        )
        .child(
            Text::new(format!(
                "Finished opening {}, closing {}. Last: {}",
                s.pages.tooltip.ended.0,
                s.pages.tooltip.ended.1,
                last(s.pages.tooltip.last_end)
            ))
            .build(k),
        );
    // end

    // code: Disable Hoverable Popup
    let hoverable = Tooltip::new(&s.ui, "tip-no-hover", "The pointer leaves the trigger and closes this")
        .disable_hoverable_popup(true)
        .build(Button::new("Hoverable popup off").build(k), k, layer);
    // end

    // code: Track Cursor Axis
    let tracks = col()
        .gap(12.0)
        .w_full()
        .child(
            Tooltip::new(&s.ui, "tip-track-x", "Tracks the pointer on x")
                .track_cursor_axis(TrackCursorAxis::X)
                .build(Button::new("Track x").build(k).w_full(), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-track-y", "Tracks the pointer on y")
                .track_cursor_axis(TrackCursorAxis::Y)
                .build(Button::new("Track y").build(k).w_full(), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-track-both", "Tracks the pointer on both")
                .track_cursor_axis(TrackCursorAxis::Both)
                .build(Button::new("Track both").build(k).w_full(), k, layer),
        )
        .child(
            Tooltip::new(&s.ui, "tip-track-none", "Tracks the pointer on none")
                .track_cursor_axis(TrackCursorAxis::None)
                .build(Button::new("Track none").build(k).w_full(), k, layer),
        );
    // end

    vec![
        ("Default", hero),
        ("Basic", basic),
        ("Multiple Items", multiple),
        ("Long Content", overflow),
        ("Delay Control", delay),
        ("On Open Change", open_change),
        ("On Open Change Complete", open_complete),
        ("Disable Hoverable Popup", hoverable),
        ("Track Cursor Axis", tracks),
    ]
}

// code: On Open Change | On Open Change Complete
fn last(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "open",
        Some(false) => "closed",
        None => "none",
    }
}
// end
