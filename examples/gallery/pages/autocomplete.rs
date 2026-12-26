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

const SERVERS: [(&str, &[&str]); 3] = [
    (
        "North America",
        &["US East (Virginia)", "US West (Oregon)", "Canada (Central)"],
    ),
    ("Europe", &["EU West (Ireland)", "EU Central (Frankfurt)", "EU North (Stockholm)"]),
    ("Asia Pacific", &["AP Southeast (Singapore)", "AP Northeast (Tokyo)", "AP South (Mumbai)"]),
];

pub struct State {
    hero: SuggestState,
    controlled: SuggestState,
    controlled_value: String,
    field: SuggestState,
    error: SuggestState,
    grouped: SuggestState,
    sizes: [SuggestState; 4],
    rows: SuggestState,
    own_filter: SuggestState,
    ready: SuggestState,
    limit_loop: SuggestState,
    open_auto: SuggestState,
    keep_hover: SuggestState,
    highlight_cb: SuggestState,
    highlighted_text: String,
    inline_mode: SuggestState,
    inline_typed: String,
    read_only: SuggestState,
    anchored: SuggestState,
    modal_on: SuggestState,
    modal_off: SuggestState,
    behind: usize,
    complete: SuggestState,
    opened: usize,
    app: SuggestState,
    app_opened: usize,
    app_closed: usize,
    closed: usize,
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

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.autocomplete
}

