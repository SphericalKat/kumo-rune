use std::cell::{Cell, RefCell};

use kumo_rune::{Button, Dialog, Popover, Theme, Tooltip, Ui};
use rune::{BoolHandler, Cx, El, Key, KeyEvent, KeyHandler, ScrollSpec, Tx, col, el, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    dialog: bool,
    last_spot: RefCell<Option<String>>,
    prev_spot: RefCell<Option<String>>,
    /// Whether the hover panel was pressed open or has had the focus. Kumo then keeps it when its button scrolls out of
    /// sight.
    entered: Cell<bool>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        dialog: false,
        last_spot: RefCell::new(None),
        prev_spot: RefCell::new(None),
        entered: Cell::new(false),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    *s.prev_spot.borrow_mut() = s.last_spot.borrow().clone();
}

fn watching(spot: &'static str) -> BoolHandler {
    BoolHandler::from_erased(move |s, on, _| {
        let s = s.downcast::<State>();
        let mut cur = s.last_spot.borrow_mut();
        if on {
            *cur = Some(spot.to_owned());
        } else if cur.as_deref() == Some(spot) {
            *cur = None;
        }
    })
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let open = Button::new("Open")
        .with(|e| e.on_hover_change_handler(watching("Open")))
        .on_press(|s: &mut State| s.dialog = true)
        .build(k);
    let page_trigger = Button::new("Page tip")
        .with(|e| {
            e.on_hover_change_handler(watching("Page tip")).chain_on_key_handler(KeyHandler::from_erased(
                |s, ev: &KeyEvent, _: &mut Tx| {
                    if ev.key == Key::PageDown {
                        s.downcast::<State>().dialog = true;
                        true
                    } else {
                        false
                    }
                },
            ))
        })
        .build(k);
    let page_tip = Tooltip::new(&s.ui, "page-tip", "Help page").delay(0.05).build(page_trigger, k, &mut layer);
    let tip_one = Tooltip::new(&s.ui, "tip-one", "Help one").delay(0.05).build(
        Button::new("Tip one").with(|e| e.on_hover_change_handler(watching("Tip one"))).build(k),
        k,
        &mut layer,
    );
    let tip_two = Tooltip::new(&s.ui, "tip-two", "Help two").delay(0.05).build(
        Button::new("Tip two").with(|e| e.on_hover_change_handler(watching("Tip two"))).build(k),
        k,
        &mut layer,
    );
    let hover = Popover::new(&s.ui, "hover", false)
        .title("Hover panel")
        .content(
            Button::new("Inside hover")
                .with(|e| {
                    let entered = |s: rune::StateAccess<'_>, on: bool, _: &mut Tx| {
                        if on {
                            s.downcast::<State>().entered.set(true);
                        }
                    };
                    e.on_hover_change_handler(watching("Inside hover"))
                        .chain_on_focus_change_handler(BoolHandler::from_erased(entered))
                })
                .build(k),
        )
        .open_on_hover(0.05)
        .build(
            Button::new("Hover")
                .with(|e| {
                    let pressed = |s: rune::StateAccess<'_>, on: bool, tx: &mut Tx| {
                        if on && !tx.focus_visible() {
                            s.downcast::<State>().entered.set(true);
                        }
                    };
                    e.on_hover_change_handler(watching("Hover"))
                        .chain_on_focus_change_handler(BoolHandler::from_erased(pressed))
                })
                .build(k),
            k,
            &mut layer,
        );
    let scroll = col()
        .key("scroll")
        .w(380.0)
        .h(140.0)
        .scroll(ScrollSpec::default())
        .child(el().h(55.0))
        .child(row().gap(12.0).child(tip_one).child(tip_two).child(hover))
        .on_hover_change_handler(watching("scroll"))
        .child(el().h(300.0));
    let page = col()
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(20.0)
        .items_start()
        .child(row().gap(12.0).child(page_tip).child(open))
        .child(scroll);
    Dialog::new("dialog", "Page dialog", s.dialog)
        .text("Dialog body")
        .action(
            Button::new("Done")
                .with(|e| e.on_hover_change_handler(watching("Done")))
                .on_press(|s: &mut State| s.dialog = false),
        )
        .on_close(|s: &mut State| s.dialog = false)
        .ui(&s.ui)
        .build(k, &mut layer);
    kumo_rune::root(page, layer)
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let dialog_shown = app.at("Dialog body").is_some();
    rule("dialog-shows-when-open", s.dialog == dialog_shown, || {
        format!("open is {}, dialog on screen is {dialog_shown}", s.dialog)
    })?;
    let tips = ["Help one", "Help two", "Help page"].into_iter().filter(|t| app.at(t).is_some()).count();
    rule("only-one-tooltip-at-a-time", tips <= 1, || format!("{tips} tooltips are on screen"))?;
    let visible = |spot: &str| {
        let Some(e) = app.at(spot) else { return false };
        let [x, y, w, h] = e.rect;
        let win = x < 600.0 && y < 500.0 && x + w > 0.0 && y + h > 0.0;
        if matches!(spot, "Tip one" | "Tip two" | "Hover") {
            let Some(sc) = app.at("scroll") else { return false };
            let [sx, sy, sw, sh] = sc.rect;
            let (l, t) = (x.max(sx), y.max(sy));
            let (r, b) = ((x + w).min(sx + sw), (y + h).min(sy + sh));
            win && r - l > 1.0 && b - t > 1.0 && b > 0.0 && t < 500.0
        } else {
            win
        }
    };
    let reachable = |spot: &str| {
        let Some(e) = app.at(spot) else { return false };
        let (cx, cy) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
        if !(0.0..600.0).contains(&cx) || !(0.0..500.0).contains(&cy) {
            return false;
        }
        if matches!(spot, "Tip one" | "Tip two" | "Hover") {
            app.at("scroll").is_some_and(|sc| {
                let s = sc.rect;
                cx >= s[0] && cx <= s[0] + s[2] && cy >= s[1] && cy <= s[1] + s[3]
            })
        } else {
            true
        }
    };
    if app.at("Help one").is_some() {
        rule("help-one-needs-a-visible-trigger", visible("Tip one"), || "Tip one is scrolled or hidden".into())?;
    }
    if app.at("Help two").is_some() {
        rule("help-two-needs-a-visible-trigger", visible("Tip two"), || "Tip two is scrolled or hidden".into())?;
    }
    if app.at("Help page").is_some() {
        rule("help-page-needs-its-trigger", visible("Page tip"), || "Page tip is hidden".into())?;
    }
    if app.at("Inside hover").is_none() {
        s.entered.set(false);
    } else if !s.entered.get() {
        rule("hover-panel-needs-a-visible-trigger", visible("Hover"), || "Hover is scrolled or hidden".into())?;
    }
    if s.dialog {
        rule("page-tooltips-stay-below-the-dialog", app.at("Help page").is_none(), || "Help page is open".into())?;
        rule(
            "scrolled-tooltips-stay-below-the-dialog",
            app.at("Help one").is_none() && app.at("Help two").is_none(),
            || "a tooltip from the page is open".into(),
        )?;
        rule("hover-panel-stays-below-the-dialog", app.at("Inside hover").is_none_or(|e| e.inert), || {
            "the page hover panel is open and still active".into()
        })?;
    }
    let over = |spot: &str, (x, y): (f32, f32)| {
        app.at(spot).is_some_and(|e| {
            x >= e.rect[0] && x <= e.rect[0] + e.rect[2] && y >= e.rect[1] && y <= e.rect[1] + e.rect[3]
        })
    };
    let prev_spot = s.prev_spot.borrow().clone();
    let came_from_outside = |spot: &str| prev_spot.as_deref() != Some(spot);
    if matches!(act, Act::Move(spot) if spot == "Hover")
        && app.hit
        && reachable("Hover")
        && !s.dialog
        && !app.lately_modal()
        && came_from_outside("Hover")
    {
        rule("hovering-opens-the-panel", app.at("Inside hover").is_some(), || "the hover panel stayed closed".into())?;
    }
    let on_hover = app.rt.pointer().is_some_and(|p| over("Hover", p));
    if matches!(act, Act::Move(spot) if spot != "Hover" && spot != "Inside hover") && app.hit && !on_hover {
        rule("leaving-closes-the-hover-panel", app.at("Inside hover").is_none(), || {
            "the hover panel stays after the pointer left".into()
        })?;
    }
    if matches!(act, Act::Move(spot) if spot == "Tip one")
        && app.hit
        && reachable("Tip one")
        // Kumo opens no tooltip under a backdrop that is leaving until the pointer moves again.
        && !s.dialog
        && !app.lately_modal()
        && came_from_outside("Tip one")
    {
        rule("hovering-opens-the-tooltip", app.at("Help one").is_some(), || "Help one stayed closed".into())?;
    }
    if matches!(act, Act::Move(spot) if spot == "Tip two")
        && app.hit
        && reachable("Tip two")
        // Kumo opens no tooltip under a backdrop that is leaving until the pointer moves again.
        && !s.dialog
        && !app.lately_modal()
        && came_from_outside("Tip two")
    {
        rule(
            "the-next-tooltip-replaces-the-first",
            app.at("Help two").is_some() && app.at("Help one").is_none(),
            || format!("Help one {}, Help two {}", app.at("Help one").is_some(), app.at("Help two").is_some()),
        )?;
    }
    if matches!(act, Act::Key(k) if k == "Tab") && app.is_focused("Page tip") && !s.dialog {
        rule("focus-opens-the-tooltip", app.at("Help page").is_some(), || "Help page stayed closed".into())?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "tooltip",
        steps: 12,
        init,
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note,
        drags: &[],
        spots: &["Page tip", "Open", "Tip one", "Tip two", "Hover", "Inside hover", "Done", "Close", "scroll"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "PageDown"],
        texts: &[],
        pastes: &[],
        waits: &[200, 800],
        wheels: &[200.0, -200.0],
        check,
    }
}
