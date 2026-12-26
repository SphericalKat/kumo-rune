//! Two toolbars with the same label, and a field at the edge of its caret.
//!
//! Kumo toolbar.tsx:162-176: Left at the start and Right at the end of a field move focus to the
//! previous or next tool in the same bar. Inside the text the arrow only moves the caret.

use kumo_rune::{Button, Input, Theme, Toolbar, Ui};
use rune::{Cx, El, TextEdit, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    dark: bool,
    one: TextEdit,
    two: TextEdit,
}

fn poll(s: &mut State, clock: f64, tx: &mut rune::Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(s.dark != cx.system_dark());
    let theme = Button::new("Theme").on_press(|s: &mut State, _tx: &mut rune::Tx| s.dark = !s.dark).build(k);
    let one = Toolbar::new("DNS records")
        .track(&s.ui, "bar-one")
        .input(Input::new(&s.one).label("Search one").on_edit(|s: &mut State| &mut s.one))
        .button(Button::new("One"))
        .button(Button::new("Two"))
        .build(k);
    let two = Toolbar::new("DNS records")
        .track(&s.ui, "bar-two")
        .input(Input::new(&s.two).label("Search two").on_edit(|s: &mut State| &mut s.two))
        .button(Button::new("Three"))
        .build(k);
    let page = col().w_full().h_full().padding(40.0).gap(30.0).items_start().child(theme).child(one).child(two);
    kumo_rune::root(page, Vec::new())
}

/// Where the caret sits in the field before the action: `Some(at_start, at_end)`.
fn edges(app: &App<State>, spot: &str) -> Option<(bool, bool)> {
    let e = app.had_element(spot)?;
    let len = e.text.as_deref().map_or(0, str::len);
    let [a, b] = e.edit_range?;
    (a == b).then_some((a == 0, b >= len))
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    if let Act::Key(k) = act
        && matches!(k.as_str(), "Left" | "Right")
    {
        for (field, prev, next) in [("Search one", "Two", "One"), ("Search two", "Three", "Three")] {
            let Some((at_start, at_end)) = edges(app, field) else { continue };
            if !app.had_focus(field) {
                continue;
            }
            let leaves = (k == "Left" && at_start) || (k == "Right" && at_end);
            if leaves {
                let want = if k == "Left" { prev } else { next };
                let got = app.focus().and_then(|e| e.accessible_name.or(e.label).or(e.text));
                rule("toolbar-arrow-at-the-edge-leaves-the-field", got.as_deref() == Some(want), || {
                    format!("{field} on {k}, focus went to {got:?}, want {want}, own bar only")
                })?;
            } else if app.at(field).is_some() {
                rule("toolbar-arrow-inside-moves-only-the-caret", app.is_focused(field), || {
                    format!("{field} on {k} at ({at_start}, {at_end}) lost focus to {:?}", app.focus().map(|e| e.path))
                })?;
            }
        }
    }
    let _ = s;
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "toolbar",
        steps: 10,
        init: || State {
            ui: Ui::new(|s: &mut State| &mut s.ui),
            dark: false,
            one: TextEdit::default(),
            two: TextEdit::default(),
        },
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note: |_| {},
        drags: &[],
        spots: &["Theme", "Search one", "One", "Two", "Search two", "Three"],
        keys: &["Tab", "BackTab", "Left", "Right", "Home", "End", "Backspace"],
        texts: &["a", "b"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
