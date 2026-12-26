use kumo_rune::{Button, CommandPalette, CommandPaletteDialog, ResultItem, SuggestState, Theme, icons, say, type_};
use rune::{El, TextStyle, Tx, col, el, row};

use super::Demos;

// code: Basic | With Grouped Items
#[derive(Default)]
pub struct Basic {
    pub palette: SuggestState,
    selected: Option<String>,
}
// end

#[derive(Default)]
pub struct State {
    // code: Basic
    hero: Basic,
    // end
    // code: With Grouped Items
    basic: Basic,
    // end
    // code: Simple Flat List
    simple: SuggestState,
    // end
    // code: Loading State
    loading_palette: SuggestState,
    loading: bool,
    loading_until: Option<f64>,
    // end
    // code: Disabling Browser Autocomplete
    no_autocomplete: SuggestState,
    // end
    // code: ResultItem with Breadcrumbs
    result_item: SuggestState,
    // end
    // code: Custom Heading and Item Content
    custom_parts: SuggestState,
    // end
    // code: Custom List Content
    custom_list: SuggestState,
    // end
    // code: Transition Completion
    complete_open: bool,
    complete_text: String,
    // end
}

impl State {
    // code: Loading State
    /// Turns the loading demo's spinner off when its timer runs out.
    pub fn poll(&mut self, clock: f64) -> bool {
        if self.loading && self.loading_until.is_some_and(|until| clock >= until) {
            self.loading = false;
            self.loading_until = None;
            true
        } else {
            false
        }
    }
    // end
}

type SampleItem = (&'static str, &'static rune::Icon);

