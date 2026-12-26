use kumo_rune::{Button, Modality, Popover, Size, Text, Theme, icons};
use rune::{Align, El, ScrollSpec, Side, col, el, row};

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
    gap: bool,
    offset: bool,
    anchor_key: bool,
    anchor_rect: bool,
    modal: [bool; 3],
    modal_clicks: u32,
    arrow: [bool; 6],
    complete_open: bool,
    complete_count: u32,
    complete_last: Option<bool>,
    hover_default: bool,
    focus: bool,
    focus_missing: bool,
    focus_hover: bool,
    focus_pressed: String,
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
            let mut line =
                row().w_full().px(12.0).py(8.0).child(Text::new(format!("Notification {i}")).size(Size::Sm).build(k));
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
            let mut line = row().w_full().px(12.0).py(8.0).child(Text::new(format!("Row {i}")).size(Size::Sm).build(k));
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
        close_pop.content(row().mt(12.0).child(close_button)).build(Button::new("Open Settings").build(k), k, layer),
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
    let profile =
        Button::new("Profile").size(Size::Sm).justify_start().with(|e| e.grow(1.0).shrink().flex_basis(0.0)).build(k);
    let top = row().items_center().gap(12.0).child(rune::el().size(40.0, 40.0).radius(20.0).fill(k.recessed)).child(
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
        custom_pop.content(col().w_full().child(top).child(bottom)).build(
            Button::new("User Profile").build(k),
            k,
            layer,
        ),
    ));
    let hover_pop = Popover::new(&s.ui, "pop-hover", page.hover)
        .open_on_hover(0.2)
        .title("Hover Triggered")
        .description("This popover opens on hover with a 200ms delay. It can still contain interactive content like buttons and links.")
        .on_open_change(|s: &mut crate::State, open| state(s).hover = open);
    let got_it = hover_pop.close_button(Button::new("Got it").size(Size::Sm)).build(k);
    out.push((
        "Open on Hover",
        hover_pop.content(row().mt(12.0).child(got_it)).build(Button::new("Hover Me").build(k), k, layer),
    ));
    out.push(("Virtual Anchor", virtual_anchor(s, k, layer)));
    let gap_pop = Popover::new(&s.ui, "pop-gap", page.gap)
        .gap(24.0)
        .title("Gap of 24 points")
        .description("The panel sits 24 points from the trigger.")
        .on_open_change(|s: &mut crate::State, open| state(s).gap = open);
    out.push(("Gap", gap_pop.build(Button::new("Open with gap").build(k), k, layer)));
    let offset_pop = Popover::new(&s.ui, "pop-offset", page.offset)
        .align(Align::Start)
        .align_offset(16.0)
        .title("Aligned start, offset 16 points")
        .description("The panel moves 16 points along the trigger's edge.")
        .on_open_change(|s: &mut crate::State, open| state(s).offset = open);
    out.push(("Align offset", offset_pop.build(Button::new("Open with offset").build(k), k, layer)));
    let by_key = Popover::new(&s.ui, "pop-anchor-key", page.anchor_key)
        .anchor("pop-anchor-target")
        .title("Anchored by key")
        .description("The panel points at the Anchor target button, not at its own trigger.")
        .on_open_change(|s: &mut crate::State, open| state(s).anchor_key = open);
    let (w, h) = rune::memo::window_size().unwrap_or((1024.0, 768.0));
    let by_rect = Popover::new(&s.ui, "pop-anchor-rect", page.anchor_rect)
        .anchor([w * 0.5 - 0.5, h * 0.5 - 0.5, 1.0, 1.0])
        .title("Anchored by rectangle")
        .description("The panel points at a point in the middle of the window.")
        .on_open_change(|s: &mut crate::State, open| state(s).anchor_rect = open);
    let anchors = row()
        .flex_wrap()
        .gap(16.0)
        .items_center()
        .child(Button::new("Anchor target").key("pop-anchor-target").build(k))
        .child(by_key.build(Button::new("Open by key").build(k), k, layer))
        .child(by_rect.build(Button::new("Open by rectangle").build(k), k, layer));
    out.push(("Anchor", anchors));
    let modes = [(Modality::NonModal, "Non-modal"), (Modality::TrapFocus, "Trap focus"), (Modality::Modal, "Modal")];
    let mut modal_row = row().flex_wrap().gap(12.0).items_center();
    for (i, (mode, name)) in modes.into_iter().enumerate() {
        let pop = Popover::new(&s.ui, format!("pop-modal-{i}"), page.modal[i])
            .modal(mode)
            .title(name)
            .description("With this panel open, press outside, scroll outside, and press Tab.")
            .on_open_change(move |s: &mut crate::State, open| state(s).modal[i] = open);
        modal_row = modal_row.child(pop.build(Button::new(name).build(k), k, layer));
    }
    let paragraphs = (1..=12).map(|i| {
        Text::new(format!("Paragraph {i}. Scroll this text while a panel is open to see whether the page reacts."))
            .size(Size::Sm)
            .build(k)
    });
    let scroll_text = col()
        .w(240.0)
        .max_h(120.0)
        .gap(8.0)
        .scroll(ScrollSpec::default())
        .focusable(true)
        .focus_ring(2.0, 0.0, k.brand)
        .label("Scrollable text")
        .children(paragraphs);
    let counter = Button::new("Press me").on_press(|s: &mut crate::State| state(s).modal_clicks += 1).build(k);
    let pressed = Text::new(format!("Page button presses: {}", page.modal_clicks)).size(Size::Sm).build(k);
    let modal_demo = col()
        .gap(12.0)
        .child(row().items_center().gap(12.0).child(counter).child(pressed))
        .child(modal_row)
        .child(scroll_text);
    out.push(("Modal", modal_demo));
    let mut arrows = row().flex_wrap().gap(12.0).items_center();
    for (i, (align, name)) in
        [(Align::Start, "Start"), (Align::Center, "Centre"), (Align::End, "End")].into_iter().enumerate()
    {
        for (j, offset) in [0.0_f32, 16.0].into_iter().enumerate() {
            let idx = i * 2 + j;
            let label = if offset == 0.0 { name.to_owned() } else { format!("{name}, offset 16") };
            let pop = Popover::new(&s.ui, format!("pop-arrow-{idx}"), page.arrow[idx])
                .arrow(false)
                .align(align)
                .align_offset(offset)
                .title(label.clone())
                .on_open_change(move |s: &mut crate::State, open| state(s).arrow[idx] = open);
            arrows = arrows.child(pop.build(Button::new(label).build(k), k, layer));
        }
    }
    out.push(("No arrow", arrows));
    let complete_pop = Popover::new(&s.ui, "pop-complete", page.complete_open)
        .title("Completion callback")
        .description("The text next to the trigger counts each completed open and close.")
        .on_open_change(|s: &mut crate::State, open| state(s).complete_open = open)
        .on_open_change_complete(|s: &mut crate::State, open| {
            state(s).complete_count += 1;
            state(s).complete_last = Some(open);
        });
    let last = page.complete_last.map_or("none".to_owned(), |open| open.to_string());
    let reported = Text::new(format!("Reported {} times, last value {last}", page.complete_count))
        .size(Size::Sm)
        .build(k)
        .key("pop-complete-count");
    let complete_demo = row()
        .flex_wrap()
        .gap(12.0)
        .items_center()
        .child(complete_pop.build(Button::new("Open counted").build(k), k, layer))
        .child(reported);
    out.push(("Open change complete", complete_demo));
    let hover_default = Popover::new(&s.ui, "pop-hover-default", page.hover_default)
        .open_on_hover(None)
        .title("Default hover delay")
        .description("This popover opens 300 milliseconds after the pointer rests on its trigger.")
        .on_open_change(|s: &mut crate::State, open| state(s).hover_default = open);
    let inner = Button::new("Inner action").size(Size::Sm).build(k);
    let hover_default = hover_default.content(row().mt(12.0).child(inner));
    out.push((
        "Open on hover, default delay",
        hover_default.build(Button::new("Hover for default").build(k), k, layer),
    ));
    let pressed = |name: &'static str| move |s: &mut crate::State| state(s).focus_pressed = name.to_owned();
    let target = Button::new("Final focus target").on_press(pressed("target")).build(k).key("pop-focus-final");
    let focus_pop = Popover::new(&s.ui, "pop-focus", page.focus)
        .title("Focus on open and close")
        .description("Focus goes to the button in this panel when it opens, and back to the target when it closes.")
        .initial_focus("pop-focus-input")
        .final_focus("pop-focus-final")
        .on_open_change(|s: &mut crate::State, open| state(s).focus = open);
    let focus_in = Button::new("Panel button").on_press(pressed("panel")).build(k).key("pop-focus-input");
    let focus_pop = focus_pop.content(row().mt(12.0).child(focus_in));
    let missing_pop = Popover::new(&s.ui, "pop-focus-missing", page.focus_missing)
        .title("Missing final key")
        .description("The final focus key names no element, so the focus goes back to the trigger.")
        .final_focus("no-such-key")
        .on_open_change(|s: &mut crate::State, open| state(s).focus_missing = open);
    let hover_in =
        Button::new("Hover panel button").on_press(pressed("hover panel")).build(k).key("pop-focus-hover-input");
    let hover_pop = Popover::new(&s.ui, "pop-focus-hover", page.focus_hover)
        .open_on_hover(None)
        .title("Hover opens without focus")
        .description("A panel opened by hover takes no focus.")
        .initial_focus("pop-focus-hover-input")
        .final_focus("pop-focus-final")
        .on_open_change(|s: &mut crate::State, open| state(s).focus_hover = open);
    let hover_pop = hover_pop.content(row().mt(12.0).child(hover_in));
    let focus_row = row()
        .flex_wrap()
        .gap(12.0)
        .items_center()
        .child(focus_pop.build(Button::new("Open with focus").build(k), k, layer))
        .child(hover_pop.build(Button::new("Hover with focus").build(k), k, layer))
        .child(missing_pop.build(Button::new("Missing key").build(k), k, layer))
        .child(target);
    let last = if page.focus_pressed.is_empty() { "none".to_owned() } else { page.focus_pressed.clone() };
    let readout = Text::new(format!("Last pressed: {last}")).size(Size::Sm).build(k).key("pop-focus-pressed");
    out.push(("Focus on open and close", col().gap(8.0).child(focus_row).child(readout)));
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
    let mut table = col().w_full().radius(8.0).border(1.0, k.hairline).border_layout().clip_rounded(8.0).child(header);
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
            .child(row().grow(1.723).shrink().flex_basis(0.0).px(16.0).py(8.0).child(Text::new(name).mono().build(k)))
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
