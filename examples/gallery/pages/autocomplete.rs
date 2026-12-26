use kumo_rune::{AutoHighlight, Autocomplete, Button, SelectOption, Size, SuggestMode, SuggestState, Theme, Text, say, type_};
use rune::{Align, El, Side, col, el, row};

use super::Demos;

const FRUITS: [&str; 33] = [
    "Apple",
    "Apricot",
    "Avocado",
    "Banana",
    "Blackberry",
    "Blueberry",
    "Cantaloupe",
    "Cherry",
    "Coconut",
    "Cranberry",
    "Date",
    "Dragon Fruit",
    "Fig",
    "Grape",
    "Grapefruit",
    "Guava",
    "Honeydew",
    "Kiwi",
    "Lemon",
    "Lime",
    "Lychee",
    "Mango",
    "Nectarine",
    "Orange",
    "Papaya",
    "Passion Fruit",
    "Peach",
    "Pear",
    "Pineapple",
    "Plum",
    "Raspberry",
    "Strawberry",
    "Watermelon",
];

const LANGUAGES: [(&str, &str, &str); 16] = [
    ("en", "English", "🇬🇧"),
    ("cs", "Čeština", "🇨🇿"),
    ("de", "Deutsch", "🇩🇪"),
    ("es", "Español", "🇪🇸"),
    ("fr", "Français", "🇫🇷"),
    ("it", "Italiano", "🇮🇹"),
    ("pt-BR", "Português (Brasil)", "🇧🇷"),
    ("pt-PT", "Português (Portugal)", "🇵🇹"),
    ("sv", "Svenska", "🇸🇪"),
    ("vi", "Tiếng Việt", "🇻🇳"),
    ("tr", "Türkçe", "🇹🇷"),
    ("ru", "Русский", "🇷🇺"),
    ("ja", "日本語", "🇯🇵"),
    ("ko", "한국어", "🇰🇷"),
    ("zh-Hans", "简体中文", "🇨🇳"),
    ("zh-Hant", "繁體中文", "🇹🇼"),
];

const COUNTRIES: [(&str, &str); 20] = [
    ("us", "United States"),
    ("gb", "United Kingdom"),
    ("de", "Germany"),
    ("fr", "France"),
    ("jp", "Japan"),
    ("cn", "China"),
    ("in", "India"),
    ("br", "Brazil"),
    ("ca", "Canada"),
    ("au", "Australia"),
    ("mx", "Mexico"),
    ("kr", "South Korea"),
    ("it", "Italy"),
    ("es", "Spain"),
    ("nl", "Netherlands"),
    ("se", "Sweden"),
    ("no", "Norway"),
    ("pl", "Poland"),
    ("ar", "Argentina"),
    ("za", "South Africa"),
];

pub struct State {
    // code: Autocomplete
    hero: SuggestState,
    // end
    // code: Controlled
    controlled: SuggestState,
    controlled_value: String,
    // end
    // code: With Field
    field: SuggestState,
    // end
    // code: Error State
    error: SuggestState,
    // end
    // code: Grouped
    grouped: SuggestState,
    // end
    // code: Sizes
    sizes: [SuggestState; 4],
    // end
    // code: Own Row Content and Disabled
    rows: SuggestState,
    // end
    // code: Own Match Function
    own_filter: SuggestState,
    // end
    // code: Ready-Filtered List
    ready: SuggestState,
    // end
    // code: Limit and No Loop
    limit_loop: SuggestState,
    // end
    // code: Open on Click, Highlight Always
    open_auto: SuggestState,
    // end
    // code: Keep Highlight, No Hover Highlight
    keep_hover: SuggestState,
    // end
    // code: Highlight Callback
    highlight_cb: SuggestState,
    highlighted_text: String,
    // end
    // code: Inline Completion
    inline_mode: SuggestState,
    inline_typed: String,
    // end
    // code: Read-Only
    read_only: SuggestState,
    // end
    // code: Offset and Anchor
    anchored: SuggestState,
    // end
    // code: Modal
    modal_on: SuggestState,
    // end
    // code: Behind and Non-Modal
    modal_off: SuggestState,
    behind: usize,
    // end
    // code: Open Change Complete
    complete: SuggestState,
    opened: usize,
    closed: usize,
    // end
    // code: App Driven
    app: SuggestState,
    app_opened: usize,
    app_closed: usize,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            hero: SuggestState::default(),
            controlled: SuggestState::default(),
            controlled_value: String::new(),
            field: SuggestState::default(),
            error: SuggestState::default(),
            grouped: SuggestState::default(),
            sizes: std::array::from_fn(|_| SuggestState::default()),
            rows: SuggestState::default(),
            own_filter: SuggestState::default(),
            ready: SuggestState::default(),
            limit_loop: SuggestState::default(),
            open_auto: SuggestState::default(),
            keep_hover: SuggestState::default(),
            highlight_cb: SuggestState::default(),
            highlighted_text: "none".into(),
            inline_mode: SuggestState::default(),
            inline_typed: String::new(),
            read_only: SuggestState::default(),
            anchored: SuggestState::default(),
            modal_on: SuggestState::default(),
            modal_off: SuggestState::default(),
            behind: 0,
            complete: SuggestState::default(),
            opened: 0,
            app: SuggestState::default(),
            app_opened: 0,
            app_closed: 0,
            closed: 0,
        }
    }
}

