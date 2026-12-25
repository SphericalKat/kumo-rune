use kumo_rune::{
    Button, Combobox, Input, InputGroup, Select, SelectState, Size, SuggestState, Text, Theme, Toolbar, icons,
};
use rune::{El, TextEdit, col, el, row};

use super::Demos;

pub struct State {
    dns: TextEdit,
    sizes: [TextEdit; 4],
    mixed: TextEdit,
    worker: TextEdit,
    labels: TextEdit,
    combo: SuggestState,
    combo_current: Option<String>,
    select: SelectState,
    select_current: Option<String>,
}

impl Default for State {
    fn default() -> State {
        State {
            dns: TextEdit::default(),
            sizes: std::array::from_fn(|_| TextEdit::default()),
            mixed: TextEdit::default(),
            worker: TextEdit::default(),
            labels: TextEdit::default(),
            combo: SuggestState::default(),
            combo_current: None,
            select: SelectState::new(),
            select_current: Some("name".into()),
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.toolbar
}

const COMBO: [&str; 4] = ["All records", "Active", "Paused", "Failed"];
const SIZES: [(&str, Size); 4] = [("xs", Size::Xs), ("sm", Size::Sm), ("base", Size::Base), ("lg", Size::Lg)];

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.toolbar;
    let dns = Toolbar::new("DNS records")
        .with(|e| e.w_full().max_w(448.0))
        .track(&s.ui, "toolbar-dns")
        .input_group(
            InputGroup::new(&page.dns)
                .label("Search DNS records")
                .placeholder("Search DNS records")
                .start_icon(&icons::MAGNIFYING_GLASS, k)
                .on_edit(|s: &mut crate::State| &mut state(s).dns),
        )
        .button(Button::icon_only(&icons::FUNNEL_SIMPLE, "Filter"))
        .button(Button::icon_only(&icons::GEAR_SIX, "Settings"))
        .build(k);
    let select = Toolbar::new("Sort records")
        .track(&s.ui, "toolbar-select")
        .button(Button::new("Filter").icon(&icons::FUNNEL_SIMPLE))
        .control(
            Select::new(&s.ui, "toolbar-select", &page.select, |s: &mut crate::State| &mut state(s).select)
                .name("Sort records")
                .in_toolbar()
                .option("name", "Name")
                .option("created", "Created date")
                .option("status", "Status")
                .current(page.select_current.as_deref())
                .on_change(|s: &mut crate::State, id| state(s).select_current = Some(id.to_owned()))
                .build(k, layer),
        )
        .button(Button::icon_only(&icons::GEAR_SIX, "View settings"))
        .build(k);
    let mut combo = Combobox::new("toolbar-combo", "Filter status", &page.combo, |s: &mut crate::State| {
        &mut state(s).combo
    })
    .in_toolbar()
    .placeholder("Filter status…")
    .current(page.combo_current.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).combo_current = id.map(str::to_owned));
    for item in COMBO {
        combo = combo.option(item, item);
    }
    let combobox = Toolbar::new("Filter status")
        .with(|e| e.w_full().max_w(448.0))
        .track(&s.ui, "toolbar-combobox")
        .button(Button::new("Status").icon(&icons::FUNNEL_SIMPLE))
        .fill(combo.build(k, layer))
        .build(k);
    let mixed = Toolbar::new("DNS records")
        .with(|e| e.w_full().max_w(448.0))
        .track(&s.ui, "toolbar-mixed")
        .input(
            Input::new(&page.mixed)
                .label("Search DNS records")
                .placeholder("Search DNS records")
                .on_edit(|s: &mut crate::State| &mut state(s).mixed),
        )
        .button(Button::icon_only(&icons::FUNNEL_SIMPLE, "Filter"))
        .button(Button::icon_only(&icons::GEAR_SIX, "Settings"))
        .build(k);
    let input_group = Toolbar::new("Worker subdomain")
        .with(|e| e.w_full().max_w(512.0))
        .track(&s.ui, "toolbar-input-group")
        .input_group(
            InputGroup::new(&page.worker)
                .label("Worker subdomain")
                .placeholder("my-worker")
                .suffix(".workers.dev")
                .on_edit(|s: &mut crate::State| &mut state(s).worker),
        )
        .button(Button::new("Visit"))
        .build(k);
    // As wide as a browser makes the fields on this screen.
    let widths = if s.scale < 1.5 { [157.0, 161.0, 190.0, 198.0] } else { [148.0, 152.0, 183.0, 191.0] };
    let sizes = col().gap(12.0).children(SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        let label = el().w(40.0).child(Text::new(name).size(Size::Sm).secondary().build(k));
        let bar = Toolbar::new(format!("{name} controls"))
            .size(size)
            .track(&s.ui, format!("toolbar-size-{name}"))
            .input(
                Input::new(&page.sizes[i])
                    .label(format!("{name} search"))
                    .placeholder("Search...")
                    .width(widths[i])
                    .on_edit(move |s: &mut crate::State| &mut state(s).sizes[i]),
            )
            .button(Button::new("Apply"))
            .build(k);
        row().items_center().gap(12.0).child(label).child(bar)
    }));
    let actions = Toolbar::new("Actions")
        .track(&s.ui, "toolbar-actions")
        .button(Button::new("Upload").icon(&icons::UPLOAD_SIMPLE))
        .button(Button::new("Download").icon(&icons::DOWNLOAD_SIMPLE))
        .build(k);
    let links = Toolbar::new("Links")
        .track(&s.ui, "toolbar-links")
        .link(Button::new("Button documentation").icon(&icons::BOOK_OPEN).href("/components/button"))
        .button(Button::new("Download").icon(&icons::DOWNLOAD_SIMPLE))
        .build(k);
    let labels = Toolbar::new("Search records")
        .with(|e| e.w_full().max_w(512.0))
        .track(&s.ui, "toolbar-labels")
        .input(
            Input::new(&page.labels)
                .label("Search records")
                .placeholder("Search")
                .on_edit(|s: &mut crate::State| &mut state(s).labels),
        )
        .button(Button::icon_only(&icons::MAGNIFYING_GLASS, "Search"))
        .build(k);
    vec![
        ("Toolbar", dns),
        ("Select", select),
        ("Combobox", combobox),
        ("Mixed Controls", mixed),
        ("Input Group", input_group),
        ("Sizes", sizes),
        ("Actions", actions),
        ("Links", links),
        ("Labels", labels),
    ]
}
