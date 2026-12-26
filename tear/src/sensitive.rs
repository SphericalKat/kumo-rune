use kumo_rune::{Input, SensitiveInput, Theme, Ui};
use rune::{Cx, El, TextEdit, Tx, col, el};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    secret: TextEdit,
    other: TextEdit,
    revealed: bool,
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let secret = SensitiveInput::new(&s.ui, "secret", &s.secret, s.revealed)
        .label("Secret")
        .on_reveal(|s: &mut State, on| s.revealed = on)
        .on_edit(|s: &mut State| &mut s.secret)
        .build(k);
    let other = Input::new(&s.other).label("Other").on_edit(|s: &mut State| &mut s.other).build(k);
    let page = col().w_full().h_full().padding(60.0).gap(60.0);
    kumo_rune::root(page.child(el().w(240.0).child(secret)).child(el().w(240.0).child(other)), Vec::new())
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    if act.clicked() == Some("copy") && app.hit {
        let (want, got) = (&s.secret.text, app.copied.as_ref());
        rule("copy-copies", got == Some(want), || format!("clicked Copy, clipboard got {got:?}, want {want:?}"))?;
    }
    let done = app.at("Copied").is_some();
    if app.copied.is_some() {
        rule("copy-says-copied", done || s.secret.text.is_empty(), || "the label stays Copy".into())?;
    }
    rule("copied-goes-away", !matches!(act, Act::Wait(_)) || !done, || "Copied stays after 2 seconds".into())?;
    if matches!(act, Act::Key(k) if k == "Escape") && app.had_focus("value") {
        rule("escape-hides", !s.revealed, || "the value stays readable".into())?;
        rule("escape-keeps-focus", app.focus().is_some(), || "nothing has focus".into())?;
    }
    if act.clicked() == Some("mask") && app.hit {
        rule("reveal-focuses-field", app.is_focused("value"), || {
            format!("focus is on {:?}", app.focus().map(|e| e.path))
        })?;
    }
    rule("masks-when-focus-leaves", !(s.revealed && !s.secret.text.is_empty() && app.is_focused("Other")), || {
        "the value stays readable".into()
    })?;
    if s.secret.text.is_empty() {
        rule("empty-field-takes-text", app.at("value").is_some(), || "an empty field shows only the mask".into())?;
        rule("empty-has-nothing-to-copy", app.at("copy").is_none(), || "Copy is offered for an empty value".into())?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "sensitive-input",
        steps: 8,
        init: || State {
            ui: Ui::new(|s: &mut State| &mut s.ui),
            secret: TextEdit::new("ab"),
            other: TextEdit::default(),
            revealed: false,
        },
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note: |_| {},
        drags: &[],
        spots: &["copy", "mask", "value", "toggle", "Other"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Backspace"],
        texts: &["x"],
        pastes: &[],
        waits: &[2000],
        wheels: &[],
        check,
    }
}
