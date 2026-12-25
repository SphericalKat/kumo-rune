//! ClipboardText: its copy icon turns to a check, its theme colours fade, and its ring stays
//! after a click that follows typing.

use kumo_rune::{Button, ClipboardText, Theme, Ui};
use rune::{Cx, El, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    dark: bool,
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(s.dark != cx.system_dark());
    let mut layer = Vec::new();
    let theme = Button::new("Theme").on_press(|s: &mut State, _tx: &mut Tx| s.dark = !s.dark).build(k);
    let clip = ClipboardText::new(&s.ui, "clip", "hello").build(k, &mut layer);
    kumo_rune::root(col().w_full().h_full().padding(40.0).gap(30.0).items_start().child(theme).child(clip), layer)
}

fn copy_key(app: &App<State>) -> Option<&'static str> {
    if app.at("Copied").is_some() {
        Some("Copied")
    } else if app.at("Copy to clipboard").is_some() {
        Some("Copy to clipboard")
    } else {
        None
    }
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    if app.hit && act.clicked() == Some("Copy to clipboard") {
        rule("copy-copies", app.copied.as_deref() == Some("hello"), || format!("clipboard got {:?}", app.copied))?;
        rule("copy-shows-the-check", app.at("Copied").is_some(), || "the label stays Copy to clipboard".into())?;
    }
    if let Act::Wait(ms) = act
        && *ms >= 2000
    {
        rule("copied-goes-away", app.at("Copied").is_none(), || "the check stays after 2 seconds".into())?;
    }
    // for-tear.md: click, press a letter, click again; the ring shows from the letter on, stays
    // after the second click, and a click on another control ends it.
    let Some(spot) = copy_key(app) else { return Ok(()) };
    if app.had_focus(spot) && matches!(act, Act::Type(_)) {
        rule("letter-shows-the-ring", app.focus().is_some_and(|e| e.focus_visible), || {
            format!("focus is {:?}, not a keyboard ring", app.focus().map(|e| (e.path, e.focus_visible)))
        })?;
    }
    if let Some(clicked) = act.clicked()
        && clicked == spot
        && app.had_focus(spot)
        && app.before_elements().iter().any(|e| e.focus_visible && same(e, spot))
    {
        rule("click-again-keeps-the-ring", app.focus().is_some_and(|e| e.focus_visible), || {
            format!("click on {spot} ended the keyboard ring: {:?}", app.focus().map(|e| (e.path, e.focus_visible)))
        })?;
    }
    if app.hit && act.clicked() == Some("Theme") {
        rule("click-other-ends-the-ring", app.focus().is_some_and(|e| same(&e, "Theme")), || {
            format!("focus stayed at {:?}", app.focus().map(|e| e.path))
        })?;
    }
    Ok(())
}

fn same(e: &rune::ElementInfo, spot: &str) -> bool {
    e.accessible_name.as_deref().or(e.label.as_deref()).or(e.text.as_deref()) == Some(spot)
}

pub fn model() -> Model<State> {
    Model {
        id: "clipboard-text",
        steps: 10,
        init: || State { ui: Ui::new(|s: &mut State| &mut s.ui), dark: false },
        view,
        poll: Some(poll),
        note: |_| {},
        drags: &[],
        spots: &["Theme", "Copy to clipboard", "Copied"],
        keys: &["Tab", "BackTab", "Enter", "Space"],
        texts: &["a"],
        pastes: &[],
        waits: &[2000],
        wheels: &[],
        check,
    }
}
