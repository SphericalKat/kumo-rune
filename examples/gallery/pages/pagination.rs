use kumo_rune::{PageSelector, PageState, Pagination, PaginationLabels, Size, Text, Theme};
use rune::{El, row};

use super::Demos;

pub struct State {
    // code: Basic
    basic: PageState,
    // end
    // code: Full Controls
    full: PageState,
    // end
    // code: Simple Controls
    simple: PageState,
    // end
    // code: Unknown Totals
    unknown: PageState,
    // end
    // code: Mid-Page State
    mid: PageState,
    // end
    // code: Empty Results
    empty: PageState,
    // end
    // code: Large Dataset
    large: PageState,
    // end
    // code: Custom Text
    custom_text: PageState,
    // end
    // code: Page Size Selector
    page_size: PageState,
    per_page: usize,
    // end
    // code: Custom Page Size Options
    custom_options: PageState,
    custom_per_page: usize,
    // end
    // code: Custom Info Text
    compound_info: PageState,
    // end
    // code: Page Size Right
    right: PageState,
    right_per_page: usize,
    // end
    // code: Internationalization
    i18n: PageState,
    // end
    // code: Dropdown Page Selector
    dropdown: PageState,
    dropdown_per_page: usize,
    // end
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

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = Pagination::new("pagination-basic", &s.pages.pagination.basic, 10, |s: &mut crate::State| {
        &mut s.pages.pagination.basic
    })
    .total(100, 10)
    .build(k);
    // end

    // code: Full Controls
    let full = Pagination::new("pagination-full", &s.pages.pagination.full, 10, |s: &mut crate::State| {
        &mut s.pages.pagination.full
    })
    .total(100, 10)
    .build(k);
    // end

    // code: Simple Controls
    let simple = Pagination::new("pagination-simple", &s.pages.pagination.simple, 10, |s: &mut crate::State| {
        &mut s.pages.pagination.simple
    })
    .total(100, 10)
    .simple()
    .build(k);
    // end

    // code: Unknown Totals
    let unknown_page = s.pages.pagination.unknown.page();
    let unknown = Pagination::new("pagination-unknown", &s.pages.pagination.unknown, 1, |s: &mut crate::State| {
        &mut s.pages.pagination.unknown
    })
    .has_next_page(unknown_page < 3)
    .info(format!("Page {unknown_page}"))
    .build(k);
    // end

    // code: Mid-Page State
    let mid = Pagination::new("pagination-mid", &s.pages.pagination.mid, 10, |s: &mut crate::State| {
        &mut s.pages.pagination.mid
    })
    .total(100, 10)
    .build(k);
    // end

    // code: Empty Results
    let empty = Pagination::new("pagination-empty", &s.pages.pagination.empty, 1, |s: &mut crate::State| {
        &mut s.pages.pagination.empty
    })
    .total(0, 10)
    .build(k);
    // end

    // code: Large Dataset
    let large = Pagination::new("pagination-large", &s.pages.pagination.large, 50, |s: &mut crate::State| {
        &mut s.pages.pagination.large
    })
    .total(1250, 25)
    .build(k);
    // end

    // code: Custom Text
    let custom_page = s.pages.pagination.custom_text.page();
    let custom_text =
        Pagination::new("pagination-custom-text", &s.pages.pagination.custom_text, 4, |s: &mut crate::State| {
            &mut s.pages.pagination.custom_text
        })
        .total(100, 25)
        .info(format!("Page {custom_page} - showing 25 per page"))
        .build(k);
    // end

    // code: Page Size Selector
    let page_size =
        Pagination::new("pagination-page-size", &s.pages.pagination.page_size, 20, |s: &mut crate::State| {
            &mut s.pages.pagination.page_size
        })
        .total(500, s.pages.pagination.per_page)
        .info_auto()
        .separator()
        .page_size(s.pages.pagination.per_page, |s: &mut crate::State, size| {
            s.pages.pagination.per_page = size;
            s.pages.pagination.page_size.set_page(1);
        })
        .controls()
        .build_with(k, layer);
    // end

    // code: Custom Page Size Options
    let custom_options =
        Pagination::new("pagination-custom-options", &s.pages.pagination.custom_options, 20, |s: &mut crate::State| {
            &mut s.pages.pagination.custom_options
        })
        .total(200, s.pages.pagination.custom_per_page)
        .info_auto()
        .separator()
        .page_size_options(s.pages.pagination.custom_per_page, [10, 20, 50], |s: &mut crate::State, size| {
            s.pages.pagination.custom_per_page = size;
            s.pages.pagination.custom_options.set_page(1);
        })
        .controls()
        .build_with(k, layer);
    // end

    // code: Custom Info Text
    let compound_page = s.pages.pagination.compound_info.page();
    let compound_info =
        Pagination::new("pagination-compound-info", &s.pages.pagination.compound_info, 4, |s: &mut crate::State| {
            &mut s.pages.pagination.compound_info
        })
        .total(100, 25)
        .info(format!("Page {compound_page} of {}", 100usize.div_ceil(25)))
        .controls()
        .build_with(k, layer);
    // end

    // code: Page Size Right
    let right = Pagination::new("pagination-right", &s.pages.pagination.right, 20, |s: &mut crate::State| {
        &mut s.pages.pagination.right
    })
    .total(500, s.pages.pagination.right_per_page)
    .info_auto()
    .row(|parts| {
        parts.controls().separator().page_size(s.pages.pagination.right_per_page, |s: &mut crate::State, size| {
            s.pages.pagination.right_per_page = size;
            s.pages.pagination.right.set_page(1);
        })
    })
    .build_with(k, layer);
    // end

    // code: Internationalization
    let i18n_page = s.pages.pagination.i18n.page();
    let lower = i18n_page * 10 - 10 + 1;
    let upper = (i18n_page * 10).min(100);
    let i18n_info = row()
        .items_center()
        .child(Text::new("Affichage de ").size(Size::Sm).secondary().build(k))
        .child(Text::new(format!("{lower}-{upper}")).size(Size::Sm).secondary().tabular().build(k))
        .child(Text::new(" sur ").size(Size::Sm).secondary().build(k))
        .child(Text::new("100").size(Size::Sm).secondary().tabular().build(k));
    let i18n = Pagination::new("pagination-i18n", &s.pages.pagination.i18n, 10, |s: &mut crate::State| {
        &mut s.pages.pagination.i18n
    })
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
    // end

    // code: Dropdown Page Selector
    let dropdown = Pagination::new("pagination-dropdown", &s.pages.pagination.dropdown, 20, |s: &mut crate::State| {
        &mut s.pages.pagination.dropdown
    })
    .total(500, s.pages.pagination.dropdown_per_page)
    .info_auto()
    .separator()
    .page_size(s.pages.pagination.dropdown_per_page, |s: &mut crate::State, size| {
        s.pages.pagination.dropdown_per_page = size;
        s.pages.pagination.dropdown.set_page(1);
    })
    .controls()
    .page_selector(PageSelector::Dropdown)
    .build_with(k, layer);
    // end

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
