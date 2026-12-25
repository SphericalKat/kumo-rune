use kumo_rune::{PageSelector, PageState, Pagination, PaginationLabels, Size, Text, Theme};
use rune::{El, row};

use super::Demos;

pub struct State {
    basic: PageState,
    full: PageState,
    simple: PageState,
    unknown: PageState,
    mid: PageState,
    empty: PageState,
    large: PageState,
    custom_text: PageState,
    page_size: PageState,
    per_page: usize,
    custom_options: PageState,
    custom_per_page: usize,
    compound_info: PageState,
    right: PageState,
    right_per_page: usize,
    i18n: PageState,
    dropdown: PageState,
    dropdown_per_page: usize,
}

impl Default for State {
    fn default() -> State {
        State {
            basic: PageState::new(1),
            full: PageState::new(1),
            simple: PageState::new(1),
            unknown: PageState::new(1),
            mid: PageState::new(5),
            empty: PageState::new(1),
            large: PageState::new(1),
            custom_text: PageState::new(1),
            page_size: PageState::new(1),
            per_page: 25,
            custom_options: PageState::new(1),
            custom_per_page: 10,
            compound_info: PageState::new(1),
            right: PageState::new(1),
            right_per_page: 25,
            i18n: PageState::new(1),
            dropdown: PageState::new(1),
            dropdown_per_page: 25,
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.pagination
}

const SIZES: [usize; 4] = [25, 50, 100, 250];
const CUSTOM_SIZES: [usize; 3] = [10, 20, 50];

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.pagination;
    let basic = Pagination::new("pagination-basic", &page.basic, 10, |s: &mut crate::State| &mut state(s).basic)
        .total(100, 10)
        .build(k);
    let full = Pagination::new("pagination-full", &page.full, 10, |s: &mut crate::State| &mut state(s).full)
        .total(100, 10)
        .build(k);
    let simple = Pagination::new("pagination-simple", &page.simple, 10, |s: &mut crate::State| &mut state(s).simple)
        .total(100, 10)
        .simple()
        .build(k);
    let unknown_page = page.unknown.page();
    let unknown = Pagination::new("pagination-unknown", &page.unknown, 1, |s: &mut crate::State| &mut state(s).unknown)
        .has_next_page(unknown_page < 3)
        .info(format!("Page {unknown_page}"))
        .build(k);
    let mid = Pagination::new("pagination-mid", &page.mid, 10, |s: &mut crate::State| &mut state(s).mid)
        .total(100, 10)
        .build(k);
    let empty = Pagination::new("pagination-empty", &page.empty, 1, |s: &mut crate::State| &mut state(s).empty)
        .total(0, 10)
        .build(k);
    let large = Pagination::new("pagination-large", &page.large, 50, |s: &mut crate::State| &mut state(s).large)
        .total(1250, 25)
        .build(k);
    let custom_page = page.custom_text.page();
    let custom_text =
        Pagination::new("pagination-custom-text", &page.custom_text, 4, |s: &mut crate::State| &mut state(s).custom_text)
            .total(100, 25)
            .info(format!("Page {custom_page} - showing 25 per page"))
            .build(k);
    let page_size = Pagination::new("pagination-page-size", &page.page_size, 20, |s: &mut crate::State| {
        &mut state(s).page_size
    })
    .total(500, page.per_page)
    .info_auto()
    .separator()
    .page_size(page.per_page, SIZES, |s: &mut crate::State, size| {
        let state = state(s);
        state.per_page = size;
        state.page_size.set_page(1);
    })
    .controls()
    .build_with(k, layer);
    let custom_options =
        Pagination::new("pagination-custom-options", &page.custom_options, 20, |s: &mut crate::State| {
            &mut state(s).custom_options
        })
        .total(200, page.custom_per_page)
        .info_auto()
        .separator()
        .page_size(page.custom_per_page, CUSTOM_SIZES, |s: &mut crate::State, size| {
            let state = state(s);
            state.custom_per_page = size;
            state.custom_options.set_page(1);
        })
        .controls()
        .build_with(k, layer);
    let compound_page = page.compound_info.page();
    let compound_info =
        Pagination::new("pagination-compound-info", &page.compound_info, 4, |s: &mut crate::State| {
            &mut state(s).compound_info
        })
        .total(100, 25)
        .info(format!("Page {compound_page} of {}", 100usize.div_ceil(25)))
        .controls()
        .build_with(k, layer);
    let right = Pagination::new("pagination-right", &page.right, 20, |s: &mut crate::State| &mut state(s).right)
        .total(500, page.right_per_page)
        .info_auto()
        .row(|parts| {
            parts.controls().separator().page_size(page.right_per_page, SIZES, |s: &mut crate::State, size| {
                let state = state(s);
                state.right_per_page = size;
                state.right.set_page(1);
            })
        })
        .build_with(k, layer);
    let i18n_page = page.i18n.page();
    let lower = i18n_page * 10 - 10 + 1;
    let upper = (i18n_page * 10).min(100);
    let i18n_info = row()
        .items_center()
        .child(Text::new("Affichage de ").size(Size::Sm).secondary().build(k))
        .child(Text::new(format!("{lower}-{upper}")).size(Size::Sm).secondary().tabular().build(k))
        .child(Text::new(" sur ").size(Size::Sm).secondary().build(k))
        .child(Text::new("100").size(Size::Sm).secondary().tabular().build(k));
    let i18n = Pagination::new("pagination-i18n", &page.i18n, 10, |s: &mut crate::State| &mut state(s).i18n)
        .total(100, 10)
        .labels(PaginationLabels {
            first_page: "Première page".into(),
            previous_page: "Page précédente".into(),
            next_page: "Page suivante".into(),
            last_page: "Dernière page".into(),
            page_number: "Numéro de page".into(),
            page_size: "Taille de page".into(),
            ..PaginationLabels::default()
        })
        .info_el(i18n_info)
        .controls()
        .build_with(k, layer);
    let dropdown = Pagination::new("pagination-dropdown", &page.dropdown, 20, |s: &mut crate::State| {
        &mut state(s).dropdown
    })
    .total(500, page.dropdown_per_page)
    .info_auto()
    .separator()
    .page_size(page.dropdown_per_page, SIZES, |s: &mut crate::State, size| {
        let state = state(s);
        state.dropdown_per_page = size;
        state.dropdown.set_page(1);
    })
    .controls()
    .page_selector(PageSelector::Dropdown)
    .build_with(k, layer);
    vec![
        ("Basic", basic),
        ("Full Controls", full),
        ("Simple Controls", simple),
        ("Unknown Totals", unknown),
        ("Mid-Page State", mid),
        ("Empty Results", empty),
        ("Large Dataset", large),
        ("Custom Text", custom_text),
        ("Page Size Selector", page_size),
        ("Custom Page Size Options", custom_options),
        ("Custom Info Text", compound_info),
        ("Page Size Right", right),
        ("Internationalization", i18n),
        ("Dropdown Page Selector", dropdown),
    ]
}