// code: Own Row Content and Disabled
/// A row with a tint square before its label, and the plain disabled row for Banana.
fn fruit_rows(k: &Theme) -> Vec<SelectOption> {
    let rich = |id: &str, label: &str| {
        SelectOption::new(id, label).content(
            row()
                .items_center()
                .gap(8.0)
                .child(el().size(16.0, 16.0).radius(4.0).fill(k.tint))
                .child(say(label, type_::BASE, k.text_default)),
        )
    };
    vec![
        rich("apple", "Apple"),
        rich("apricot", "Apricot"),
        rich("avocado", "Avocado"),
        SelectOption::new("banana", "Banana").disabled(true),
        rich("blackberry", "Blackberry"),
    ]
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Autocomplete
    let hero = Autocomplete::new("ac-hero", "Fruits", &s.pages.autocomplete.hero, |s: &mut crate::State| {
        &mut s.pages.autocomplete.hero
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .build(k, layer);
    // end

    // code: Controlled
    let controlled = col().w(320.0).gap(12.0).child(
        Autocomplete::new("ac-controlled", "Fruit", &s.pages.autocomplete.controlled, |s: &mut crate::State| {
            &mut s.pages.autocomplete.controlled
        })
        .placeholder("Type a fruit…")
        .options(FRUITS)
        .on_change(|s: &mut crate::State, text| s.pages.autocomplete.controlled_value = text.to_owned())
        .on_choose(|s: &mut crate::State, text| s.pages.autocomplete.controlled_value = text.to_owned())
        .build(k, layer),
    );
    let controlled = if s.pages.autocomplete.controlled_value.is_empty() {
        controlled
    } else {
        controlled.child(
            row()
                .items_baseline()
                .child(Text::new("Value: ").size(Size::Sm).secondary().build(k))
                .child(Text::new(s.pages.autocomplete.controlled_value.clone()).size(Size::Sm).bold().build(k)),
        )
    };
    // end

    // code: With Field
    let field = el().w(320.0).child(
        Autocomplete::new("ac-field", "Language", &s.pages.autocomplete.field, |s: &mut crate::State| {
            &mut s.pages.autocomplete.field
        })
        .field_label("Language")
        .description("Start typing to filter languages")
        .placeholder("Search a language…")
        .options(LANGUAGES.map(|(_, label, emoji)| format!("{emoji} {label}")))
        .build(k, layer),
    );
    // end

    // code: Error State
    let error = el().w(320.0).child(
        Autocomplete::new("ac-error", "Country", &s.pages.autocomplete.error, |s: &mut crate::State| {
            &mut s.pages.autocomplete.error
        })
        .field_label("Country")
        .error("Please enter a valid country")
        .placeholder("Search countries…")
        .options(COUNTRIES.map(|(_, label)| label))
        .build(k, layer),
    );
    // end

    // code: Grouped
    let grouped = Autocomplete::new("ac-grouped", "Region", &s.pages.autocomplete.grouped, |s: &mut crate::State| {
        &mut s.pages.autocomplete.grouped
    })
    .placeholder("Select region…")
    .group("North America")
    .options(["US East (Virginia)", "US West (Oregon)", "Canada (Central)"])
    .group("Europe")
    .options(["EU West (Ireland)", "EU Central (Frankfurt)", "EU North (Stockholm)"])
    .group("Asia Pacific")
    .options(["AP Southeast (Singapore)", "AP Northeast (Tokyo)", "AP South (Mumbai)"])
    .build(k, layer);
    // end

    // The page makes the demo as wide as its four fields side by side.
    // code: Sizes
    let sizes = row().w_full().max_w(754.0).flex_wrap().items_center().gap(16.0).children([
        Autocomplete::new("ac-size-0", "Fruit", &s.pages.autocomplete.sizes[0], |s: &mut crate::State| {
            &mut s.pages.autocomplete.sizes[0]
        })
        .size(Size::Xs)
        .placeholder("xs")
        .options(FRUITS[..10].iter().copied())
        .build(k, layer),
        Autocomplete::new("ac-size-1", "Fruit", &s.pages.autocomplete.sizes[1], |s: &mut crate::State| {
            &mut s.pages.autocomplete.sizes[1]
        })
        .size(Size::Sm)
        .placeholder("sm")
        .options(FRUITS[..10].iter().copied())
        .build(k, layer),
        Autocomplete::new("ac-size-2", "Fruit", &s.pages.autocomplete.sizes[2], |s: &mut crate::State| {
            &mut s.pages.autocomplete.sizes[2]
        })
        .size(Size::Base)
        .placeholder("base (default)")
        .options(FRUITS[..10].iter().copied())
        .build(k, layer),
        Autocomplete::new("ac-size-3", "Fruit", &s.pages.autocomplete.sizes[3], |s: &mut crate::State| {
            &mut s.pages.autocomplete.sizes[3]
        })
        .size(Size::Lg)
        .placeholder("lg")
        .options(FRUITS[..10].iter().copied())
        .build(k, layer),
    ]);
    // end

    // code: Own Row Content and Disabled
    let rows = Autocomplete::new("ac-rows", "Fruit", &s.pages.autocomplete.rows, |s: &mut crate::State| {
        &mut s.pages.autocomplete.rows
    })
    .placeholder("Search fruits…")
    .options(fruit_rows(k))
    .build(k, layer);
    // end

    // code: Own Match Function
    let own_filter = Autocomplete::new("ac-own-filter", "Fruit", &s.pages.autocomplete.own_filter, |s: &mut crate::State| {
        &mut s.pages.autocomplete.own_filter
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .filter(|label, query| label.to_lowercase().starts_with(&query.to_lowercase()))
    .build(k, layer);
    // end

    // code: Ready-Filtered List
    let ready = Autocomplete::new("ac-ready-filter", "Fruit", &s.pages.autocomplete.ready, |s: &mut crate::State| {
        &mut s.pages.autocomplete.ready
    })
    .placeholder("Search fruits…")
    .options(["Banana", "Mango"])
    .prefiltered(true)
    .build(k, layer);
    // end

    // code: Limit and No Loop
    let limit_loop = Autocomplete::new("ac-limit-loop", "Fruit", &s.pages.autocomplete.limit_loop, |s: &mut crate::State| {
        &mut s.pages.autocomplete.limit_loop
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .limit(3)
    .loop_focus(false)
    .build(k, layer);
    // end

    // code: Open on Click, Highlight Always
    let open_auto = Autocomplete::new("ac-open-auto", "Fruit", &s.pages.autocomplete.open_auto, |s: &mut crate::State| {
        &mut s.pages.autocomplete.open_auto
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .open_on_input_click(true)
    .auto_highlight(AutoHighlight::Always)
    .build(k, layer);
    // end

    // code: Keep Highlight, No Hover Highlight
    let keep_hover = Autocomplete::new("ac-keep-hover", "Fruit", &s.pages.autocomplete.keep_hover, |s: &mut crate::State| {
        &mut s.pages.autocomplete.keep_hover
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .auto_highlight(true)
    .keep_highlight(true)
    .highlight_item_on_hover(false)
    .build(k, layer);
    // end

    // code: Highlight Callback
    let highlight_cb = col().w_fit().gap(12.0).child(el().w(320.0).child(
        Autocomplete::new("ac-highlight-cb", "Fruit", &s.pages.autocomplete.highlight_cb, |s: &mut crate::State| {
            &mut s.pages.autocomplete.highlight_cb
        })
        .placeholder("Search fruits…")
        .options(FRUITS)
        .on_item_highlighted(|s: &mut crate::State, id| {
            s.pages.autocomplete.highlighted_text = id.unwrap_or("none").to_owned();
        })
        .build(k, layer),
    ))
    .child(
        Text::new(format!("Highlighted: {}", s.pages.autocomplete.highlighted_text))
            .size(Size::Sm)
            .secondary()
            .build(k),
    );
    // end

    // code: Inline Completion
    let inline_mode = col().w_fit().gap(12.0).child(el().w(320.0).child(
        Autocomplete::new("ac-inline-mode", "Fruit", &s.pages.autocomplete.inline_mode, |s: &mut crate::State| {
            &mut s.pages.autocomplete.inline_mode
        })
        .placeholder("Search fruits…")
        .options(FRUITS)
        .mode(SuggestMode::Both)
        .auto_highlight(true)
        .on_change(|s: &mut crate::State, text| s.pages.autocomplete.inline_typed = text.to_owned())
        .build(k, layer),
    ))
    .child(
        Text::new(format!("Typed: {}", s.pages.autocomplete.inline_typed))
            .size(Size::Sm)
            .secondary()
            .build(k),
    );
    // end

    // code: Read-Only
    let read_only = Autocomplete::new("ac-read-only", "Fruit", &s.pages.autocomplete.read_only, |s: &mut crate::State| {
        &mut s.pages.autocomplete.read_only
    })
    .placeholder("Search fruits…")
    .options(FRUITS[..10].iter().copied())
    .read_only(true)
    .build(k, layer);
    // end

    // code: Offset and Anchor
    let anchor_box = row().key("ac-anchor-box").child(Text::new("Anchor").size(Size::Sm).secondary().build(k));
    let anchored = Autocomplete::new("ac-anchored", "Fruit", &s.pages.autocomplete.anchored, |s: &mut crate::State| {
        &mut s.pages.autocomplete.anchored
    })
    .placeholder("Search fruits…")
    .options(FRUITS[..10].iter().copied())
    .side(Side::Top)
    .align(Align::End)
    .side_offset(8.0)
    .align_offset(20.0)
    .anchor("ac-anchor-box")
    .build(k, layer);
    let anchored_demo = col().items_start().gap(16.0).child(anchor_box).child(anchored);
    // end

    // code: Modal
    let modal_on = Autocomplete::new("ac-modal", "Fruit", &s.pages.autocomplete.modal_on, |s: &mut crate::State| {
        &mut s.pages.autocomplete.modal_on
    })
    .placeholder("Search fruits…")
    .options(FRUITS[..10].iter().copied())
    .modal(true)
    .build(k, layer);
    // end

    // code: Behind and Non-Modal
    let behind = Button::new(format!("Behind: {}", s.pages.autocomplete.behind))
        .on_press(|s: &mut crate::State| s.pages.autocomplete.behind += 1)
        .build(k);
    let modal_off = Autocomplete::new("ac-modal-off", "Non-Modal", &s.pages.autocomplete.modal_off, |s: &mut crate::State| {
        &mut s.pages.autocomplete.modal_off
    })
    .placeholder("Search fruits")
    .options(FRUITS[..10].iter().copied())
    .modal(false)
    .build(k, layer);
    let behind_demo = row().items_start().gap(24.0).child(modal_off).child(behind);
    // end

    // code: Open Change Complete
    let complete = Autocomplete::new("ac-complete", "Fruit", &s.pages.autocomplete.complete, |s: &mut crate::State| {
        &mut s.pages.autocomplete.complete
    })
    .placeholder("Search fruits…")
    .options(FRUITS[..10].iter().copied())
    .on_open_change_complete(|s: &mut crate::State, open: bool| {
        if open { s.pages.autocomplete.opened += 1 } else { s.pages.autocomplete.closed += 1 }
    })
    .build(k, layer);
    let complete_demo = col().items_start().gap(8.0).child(complete).child(
        Text::new(format!("Opened: {} Closed: {}", s.pages.autocomplete.opened, s.pages.autocomplete.closed))
            .size(Size::Sm)
            .secondary()
            .build(k),
    );
    // end

    // code: App Driven
    let app_list = Autocomplete::new("ac-app", "Fruit", &s.pages.autocomplete.app, |s: &mut crate::State| {
        &mut s.pages.autocomplete.app
    })
    .placeholder("Search fruits…")
    .options(FRUITS[..10].iter().copied())
    .on_open_change_complete(|s: &mut crate::State, open: bool| {
        if open { s.pages.autocomplete.app_opened += 1 } else { s.pages.autocomplete.app_closed += 1 }
    })
    .build(k, layer);
    let app_buttons = row()
        .gap(8.0)
        .child(Button::new("Open from app").on_press(|s: &mut crate::State| s.pages.autocomplete.app.open()).build(k))
        .child(Button::new("Close from app").on_press(|s: &mut crate::State| s.pages.autocomplete.app.close()).build(k))
        .child(
            Button::new("Open and close in one frame")
                .on_press(|s: &mut crate::State| {
                    s.pages.autocomplete.app.open();
                    s.pages.autocomplete.app.close();
                })
                .build(k),
        );
    let app_count = Text::new(format!(
        "Opened: {} Closed: {}",
        s.pages.autocomplete.app_opened, s.pages.autocomplete.app_closed
    ))
    .size(Size::Sm)
    .secondary()
    .build(k);
    let app_demo = col().items_start().gap(8.0).child(app_count).child(app_buttons).child(app_list);
    // end

    vec![
        ("Autocomplete", hero),
        ("Controlled", controlled),
        ("With Field", field),
        ("Error State", error),
        ("Grouped", grouped),
        ("Sizes", sizes),
        ("Own Row Content and Disabled", rows),
        ("Own Match Function", own_filter),
        ("Ready-Filtered List", ready),
        ("Limit and No Loop", limit_loop),
        ("Open on Click, Highlight Always", open_auto),
        ("Keep Highlight, No Hover Highlight", keep_hover),
        ("Highlight Callback", highlight_cb),
        ("Inline Completion", inline_mode),
        ("Read-Only", read_only),
        ("Offset and Anchor", anchored_demo),
        ("Modal", modal_on),
        ("Behind and Non-Modal", behind_demo),
        ("Open Change Complete", complete_demo),
        ("App Driven", app_demo),
    ]
}
