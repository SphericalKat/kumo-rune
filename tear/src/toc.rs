//! TableOfContents: entries with and without an address, the focus they take, and which entry a click marks.

use std::cell::Cell;

use kumo_rune::{Button, TableOfContents, Text, Theme, Ui};
use rune::{Cx, El, Tx, col, el, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

const SPY: [&str; 4] = ["Overview", "Installation", "Usage", "API"];
const PLAIN: [&str; 3] = ["Overview plain", "Installation plain", "Usage plain"];
const SECTION: f32 = 150.0;

pub struct State {
    ui: Ui,
    active: usize,
    clicked: Option<usize>,
    before_active: Cell<usize>,
    before_clicked: Cell<Option<usize>>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        active: 0,
        clicked: None,
        before_active: Cell::new(0),
        before_clicked: Cell::new(None),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    s.before_active.set(s.active);
    s.before_clicked.set(s.clicked);
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let plain = PLAIN
        .iter()
        .fold(TableOfContents::new("On this page"), |toc, label| toc.plain_item(*label, false))
        .build(&k);
    let links = SPY.iter().enumerate().fold(TableOfContents::new("Sections"), |toc, (i, title)| {
        toc.item(*title, s.active == i, move |s: &mut State, _tx: &mut Tx| {
            s.active = i;
            s.clicked = Some(i);
        })
    });
    let sections: Vec<El> = SPY
        .iter()
        .map(|title| {
            let copy = format!("Section copy for {title}. ").repeat(8);
            col()
                .w_full()
                .h(SECTION)
                .child(Text::new(*title).build(&k))
                .child(Text::new(copy).build(&k))
        })
        .collect();
    let scroller = col()
        .key("toc-scroll")
        .w_full()
        .grow(1.0)
        .h(256.0)
        .radius(8.0)
        .border(1.0, k.hairline)
        .padding(17.0)
        .children(sections)
        .child(el().h(160.0));
    let left = col()
        .w(150.0)
        .gap(12.0)
        .child(el().key("plain-toc").w(140.0).child(plain))
        .child(Button::new("Start").build(&k));
    let right = el().key("link-toc").w(150.0).child(links.build(&k));
    let page = row()
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(16.0)
        .items_start()
        .child(left)
        .child(right)
        .child(el().w(220.0).child(scroller));
    kumo_rune::root(page, Vec::new())
}

fn focused_name(app: &App<State>) -> Option<String> {
    app.focus().and_then(|e| e.accessible_name.or(e.label).or(e.text))
}

fn bar_fill(app: &App<State>, title: &str) -> Option<rune::Color> {
    let elements = app.rt.elements();
    let item = elements
        .iter()
        .find(|e| e.label.as_deref() == Some(title) || e.accessible_name.as_deref() == Some(title))?;
    let bar = format!("{}/#0", item.path);
    elements.iter().find(|e| e.path == bar).and_then(|e| e.effective_fill)
}

fn same(a: rune::Color, b: rune::Color) -> bool {
    (a.r - b.r).abs() < 0.02 && (a.g - b.g).abs() < 0.02 && (a.b - b.b).abs() < 0.02 && (a.a - b.a).abs() < 0.02
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let before_active = s.before_active.get();
    let before_clicked = s.before_clicked.get();
    let k = Theme::of(false);
    // 382dd0b, 0794e1e: only the active entry wears the brand line.
    for (i, title) in SPY.iter().enumerate() {
        let brand = bar_fill(app, title).is_some_and(|fill| same(fill, k.brand));
        let want = s.active == i;
        rule("table-of-contents-marks-only-the-active-entry", brand == want, || {
            format!("{title} brand {brand}, active {want} (active is {})", s.active)
        })?;
    }
    // 093ce21: entries without an address take no focus. Entries with a press are Tab stops.
    if matches!(act, Act::Key(key) if key == "Tab" || key == "BackTab") {
        let name = focused_name(app);
        rule(
            "plain-entry-takes-no-focus",
            name.as_deref().is_none_or(|n| !PLAIN.contains(&n)),
            || format!("focus is on an entry without an address: {name:?}"),
        )?;
        if matches!(act, Act::Key(key) if key == "Tab") && app.had_focus("Start") {
            rule("link-entry-is-a-tab-stop", name.as_deref() == Some(SPY[0]), || {
                format!("after Start, focus is {name:?}, want {:?}", SPY[0])
            })?;
        }
    }
    if app.hit
        && matches!(act, Act::Click(_) | Act::SlowClick(_))
        && let Some(spot) = act.clicked()
    {
        if PLAIN.contains(&spot) {
            rule(
                "plain-entry-click-does-nothing",
                s.active == before_active && s.clicked == before_clicked,
                || {
                    format!(
                        "click on {spot}: active {before_active} to {}, clicked {before_clicked:?} to {:?}",
                        s.active, s.clicked
                    )
                },
            )?;
        } else if let Some(i) = SPY.iter().position(|title| *title == spot) {
            let steady = app.had_element(spot).zip(app.at(spot)).is_some_and(|(was, now)| {
                (was.rect[0] - now.rect[0]).abs() <= 0.2 && (was.rect[1] - now.rect[1]).abs() <= 0.2
            });
            if steady {
                rule("clicking-an-entry-marks-it", s.active == i && s.clicked == Some(i), || {
                    format!("clicked {spot} ({i}), active {}, clicked {:?}", s.active, s.clicked)
                })?;
            }
        }
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "toc",
        steps: 10,
        init,
        view,
        poll: Some(poll),
        note,
        drags: &[],
        spots: &[
            "Start",
            "Overview plain",
            "Installation plain",
            "Usage plain",
            "Overview",
            "Installation",
            "Usage",
            "API",
        ],
        keys: &["Tab", "BackTab", "Enter", "Space"],
        texts: &[],
        pastes: &[],
        waits: &[120, 220],
        wheels: &[],
        check,
    }
}
