use std::cell::{Cell, RefCell};

use kumo_rune::{Button, DeleteResource, DeleteState, Theme, Ui};
use rune::{Cx, El, Key, KeyEvent, KeyHandler, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    flow: DeleteState,
    deleted: u32,
    seen_deleted: Cell<u32>,
    deleting: bool,
    seen_deleting: Cell<bool>,
    typed: RefCell<String>,
    clock: Cell<f64>,
    action_at: Cell<f64>,
    opened_at: Cell<f64>,
    was_open: Cell<bool>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        flow: DeleteState::default(),
        deleted: 0,
        seen_deleted: Cell::new(0),
        deleting: false,
        seen_deleting: Cell::new(false),
        typed: RefCell::new(String::new()),
        clock: Cell::new(0.0),
        action_at: Cell::new(0.0),
        opened_at: Cell::new(0.0),
        was_open: Cell::new(false),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.clock.set(clock);
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    s.seen_deleted.set(s.deleted);
    s.seen_deleting.set(s.deleting);
    s.action_at.set(s.clock.get());
    if s.flow.is_open() != s.was_open.get() {
        if s.flow.is_open() {
            s.opened_at.set(s.clock.get());
        }
        s.was_open.set(s.flow.is_open());
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let mut layer = Vec::new();
    let open = Button::new("Delete Zone")
        .on_press(|s: &mut State| {
            s.flow.open();
            s.typed.borrow_mut().clear();
        })
        .build(k);
    let begin = Button::new("Begin deleting").on_press(|s: &mut State| s.deleting = true).build(k);
    let stop = Button::new("Stop deleting").on_press(|s: &mut State| s.deleting = false).build(k);
    let typing = KeyHandler::from_erased(|s, ev: &KeyEvent, _| {
        let s = s.downcast::<State>();
        match &ev.key {
            Key::Text(t) => s.typed.borrow_mut().push_str(t),
            Key::Backspace => {
                s.typed.borrow_mut().pop();
            }
            _ => {}
        }
        false
    });
    let mut made = Vec::new();
    DeleteResource::new(&s.ui, "del", "Zone", "example.com", &s.flow, |s: &mut State| &mut s.flow)
        .button("Confirm delete")
        .deleting(s.deleting)
        .on_delete(|s: &mut State| s.deleted += 1)
        .on_close(|s: &mut State| {
            s.deleting = false;
        })
        .build(k, &mut made);
    for e in made {
        layer.push(e.chain_on_key_preview_handler(typing.clone()));
    }
    let page = col().w_full().h_full().padding(40.0).gap(20.0).items_start().child(open).child(begin).child(stop);
    kumo_rune::root(page, layer)
}

fn field_text(app: &App<State>, s: &State) -> String {
    let shown = app.at("Type example.com to confirm deletion").and_then(|e| e.text).unwrap_or_default();
    if shown.is_empty() { s.typed.borrow().clone() } else { shown }
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let before_deleted = s.seen_deleted.get();
    let before_deleting = s.seen_deleting.get();
    let open = app.at("Cancel").is_some();
    rule("dialog-shows-when-open", s.flow.is_open() == open, || {
        format!("open is {}, dialog on screen is {open}", s.flow.is_open())
    })?;
    if open {
        let text = field_text(app, s);
        let deleting = app.at("Confirm delete").is_some_and(|e| e.disabled) && s.deleting;
        let _ = deleting;
        if s.deleting {
            rule("deleting-disables-confirm", app.at("Confirm delete").is_some_and(|e| e.disabled), || {
                "Confirm delete is enabled while deleting".into()
            })?;
        } else {
            let want_disabled = text != "example.com";
            rule(
                "confirm-enabled-only-for-matching-name",
                app.at("Confirm delete").is_some_and(|e| e.disabled == want_disabled),
                || {
                    format!(
                        "field shows {text:?}, Confirm delete disabled is {:?}",
                        app.at("Confirm delete").map(|e| e.disabled)
                    )
                },
            )?;
        }
        if matches!(act, Act::Click(_) | Act::SlowClick(_)) {
            match act.clicked() {
                Some("Confirm delete") => {
                    if before_deleting || text != "example.com" {
                        rule("confirm-runs-nothing-while-disabled-or-deleting", s.deleted == before_deleted, || {
                            format!(
                                "deleted went {before_deleted} to {} (deleting {before_deleting}, text {text:?})",
                                s.deleted
                            )
                        })?;
                    } else if app.hit {
                        rule("clicking-confirm-deletes-once", s.deleted == before_deleted + 1, || {
                            format!("deleted went {before_deleted} to {}", s.deleted)
                        })?;
                    }
                }
                Some("Cancel" | "Close") if app.hit && s.action_at.get() - s.opened_at.get() >= 0.2 => {
                    rule("closing-control-closes-the-dialog", !s.flow.is_open(), || "the dialog stays open".into())?;
                }
                _ => {}
            }
        }
        if matches!(act, Act::Key(k) if k == "Enter") && app.had_focus("Confirm delete") {
            if before_deleting || field_text(app, s) != "example.com" {
                rule("enter-confirm-runs-nothing-while-disabled-or-deleting", s.deleted == before_deleted, || {
                    format!("deleted went {before_deleted} to {} while deleting {before_deleting}", s.deleted)
                })?;
            } else {
                rule("enter-on-confirm-deletes-once", s.deleted == before_deleted + 1, || {
                    format!("deleted went {before_deleted} to {}", s.deleted)
                })?;
            }
        }
        if matches!(act, Act::Key(k) if k == "Escape")
            || (app.hit && act.clicked() == Some("Cancel") && s.action_at.get() - s.opened_at.get() >= 0.2)
        {
            rule("escape-or-cancel-closes-the-dialog", !s.flow.is_open(), || "the dialog stays open".into())?;
        }
    } else {
        rule(
            "closed-dialog-has-no-controls",
            app.at("Confirm delete").is_none() && app.at("Cancel").is_none(),
            || "dialog controls stay on screen".into(),
        )?;
    }
    if !app.had("Cancel") && s.flow.is_open() {
        rule(
            "opening-clears-the-field-and-disables-delete",
            app.at("Confirm delete").is_some_and(|e| e.disabled),
            || {
                format!(
                    "field shows {:?}, Confirm delete disabled is {:?}",
                    field_text(app, s),
                    app.at("Confirm delete").map(|e| e.disabled)
                )
            },
        )?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "delete-resource",
        steps: 16,
        init,
        view,
        poll: Some(poll),
        note,
        drags: &[],
        spots: &[
            "Delete Zone",
            "Begin deleting",
            "Stop deleting",
            "Cancel",
            "Close",
            "Confirm delete",
            "Type example.com to confirm deletion",
            "Copy example.com to clipboard",
        ],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Backspace", "Space"],
        texts: &["example.com", "wrong", "example.comx"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
