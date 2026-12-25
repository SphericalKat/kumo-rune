//! Buttons and choices changing theme, plus the keyboard ring each keeps.

use std::cell::Cell;

use kumo_rune::{Button, Checkbox, RadioGroup, Switch, Theme, icons};
use rune::{Cx, El, col, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    dark: bool,
    flipped: Cell<Option<bool>>,
    on: bool,
    accept: bool,
    pick: Option<usize>,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(s.dark != cx.system_dark());
    let theme = Button::new("Theme").on_press(|s: &mut State, _tx: &mut rune::Tx| {
        s.flipped.set(Some(s.dark));
        s.dark = !s.dark;
    });
    let theme = theme.build(k);
    let outline = Button::new("Outline").outline().icon(&icons::PLUS).build(k).key("outline");
    let primary = Button::new("Primary").build(k);
    let ghost = Button::new("Ghost").ghost().build(k);
    let wifi = Switch::new("Wifi", s.on).on_change(|s: &mut State, on| s.on = on).build(k);
    let accept = Checkbox::new("Accept", s.accept).on_change(|s: &mut State, on| s.accept = on).build(k);
    let radio = RadioGroup::new("radio", "Pick", s.pick)
        .option("Red")
        .option("Blue")
        .on_change(|s: &mut State, i| s.pick = Some(i))
        .build(k);
    let page = col()
        .w_full()
        .h_full()
        .padding(40.0)
        .gap(16.0)
        .items_start()
        .child(row().gap(12.0).child(theme).child(outline).child(primary).child(ghost))
        .child(wifi)
        .child(accept)
        .child(radio);
    kumo_rune::root(page, Vec::new())
}

fn name(e: &rune::ElementInfo) -> &str {
    e.accessible_name.as_deref().or(e.label.as_deref()).or(e.text.as_deref()).unwrap_or("")
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    if app.hit && act.clicked() == Some("Theme") {
        let old = s.flipped.take();
        rule("theme-flips", old.is_some_and(|old| s.dark != old), || format!("dark is {} (was {old:?})", s.dark))?;
    }
    // The switch thumb sits right of the track start when on.
    let on_screen = app.at("track").zip(app.at("thumb")).map(|(t, u)| u.rect[0] > t.rect[0] + 1.0);
    if let Some(on_screen) = on_screen {
        rule("switch-shows-its-state", on_screen == s.on, || format!("on is {}, the screen shows {on_screen}", s.on))?;
    }
    // Click then a letter: the ring shows from the letter on and stays through the next click
    // on the same control; a click on another control ends it. Kumo button.tsx:40, switch.tsx:80,
    // checkbox.tsx, radio.tsx use Base UI's focus-visible ring.
    if matches!(act, Act::Type(_)) {
        let showed = app.focus().is_some_and(|e| e.focus_visible);
        let stayed =
            app.before_elements().iter().all(|b| !b.focused || !app.focus().is_some_and(|e| name(&e) == name(b)));
        rule("letter-shows-the-ring", showed && stayed, || {
            format!("after a letter focus is {:?}", app.focus().map(|e| (e.path, e.focus_visible)))
        })?;
    }
    if let Some(clicked) = act.clicked()
        && app.hit
        && app.before_elements().iter().any(|e| e.focus_visible && name(e) == clicked)
    {
        match app.focus() {
            Some(now) if name(&now) == clicked => {
                rule("click-again-keeps-the-ring", now.focus_visible, || {
                    format!("click on {clicked} ended its keyboard ring")
                })?;
            }
            other => {
                rule("click-again-keeps-the-ring", false, || {
                    format!("click on {clicked} moved focus to {:?}", other.map(|e| e.path))
                })?;
            }
        }
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "buttons",
        steps: 10,
        init: || State { dark: false, flipped: Cell::new(None), on: false, accept: false, pick: Some(0) },
        view,
        poll: None,
        note: |_| {},
        drags: &[],
        spots: &["Theme", "Outline", "Primary", "Ghost", "Wifi", "Accept", "Red", "Blue"],
        keys: &["Tab", "BackTab", "Space", "Enter"],
        texts: &["a"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
