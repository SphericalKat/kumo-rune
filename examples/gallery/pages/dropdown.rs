use kumo_rune::{Button, Dropdown, DropdownItem, Size, Submenu, Text, Theme, icons};
use rune::{Color, Cursor, El, LoopSpec, col, el, row};

use super::Demos;

pub struct State {
    basic: bool,
    basic2: bool,
    inset: bool,
    onclick: bool,
    last: Option<&'static str>,
    checkbox: bool,
    show_sidebar: bool,
    line_numbers: bool,
    word_wrap: bool,
    nested: bool,
    language: &'static str,
    timezone: &'static str,
    avatar: bool,
    links: bool,
    long: bool,
    close_on_click: bool,
    close_check: bool,
    close_radio: &'static str,
    hover_off: bool,
    tracked: bool,
    highlighted: Option<String>,
    sub_controlled: bool,
    sub_controlled_open: bool,
    sub_default: bool,
    sub_disabled: bool,
    sub_esc: bool,
    hover_root: bool,
    hover_slow: bool,
    sub_hover_off: bool,
    sub_hover_off_open: bool,
    sub_hover_delays: bool,
    sub_hover_delays_open: bool,
    hover_both: bool,
    hover_both_open: bool,
    hover_both_sub: bool,
    hover_close: bool,
    hover_close_open: bool,
    hover_close_sub: bool,
    anchored_open: bool,
    rect_open: bool,
    modal_open: bool,
    outside_presses: u32,
    sub_anchored_open: bool,
    sub_root_open: bool,
    complete_open: bool,
    final_open: bool,
    final_missing_open: bool,
    esc_open: bool,
    esc_sub_open: bool,
    esc_menu: String,
    esc_sub: String,
    esc_menu_n: u32,
    esc_sub_n: u32,
    complete_menu: String,
    complete_sub_open: bool,
    complete_sub: String,
    complete_menu_n: u32,
    complete_sub_n: u32,
}

impl Default for State {
    fn default() -> State {
        State {
            basic: false,
            basic2: false,
            inset: false,
            onclick: false,
            last: None,
            checkbox: false,
            show_sidebar: true,
            line_numbers: false,
            word_wrap: true,
            nested: false,
            language: "en",
            timezone: "America/Los_Angeles",
            avatar: false,
            links: false,
            long: false,
            close_on_click: false,
            close_check: true,
            close_radio: "one",
            hover_off: false,
            tracked: false,
            highlighted: None,
            sub_controlled: false,
            sub_controlled_open: false,
            sub_default: false,
            sub_disabled: false,
            sub_esc: false,
            hover_root: false,
            hover_slow: false,
            sub_hover_off: false,
            sub_hover_off_open: false,
            sub_hover_delays: false,
            sub_hover_delays_open: false,
            hover_both: false,
            hover_both_open: false,
            hover_both_sub: false,
            hover_close: false,
            hover_close_open: false,
            hover_close_sub: false,
            anchored_open: false,
            rect_open: false,
            modal_open: false,
            outside_presses: 0,
            sub_anchored_open: false,
            sub_root_open: false,
            complete_open: false,
            final_open: false,
            final_missing_open: false,
            esc_open: false,
            esc_sub_open: false,
            esc_menu: String::from("none"),
            esc_sub: String::from("none"),
            esc_menu_n: 0,
            esc_sub_n: 0,
            complete_menu: String::from("none"),
            complete_sub_open: false,
            complete_sub: String::from("none"),
            complete_menu_n: 0,
            complete_sub_n: 0,
        }
    }
}

const LANGUAGES: [(&str, &str); 10] = [
    ("de", "Deutsch"),
    ("en", "English"),
    ("es", "Espa\u{f1}ol"),
    ("fr", "Fran\u{e7}ais"),
    ("it", "Italiano"),
    ("pt", "Portugu\u{ea}s"),
    ("ko", "\u{d55c}\u{ad6d}\u{c5b4}"),
    ("ja", "\u{65e5}\u{672c}\u{8a9e}"),
    ("zh-CN", "\u{7b80}\u{4f53}\u{4e2d}\u{6587}"),
    ("zh-TW", "\u{7e41}\u{9ad4}\u{4e2d}\u{6587}"),
];

