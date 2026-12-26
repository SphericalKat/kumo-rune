//! Code block: a long file scrolls with the wheel, the copy button fades on hover, and the block is a Tab stop.

use std::cell::Cell;

use kumo_rune::{Button, Code, CodeLang, Theme, Ui};
use rune::{BoolHandler, Cx, El, ScrollSpec, Tx, col, el, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    scroll_y: Cell<f32>,
    scroll_max: Cell<f32>,
    before: Cell<(f32, f32)>,
    in_code: Cell<bool>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        scroll_y: Cell::new(0.0),
        scroll_max: Cell::new(0.0),
        before: Cell::new((0.0, 0.0)),
        in_code: Cell::new(false),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    s.before.set((s.scroll_y.get(), s.scroll_max.get()));
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let long = (1..=48)
        .map(|i| format!("const value_{i} = \"a line of code that is long enough to need a scroller {i}\";"))
        .collect::<Vec<_>>()
        .join("\n");
    let code = Code::new(long).lang(CodeLang::TypeScript).show_copy_button(true).copies(&s.ui, "code-copy").build(k);
    let block = el().key("code-block").w_full().shrink_by(0.0).child(code);
    let scroller = col()
        .key("code-view")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .padding(20.0)
        .gap(12.0)
        .on_scroll_offset_state(|s: &mut State, pos, _tx| {
            s.scroll_y.set(pos.offset[1]);
            s.scroll_max.set(pos.max[1]);
        })
        .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, _| {
            if let Some(state) = s.cast::<State>() {
                state.in_code.set(inside);
            }
        }))
        .child(row().gap(12.0).child(Button::new("Away").build(k)))
        .child(block);
    kumo_rune::root(scroller, Vec::new())
}

fn copy_opacity(app: &App<State>) -> Option<(f32, String)> {
    let elements = app.rt.elements();
    let block = elements.iter().find(|e| e.key.as_deref() == Some("code-block"))?;
    let container_path = format!("{}/#0", block.path);
    let container = elements.iter().position(|e| e.path == container_path)?;
    let button = elements.iter().position(|e| {
        e.role == "button" && (e.label.as_deref() == Some("Copy") || e.accessible_name.as_deref() == Some("Copy"))
    })?;
    let mut at = elements[button].parent?;
    while at != container {
        let parent = elements[at].parent?;
        if parent == container {
            return Some((elements[at].opacity, elements[at].path.clone()));
        }
        at = parent;
    }
    None
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    // code-highlighted.tsx:121: the copy button sits at opacity 0 and fades in on hover of the block.
    if let Act::Move(spot) | Act::Click(spot) | Act::SlowClick(spot) = act {
        if spot.as_str() == "code-view" {
            let found = copy_opacity(app);
            let opacity = found.as_ref().map_or(0.0, |f| f.0);
            rule("copy-button-shows-on-hover", opacity > 0.9, || {
                format!("copy button opacity {opacity:.2} at {found:?}")
            })?;
        }
        if spot.as_str() == "Away" && !app.had_focus("Copy") && !app.is_focused("Copy") {
            // Under keyboard focus the copy button stays visible (DECISIONS.md, "Code copy button").
            let found = copy_opacity(app);
            let opacity = found.as_ref().map_or(0.0, |f| f.0);
            rule("copy-button-hides-when-the-pointer-leaves", opacity < 0.05, || {
                format!("copy button opacity {opacity:.2} at {found:?}")
            })?;
        }
    }
    // code-highlighted.tsx:98: the scrolling code block is a Tab stop, with the browser's outline.
    if matches!(act, Act::Key(key) if key == "Tab") && app.had_focus("Away") {
        let name = app.focus().and_then(|e| e.accessible_name.or(e.label).or(e.key));
        rule("code-block-is-a-tab-stop", name.as_deref() == Some("Code"), || {
            format!("after Away, focus is {name:?}, want Code")
        })?;
    }
    // b189439: a long file scrolls down with the wheel while the pointer is over it.
    if let Act::Wheel(dy) = act
        && s.in_code.get()
    {
        let (before, max) = s.before.get();
        let y = s.scroll_y.get();
        let was_y = app.had_element("code-block").map(|e| e.rect[1]);
        let now_y = app.at("code-block").map(|e| e.rect[1]);
        let moved = was_y.zip(now_y).map_or(0.0, |(was, now)| was - now);
        // In Rune a positive wheel delta scrolls up (offset falls); a negative one scrolls down.
        let ok = if *dy < 0.0 {
            y > before + 0.5 || moved > 0.5 || (max > 0.0 && before >= max - 0.5)
        } else {
            y < before - 0.5 || moved < -0.5 || before <= 0.5
        };
        rule("long-code-scrolls-with-the-wheel", ok, || {
            format!(
                "wheel {dy} left the offset at {y:.1} (was {before:.1}, max {max:.1}); block y {was_y:?} to {now_y:?}"
            )
        })?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "code",
        steps: 10,
        init,
        view,
        poll: Some(poll),
        key_capture: None,
        keep: Some(|s| {
            let (y, max, before, inside) = (s.scroll_y.get(), s.scroll_max.get(), s.before.get(), s.in_code.get());
            Box::new(move |s| {
                s.scroll_y.set(y);
                s.scroll_max.set(max);
                s.before.set(before);
                s.in_code.set(inside);
            })
        }),
        note,
        drags: &[],
        spots: &["Away", "code-view"],
        keys: &["Tab", "BackTab"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[180.0, -180.0],
        check,
    }
}
