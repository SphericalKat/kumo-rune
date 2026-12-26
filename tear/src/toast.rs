use std::cell::Cell;

use kumo_rune::{Button, Theme, Toast, Ui, root, toasts};
use rune::{Cx, El, ElementInfo, Key, KeyEvent, KeyHandler, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    added: u32,
    pending: Cell<Option<(f64, usize)>>,
    dismiss_pressed: Cell<bool>,
    seen_dismiss: Cell<bool>,
    /// Whether the pointer went on to a toast that was there, and toasts have been there since.
    reached: Cell<bool>,
    /// Whether the last step was an F6 that went to the toasts.
    by_f6: Cell<bool>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        added: 0,
        pending: Cell::new(None),
        dismiss_pressed: Cell::new(false),
        seen_dismiss: Cell::new(false),
        reached: Cell::new(false),
        by_f6: Cell::new(false),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    s.seen_dismiss.set(s.dismiss_pressed.replace(false));
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let add = Button::new("Add").on_press(|s: &mut State, tx: &mut Tx| {
        s.added += 1;
        s.ui.toast(Toast::new(format!("Toast {}", s.added)).seconds(Some(3.0)), tx);
    });
    let copy = kumo_rune::ClipboardText::new(&s.ui, "clip", "hello").build(k, &mut layer);
    toasts(&s.ui, k, &mut layer);
    let page = col().w_full().h_full().padding(40.0).gap(40.0).items_start().child(add.build(k)).child(copy);
    root(page, layer).chain_on_key_preview_handler(KeyHandler::from_erased(|s, ev: &KeyEvent, tx: &mut Tx| {
        let s = s.downcast::<State>();
        let in_toast = tx.focused_path().is_some_and(|p| p.contains("/toast-"));
        let on_surface = tx.focused_path().is_some_and(|p| p.contains("/toast-") && p.contains("/surface/"));
        if (ev.key == Key::Escape && in_toast) || (ev.key == Key::Enter && on_surface) {
            s.dismiss_pressed.set(true);
        }
        false
    }))
}

fn name(e: &ElementInfo) -> Option<&str> {
    e.accessible_name.as_deref().or(e.label.as_deref()).or(e.text.as_deref())
}

fn is_toast(e: &ElementInfo) -> bool {
    e.role == "dialog" && !e.exiting && e.opacity > 0.1 && name(e).is_some_and(|n| n.starts_with("Toast "))
}

fn visible(elements: &[ElementInfo]) -> usize {
    elements.iter().filter(|e| is_toast(e)).count()
}

