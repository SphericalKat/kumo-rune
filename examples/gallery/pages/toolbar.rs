use kumo_rune::{
    Button, Combobox, Input, InputGroup, Select, SelectState, Size, SuggestState, Text, Theme, Toolbar,
    ToolbarOrientation, icons,
};
use rune::{El, TextEdit, col, el, row};

use super::Demos;

pub struct State {
    // code: Toolbar
    dns: TextEdit,
    // end
    // code: Sizes
    sizes: [TextEdit; 4],
    // end
    // code: Mixed Controls
    mixed: TextEdit,
    // end
    // code: Input Group
    worker: TextEdit,
    // end
    // code: Input Group Error
    worker_error: TextEdit,
    // end
    // code: Labels
    labels: TextEdit,
    // end
    // code: Combobox
    combo: SuggestState,
    combo_current: Option<String>,
    // end
    // code: Select
    select: SelectState,
    select_current: Option<String>,
    // end
    // code: Disabled
    bar_upload: u32,
    bar_docs: u32,
    bar_search: TextEdit,
    // end
    // code: Disabled Items
    save: u32,
    skip: u32,
    load: u32,
    note: TextEdit,
    // end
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

const COMBO: [&str; 4] = ["All records", "Active", "Paused", "Failed"];
const SIZES: [(&str, Size); 4] = [("xs", Size::Xs), ("sm", Size::Sm), ("base", Size::Base), ("lg", Size::Lg)];

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Toolbar
    let dns = Toolbar::new("DNS records")
        .with(|e| e.w_full().max_w(448.0))
        .track(&s.ui, "toolbar-dns")
        .input_group(
            InputGroup::new(&s.pages.toolbar.dns)
                .label("Search DNS records")
                .placeholder("Search DNS records")
                .start_icon(&icons::MAGNIFYING_GLASS, k)
                .on_edit(|s: &mut crate::State| &mut s.pages.toolbar.dns),
        )
        .button(Button::icon_only(&icons::FUNNEL_SIMPLE, "Filter"))
        .button(Button::icon_only(&icons::GEAR_SIX, "Settings"))
        .build(k);
    // end

    // code: Select
    let select = Toolbar::new("Sort records")
        .track(&s.ui, "toolbar-select")
        .button(Button::new("Filter").icon(&icons::FUNNEL_SIMPLE))
        .control(
            Select::new(&s.ui, "toolbar-select", &s.pages.toolbar.select, |s: &mut crate::State| {
                &mut s.pages.toolbar.select
            })
            .name("Sort records")
            .in_toolbar()
            .option("name", "Name")
            .option("created", "Created date")
            .option("status", "Status")
            .current(s.pages.toolbar.select_current.as_deref())
            .on_change(|s: &mut crate::State, id| s.pages.toolbar.select_current = Some(id.to_owned()))
            .build(k, layer),
        )
        .button(Button::icon_only(&icons::GEAR_SIX, "View settings"))
        .build(k);
    // end

    // code: Combobox
    let mut combo = Combobox::new("toolbar-combo", "Filter status", &s.pages.toolbar.combo, |s: &mut crate::State| {
        &mut s.pages.toolbar.combo
    })
    .in_toolbar()
    .placeholder("Filter status…")
    .current(s.pages.toolbar.combo_current.as_deref())
    .on_change(|s: &mut crate::State, id| s.pages.toolbar.combo_current = id.map(str::to_owned));
    for item in COMBO {
        combo = combo.option(item, item);
    }
    let combobox = Toolbar::new("Filter status")
        .with(|e| e.w_full().max_w(448.0))
        .track(&s.ui, "toolbar-combobox")
        .button(Button::new("Status").icon(&icons::FUNNEL_SIMPLE))
        .fill(combo.build(k, layer))
        .build(k);
    // end

    // code: Mixed Controls
    let mixed = Toolbar::new("DNS records")
        .with(|e| e.w_full().max_w(448.0))
        .track(&s.ui, "toolbar-mixed")
        .input(
            Input::new(&s.pages.toolbar.mixed)
                .label("Search DNS records")
                .placeholder("Search DNS records")
                .on_edit(|s: &mut crate::State| &mut s.pages.toolbar.mixed),
        )
        .button(Button::icon_only(&icons::FUNNEL_SIMPLE, "Filter"))
        .button(Button::icon_only(&icons::GEAR_SIX, "Settings"))
        .build(k);
    // end

    // code: Input Group
    let input_group = Toolbar::new("Worker subdomain")
        .with(|e| e.w_full().max_w(512.0))
        .track(&s.ui, "toolbar-input-group")
        .input_group(
            InputGroup::new(&s.pages.toolbar.worker)
                .label("Worker subdomain")
                .placeholder("my-worker")
                .suffix(".workers.dev")
                .on_edit(|s: &mut crate::State| &mut s.pages.toolbar.worker),
        )
        .button(Button::new("Visit"))
        .build(k);
    // end

