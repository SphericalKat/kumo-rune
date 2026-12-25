//! Parts that move on the page: Collapsible, an accordion, Switch and a Popover next to them.

use std::cell::Cell;

use kumo_rune::{Button, Collapsible, Popover, Switch, Text, Theme, Ui, root};
use rune::{Cx, El, Tx, col, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    /// The open panel of the accordion, if any.
    open: Option<usize>,
    on: bool,
    pop: bool,
    /// The widths of the two titles when first drawn.
    titles: Cell<Option<[f32; 2]>>,
    /// The open panel before the last toggle.
    toggled_from: Cell<Option<usize>>,
}

fn init() -> State {
    State { ui: Ui::new(|s: &mut State| &mut s.ui), open: Some(0), on: false, pop: false, titles: Cell::new(None), toggled_from: Cell::new(None) }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let mut layer = Vec::new();
    let words = Text::new("Kumo's panel holds a paragraph that is wide enough to wrap when it is squeezed.").build(k);
    let one = Collapsible::new(&s.ui, "fold-one", "First", words, s.open == Some(0))
        .on_toggle(|s: &mut State, on| {
            s.toggled_from.set(s.open);
            s.open = on.then_some(0);
        })
        .build(k);
    let inside = row().gap(8.0).child(Button::new("Inside").build(k)).child(Text::new("Short").build(k));
    let two = Collapsible::new(&s.ui, "fold-two", "Second", inside, s.open == Some(1))
        .on_toggle(|s: &mut State, on| {
            s.toggled_from.set(s.open);
            s.open = on.then_some(1);
        })
        .build(k);
    let wifi = Switch::new("Wifi", s.on).on_change(|s: &mut State, on| s.on = on).build(k);
    let pop = Popover::new(&s.ui, "pop", s.pop)
        .title("Title")
        .content(Text::new("Body").build(k))
        .on_open_change(|s: &mut State, on| s.pop = on)
        .build(Button::new("Popover").build(k), k, &mut layer);
    let page = col().w_full().h_full().padding(40.0).gap(20.0).items_start();
    root(page.child(row().gap(20.0).child(wifi).child(pop)).child(one).child(two), layer)
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let shown = app.at("Body").is_some();
    rule("popover-shows-when-open", s.pop == shown, || format!("open is {}, on screen is {shown}", s.pop))?;
    if act.clicked() == Some("Wifi") && app.hit {
        let ends = |e: rune::ElementInfo| e.rect[0];
        let (track, thumb) = (app.at("track").map(ends), app.at("thumb").map(ends));
        rule("the-thumb-shows-the-state", (thumb > track) == s.on, || format!("on is {}, thumb at {thumb:?}", s.on))?;
    }
    let elements = app.rt.elements();
    // The title of a collapsible keeps its width when the panel opens and shuts. collapsible.tsx:174: the trigger
    // holds the title next to a fixed 12-point caret.
    let width = |name: &str| app.at(name).map(|e| e.rect[2]);
    let now = [width("First"), width("Second")];
    let known = s.titles.get().or_else(|| {
        let [Some(a), Some(b)] = now else { return None };
        s.titles.set(Some([a, b]));
        Some([a, b])
    });
    if let Some([a, b]) = known {
        let ok = now[0].is_none_or(|w| (w - a).abs() <= 0.1) && now[1].is_none_or(|w| (w - b).abs() <= 0.1);
        rule("collapsible-title-keeps-its-width", ok, || {
            format!("titles were {a:.1}, {b:.1} and are now {now:.1?}")
        })?;
    }
    // An accordion shows one panel: the open state and the drawn panel agree. Base UI accordion with one open item.
    for (i, key) in ["fold-one", "fold-two"].into_iter().enumerate() {
        let panel_name = format!("{key}-panel");
        let found = elements.iter().find(|e| e.path.ends_with(&panel_name));
        let Some(panel) = found else {
            rule("accordion-panel-exists", false, || format!("{panel_name} is missing"))?;
            continue;
        };
        let open = s.open == Some(i);
        let painted = panel.rect[3] > 0.5 && panel.opacity > 0.5 && !panel.inert;
        rule("accordion-panel-shows-its-state", painted == open, || {
            format!("{panel_name} open {open}, drawn {painted} (h {:.1}, opacity {:.2}, inert {})", panel.rect[3], panel.opacity, panel.inert)
        })?;
        // collapsible.tsx:216 and :174: the side line spans the panel's content box at its full height on every
        // frame, and the panel never grows past its end height. The line sits at panel/#0/#0/#0.
        let line_path = format!("{}/#0/#0/#0", panel.path);
        let body_path = format!("{}/#0/#0", panel.path);
        let line = elements.iter().find(|e| e.path == line_path);
        let body = elements.iter().find(|e| e.path == body_path);
        if open && let (Some(line), Some(body)) = (line, body) {
            let ok = (line.rect[3] - body.rect[3]).abs() <= 0.2
                && line.rect[3] <= panel.target[3] + 0.2
                && line.rect[2] >= 1.5;
            rule("collapsible-line-has-the-panel-height", ok, || {
                format!(
                    "line height {:.1}, body {:.1}, panel {:.1} (end {:.1})",
                    line.rect[3], body.rect[3], panel.rect[3], panel.target[3]
                )
            })?;
        }
        // collapsible.tsx:216 and 66e77d1: the content wrapper has its final width and height at once; only the
        // panel around it folds. A squeeze shows when the wrapper is narrower or shorter than its own target.
        if open && let Some(wrapper) = elements.iter().find(|e| e.path == format!("{}/#0", panel.path)) {
            let ok = (wrapper.rect[2] - wrapper.target[2]).abs() <= 0.2 && (wrapper.rect[3] - wrapper.target[3]).abs() <= 0.2;
            rule("collapsible-content-keeps-its-size", ok, || {
                format!("wrapper {:.1?} against target {:.1?}", wrapper.rect, wrapper.target)
            })?;
        }
    }
    // 2cc5d70: opening one accordion panel shuts the other; it does not squeeze the open one's text.
    if app.hit && matches!(act, Act::Click(_) | Act::SlowClick(_)) {
        for (i, title) in ["First", "Second"].into_iter().enumerate() {
            // A press on a title that is still moving can land where the title was on the way there.
            let steady = app.had_element(title).zip(app.at(title)).is_some_and(|(was, now)| {
                let rest = (was.rect[0] - was.target[0]).abs() <= 0.1 && (was.rect[1] - was.target[1]).abs() <= 0.1;
                rest && (was.rect[0] - now.rect[0]).abs() <= 0.2 && (was.rect[1] - now.rect[1]).abs() <= 0.2
            });
            if act.clicked() == Some(title) && steady {
                let from = s.toggled_from.get();
                let want = if from == Some(i) { None } else { Some(i) };
                rule("accordion-opens-the-clicked-title", s.open == want && s.open != from, || {
                    format!("clicked {title}, open was {from:?} and is {:?}, want {want:?}", s.open)
                })?;
            }
        }
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "folds",
        steps: 8,
        init,
        view,
        poll: Some(poll),
        note: |_| {},
        drags: &[],
        spots: &["First", "Second", "Wifi", "Popover", "Inside"],
        keys: &["Tab", "Enter", "Space", "Escape"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