pub fn contains(r: [f32; 4], p: (f32, f32)) -> bool {
    p.0 >= r[0] && p.0 <= r[0] + r[2] && p.1 >= r[1] && p.1 <= r[1] + r[3]
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let elements = app.rt.elements();
    let now = visible(&elements);
    let before = visible(app.before_elements());
    let dismiss_before = s.seen_dismiss.get();
    rule("three-toasts-at-most", now <= 3, || format!("{now} toasts are visible"))?;
    if let Some((at, count)) = s.pending.get()
        && let Act::Wait(ms) = act
        && *ms >= 1000
    {
        rule("dismissed-toast-goes-away", now < count, || {
            format!("{now} toasts remain, {count} before the dismissal (at {at:.2}s, now {:.2}s)", app.clock())
        })?;
        s.pending.set(None);
    } else if s.pending.get().is_some() && !matches!(act, Act::Wait(_)) {
        s.pending.set(None);
    }
    if matches!(act, Act::Wait(ms) if *ms >= 1000) && dismiss_before && before > 0 {
        rule("dismissed-toast-goes-away", now < before, || {
            format!("{now} of {before} toasts remain after a dismissal")
        })?;
    }
    let p = app.rt.pointer().unwrap_or((-1.0, -1.0));
    let any = |e: &ElementInfo| e.key.as_deref().is_some_and(|k| k.starts_with("toast-")) && !e.exiting && !e.inert;
    let over = |list: &[ElementInfo]| list.iter().any(|e| any(e) && contains(e.rect, p));
    // A toast that comes in under a resting pointer is not held, live Kumo.
    let hovered = s.reached.get() && over(app.before_elements());
    if matches!(act, Act::Move(_) | Act::Click(_) | Act::SlowClick(_)) {
        s.reached.set(over(app.before_elements()) || over(&elements));
    }
    if !elements.iter().any(any) {
        s.reached.set(false);
    }
    let focused_toast = || {
        app.before_elements().iter().any(|e| {
            e.focused
                && e.focus_visible
                && name(e).is_some_and(|n| n == "Close" || n.starts_with("Toast ") || n == "Notifications")
        })
    };
    if let Act::Wait(ms) = act
        && *ms >= 4000
    {
        if dismiss_before {
            // The rule above has looked at this.
        } else if !hovered
            && !focused_toast()
            && app.before_elements().iter().any(|e| e.focused && e.path.contains("kumo-toasts"))
        {
            // A click on a toast that the keyboard had reached keeps it, a click alone does not. Live Kumo. The focus
            // does not tell which it was.
        } else if hovered || focused_toast() {
            let names = |list: &[ElementInfo]| -> Vec<String> {
                list.iter().filter(|e| is_toast(e)).filter_map(|e| name(e).map(str::to_owned)).collect()
            };
            let (was, is) = (names(app.before_elements()), names(&elements));
            let left: Vec<&String> = was.iter().filter(|n| !is.contains(n)).collect();
            // An action that was cut short may have closed one of them just before.
            rule("held-toasts-stay", left.len() <= usize::from(app.cut_in()), || {
                format!(
                    "{left:?} left during the wait, {} to {} (hovered {hovered}, focused {})",
                    was.len(),
                    is.len(),
                    focused_toast()
                )
            })?;
        } else {
            // Whether the toast or the pointer came first cannot be told while both move.
            let unclear = over(app.before_elements());
            rule("toasts-go-away", now == 0 || unclear, || format!("{now} toasts stay after 4 seconds"))?;
        }
    }
    if matches!(act, Act::Key(k) if k == "Escape") {
        let on_toast =
            app.before_elements().iter().any(|e| e.focused && name(e).is_some_and(|n| n.starts_with("Toast ")));
        if on_toast && before > 0 {
            s.pending.set(Some((app.clock(), before)));
        }
    }
    if app.hit && matches!(act, Act::Click(_) | Act::SlowClick(_)) && act.clicked() == Some("Close") && before > 0 {
        s.pending.set(Some((app.clock(), before)));
    }
    if matches!(act, Act::Key(k) if k == "F6") && before > 0 && now > 0 {
        let inside = |e: &ElementInfo| e.focused && e.path.contains("kumo-toasts");
        let (was, is) = (app.before_elements().iter().any(inside), elements.iter().any(inside));
        // Without an F6 that brought the focus here, Base UI has no place to go back to, `ToastViewport.js`.
        rule("f6-goes-to-the-toasts-and-back", if was { !is || !s.by_f6.get() } else { is }, || {
            format!("focus was {} the toasts and stays there", if was { "in" } else { "outside" })
        })?;
        s.by_f6.set(!was);
    } else {
        s.by_f6.set(false);
    }
    if app.hit && act.clicked() == Some("Copy to clipboard") {
        rule("copy-copies", app.copied.as_deref() == Some("hello"), || format!("clipboard got {:?}", app.copied))?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "toasts",
        steps: 14,
        init,
        view,
        poll: Some(poll),
        key_capture: Some(|s, ev, tx| s.ui.key_capture(ev, tx)),
        keep: None,
        note,
        drags: &[],
        spots: &["Add", "Copy to clipboard", "Close", "Toast 1", "Toast 2", "Toast 3", "Toast 4", "Toast 5", "Toast 6"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Space", "F6"],
        texts: &[],
        pastes: &[],
        waits: &[1000, 4000],
        wheels: &[],
        check,
    }
}
