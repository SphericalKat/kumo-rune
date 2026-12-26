//! The finger swipe that moves a phone sheet.
//!
//! A gesture arena member decides each touch from its first move. It accepts only when the finger
//! moves along the swipe axis and the content under it cannot scroll that way. Otherwise it rejects,
//! so the scroll view or the text under the finger keeps the touch.

use std::cell::Cell;
use std::rc::Rc;

use rune::{
    AnyPressHandler, ArenaDecision, ArenaEvent, ArenaMember, ArenaOutput, ArenaPointerKind, ContactTracker, El,
    ElementInfo, GestureArena, GestureArenaHandler, GesturePhase, RecognizerOutput, StateAccess, Tx, TxHandler,
};
use rune_headless::Lens;

use crate::Ui;
use crate::dialog::SwipeDirection;
use crate::popup::inside;

/// Points a finger moves before a touch is decided. Chromium holds touch moves back until the finger moves 15 points,
/// and Base UI takes its origin from the first move after that.
const TOUCH_SLOP: f32 = 15.0;
/// Points a mouse moves before a drag is decided. Base UI's `MIN_SWIPE_THRESHOLD`.
const MOUSE_SLOP: f32 = 10.0;
/// The mouse rim of a sheet: the top 29 points, the bottom 6 and the sides 6, as Kumo measures it.
const RIM_TOP: f32 = 29.0;
const RIM_EDGE: f32 = 6.0;

/// Makes swipes on parts of a phone sheet move the sheet with `key`.
pub(crate) struct Swipe {
    lens: Lens<Ui>,
    key: String,
    direction: SwipeDirection,
    /// What the last press under the sheet was on.
    press: Rc<Cell<Press>>,
}

impl Swipe {
    pub(crate) fn new(ui: &Ui, key: &str, direction: SwipeDirection) -> Self {
        Self { lens: ui.lens.clone(), key: key.to_owned(), direction, press: Rc::default() }
    }

    /// Puts a finger swipe on `el`. `scroll` is `[offset, max]` of the scroll view that `el` holds, and `[0.0, 0.0]` when it holds none.
    pub(crate) fn claim(&self, el: El, scroll: [f32; 2]) -> El {
        let (direction, press) = (self.direction, Rc::clone(&self.press));
        el.on_any_press_handler(press_read(&self.key, &self.press)).on_gesture_arena_handler_when(
            |_: (f32, f32), touch: bool| touch,
            move |arena: &mut GestureArena| {
                arena.add(SwipeMember::new(direction, scroll, TOUCH_SLOP, Rc::clone(&press)));
            },
            self.handler(),
        )
    }

    /// Puts a mouse drag on the rim of the sheet on `el`: the handle and the edge outside the content. `rect` is the layout rect `[x, y, w, h]` of the sheet.
    pub(crate) fn claim_rim(&self, el: El, rect: [f32; 4]) -> El {
        let direction = self.direction;
        let press = Rc::clone(&self.press);
        el.on_any_press_handler(press_read(&self.key, &self.press)).on_gesture_arena_handler_when(
            move |pos: (f32, f32), touch: bool| !touch && on_rim(pos, rect),
            move |arena: &mut GestureArena| {
                arena.add(SwipeMember::new(direction, [0.0, 0.0], MOUSE_SLOP, Rc::clone(&press)));
            },
            self.handler(),
        )
    }

    fn handler(&self) -> GestureArenaHandler {
        let (direction, lens, key) = (self.direction, self.lens.clone(), self.key.clone());
        GestureArenaHandler::from_erased(move |state: StateAccess<'_>, out: ArenaOutput, tx: &mut Tx| {
            step(&lens, &key, direction, state, out, tx);
        })
    }
}

/// What a press under a sheet landed on, read at the press.
#[derive(Clone, Copy, Default)]
struct Press {
    /// Text under the sheet has a selection, or a text field has a range that is not a caret.
    selecting: bool,
    /// The press is on a slider, whose drag keeps the touch.
    slider: bool,
    /// A horizontal scroller under the press has content past its start edge (a finger moving right can scroll it).
    x_start: bool,
    /// A horizontal scroller under the press can scroll toward its end (a finger moving left).
    x_end: bool,
}

