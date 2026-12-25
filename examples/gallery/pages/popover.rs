use kumo_rune::{Button, Popover, Size, Text, Theme, icons};
use rune::{El, ScrollSpec, Side, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    hero: bool,
    basic: bool,
    legacy: bool,
    overflow: bool,
    css: bool,
    with_close: bool,
    position: [bool; 4],
    custom: bool,
    hover: bool,
    selected: Option<usize>,
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.popover
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.popover;
    let mut out: Demos = Vec::new();
    out.push((
        "Default",
        Popover::new(&s.ui, "pop-hero", page.hero)
            .title("Notifications")
            .description("You are all caught up. Good job!")
            .on_open_change(|s: &mut crate::State, open| state(s).hero = open)
            .build(Button::icon_only(&icons::BELL, "Notifications").build(k), k, layer),
    ));
    out.push((
        "Basic",
        Popover::new(&s.ui, "pop-basic", page.basic)
            .title("Popover Title")
            .description("This is a basic popover with a title and description.")
            .on_open_change(|s: &mut crate::State, open| state(s).basic = open)
            .build(Button::new("Open Popover").build(k), k, layer),
    ));
    out.push((
        "Legacy Content",
        Popover::new(&s.ui, "pop-legacy", page.legacy)
            .legacy()
            .width(288.0)
            .title("Compatibility mode")
            .description("This legacy wrapper fades in without scaling or transforming.")
            .on_open_change(|s: &mut crate::State, open| state(s).legacy = open)
            .build(Button::new("Open legacy Content").build(k), k, layer),
    ));
    let overflow_list = {
        let items = (1..=10).map(|i| {
            let mut line = row()
                .w_full()
                .px(12.0)
                .py(8.0)
                .child(Text::new(format!("Notification {i}")).size(Size::Sm).build(k));
            if i < 10 {
                line = line.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout();
            }
            line
        });
        col()
            .w_full()
            .mt(12.0)
            .max_h(160.0)
            .radius(6.0)
            .border(1.0, k.hairline)
            .border_layout()
            .clip_rounded(6.0)
            .scroll(ScrollSpec::default())
            .focusable(true)
            .focus_ring(2.0, 0.0, k.brand)
            .label("Recent notifications")
            .child(col().w_full().children(items))
    };
    out.push((
        "Scrollable content",
        Popover::new(&s.ui, "pop-overflow", page.overflow)
            .width(288.0)
            .title("Recent notifications")
            .description("The list scrolls while the heading and arrow stay in place.")
            .content(overflow_list)
            .on_open_change(|s: &mut crate::State, open| state(s).overflow = open)
            .build(Button::new("Open scrollable Popover").build(k), k, layer),
    ));
    let tall_list = {
        let items = (1..=12).map(|i| {
            let mut line = row()
                .w_full()
                .px(12.0)
                .py(8.0)
                .child(Text::new(format!("Row {i}")).size(Size::Sm).build(k));
            if i < 12 {
                line = line.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout();
            }
            line
        });
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .mt(12.0)
            .radius(6.0)
            .border(1.0, k.hairline)
            .border_layout()
            .clip_rounded(6.0)
            .scroll(ScrollSpec::default())
            .focusable(true)
            .focus_ring(2.0, 0.0, k.brand)
            .label("Popover rows")
            .children(items)
    };
    out.push((
        "CSS variables",
        Popover::new(&s.ui, "pop-css", page.css)
            .width(288.0)
            .height(320.0)
            .fit(true)
            .title("Available-height popup")
            .description("The popup is 320px tall unless the viewport provides less space.")
            .content(tall_list)
            .on_open_change(|s: &mut crate::State, open| state(s).css = open)
            .build(Button::new("Open tall Popover").build(k), k, layer),
    ));
    let close_pop = Popover::new(&s.ui, "pop-close", page.with_close)
        .title("Settings")
        .description("Configure your preferences below.")
        .on_open_change(|s: &mut crate::State, open| state(s).with_close = open);
    let close_button = close_pop.close_button(Button::new("Close").size(Size::Sm)).build(k);
    out.push((
        "With Close Button",
        close_pop
            .content(row().mt(12.0).child(close_button))
            .build(Button::new("Open Settings").build(k), k, layer),
    ));
    let sides = [
        (Side::Bottom, "Bottom", "Popover on bottom (default)."),
        (Side::Top, "Top", "Popover on top."),
        (Side::Left, "Left", "Popover on left."),
        (Side::Right, "Right", "Popover on right."),
    ];
    let mut position = row().flex_wrap().gap(16.0);
    for (i, (side, name, text)) in sides.into_iter().enumerate() {
        let pop = Popover::new(&s.ui, format!("pop-pos-{i}"), page.position[i])
            .side(side)
            .title(name)
            .description(text)
            .on_open_change(move |s: &mut crate::State, open| state(s).position[i] = open);
        position = position.child(pop.build(Button::new(name).build(k), k, layer));
    }
    out.push(("Positioning", position));
    let custom_pop = Popover::new(&s.ui, "pop-custom", page.custom)
        .width(256.0)
        .on_open_change(|s: &mut crate::State, open| state(s).custom = open);
    let sign_out = custom_pop
        .close_button(Button::new("Sign Out").ghost().size(Size::Sm))
        .justify_start()
        .with(|e| e.grow(1.0).shrink().flex_basis(0.0))
        .build(k);
    let profile = Button::new("Profile")
        .size(Size::Sm)
        .justify_start()
        .with(|e| e.grow(1.0).shrink().flex_basis(0.0))
        .build(k);
    let top = row()
        .items_center()
        .gap(12.0)
        .child(rune::el().size(40.0, 40.0).radius(20.0).fill(k.recessed))
        .child(
            col()
                .child(Text::new("Jane Doe").bold().leading(24.0).build(k))
                .child(Text::new("jane@example.com").size(Size::Sm).secondary().build(k)),
        );
    let bottom = row()
        .w_full()
        .mt(12.0)
        .pt(12.0)
        .gap(8.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.hairline)
        .border_layout()
        .child(profile)
        .child(sign_out);
    out.push((
        "Custom Content",
        custom_pop
            .content(col().w_full().child(top).child(bottom))
            .build(Button::new("User Profile").build(k), k, layer),
    ));
    let hover_pop = Popover::new(&s.ui, "pop-hover", page.hover)
        .open_on_hover(0.2)
        .title("Hover Triggered")
        .description("This popover opens on hover with a 200ms delay. It can still contain interactive content like buttons and links.")
        .on_open_change(|s: &mut crate::State, open| state(s).hover = open);
    let got_it = hover_pop.close_button(Button::new("Got it").size(Size::Sm)).build(k);
    out.push((
        "Open on Hover",
        hover_pop
            .content(row().mt(12.0).child(got_it))
            .build(Button::new("Hover Me").build(k), k, layer),
    ));
    out.push(("Virtual Anchor", virtual_anchor(s, k, layer)));
    out
}

