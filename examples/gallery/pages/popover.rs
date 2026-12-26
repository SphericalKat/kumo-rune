use kumo_rune::{Button, Modality, Popover, Size, Text, Theme, icons};
use rune::{Align, El, ScrollSpec, Side, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: Default
    hero: bool,
    // end
    // code: Basic
    basic: bool,
    // end
    // code: Legacy Content
    legacy: bool,
    // end
    // code: Scrollable content
    overflow: bool,
    // end
    // code: CSS variables
    css: bool,
    // end
    // code: With Close Button
    with_close: bool,
    // end
    // code: Positioning
    position: [bool; 4],
    // end
    // code: Custom Content
    custom: bool,
    // end
    // code: Open on Hover
    hover: bool,
    // end
    // code: Virtual Anchor
    selected: Option<usize>,
    // end
    // code: Gap
    gap: bool,
    // end
    // code: Align offset
    offset: bool,
    // end
    // code: Anchor
    anchor_key: bool,
    anchor_rect: bool,
    // end
    // code: Modal
    modal: [bool; 3],
    modal_clicks: u32,
    // end
    // code: No arrow
    arrow: [bool; 6],
    // end
    // code: Open change complete
    complete_open: bool,
    complete_count: u32,
    complete_last: Option<bool>,
    // end
    // code: Open on hover, default delay
    hover_default: bool,
    // end
    // code: Focus on open and close
    focus: bool,
    focus_missing: bool,
    focus_hover: bool,
    focus_pressed: String,
    // end
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Default
    let hero = Popover::new(&s.ui, "pop-hero", s.pages.popover.hero)
        .title("Notifications")
        .description("You are all caught up. Good job!")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.hero = open)
        .build(Button::icon_only(&icons::BELL, "Notifications").build(k), k, layer);
    // end

    // code: Basic
    let basic = Popover::new(&s.ui, "pop-basic", s.pages.popover.basic)
        .title("Popover Title")
        .description("This is a basic popover with a title and description.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.basic = open)
        .build(Button::new("Open Popover").build(k), k, layer);
    // end

    // code: Legacy Content
    let legacy = Popover::new(&s.ui, "pop-legacy", s.pages.popover.legacy)
        .legacy()
        .width(288.0)
        .title("Compatibility mode")
        .description("This legacy wrapper fades in without scaling or transforming.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.legacy = open)
        .build(Button::new("Open legacy Content").build(k), k, layer);
    // end

    // code: Scrollable content
    let items = (1..=10).map(|i| {
        let mut line =
            row().w_full().px(12.0).py(8.0).child(Text::new(format!("Notification {i}")).size(Size::Sm).build(k));
        if i < 10 {
            line = line.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout();
        }
        line
    });
    let list = col()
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
        .child(col().w_full().children(items));
    let scrollable = Popover::new(&s.ui, "pop-overflow", s.pages.popover.overflow)
        .width(288.0)
        .title("Recent notifications")
        .description("The list scrolls while the heading and arrow stay in place.")
        .content(list)
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.overflow = open)
        .build(Button::new("Open scrollable Popover").build(k), k, layer);
    // end

    // code: CSS variables
    let tall_items = (1..=12).map(|i| {
        let mut line = row().w_full().px(12.0).py(8.0).child(Text::new(format!("Row {i}")).size(Size::Sm).build(k));
        if i < 12 {
            line = line.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout();
        }
        line
    });
    let tall_list = col()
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
        .children(tall_items);
    let css = Popover::new(&s.ui, "pop-css", s.pages.popover.css)
        .width(288.0)
        .height(320.0)
        .fit(true)
        .title("Available-height popup")
        .description("The popup is 320px tall unless the viewport provides less space.")
        .content(tall_list)
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.css = open)
        .build(Button::new("Open tall Popover").build(k), k, layer);
    // end

    // code: With Close Button
    let close_pop = Popover::new(&s.ui, "pop-close", s.pages.popover.with_close)
        .title("Settings")
        .description("Configure your preferences below.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.with_close = open);
    let close_button = close_pop.close_button(Button::new("Close").size(Size::Sm)).build(k);
    let with_close =
        close_pop.content(row().mt(12.0).child(close_button)).build(Button::new("Open Settings").build(k), k, layer);
    // end

    // code: Positioning
    let bottom = Popover::new(&s.ui, "pop-pos-0", s.pages.popover.position[0])
        .side(Side::Bottom)
        .title("Bottom")
        .description("Popover on bottom (default).")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.position[0] = open)
        .build(Button::new("Bottom").build(k), k, layer);
    let top = Popover::new(&s.ui, "pop-pos-1", s.pages.popover.position[1])
        .side(Side::Top)
        .title("Top")
        .description("Popover on top.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.position[1] = open)
        .build(Button::new("Top").build(k), k, layer);
    let left = Popover::new(&s.ui, "pop-pos-2", s.pages.popover.position[2])
        .side(Side::Left)
        .title("Left")
        .description("Popover on left.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.position[2] = open)
        .build(Button::new("Left").build(k), k, layer);
    let right = Popover::new(&s.ui, "pop-pos-3", s.pages.popover.position[3])
        .side(Side::Right)
        .title("Right")
        .description("Popover on right.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.position[3] = open)
        .build(Button::new("Right").build(k), k, layer);
    let positioning = row().flex_wrap().gap(16.0).child(bottom).child(top).child(left).child(right);
    // end

    // code: Custom Content
    let custom_pop = Popover::new(&s.ui, "pop-custom", s.pages.popover.custom)
        .width(256.0)
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.custom = open);
    let sign_out = custom_pop
        .close_button(Button::new("Sign Out").ghost().size(Size::Sm))
        .justify_start()
        .with(|e| e.grow(1.0).shrink().flex_basis(0.0))
        .build(k);
    let profile =
        Button::new("Profile").size(Size::Sm).justify_start().with(|e| e.grow(1.0).shrink().flex_basis(0.0)).build(k);
    let user = row().items_center().gap(12.0).child(el().size(40.0, 40.0).radius(20.0).fill(k.recessed)).child(
        col()
            .child(Text::new("Jane Doe").bold().leading(24.0).build(k))
            .child(Text::new("jane@example.com").size(Size::Sm).secondary().build(k)),
    );
    let footer = row()
        .w_full()
        .mt(12.0)
        .pt(12.0)
        .gap(8.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.hairline)
        .border_layout()
        .child(profile)
        .child(sign_out);
    let custom = custom_pop.content(col().w_full().child(user).child(footer)).build(
        Button::new("User Profile").build(k),
        k,
        layer,
    );
    // end

    // code: Open on Hover
    let hover_pop = Popover::new(&s.ui, "pop-hover", s.pages.popover.hover)
        .open_on_hover(0.2)
        .title("Hover Triggered")
        .description("This popover opens on hover with a 200ms delay. It can still contain interactive content like buttons and links.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.hover = open);
    let got_it = hover_pop.close_button(Button::new("Got it").size(Size::Sm)).build(k);
    let hover = hover_pop.content(row().mt(12.0).child(got_it)).build(Button::new("Hover Me").build(k), k, layer);
    // end

    // As in a browser's table, each of two rows has half of the line between them.
    // code: Virtual Anchor
    let rows = [("api-gateway", "Active"), ("auth-service", "Active"), ("worker-prod", "Paused")];
    let head_cell = |label: &str| Text::new(label).size(Size::Sm).bold().build(k);
    let header = row()
        .w_full()
        .fill(k.elevated)
        .child(row().grow(1.723).shrink().flex_basis(0.0).px(16.0).py(8.0).child(head_cell("Name")))
        .child(row().grow(1.0).shrink().flex_basis(0.0).px(16.0).py(8.0).child(head_cell("Status")))
        .child(row().w(48.0).px(16.0).py(8.0));
    let mut table = col().w_full().radius(8.0).border(1.0, k.hairline).border_layout().clip_rounded(8.0).child(header);
    for (i, (name, status)) in rows.into_iter().enumerate() {
        let selected = s.pages.popover.selected == Some(i);
        let actions = Button::icon_only(&icons::DOTS_THREE, format!("Actions for {name}"))
            .ghost()
            .size(Size::Xs)
            .on_press(move |s: &mut crate::State| s.pages.popover.selected = Some(i))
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
            .pt(if i > 0 { 0.5 } else { 0.0 })
            .pb(if i < rows.len() - 1 { 0.5 } else { 0.0 });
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
                    s.pages.popover.selected = None;
                }
            });
        let close = pop.close_button(Button::new("Close").size(Size::Sm)).build(k);
        let anchor = pop.content(row().mt(12.0).child(close)).build(line, k, layer).w_full();
        table = table.child(anchor);
    }
    // end

    // code: Gap
    let gap = Popover::new(&s.ui, "pop-gap", s.pages.popover.gap)
        .gap(24.0)
        .title("Gap of 24 points")
        .description("The panel sits 24 points from the trigger.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.gap = open)
        .build(Button::new("Open with gap").build(k), k, layer);
    // end

    // code: Align offset
    let align_offset = Popover::new(&s.ui, "pop-offset", s.pages.popover.offset)
        .align(Align::Start)
        .align_offset(16.0)
        .title("Aligned start, offset 16 points")
        .description("The panel moves 16 points along the trigger's edge.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.offset = open)
        .build(Button::new("Open with offset").build(k), k, layer);
    // end

    // code: Anchor
    let by_key = Popover::new(&s.ui, "pop-anchor-key", s.pages.popover.anchor_key)
        .anchor("pop-anchor-target")
        .title("Anchored by key")
        .description("The panel points at the Anchor target button, not at its own trigger.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.anchor_key = open);
    let (w, h) = rune::memo::window_size().unwrap_or((1024.0, 768.0));
    let by_rect = Popover::new(&s.ui, "pop-anchor-rect", s.pages.popover.anchor_rect)
        .anchor([w * 0.5 - 0.5, h * 0.5 - 0.5, 1.0, 1.0])
        .title("Anchored by rectangle")
        .description("The panel points at a point in the middle of the window.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.anchor_rect = open);
    let anchor = row()
        .flex_wrap()
        .gap(16.0)
        .items_center()
        .child(Button::new("Anchor target").key("pop-anchor-target").build(k))
        .child(by_key.build(Button::new("Open by key").build(k), k, layer))
        .child(by_rect.build(Button::new("Open by rectangle").build(k), k, layer));
    // end

    // code: Modal
    let counter = Button::new("Press me").on_press(|s: &mut crate::State| s.pages.popover.modal_clicks += 1).build(k);
    let pressed = Text::new(format!("Page button presses: {}", s.pages.popover.modal_clicks)).size(Size::Sm).build(k);
    let non_modal = Popover::new(&s.ui, "pop-modal-0", s.pages.popover.modal[0])
        .modal(Modality::NonModal)
        .title("Non-modal")
        .description("With this panel open, press outside, scroll outside, and press Tab.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.modal[0] = open)
        .build(Button::new("Non-modal").build(k), k, layer);
    let trap_focus = Popover::new(&s.ui, "pop-modal-1", s.pages.popover.modal[1])
        .modal(Modality::TrapFocus)
        .title("Trap focus")
        .description("With this panel open, press outside, scroll outside, and press Tab.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.modal[1] = open)
        .build(Button::new("Trap focus").build(k), k, layer);
    let modal = Popover::new(&s.ui, "pop-modal-2", s.pages.popover.modal[2])
        .modal(Modality::Modal)
        .title("Modal")
        .description("With this panel open, press outside, scroll outside, and press Tab.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.modal[2] = open)
        .build(Button::new("Modal").build(k), k, layer);
    let modal_row = row().flex_wrap().gap(12.0).items_center().child(non_modal).child(trap_focus).child(modal);
    let scroll_text = col()
        .w(240.0)
        .max_h(120.0)
        .gap(8.0)
        .scroll(ScrollSpec::default())
        .focusable(true)
        .focus_ring(2.0, 0.0, k.brand)
        .label("Scrollable text")
        .children((1..=12).map(|i| {
            Text::new(format!("Paragraph {i}. Scroll this text while a panel is open to see whether the page reacts."))
                .size(Size::Sm)
                .build(k)
        }));
    let modal_demo = col()
        .gap(12.0)
        .child(row().items_center().gap(12.0).child(counter).child(pressed))
        .child(modal_row)
        .child(scroll_text);
    // end

    // code: No arrow
    let start = Popover::new(&s.ui, "pop-arrow-0", s.pages.popover.arrow[0])
        .arrow(false)
        .align(Align::Start)
        .align_offset(0.0)
        .title("Start")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.arrow[0] = open)
        .build(Button::new("Start").build(k), k, layer);
    let start_offset = Popover::new(&s.ui, "pop-arrow-1", s.pages.popover.arrow[1])
        .arrow(false)
        .align(Align::Start)
        .align_offset(16.0)
        .title("Start, offset 16")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.arrow[1] = open)
        .build(Button::new("Start, offset 16").build(k), k, layer);
    let centre = Popover::new(&s.ui, "pop-arrow-2", s.pages.popover.arrow[2])
        .arrow(false)
        .align(Align::Center)
        .align_offset(0.0)
        .title("Centre")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.arrow[2] = open)
        .build(Button::new("Centre").build(k), k, layer);
    let centre_offset = Popover::new(&s.ui, "pop-arrow-3", s.pages.popover.arrow[3])
        .arrow(false)
        .align(Align::Center)
        .align_offset(16.0)
        .title("Centre, offset 16")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.arrow[3] = open)
        .build(Button::new("Centre, offset 16").build(k), k, layer);
    let end = Popover::new(&s.ui, "pop-arrow-4", s.pages.popover.arrow[4])
        .arrow(false)
        .align(Align::End)
        .align_offset(0.0)
        .title("End")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.arrow[4] = open)
        .build(Button::new("End").build(k), k, layer);
    let end_offset = Popover::new(&s.ui, "pop-arrow-5", s.pages.popover.arrow[5])
        .arrow(false)
        .align(Align::End)
        .align_offset(16.0)
        .title("End, offset 16")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.arrow[5] = open)
        .build(Button::new("End, offset 16").build(k), k, layer);
    let arrows = row()
        .flex_wrap()
        .gap(12.0)
        .items_center()
        .child(start)
        .child(start_offset)
        .child(centre)
        .child(centre_offset)
        .child(end)
        .child(end_offset);
    // end

    // code: Open change complete
    let complete = Popover::new(&s.ui, "pop-complete", s.pages.popover.complete_open)
        .title("Completion callback")
        .description("The text next to the trigger counts each completed open and close.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.complete_open = open)
        .on_open_change_complete(|s: &mut crate::State, open| {
            s.pages.popover.complete_count += 1;
            s.pages.popover.complete_last = Some(open);
        });
    let last = s.pages.popover.complete_last.map_or("none".to_owned(), |open| open.to_string());
    let reported = Text::new(format!("Reported {} times, last value {last}", s.pages.popover.complete_count))
        .size(Size::Sm)
        .build(k)
        .key("pop-complete-count");
    let open_change_complete = row()
        .flex_wrap()
        .gap(12.0)
        .items_center()
        .child(complete.build(Button::new("Open counted").build(k), k, layer))
        .child(reported);
    // end

    // code: Open on hover, default delay
    let hover_default = Popover::new(&s.ui, "pop-hover-default", s.pages.popover.hover_default)
        .open_on_hover(None)
        .title("Default hover delay")
        .description("This popover opens 300 milliseconds after the pointer rests on its trigger.")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.hover_default = open)
        .content(row().mt(12.0).child(Button::new("Inner action").size(Size::Sm).build(k)))
        .build(Button::new("Hover for default").build(k), k, layer);
    // end

    // code: Focus on open and close
    let focus_target = Button::new("Final focus target")
        .on_press(|s: &mut crate::State| s.pages.popover.focus_pressed = "target".to_owned())
        .build(k)
        .key("pop-focus-final");
    let focus_panel = Button::new("Panel button")
        .on_press(|s: &mut crate::State| s.pages.popover.focus_pressed = "panel".to_owned())
        .build(k)
        .key("pop-focus-input");
    let focus = Popover::new(&s.ui, "pop-focus", s.pages.popover.focus)
        .title("Focus on open and close")
        .description("Focus goes to the button in this panel when it opens, and back to the target when it closes.")
        .initial_focus("pop-focus-input")
        .final_focus("pop-focus-final")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.focus = open)
        .content(row().mt(12.0).child(focus_panel))
        .build(Button::new("Open with focus").build(k), k, layer);
    let hover_input = Button::new("Hover panel button")
        .on_press(|s: &mut crate::State| s.pages.popover.focus_pressed = "hover panel".to_owned())
        .build(k)
        .key("pop-focus-hover-input");
    let focus_hover = Popover::new(&s.ui, "pop-focus-hover", s.pages.popover.focus_hover)
        .open_on_hover(None)
        .title("Hover opens without focus")
        .description("A panel opened by hover takes no focus.")
        .initial_focus("pop-focus-hover-input")
        .final_focus("pop-focus-final")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.focus_hover = open)
        .content(row().mt(12.0).child(hover_input))
        .build(Button::new("Hover with focus").build(k), k, layer);
    let missing = Popover::new(&s.ui, "pop-focus-missing", s.pages.popover.focus_missing)
        .title("Missing final key")
        .description("The final focus key names no element, so the focus goes back to the trigger.")
        .final_focus("no-such-key")
        .on_open_change(|s: &mut crate::State, open| s.pages.popover.focus_missing = open)
        .build(Button::new("Missing key").build(k), k, layer);
    let focus_row =
        row().flex_wrap().gap(12.0).items_center().child(focus).child(focus_hover).child(missing).child(focus_target);
    let last = if s.pages.popover.focus_pressed.is_empty() {
        "none".to_owned()
    } else {
        s.pages.popover.focus_pressed.clone()
    };
    let readout = Text::new(format!("Last pressed: {last}")).size(Size::Sm).build(k).key("pop-focus-pressed");
    let focus_demo = col().gap(8.0).child(focus_row).child(readout);
    // end

    vec![
        ("Default", hero),
        ("Basic", basic),
        ("Legacy Content", legacy),
        ("Scrollable content", scrollable),
        ("CSS variables", css),
        ("With Close Button", with_close),
        ("Positioning", positioning),
        ("Custom Content", custom),
        ("Open on Hover", hover),
        ("Virtual Anchor", table),
        ("Gap", gap),
        ("Align offset", align_offset),
        ("Anchor", anchor),
        ("Modal", modal_demo),
        ("No arrow", arrows),
        ("Open change complete", open_change_complete),
        ("Open on hover, default delay", hover_default),
        ("Focus on open and close", focus_demo),
    ]
}