/// Reads at a press what the sheet `key` holds under the press. A swipe on a selection or a slider leaves the sheet still.
fn press_read(key: &str, press: &Rc<Cell<Press>>) -> AnyPressHandler {
    let (key, press) = (key.to_owned(), Rc::clone(press));
    AnyPressHandler::from_erased(move |_s, _button, p, tx| {
        let (key, press) = (key.clone(), Rc::clone(&press));
        let at = [p.window_x, p.window_y];
        tx.read_elements_erased(move |_s, elements, _tx| press.set(read_press(elements, &key, at)));
    })
}

fn read_press(elements: &[ElementInfo], key: &str, at: [f32; 2]) -> Press {
    let under = elements.iter().filter(|e| e.path.split('/').any(|seg| seg.starts_with(key)));
    let mut press = Press {
        selecting: under
            .clone()
            .any(|e| e.selected.as_deref().is_some_and(|t| !t.is_empty()) || e.edit_range.is_some_and(|[a, b]| a != b)),
        slider: elements.iter().any(|e| e.role == "slider" && inside(at, e.rect)),
        x_start: false,
        x_end: false,
    };
    // A horizontal scroller can scroll on if its content reaches past its viewport on that side. Its children are
    // the elements whose path starts with its own path and a slash.
    for scroller in elements.iter().filter(|e| e.scroll_axes[0] && inside(at, e.rect)) {
        let [left, _, width, _] = scroller.rect;
        let inner = format!("{}/", scroller.path);
        let (content_left, content_right) = elements
            .iter()
            .filter(|c| c.path.starts_with(&inner))
            .fold((left, left + width), |(l, r), c| (l.min(c.rect[0]), r.max(c.rect[0] + c.rect[2])));
        press.x_start |= content_left < left - 0.5;
        press.x_end |= content_right > left + width + 0.5;
    }
    press
}

/// Whether a press at `pos` is on the rim of the sheet at `rect`.
fn on_rim(pos: (f32, f32), rect: [f32; 4]) -> bool {
    let (x, y) = (pos.0 - rect[0], pos.1 - rect[1]);
    let [_, _, w, h] = rect;
    (0.0..=w).contains(&x)
        && (0.0..=h).contains(&y)
        && (y < RIM_TOP || y > h - RIM_EDGE || x < RIM_EDGE || x > w - RIM_EDGE)
}

