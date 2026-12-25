use kumo_rune::{Button, Dialog, Popover, Theme, Tooltip, Ui};
use rune::{Cx, El, ElementInfo, Key, KeyEvent, KeyHandler, ScrollSpec, Tx, col, el, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    dialog: bool,
}

fn init() -> State {
    State { ui: Ui::new(|s: &mut State| &mut s.ui), dialog: false }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn on_screen(e: &ElementInfo) -> bool {
    e.visible[2] > 0.5 && e.visible[3] > 0.5
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let mut layer = Vec::new();
    let open = Button::new("Open").on_press(|s: &mut State| s.dialog = true).build(k);
    let page_trigger = Button::new("Page tip")
        .with(|e| {
            e.chain_on_key_handler(KeyHandler::from_erased(|mut s, ev: &KeyEvent, _: &mut Tx| {
                if ev.key == Key::PageDown {
                    s.downcast::<State>().dialog = true;
                    true
                } else {
                    false
                }
            }))
        })
        .build(k);
    let page_tip = Tooltip::new(&s.ui, "page-tip", "Help page").delay(0.05).build(page_trigger, k, &mut layer);
    let tip_one =
        Tooltip::new(&s.ui, "tip-one", "Help one").delay(0.05).build(Button::new("Tip one").build(k), k, &mut layer);
    let tip_two =
        Tooltip::new(&s.ui, "tip-two", "Help two").delay(0.05).build(Button::new("Tip two").build(k), k, &mut layer);
    let hover = Popover::new(&s.ui, "hover", false)
        .title("Hover panel")
        .content(Button::new("Inside hover").build(k))
        .open_on_hover(0.05)
        .build(Button::new("Hover").build(k), k, &mut layer);
    let scroll = col()
        .key("scroll")
        .w(380.0)
        .h(140.0)
        .scroll(ScrollSpec::default())
        .child(el().h(55.0))
        .child(row().gap(12.0).child(tip_one).child(tip_two).child(hover))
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
        .action(Button::new("Done").on_press(|s: &mut State| s.dialog = false))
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
    let visible = |spot: &str| app.at(spot).is_some_and(|e| on_screen(&e));
    if app.at("Help one").is_some() {
        rule("help-one-needs-a-visible-trigger", visible("Tip one"), || "Tip one is scrolled or hidden".into())?;
    }
    if app.at("Help two").is_some() {
        rule("help-two-needs-a-visible-trigger", visible("Tip two"), || "Tip two is scrolled or hidden".into())?;
    }
    if app.at("Help page").is_some() {
        rule("help-page-needs-its-trigger", visible("Page tip"), || "Page tip is hidden".into())?;
    }
    if app.at("Inside hover").is_some() {
        rule("hover-panel-needs-a-visible-trigger", visible("Hover"), || "Hover is scrolled or hidden".into())?;
    }
    if s.dialog {
        rule("page-tooltips-stay-below-the-dialog", app.at("Help page").is_none(), || "Help page is open".into())?;
        rule(
            "scrolled-tooltips-stay-below-the-dialog",
            app.at("Help one").is_none() && app.at("Help two").is_none(),
            || "a tooltip from the page is open".into(),
        )?;
        rule("hover-panel-stays-below-the-dialog", app.at("Inside hover").is_none(), || {
            "the page hover panel is open".into()
        })?;
    }
    if matches!(act, Act::Move(spot) if spot == "Hover") && app.hit && visible("Hover") && !s.dialog {
        rule("hovering-opens-the-panel", app.at("Inside hover").is_some(), || "the hover panel stayed closed".into())?;
    }
    if matches!(act, Act::Move(spot) if spot != "Hover" && spot != "Inside hover") && app.hit {
        rule("leaving-closes-the-hover-panel", app.at("Inside hover").is_none(), || {
            "the hover panel stays after the pointer left".into()
        })?;
    }
    if matches!(act, Act::Move(spot) if spot == "Tip one") && app.hit {
        rule("hovering-opens-the-tooltip", app.at("Help one").is_some(), || "Help one stayed closed".into())?;
    }
    if matches!(act, Act::Move(spot) if spot == "Tip two") && app.hit {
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
        spots: &["Page tip", "Open", "Tip one", "Tip two", "Hover", "Inside hover", "Done", "Close", "scroll"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "PageDown"],
        texts: &[],
        pastes: &[],
        waits: &[200, 800],
        wheels: &[200.0, -200.0],
        check,
    }
}
