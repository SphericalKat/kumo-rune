use kumo_rune::{Button, Text, Theme, Tooltip, TrackCursorAxis, icons};
use rune::{El, Side, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    opened: u32,
    closed: u32,
    last: Option<bool>,
    ended: (u32, u32),
    last_end: Option<bool>,
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.tooltip
}

const LONG: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco.";

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let mut icon = |group: &str, key: &str, text: &str, icon: &'static rune::Icon, label: &str| {
        Tooltip::new(&s.ui, key, text).group(group).build(Button::icon_only(icon, label).build(k), k, layer)
    };
    let hero = icon("tip-hero", "tip-hero", "Add new item", &icons::PLUS, "Add new item");
    let basic = icon("tip-basic", "tip-basic", "Add", &icons::PLUS, "Add");
    let multiple = row()
        .gap(8.0)
        .child(icon("tip-multi", "tip-multi-add", "Add", &icons::PLUS, "Add"))
        .child(icon("tip-multi", "tip-multi-lang", "Change language", &icons::TRANSLATE, "Change language"));
    let mut edge = |key: &str, label: &str| {
        Tooltip::new(&s.ui, key, LONG)
            .group("tip-overflow")
            .side(Side::Bottom)
            .build(Button::new(label).build(k), k, layer)
    };
    let overflow = row()
        .w_full()
        .justify_between()
        .child(edge("tip-overflow-left", "Near left edge"))
        .child(edge("tip-overflow-center", "Centered"))
        .child(edge("tip-overflow-right", "Near right edge"));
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
    let page = &s.pages.tooltip;
    let open_change = row()
        .gap(16.0)
        .child(
            Tooltip::new(&s.ui, "tip-open-change", "Reports each open change")
                .on_open_change(|s: &mut crate::State, open| {
                    let page = state(s);
                    if open {
                        page.opened += 1;
                    } else {
                        page.closed += 1;
                    }
                    page.last = Some(open);
                })
                .build(Button::new("Open change").build(k), k, layer),
        )
        .child(Text::new(format!("Opened {}, closed {}. Last: {}", page.opened, page.closed, last(page.last))).build(k));
    let open_complete = row()
        .gap(16.0)
        .child(
            Tooltip::new(&s.ui, "tip-open-complete", "Reports each finished motion")
                .on_open_change_complete(|s: &mut crate::State, open| {
                    let page = state(s);
                    if open {
                        page.ended.0 += 1;
                    } else {
                        page.ended.1 += 1;
                    }
                    page.last_end = Some(open);
                })
                .build(Button::new("Open complete").build(k), k, layer),
        )
        .child(
            Text::new(format!(
                "Finished opening {}, closing {}. Last: {}",
                page.ended.0,
                page.ended.1,
                last(page.last_end)
            ))
            .build(k),
        );
    let hoverable = Tooltip::new(&s.ui, "tip-no-hover", "The pointer leaves the trigger and closes this")
        .disable_hoverable_popup(true)
        .build(Button::new("Hoverable popup off").build(k), k, layer);
    let mut track = |key: &str, axis: TrackCursorAxis, label: &str| {
        Tooltip::new(&s.ui, key, format!("Tracks the pointer on {label}"))
            .track_cursor_axis(axis)
            .build(Button::new(format!("Track {label}")).build(k).w_full(), k, layer)
    };
    let tracks = col()
        .gap(12.0)
        .w_full()
        .child(track("tip-track-x", TrackCursorAxis::X, "x"))
        .child(track("tip-track-y", TrackCursorAxis::Y, "y"))
        .child(track("tip-track-both", TrackCursorAxis::Both, "both"))
        .child(track("tip-track-none", TrackCursorAxis::None, "none"));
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

fn last(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "open",
        Some(false) => "closed",
        None => "none",
    }
}
