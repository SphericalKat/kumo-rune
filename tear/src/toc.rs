//! TableOfContents: entries with and without an address, the focus they take, and the scroll to a clicked entry.

use std::cell::{Cell, RefCell};

use kumo_rune::{Button, TableOfContents, Text, Theme, Ui};
use rune::{Cx, El, Easing, ScrollSource, ScrollSpec, Tx, col, el, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};
use crate::motion::FRAME;

const SPY: [&str; 4] = ["Overview", "Installation", "Usage", "API"];
const PLAIN: [&str; 3] = ["Overview plain", "Installation plain", "Usage plain"];
const SECTION: f32 = 150.0;
const TARGETS: [f32; 4] = [0.0, 150.0, 300.0, 450.0];
const VIEW: &str = "toc-scroll";

#[derive(Clone, Copy)]
struct Sample {
    t: f64,
    y: f32,
}

struct Pending {
    target: usize,
    start: f32,
    traj: Vec<Sample>,
    idle: u32,
}

#[derive(Default)]
struct Log {
    samples: Vec<Sample>,
    last_y: f32,
    pending: Option<Pending>,
}

pub struct State {
    ui: Ui,
    active: usize,
    clicked: Option<usize>,
    log: RefCell<Log>,
    before_active: Cell<usize>,
    before_y: Cell<f32>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        active: 0,
        clicked: None,
        log: RefCell::new(Log::default()),
        before_active: Cell::new(0),
        before_y: Cell::new(0.0),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    s.before_active.set(s.active);
    s.before_y.set(s.log.borrow().last_y);
}

/// Scrolls as CSS `scroll-behavior: smooth` does in Chrome, for `sqrt(distance) / 60` seconds.
fn smooth_scroll(to: f32, tx: &mut Tx) {
    let start = tx.clock();
    tx.read_scroll_offset_erased(VIEW, move |_, pos, tx| {
        if let Some(pos) = pos {
            let to = to.round().min(pos.max[1].floor());
            scroll_frame(pos.offset[1], pos.offset[1], to, start, tx);
        }
    });
}