/// Closes on a press on a scrim unless a finger moved the page on it. `moved` is the dialog's cell.
/// The press clears it, so a pan does not swallow the next tap.
pub(crate) fn close_unless_moved(el: El, moved: Option<Rc<Cell<bool>>>, close: TxHandler) -> El {
    let Some(moved) = moved else {
        return el.on_press(close);
    };
    let member_cell = Rc::clone(&moved);
    let press = TxHandler::from_erased(move |s, tx| {
        if !moved.take() {
            close.call(s, tx);
        }
    });
    el.on_gesture_arena_handler_when(
        |_: (f32, f32), touch: bool| touch,
        move |arena: &mut GestureArena| {
            arena.add(ScrimPan { moved: Rc::clone(&member_cell), origin: (0.0, 0.0) });
        },
        GestureArenaHandler::from_erased(|_: StateAccess<'_>, _: ArenaOutput, _: &mut Tx| {}),
    )
    .on_press(press)
}

fn step(lens: &Lens<Ui>, key: &str, direction: SwipeDirection, state: StateAccess<'_>, out: ArenaOutput, tx: &mut Tx) {
    let RecognizerOutput::Pan { phase, total_dx, total_dy, .. } = out.output else {
        return;
    };
    let ui = lens(state);
    match phase {
        GesturePhase::Began => ui.sheet_mut(key).grab(),
        GesturePhase::Moved => {
            ui.sheet_mut(key).pull(travel(direction, total_dx, total_dy), tx.clock());
            tx.animated();
        }
        GesturePhase::Ended => {
            let size = ui.panel_rect(key).map_or(0.0, |r| if is_vertical(direction) { r[3] } else { r[2] });
            ui.sheet_mut(key).release(size, tx.clock());
            tx.animated();
        }
    }
}

#[derive(Clone, Copy, Default)]
enum Touch {
    #[default]
    Idle,
    Armed {
        contact: u64,
    },
    Swiping {
        contact: u64,
        prev: (f32, f32),
    },
    Done,
}

/// Decides one touch on a phone sheet.
struct SwipeMember {
    direction: SwipeDirection,
    scroll: [f32; 2],
    slop: f32,
    origin: (f32, f32),
    touch: Touch,
    press: Rc<Cell<Press>>,
}

impl SwipeMember {
    fn new(direction: SwipeDirection, scroll: [f32; 2], slop: f32, press: Rc<Cell<Press>>) -> Self {
        Self { direction, scroll, slop, origin: (0.0, 0.0), touch: Touch::Idle, press }
    }

    /// Whether the content under the press overflows along the swipe axis.
    fn scrolls_along_axis(&self) -> bool {
        is_vertical(self.direction) && self.scroll[1] > 0.5
    }

    /// Whether the content can scroll when the finger moves `sign` along the swipe axis.
    fn can_scroll(&self, sign: f32) -> bool {
        if !is_vertical(self.direction) {
            return false;
        }
        let [offset, max] = self.scroll;
        if sign > 0.0 { offset > 0.5 } else { offset < max - 0.5 }
    }

    fn decide(&mut self, contact: u64, ev: rune::ArenaPointerEvent, out: &mut Vec<RecognizerOutput>) -> ArenaDecision {
        let (dx, dy) = (ev.pos.0 - self.origin.0, ev.pos.1 - self.origin.1);
        if dx * dx + dy * dy <= self.slop * self.slop {
            return ArenaDecision::Pending;
        }
        let (along, across) = if is_vertical(self.direction) { (dy, dx) } else { (dx, dy) };
        // A slider or a selection keeps the touch, and the sheet stays. While the sheet is pending, Rune does not pass
        // a slider its drag, so the value would not follow the finger.
        let press = self.press.get();
        // A horizontal scroller under the press takes a sideways finger that it can still scroll with.
        let scroller = !is_vertical(self.direction) && if along < 0.0 { press.x_end } else { press.x_start };
        if press.selecting || press.slider || scroller {
            self.touch = Touch::Done;
            return ArenaDecision::Reject;
        }
        if across.abs() > along.abs() || self.can_scroll(along.signum()) {
            self.touch = Touch::Done;
            return ArenaDecision::Reject;
        }
        // Content that can scroll along the axis keeps the travel since the press, so the sheet jumps to the finger.
        // Otherwise the sheet follows from the first move past the slop, as Base UI's drawer does.
        if !self.scrolls_along_axis() {
            self.origin = ev.pos;
        }
        let (dx, dy) = (ev.pos.0 - self.origin.0, ev.pos.1 - self.origin.1);
        self.touch = Touch::Swiping { contact, prev: ev.pos };
        out.push(pan(GesturePhase::Began, ev.pos, (0.0, 0.0), (0.0, 0.0), ev.time, false));
        out.push(pan(GesturePhase::Moved, ev.pos, (dx, dy), (dx, dy), ev.time, false));
        ArenaDecision::Accept
    }
}

impl ArenaMember for SwipeMember {
    fn name(&self) -> &'static str {
        "sheet-swipe"
    }

    fn on_event(
        &mut self,
        event: &ArenaEvent,
        _contacts: &ContactTracker,
        out: &mut Vec<RecognizerOutput>,
    ) -> ArenaDecision {
        let ArenaEvent::Pointer(ev) = *event else {
            return ArenaDecision::Pending;
        };
        match self.touch {
            Touch::Idle if ev.kind == ArenaPointerKind::Down => {
                self.origin = ev.pos;
                self.touch = Touch::Armed { contact: ev.contact_id };
                ArenaDecision::Pending
            }
            Touch::Armed { contact, .. } if ev.contact_id == contact => match ev.kind {
                ArenaPointerKind::Move => self.decide(contact, ev, out),
                ArenaPointerKind::Up | ArenaPointerKind::Cancel => {
                    self.touch = Touch::Done;
                    ArenaDecision::Reject
                }
                ArenaPointerKind::Down => ArenaDecision::Pending,
            },
            Touch::Swiping { contact, prev } if ev.contact_id == contact => match ev.kind {
                ArenaPointerKind::Move => {
                    let total = (ev.pos.0 - self.origin.0, ev.pos.1 - self.origin.1);
                    let step = (ev.pos.0 - prev.0, ev.pos.1 - prev.1);
                    self.touch = Touch::Swiping { contact, prev: ev.pos };
                    out.push(pan(GesturePhase::Moved, ev.pos, step, total, ev.time, false));
                    ArenaDecision::Pending
                }
                ArenaPointerKind::Up | ArenaPointerKind::Cancel => {
                    let total = (ev.pos.0 - self.origin.0, ev.pos.1 - self.origin.1);
                    let cancelled = ev.kind == ArenaPointerKind::Cancel;
                    self.touch = Touch::Done;
                    out.push(pan(GesturePhase::Ended, ev.pos, (0.0, 0.0), total, ev.time, cancelled));
                    ArenaDecision::Pending
                }
                ArenaPointerKind::Down => ArenaDecision::Pending,
            },
            _ => ArenaDecision::Pending,
        }
    }

    fn reset(&mut self) {
        self.touch = Touch::Idle;
    }
}