fn sample_groups(query: &str) -> Vec<(&'static str, Vec<SampleItem>)> {
    let groups: [(&'static str, [SampleItem; 3]); 2] = [
        (
            "Commands",
            [
                ("Create New Project", &icons::FOLDER),
                ("Open Settings", &icons::GEAR),
                ("Search Files", &icons::MAGNIFYING_GLASS),
            ],
        ),
        (
            "Pages",
            [("Home", &icons::HOUSE), ("Dashboard", &icons::CHART_LINE), ("Users", &icons::USERS)],
        ),
    ];
    let lower = query.to_lowercase();
    groups
        .into_iter()
        .map(|(label, items)| {
            let items: Vec<SampleItem> = items
                .into_iter()
                .filter(|(title, _)| lower.is_empty() || title.to_lowercase().contains(&lower))
                .collect();
            (label, items)
        })
        .filter(|(_, items)| !items.is_empty())
        .collect()
}

// code: Basic | With Grouped Items
fn pick(page: &mut Basic, title: &str) {
    page.selected = Some(title.to_owned());
    page.palette.close();
    page.palette.edit.clear();
}
// end

// code: Basic | With Grouped Items | ResultItem with Breadcrumbs
fn hint(k: &Theme, keys: &str, label: &str) -> El {
    let style = TextStyle { size: 10.0, ..type_::XS.lh(40.0 / 3.0) }.mono();
    let cap = row()
        .px(6.0)
        .py(2.0)
        .radius(4.0)
        .fill(k.base)
        .border(1.0, k.hairline)
        .border_layout()
        .child(say(keys, style, k.text_subtle));
    row().items_center().gap(8.0).child(cap).child(say(label, type_::XS, k.text_subtle))
}

fn footer(k: &Theme, left: (&str, &str), right: (&str, &str)) -> El {
    row()
        .w_full()
        .items_center()
        .justify_between()
        .child(hint(k, left.0, left.1))
        .child(hint(k, right.0, right.1))
}
// end

/// The first demo of the page. The home page shows it too.
// code: Basic | With Grouped Items
pub fn basic_demo(
    key: &str,
    page: &Basic,
    field: fn(&mut crate::State) -> &mut Basic,
    palette: fn(&mut crate::State) -> &mut SuggestState,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let groups = sample_groups(&page.palette.edit.text);
    let titles: Vec<String> =
        groups.iter().flat_map(|(_, items)| items.iter().map(|(title, _)| (*title).to_owned())).collect();
    let new_tab = {
        let titles = titles.clone();
        move |s: &mut crate::State, index: usize| {
            if let Some(title) = titles.get(index) {
                pick(field(s), title);
            }
        }
    };
    let mut palette = CommandPalette::new(key, &page.palette, palette)
        .placeholder("Type a command or search...")
        .empty("No commands found")
        .footer(footer(k, ("↑↓", "Navigate"), ("↵", "Select")))
        .on_new_tab(new_tab);
    for (label, items) in &groups {
        palette = palette.group(*label);
        for (title, icon) in items {
            let title = (*title).to_owned();
            palette = palette.item(Some((*icon).into()), title.clone(), move |s: &mut crate::State| {
                pick(field(s), &title);
            });
        }
    }
    palette.build(k, layer);
    let open = Button::new("Open Command Palette")
        .on_press(move |s: &mut crate::State| field(s).palette.show())
        .build(k);
    let mut root = col().items_start().gap(16.0).child(open);
    if let Some(selected) = &page.selected {
        root = root.child(
            row()
                .items_center()
                .gap(3.59)
                .child(say("Last selected:", type_::SM, k.text_subtle))
                .child(say(selected.clone(), type_::SM, k.text_default)),
        );
    }
    root
}
// end

// code: Simple Flat List
fn simple_demo(page: &SuggestState, k: &Theme, layer: &mut Vec<El>) -> El {
    let mut palette = CommandPalette::new("palette-simple", page, |s: &mut crate::State| {
        &mut s.pages.command_palette.simple
    })
    .placeholder("Search actions...")
    .empty("No actions found")
    .on_new_tab(|s: &mut crate::State, _: usize| s.pages.command_palette.simple.close());
    for action in ["Copy", "Paste", "Cut", "Delete", "Select All"] {
        palette = palette.item(None, action, |s: &mut crate::State| s.pages.command_palette.simple.close());
    }
    palette.build(k, layer);
    el().child(
        Button::new("Open Simple Palette")
            .on_press(|s: &mut crate::State| s.pages.command_palette.simple.show())
            .build(k),
    )
}
// end

// code: Loading State
fn loading_demo(page: &State, k: &Theme, layer: &mut Vec<El>) -> El {
    let groups = sample_groups(&page.loading_palette.edit.text);
    let mut palette = CommandPalette::new("palette-loading", &page.loading_palette, |s: &mut crate::State| {
        &mut s.pages.command_palette.loading_palette
    })
    .placeholder("Search...")
    .empty("No results found")
    .loading(page.loading);
    for (label, items) in &groups {
        palette = palette.group(*label);
        for (title, icon) in items {
            palette = palette.item(Some((*icon).into()), *title, |s: &mut crate::State| {
                s.pages.command_palette.loading_palette.close();
            });
        }
    }
    palette.build(k, layer);
    el().child(
        Button::new("Open with Loading")
            .on_press(|s: &mut crate::State, tx: &mut Tx| {
                let page = &mut s.pages.command_palette;
                page.loading_palette.show();
                page.loading = true;
                let until = tx.clock() + 1.5;
                page.loading_until = Some(until);
                tx.wake_at(until);
            })
            .build(k),
    )
}
// end

// code: Disabling Browser Autocomplete
fn no_autocomplete_demo(page: &SuggestState, k: &Theme, layer: &mut Vec<El>) -> El {
    let groups = sample_groups(&page.edit.text);
    let mut palette = CommandPalette::new("palette-no-autocomplete", page, |s: &mut crate::State| {
        &mut s.pages.command_palette.no_autocomplete
    })
    .placeholder("Search commands...")
    .empty("No commands found")
    .on_new_tab(|s: &mut crate::State, _: usize| {
        let state = &mut s.pages.command_palette.no_autocomplete;
        state.close();
        state.edit.clear();
    });
    for (label, items) in &groups {
        palette = palette.group(*label);
        for (title, icon) in items {
            palette = palette.item(Some((*icon).into()), *title, |s: &mut crate::State| {
                let state = &mut s.pages.command_palette.no_autocomplete;
                state.close();
                state.edit.clear();
            });
        }
    }
    palette.build(k, layer);
    col().items_start().gap(16.0).child(
        Button::new("Open Palette (No Autocomplete)")
            .on_press(|s: &mut crate::State| s.pages.command_palette.no_autocomplete.show())
            .build(k),
    )
}
// end

// code: ResultItem with Breadcrumbs
fn result_item_demo(page: &SuggestState, k: &Theme, layer: &mut Vec<El>) -> El {
    let items = [("Button", "Components"), ("Dialog", "Components"), ("Page Header", "Blocks")];
    let mut palette = CommandPalette::new("palette-result", page, |s: &mut crate::State| {
        &mut s.pages.command_palette.result_item
    })
    .placeholder("Search documentation...")
    .empty("No pages found")
    .footer(footer(k, ("↑↓", "Navigate"), ("⌘↵", "Open in new tab")));
    for (title, crumb) in items {
        palette = palette.result_item(
            ResultItem::new(title)
                .icon(&icons::FILE)
                .breadcrumb(crumb)
                .on_press(|s: &mut crate::State| s.pages.command_palette.result_item.close()),
        );
    }
    palette.build(k, layer);
    el().child(
        Button::new("Open with ResultItem")
            .on_press(|s: &mut crate::State| s.pages.command_palette.result_item.show())
            .build(k),
    )
}
// end

// code: Custom Heading and Item Content
fn custom_parts_demo(page: &SuggestState, k: &Theme, layer: &mut Vec<El>) -> El {
    let items = [
        ("Create New Project", "Start from a blank project"),
        ("Open Settings", "Theme, keys and more"),
        ("Search Files", "Find a file by name"),
    ];
    let heading = row()
        .w_full()
        .items_center()
        .justify_between()
        .px(8.0)
        .pt(4.0)
        .child(say("Commands", type_::XS, k.text_subtle))
        .child(say("3 actions", type_::XS, k.text_subtle));
    let mut palette = CommandPalette::new("palette-custom-parts", page, |s: &mut crate::State| {
        &mut s.pages.command_palette.custom_parts
    })
    .placeholder("Search commands...")
    .empty("No commands found")
    .group_content("Commands", heading);
    for (title, description) in items {
        let body = col()
            .gap(0.0)
            .child(say(title, type_::SM, k.text_default))
            .child(say(description, type_::XS, k.text_subtle));
        palette = palette.item_content(title, body, |s: &mut crate::State| {
            s.pages.command_palette.custom_parts.close();
        });
    }
    palette.build(k, layer);
    el().child(
        Button::new("Open with Custom Parts")
            .on_press(|s: &mut crate::State| s.pages.command_palette.custom_parts.show())
            .build(k),
    )
}
// end

// code: Custom List Content
fn custom_list_demo(page: &SuggestState, k: &Theme, layer: &mut Vec<El>) -> El {
    let content = col()
        .w_full()
        .gap(8.0)
        .padding(16.0)
        .child(say("Your own list", type_::SM, k.text_default))
        .child(say("A fixed panel of shortcuts under the same search field.", type_::XS, k.text_subtle));
    CommandPalette::new("palette-custom-list", page, |s: &mut crate::State| {
        &mut s.pages.command_palette.custom_list
    })
    .placeholder("Type to search...")
    .list_content(content)
    .build(k, layer);
    el().child(
        Button::new("Open with Custom List")
            .on_press(|s: &mut crate::State| s.pages.command_palette.custom_list.show())
            .build(k),
    )
}
// end

// code: Transition Completion
fn complete_demo(page: &State, k: &Theme, layer: &mut Vec<El>) -> El {
    let card = col()
        .w_full()
        .padding(16.0)
        .gap(8.0)
        .child(say("Open dialog", type_::SM, k.text_default))
        .child(say("This view lives in CommandPaletteDialog.", type_::XS, k.text_subtle));
    CommandPaletteDialog::new("palette-complete", page.complete_open)
        .content(card)
        .on_close(|s: &mut crate::State| s.pages.command_palette.complete_open = false)
        .on_open_change_complete(|s: &mut crate::State, open| {
            let word = if open { "opened" } else { "closed" };
            let st = &mut s.pages.command_palette;
            let old = st.complete_text.clone();
            st.complete_text = if old.is_empty() { word.into() } else { format!("{old}, {word}") };
        })
        .build(k, layer);
    el().child(
        col().items_start().gap(8.0)
            .child(Button::new("Open dialog").on_press(|s: &mut crate::State| s.pages.command_palette.complete_open = true).build(k))
            .child(say(
                if page.complete_text.is_empty() { "No completion yet.".into() } else { page.complete_text.clone() },
                type_::MD,
                k.text_subtle,
            )),
    )
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.command_palette;
    vec![
        (
            "Basic",
            basic_demo(
                "palette-hero",
                &page.hero,
                |s| &mut s.pages.command_palette.hero,
                |s| &mut s.pages.command_palette.hero.palette,
                k,
                layer,
            ),
        ),
        (
            "With Grouped Items",
            basic_demo(
                "palette-basic",
                &page.basic,
                |s| &mut s.pages.command_palette.basic,
                |s| &mut s.pages.command_palette.basic.palette,
                k,
                layer,
            ),
        ),
        ("Simple Flat List", simple_demo(&page.simple, k, layer)),
        ("Loading State", loading_demo(page, k, layer)),
        ("Disabling Browser Autocomplete", no_autocomplete_demo(&page.no_autocomplete, k, layer)),
        ("ResultItem with Breadcrumbs", result_item_demo(&page.result_item, k, layer)),
        ("Custom Heading and Item Content", custom_parts_demo(&page.custom_parts, k, layer)),
        ("Custom List Content", custom_list_demo(&page.custom_list, k, layer)),
        ("Transition Completion", complete_demo(page, k, layer)),
    ]
}
