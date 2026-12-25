//! Parts that move on the page: two folds of their own, an accordion, Switch and a Popover next to them.

use std::cell::Cell;

use kumo_rune::{Button, Collapsible, Popover, Switch, Text, Theme, Ui, root};
use rune::{Cx, El, Tx, col, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    /// Two folds that open and shut on their own.
    folds: [bool; 2],
    /// The open panel of the accordion, if any.
    open: Option<usize>,
    on: bool,
    pop: bool,
    /// The widths of the four titles when first drawn.
    titles: Cell<Option<[f32; 4]>>,
    /// What the controls showed before every action.
    before_folds: Cell<[bool; 2]>,
    before_open: Cell<Option<usize>>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        folds: [false, true],
        open: Some(0),
        on: false,
        pop: false,
        titles: Cell::new(None),
        before_folds: Cell::new([false, true]),
        before_open: Cell::new(Some(0)),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    s.before_folds.set(s.folds);
    s.before_open.set(s.open);
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let words = Text::new("Kumo's panel holds a paragraph that is wide enough to wrap when it is squeezed.").build(k);
    let one = Collapsible::new(&s.ui, "fold-one", "First", words.clone(), s.folds[0])
        .on_toggle(|s: &mut State, on| s.folds[0] = on)
        .build(k);
    let inside = row().gap(8.0).child(Button::new("Inside").build(k)).child(Text::new("Short").build(k));
    let two = Collapsible::new(&s.ui, "fold-two", "Second", inside, s.folds[1])
        .on_toggle(|s: &mut State, on| s.folds[1] = on)
        .build(k);
    let three = Collapsible::new(&s.ui, "fold-three", "Third", words, s.open == Some(0))
        .on_toggle(|s: &mut State, on| s.open = on.then_some(0))
        .build(k);
    let four =
        Collapsible::new(&s.ui, "fold-four", "Fourth", Text::new("Accordion body two").build(k), s.open == Some(1))
            .on_toggle(|s: &mut State, on| s.open = on.then_some(1))
            .build(k);
    let wifi = Switch::new("Wifi", s.on).on_change(|s: &mut State, on| s.on = on).build(k);
    let pop = Popover::new(&s.ui, "pop", s.pop)
        .title("Title")
        .content(Text::new("Body").build(k))
        .on_open_change(|s: &mut State, on| s.pop = on)
        .build(Button::new("Popover").build(k), k, &mut layer);
    let page = col().w_full().h_full().padding(40.0).gap(16.0).items_start();
    root(page.child(row().gap(20.0).child(wifi).child(pop)).child(one).child(two).child(three).child(four), layer)
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let before_folds = s.before_folds.get();
    let before_open = s.before_open.get();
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
    let titles = ["First", "Second", "Third", "Fourth"];
    let width = |name: &str| app.at(name).map(|e| e.rect[2]);
    let now = titles.map(width);
    let known = s.titles.get().or_else(|| {
        let first = [now[0]?, now[1]?, now[2]?, now[3]?];
        s.titles.set(Some(first));
        Some(first)
    });
    if let Some(was) = known {
        let ok = now.iter().zip(was).all(|(now, was)| now.is_none_or(|w| (w - was).abs() <= 0.1));
        rule("collapsible-title-keeps-its-width", ok, || format!("titles were {was:?} and are now {now:?}"))?;
    }
    // Each fold and accordion panel draws its own state. collapsible.tsx:216.
    let states = [
        ("fold-one", s.folds[0]),
        ("fold-two", s.folds[1]),
        ("fold-three", s.open == Some(0)),
        ("fold-four", s.open == Some(1)),
    ];
    for (key, open) in states {
        let panel_name = format!("{key}-panel");
        let Some(panel) = elements.iter().find(|e| e.path.ends_with(&panel_name)) else {
            rule("collapsible-panel-exists", false, || format!("{panel_name} is missing"))?;
            continue;
        };
        let painted = panel.rect[3] > 0.5 && panel.opacity > 0.5 && !panel.inert;
        rule("collapsible-panel-shows-its-state", painted == open, || {
            format!(
                "{panel_name} open {open}, drawn {painted} (h {:.1}, opacity {:.2}, inert {})",
                panel.rect[3], panel.opacity, panel.inert
            )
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
            let ok = (wrapper.rect[2] - wrapper.target[2]).abs() <= 0.2
                && (wrapper.rect[3] - wrapper.target[3]).abs() <= 0.2;
            rule("collapsible-content-keeps-its-size", ok, || {
                format!("wrapper {:.1?} against target {:.1?}", wrapper.rect, wrapper.target)
            })?;
        }
    }
    // 2cc5d70: a click toggles the fold it lands on and leaves every other fold alone. Opening one accordion
    // panel shuts the other.
    if app.hit
        && matches!(act, Act::Click(_) | Act::SlowClick(_))
        && let Some(spot) = act.clicked()
    {
        let steady = app.had_element(spot).zip(app.at(spot)).is_some_and(|(was, now)| {
            let rest = (was.rect[0] - was.target[0]).abs() <= 0.1 && (was.rect[1] - was.target[1]).abs() <= 0.1;
            rest && (was.rect[0] - now.rect[0]).abs() <= 0.2 && (was.rect[1] - now.rect[1]).abs() <= 0.2
        });
        if steady {
            match spot {
                "First" => {
                    rule("fold-toggles-on-click", s.folds[0] == !before_folds[0], || {
                        format!("fold one went {} to {}", before_folds[0], s.folds[0])
                    })?;
                    rule("folds-keep-their-own-state", s.folds[1] == before_folds[1] && s.open == before_open, || {
                        format!(
                            "others changed: folds {:?} to {:?}, open {before_open:?} to {:?}",
                            before_folds, s.folds, s.open
                        )
                    })?;
                }
                "Second" => {
                    rule("fold-toggles-on-click", s.folds[1] == !before_folds[1], || {
                        format!("fold two went {} to {}", before_folds[1], s.folds[1])
                    })?;
                    rule("folds-keep-their-own-state", s.folds[0] == before_folds[0] && s.open == before_open, || {
                        format!(
                            "others changed: folds {:?} to {:?}, open {before_open:?} to {:?}",
                            before_folds, s.folds, s.open
                        )
                    })?;
                }
                "Third" => {
                    let want = if before_open == Some(0) { None } else { Some(0) };
                    rule("accordion-opens-the-clicked-title", s.open == want, || {
                        format!("clicked Third, open was {before_open:?} and is {:?}, want {want:?}", s.open)
                    })?;
                    rule("folds-keep-their-own-state", s.folds == before_folds, || {
                        format!("folds went {before_folds:?} to {:?}", s.folds)
                    })?;
                }
                "Fourth" => {
                    let want = if before_open == Some(1) { None } else { Some(1) };
                    rule("accordion-opens-the-clicked-title", s.open == want, || {
                        format!("clicked Fourth, open was {before_open:?} and is {:?}, want {want:?}", s.open)
                    })?;
                    rule("folds-keep-their-own-state", s.folds == before_folds, || {
                        format!("folds went {before_folds:?} to {:?}", s.folds)
                    })?;
                }
                _ => {}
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
        key_capture: None,
        note,
        drags: &[],
        spots: &["First", "Second", "Third", "Fourth", "Wifi", "Popover", "Inside"],
        keys: &["Tab", "Enter", "Space", "Escape"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
