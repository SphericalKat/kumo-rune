use kumo_rune::{Button, Dialog, LayerDialog, LayerDialogAction, Text, Theme, Ui};
use rune::{Cx, El, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    outer: bool,
    inner: bool,
}

fn init() -> State {
    State { ui: Ui::new(|s: &mut State| &mut s.ui), outer: false, inner: false }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let open = Button::new("Open layers").on_press(|s: &mut State| s.outer = true).build(k);
    let body = col()
        .gap(12.0)
        .child(Text::new("Outer body").build(k))
        .child(Button::new("Open inner").on_press(|s: &mut State| s.inner = true).build(k));
    LayerDialog::new(&s.ui, "outer", "Outer layers", body, s.outer)
        .dismiss_label("Close outer")
        .action(LayerDialogAction::new("Outer done").on_press(|s: &mut State| s.outer = false))
        .on_close(|s: &mut State| s.outer = false)
        .build(k, &mut layer);
    Dialog::new("inner", "Inner dialog", s.inner)
        .text("Inner body")
        .action(Button::new("Inner done").on_press(|s: &mut State| s.inner = false))
        .on_close(|s: &mut State| s.inner = false)
        .ui(&s.ui)
        .build(k, &mut layer);
    let page =
        col().w_full().h_full().padding(40.0).gap(20.0).items_start().child(open).child(Text::new("Page").build(k));
    kumo_rune::root(page, layer)
}

fn focused_name(app: &App<State>) -> Option<String> {
    app.focus().and_then(|e| e.accessible_name.or(e.label).or(e.text))
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let outer_shown = app.at("Outer body").is_some();
    let inner_shown = app.at("Inner body").is_some();
    rule("outer-shows-when-open", s.outer == outer_shown, || {
        format!("outer is {}, on screen is {outer_shown}", s.outer)
    })?;
    rule("inner-shows-when-open", s.inner == inner_shown, || {
        format!("inner is {}, on screen is {inner_shown}", s.inner)
    })?;
    rule("inner-lives-in-outer", !s.inner || s.outer, || "inner is open without outer".into())?;
    let focus = focused_name(app);
    if matches!(act, Act::Key(k) if k == "Tab" || k == "BackTab") {
        if s.outer {
            rule("tab-keeps-focus-in-a-dialog", app.focus().is_some(), || "nothing has focus".into())?;
        }
        if s.inner {
            rule(
                "tab-stays-in-the-top-dialog",
                !matches!(
                    focus.as_deref(),
                    Some("Open layers" | "Open inner" | "Close outer" | "Outer done" | "Outer layers")
                ),
                || format!("focus went to {focus:?}"),
            )?;
        } else if s.outer {
            rule(
                "tab-stays-in-the-outer-dialog",
                focus.as_deref() != Some("Open layers")
                    && !matches!(focus.as_deref(), Some("Close" | "Inner done" | "Inner dialog")),
                || format!("focus went to {focus:?}"),
            )?;
        }
    }
    if matches!(act, Act::Key(k) if k == "Escape") {
        if app.had("Inner body") {
            rule("escape-closes-only-the-inner-dialog", !s.inner && s.outer && app.at("Outer body").is_some(), || {
                format!("inner is {}, outer is {}", s.inner, s.outer)
            })?;
            rule("inner-close-returns-focus-to-its-opener", focus.as_deref() == Some("Open inner"), || {
                format!("focus is on {focus:?}")
            })?;
        } else if app.had("Outer body") {
            rule("escape-closes-the-outer-dialog", !s.outer && app.at("Outer body").is_none(), || {
                "the outer dialog stays open".into()
            })?;
            rule("outer-close-returns-focus-to-its-opener", focus.as_deref() == Some("Open layers"), || {
                format!("focus is on {focus:?}")
            })?;
        }
    }
    if app.hit && act.clicked() == Some("Open layers") && !app.had("Outer body") {
        rule("opening-shows-the-outer-dialog", s.outer, || "the outer dialog stayed closed".into())?;
    }
    // The backdrop of a closing Dialog still takes the clicks, in Kumo too.
    let covered = app.before_elements().iter().any(|e| e.key.as_deref() == Some("inner-scrim"));
    if app.hit && act.clicked() == Some("Open inner") && !app.had("Inner body") && !covered {
        rule("opening-shows-the-inner-dialog", s.inner && s.outer, || {
            format!("inner is {}, outer is {}", s.inner, s.outer)
        })?;
    }
    if app.hit && act.clicked() == Some("Inner done") && app.had("Inner body") {
        rule("inner-action-closes-the-inner-dialog", !s.inner && s.outer, || {
            format!("inner is {}, outer is {}", s.inner, s.outer)
        })?;
    }
    if app.hit && act.clicked() == Some("Outer done") && app.had("Outer body") && !covered {
        rule("outer-action-closes-the-outer-dialog", !s.outer, || "the outer dialog stays open".into())?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "layer-dialogs",
        steps: 12,
        init,
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note: |_| {},
        drags: &[],
        spots: &["Open layers", "Open inner", "Outer done", "Close outer", "Inner done", "Close"],
        keys: &["Tab", "BackTab", "Enter", "Escape"],
        texts: &[],
        pastes: &[],
        waits: &[200],
        wheels: &[],
        check,
    }
}
