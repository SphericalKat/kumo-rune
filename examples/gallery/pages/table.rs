use kumo_rune::{
    Badge, BadgeVariant, Button, CheckCell, CheckHead, Column, Dropdown, DropdownItem, Size, StickySide, Table,
    TableLayout, Text, Theme, Ui, icons, surface,
};
use rune::{Color, El, Shadow, col, row};

use super::Demos;

pub struct State {
    // code: With Checkbox
    checked: [bool; 3],
    // end
    // code: Selected Row
    selected: [bool; 3],
    // end
    // code: Full
    full: [bool; 5],
    // end
    // code: Sticky Column | Compact Sticky | Full
    menu: Option<String>,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            checked: [false; 3],
            selected: [false, true, false],
            full: [false, true, false, false, false],
            menu: None,
        }
    }
}

const EMAIL: [(&str, &str, &str, Option<&str>); 5] = [
    ("Kumo v1.0.0 released", "Visal In", "5 seconds ago", None),
    ("New Job Offer", "Cloudflare", "10 minutes ago", None),
    ("Daily Email Digest", "Cloudflare", "1 hour ago", Some("promotion")),
    ("GitLab - New Comment", "Rob Knecht", "1 day ago", None),
    ("Out of Office", "Johnnie Lappen", "3 days ago", None),
];

// code: Sticky Column | Compact Sticky
fn tags(words: Option<&str>, k: &Theme) -> El {
    match words {
        Some(tag_text) => row().gap(4.0).child(Badge::new(tag_text, BadgeVariant::Inverted).build(k)),
        None => Text::new("\u{2014}").build(k),
    }
}

fn scroll_card(body: El, k: &Theme) -> El {
    let inner = col().w_full().fill(k.base).child(body);
    let view = col().w_full().radius(8.0).clip_rounded(8.0).scroll_x().fill(k.base).child(inner);
    let ring = Shadow { spread: 1.0, color: k.line, ..Shadow::default() };
    let drop =
        Shadow { y: 1.0, blur: 2.0, color: Color { r: 0.0, g: 0.0, b: 0.0, a: 13.0 / 255.0 }, ..Shadow::default() };
    col().w_full().max_w(448.0).radius(8.0).box_shadow(ring).box_shadow(drop).child(view)
}
// end

