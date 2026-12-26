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
    // code: Basic | Basic #2 | Sizes | Placement | Aligned to the selected option | Without Visible Label | With Description | With Error | Placeholder | Label with Tooltip | Custom Rendering | Loading | Multiple Selection | More Example | Disabled Options | Disabled Items (via items prop) | Grouped Options | Groups with Disabled | Long List (Scrolling Test) | Highlight Item On Hover Off | Item Highlighted | With Rich Error | Read-Only | Offset and Anchor | Modal and Non-Modal | Open Change Complete | App Driven
    // Open state of each select
    open: Vec<SelectState>,
    // end
    // code: Basic
    hero: String,
    // end
    // code: Basic #2
    basic: String,
    // end
    // code: Sizes
    sizes: Vec<Option<String>>,
    // end
    // code: Placement
    placement: Vec<String>,
    // end
    // code: Aligned to the selected option
    dynamic: Vec<String>,
    // end
    // code: Without Visible Label
    without_label: String,
    // end
    // code: With Description
    description: Option<String>,
    // end
    // code: With Error
    error: Option<String>,
    // end
    // code: Placeholder
    placeholder: Option<String>,
    // end
    // code: Label with Tooltip
    tooltip: Option<String>,
    // end
    // code: Custom Rendering
    language: String,
    // end
    // code: Loading
    loaded: bool,
    load_deadline: Option<f64>,
    assignee: Option<String>,
    // end
    // code: Multiple Selection
    multiple: Vec<String>,
    // end
    // code: More Example
    author: Option<String>,
    // end
    // code: Disabled Options
    region: Option<String>,
    // end
    // code: Disabled Items (via items prop)
    plan: Option<String>,
    // end
    // code: Grouped Options
    food: Option<String>,
    // end
    // code: Groups with Disabled
    server_region: Option<String>,
    // end
    // code: Long List (Scrolling Test)
    long_list: Option<String>,
    // end
    // code: Highlight Item On Hover Off
    hover_off: Option<String>,
    // end
    // code: Item Highlighted
    highlighted: Option<String>,
    // end
    // code: Modal and Non-Modal
    behind: usize,
    // end
    // code: Open Change Complete
    opened: usize,
    closed: usize,
    // end
    // code: App Driven
    app_opened: usize,
    app_closed: usize,
    // end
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

// code: Loading
pub fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    if s.pages.select.loaded {
        return false;
    }
    match s.pages.select.load_deadline {
        None => {
            s.pages.select.load_deadline = Some(clock + 2.0);
            tx.wake_at(clock + 2.0);
            false
        }
        Some(at) if clock >= at => {
            s.pages.select.loaded = true;
            true
        }
        Some(at) => {
            tx.wake_at(at);
            false
        }
    }
}
// end

// code: Aligned to the selected option | Placement
fn planets() -> Vec<SelectOption> {
    PLANETS.iter().map(|(id, label)| SelectOption::new(*id, *label)).collect()
}
// end

// code: Basic | Basic #2 | Without Visible Label | Highlight Item On Hover Off | Item Highlighted
fn fruit() -> [SelectOption; 3] {
    [SelectOption::new("apple", "Apple"), SelectOption::new("banana", "Banana"), SelectOption::new("cherry", "Cherry")]
}
// end