fn language_label(index: usize) -> String {
    let (_, label, emoji) = LANGUAGES[index];
    format!("{emoji} {label}")
}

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

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.autocomplete;

    let hero = Autocomplete::new("ac-hero", "Fruits", &page.hero, |s: &mut crate::State| &mut state(s).hero)
        .placeholder("Search fruits…")
        .options(FRUITS)
        .build(k, layer);

    let controlled = col().w(320.0).gap(12.0).child(
        Autocomplete::new("ac-controlled", "Fruit", &page.controlled, |s: &mut crate::State| {
            &mut state(s).controlled
        })
        .placeholder("Type a fruit…")
        .options(FRUITS)
        .on_change(|s: &mut crate::State, text| state(s).controlled_value = text.to_owned())
        .on_choose(|s: &mut crate::State, text| state(s).controlled_value = text.to_owned())
        .build(k, layer),
    );
    let controlled = if page.controlled_value.is_empty() {
        controlled
    } else {
        controlled.child(
            row().items_baseline().child(
                kumo_rune::Text::new("Value: ").size(Size::Sm).secondary().build(k),
            ).child(
                kumo_rune::Text::new(page.controlled_value.clone())
                    .size(Size::Sm)
                    .bold()
                    .build(k),
            ),
        )
    };

    let field = el().w(320.0).child(
        LANGUAGES
            .iter()
            .enumerate()
            .fold(
                Autocomplete::new("ac-field", "Language", &page.field, |s: &mut crate::State| &mut state(s).field)
                    .field_label("Language")
                    .description("Start typing to filter languages")
                    .placeholder("Search a language…"),
                |c, (i, _)| c.options([language_label(i)]),
            )
            .build(k, layer),
    );

    let error = el().w(320.0).child(
        COUNTRIES
            .iter()
            .fold(
                Autocomplete::new("ac-error", "Country", &page.error, |s: &mut crate::State| &mut state(s).error)
                    .field_label("Country")
                    .error("Please enter a valid country")
                    .placeholder("Search countries…"),
                |c, (_, label)| c.options([*label]),
            )
            .build(k, layer),
    );

    let mut grouped =
        Autocomplete::new("ac-grouped", "Region", &page.grouped, |s: &mut crate::State| &mut state(s).grouped)
            .placeholder("Select region…");
    for (name, items) in SERVERS {
        grouped = grouped.group(name).options(items.iter().copied());
    }
    let grouped = grouped.build(k, layer);

    let sizes: Vec<El> = [
        (Size::Xs, "xs"),
        (Size::Sm, "sm"),
        (Size::Base, "base (default)"),
        (Size::Lg, "lg"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (size, placeholder))| {
        Autocomplete::new(
            format!("ac-size-{i}"),
            "Fruit",
            &page.sizes[i],
            move |s: &mut crate::State| &mut state(s).sizes[i],
        )
        .size(size)
        .placeholder(placeholder)
        .options(FRUITS[..10].iter().copied())
        .build(k, layer)
    })
    .collect();
    // The page makes the demo as wide as its four fields side by side.
    let sizes = row().w_full().max_w(754.0).flex_wrap().items_center().gap(16.0).children(sizes);

    let rows = Autocomplete::new("ac-rows", "Fruit", &page.rows, |s: &mut crate::State| &mut state(s).rows)
        .placeholder("Search fruits…")
        .options(fruit_rows(k))
        .build(k, layer);

    let own_filter = Autocomplete::new("ac-own-filter", "Fruit", &page.own_filter, |s: &mut crate::State| {
        &mut state(s).own_filter
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .filter(|label, query| label.to_lowercase().starts_with(&query.to_lowercase()))
    .build(k, layer);

    let ready = Autocomplete::new("ac-ready-filter", "Fruit", &page.ready, |s: &mut crate::State| &mut state(s).ready)
        .placeholder("Search fruits…")
        .options(["Banana", "Mango"])
        .prefiltered(true)
        .build(k, layer);

    let limit_loop = Autocomplete::new("ac-limit-loop", "Fruit", &page.limit_loop, |s: &mut crate::State| {
        &mut state(s).limit_loop
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .limit(3)
    .loop_focus(false)
    .build(k, layer);

    let open_auto = Autocomplete::new("ac-open-auto", "Fruit", &page.open_auto, |s: &mut crate::State| {
        &mut state(s).open_auto
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .open_on_input_click(true)
    .auto_highlight(AutoHighlight::Always)
    .build(k, layer);

    let keep_hover = Autocomplete::new("ac-keep-hover", "Fruit", &page.keep_hover, |s: &mut crate::State| {
        &mut state(s).keep_hover
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .auto_highlight(true)
    .keep_highlight(true)
    .highlight_item_on_hover(false)
    .build(k, layer);

    let highlight_cb = col().w_fit().gap(12.0).child(el().w(320.0).child(
        Autocomplete::new("ac-highlight-cb", "Fruit", &page.highlight_cb, |s: &mut crate::State| {
            &mut state(s).highlight_cb
        })
        .placeholder("Search fruits…")
        .options(FRUITS)
        .on_item_highlighted(|s: &mut crate::State, id| {
            state(s).highlighted_text = id.unwrap_or("none").to_owned();
        })
        .build(k, layer),
    ));
    let highlight_cb = highlight_cb.child(
        Text::new(format!("Highlighted: {}", page.highlighted_text))
            .size(Size::Sm)
            .secondary()
            .build(k),
    );

    let inline_mode = col().w_fit().gap(12.0).child(el().w(320.0).child(
        Autocomplete::new("ac-inline-mode", "Fruit", &page.inline_mode, |s: &mut crate::State| {
            &mut state(s).inline_mode
        })
        .placeholder("Search fruits…")
        .options(FRUITS)
        .mode(SuggestMode::Both)
        .auto_highlight(true)
        .on_change(|s: &mut crate::State, text| state(s).inline_typed = text.to_owned())
        .build(k, layer),
    ));
    let inline_mode = inline_mode.child(
        Text::new(format!("Typed: {}", page.inline_typed))
            .size(Size::Sm)
            .secondary()
            .build(k),
    );

    let read_only = Autocomplete::new("ac-read-only", "Fruit", &page.read_only, |s: &mut crate::State| {
        &mut state(s).read_only
    })
    .placeholder("Search fruits…")
    .options(FRUITS[..10].iter().copied())
    .read_only(true)
    .build(k, layer);

    let anchor_box = row().key("ac-anchor-box").child(Text::new("Anchor").size(Size::Sm).secondary().build(k));
    let anchored = Autocomplete::new("ac-anchored", "Fruit", &page.anchored, |s: &mut crate::State| {
        &mut state(s).anchored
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

    let behind = Button::new(format!("Behind: {}", page.behind))
        .on_press(|s: &mut crate::State| state(s).behind += 1)
        .build(k);
    let modal_off = Autocomplete::new("ac-modal-off", "Non-Modal", &page.modal_off, |s: &mut crate::State| &mut state(s).modal_off)
        .placeholder("Search fruits")
        .options(FRUITS[..10].iter().copied())
        .modal(false)
        .build(k, layer);
    let behind_demo = row().items_start().gap(24.0).child(modal_off).child(behind);

    let modal_on = Autocomplete::new("ac-modal", "Fruit", &page.modal_on, |s: &mut crate::State| &mut state(s).modal_on)
        .placeholder("Search fruits…")
        .options(FRUITS[..10].iter().copied())
        .modal(true)
        .build(k, layer);

    let complete = Autocomplete::new("ac-complete", "Fruit", &page.complete, |s: &mut crate::State| &mut state(s).complete)
        .placeholder("Search fruits…")
        .options(FRUITS[..10].iter().copied())
        .on_open_change_complete(|s: &mut crate::State, open: bool| {
            if open { state(s).opened += 1 } else { state(s).closed += 1 }
        })
        .build(k, layer);
    let complete_demo = col().items_start().gap(8.0).child(complete).child(
        Text::new(format!("Opened: {} Closed: {}", page.opened, page.closed)).size(Size::Sm).secondary().build(k),
    );

    let app_list = Autocomplete::new("ac-app", "Fruit", &page.app, |s: &mut crate::State| &mut state(s).app)
        .placeholder("Search fruits…")
        .options(FRUITS[..10].iter().copied())
        .on_open_change_complete(|s: &mut crate::State, open: bool| {
            if open { state(s).app_opened += 1 } else { state(s).app_closed += 1 }
        })
        .build(k, layer);
    let app_buttons = row()
        .gap(8.0)
        .child(Button::new("Open from app").on_press(|s: &mut crate::State| state(s).app.open()).build(k))
        .child(Button::new("Close from app").on_press(|s: &mut crate::State| state(s).app.close()).build(k))
        .child(
            Button::new("Open and close in one frame")
                .on_press(|s: &mut crate::State| {
                    state(s).app.open();
                    state(s).app.close();
                })
                .build(k),
        );
    let app_count = Text::new(format!("Opened: {} Closed: {}", page.app_opened, page.app_closed)).size(Size::Sm).secondary().build(k);
    let app_demo = col().items_start().gap(8.0).child(app_count).child(app_buttons).child(app_list);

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