const TIMEZONES: [(&str, &str); 7] = [
    ("America/Los_Angeles", "Pacific Time (PT)"),
    ("America/Denver", "Mountain Time (MT)"),
    ("America/Chicago", "Central Time (CT)"),
    ("America/New_York", "Eastern Time (ET)"),
    ("Europe/London", "Greenwich Mean Time (GMT)"),
    ("Europe/Paris", "Central European Time (CET)"),
    ("Asia/Tokyo", "Japan Standard Time (JST)"),
];

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.dropdown
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.dropdown;
    let basic = Dropdown::new(&s.ui, "dd-basic", "Add", page.basic)
        .item(DropdownItem::new("Worker"))
        .item(DropdownItem::new("Pages"))
        .item(DropdownItem::new("KV Namespace"))
        .on_open_change(|s: &mut crate::State, open| state(s).basic = open)
        .build(Button::new("Add").icon(&icons::PLUS), k, layer);
    let basic2 = Dropdown::new(&s.ui, "dd-basic2", "Add", page.basic2)
        .item(DropdownItem::new("Worker"))
        .item(DropdownItem::new("Pages"))
        .item(DropdownItem::new("KV Namespace"))
        .on_open_change(|s: &mut crate::State, open| state(s).basic2 = open)
        .build(Button::new("Add").icon(&icons::PLUS), k, layer);
    let inset = Dropdown::new(&s.ui, "dd-inset", "Edit", page.inset)
        .item(DropdownItem::new("Rename").icon(&icons::PENCIL_SIMPLE))
        .item(DropdownItem::new("Duplicate").icon(&icons::COPY))
        .separator()
        .item(DropdownItem::new("Move to folder"))
        .item(DropdownItem::new("Add to favorites"))
        .separator()
        .item(DropdownItem::new("Delete").icon(&icons::TRASH).danger())
        .on_open_change(|s: &mut crate::State, open| state(s).inset = open)
        .build(Button::new("Edit"), k, layer);
    let refresh = glyph_spin(&icons::ARROWS_CLOCKWISE, k.text_default);
    let actions = Dropdown::new(&s.ui, "dd-onclick", "Actions", page.onclick)
        .item(DropdownItem::new("Duplicate").icon(&icons::COPY).on_press(|s: &mut crate::State| {
            state(s).last = Some("Duplicated");
        }))
        .item(DropdownItem::new("Rename").icon(&icons::PENCIL_SIMPLE).on_press(|s: &mut crate::State| {
            state(s).last = Some("Renamed");
        }))
        .item(DropdownItem::new("Refresh").leading(refresh).on_press(|s: &mut crate::State| {
            state(s).last = Some("Refreshed");
        }))
        .separator()
        .item(DropdownItem::new("Delete").icon(&icons::TRASH).danger().on_press(|s: &mut crate::State| {
            state(s).last = Some("Deleted");
        }))
        .on_open_change(|s: &mut crate::State, open| state(s).onclick = open)
        .build(Button::new("Actions"), k, layer);
    let mut onclick = col().items_start().gap(8.0).child(actions);
    if let Some(last) = page.last {
        onclick = onclick.child(
            row().child(Text::new("Last action: ").size(Size::Sm).secondary().build(k))
                .child(Text::new(last).size(Size::Sm).build(k)),
        );
    }
    let checkbox = Dropdown::new(&s.ui, "dd-checkbox", "View Options", page.checkbox)
        .label("Display")
        .item(
            DropdownItem::new("Show sidebar")
                .checkbox(page.show_sidebar)
                .on_checked_change(|s: &mut crate::State, on| state(s).show_sidebar = on),
        )
        .item(
            DropdownItem::new("Show line numbers")
                .checkbox(page.line_numbers)
                .on_checked_change(|s: &mut crate::State, on| state(s).line_numbers = on),
        )
        .item(
            DropdownItem::new("Word wrap")
                .checkbox(page.word_wrap)
                .on_checked_change(|s: &mut crate::State, on| state(s).word_wrap = on),
        )
        .on_open_change(|s: &mut crate::State, open| state(s).checkbox = open)
        .build(Button::new("View Options"), k, layer);
    let languages = Submenu::new().radio_group(LANGUAGES.iter().map(|(code, name)| {
        DropdownItem::new(*name).radio(page.language == *code).on_press(move |s: &mut crate::State| {
            state(s).language = code;
        })
    }));
    let timezones = Submenu::new().radio_group(TIMEZONES.iter().map(|(value, name)| {
        DropdownItem::new(*name).radio(page.timezone == *value).on_press(move |s: &mut crate::State| {
            state(s).timezone = value;
        })
    }));
    let nested = Dropdown::new(&s.ui, "dd-nested", "Account", page.nested)
        .item(DropdownItem::new("Profile").icon(&icons::USER))
        .item(DropdownItem::new("Billing").icon(&icons::CREDIT_CARD))
        .item(DropdownItem::new("Dark mode").icon(&icons::MOON))
        .submenu(DropdownItem::new("Language").icon(&icons::GLOBE), languages)
        .submenu(DropdownItem::new("Set Timezone").icon(&icons::CLOCK_DUOTONE), timezones)
        .separator()
        .item(DropdownItem::new("Log out").icon(&icons::SIGN_OUT).danger())
        .on_open_change(|s: &mut crate::State, open| state(s).nested = open)
        .build(Button::new("Account").icon(&icons::USER), k, layer);
    let avatar_trigger = el()
        .size(32.0, 32.0)
        .radius(16.0)
        .role("button")
        .label("MR")
        .cursor(Cursor::Pointer)
        .no_focus_ring()
        .child(
            el().size(32.0, 32.0)
                .radius(16.0)
                .fill(k.brand)
                .center()
                .child(Text::new("MR").size(Size::Sm).bold().build(k).color(Color::WHITE)),
        );
    let avatar = Dropdown::new(&s.ui, "dd-avatar", "Account", page.avatar)
        .item(DropdownItem::new("Profile").icon(&icons::USER))
        .item(DropdownItem::new("Settings").icon(&icons::GEAR))
        .separator()
        .item(DropdownItem::new("Log out").icon(&icons::SIGN_OUT).danger())
        .on_open_change(|s: &mut crate::State, open| state(s).avatar = open)
        .build(avatar_trigger, k, layer);
    let links = Dropdown::new(&s.ui, "dd-links", "Resources", page.links)
        .item(DropdownItem::new("Settings").icon(&icons::GEAR).href("/settings"))
        .item(DropdownItem::new("Documentation").icon(&icons::BOOK_OPEN).href("/docs"))
        .separator()
        .item(DropdownItem::new("Developer Docs").icon(&icons::ARROW_SQUARE_OUT).href("https://developers.cloudflare.com"))
        .on_open_change(|s: &mut crate::State, open| state(s).links = open)
        .build(Button::new("Resources"), k, layer);
    let long = (1..=30).fold(Dropdown::new(&s.ui, "dd-long", "Open long list", page.long), |d, i| {
        d.item(DropdownItem::new(format!("Option {i}")))
    })
    .on_open_change(|s: &mut crate::State, open| state(s).long = open)
    .build(Button::new("Open long list"), k, layer);
    let close_on_click = Dropdown::new(&s.ui, "dd-close-on-click", "Close on click", page.close_on_click)
        .item(DropdownItem::new("Plain closes"))
        .item(DropdownItem::new("Plain stays open").close_on_click(false))
        .item(DropdownItem::new("Link closes").href("/settings").close_on_click(true))
        .item(
            DropdownItem::new("Checkbox closes")
                .checkbox(page.close_check)
                .close_on_click(true)
                .on_checked_change(|s: &mut crate::State, on| state(s).close_check = on),
        )
        .radio_group([DropdownItem::new("Radio stays open").radio(page.close_radio == "one").on_press(
            |s: &mut crate::State| state(s).close_radio = "one",
        )])
        .on_open_change(|s: &mut crate::State, open| state(s).close_on_click = open)
        .build(Button::new("Close on click"), k, layer);
    let hover_off = Dropdown::new(&s.ui, "dd-hover-off", "Hover off", page.hover_off)
        .item(DropdownItem::new("Alpha"))
        .item(DropdownItem::new("Beta"))
        .item(DropdownItem::new("Gamma"))
        .highlight_item_on_hover(false)
        .on_open_change(|s: &mut crate::State, open| state(s).hover_off = open)
        .build(Button::new("Hover off"), k, layer);
    let tracked = Dropdown::new(&s.ui, "dd-tracked", "Track highlight", page.tracked)
        .item(DropdownItem::new("Alpha"))
        .item(DropdownItem::new("Beta"))
        .item(DropdownItem::new("Gamma"))
        .on_item_highlighted(|s: &mut crate::State, item| state(s).highlighted = item.map(str::to_owned))
        .on_open_change(|s: &mut crate::State, open| state(s).tracked = open)
        .build(Button::new("Track highlight"), k, layer);
    let tracked_demo = col().items_start().gap(8.0).child(tracked).child(
        row()
            .child(Text::new("Highlighted: ").size(Size::Sm).secondary().build(k))
            .child(
                Text::new(page.highlighted.clone().unwrap_or_else(|| "none".into()))
                    .size(Size::Sm)
                    .build(k),
            ),
    );
    let sub_controlled = Dropdown::new(&s.ui, "dd-sub-controlled", "Controlled submenu", page.sub_controlled)
        .item(DropdownItem::new("Alpha"))
        .submenu(
            DropdownItem::new("More"),
            Submenu::new()
                .item(DropdownItem::new("Delta"))
                .item(DropdownItem::new("Epsilon"))
                .open(page.sub_controlled_open)
                .on_open_change(|s: &mut crate::State, open| state(s).sub_controlled_open = open),
        )
        .item(DropdownItem::new("Gamma"))
        .on_open_change(|s: &mut crate::State, open| state(s).sub_controlled = open)
        .build(Button::new("Controlled submenu"), k, layer);
    let sub_controlled_demo = col().items_start().gap(8.0).child(sub_controlled).child(
        row()
            .child(Text::new("Submenu open: ").size(Size::Sm).secondary().build(k))
            .child(Text::new(if page.sub_controlled_open { "true" } else { "false" }).size(Size::Sm).build(k)),
    );
    let sub_default = Dropdown::new(&s.ui, "dd-sub-default", "Default open submenu", page.sub_default)
        .item(DropdownItem::new("Alpha"))
        .submenu(
            DropdownItem::new("More"),
            Submenu::new().item(DropdownItem::new("Delta")).item(DropdownItem::new("Epsilon")).default_open(),
        )
        .item(DropdownItem::new("Gamma"))
        .on_open_change(|s: &mut crate::State, open| state(s).sub_default = open)
        .build(Button::new("Default open submenu"), k, layer);
    let sub_disabled = Dropdown::new(&s.ui, "dd-sub-disabled", "Disabled submenu", page.sub_disabled)
        .item(DropdownItem::new("Alpha"))
        .submenu(
            DropdownItem::new("More"),
            Submenu::new().item(DropdownItem::new("Delta")).item(DropdownItem::new("Epsilon")).disabled(true),
        )
        .item(DropdownItem::new("Gamma"))
        .on_open_change(|s: &mut crate::State, open| state(s).sub_disabled = open)
        .build(Button::new("Disabled submenu"), k, layer);
    let sub_esc = Dropdown::new(&s.ui, "dd-sub-esc", "Escape closes menu", page.sub_esc)
        .item(DropdownItem::new("Alpha"))
        .submenu(
            DropdownItem::new("More"),
            Submenu::new()
                .item(DropdownItem::new("Delta"))
                .item(DropdownItem::new("Epsilon"))
                .close_parent_on_esc(true),
        )
        .item(DropdownItem::new("Gamma"))
        .on_open_change(|s: &mut crate::State, open| state(s).sub_esc = open)
        .build(Button::new("Escape closes menu"), k, layer);
    let hover_root = Dropdown::new(&s.ui, "dd-hover-root", "Open on hover", page.hover_root)
        .item(DropdownItem::new("Alpha"))
        .item(DropdownItem::new("Beta"))
        .item(DropdownItem::new("Gamma"))
        .open_on_hover(true)
        .on_open_change(|s: &mut crate::State, open| state(s).hover_root = open)
        .build(Button::new("Open on hover"), k, layer);
    let hover_root_demo = col().items_start().gap(8.0).child(hover_root).child(
        row()
            .child(Text::new("Open: ").size(Size::Sm).secondary().build(k))
            .child(Text::new(if page.hover_root { "true" } else { "false" }).size(Size::Sm).build(k)),
    );
    let hover_slow = Dropdown::new(&s.ui, "dd-hover-slow", "Hover delays", page.hover_slow)
        .item(DropdownItem::new("Alpha"))
        .item(DropdownItem::new("Beta"))
        .item(DropdownItem::new("Gamma"))
        .open_on_hover(true)
        .delay(0.3)
        .close_delay(0.2)
        .on_open_change(|s: &mut crate::State, open| state(s).hover_slow = open)
        .build(Button::new("Hover delays"), k, layer);
    let hover_slow_demo = col().items_start().gap(8.0).child(hover_slow).child(
        row()
            .child(Text::new("Open: ").size(Size::Sm).secondary().build(k))
            .child(Text::new(if page.hover_slow { "true" } else { "false" }).size(Size::Sm).build(k)),
    );
    let sub_hover_off = Dropdown::new(&s.ui, "dd-sub-hover-off", "Submenu hover off", page.sub_hover_off)
        .item(DropdownItem::new("Alpha"))
        .submenu(
            DropdownItem::new("More"),
            Submenu::new()
                .item(DropdownItem::new("Delta"))
                .item(DropdownItem::new("Epsilon"))
                .open_on_hover(false)
                .on_open_change(|s: &mut crate::State, open| state(s).sub_hover_off_open = open),
        )
        .item(DropdownItem::new("Gamma"))
        .on_open_change(|s: &mut crate::State, open| state(s).sub_hover_off = open)
        .build(Button::new("Submenu hover off"), k, layer);
    let sub_hover_off_demo = col().items_start().gap(8.0).child(sub_hover_off).child(
        row()
            .child(Text::new("Submenu open: ").size(Size::Sm).secondary().build(k))
            .child(
                Text::new(if page.sub_hover_off_open { "true" } else { "false" })
                    .size(Size::Sm)
                    .build(k),
            ),
    );
    let sub_hover_delays =
        Dropdown::new(&s.ui, "dd-sub-hover-delays", "Submenu delays", page.sub_hover_delays)
            .item(DropdownItem::new("Alpha"))
            .submenu(
                DropdownItem::new("More"),
                Submenu::new()
                    .item(DropdownItem::new("Delta"))
                    .item(DropdownItem::new("Epsilon"))
                    .delay(0.3)
                    .close_delay(0.2)
                    .on_open_change(|s: &mut crate::State, open| state(s).sub_hover_delays_open = open),
            )
            .item(DropdownItem::new("Gamma"))
            .on_open_change(|s: &mut crate::State, open| state(s).sub_hover_delays = open)
            .build(Button::new("Submenu delays"), k, layer);
    let sub_hover_delays_demo = col().items_start().gap(8.0).child(sub_hover_delays).child(
        row()
            .child(Text::new("Submenu open: ").size(Size::Sm).secondary().build(k))
            .child(
                Text::new(if page.sub_hover_delays_open { "true" } else { "false" })
                    .size(Size::Sm)
                    .build(k),
            ),
    );
    let hover_both = Dropdown::new(&s.ui, "dd-hover-both", "Hover menu with submenu", page.hover_both)
        .item(DropdownItem::new("Alpha"))
        .submenu(
            DropdownItem::new("More"),
            Submenu::new()
                .item(DropdownItem::new("Delta"))
                .item(DropdownItem::new("Epsilon"))
                .delay(0.1)
                .close_delay(0.2)
                .on_open_change(|s: &mut crate::State, open| state(s).hover_both_sub = open),
        )
        .item(DropdownItem::new("Gamma"))
        .open_on_hover(true)
        .delay(0.1)
        .close_delay(0.2)
        .on_open_change(|s: &mut crate::State, open| state(s).hover_both_open = open)
        .build(Button::new("Hover menu with submenu"), k, layer);
    let hover_both_demo = col().items_start().gap(8.0).child(hover_both).child(
        row()
            .child(Text::new("Open: ").size(Size::Sm).secondary().build(k))
            .child(Text::new(if page.hover_both_open { "true" } else { "false" }).size(Size::Sm).build(k)),
    ).child(
        row()
            .child(Text::new("Submenu open: ").size(Size::Sm).secondary().build(k))
            .child(Text::new(if page.hover_both_sub { "true" } else { "false" }).size(Size::Sm).build(k)),
    );
    let hover_close = Dropdown::new(&s.ui, "dd-hover-close", "Hover close timer", page.hover_close)
        .item(DropdownItem::new("Alpha"))
        .submenu(
            DropdownItem::new("More"),
            Submenu::new()
                .item(DropdownItem::new("Delta"))
                .item(DropdownItem::new("Epsilon"))
                .delay(0.1)
                .close_delay(0.5)
                .on_open_change(|s: &mut crate::State, open| state(s).hover_close_sub = open),
        )
        .item(DropdownItem::new("Gamma"))
        .open_on_hover(true)
        .delay(0.1)
        .close_delay(0.5)
        .on_open_change(|s: &mut crate::State, open| state(s).hover_close_open = open)
        .build(Button::new("Hover close timer"), k, layer);
    let hover_close_demo = col().items_start().gap(8.0).child(hover_close).child(
        row()
            .child(Text::new("Open: ").size(Size::Sm).secondary().build(k))
            .child(Text::new(if page.hover_close_open { "true" } else { "false" }).size(Size::Sm).build(k)),
    ).child(
        row()
            .child(Text::new("Submenu open: ").size(Size::Sm).secondary().build(k))
            .child(Text::new(if page.hover_close_sub { "true" } else { "false" }).size(Size::Sm).build(k)),
    );
    let anchor_box = |key: &str, text: &str| {
        row().key(key).w(120.0).h(36.0).items_center().child(Text::new(text).size(Size::Sm).secondary().build(k))
    };
    let anchor_demo = col()
        .items_start()
        .gap(12.0)
        .child(
            row()
                .gap(12.0)
                .items_center()
                .child(anchor_box("dd-anchor-target", "Anchor"))
                .child(
                    Dropdown::new(&s.ui, "dd-anchor", "Anchored menu", page.anchored_open)
                        .item(DropdownItem::new("Alpha"))
                        .item(DropdownItem::new("Beta"))
                        .anchor("dd-anchor-target")
                        .on_open_change(|s: &mut crate::State, open| state(s).anchored_open = open)
                        .build(Button::new("Anchored menu"), k, layer),
                )
                .child(Button::new("Outside").on_press(|s: &mut crate::State| state(s).outside_presses += 1).build(k)),
        )
        .child(Text::new(format!("Outside presses: {}", page.outside_presses)).size(Size::Sm).secondary().build(k));
    let anchor_rect_demo = col().items_start().gap(8.0).child(
        Dropdown::new(&s.ui, "dd-anchor-rect", "Menu at a rect", page.rect_open)
            .item(DropdownItem::new("Alpha"))
            .item(DropdownItem::new("Beta"))
            .anchor([260.0, 300.0, 24.0, 24.0])
            .on_open_change(|s: &mut crate::State, open| state(s).rect_open = open)
            .build(Button::new("Menu at a rect"), k, layer),
    );
    let complete_demo = col().items_start().gap(8.0).child(
        Dropdown::new(&s.ui, "dd-complete", "Motion ends", page.complete_open)
            .item(DropdownItem::new("Alpha"))
            .submenu(
                DropdownItem::new("More"),
                Submenu::new()
                    .item(DropdownItem::new("Delta"))
                    .on_open_change(|s: &mut crate::State, open| state(s).complete_sub_open = open)
                    .on_open_change_complete(|s: &mut crate::State, open| {
                        state(s).complete_sub = open.to_string();
                        state(s).complete_sub_n += 1;
                    }),
            )
            .on_open_change(|s: &mut crate::State, open| state(s).complete_open = open)
            .on_open_change_complete(|s: &mut crate::State, open| {
                state(s).complete_menu = open.to_string();
                state(s).complete_menu_n += 1;
            })
            .build(Button::new("Motion ends"), k, layer),
    ).child(Text::new(format!("Menu motion ended with open = {} (reports: {})", page.complete_menu, page.complete_menu_n)).size(Size::Sm).secondary().build(k))
    .child(Text::new(format!("Submenu motion ended with open = {} (reports: {})", page.complete_sub, page.complete_sub_n)).size(Size::Sm).secondary().build(k));
    let final_focus_demo = row().gap(12.0).items_center().child(
        Dropdown::new(&s.ui, "dd-final", "Final focus menu", page.final_open)
            .item(DropdownItem::new("Alpha"))
            .item(DropdownItem::new("Beta"))
            .final_focus("dd-final-target")
            .on_open_change(|s: &mut crate::State, open| state(s).final_open = open)
            .build(Button::new("Final focus menu"), k, layer),
    ).child(
        Dropdown::new(&s.ui, "dd-final-missing", "Missing target menu", page.final_missing_open)
            .item(DropdownItem::new("Alpha"))
            .item(DropdownItem::new("Beta"))
            .final_focus("dd-no-such-target")
            .on_open_change(|s: &mut crate::State, open| state(s).final_missing_open = open)
            .build(Button::new("Missing target menu"), k, layer),
    ).child(
        Button::new("Focus target").key("dd-final-target").build(k),
    );
    let esc_demo = col().items_start().gap(8.0).child(
        Dropdown::new(&s.ui, "dd-esc-parent", "Esc closes parent", page.esc_open)
            .item(DropdownItem::new("Alpha"))
            .submenu(
                DropdownItem::new("More"),
                Submenu::new()
                    .close_parent_on_esc(true)
                    .item(DropdownItem::new("Delta"))
                    .on_open_change(|s: &mut crate::State, open| state(s).esc_sub_open = open)
                    .on_open_change_complete(|s: &mut crate::State, open| {
                        state(s).esc_sub = open.to_string();
                        state(s).esc_sub_n += 1;
                    }),
            )
            .on_open_change(|s: &mut crate::State, open| state(s).esc_open = open)
            .on_open_change_complete(|s: &mut crate::State, open| {
                state(s).esc_menu = open.to_string();
                state(s).esc_menu_n += 1;
            })
            .build(Button::new("Esc closes parent"), k, layer),
    ).child(Text::new(format!("Menu motion ended with open = {} (reports: {})", page.esc_menu, page.esc_menu_n)).size(Size::Sm).secondary().build(k))
    .child(Text::new(format!("Submenu motion ended with open = {} (reports: {})", page.esc_sub, page.esc_sub_n)).size(Size::Sm).secondary().build(k));
    let modal_demo = row().gap(12.0).items_center().child(
        Dropdown::new(&s.ui, "dd-modal", "Non-modal menu", page.modal_open)
            .item(DropdownItem::new("Alpha"))
            .item(DropdownItem::new("Beta"))
            .modal(false)
            .on_open_change(|s: &mut crate::State, open| state(s).modal_open = open)
            .build(Button::new("Non-modal menu"), k, layer),
    ).child(
        Button::new("Outside").on_press(|s: &mut crate::State| state(s).outside_presses += 1).build(k),
    ).child(Text::new(format!("Outside presses: {}", page.outside_presses)).size(Size::Sm).secondary().build(k));
    let sub_anchor_demo = col().items_start().gap(56.0).child(anchor_box("dd-sub-anchor-target", "Anchor")).child(
        Dropdown::new(&s.ui, "dd-sub-anchor", "Submenu anchored", page.sub_root_open)
            .submenu(
                DropdownItem::new("More"),
                Submenu::new()
                    .item(DropdownItem::new("Delta"))
                    .item(DropdownItem::new("Epsilon"))
                    .anchor("dd-sub-anchor-target")
                    .on_open_change(|s: &mut crate::State, open| state(s).sub_anchored_open = open),
            )
            .item(DropdownItem::new("Gamma"))
            .on_open_change(|s: &mut crate::State, open| state(s).sub_root_open = open)
            .build(Button::new("Submenu anchored"), k, layer),
    );
    vec![
        ("Default", basic),
        ("Basic Dropdown", basic2),
        ("Inset Items", inset),
        ("Handling Item Clicks", onclick),
        ("Checkbox Items", checkbox),
        ("Nested Menu with Radio Selection", nested),
        ("Custom Trigger with Avatar", avatar),
        ("Navigation Links", links),
        ("Long List", long),
        ("Close on Click", close_on_click),
        ("Highlight Item On Hover Off", hover_off),
        ("Item Highlighted", tracked_demo),
        ("Controlled Submenu", sub_controlled_demo),
        ("Default Open Submenu", sub_default),
        ("Disabled Submenu", sub_disabled),
        ("Close Parent On Esc", sub_esc),
        ("Open On Hover", hover_root_demo),
        ("Hover Delays", hover_slow_demo),
        ("Submenu Hover Off", sub_hover_off_demo),
        ("Submenu Hover Delays", sub_hover_delays_demo),
        ("Hover Menu With Submenu", hover_both_demo),
        ("Hover Close Timer", hover_close_demo),
        ("Anchor To Element", anchor_demo),
        ("Anchor To Rect", anchor_rect_demo),
        ("Non-Modal Menu", modal_demo),
        ("Submenu Anchor To Element", sub_anchor_demo),
        ("Open Change Complete", complete_demo),
        ("Final Focus", final_focus_demo),
        ("Esc Closes Parent", esc_demo),
    ]
}

fn glyph_spin(icon: impl Into<rune::IconSource>, color: Color) -> El {
    el().size(16.0, 16.0).child(rune::icon(icon, 16.0).color(color).a11y_hidden().looping(LoopSpec::rotation(1.0)))
}
