use kumo_rune::{PageState, Pagination, Theme};
use rune::{Cx, El, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

const PAGES: usize = 5;

pub struct State {
    page: PageState,
    told: usize,
}

fn init() -> State {
    State { page: PageState::new(1), told: 1 }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let pager = Pagination::new("pages", &s.page, 12, |s: &mut State| &mut s.page)
        .total(45, 10)
        .on_change(|s: &mut State, page| s.told = page)
        .build(k);
    let page = col().w_full().h_full().padding(40.0).gap(20.0).items_start().child(pager);
    kumo_rune::root(page, Vec::new())
}

/// The page the info line showed before the last action, from its range text: 45 rows, 10 a page.
fn page_before(app: &App<State>) -> Option<usize> {
    app.before_elements().iter().find_map(|e| {
        let (low, _) = e.text.as_deref()?.split_once('-')?;
        low.trim().parse::<usize>().ok().map(|low| (low - 1) / 10 + 1)
    })
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let page = s.page.page();
    let before = page_before(app).unwrap_or(page);
    rule("page-in-range", (1..=PAGES).contains(&page), || format!("page {page} of {PAGES}"))?;
    rule("page-change-is-reported", s.told == page, || format!("shows {page}, told {}", s.told))?;
    let text = app.at("Page number").and_then(|e| e.text).unwrap_or_default();
    rule("page-field-shows-page", app.is_focused("Page number") || text == page.to_string(), || {
        format!("field shows {text:?} on page {page}")
    })?;
    if app.hit
        && matches!(act, Act::Click(_) | Act::SlowClick(_))
        && let Some(spot) = act.clicked()
    {
        let typed = app.had_element("Page number").filter(|e| e.focused).and_then(|e| e.text);
        let start = typed.map_or(before, |t| t.trim().parse::<usize>().ok().map_or(before, |n| n.clamp(1, PAGES)));
        let want = match spot {
            "First page" => Some(1),
            "Previous page" => Some(start.saturating_sub(1).max(1)),
            "Next page" => Some((start + 1).min(PAGES)),
            "Last page" => Some(PAGES),
            _ => None,
        };
        if let Some(want) = want {
            rule("page-button-goes-there", page == want, || {
                format!("clicked {spot} on page {before} (start {start}), page is {page}, want {want}")
            })?;
            rule("page-button-reports-the-change", s.told == want, || {
                format!("clicked {spot} on page {before} (start {start}), told {}", s.told)
            })?;
        }
    }
    if matches!(act, Act::Key(k) if k == "Enter") && app.had_focus("Page number") {
        let draft = app.had_element("Page number").and_then(|e| e.text).unwrap_or_default();
        let want = draft.trim().parse::<usize>().map_or(before, |n| n.clamp(1, PAGES));
        rule("enter-goes-to-the-typed-page", page == want, || {
            format!("typed {draft:?} on page {before}, page is {page}, want {want}")
        })?;
        let after = app.at("Page number").and_then(|e| e.text).unwrap_or_default();
        rule("enter-rewrites-the-field", after == page.to_string(), || {
            format!("field shows {after:?}, page is {page}")
        })?;
    }
    if matches!(act, Act::Key(k) if k == "Tab" || k == "BackTab")
        && app.had_focus("Page number")
        && !app.is_focused("Page number")
    {
        let draft = app.had_element("Page number").and_then(|e| e.text).unwrap_or_default();
        let want = draft.trim().parse::<usize>().map_or(before, |n| n.clamp(1, PAGES));
        rule("leaving-the-field-commits-the-page", page == want, || {
            format!("draft {draft:?} on page {before}, page is {page}, want {want}")
        })?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "pagination",
        steps: 12,
        init,
        view,
        poll: None,
        note: |_| {},
        drags: &[],
        spots: &["Page number", "Next page", "Previous page", "First page", "Last page"],
        keys: &["Tab", "BackTab", "Enter", "Backspace"],
        texts: &["0", "3", "9", "x"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
