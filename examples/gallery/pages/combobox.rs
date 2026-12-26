use kumo_rune::{Button, Combobox, SelectOption, Size, SuggestState, Text, Theme, icons, say, type_};
use rune::{Align, El, Side, TextStyle, col, el, icon, row};

use super::Demos;

const FRUITS: [&str; 37] = [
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
    "Persimmon",
    "Pineapple",
    "Plum",
    "Pomegranate",
    "Raspberry",
    "Starfruit",
    "Strawberry",
    "Tangerine",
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

const DATABASES: [(&str, &str); 20] = [
    ("postgres", "PostgreSQL"),
    ("mysql", "MySQL"),
    ("mariadb", "MariaDB"),
    ("mongodb", "MongoDB"),
    ("redis", "Redis"),
    ("sqlite", "SQLite"),
    ("cassandra", "Apache Cassandra"),
    ("dynamodb", "Amazon DynamoDB"),
    ("couchdb", "CouchDB"),
    ("neo4j", "Neo4j"),
    ("elasticsearch", "Elasticsearch"),
    ("cockroachdb", "CockroachDB"),
    ("timescaledb", "TimescaleDB"),
    ("clickhouse", "ClickHouse"),
    ("firestore", "Google Firestore"),
    ("supabase", "Supabase"),
    ("planetscale", "PlanetScale"),
    ("fauna", "Fauna"),
    ("d1", "Cloudflare D1"),
    ("turso", "Turso"),
];

const SERVERS: [(&str, &[(&str, &str)]); 5] = [
    (
        "Asia",
        &[
            ("japan", "Japan"),
            ("china", "China"),
            ("singapore", "Singapore"),
            ("south-korea", "South Korea"),
            ("india", "India"),
            ("hong-kong", "Hong Kong"),
            ("taiwan", "Taiwan"),
            ("thailand", "Thailand"),
        ],
    ),
    (
        "Europe",
        &[
            ("germany", "Germany"),
            ("france", "France"),
            ("italy", "Italy"),
            ("uk", "United Kingdom"),
            ("netherlands", "Netherlands"),
            ("spain", "Spain"),
            ("poland", "Poland"),
            ("sweden", "Sweden"),
        ],
    ),
    (
        "North America",
        &[
            ("us-east", "United States (East)"),
            ("us-west", "United States (West)"),
            ("canada", "Canada"),
            ("mexico", "Mexico"),
        ],
    ),
    (
        "South America",
        &[("brazil", "Brazil"), ("argentina", "Argentina"), ("chile", "Chile")],
    ),
    ("Oceania", &[("australia", "Australia"), ("new-zealand", "New Zealand")]),
];

const BOTS: [(&str, &str, &str); 20] = [
    ("googlebot", "Googlebot", "Google"),
    ("bingbot", "Bingbot", "Microsoft"),
    ("yandexbot", "YandexBot", "Yandex"),
    ("duckduckbot", "DuckDuckBot", "DuckDuckGo"),
    ("baiduspider", "Baiduspider", "Baidu"),
    ("slurp", "Yahoo Slurp", "Yahoo"),
    ("applebot", "Applebot", "Apple"),
    ("facebookbot", "Facebookbot", "Meta"),
    ("twitterbot", "Twitterbot", "X"),
    ("linkedinbot", "LinkedInBot", "LinkedIn"),
    ("pinterestbot", "Pinterest", "Pinterest"),
    ("discordbot", "Discordbot", "Discord"),
    ("slackbot", "Slackbot", "Slack"),
    ("telegrambot", "TelegramBot", "Telegram"),
    ("whatsapp", "WhatsApp", "Meta"),
    ("semrushbot", "SemrushBot", "Semrush"),
    ("ahrefsbot", "AhrefsBot", "Ahrefs"),
    ("mj12bot", "MJ12bot", "Majestic"),
    ("dotbot", "DotBot", "Moz"),
    ("petalbot", "PetalBot", "Huawei"),
];

pub struct State {
    hero: SuggestState,
    hero_value: Option<String>,
    read_only: SuggestState,
    anchored: SuggestState,
    modal_on: SuggestState,
    modal_off: SuggestState,
    behind: usize,
    complete: SuggestState,
    read_only_many: SuggestState,
    focus: SuggestState,
    app: SuggestState,
    app_opened: usize,
    app_closed: usize,
    ids: SuggestState,
    ids_value: Option<String>,
    ids_many: SuggestState,
    ids_selected: Vec<String>,
    opened: usize,
    closed: usize,
    sizes_sm: SuggestState,
    sizes_sm_value: Option<String>,
    sizes_base: SuggestState,
    sizes_base_value: Option<String>,
    inside_sm: SuggestState,
    inside_sm_value: Option<String>,
    inside_base: SuggestState,
    inside_base_value: Option<String>,
    searchable: SuggestState,
    searchable_value: Option<String>,
    select: SuggestState,
    select_value: Option<String>,
    create: SuggestState,
    create_value: Option<String>,
    custom: SuggestState,
    custom_value: Option<String>,
    grouped: SuggestState,
    grouped_value: Option<String>,
    multiple: SuggestState,
    bots: Vec<String>,
    field: SuggestState,
    field_value: Option<String>,
    disabled_items: SuggestState,
    disabled_items_value: Option<String>,
    error: SuggestState,
    error_value: Option<String>,
    disabled_input: SuggestState,
    disabled_value: SuggestState,
    rows: SuggestState,
    empty_content: SuggestState,
    own_placeholder: SuggestState,
    own_placeholder_id: Option<String>,
    own_value: SuggestState,
    own_value_id: Option<String>,
    own_trigger: SuggestState,
    own_trigger_id: Option<String>,
    own_chips: SuggestState,
    own_chip_ids: Vec<String>,
    own_filter: SuggestState,
    ready: SuggestState,
    limit_loop: SuggestState,
    closed_click: SuggestState,
    auto_hl: SuggestState,
    hover_off: SuggestState,
    highlight_cb: SuggestState,
    highlighted_text: String,
}

impl Default for State {
    fn default() -> State {
        State {
            hero: SuggestState::new("Apple"),
            hero_value: Some("Apple".into()),
            read_only: SuggestState::default(),
            anchored: SuggestState::default(),
            modal_on: SuggestState::default(),
            modal_off: SuggestState::default(),
            behind: 0,
            complete: SuggestState::default(),
            read_only_many: SuggestState::default(),
            focus: SuggestState::default(),
            app: SuggestState::default(),
            app_opened: 0,
            app_closed: 0,
            ids: SuggestState::default(),
            ids_value: None,
            ids_many: SuggestState::default(),
            ids_selected: Vec::new(),
            opened: 0,
            closed: 0,
            sizes_sm: SuggestState::default(),
            sizes_sm_value: None,
            sizes_base: SuggestState::default(),
            sizes_base_value: None,
            inside_sm: SuggestState::default(),
            inside_sm_value: Some("en".into()),
            inside_base: SuggestState::default(),
            inside_base_value: Some("cs".into()),
            searchable: SuggestState::default(),
            searchable_value: Some("en".into()),
            select: SuggestState::default(),
            select_value: None,
            create: SuggestState::default(),
            create_value: None,
            custom: SuggestState::default(),
            custom_value: Some("en".into()),
            grouped: SuggestState::default(),
            grouped_value: None,
            multiple: SuggestState::default(),
            bots: Vec::new(),
            field: SuggestState::default(),
            field_value: None,
            disabled_items: SuggestState::default(),
            disabled_items_value: None,
            error: SuggestState::default(),
            error_value: None,
            disabled_input: SuggestState::new("Apple"),
            disabled_value: SuggestState::default(),
            rows: SuggestState::default(),
            empty_content: SuggestState::default(),
            own_placeholder: SuggestState::default(),
            own_placeholder_id: None,
            own_value: SuggestState::default(),
            own_value_id: Some("en".into()),
            own_trigger: SuggestState::default(),
            own_trigger_id: Some("de".into()),
            own_chips: SuggestState::default(),
            own_chip_ids: vec!["googlebot".into(), "bingbot".into()],
            own_filter: SuggestState::default(),
            ready: SuggestState::default(),
            limit_loop: SuggestState::default(),
            closed_click: SuggestState::default(),
            auto_hl: SuggestState::default(),
            hover_off: SuggestState::default(),
            highlight_cb: SuggestState::default(),
            highlighted_text: "none".into(),
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.combobox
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

/// Own empty-state content: a tint square followed by a line in the small subtle style.
fn empty_fruit(k: &Theme) -> El {
    row()
        .items_center()
        .gap(8.0)
        .child(el().size(16.0, 16.0).radius(4.0).fill(k.tint))
        .child(say("No matching fruit", TextStyle { size: 14.8, ..type_::BASE.lh(16.0) }, k.text_subtle))
}

/// A small brand dot followed by text in the given style and colour.
fn dot_label(text: &str, font: rune::TextStyle, ink: rune::Color, k: &Theme) -> El {
    row()
        .items_center()
        .gap(8.0)
        .child(el().size(8.0, 8.0).radius(4.0).fill(k.brand))
        .child(say(text, font, ink))
}

/// The same small dot with a shorter gap for a chip.
fn chip_dot_label(text: &str, k: &Theme) -> El {
    row()
        .items_center()
        .gap(4.0)
        .child(el().size(8.0, 8.0).radius(4.0).fill(k.brand))
        .child(say(text, type_::SM, k.text_default))
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.combobox;

    let hero = FRUITS.iter().fold(
        Combobox::new("cb-hero", "Fruit", &page.hero, |s: &mut crate::State| &mut state(s).hero)
            .placeholder("Please select"),
        |c, fruit| c.option(*fruit, *fruit),
    );
    let hero = hero
        .current(page.hero_value.as_deref())
        .on_change(|s: &mut crate::State, id| state(s).hero_value = id.map(str::to_owned))
        .build(k, layer);

    let sm = FRUITS[..8].iter().fold(
        Combobox::new("cb-size-sm", "Fruit", &page.sizes_sm, |s: &mut crate::State| &mut state(s).sizes_sm)
            .size(kumo_rune::Size::Sm)
            .placeholder("Small (sm)"),
        |c, fruit| c.option(*fruit, *fruit),
    )
    .current(page.sizes_sm_value.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).sizes_sm_value = id.map(str::to_owned))
    .build(k, layer);
    let base = FRUITS[..8].iter().fold(
        Combobox::new("cb-size-base", "Fruit", &page.sizes_base, |s: &mut crate::State| &mut state(s).sizes_base)
            .size(kumo_rune::Size::Base)
            .placeholder("Base (default)"),
        |c, fruit| c.option(*fruit, *fruit),
    )
    .current(page.sizes_base_value.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).sizes_base_value = id.map(str::to_owned))
    .build(k, layer);
    // The column is as wide as both fields side by side. A browser makes a field 8 points wider on a 1x screen.
    let sizes_w = if s.scale < 1.5 { 431.0 } else { 415.0 };
    let sizes = row().w(sizes_w).flex_wrap().items_center().gap(16.0).children([sm, base]);

    let inside_sm = LANGUAGES.iter().enumerate().fold(
        Combobox::new("cb-inside-sm", "Language", &page.inside_sm, |s: &mut crate::State| &mut state(s).inside_sm)
            .trigger_value()
            .size(kumo_rune::Size::Sm)
            .width(160.0)
            .search("Search"),
        |c, (i, (id, label, _))| c.option_shown(*id, language_label(i), *label),
    )
    .current(page.inside_sm_value.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).inside_sm_value = id.map(str::to_owned))
    .build(k, layer);
    let inside_base = LANGUAGES.iter().enumerate().fold(
        Combobox::new("cb-inside-base", "Language", &page.inside_base, |s: &mut crate::State| {
            &mut state(s).inside_base
        })
        .trigger_value()
        .width(180.0)
        .search("Search"),
        |c, (i, (id, label, _))| c.option_shown(*id, language_label(i), *label),
    )
    .current(page.inside_base_value.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).inside_base_value = id.map(str::to_owned))
    .build(k, layer);
    let sizes_inside = row().flex_wrap().items_center().gap(16.0).children([inside_sm, inside_base]);

    let searchable = LANGUAGES.iter().enumerate().fold(
        Combobox::new("cb-searchable", "Language", &page.searchable, |s: &mut crate::State| &mut state(s).searchable)
            .trigger_value()
            .width(200.0)
            .search("Search languages"),
        |c, (i, (id, label, _))| c.option_shown(*id, language_label(i), *label),
    )
    .current(page.searchable_value.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).searchable_value = id.map(str::to_owned))
    .build(k, layer);

    let select = LANGUAGES.iter().enumerate().fold(
        Combobox::new("cb-select", "Language", &page.select, |s: &mut crate::State| &mut state(s).select)
            .trigger_value()
            .width(200.0)
            .placeholder("Select a language")
            .search("Search languages"),
        |c, (i, (id, label, _))| c.option_shown(*id, language_label(i), *label),
    )
    .current(page.select_value.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).select_value = id.map(str::to_owned))
    .build(k, layer);

    let create = DATABASES.iter().fold(
        Combobox::new("cb-create", "Database", &page.create, |s: &mut crate::State| &mut state(s).create)
            .trigger_value()
            .width(240.0)
            .placeholder("Select a database")
            .search("Search databases")
            .empty("No databases found."),
        |c, (id, label)| c.option(*id, *label),
    )
    .current(page.create_value.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).create_value = id.map(str::to_owned))
    .build(k, layer);

    let custom = LANGUAGES.iter().enumerate().fold(
        Combobox::new("cb-custom", "Language", &page.custom, |s: &mut crate::State| &mut state(s).custom)
            .trigger_custom()
            .search("Search languages"),
        |c, (i, (id, _, _))| c.option(*id, language_label(i)),
    )
    .current(page.custom_value.as_deref())
    .on_change(|s: &mut crate::State, id| state(s).custom_value = id.map(str::to_owned))
    .build(k, layer);

    let mut grouped = Combobox::new("cb-grouped", "Server", &page.grouped, |s: &mut crate::State| {
        &mut state(s).grouped
    })
    .placeholder("Select server")
    .width(200.0);
    for (name, items) in SERVERS {
        grouped = grouped.group(name);
        for (id, label) in items {
            grouped = grouped.option(*id, *label);
        }
    }
    let grouped = grouped
        .current(page.grouped_value.as_deref())
        .on_change(|s: &mut crate::State, id| state(s).grouped_value = id.map(str::to_owned))
        .build(k, layer);

    let multiple =
        Combobox::new("cb-multiple", "Bots", &page.multiple, |s: &mut crate::State| &mut state(s).multiple)
            .multiple(true)
            .width(400.0)
            .placeholder("Select bots")
            .max_height(200.0)
            .selected(page.bots.clone());
    let multiple = BOTS
        .iter()
        .fold(multiple, |c, (id, label, author)| c.option_detail(*id, *label, *author))
        .on_change_many(|s: &mut crate::State, ids| state(s).bots = ids.to_vec())
        .build(k, layer);
    let multiple = row().gap(8.0).items_start().child(multiple).child(Button::new("Submit").primary().build(k));

    let field = el().w(320.0).child(
        DATABASES
            .iter()
            .fold(
                Combobox::new("cb-field", "Database", &page.field, |s: &mut crate::State| &mut state(s).field)
                    .field_label("Database")
                    .description("Select your preferred database")
                    .placeholder("Select database"),
                |c, (id, label)| c.option(*id, *label),
            )
            .current(page.field_value.as_deref())
            .on_change(|s: &mut crate::State, id| state(s).field_value = id.map(str::to_owned))
            .build(k, layer),
    );

    let disabled_input = FRUITS.iter().fold(
        Combobox::new("cb-disabled-input", "Fruit", &page.disabled_input, |s: &mut crate::State| {
            &mut state(s).disabled_input
        })
        .placeholder("Select fruit")
        .width(200.0)
        .disabled(true),
        |c, fruit| c.option(*fruit, *fruit),
    )
    .current(Some("Apple"))
    .build(k, layer);
    let disabled_value = LANGUAGES.iter().enumerate().fold(
        Combobox::new("cb-disabled-value", "Language", &page.disabled_value, |s: &mut crate::State| {
            &mut state(s).disabled_value
        })
        .trigger_value()
        .width(200.0)
        .disabled(true)
        .search("Search"),
        |c, (i, (id, label, _))| c.option_shown(*id, language_label(i), *label),
    )
    .current(Some("en"))
    .build(k, layer);
    let disabled = row().flex_wrap().items_start().gap(16.0).children([disabled_input, disabled_value]);

    let disabled_items = el().w(320.0).child(
        Combobox::new("cb-disabled-items", "Database", &page.disabled_items, |s: &mut crate::State| {
            &mut state(s).disabled_items
        })
        .placeholder("Select database")
        .option("postgres", "PostgreSQL")
        .option("mysql", "MySQL")
        .option_hint("mariadb", "MariaDB", "Beta", true)
        .option("mongodb", "MongoDB")
        .option_hint("cassandra", "Apache Cassandra", "Coming soon", true)
        .option("redis", "Redis")
        .option("d1", "Cloudflare D1")
        .current(page.disabled_items_value.as_deref())
        .on_change(|s: &mut crate::State, id| state(s).disabled_items_value = id.map(str::to_owned))
        .build(k, layer),
    );

    let error = el().w(320.0).child(
        DATABASES
            .iter()
            .fold(
                Combobox::new("cb-error", "Database", &page.error, |s: &mut crate::State| &mut state(s).error)
                    .field_label("Database")
                    .error("Please select a database")
                    .placeholder("Select database"),
                |c, (id, label)| c.option(*id, *label),
            )
            .current(page.error_value.as_deref())
            .on_change(|s: &mut crate::State, id| state(s).error_value = id.map(str::to_owned))
            .build(k, layer),
    );

    let rows = Combobox::new("cb-rows", "Fruit", &page.rows, |s: &mut crate::State| &mut state(s).rows)
        .placeholder("Please select")
        .options(fruit_rows(k))
        .build(k, layer);

    let empty_content = Combobox::new("cb-empty-content", "Fruit", &page.empty_content, |s: &mut crate::State| {
        &mut state(s).empty_content
    })
    .placeholder("Please select")
    .options(FRUITS)
    .empty_content(empty_fruit(k))
    .build(k, layer);

    let own_placeholder = LANGUAGES
        .iter()
        .enumerate()
        .fold(
            Combobox::new("cb-own-placeholder", "Language", &page.own_placeholder, |s: &mut crate::State| {
                &mut state(s).own_placeholder
            })
            .trigger_value()
            .placeholder_content(dot_label("Pick a language", type_::BASE, k.text_placeholder, k)),
            |c, (i, (id, label, _))| c.option_shown(*id, language_label(i), *label),
        )
        .current(page.own_placeholder_id.as_deref())
        .on_change(|s: &mut crate::State, id| state(s).own_placeholder_id = id.map(str::to_owned))
        .build(k, layer);

    let own_value = LANGUAGES
        .iter()
        .enumerate()
        .fold(
            Combobox::new("cb-own-value", "Language", &page.own_value, |s: &mut crate::State| &mut state(s).own_value)
                .trigger_value()
                .value_content(dot_label("English", type_::BASE, k.text_default, k)),
            |c, (i, (id, label, _))| c.option_shown(*id, language_label(i), *label),
        )
        .current(page.own_value_id.as_deref())
        .on_change(|s: &mut crate::State, id| state(s).own_value_id = id.map(str::to_owned))
        .build(k, layer);

    let custom_trigger = LANGUAGES
        .iter()
        .enumerate()
        .fold(
            Combobox::new("cb-own-trigger", "Language", &page.own_trigger, |s: &mut crate::State| {
                &mut state(s).own_trigger
            })
            .trigger_custom()
            .trigger_content(
                row()
                    .items_center()
                    .gap(4.0)
                    .child(dot_label("Deutsch", TextStyle { weight: 500.0, ..type_::XS }, k.text_default, k))
                    .child(icon(&icons::CARET_UP_DOWN, 14.0).color(k.text_subtle).a11y_hidden()),
            ),
            |c, (i, (id, label, _))| c.option_shown(*id, language_label(i), *label),
        )
        .current(page.own_trigger_id.as_deref())
        .on_change(|s: &mut crate::State, id| state(s).own_trigger_id = id.map(str::to_owned))
        .build(k, layer);

    let own_chips = BOTS
        .iter()
        .fold(
            Combobox::new("cb-own-chips", "Bots", &page.own_chips, |s: &mut crate::State| &mut state(s).own_chips)
                .multiple(true)
                .width(400.0)
                .placeholder("Select bots")
                .chip_content(|_, label| chip_dot_label(label, k))
                .selected(page.own_chip_ids.clone()),
            |c, (id, label, author)| c.option_detail(*id, *label, *author),
        )
        .on_change_many(|s: &mut crate::State, ids| state(s).own_chip_ids = ids.to_vec())
        .build(k, layer);

    let own_filter = Combobox::new("cb-own-filter", "Fruit", &page.own_filter, |s: &mut crate::State| {
        &mut state(s).own_filter
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .filter(|label, query| label.to_lowercase().starts_with(&query.to_lowercase()))
    .build(k, layer);

    let ready = Combobox::new("cb-ready-filter", "Fruit", &page.ready, |s: &mut crate::State| &mut state(s).ready)
        .placeholder("Search fruits…")
        .options(["Banana", "Mango"])
        .prefiltered(true)
        .build(k, layer);

    let limit_loop = Combobox::new("cb-limit-loop", "Fruit", &page.limit_loop, |s: &mut crate::State| {
        &mut state(s).limit_loop
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .limit(3)
    .loop_focus(false)
    .build(k, layer);

    let closed_click = Combobox::new("cb-closed-click", "Fruit", &page.closed_click, |s: &mut crate::State| {
        &mut state(s).closed_click
    })
    .placeholder("Search fruits…")
    .options(FRUITS)
    .open_on_input_click(false)
    .build(k, layer);

    let auto_hl = Combobox::new("cb-auto-hl", "Fruit", &page.auto_hl, |s: &mut crate::State| &mut state(s).auto_hl)
        .placeholder("Search fruits…")
        .options(FRUITS)
        .auto_highlight(true)
        .build(k, layer);

    let hover_off = Combobox::new("cb-hover-off", "Fruit", &page.hover_off, |s: &mut crate::State| &mut state(s).hover_off)
        .placeholder("Search fruits…")
        .options(FRUITS)
        .auto_highlight(true)
        .highlight_item_on_hover(false)
        .build(k, layer);

    let highlight_cb = col().w_fit().gap(12.0).child(el().w(320.0).child(
        Combobox::new("cb-highlight-cb", "Fruit", &page.highlight_cb, |s: &mut crate::State| &mut state(s).highlight_cb)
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

    let read_only = Combobox::new("cb-read-only", "Fruit", &page.read_only, |s: &mut crate::State| &mut state(s).read_only)
        .placeholder("Search fruits")
        .options(FRUITS[..10].iter().copied())
        .current(Some("Apple"))
        .read_only(true)
        .build(k, layer);

    let anchor_box = row().key("cb-anchor-box").child(Text::new("Anchor").size(Size::Sm).secondary().build(k));
    let anchored = Combobox::new("cb-anchored", "Fruit", &page.anchored, |s: &mut crate::State| &mut state(s).anchored)
        .placeholder("Search fruits")
        .options(FRUITS[..10].iter().copied())
        .side(Side::Top)
        .align(Align::End)
        .side_offset(8.0)
        .align_offset(20.0)
        .anchor("cb-anchor-box")
        .build(k, layer);
    let anchored_demo = col().items_start().gap(16.0).child(anchor_box).child(anchored);

    let behind = Button::new(format!("Behind: {}", page.behind))
        .on_press(|s: &mut crate::State| state(s).behind += 1)
        .build(k);
    let modal_off = Combobox::new("cb-modal-off", "Non-Modal", &page.modal_off, |s: &mut crate::State| &mut state(s).modal_off)
        .placeholder("Search fruits")
        .options(FRUITS[..10].iter().copied())
        .modal(false)
        .build(k, layer);
    let behind_demo = row().items_start().gap(24.0).child(modal_off).child(behind);

    let modal_on = Combobox::new("cb-modal", "Fruit", &page.modal_on, |s: &mut crate::State| &mut state(s).modal_on)
        .placeholder("Search fruits")
        .options(FRUITS[..10].iter().copied())
        .modal(true)
        .build(k, layer);

    let complete = Combobox::new("cb-complete", "Fruit", &page.complete, |s: &mut crate::State| &mut state(s).complete)
        .placeholder("Search fruits")
        .options(FRUITS[..10].iter().copied())
        .on_open_change_complete(|s: &mut crate::State, open: bool| {
            if open { state(s).opened += 1 } else { state(s).closed += 1 }
        })
        .build(k, layer);
    let complete_demo = col().items_start().gap(8.0).child(complete).child(
        Text::new(format!("Opened: {} Closed: {}", page.opened, page.closed)).size(Size::Sm).secondary().build(k),
    );

    let focus_demo = {
        let start = Button::new("Start").key("cb-focus-start").build(k);
        let end = Button::new("End").key("cb-focus-end").build(k);
        let combobox = Combobox::new("cb-focus", "Fruits", &page.focus, |s: &mut crate::State| &mut state(s).focus)
            .trigger_value()
            .width(200.0)
            .search("Search fruits")
            .options(FRUITS[..10].iter().copied())
            .initial_focus("cb-focus-start")
            .final_focus("cb-focus-end")
            .build(k, layer);
        col().items_start().gap(8.0).child(row().gap(8.0).child(start).child(end)).child(combobox)
    };

    let read_only_many = Combobox::new("cb-read-only-many", "Fruits", &page.read_only_many, |s: &mut crate::State| {
        &mut state(s).read_only_many
    })
    .placeholder("Search fruits")
    .options(FRUITS[..10].iter().copied())
    .multiple(true)
    .selected(["Apple", "Banana"])
    .read_only(true)
    .build(k, layer);

    let app_list = Combobox::new("cb-app", "Fruit", &page.app, |s: &mut crate::State| &mut state(s).app)
        .placeholder("Search fruits")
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

    // Options carry an id and a label. The label is the text in the field, the chips and the filter.
    const COUNTRIES: [(&str, &str); 4] = [("us", "United States"), ("ca", "Canada"), ("de", "Germany"), ("jp", "Japan")];
    let ids = COUNTRIES.iter().fold(
        Combobox::new("cb-ids", "Country", &page.ids, |s: &mut crate::State| &mut state(s).ids)
            .placeholder("Search countries")
            .width(240.0)
            .current(page.ids_value.as_deref())
            .on_change(|s: &mut crate::State, id| state(s).ids_value = id.map(str::to_owned)),
        |c, (id, label)| c.option(*id, *label),
    );
    let ids = ids.build(k, layer);
    let ids_many = COUNTRIES.iter().fold(
        Combobox::new("cb-ids-many", "Countries", &page.ids_many, |s: &mut crate::State| &mut state(s).ids_many)
            .multiple(true)
            .width(320.0)
            .placeholder("Search countries")
            .selected(page.ids_selected.clone())
            .on_change_many(|s: &mut crate::State, ids| state(s).ids_selected = ids.to_vec()),
        |c, (id, label)| c.option(*id, *label),
    );
    let ids_many = ids_many.build(k, layer);
    let item_demo = col()
        .items_start()
        .gap(8.0)
        .child(ids)
        .child(Text::new(format!("App gets: {}", page.ids_value.as_deref().unwrap_or("none"))).size(Size::Sm).secondary().build(k))
        .child(ids_many)
        .child(Text::new(format!("App gets: {}", page.ids_selected.join(", "))).size(Size::Sm).secondary().build(k));

    vec![
        ("Combobox", hero),
        ("Sizes", sizes),
        ("Sizes Searchable Inside", sizes_inside),
        ("Searchable Item (Inside)", searchable),
        ("Searchable Select with Placeholder", select),
        ("Object Item Collections", create),
        ("Custom Trigger", custom),
        ("Grouped", grouped),
        ("Multiple", multiple),
        ("With Field", field),
        ("Disabled", disabled),
        ("Disabled Items", disabled_items),
        ("Error State", error),
        ("Own Row Content and Disabled", rows),
        ("Empty State with Own Content", empty_content),
        ("Own Placeholder Content", own_placeholder),
        ("Own Value Content", own_value),
        ("Own Custom Trigger Content", custom_trigger),
        ("Own Chip Content", own_chips),
        ("Own Match Function", own_filter),
        ("Ready-Filtered List", ready),
        ("Limit and No Loop", limit_loop),
        ("Closed on Input Click", closed_click),
        ("Auto Highlight While Typing", auto_hl),
        ("No Hover Highlight", hover_off),
        ("Highlight Callback", highlight_cb),
        ("Read-Only", read_only),
        ("Offset and Anchor", anchored_demo),
        ("Modal", modal_on),
        ("Behind and Non-Modal", behind_demo),
        ("Open Change Complete", complete_demo),
        ("Read-Only Multiple", read_only_many),
        ("Initial and Final Focus", focus_demo),
        ("App Driven", app_demo),
        ("Item Text", item_demo),
    ]
}