/// Moves one frame closer to `to`. It stops when something else moves the view away from `last`.
fn scroll_frame(from: f32, last: f32, to: f32, start: f64, tx: &mut Tx) {
    tx.after_presented_erased(move |_, _, tx| {
        tx.live_only();
        let now = tx.clock();
        tx.read_scroll_offset_erased(VIEW, move |_, pos, tx| {
            tx.live_only();
            let seconds = (to - from).abs().sqrt() / 60.0;
            if seconds == 0.0 || pos.is_none_or(|pos| (pos.offset[1] - last).abs() > 1.0) {
                return;
            }
            let part = ((now - start) as f32 / seconds).min(1.0);
            let at = from + (to - from) * Easing::cubic(0.4, 0.0, 0.0, 1.0).eval(part);
            tx.scroll_to_instant(VIEW, 0.0, at);
            if part < 1.0 {
                scroll_frame(from, at, to, start, tx);
            }
        });
    });
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let plain = PLAIN
        .iter()
        .fold(TableOfContents::new("On this page"), |toc, label| toc.plain_item(*label, false))
        .build(&k);
    let links = SPY.iter().enumerate().fold(TableOfContents::new("Sections"), |toc, (i, title)| {
        toc.item(*title, s.active == i, move |s: &mut State, tx: &mut Tx| {
            s.active = i;
            s.clicked = Some(i);
            {
                let mut log = s.log.borrow_mut();
                match &mut log.pending {
                    Some(pending) => pending.target = i,
                    None => {
                        let start = log.last_y;
                        log.samples.clear();
                        log.pending = Some(Pending { target: i, start, traj: Vec::new(), idle: 0 });
                    }
                }
            }
            smooth_scroll(TARGETS[i], tx);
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
        .key(VIEW)
        .w_full()
        .grow(1.0)
        .h(256.0)
        .radius(8.0)
        .border(1.0, k.hairline)
        .padding(17.0)
        .scroll(ScrollSpec::default())
        .on_scroll_offset_state(|s: &mut State, pos, tx| {
            let y = pos.offset[1];
            let now = tx.clock();
            {
                let mut log = s.log.borrow_mut();
                if log.pending.is_some() && (log.last_y - y).abs() > 0.01 {
                    log.samples.push(Sample { t: now, y });
                }
                log.last_y = y;
            }
            // Like Kumo, keep the clicked entry marked while the page scrolls to it.
            if pos.source == ScrollSource::Programmatic {
                tx.live_only();
                return;
            }
            let active = ((y / SECTION).round() as usize).min(SPY.len() - 1);
            if active != s.active {
                s.active = active;
                s.clicked = Some(active);
            } else {
                tx.live_only();
            }
        })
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
    let before_y = s.before_y.get();
    let k = Theme::of(false);
    // 382dd0b, 0794e1e: only the active entry wears the brand line. While the content scrolls to a clicked
    // entry, that entry stays marked.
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
            let log = s.log.borrow();
            rule(
                "plain-entry-click-does-nothing",
                s.active == before_active && (log.last_y - before_y).abs() <= 0.5 && log.pending.is_none(),
                || {
                    format!(
                        "click on {spot}: active {before_active} to {}, scroll {before_y:.1} to {:.1}",
                        s.active, log.last_y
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
    let mut log = s.log.borrow_mut();
    let fresh: Vec<Sample> = std::mem::take(&mut log.samples);
    if let Some(pending) = log.pending.as_mut() {
        pending.traj.extend(fresh.iter().copied());
        if !fresh.is_empty() {
            pending.idle = 0;
        }
        let last = pending.traj.last().copied();
        let y_now = last.map_or(pending.start, |l| l.y);
        let target = TARGETS[pending.target];
        if (y_now - target).abs() <= 1.5 {
            let (start, traj, target_i) = (pending.start, pending.traj.clone(), pending.target);
            log.pending = None;
            smooth(&traj, start)?;
            rule(
                "scroll-ends-on-the-last-target",
                (log.last_y - TARGETS[target_i]).abs() <= 1.5,
                || format!("scroll ends at {:.1}, want {}", log.last_y, TARGETS[target_i]),
            )?;
            rule(
                "clicked-entry-stays-marked",
                s.active == target_i && s.clicked == Some(target_i),
                || format!("clicked {target_i}, active {}, clicked {:?}", s.active, s.clicked),
            )?;
        } else if fresh.is_empty() {
            pending.idle += 1;
            if pending.idle >= 2 {
                return Err(Failure::assert(
                    "scroll-ends-on-the-last-target",
                    format!("the scroll stopped at {:?}, want {target:.1}", last.map(|l| l.y)),
                ));
            }
        }
    } else if let Some(clicked) = s.clicked {
        rule("scroll-ends-on-the-last-target", (log.last_y - TARGETS[clicked]).abs() <= 1.5, || {
            format!("scroll rests at {:.1}, last clicked entry wants {}", log.last_y, TARGETS[clicked])
        })?;
    }
    Ok(())
}

/// Holds a smooth scroll to Chrome's curve: it moves in every frame, never by half its travel at once, and ends
/// on its target. Chrome's steepest frame in live Kumo was 43% of the travel (layout.md: 3, 19, 59, 82, 94).
fn smooth(traj: &[Sample], start: f32) -> Result<(), Failure> {
    let mut ys = vec![start];
    ys.extend(traj.iter().map(|s| s.y));
    let lo = ys.iter().copied().fold(start, f32::min);
    let hi = ys.iter().copied().fold(start, f32::max);
    let extent = hi - lo;
    if extent <= 2.0 {
        return Ok(());
    }
    rule("a-smooth-scroll-moves-in-every-frame", traj.len() >= 2, || {
        format!("the offset jumped {extent:.1} points in {} frames", traj.len())
    })?;
    let mut step = (traj[0].y - start).abs();
    for pair in traj.windows(2) {
        step = step.max((pair[1].y - pair[0].y).abs());
    }
    rule("a-smooth-scroll-never-jumps", step <= extent * 0.55, || {
        format!("one frame moved {step:.1} of {extent:.1} points ({:.0}%)", step / extent * 100.0)
    })?;
    if let Some(pair) = traj.windows(2).find(|p| p[1].t - p[0].t > FRAME * 1.6) {
        rule("a-smooth-scroll-moves-in-every-frame", false, || {
            format!("no change for {:.1} ms", (pair[1].t - pair[0].t) * 1000.0)
        })?;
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