// code: With Description | With Error | Placeholder | Modal and Non-Modal | Read-Only | Offset and Anchor | With Rich Error | Open Change Complete | App Driven
fn issues() -> [SelectOption; 3] {
    [
        SelectOption::new("bug", "Bug"),
        SelectOption::new("documentation", "Documentation"),
        SelectOption::new("feature", "Feature"),
    ]
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
    let hero = Select::new(&s.ui, "select-basic-hero", &s.pages.select.open[0], |s: &mut crate::State| {
        &mut s.pages.select.open[0]
    })
    .label("Favorite Fruit")
    .width(200.0)
    .current(Some(&s.pages.select.hero))
    .options(fruit())
    .on_change(|s: &mut crate::State, id| s.pages.select.hero = id.to_owned())
    .build(k, layer);
    // end

    // code: Basic #2
    let basic =
        Select::new(&s.ui, "select-basic", &s.pages.select.open[1], |s: &mut crate::State| &mut s.pages.select.open[1])
            .label("Favorite Fruit")
            .width(200.0)
            .current(Some(&s.pages.select.basic))
            .options(fruit())
            .on_change(|s: &mut crate::State, id| s.pages.select.basic = id.to_owned())
            .build(k, layer);
    // end

    // code: Sizes
    let sizes = col().gap(16.0).children([
        row()
            .items_center()
            .gap(12.0)
            .child(el().w(40.0).child(Text::new("xs").size(Size::Sm).secondary().build(k)))
            .child(
                Select::new(&s.ui, "select-size-xs", &s.pages.select.open[2], |s: &mut crate::State| {
                    &mut s.pages.select.open[2]
                })
                .name("Select size xs")
                .size(Size::Xs)
                .width(200.0)
                .placeholder("Choose...")
                .options([SelectOption::new("a", "Option A"), SelectOption::new("b", "Option B")])
                .current(s.pages.select.sizes[0].as_deref())
                .on_change(|s: &mut crate::State, id| s.pages.select.sizes[0] = Some(id.to_owned()))
                .build(k, layer),
            ),
        row()
            .items_center()
            .gap(12.0)
            .child(el().w(40.0).child(Text::new("sm").size(Size::Sm).secondary().build(k)))
            .child(
                Select::new(&s.ui, "select-size-sm", &s.pages.select.open[3], |s: &mut crate::State| {
                    &mut s.pages.select.open[3]
                })
                .name("Select size sm")
                .size(Size::Sm)
                .width(200.0)
                .placeholder("Choose...")
                .options([SelectOption::new("a", "Option A"), SelectOption::new("b", "Option B")])
                .current(s.pages.select.sizes[1].as_deref())
                .on_change(|s: &mut crate::State, id| s.pages.select.sizes[1] = Some(id.to_owned()))
                .build(k, layer),
            ),
        row()
            .items_center()
            .gap(12.0)
            .child(el().w(40.0).child(Text::new("base").size(Size::Sm).secondary().build(k)))
            .child(
                Select::new(&s.ui, "select-size-base", &s.pages.select.open[4], |s: &mut crate::State| {
                    &mut s.pages.select.open[4]
                })
                .name("Select size base")
                .size(Size::Base)
                .width(200.0)
                .placeholder("Choose...")
                .options([SelectOption::new("a", "Option A"), SelectOption::new("b", "Option B")])
                .current(s.pages.select.sizes[2].as_deref())
                .on_change(|s: &mut crate::State, id| s.pages.select.sizes[2] = Some(id.to_owned()))
                .build(k, layer),
            ),
        row()
            .items_center()
            .gap(12.0)
            .child(el().w(40.0).child(Text::new("lg").size(Size::Sm).secondary().build(k)))
            .child(
                Select::new(&s.ui, "select-size-lg", &s.pages.select.open[5], |s: &mut crate::State| {
                    &mut s.pages.select.open[5]
                })
                .name("Select size lg")
                .size(Size::Lg)
                .width(200.0)
                .placeholder("Choose...")
                .options([SelectOption::new("a", "Option A"), SelectOption::new("b", "Option B")])
                .current(s.pages.select.sizes[3].as_deref())
                .on_change(|s: &mut crate::State, id| s.pages.select.sizes[3] = Some(id.to_owned()))
                .build(k, layer),
            ),
    ]);
    // end

    // code: Placement
    let placement = col().gap(16.0).children([
        row()
            .gap(16.0)
            .child(
                Select::new(&s.ui, "select-placement-0", &s.pages.select.open[6], |s: &mut crate::State| {
                    &mut s.pages.select.open[6]
                })
                .label("side=bottom (default)")
                .width(200.0)
                .side(Side::Bottom)
                .align(Align::Start)
                .side_offset(4.0)
                .current(Some(&s.pages.select.placement[0]))
                .options(planets())
                .on_change(|s: &mut crate::State, id| s.pages.select.placement[0] = id.to_owned())
                .build(k, layer),
            )
            .child(
                Select::new(&s.ui, "select-placement-1", &s.pages.select.open[7], |s: &mut crate::State| {
                    &mut s.pages.select.open[7]
                })
                .label("side=top")
                .width(200.0)
                .side(Side::Top)
                .align(Align::Start)
                .side_offset(4.0)
                .current(Some(&s.pages.select.placement[1]))
                .options(planets())
                .on_change(|s: &mut crate::State, id| s.pages.select.placement[1] = id.to_owned())
                .build(k, layer),
            ),
        row()
            .gap(16.0)
            .child(
                Select::new(&s.ui, "select-placement-2", &s.pages.select.open[8], |s: &mut crate::State| {
                    &mut s.pages.select.open[8]
                })
                .label("align=end")
                .width(200.0)
                .side(Side::Bottom)
                .align(Align::End)
                .side_offset(4.0)
                .current(Some(&s.pages.select.placement[2]))
                .options(planets())
                .on_change(|s: &mut crate::State, id| s.pages.select.placement[2] = id.to_owned())
                .build(k, layer),
            )
            .child(
                Select::new(&s.ui, "select-placement-3", &s.pages.select.open[9], |s: &mut crate::State| {
                    &mut s.pages.select.open[9]
                })
                .label("sideOffset=12")
                .width(200.0)
                .side(Side::Bottom)
                .align(Align::Start)
                .side_offset(12.0)
                .current(Some(&s.pages.select.placement[3]))
                .options(planets())
                .on_change(|s: &mut crate::State, id| s.pages.select.placement[3] = id.to_owned())
                .build(k, layer),
            ),
    ]);
    // end

    // code: Aligned to the selected option
    let dynamic = row().gap(32.0).items_start().children([
        Select::new(&s.ui, "select-dynamic-0", &s.pages.select.open[10], |s: &mut crate::State| {
            &mut s.pages.select.open[10]
        })
        .label("Anchored (default)")
        .description("Opens below the trigger")
        .width(200.0)
        .align_item_with_trigger(false)
        .current(Some(&s.pages.select.dynamic[0]))
        .options(planets())
        .on_change(|s: &mut crate::State, id| s.pages.select.dynamic[0] = id.to_owned())
        .build(k, layer),
        Select::new(&s.ui, "select-dynamic-1", &s.pages.select.open[11], |s: &mut crate::State| {
            &mut s.pages.select.open[11]
        })
        .label("Aligned to selection")
        .description("Selected option lands on the trigger")
        .width(200.0)
        .align_item_with_trigger(true)
        .current(Some(&s.pages.select.dynamic[1]))
        .options(planets())
        .on_change(|s: &mut crate::State, id| s.pages.select.dynamic[1] = id.to_owned())
        .build(k, layer),
    ]);
    // end

    // code: Without Visible Label
    let without_label = Select::new(&s.ui, "select-without-label", &s.pages.select.open[12], |s: &mut crate::State| {
        &mut s.pages.select.open[12]
    })
    .name("Select a fruit")
    .width(200.0)
    .current(Some(&s.pages.select.without_label))
    .options(fruit())
    .on_change(|s: &mut crate::State, id| s.pages.select.without_label = id.to_owned())
    .build(k, layer);
    // end

    // code: With Description
    let with_description =
        Select::new(&s.ui, "select-description", &s.pages.select.open[13], |s: &mut crate::State| {
            &mut s.pages.select.open[13]
        })
        .label("Issue Type")
        .description("Choose the category that best describes your issue")
        .width(280.0)
        .current(s.pages.select.description.as_deref())
        .options(issues())
        .on_change(|s: &mut crate::State, id| s.pages.select.description = Some(id.to_owned()))
        .build(k, layer);
    // end

    // code: With Error
    let with_error = Select::new(&s.ui, "select-error", &s.pages.select.open[14], |s: &mut crate::State| {
        &mut s.pages.select.open[14]
    })
    .label("Issue Type")
    .error("Please select an issue type")
    .width(280.0)
    .current(s.pages.select.error.as_deref())
    .options(issues())
    .on_change(|s: &mut crate::State, id| s.pages.select.error = Some(id.to_owned()))
    .build(k, layer);
    // end

    // code: Placeholder
    let placeholder = Select::new(&s.ui, "select-placeholder", &s.pages.select.open[15], |s: &mut crate::State| {
        &mut s.pages.select.open[15]
    })
    .label("Category")
    .placeholder("Choose a category...")
    .width(200.0)
    .current(s.pages.select.placeholder.as_deref())
    .options(issues())
    .on_change(|s: &mut crate::State, id| s.pages.select.placeholder = Some(id.to_owned()))
    .build(k, layer);
    // end

    // code: Label with Tooltip
    let with_tooltip = Select::new(&s.ui, "select-tooltip", &s.pages.select.open[16], |s: &mut crate::State| {
        &mut s.pages.select.open[16]
    })
    .label("Priority")
    .label_tooltip("Higher priority issues are addressed first")
    .placeholder("Select priority")
    .width(200.0)
    .current(s.pages.select.tooltip.as_deref())
    .options([
        SelectOption::new("low", "Low"),
        SelectOption::new("medium", "Medium"),
        SelectOption::new("high", "High"),
        SelectOption::new("critical", "Critical"),
    ])
    .on_change(|s: &mut crate::State, id| s.pages.select.tooltip = Some(id.to_owned()))
    .build(k, layer);
    // end

    // code: Custom Rendering
    let custom_rendering = Select::new(&s.ui, "select-custom", &s.pages.select.open[17], |s: &mut crate::State| {
        &mut s.pages.select.open[17]
    })
    .label("Language")
    .width(200.0)
    .current(Some(&s.pages.select.language))
    .render_value(|ids| {
        let id = ids.first().map(String::as_str).unwrap_or("");
        LANGUAGES
            .iter()
            .find(|(value, _, _)| *value == id)
            .map(|(_, label, emoji)| format!("{emoji} {label}"))
            .unwrap_or_default()
    })
    .options(LANGUAGES.iter().map(|(id, label, emoji)| SelectOption::new(*id, format!("{emoji} {label}"))))
    .on_change(|s: &mut crate::State, id| s.pages.select.language = id.to_owned())
    .build(k, layer);
    // end

    // code: Loading
    let loading_demo = col().w_fit().gap(16.0).children([
        Text::new("Loading State").size(Size::Lg).leading(19.5).build(k),
        Select::new(&s.ui, "select-loading", &s.pages.select.open[18], |s: &mut crate::State| {
            &mut s.pages.select.open[18]
        })
        .name("Loading select")
        .width(200.0)
        .loading(true)
        .build(k, layer),
        Text::new("Loading From Server (simulated 2s delay)").size(Size::Lg).leading(19.5).build(k),
        Select::new(&s.ui, "select-loading-data", &s.pages.select.open[19], |s: &mut crate::State| {
            &mut s.pages.select.open[19]
        })
        .label("Assignee")
        .width(200.0)
        .loading(!s.pages.select.loaded)
        .placeholder("Select assignee")
        .current(s.pages.select.assignee.as_deref())
        .options(if s.pages.select.loaded {
            LOADING_NAMES.iter().map(|name| SelectOption::new(*name, *name)).collect::<Vec<_>>()
        } else {
            Vec::new()
        })
        .on_change(|s: &mut crate::State, id| s.pages.select.assignee = Some(id.to_owned()))
        .build(k, layer),
    ]);
    // end

    // code: Multiple Selection
    let multiple = Select::new(&s.ui, "select-multiple", &s.pages.select.open[20], |s: &mut crate::State| {
        &mut s.pages.select.open[20]
    })
    .label("Visible Columns")
    .width(250.0)
    .multiple(true)
    .selected(s.pages.select.multiple.iter().cloned())
    .render_value(|ids| {
        if ids.len() > 3 { format!("{} and {} more", ids[..2].join(", "), ids.len() - 2) } else { ids.join(", ") }
    })
    .options([
        SelectOption::new("Name", "Name"),
        SelectOption::new("Location", "Location"),
        SelectOption::new("Size", "Size"),
        SelectOption::new("Read", "Read"),
        SelectOption::new("Write", "Write"),
        SelectOption::new("CreatedAt", "Created At"),
    ])
    .on_toggle(|s: &mut crate::State, id| {
        let values = &mut s.pages.select.multiple;
        if let Some(pos) = values.iter().position(|value| value == id) {
            values.remove(pos);
        } else {
            values.push(id.to_owned());
        }
    })
    .build(k, layer);
    // end

    // code: More Example
    let complex = Select::new(&s.ui, "select-complex", &s.pages.select.open[21], |s: &mut crate::State| {
        &mut s.pages.select.open[21]
    })
    .label("Author")
    .description("Select the primary author for this document")
    .placeholder("Select an author")
    .width(200.0)
    .current(s.pages.select.author.as_deref())
    .render_value(|ids| {
        let id = ids.first().map(String::as_str).unwrap_or("");
        AUTHORS.iter().find(|(value, _, _)| *value == id).map(|(_, name, _)| (*name).to_owned()).unwrap_or_default()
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
    .on_change(|s: &mut crate::State, id| s.pages.select.author = Some(id.to_owned()))
    .build(k, layer);
    // end

    // code: Disabled Options
    let disabled_options =
        Select::new(&s.ui, "select-disabled-options", &s.pages.select.open[22], |s: &mut crate::State| {
            &mut s.pages.select.open[22]
        })
        .label("Deployment Region")
        .placeholder("Choose a region...")
        .width(250.0)
        .current(s.pages.select.region.as_deref())
        .options(REGIONS.iter().map(|(id, label, disabled)| SelectOption::new(*id, *label).disabled(*disabled)))
        .on_change(|s: &mut crate::State, id| s.pages.select.region = Some(id.to_owned()))
        .build(k, layer);
    // end

    // code: Disabled Items (via items prop)
    let disabled_items =
        Select::new(&s.ui, "select-disabled-items", &s.pages.select.open[23], |s: &mut crate::State| {
            &mut s.pages.select.open[23]
        })
        .label("Plan")
        .width(200.0)
        .current(s.pages.select.plan.as_deref())
        .options([
            SelectOption::new("free", "Free"),
            SelectOption::new("pro", "Pro"),
            SelectOption::new("business", "Business").disabled(true),
            SelectOption::new("enterprise", "Enterprise").disabled(true),
        ])
        .on_change(|s: &mut crate::State, id| s.pages.select.plan = Some(id.to_owned()))
        .build(k, layer);
    // end

    // code: Grouped Options
    let grouped = Select::new(&s.ui, "select-grouped", &s.pages.select.open[24], |s: &mut crate::State| {
        &mut s.pages.select.open[24]
    })
    .label("Food")
    .placeholder("Pick a food...")
    .width(220.0)
    .current(s.pages.select.food.as_deref())
    .options(FOODS.iter().map(|(id, label, group, separator)| {
        let option = SelectOption::new(*id, *label).group(*group);
        if *separator { option.separator_before() } else { option }
    }))
    .on_change(|s: &mut crate::State, id| s.pages.select.food = Some(id.to_owned()))
    .build(k, layer);
    // end

    // code: Groups with Disabled
    let grouped_disabled =
        Select::new(&s.ui, "select-grouped-disabled", &s.pages.select.open[25], |s: &mut crate::State| {
            &mut s.pages.select.open[25]
        })
        .label("Server Region")
        .placeholder("Select a region...")
        .width(260.0)
        .current(s.pages.select.server_region.as_deref())
        .options(SERVER_REGIONS.iter().map(|(id, label, disabled, unavailable)| {
            let option = SelectOption::new(*id, *label)
                .group(if *unavailable { "Unavailable" } else { "Available" })
                .disabled(*disabled);
            if *id == "ap-south-1" { option.separator_before() } else { option }
        }))
        .on_change(|s: &mut crate::State, id| s.pages.select.server_region = Some(id.to_owned()))
        .build(k, layer);
    // end

    // code: Long List (Scrolling Test)
    let long_list = Select::new(&s.ui, "select-long-list", &s.pages.select.open[26], |s: &mut crate::State| {
        &mut s.pages.select.open[26]
    })
    .label("Long List Select")
    .description("Tests scrolling behavior with many options")
    .placeholder("Choose an option...")
    .width(220.0)
    .current(s.pages.select.long_list.as_deref())
    .options((1..=50).map(|i| SelectOption::new(format!("item-{i}"), format!("Option {i}"))))
    .on_change(|s: &mut crate::State, id| s.pages.select.long_list = Some(id.to_owned()))
    .build(k, layer);
    // end

    // code: Highlight Item On Hover Off
    let hover_off = Select::new(&s.ui, "select-hover-off", &s.pages.select.open[27], |s: &mut crate::State| {
        &mut s.pages.select.open[27]
    })
    .name("Fruit")
    .width(200.0)
    .placeholder("Choose a fruit...")
    .highlight_item_on_hover(false)
    .current(s.pages.select.hover_off.as_deref())
    .options(fruit())
    .on_change(|s: &mut crate::State, id| s.pages.select.hover_off = Some(id.to_owned()))
    .build(k, layer);
    // end

    // code: Item Highlighted
    let highlighted = Select::new(&s.ui, "select-highlighted", &s.pages.select.open[28], |s: &mut crate::State| {
        &mut s.pages.select.open[28]
    })
    .name("Fruit")
    .width(200.0)
    .placeholder("Choose a fruit...")
    .options(fruit())
    .on_item_highlighted(|s: &mut crate::State, item| s.pages.select.highlighted = item.map(str::to_owned))
    .build(k, layer);
    let highlighted_demo = col().items_start().gap(8.0).child(highlighted).child(
        row().child(Text::new("Highlighted: ").size(Size::Sm).secondary().build(k)).child(
            Text::new(s.pages.select.highlighted.clone().unwrap_or_else(|| "none".into())).size(Size::Sm).build(k),
        ),
    );
    // end

    // code: With Rich Error
    let line = TextStyle::new(13.0, 400.0).lh(13.0 * 1.375);
    let strong_line = TextStyle::new(13.0, 700.0).lh(13.0 * 1.375);
    let rich_error_message = row().flex_wrap().items_baseline().children([
        text("Issue Type").font(strong_line).color(k.text_danger),
        text(" is required. ").font(line).color(k.text_danger),
        Link::new("Learn more", "#").font(line).build(k),
    ]);
    let with_rich_error = Select::new(&s.ui, "select-rich-error", &s.pages.select.open[29], |s: &mut crate::State| {
        &mut s.pages.select.open[29]
    })
    .label("Issue Type")
    .error(rich_error_message)
    .width(280.0)
    .options(issues())
    .build(k, layer);
    // end

    // code: Read-Only
    let read_only = Select::new(&s.ui, "select-read-only", &s.pages.select.open[30], |s: &mut crate::State| {
        &mut s.pages.select.open[30]
    })
    .label("Issue Type")
    .read_only(true)
    .current(Some("bug"))
    .width(280.0)
    .options(issues())
    .build(k, layer);
    // end

    // code: Offset and Anchor
    let anchor_box = row().key("select-anchor-box").child(Text::new("Anchor").size(Size::Sm).secondary().build(k));
    let anchored = Select::new(&s.ui, "select-anchored", &s.pages.select.open[31], |s: &mut crate::State| {
        &mut s.pages.select.open[31]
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
    // end

    // code: Modal and Non-Modal
    let behind = Button::new(format!("Behind: {}", s.pages.select.behind))
        .on_press(|s: &mut crate::State| s.pages.select.behind += 1)
        .build(k);
    let modal_on = Select::new(&s.ui, "select-modal-on", &s.pages.select.open[34], |s: &mut crate::State| {
        &mut s.pages.select.open[34]
    })
    .label("Modal")
    .width(200.0)
    .options(issues())
    .build(k, layer);
    let modal_off = Select::new(&s.ui, "select-modal-off", &s.pages.select.open[35], |s: &mut crate::State| {
        &mut s.pages.select.open[35]
    })
    .label("Non-Modal")
    .modal(false)
    .width(200.0)
    .options(issues())
    .build(k, layer);
    let modal_demo = col().items_start().gap(24.0).child(behind).child(modal_on).child(modal_off);
    // end

    // code: Open Change Complete
    let complete = Select::new(&s.ui, "select-complete", &s.pages.select.open[33], |s: &mut crate::State| {
        &mut s.pages.select.open[33]
    })
    .label("Issue Type")
    .width(280.0)
    .options(issues())
    .on_open_change_complete(
        |s: &mut crate::State, open: bool| {
            if open { s.pages.select.opened += 1 } else { s.pages.select.closed += 1 }
        },
    )
    .build(k, layer);
    let complete_demo = col().items_start().gap(8.0).child(complete).child(
        Text::new(format!("Opened: {} Closed: {}", s.pages.select.opened, s.pages.select.closed))
            .size(Size::Sm)
            .secondary()
            .build(k),
    );
    // end

    // code: App Driven
    let app_list =
        Select::new(&s.ui, "select-app", &s.pages.select.open[36], |s: &mut crate::State| &mut s.pages.select.open[36])
            .label("Issue Type")
            .width(200.0)
            .options(issues())
            .on_open_change_complete(
                |s: &mut crate::State, open: bool| {
                    if open { s.pages.select.app_opened += 1 } else { s.pages.select.app_closed += 1 }
                },
            )
            .build(k, layer);
    let app_buttons = row()
        .gap(8.0)
        .child(Button::new("Open from app").on_press(|s: &mut crate::State| s.pages.select.open[36].open()).build(k))
        .child(Button::new("Close from app").on_press(|s: &mut crate::State| s.pages.select.open[36].close()).build(k))
        .child(
            Button::new("Open and close in one frame")
                .on_press(|s: &mut crate::State| {
                    s.pages.select.open[36].open();
                    s.pages.select.open[36].close();
                })
                .build(k),
        );
    let app_count = Text::new(format!("Opened: {} Closed: {}", s.pages.select.app_opened, s.pages.select.app_closed))
        .size(Size::Sm)
        .secondary()
        .build(k);
    let app_demo = col().items_start().gap(8.0).child(app_count).child(app_buttons).child(app_list);
    // end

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
