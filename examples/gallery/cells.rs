use kumo_rune::{
    Autocomplete, Badge, BadgeVariant, Banner, BannerVariant, Button, ButtonGroup, Checkbox, ClipboardText,
    CloudflareLogo, Code, Collapsible, Column, Combobox, CommandPalette, DatePicker, DateValue, Dialog, Dropdown,
    DropdownItem, Flow, Grid, GridVariant, Input, InputArea, InputGroup, Label, LayerCard, LayerDialog, Link,
    LinkVariant, Loader, Meter, Pagination, Popover, RadioGroup, Select, SensitiveInput, Size, SkeletonLine, Slider,
    StatusDot, Switch, Table, TableOfContents, Tabs, TagInput, Text, Theme, Token, Toolbar, Tooltip, icons, kbd, say,
    surface, type_,
};
use rune::{El, TextStyle, col, el, row, text};

use crate::State;

type Cells = Vec<(&'static str, El)>;

pub fn all(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> Cells {
    let mut cells = inputs(s, k, layer);
    cells.extend(toggles(s, k, layer));
    cells.extend(surfaces(s, k, layer));
    cells.extend(navigation(s, k));
    cells.extend(controls(s, k, layer));
    cells.extend(content(s, k, layer));
    cells.extend(table(k));
    cells
}

fn inputs(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> Cells {
    vec![
        (
            "Button",
            col().gap(12.0).children([
                Button::new("Create Worker").icon(&icons::PLUS).build(k),
                Button::new("Create Worker").icon(&icons::PLUS).primary().build(k),
                Button::new("Create Worker").loading(true).build(k),
            ]),
        ),
        (
            "Button Group",
            ButtonGroup::new("Save")
                .child(Button::new("Deploy").primary())
                .child(Button::icon_only(&icons::CARET_DOWN, "More options").primary())
                .build(k),
        ),
        (
            "Input",
            col()
                .w(178.0)
                .gap(12.0)
                .child(
                    Input::new(&s.text)
                        .label("Text")
                        .placeholder("Type something...")
                        .on_edit(|s: &mut State| &mut s.text)
                        .build(k),
                )
                .child(
                    Input::new(&s.invalid)
                        .label("Invalid text")
                        .invalid(true)
                        .on_edit(|s: &mut State| &mut s.invalid)
                        .build(k),
                ),
        ),
        (
            "Tag Input",
            TagInput::new("tags", &s.tags, |s: &mut State| &mut s.tags)
                .placeholder("Add a label")
                .width(280.0)
                .build(k),
        ),
        (
            "Select",
            Select::new(&s.ui, "version", &s.select, |s: &mut State| &mut s.select)
                .name("Select version")
                .placeholder("Select version")
                .width(200.0)
                .option("all", "All deployed versions")
                .option("active", "Active versions")
                .option("specific", "Specific versions")
                .current(s.version.as_deref())
                .on_change(|s: &mut State, id| s.version = Some(id.to_owned()))
                .build(k, layer),
        ),
        (
            "Toolbar",
            Toolbar::new("DNS records")
                .input(
                    Input::new(&s.record)
                        .label("Search DNS records")
                        .placeholder("Search...")
                        .width(178.0)
                        .on_edit(|s: &mut State| &mut s.record),
                )
                .button(Button::icon_only(&icons::MAGNIFYING_GLASS, "Search"))
                .button(Button::icon_only(&icons::PLUS, "Add"))
                .build(k),
        ),
        (
            "Autocomplete",
            el().w(298.0).child(
                Autocomplete::new("fruit", "Fruits", &s.autocomplete, |s: &mut State| &mut s.autocomplete)
                    .placeholder("Search fruits…")
                    .options(["Apple", "Banana", "Cherry", "Grape", "Mango", "Orange"])
                    .build(k, layer),
            ),
        ),
        (
            "Combobox",
            el().w(298.0).child(
                Combobox::new("issue", "Issue", &s.combobox, |s: &mut State| &mut s.combobox)
                    .placeholder("Select an issue...")
                    .option("bug", "bug")
                    .option("documentation", "documentation")
                    .option("enhancement", "enhancement")
                    .option("help wanted", "help wanted")
                    .option("good first issue", "good first issue")
                    .current(s.issue.as_deref())
                    .on_change(|s: &mut State, id| s.issue = id.map(str::to_owned))
                    .build(k, layer),
            ),
        ),
    ]
}

fn toggles(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> Cells {
    vec![
        ("Switch", Switch::new("Switch", s.switch).on_change(|s: &mut State, on| s.switch = on).build(k)),
        ("Dialog", {
            Dialog::new("delete-dialog", "Delete Resource?", s.dialog_open)
                    .text(
                        "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.",
                    )
                    .action(Button::new("Cancel").on_press(|s: &mut State| s.dialog_open = false))
                    .action(Button::new("Delete").destructive().on_press(|s: &mut State| s.dialog_open = false))
                    .on_close(|s: &mut State| s.dialog_open = false)
                    .ui(&s.ui)
                    .build(k, layer);
            Button::new("Delete").on_press(|s: &mut State| s.dialog_open = true).build(k)
        }),
        (
            "Tooltip",
            row().gap(8.0).children([
                Tooltip::new(&s.ui, "tip-add", "Add").open(true).build(
                    Button::icon_only(&icons::PLUS, "Add").build(k),
                    k,
                    layer,
                ),
                Tooltip::new(&s.ui, "tip-language", "Change language").build(
                    Button::icon_only(&icons::TRANSLATE, "Change language").build(k),
                    k,
                    layer,
                ),
            ]),
        ),
        (
            "Dropdown",
            Dropdown::new(&s.ui, "add-menu", "Add", s.dropdown_open)
                .item(DropdownItem::new("Worker"))
                .item(DropdownItem::new("Pages"))
                .on_open_change(|s: &mut State, open| s.dropdown_open = open)
                .build(Button::new("Add").icon(&icons::PLUS), k, layer),
        ),
        (
            "Collapsible",
            Collapsible::new(
                &s.ui,
                "collapsible",
                "What is Kumo?",
                Text::new("Kumo is Cloudflare's component library.").build(k),
                s.collapsible_open,
            )
            .on_toggle(|s: &mut State, open| s.collapsible_open = open)
            .build(k),
        ),
        ("Checkbox", Checkbox::new("Max bandwidth", s.checked).on_change(|s: &mut State, on| s.checked = on).build(k)),
    ]
}

fn surfaces(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> Cells {
    let shortcuts = "Keyboard shortcuts";
    let code = "const sum = (a: number, b: number) => {\n  return a + b;\n};";
    let mut block = Code::new(code);
    for (range, token) in [
        (0..5, Token::Keyword),
        (6..9, Token::Function),
        (10..11, Token::Keyword),
        (13..14, Token::Parameter),
        (14..15, Token::Keyword),
        (16..22, Token::Constant),
        (24..25, Token::Parameter),
        (25..26, Token::Keyword),
        (27..33, Token::Constant),
        (35..37, Token::Keyword),
        (42..48, Token::Keyword),
        (51..52, Token::Keyword),
    ] {
        block = block.token(range, token);
    }
    vec![
        ("LayerCard", el().w(200.0).child(LayerCard::new("Next Steps", Text::new("Hello").build(k), k).build(k))),
        ("LayerDialog", {
            LayerDialog::new(
                &s.ui,
                "layer-dialog",
                shortcuts,
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(16.0)
                    .px(12.0)
                    .py(10.0)
                    .radius(8.0)
                    .fill(k.elevated)
                    .child(Text::new("Open command palette").size(Size::Sm).secondary().build(k))
                    .child(row().items_center().gap(4.0).child(kbd("⌘", k)).child(kbd("K", k))),
                s.layer_dialog_open,
            )
            .description("Search components and jump to a page.")
            .on_close(|s: &mut State| s.layer_dialog_open = false)
            .build(k, layer);
            Button::new("Open dialog").on_press(|s: &mut State| s.layer_dialog_open = true).build(k)
        }),
        ("Loader", Loader::new().build(k)),
        ("SkeletonLine", row().w_full().child(col().w(200.0).child(SkeletonLine::lines(3, k)))),
        ("CodeHighlighted", block.build(k)),
        (
            "Banner",
            col().w(212.43).gap(8.0).children([
                Banner::text("This is a default banner.").build(k),
                Banner::new("This is an alert banner.")
                    .variant(BannerVariant::Alert)
                    .icon(&icons::WARNING_FILL)
                    .build(k),
                Banner::new("This is an error banner.")
                    .variant(BannerVariant::Error)
                    .icon(&icons::WARNING_OCTAGON_FILL)
                    .build(k),
            ]),
        ),
    ]
}

fn navigation(s: &State, k: &'static Theme) -> Cells {
    let badge = |label: &str, variant| Badge::new(label, variant).build(k);
    vec![
        (
            "Tabs",
            Tabs::new(&s.ui, "tabs", "Pages", s.tab)
                .tab("Home")
                .tab("About")
                .tab("Contact")
                .on_change(|s: &mut State, i| s.tab = i)
                .build(k),
        ),
        (
            "Badge",
            col().gap(8.0).children([
                badge("Blue", BadgeVariant::Blue),
                badge("Green", BadgeVariant::Green),
                badge("Orange", BadgeVariant::Orange),
                badge("Neutral", BadgeVariant::Neutral),
                badge("Red", BadgeVariant::Red),
            ]),
        ),
        ("CloudflareLogo", CloudflareLogo::new(192.0).build(k)),
        ("Toast", Button::new("Give me a toast").on_press(|s: &mut State| s.toast_pending += 1).build(k)),
        (
            "Pagination",
            el().w(214.0).child(
                Pagination::new("pagination", &s.pager, 10, |s: &mut State| &mut s.pager)
                    .total(100, 10)
                    .controls()
                    .build(k),
            ),
        ),
        (
            "InputArea",
            InputArea::new(&s.area)
                .placeholder("Enter your name")
                .width(186.0)
                .ui(&s.ui)
                .on_edit(|s: &mut State| &mut s.area)
                .build(k),
        ),
        (
            "InputGroup",
            el().w(288.0).child(
                InputGroup::new(&s.domain)
                    .label("Subdomain")
                    .suffix(".workers.dev")
                    .end(rune::icon(&icons::CHECK_CIRCLE_DUOTONE, 18.0).color(k.text_success))
                    .on_edit(|s: &mut State| &mut s.domain)
                    .build(k),
            ),
        ),
        ("Meter", Meter::new("My meter", 0.75).value_text("100 / 5,000").build(k)),
    ]
}

fn controls(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> Cells {
    vec![
        (
            "Slider",
            Slider::range("slider", "", s.slider.0, s.slider.1)
                .get_aria_label(|index| if index == 0 { "Minimum" } else { "Maximum" }.into())
                .width(192.0)
                .on_range_change(|s: &mut State, low, high| s.slider = (low, high))
                .build(k),
        ),
        (
            "DatePicker",
            col().padding(16.0).fill(k.base).scale(0.85).child(
                DatePicker::new("date-picker", &s.date, |s: &mut State| &mut s.date)
                    .today(DateValue::new(2026, 12, 25).unwrap())
                    .build(k),
            ),
        ),
        (
            "Breadcrumbs",
            row().items_center().gap(4.0).children([
                say("Home", type_::SM, k.text_subtle),
                say("/", type_::SM, k.text_inactive),
                say("Docs", type_::SM, k.text_subtle),
                say("/", type_::SM, k.text_inactive),
                say("Page", TextStyle { weight: 500.0, ..type_::SM }, k.text_default),
            ]),
        ),
        ("ClipboardText", ClipboardText::new(&s.ui, "clipboard", "npx kumo add button").build(k, layer)),
        ("CommandPalette", {
            CommandPalette::new("commands", &s.palette, |s: &mut State| &mut s.palette)
                .group("Commands")
                .item(Some((&icons::FOLDER).into()), "Create New Project", |s: &mut State| s.palette.close())
                .item(Some((&icons::GEAR).into()), "Open Settings", |s: &mut State| s.palette.close())
                .item(Some((&icons::MAGNIFYING_GLASS).into()), "Search Files", |s: &mut State| s.palette.close())
                .group("Pages")
                .item(Some((&icons::HOUSE).into()), "Home", |s: &mut State| s.palette.close())
                .item(Some((&icons::CHART_LINE).into()), "Dashboard", |s: &mut State| s.palette.close())
                .item(Some((&icons::USERS).into()), "Users", |s: &mut State| s.palette.close())
                .build(k, layer);
            Button::new("Open Command Palette").on_press(|s: &mut State| s.palette.open()).build(k)
        }),
    ]
}

fn content(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> Cells {
    let quad = |n: &str| {
        row()
            .justify_center()
            .padding(12.0)
            .radius(4.0)
            .fill(k.control)
            .child(text(n).font(type_::XS).color(k.text_default))
    };
    vec![
        ("Flow", Flow::new(&s.ui, "flow-cell").node("Step 1").node("Step 2").build(k, layer)),
        (
            "Link",
            col().gap(8.0).children([
                Link::new("Default link", "#").font(type_::SM).build(k),
                Link::new("Current color link", "#").font(type_::SM).variant(LinkVariant::Current).build(k),
                Link::new("Plain link", "#").font(type_::SM).variant(LinkVariant::Plain).build(k),
            ]),
        ),
        (
            "Empty",
            col()
                .items_center()
                .gap(4.0)
                .child(Text::new("No results").size(Size::Sm).bold().build(k))
                .child(Text::new("Try a different search").size(Size::Xs).secondary().build(k)),
        ),
        (
            "Grid",
            el().w(140.0).child(
                Grid::new(GridVariant::SideBySide).gap(12.0).children(["1", "2", "3", "4"].map(quad)).build(0.0, k),
            ),
        ),
        (
            "Label",
            col().gap(8.0).children([
                Label::new("Default Label").build(k),
                Label::new("Optional Field").optional().build(k),
                Label::new("With Tooltip")
                    .trailing(
                        Tooltip::new(&s.ui, "label-tooltip", "More info").build(
                            Button::icon_only(&icons::INFO, "More information")
                                .ghost()
                                .size(Size::Xs)
                                .icon_size(14.0)
                                .build(k),
                            k,
                            layer,
                        ),
                    )
                    .build(k),
            ]),
        ),
        (
            "Popover",
            Popover::new(&s.ui, "popover", s.popover_open)
                .title("Popover Title")
                .description("This is a popover.")
                .on_open_change(|s: &mut State, open| s.popover_open = open)
                .build(Button::new("Open Popover").build(k), k, layer),
        ),
        (
            "Radio",
            RadioGroup::new("radio", "Select option", s.radio)
                .option("Option 1")
                .option("Option 2")
                .on_change(|s: &mut State, i| s.radio = Some(i))
                .build(k),
        ),
        (
            "SensitiveInput",
            SensitiveInput::new(&s.ui, "secret", &s.secret, s.revealed)
                .read_only(true)
                .on_reveal(|s: &mut State, on| s.revealed = on)
                .on_edit(|s: &mut State| &mut s.secret)
                .build(k)
                .w(210.0),
        ),
    ]
}

fn table(k: &'static Theme) -> Cells {
    let worker = |name: &str, dot| {
        let label = if dot == StatusDot::Success { "Active" } else { "Paused" };
        [Text::new(name).size(Size::Sm).build(k), Badge::dot(label, dot).build(k)]
    };
    vec![
        (
            "Table",
            el().w(280.0).child(surface(
                Table::new("Workers", [Column::new("Name").width(127.6), Column::new("Status").share(1.0).center()])
                    .compact()
                    .row(worker("Worker 1", StatusDot::Success))
                    .row(worker("Worker 2", StatusDot::Neutral))
                    .row(worker("Worker 3", StatusDot::Success))
                    .build(k),
                k,
            )),
        ),
        (
            "TableOfContents",
            el().child(
                TableOfContents::new("On this page")
                    .item("Introduction", true, idle)
                    .item("Installation", false, idle)
                    .item("Usage", false, idle)
                    .build(k),
            ),
        ),
        (
            "Text",
            col().gap(4.0).children([
                Text::new("Large Bold Text").size(Size::Lg).bold().build(k),
                Text::new("Regular text content").build(k),
                Text::new("Small subtle text").size(Size::Sm).build(k),
            ]),
        ),
    ]
}

fn idle(_: &mut State) {}