// code: Sticky Column | Compact Sticky | Full
fn action_menu(ui: &Ui, k: &Theme, layer: &mut Vec<El>, prefix: &str, i: usize, current: Option<&str>) -> El {
    let key = format!("{prefix}-menu-{i}");
    let open = current == Some(key.as_str());
    let next = key.clone();
    let trigger = Button::icon_only(&icons::DOTS_THREE_BOLD, "More options").ghost().size(Size::Sm).icon_size(16.0);
    Dropdown::new(ui, key, "More options", open)
        .item(DropdownItem::new("View").icon(&icons::EYE))
        .item(DropdownItem::new("Edit").icon(&icons::PENCIL_SIMPLE))
        .separator()
        .item(DropdownItem::new("Delete").icon(&icons::TRASH).danger())
        .on_open_change(move |s: &mut crate::State, open| {
            s.pages.table.menu = open.then(|| next.clone());
        })
        .build(trigger, k, layer)
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = {
        let mut table = Table::new("Emails", [Column::new("Subject"), Column::new("From"), Column::new("Date")]);
        for (subject, from, date, _) in &EMAIL[..3] {
            table = table.row([Text::new(*subject).build(k), Text::new(*from).build(k), Text::new(*date).build(k)]);
        }
        surface(table.build(k), k).w_fit()
    };
    // end

    // code: With Checkbox
    let with_checkbox = {
        let checked = s.pages.table.checked;
        let all = checked.iter().all(|&c| c);
        let any = checked.iter().any(|&c| c);
        let mut table = Table::new(
            "Emails",
            [
                Column::check(CheckHead::new(all).indeterminate(any && !all).label("Select all rows").on_change(
                    |s: &mut crate::State, _| {
                        let all = s.pages.table.checked.iter().all(|&c| c);
                        s.pages.table.checked = [!all; 3];
                    },
                )),
                Column::new("Subject"),
                Column::new("From"),
                Column::new("Date"),
            ],
        );
        for (i, (subject, from, date, _)) in EMAIL[..3].iter().enumerate() {
            table = table.row([
                CheckCell::new(checked[i])
                    .label(format!("Select {subject}"))
                    .on_change(move |s: &mut crate::State, on| s.pages.table.checked[i] = on)
                    .build(k),
                Text::new(*subject).build(k),
                Text::new(*from).build(k),
                Text::new(*date).build(k),
            ]);
        }
        surface(table.build(k), k).w_fit()
    };
    // end

    // code: With Compact Header
    let compact_header = {
        let mut table =
            Table::new("Emails", [Column::new("Subject"), Column::new("From"), Column::new("Date")]).compact();
        for (subject, from, date, _) in &EMAIL[..3] {
            table = table.row([Text::new(*subject).build(k), Text::new(*from).build(k), Text::new(*date).build(k)]);
        }
        surface(table.build(k), k).w_fit()
    };
    // end

    // code: Selected Row
    let selected_row = {
        let selected = s.pages.table.selected;
        let all = selected.iter().all(|&c| c);
        let any = selected.iter().any(|&c| c);
        let mut table = Table::new(
            "Emails",
            [
                Column::check(CheckHead::new(all).indeterminate(any && !all).label("Select all rows").on_change(
                    |s: &mut crate::State, _| {
                        let all = s.pages.table.selected.iter().all(|&c| c);
                        s.pages.table.selected = [!all; 3];
                    },
                )),
                Column::new("Subject"),
                Column::new("From"),
                Column::new("Date"),
            ],
        );
        for (i, (subject, from, date, _)) in EMAIL[..3].iter().enumerate() {
            table = table
                .row([
                    CheckCell::new(selected[i])
                        .label(format!("Select {subject}"))
                        .on_change(move |s: &mut crate::State, on| s.pages.table.selected[i] = on)
                        .build(k),
                    Text::new(*subject).build(k),
                    Text::new(*from).build(k),
                    Text::new(*date).build(k),
                ])
                .selected(selected[i]);
        }
        surface(table.build(k), k).w_fit()
    };
    // end

    // code: Fixed Layout
    let fixed_layout = {
        let mut table = Table::new(
            "Emails",
            [Column::new("Subject"), Column::new("From").width(150.0), Column::new("Date").width(150.0)],
        )
        .layout(TableLayout::Fixed);
        for (subject, from, date, _) in &EMAIL {
            table = table.row([Text::new(*subject).build(k), Text::new(*from).build(k), Text::new(*date).build(k)]);
        }
        surface(table.build(k), k)
    };
    // end

    // code: Sticky Column
    let sticky = {
        let mut table = Table::new(
            "Emails",
            [
                Column::new("Subject"),
                Column::new("From"),
                Column::new("Date"),
                Column::new("Tags"),
                Column::new("").sticky(StickySide::Right).end(),
            ],
        );
        for (i, (subject, from, date, tag_text)) in EMAIL.iter().enumerate() {
            table = table.row([
                Text::new(*subject).build(k),
                Text::new(*from).build(k),
                Text::new(*date).build(k),
                tags(*tag_text, k),
                action_menu(&s.ui, k, layer, "sticky", i, s.pages.table.menu.as_deref()),
            ]);
        }
        scroll_card(table.build(k), k)
    };
    // end

    // code: Compact Sticky
    let compact_sticky = {
        let mut table = Table::new(
            "Emails",
            [
                Column::new("Subject"),
                Column::new("From"),
                Column::new("Date"),
                Column::new("Tags"),
                Column::new("").sticky(StickySide::Right).end(),
            ],
        )
        .compact();
        for (i, (subject, from, date, tag_text)) in EMAIL.iter().enumerate() {
            table = table.row([
                Text::new(*subject).build(k),
                Text::new(*from).build(k),
                Text::new(*date).build(k),
                tags(*tag_text, k),
                action_menu(&s.ui, k, layer, "compact", i, s.pages.table.menu.as_deref()),
            ]);
        }
        scroll_card(table.build(k), k)
    };
    // end

    // code: Full
    let full = {
        let selected = s.pages.table.full;
        let all = selected.iter().all(|&c| c);
        let any = selected.iter().any(|&c| c);
        let mut table = Table::new(
            "Emails",
            [
                Column::check(CheckHead::new(all).indeterminate(any && !all).label("Select all rows").on_change(
                    |s: &mut crate::State, _| {
                        let all = s.pages.table.full.iter().all(|&c| c);
                        s.pages.table.full = [!all; 5];
                    },
                )),
                Column::new("Subject"),
                Column::new("From").width(150.0),
                Column::new("Date").width(120.0),
                Column::new("").width(50.0).end(),
            ],
        )
        .layout(TableLayout::Fixed);
        for (i, (subject, from, date, tag_text)) in EMAIL.iter().enumerate() {
            let subject_cell = row()
                .items_center()
                .gap(8.0)
                .child(rune::icon(&icons::ENVELOPE_SIMPLE, 16.0).color(k.text_default))
                .child(Text::new(*subject).build(k).truncate().shrink())
                .children(
                    tag_text.map(|t| row().ml(8.0).gap(4.0).child(Badge::new(t, BadgeVariant::Inverted).build(k))),
                );
            table = table
                .row([
                    CheckCell::new(selected[i])
                        .label(format!("Select {subject}"))
                        .on_change(move |s: &mut crate::State, on| s.pages.table.full[i] = on)
                        .build(k),
                    subject_cell,
                    Text::new(*from).build(k),
                    Text::new(*date).build(k),
                    action_menu(&s.ui, k, layer, "full", i, s.pages.table.menu.as_deref()),
                ])
                .selected(selected[i]);
        }
        surface(table.build(k), k)
    };
    // end

    // code: Header Content
    let header_content = {
        let mut table = Table::new(
            "Emails",
            [
                Column::el(
                    row().items_center().gap(4.0).child(Text::new("Subject").semibold().build(k)).child(
                        Button::icon_only(&icons::CARET_UP_DOWN, "Sort by subject")
                            .ghost()
                            .size(Size::Sm)
                            .icon_size(16.0)
                            .build(k),
                    ),
                ),
                Column::el(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(rune::icon(&icons::USER, 16.0).color(k.text_subtle))
                        .child(Text::new("From").semibold().build(k)),
                ),
                Column::new("Date"),
            ],
        );
        for (subject, from, date, _) in &EMAIL[..3] {
            table = table.row([Text::new(*subject).build(k), Text::new(*from).build(k), Text::new(*date).build(k)]);
        }
        surface(table.build(k), k).w_fit()
    };
    // end

    vec![
        ("Basic", basic),
        ("With Checkbox", with_checkbox),
        ("With Compact Header", compact_header),
        ("Selected Row", selected_row),
        ("Fixed Layout", fixed_layout),
        ("Sticky Column", sticky),
        ("Compact Sticky", compact_sticky),
        ("Full", full),
        ("Header Content", header_content),
    ]
}