fn virtual_anchor(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    let data = [("api-gateway", "Active"), ("auth-service", "Active"), ("worker-prod", "Paused")];
    let head_cell = |label: &str| Text::new(label).size(Size::Sm).bold().build(k);
    let header = row()
        .w_full()
        .fill(k.elevated)
        .child(row().grow(1.723).shrink().flex_basis(0.0).px(16.0).py(8.0).child(head_cell("Name")))
        .child(row().grow(1.0).shrink().flex_basis(0.0).px(16.0).py(8.0).child(head_cell("Status")))
        .child(row().w(48.0).px(16.0).py(8.0));
    let mut table = col()
        .w_full()
        .radius(8.0)
        .border(1.0, k.hairline)
        .border_layout()
        .clip_rounded(8.0)
        .child(header);
    for (i, (name, status)) in data.into_iter().enumerate() {
        let selected = s.pages.popover.selected == Some(i);
        let actions = Button::icon_only(&icons::DOTS_THREE, format!("Actions for {name}"))
            .ghost()
            .size(Size::Xs)
            .on_press(move |s: &mut crate::State| state(s).selected = Some(i))
            .build(k);
        let mut line = row()
            .w_full()
            .fill(if selected { k.recessed } else { k.base })
            .child(
                row()
                    .grow(1.723)
                    .shrink()
                    .flex_basis(0.0)
                    .px(16.0)
                    .py(8.0)
                    .child(Text::new(name).mono().build(k)),
            )
            .child(
                row()
                    .grow(1.0)
                    .shrink()
                    .flex_basis(0.0)
                    .px(16.0)
                    .py(8.0)
                    .child(Text::new(status).size(Size::Sm).secondary().build(k)),
            )
            .child(row().w(48.0).px(16.0).py(8.0).items_center().child(actions))
            // As in a browser's table, each of two rows has half of the line between them.
            .pt(if i > 0 { 0.5 } else { 0.0 })
            .pb(if i < data.len() - 1 { 0.5 } else { 0.0 });
        if i > 0 {
            line = line.child(el().absolute(0.0, -0.5).w_full().h(1.0).fill(k.hairline));
        }
        let pop = Popover::new(&s.ui, format!("pop-row-{i}"), selected)
            .side(Side::Bottom)
            .virtual_anchor()
            .title(format!("Edit {name}"))
            .description("The popover anchors to the selected row, not the icon button.")
            .on_open_change(|s: &mut crate::State, open| {
                if !open {
                    state(s).selected = None;
                }
            });
        let close = pop.close_button(Button::new("Close").size(Size::Sm)).build(k);
        let anchor = pop.content(row().mt(12.0).child(close)).build(line, k, layer).w_full();
        table = table.child(anchor);
    }
    table
}
