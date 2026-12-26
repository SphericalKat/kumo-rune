use kumo_rune::{Button, Link, Select, SelectOption, SelectState, Size, Text, Theme};
use rune::{Align, El, Side, TextStyle, Tx, col, el, row, text};

use super::Demos;

const PLANETS: [(&str, &str); 7] = [
    ("mercury", "Mercury"),
    ("venus", "Venus"),
    ("earth", "Earth"),
    ("mars", "Mars"),
    ("jupiter", "Jupiter"),
    ("saturn", "Saturn"),
    ("uranus", "Uranus"),
];

const LANGUAGES: [(&str, &str, &str); 6] = [
    ("en", "English", "🇬🇧"),
    ("fr", "French", "🇫🇷"),
    ("de", "German", "🇩🇪"),
    ("es", "Spanish", "🇪🇸"),
    ("it", "Italian", "🇮🇹"),
    ("pt", "Portuguese", "🇵🇹"),
];

const AUTHORS: [(&str, &str, &str); 7] = [
    ("1", "John Doe", "Programmer"),
    ("2", "Alice Smith", "Software Engineer"),
    ("3", "Michael Chan", "UI/UX Designer"),
    ("4", "Sok Dara", "DevOps Engineer"),
    ("5", "Emily Johnson", "Product Manager"),
    ("6", "Visal In", "System Engineer"),
    ("7", "Laura Kim", "Technical Writer"),
];

const REGIONS: [(&str, &str, bool); 4] = [
    ("us-east", "US East", false),
    ("us-west", "US West", false),
    ("eu-west", "EU West", true),
    ("ap-south", "AP South", true),
];

const FOODS: [(&str, &str, &str, bool); 6] = [
    ("apple", "Apple", "Fruits", false),
    ("banana", "Banana", "Fruits", false),
    ("cherry", "Cherry", "Fruits", false),
    ("carrot", "Carrot", "Vegetables", true),
    ("broccoli", "Broccoli", "Vegetables", false),
    ("spinach", "Spinach", "Vegetables", false),
];

const SERVER_REGIONS: [(&str, &str, bool, bool); 5] = [
    ("us-east-1", "US East (N. Virginia)", false, false),
    ("us-west-2", "US West (Oregon)", false, false),
    ("eu-west-1", "EU West (Ireland)", false, false),
    ("ap-south-1", "AP South (Mumbai)", true, true),
    ("sa-east-1", "SA East (São Paulo)", true, true),
];

const LOADING_NAMES: [&str; 5] = ["Visal", "John", "Alice", "Michael", "Sok"];

const OPEN_COUNT: usize = 37;

pub struct State {
    open: Vec<SelectState>,
    hero: String,
    basic: String,
    sizes: Vec<Option<String>>,
    placement: Vec<String>,
    dynamic: Vec<String>,
    without_label: String,
    description: Option<String>,
    error: Option<String>,
    placeholder: Option<String>,
    tooltip: Option<String>,
    language: String,
    loaded: bool,
    load_deadline: Option<f64>,
    assignee: Option<String>,
    multiple: Vec<String>,
    author: Option<String>,
    region: Option<String>,
    plan: Option<String>,
    food: Option<String>,
    server_region: Option<String>,
    long_list: Option<String>,
    hover_off: Option<String>,
    highlighted: Option<String>,
    opened: usize,
    closed: usize,
    behind: usize,
    app_opened: usize,
    app_closed: usize,
}