    // As wide as a browser makes the fields on this screen.
    // code: Sizes
    let widths = if s.scale < 1.5 { [157.0, 161.0, 190.0, 198.0] } else { [148.0, 152.0, 183.0, 191.0] };
    let sizes = col().gap(12.0).children(SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        let label = el().w(40.0).child(Text::new(name).size(Size::Sm).secondary().build(k));
        let bar = Toolbar::new(format!("{name} controls"))
            .size(size)
            .track(&s.ui, format!("toolbar-size-{name}"))
            .input(
                Input::new(&s.pages.toolbar.sizes[i])
                    .label(format!("{name} search"))
                    .placeholder("Search...")
                    .width(widths[i])
                    .on_edit(move |s: &mut crate::State| &mut s.pages.toolbar.sizes[i]),
            )
            .button(Button::new("Apply"))
            .build(k);
        row().items_center().gap(12.0).child(label).child(bar)
    }));
    // end

    // code: Actions
    let actions = Toolbar::new("Actions")
        .track(&s.ui, "toolbar-actions")
        .button(Button::new("Upload").icon(&icons::UPLOAD_SIMPLE))
        .button(Button::new("Download").icon(&icons::DOWNLOAD_SIMPLE))
        .build(k);
    // end

    // code: Links
    let links = Toolbar::new("Links")
        .track(&s.ui, "toolbar-links")
        .link(Button::new("Button documentation").icon(&icons::BOOK_OPEN).href("/components/button"))
        .button(Button::new("Download").icon(&icons::DOWNLOAD_SIMPLE))
        .build(k);
    // end

    // code: Labels
    let labels = Toolbar::new("Search records")
        .with(|e| e.w_full().max_w(512.0))
        .track(&s.ui, "toolbar-labels")
        .input(
            Input::new(&s.pages.toolbar.labels)
                .label("Search records")
                .placeholder("Search")
                .on_edit(|s: &mut crate::State| &mut s.pages.toolbar.labels),
        )
        .button(Button::icon_only(&icons::MAGNIFYING_GLASS, "Search"))
        .build(k);
    // end

    // A disabled bar: the buttons and the input ignore presses, and the link still works.
    // code: Disabled
    let bar_disabled = col()
        .w(420.0)
        .gap(8.0)
        .child(
            Toolbar::new("Actions")
                .disabled(true)
                .track(&s.ui, "toolbar-disabled")
                .with(|e| e.w_full())
                .button(
                    Button::new(format!("Upload {}", s.pages.toolbar.bar_upload))
                        .icon(&icons::UPLOAD_SIMPLE)
                        .on_press(|s: &mut crate::State| s.pages.toolbar.bar_upload += 1),
                )
                .input(
                    Input::new(&s.pages.toolbar.bar_search)
                        .placeholder("Search")
                        .on_edit(|s: &mut crate::State| &mut s.pages.toolbar.bar_search),
                )
                .link(
                    Button::new(format!("Docs {}", s.pages.toolbar.bar_docs))
                        .href("#docs")
                        .on_press(|s: &mut crate::State| s.pages.toolbar.bar_docs += 1),
                )
                .build(k),
        )
        .child(
            Text::new(format!(
                "Upload {} · Docs {} · Value: [{}]",
                s.pages.toolbar.bar_upload, s.pages.toolbar.bar_docs, s.pages.toolbar.bar_search.text
            ))
            .size(Size::Xs)
            .secondary()
            .build(k),
        );
    // end

    // Disabled items: Save stays in the focus order, Skip does not, and Load is loading.
    // code: Disabled Items
    let disabled_items = col()
        .w(420.0)
        .gap(8.0)
        .child(
            Toolbar::new("Actions")
                .track(&s.ui, "toolbar-disabled-items")
                .with(|e| e.w_full())
                .button(
                    Button::new(format!("Save {}", s.pages.toolbar.save))
                        .disabled(true)
                        .on_press(|s: &mut crate::State| s.pages.toolbar.save += 1),
                )
                .button(
                    Button::new(format!("Skip {}", s.pages.toolbar.skip))
                        .disabled(true)
                        .focusable_when_disabled(false)
                        .on_press(|s: &mut crate::State| s.pages.toolbar.skip += 1),
                )
                .button(
                    Button::new(format!("Load {}", s.pages.toolbar.load))
                        .loading(true)
                        .on_press(|s: &mut crate::State| s.pages.toolbar.load += 1),
                )
                .input(
                    Input::new(&s.pages.toolbar.note)
                        .placeholder("Note")
                        .disabled(true)
                        .on_edit(|s: &mut crate::State| &mut s.pages.toolbar.note),
                )
                .build(k),
        )
        .child(
            Text::new(format!(
                "Save {} · Skip {} · Load {} · Value: [{}]",
                s.pages.toolbar.save, s.pages.toolbar.skip, s.pages.toolbar.load, s.pages.toolbar.note.text
            ))
            .size(Size::Xs)
            .secondary()
            .build(k),
        );
    // end

    // code: Vertical
    let vertical = col().w(420.0).items_center().child(
        Toolbar::new("Actions")
            .orientation(ToolbarOrientation::Vertical)
            .track(&s.ui, "toolbar-vertical-controls")
            .button(Button::new("Upload").icon(&icons::UPLOAD_SIMPLE))
            .button(Button::icon_only(&icons::FUNNEL_SIMPLE, "Filter"))
            .button(Button::icon_only(&icons::GEAR_SIX, "Settings"))
            .build(k),
    );
    // end

    // code: No Wrap
    let no_wrap = col().w(420.0).items_center().child(
        Toolbar::new("Actions")
            .loop_focus(false)
            .track(&s.ui, "toolbar-no-wrap")
            .button(Button::new("One"))
            .button(Button::new("Two"))
            .button(Button::new("Three"))
            .build(k),
    );
    // end

    // code: Input Group Error
    let input_error = Toolbar::new("Worker subdomain")
        .with(|e| e.w_full().max_w(512.0))
        .track(&s.ui, "toolbar-input-group-error")
        .input_group(
            InputGroup::new(&s.pages.toolbar.worker_error)
                .label("Worker subdomain")
                .placeholder("my-worker")
                .suffix(".workers.dev")
                .error("This subdomain is unavailable")
                .on_edit(|s: &mut crate::State| &mut s.pages.toolbar.worker_error),
        )
        .button(Button::new("Visit"))
        .build(k);
    // end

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
