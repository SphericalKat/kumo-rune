//! Disabling controls 300 ms after they are used, while the pointer and focus rest.

use kumo_rune::{Button, Checkbox, Input, Switch, TagInput, TagInputState, Theme, Ui};
use rune::{Cx, El, TextEdit, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    outline_disabled: bool,
    switch_disabled: bool,
    check_disabled: bool,
    text_disabled: bool,
    text_invalid: bool,
    check_invalid: bool,
    tag_disabled: bool,
    tag_seen: String,
    tag_due: Option<f64>,
    press_due: Option<f64>,
    switch_due: Option<f64>,
    check_due: Option<f64>,
    text_due: Option<f64>,
    text: TextEdit,
    tags: TagInputState,
    on: bool,
    accepted: bool,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        outline_disabled: false,
        switch_disabled: false,
        check_disabled: false,
        text_disabled: false,
        text_invalid: false,
        check_invalid: false,
        tag_disabled: false,
        tag_seen: String::new(),
        tag_due: None,
        press_due: None,
        switch_due: None,
        check_due: None,
        text_due: None,
        text: TextEdit::default(),
        tags: TagInputState::new(["a"]),
        on: false,
        accepted: false,
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let outline = Button::new("Outline")
        .outline()
        .disabled(s.outline_disabled)
        .on_press(|s: &mut State, _tx: &mut Tx| s.press_due = Some(0.0))
        .build(k)
        .key("outline");
    let wifi = Switch::new("Wifi", s.on)
        .disabled(s.switch_disabled)
        .on_change(|s: &mut State, on| {
            s.on = on;
            s.switch_due = Some(0.0);
        })
        .build(k);
    let accept = Checkbox::new("Accept", s.accepted)
        .disabled(s.check_disabled)
        .invalid(s.check_invalid)
        .on_change(|s: &mut State, on| {
            s.accepted = on;
            s.check_due = Some(0.0);
        })
        .build(k);
    let text = Input::new(&s.text)
        .label("Name")
        .disabled(s.text_disabled)
        .invalid(s.text_invalid)
        .on_edit(|s: &mut State| &mut s.text)
        .on_change(|s: &mut State, _tx: &mut Tx| {
            if s.text_due.is_none() {
                s.text_due = Some(0.0);
            }
        })
        .build(k);
    let tags = TagInput::new("tags", &s.tags, |s: &mut State| &mut s.tags)
        .label("Labels")
        .width(280.0)
        .disabled(s.tag_disabled)
        .validate_value(|value, _| value != "bad")
        .build(k);
    let page = col()
        .w_full()
        .h_full()
        .padding(40.0)
        .gap(20.0)
        .items_start()
        .child(outline)
        .child(wifi)
        .child(accept)
        .child(text)
        .child(tags);
    kumo_rune::root(page, Vec::new())
}

fn arm(slot: &mut Option<f64>, clock: f64) -> bool {
    match slot {
        Some(due) if *due == 0.0 => {
            *due = clock + 0.3;
            false
        }
        Some(due) if clock >= *due => true,
        _ => false,
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    let mut changed = s.ui.poll(clock, tx);
    if arm(&mut s.press_due, clock) {
        s.outline_disabled = true;
        s.press_due = None;
        changed = true;
    }
    if arm(&mut s.switch_due, clock) {
        s.switch_disabled = true;
        s.switch_due = None;
        changed = true;
    }
    if arm(&mut s.check_due, clock) {
        s.check_disabled = true;
        s.check_invalid = true;
        s.check_due = None;
        changed = true;
    }
    if arm(&mut s.text_due, clock) {
        s.text_disabled = true;
        s.text_invalid = true;
        s.text_due = None;
        changed = true;
    }
    let seen = format!("{}|{}", s.tags.tags.join(","), s.tags.edit.text);
    if seen != s.tag_seen {
        s.tag_seen = seen;
        if s.tag_due.is_none() && !s.tag_disabled {
            s.tag_due = Some(0.0);
        }
    }
    if arm(&mut s.tag_due, clock) {
        s.tag_disabled = true;
        s.tag_due = None;
        changed = true;
    }
    changed
}

fn check(app: &App<State>, _: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    for (disabled, spot) in [
        (s.outline_disabled, "Outline"),
        (s.switch_disabled, "Wifi"),
        (s.check_disabled, "Accept"),
        (s.text_disabled, "Name"),
        (s.tag_disabled, "tags-field"),
    ] {
        if disabled {
            rule("disabled-shows-on-the-control", app.at(spot).is_some_and(|e| e.disabled), || {
                format!("{spot} is disabled in state but not on screen")
            })?;
        }
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "states",
        steps: 12,
        init,
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note: |_| {},
        drags: &[],
        spots: &["Outline", "Wifi", "Accept", "Name", "tags-field"],
        keys: &["Tab", "BackTab", "Space", "Enter"],
        texts: &["a", "bad"],
        pastes: &["bad"],
        waits: &[400],
        wheels: &[],
        check,
    }
}
