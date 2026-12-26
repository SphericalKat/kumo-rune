use kumo_rune::{
    Button, Combobox, Input, InputGroup, Select, SelectState, Size, SuggestState, Text, Theme, Toolbar,
    ToolbarOrientation, icons,
};
use rune::{El, TextEdit, col, el, row};

use super::Demos;

pub struct State {
    dns: TextEdit,
    sizes: [TextEdit; 4],
    mixed: TextEdit,
    worker: TextEdit,
    worker_error: TextEdit,
    labels: TextEdit,
    combo: SuggestState,
    combo_current: Option<String>,
    select: SelectState,
    select_current: Option<String>,
    bar_upload: u32,
    bar_docs: u32,
    bar_search: TextEdit,
    save: u32,
    skip: u32,
    load: u32,
    note: TextEdit,
}

impl Default for State {
    fn default() -> State {
        State {
            dns: TextEdit::default(),
            sizes: std::array::from_fn(|_| TextEdit::default()),
            mixed: TextEdit::default(),
            worker: TextEdit::default(),
            worker_error: TextEdit::new("my-worker"),
            labels: TextEdit::default(),
            combo: SuggestState::default(),
            combo_current: None,
            select: SelectState::new(),
            select_current: Some("name".into()),
            bar_upload: 0,
            bar_docs: 0,
            bar_search: TextEdit::default(),
            save: 0,
            skip: 0,
            load: 0,
            note: TextEdit::new("locked"),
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
    // A disabled bar: the buttons and the input ignore presses, and the link still works.
    let bar_disabled = col()
        .w(420.0)
        .gap(8.0)
        .child(
            Toolbar::new("Actions")
                .disabled(true)
                .track(&s.ui, "toolbar-disabled")
                .with(|e| e.w_full())
                .button(
                    Button::new(format!("Upload {}", page.bar_upload))
                        .icon(&icons::UPLOAD_SIMPLE)
                        .on_press(|s: &mut crate::State| state(s).bar_upload += 1),
                )
                .input(
                    Input::new(&page.bar_search)
                        .placeholder("Search")
                        .on_edit(|s: &mut crate::State| &mut state(s).bar_search),
                )
                .link(
                    Button::new(format!("Docs {}", page.bar_docs))
                        .href("#docs")
                        .on_press(|s: &mut crate::State| state(s).bar_docs += 1),
                )
                .build(k),
        )
        .child(
            Text::new(format!("Upload {} · Docs {} · Value: [{}]", page.bar_upload, page.bar_docs, page.bar_search.text))
                .size(Size::Xs)
                .secondary()
                .build(k),
        );
    // Disabled items: Save stays in the focus order, Skip does not, and Load is loading.
    let disabled_items = col()
        .w(420.0)
        .gap(8.0)
        .child(
            Toolbar::new("Actions")
                .track(&s.ui, "toolbar-disabled-items")
                .with(|e| e.w_full())
                .button(
                    Button::new(format!("Save {}", page.save))
                        .disabled(true)
                        .on_press(|s: &mut crate::State| state(s).save += 1),
                )
                .button(
                    Button::new(format!("Skip {}", page.skip))
                        .disabled(true)
                        .focusable_when_disabled(false)
                        .on_press(|s: &mut crate::State| state(s).skip += 1),
                )
                .button(
                    Button::new(format!("Load {}", page.load))
                        .loading(true)
                        .on_press(|s: &mut crate::State| state(s).load += 1),
                )
                .input(
                    Input::new(&page.note)
                        .placeholder("Note")
                        .disabled(true)
                        .on_edit(|s: &mut crate::State| &mut state(s).note),
                )
                .build(k),
        )
        .child(
            Text::new(format!(
                "Save {} · Skip {} · Load {} · Value: [{}]",
                page.save, page.skip, page.load, page.note.text
            ))
            .size(Size::Xs)
            .secondary()
            .build(k),
        );
    let vertical = col().w(420.0).items_center().child(
        Toolbar::new("Actions")
            .orientation(ToolbarOrientation::Vertical)
            .track(&s.ui, "toolbar-vertical-controls")
            .button(Button::new("Upload").icon(&icons::UPLOAD_SIMPLE))
            .button(Button::icon_only(&icons::FUNNEL_SIMPLE, "Filter"))
            .button(Button::icon_only(&icons::GEAR_SIX, "Settings"))
            .build(k),
    );
    let no_wrap = col().w(420.0).items_center().child(
        Toolbar::new("Actions")
            .loop_focus(false)
            .track(&s.ui, "toolbar-no-wrap")
            .button(Button::new("One"))
            .button(Button::new("Two"))
            .button(Button::new("Three"))
            .build(k),
    );
    let input_error = Toolbar::new("Worker subdomain")
        .with(|e| e.w_full().max_w(512.0))
        .track(&s.ui, "toolbar-input-group-error")
        .input_group(
            InputGroup::new(&page.worker_error)
                .label("Worker subdomain")
                .placeholder("my-worker")
                .suffix(".workers.dev")
                .error("This subdomain is unavailable")
                .on_edit(|s: &mut crate::State| &mut state(s).worker_error),
        )
        .button(Button::new("Visit"))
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
        ("Disabled", bar_disabled),
        ("Disabled Items", disabled_items),
        ("Vertical", vertical),
        ("No Wrap", no_wrap),
        ("Input Group Error", input_error),
    ]
}