impl Default for State {
    fn default() -> State {
        State {
            open: (0..OPEN_COUNT).map(|_| SelectState::new()).collect(),
            hero: "apple".into(),
            basic: "apple".into(),
            sizes: vec![None; 4],
            placement: vec!["earth".into(); 4],
            dynamic: vec!["mars".into(); 2],
            without_label: "apple".into(),
            description: None,
            error: None,
            placeholder: None,
            tooltip: None,
            language: "en".into(),
            loaded: false,
            load_deadline: None,
            assignee: None,
            multiple: vec!["Name".into(), "Location".into(), "Size".into()],
            author: None,
            region: None,
            plan: Some("free".into()),
            food: None,
            server_region: None,
            long_list: None,
            hover_off: None,
            highlighted: None,
            opened: 0,
            closed: 0,
            behind: 0,
            app_opened: 0,
            app_closed: 0,
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.select
}

pub fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    let page = state(s);
    if page.loaded {
        return false;
    }
    match page.load_deadline {
        None => {
            page.load_deadline = Some(clock + 2.0);
            tx.wake_at(clock + 2.0);
            false
        }
        Some(at) if clock >= at => {
            page.loaded = true;
            true
        }
        Some(at) => {
            tx.wake_at(at);
            false
        }
    }
}

fn planets() -> Vec<SelectOption> {
    PLANETS.iter().map(|(id, label)| SelectOption::new(*id, *label)).collect()
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.select;
    let fruit = || {
        [
            SelectOption::new("apple", "Apple"),
            SelectOption::new("banana", "Banana"),
            SelectOption::new("cherry", "Cherry"),
        ]
    };
    let issues = || {
        [
            SelectOption::new("bug", "Bug"),
            SelectOption::new("documentation", "Documentation"),
            SelectOption::new("feature", "Feature"),
        ]
    };

    let hero = Select::new(&s.ui, "select-basic-hero", &page.open[0], |s: &mut crate::State| {
        &mut state(s).open[0]
    })
    .label("Favorite Fruit")
    .width(200.0)
    .current(Some(&page.hero))
    .options(fruit())
    .on_change(|s, id| state(s).hero = id.to_owned())
    .build(k, layer);

    let basic = Select::new(&s.ui, "select-basic", &page.open[1], |s: &mut crate::State| {
        &mut state(s).open[1]
    })
    .label("Favorite Fruit")
    .width(200.0)
    .current(Some(&page.basic))
    .options(fruit())
    .on_change(|s, id| state(s).basic = id.to_owned())
    .build(k, layer);

    let sizes = ["xs", "sm", "base", "lg"].into_iter().enumerate().map(|(i, label)| {
        let size = match i {
            0 => Size::Xs,
            1 => Size::Sm,
            2 => Size::Base,
            _ => Size::Lg,
        };
        let idx = 2 + i;
        let select = Select::new(&s.ui, format!("select-size-{label}"), &page.open[idx], move |s: &mut crate::State| {
            &mut state(s).open[idx]
        })
        .name(format!("Select size {label}"))
        .size(size)
        .width(200.0)
        .placeholder("Choose...")
        .options([SelectOption::new("a", "Option A"), SelectOption::new("b", "Option B")])
        .current(page.sizes[i].as_deref())
        .on_change(move |s, id| state(s).sizes[i] = Some(id.to_owned()))
        .build(k, layer);
        row()
            .items_center()
            .gap(12.0)
            .child(el().w(40.0).child(Text::new(label).size(Size::Sm).secondary().build(k)))
            .child(select)
    });
    let sizes = col().gap(16.0).children(sizes);

    let mut placement_cell = |i: usize, label: &str, side: Side, align: Align, offset: f32| {
        let idx = 6 + i;
        Select::new(&s.ui, format!("select-placement-{i}"), &page.open[idx], move |s: &mut crate::State| {
            &mut state(s).open[idx]
        })
        .label(label)
        .width(200.0)
        .side(side)
        .align(align)
        .side_offset(offset)
        .current(Some(&page.placement[i]))
        .options(planets())
        .on_change(move |s, id| state(s).placement[i] = id.to_owned())
        .build(k, layer)
    };
    let placement = col().gap(16.0).children([
        row().gap(16.0)
            .child(placement_cell(0, "side=bottom (default)", Side::Bottom, Align::Start, 4.0))
            .child(placement_cell(1, "side=top", Side::Top, Align::Start, 4.0)),
        row().gap(16.0)
            .child(placement_cell(2, "align=end", Side::Bottom, Align::End, 4.0))
            .child(placement_cell(3, "sideOffset=12", Side::Bottom, Align::Start, 12.0)),
    ]);

    let mut dynamic_select = |i: usize, label: &str, description: &str, aligned: bool| {
        let idx = 10 + i;
        Select::new(&s.ui, format!("select-dynamic-{i}"), &page.open[idx], move |s: &mut crate::State| {
            &mut state(s).open[idx]
        })
        .label(label)
        .description(description)
        .width(200.0)
        .align_item_with_trigger(aligned)
        .current(Some(&page.dynamic[i]))
        .options(planets())
        .on_change(move |s, id| state(s).dynamic[i] = id.to_owned())
        .build(k, layer)
    };
    let dynamic = row().gap(32.0).items_start().children([
        dynamic_select(0, "Anchored (default)", "Opens below the trigger", false),
        dynamic_select(1, "Aligned to selection", "Selected option lands on the trigger", true),
    ]);

    let without_label = Select::new(&s.ui, "select-without-label", &page.open[12], |s: &mut crate::State| {
        &mut state(s).open[12]
    })
    .name("Select a fruit")
    .width(200.0)
    .current(Some(&page.without_label))
    .options(fruit())
    .on_change(|s, id| state(s).without_label = id.to_owned())
    .build(k, layer);

    let with_description = Select::new(&s.ui, "select-description", &page.open[13], |s: &mut crate::State| {
        &mut state(s).open[13]
    })
    .label("Issue Type")
    .description("Choose the category that best describes your issue")
    .width(280.0)
    .current(page.description.as_deref())
    .options(issues())
    .on_change(|s, id| state(s).description = Some(id.to_owned()))
    .build(k, layer);

    let with_error = Select::new(&s.ui, "select-error", &page.open[14], |s: &mut crate::State| {
        &mut state(s).open[14]
    })
    .label("Issue Type")
    .error("Please select an issue type")
    .width(280.0)
    .current(page.error.as_deref())
    .options(issues())
    .on_change(|s, id| state(s).error = Some(id.to_owned()))
    .build(k, layer);

    let placeholder = Select::new(&s.ui, "select-placeholder", &page.open[15], |s: &mut crate::State| {
        &mut state(s).open[15]
    })
    .label("Category")
    .placeholder("Choose a category...")
    .width(200.0)
    .current(page.placeholder.as_deref())
    .options(issues())
    .on_change(|s, id| state(s).placeholder = Some(id.to_owned()))
    .build(k, layer);

    let with_tooltip = Select::new(&s.ui, "select-tooltip", &page.open[16], |s: &mut crate::State| {
        &mut state(s).open[16]
    })
    .label("Priority")
    .label_tooltip("Higher priority issues are addressed first")
    .placeholder("Select priority")
    .width(200.0)
    .current(page.tooltip.as_deref())
    .options([
        SelectOption::new("low", "Low"),
        SelectOption::new("medium", "Medium"),
        SelectOption::new("high", "High"),
        SelectOption::new("critical", "Critical"),
    ])
    .on_change(|s, id| state(s).tooltip = Some(id.to_owned()))
    .build(k, layer);

    let custom_rendering = Select::new(&s.ui, "select-custom", &page.open[17], |s: &mut crate::State| {
        &mut state(s).open[17]
    })
    .label("Language")
    .width(200.0)
    .current(Some(&page.language))
    .render_value(|ids| {
        let id = ids.first().map(String::as_str).unwrap_or("");
        LANGUAGES
            .iter()
            .find(|(value, _, _)| *value == id)
            .map(|(_, label, emoji)| format!("{emoji} {label}"))
            .unwrap_or_default()
    })
    .options(LANGUAGES.iter().map(|(id, label, emoji)| SelectOption::new(*id, format!("{emoji} {label}"))))
    .on_change(|s, id| state(s).language = id.to_owned())
    .build(k, layer);

    let paragraph = |text: &str| Text::new(text).size(Size::Lg).leading(19.5).build(k);
    let loading = Select::new(&s.ui, "select-loading", &page.open[18], |s: &mut crate::State| {
        &mut state(s).open[18]
    })
    .name("Loading select")
    .width(200.0)
    .loading(true)
    .build(k, layer);
    let loading_data = Select::new(&s.ui, "select-loading-data", &page.open[19], |s: &mut crate::State| {
        &mut state(s).open[19]
    })
    .label("Assignee")
    .width(200.0)
    .loading(!page.loaded)
    .placeholder("Select assignee")
    .current(page.assignee.as_deref())
    .options(if page.loaded {
        LOADING_NAMES.iter().map(|name| SelectOption::new(*name, *name)).collect::<Vec<_>>()
    } else {
        Vec::new()
    })
    .on_change(|s, id| state(s).assignee = Some(id.to_owned()))
    .build(k, layer);
    let loading_demo = col().w_fit().gap(16.0).children([
        paragraph("Loading State"),
        loading,
        paragraph("Loading From Server (simulated 2s delay)"),
        loading_data,
    ]);

    let multiple = Select::new(&s.ui, "select-multiple", &page.open[20], |s: &mut crate::State| {
        &mut state(s).open[20]
    })
    .label("Visible Columns")
    .width(250.0)
    .multiple(true)
    .selected(page.multiple.iter().cloned())
    .render_value(|ids| {
        if ids.len() > 3 {
            format!("{} and {} more", ids[..2].join(", "), ids.len() - 2)
        } else {
            ids.join(", ")
        }
    })
    .options([
        SelectOption::new("Name", "Name"),
        SelectOption::new("Location", "Location"),
        SelectOption::new("Size", "Size"),
        SelectOption::new("Read", "Read"),
        SelectOption::new("Write", "Write"),
        SelectOption::new("CreatedAt", "Created At"),
    ])
    .on_toggle(|s, id| {
        let values = &mut state(s).multiple;
        if let Some(pos) = values.iter().position(|value| value == id) {
            values.remove(pos);
        } else {
            values.push(id.to_owned());
        }
    })
    .build(k, layer);

    let complex = Select::new(&s.ui, "select-complex", &page.open[21], |s: &mut crate::State| {
        &mut state(s).open[21]
    })
    .label("Author")
    .description("Select the primary author for this document")
    .placeholder("Select an author")
    .width(200.0)
    .current(page.author.as_deref())
    .render_value(|ids| {
        let id = ids.first().map(String::as_str).unwrap_or("");
        AUTHORS
            .iter()
            .find(|(value, _, _)| *value == id)
            .map(|(_, name, _)| (*name).to_owned())
            .unwrap_or_default()
    })
    .options(AUTHORS.iter().map(|(id, name, title)| {
        SelectOption::new(*id, *name).content(
            row()
                .w(300.0)
                .items_center()
                .justify_between()
                .gap(8.0)
                .child(Text::new(*name).build(k))
                .child(Text::new(*title).secondary().build(k)),
        )
    }))
    .on_change(|s, id| state(s).author = Some(id.to_owned()))
    .build(k, layer);

    let disabled_options = Select::new(&s.ui, "select-disabled-options", &page.open[22], |s: &mut crate::State| {
        &mut state(s).open[22]
    })
    .label("Deployment Region")
    .placeholder("Choose a region...")
    .width(250.0)
    .current(page.region.as_deref())
    .options(REGIONS.iter().map(|(id, label, disabled)| SelectOption::new(*id, *label).disabled(*disabled)))
    .on_change(|s, id| state(s).region = Some(id.to_owned()))
    .build(k, layer);

    let disabled_items = Select::new(&s.ui, "select-disabled-items", &page.open[23], |s: &mut crate::State| {
        &mut state(s).open[23]
    })
    .label("Plan")
    .width(200.0)
    .current(page.plan.as_deref())
    .options([
        SelectOption::new("free", "Free"),
        SelectOption::new("pro", "Pro"),
        SelectOption::new("business", "Business").disabled(true),
        SelectOption::new("enterprise", "Enterprise").disabled(true),
    ])
    .on_change(|s, id| state(s).plan = Some(id.to_owned()))
    .build(k, layer);

    let grouped = Select::new(&s.ui, "select-grouped", &page.open[24], |s: &mut crate::State| {
        &mut state(s).open[24]
    })
    .label("Food")
    .placeholder("Pick a food...")
    .width(220.0)
    .current(page.food.as_deref())
    .options(FOODS.iter().map(|(id, label, group, separator)| {
        let option = SelectOption::new(*id, *label).group(*group);
        if *separator { option.separator_before() } else { option }
    }))
    .on_change(|s, id| state(s).food = Some(id.to_owned()))
    .build(k, layer);

    let grouped_disabled =
        Select::new(&s.ui, "select-grouped-disabled", &page.open[25], |s: &mut crate::State| {
            &mut state(s).open[25]
        })
        .label("Server Region")
        .placeholder("Select a region...")
        .width(260.0)
        .current(page.server_region.as_deref())
        .options(SERVER_REGIONS.iter().map(|(id, label, disabled, unavailable)| {
            let option = SelectOption::new(*id, *label)
                .group(if *unavailable { "Unavailable" } else { "Available" })
                .disabled(*disabled);
            if *id == "ap-south-1" {
                option.separator_before()
            } else {
                option
            }
        }))
        .on_change(|s, id| state(s).server_region = Some(id.to_owned()))
        .build(k, layer);

    let long_list = Select::new(&s.ui, "select-long-list", &page.open[26], |s: &mut crate::State| {
        &mut state(s).open[26]
    })
    .label("Long List Select")
    .description("Tests scrolling behavior with many options")
    .placeholder("Choose an option...")
    .width(220.0)
    .current(page.long_list.as_deref())
    .options((1..=50).map(|i| SelectOption::new(format!("item-{i}"), format!("Option {i}"))))
    .on_change(|s, id| state(s).long_list = Some(id.to_owned()))
    .build(k, layer);

    let hover_off = Select::new(&s.ui, "select-hover-off", &page.open[27], |s: &mut crate::State| {
        &mut state(s).open[27]
    })
    .name("Fruit")
    .width(200.0)
    .placeholder("Choose a fruit...")
    .highlight_item_on_hover(false)
    .current(page.hover_off.as_deref())
    .options(fruit())
    .on_change(|s, id| state(s).hover_off = Some(id.to_owned()))
    .build(k, layer);

    let highlighted = Select::new(&s.ui, "select-highlighted", &page.open[28], |s: &mut crate::State| {
        &mut state(s).open[28]
    })
    .name("Fruit")
    .width(200.0)
    .placeholder("Choose a fruit...")
    .options(fruit())
    .on_item_highlighted(|s: &mut crate::State, item| state(s).highlighted = item.map(str::to_owned))
    .build(k, layer);
    let highlighted_demo = col().items_start().gap(8.0).child(highlighted).child(
        row()
            .child(Text::new("Highlighted: ").size(Size::Sm).secondary().build(k))
            .child(
                Text::new(page.highlighted.clone().unwrap_or_else(|| "none".into()))
                    .size(Size::Sm)
                    .build(k),
            ),
    );

    let line = TextStyle::new(13.0, 400.0).lh(13.0 * 1.375);
    let strong_line = TextStyle::new(13.0, 700.0).lh(13.0 * 1.375);
    let rich_error_message = row().flex_wrap().items_baseline().children([
        text("Issue Type").font(strong_line).color(k.text_danger),
        text(" is required. ").font(line).color(k.text_danger),
        Link::new("Learn more", "#").font(line).build(k),
    ]);
    let with_rich_error = Select::new(&s.ui, "select-rich-error", &page.open[29], |s: &mut crate::State| {
        &mut state(s).open[29]
    })
    .label("Issue Type")
    .error(rich_error_message)
    .width(280.0)
    .options(issues())
    .build(k, layer);

    let read_only = Select::new(&s.ui, "select-read-only", &page.open[30], |s: &mut crate::State| {
        &mut state(s).open[30]
    })
    .label("Issue Type")
    .read_only(true)
    .current(Some("bug"))
    .width(280.0)
    .options(issues())
    .build(k, layer);

    let anchor_box = row().key("select-anchor-box").child(Text::new("Anchor").size(Size::Sm).secondary().build(k));
    let anchored = Select::new(&s.ui, "select-anchored", &page.open[31], |s: &mut crate::State| {
        &mut state(s).open[31]
    })
    .label("Issue Type")
    .width(200.0)
    .side(Side::Bottom)
    .align(Align::End)
    .side_offset(8.0)
    .align_offset(20.0)
    .anchor("select-anchor-box")
    .options(issues())
    .build(k, layer);
    let anchored_demo = col().items_start().gap(16.0).child(anchor_box).child(anchored);

    let behind = Button::new(format!("Behind: {}", page.behind))
        .on_press(|s: &mut crate::State| state(s).behind += 1)
        .build(k);
    let modal_on = Select::new(&s.ui, "select-modal-on", &page.open[34], |s: &mut crate::State| {
        &mut state(s).open[34]
    })
    .label("Modal")
    .width(200.0)
    .options(issues())
    .build(k, layer);
    let modal_off = Select::new(&s.ui, "select-modal-off", &page.open[35], |s: &mut crate::State| {
        &mut state(s).open[35]
    })
    .label("Non-Modal")
    .modal(false)
    .width(200.0)
    .options(issues())
    .build(k, layer);
    let modal_demo = col().items_start().gap(24.0).child(behind).child(modal_on).child(modal_off);

    let complete = Select::new(&s.ui, "select-complete", &page.open[33], |s: &mut crate::State| {
        &mut state(s).open[33]
    })
    .label("Issue Type")
    .width(280.0)
    .options(issues())
    .on_open_change_complete(|s: &mut crate::State, open: bool| {
        if open { state(s).opened += 1 } else { state(s).closed += 1 }
    })
    .build(k, layer);
    let complete_demo = col().items_start().gap(8.0).child(complete).child(
        Text::new(format!("Opened: {} Closed: {}", page.opened, page.closed)).size(Size::Sm).secondary().build(k),
    );

    let app_list = Select::new(&s.ui, "select-app", &page.open[36], |s: &mut crate::State| &mut state(s).open[36])
        .label("Issue Type")
        .width(200.0)
        .options(issues())
        .on_open_change_complete(|s: &mut crate::State, open: bool| {
            if open { state(s).app_opened += 1 } else { state(s).app_closed += 1 }
        })
        .build(k, layer);
    let app_buttons = row()
        .gap(8.0)
        .child(
            Button::new("Open from app")
                .on_press(|s: &mut crate::State| state(s).open[36].open())
                .build(k),
        )
        .child(
            Button::new("Close from app")
                .on_press(|s: &mut crate::State| state(s).open[36].close())
                .build(k),
        )
        .child(
            Button::new("Open and close in one frame")
                .on_press(|s: &mut crate::State| {
                    state(s).open[36].open();
                    state(s).open[36].close();
                })
                .build(k),
        );
    let app_count = Text::new(format!("Opened: {} Closed: {}", page.app_opened, page.app_closed)).size(Size::Sm).secondary().build(k);
    let app_demo = col().items_start().gap(8.0).child(app_count).child(app_buttons).child(app_list);

    vec![
        ("Basic", hero),
        ("Basic", basic),
        ("Sizes", sizes),
        ("Placement", placement),
        ("Aligned to the selected option", dynamic),
        ("Without Visible Label", without_label),
        ("With Description", with_description),
        ("With Error", with_error),
        ("Placeholder", placeholder),
        ("Label with Tooltip", with_tooltip),
        ("Custom Rendering", custom_rendering),
        ("Loading", loading_demo),
        ("Multiple Selection", multiple),
        ("More Example", complex),
        ("Disabled Options", disabled_options),
        ("Disabled Items (via items prop)", disabled_items),
        ("Grouped Options", grouped),
        ("Groups with Disabled", grouped_disabled),
        ("Long List (Scrolling Test)", long_list),
        ("Highlight Item On Hover Off", hover_off),
        ("Item Highlighted", highlighted_demo),
        ("With Rich Error", with_rich_error),
        ("Read-Only", read_only),
        ("Offset and Anchor", anchored_demo),
        ("Modal and Non-Modal", modal_demo),
        ("Open Change Complete", complete_demo),
        ("App Driven", app_demo),
    ]
}