/// Decides a touch on a scrim. A finger that moves past the slop sets `moved` and rejects, so the
/// press on the scrim does not close the dialog. It pushes no output.
struct ScrimPan {
    moved: Rc<Cell<bool>>,
    origin: (f32, f32),
}

impl ArenaMember for ScrimPan {
    fn name(&self) -> &'static str {
        "scrim-pan"
    }

    fn on_event(&mut self, event: &ArenaEvent, _: &ContactTracker, _: &mut Vec<RecognizerOutput>) -> ArenaDecision {
        let ArenaEvent::Pointer(ev) = *event else {
            return ArenaDecision::Pending;
        };
        match ev.kind {
            ArenaPointerKind::Down => {
                self.origin = ev.pos;
                self.moved.set(false);
                ArenaDecision::Pending
            }
            ArenaPointerKind::Move => {
                let (dx, dy) = (ev.pos.0 - self.origin.0, ev.pos.1 - self.origin.1);
                if dx * dx + dy * dy < TOUCH_SLOP * TOUCH_SLOP {
                    return ArenaDecision::Pending;
                }
                self.moved.set(true);
                ArenaDecision::Reject
            }
            ArenaPointerKind::Up | ArenaPointerKind::Cancel => ArenaDecision::Reject,
        }
    }

    fn reset(&mut self) {}
}

fn pan(
    phase: GesturePhase,
    pos: (f32, f32),
    step: (f32, f32),
    total: (f32, f32),
    time: f64,
    cancelled: bool,
) -> RecognizerOutput {
    RecognizerOutput::Pan { phase, pos, dx: step.0, dy: step.1, total_dx: total.0, total_dy: total.1, time, cancelled }
}

fn is_vertical(direction: SwipeDirection) -> bool {
    matches!(direction, SwipeDirection::Down | SwipeDirection::Up)
}

/// How far a finger moved toward the closing edge. Positive moves toward it.
fn travel(direction: SwipeDirection, dx: f32, dy: f32) -> f32 {
    match direction {
        SwipeDirection::Down => dy,
        SwipeDirection::Up => -dy,
        SwipeDirection::Left => -dx,
        SwipeDirection::Right => dx,
    }
}
