//! Parts that move on the page: Collapsible, Switch and a Popover next to them.

use kumo_rune::{Button, Collapsible, Popover, Switch, Text, Theme, Ui, root};
use rune::{Cx, El, Tx, col, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    folds: [bool; 2],
    on: bool,
    pop: bool,
}

fn init() -> State {
    State { ui: Ui::new(|s: &mut State| &mut s.ui), folds: [false, true], on: false, pop: false }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let words = Text::new("Kumo's panel holds a paragraph that is wide enough to wrap when it is squeezed.").build(k);
    let one = Collapsible::new(&s.ui, "fold-one", "First", words, s.folds[0])
        .on_toggle(|s: &mut State, on| s.folds[0] = on)
        .build(k);
    let inside = row().gap(8.0).child(Button::new("Inside").build(k)).child(Text::new("Short").build(k));
    let two = Collapsible::new(&s.ui, "fold-two", "Second", inside, s.folds[1])
        .on_toggle(|s: &mut State, on| s.folds[1] = on)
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
        spots: &["First", "Second", "Wifi", "Popover"],
        keys: &["Tab", "Enter", "Space", "Escape"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
