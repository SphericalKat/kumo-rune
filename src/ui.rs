use std::collections::{HashMap, HashSet};

use rune::{StateAccess, Tx};
use rune_headless::Lens;

use crate::toast::{Toast, ToastItem};

/// What the library remembers for one window: the open tooltip, the toasts and the last copy.
///
/// Keep one in your state, and forward the window's poll hook to it.
///
/// ```
/// # use kumo_rune::{Toast, Ui};
/// # use rune::Tx;
/// struct App { ui: Ui }
/// fn init() -> App { App { ui: Ui::new(|s: &mut App| &mut s.ui) } }
/// fn poll(s: &mut App, clock: f64, tx: &mut Tx) -> bool { s.ui.poll(clock, tx) }
/// fn save(s: &mut App, tx: &mut Tx) { s.ui.toast(Toast::new("Saved"), tx); }
/// ```
pub struct Ui {
    pub(crate) lens: Lens<Ui>,
    tips: TipState,
    pop_hover: HashMap<String, PopHover>,
    invisible: HashSet<String>,
    pub(crate) copied: Option<(String, f64)>,
    pub(crate) arrows: HashMap<String, Arrow>,
    pub(crate) origins: HashMap<String, [f32; 2]>,
    pub(crate) sides: HashMap<String, rune::Side>,
    pub(crate) window: Option<[f32; 4]>,
    pub(crate) toasts: Vec<ToastItem>,
    pub(crate) toast_count: u64,
    pub(crate) toasts_open: bool,
    /// Folds that are closing, and when each is shut.
    folding: HashMap<String, f64>,
}

#[derive(Default)]
struct TipState {
    open: Option<(String, bool)>,
    hover: Option<String>,
    pending: Option<(String, f64)>,
    closing: Option<(String, f64)>,
    group_until: f64,
}

#[derive(Default)]
struct PopHover {
    hovered: bool,
    open: bool,
    delay: f64,
    due_open: Option<f64>,
    due_close: Option<f64>,
}

/// How long a hover-opened popover waits for the pointer to cross the gap.
const HOVER_BRIDGE: f64 = 0.08;
/// How long adjacent tooltips skip their open delay after one closes.
const GROUP_RESET: f64 = 0.4;

/// Where a popup landed beside its trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arrow {
    pub side: rune::Side,
    /// The trigger's centre, along the popup's edge.
    pub along: f32,
}

const COPIED_SECS: f64 = 1.5;

impl Ui {
    /// `access` reaches this value in your state.
    pub fn new<S: 'static>(access: impl for<'a> Fn(&'a mut S) -> &'a mut Ui + 'static) -> Ui {
        Ui {
            lens: std::rc::Rc::new(pin(move |s| access(s.downcast::<S>()))),
            tips: TipState::default(),
            pop_hover: HashMap::new(),
            invisible: HashSet::new(),
            copied: None,
            arrows: HashMap::new(),
            origins: HashMap::new(),
            sides: HashMap::new(),
            window: None,
            toasts: Vec::new(),
            toast_count: 0,
            toasts_open: false,
            folding: HashMap::new(),
        }
    }

    /// Call this from the app's poll hook. It returns whether the view must be built again.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let mut changed = self.tick(clock, tx);
        let before = self.toasts.len();
        if !self.toasts_open {
            self.toasts.retain(|t| t.due.is_none_or(|due| due > clock));
        }
        changed |= self.toasts.len() != before;
        if self.copied.as_ref().is_some_and(|(_, until)| *until <= clock) {
            self.copied = None;
            changed = true;
        }
        let folds = self.folding.len();
        self.folding.retain(|_, shut| *shut > clock);
        changed |= self.folding.len() != folds;
        self.wake(tx);
        changed
    }

    /// Shows a toast. The three newest show at once.
    pub fn toast(&mut self, toast: Toast, tx: &mut Tx) {
        self.toast_count += 1;
        let due = toast.seconds.map(|s| tx.clock() + s);
        self.toasts.push(ToastItem { id: self.toast_count, due, toast });
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
        self.wake(tx);
    }

    pub(crate) fn dismiss(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
        if self.toasts.is_empty() {
            self.toasts_open = false;
        }
    }

    /// Spreads the stack and holds its timers, or folds it and starts them again.
    pub(crate) fn hold_toasts(&mut self, open: bool, tx: &mut Tx) {
        self.toasts_open = open && !self.toasts.is_empty();
        if !open {
            for t in &mut self.toasts {
                t.due = t.toast.seconds.map(|s| tx.clock() + s);
            }
        }
        self.wake(tx);
    }

    pub(crate) fn copy(&mut self, key: &str, text: &str, tx: &mut Tx) {
        tx.copy(text);
        self.copied = Some((key.to_owned(), tx.clock() + COPIED_SECS));
        self.wake(tx);
    }

    pub(crate) fn is_copied(&self, key: &str) -> bool {
        self.copied.as_ref().is_some_and(|(k, _)| k == key)
    }

    /// Keeps the content of a fold in the layout until its height reaches zero.
    pub(crate) fn fold(&mut self, key: &str, open: bool, seconds: f32, tx: &mut Tx) {
        if open {
            self.folding.remove(key);
        } else {
            self.folding.insert(key.to_owned(), tx.clock() + f64::from(seconds));
            self.wake(tx);
        }
    }

    pub(crate) fn is_folding(&self, key: &str) -> bool {
        self.folding.contains_key(key)
    }

    fn tick(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        if let Some((key, due)) = self.tips.pending.clone()
            && due <= clock + 1e-4
        {
            self.tips.pending = None;
            if self.tips.hover.as_deref() == Some(key.as_str()) && self.is_visible(&key) {
                self.tips.open = Some((key, false));
                self.tips.group_until = f64::INFINITY;
                changed = true;
                tx.animated();
            }
        }
        if let Some((key, due)) = self.tips.closing.clone()
            && due <= clock + 1e-4
        {
            self.tips.closing = None;
            if self.tips.open.as_ref().is_some_and(|(k, _)| *k == key)
                && self.tips.hover.as_deref() != Some(key.as_str())
            {
                self.tips.open = None;
                self.tips.group_until = clock + GROUP_RESET;
                changed = true;
                tx.animated();
            }
        }
        let keys: Vec<String> = self.pop_hover.keys().cloned().collect();
        for key in keys {
            let visible = self.is_visible(&key);
            let mut opened = false;
            let mut closed = false;
            if let Some(p) = self.pop_hover.get_mut(&key) {
                if p.due_open.is_some_and(|d| d <= clock + 1e-4) {
                    p.due_open = None;
                    if p.hovered && visible && !p.open {
                        p.open = true;
                        opened = true;
                    }
                }
                if p.due_close.is_some_and(|d| d <= clock + 1e-4) {
                    p.due_close = None;
                    if !p.hovered && p.open {
                        p.open = false;
                        closed = true;
                    }
                }
            }
            if opened || closed {
                changed = true;
                tx.animated();
            }
        }
        changed
    }

    pub(crate) fn is_visible(&self, key: &str) -> bool {
        !self.invisible.contains(key)
    }

    pub(crate) fn set_visible(&mut self, key: &str, on: bool) -> bool {
        if on { self.invisible.remove(key) } else { self.invisible.insert(key.to_owned()) }
    }

    pub(crate) fn tip_open(&self, key: &str) -> bool {
        self.tips.open.as_ref().is_some_and(|(k, _)| k == key)
    }

    pub(crate) fn tip_from_keys(&self, key: &str) -> bool {
        self.tips.open.as_ref().is_some_and(|(k, keys)| k == key && *keys)
    }

    pub(crate) fn tip_enter(&mut self, key: &str, delay: f64, tx: &mut Tx) {
        self.tips.hover = Some(key.to_owned());
        self.tips.closing = None;
        if self.tip_open(key) {
            self.tips.pending = None;
            return;
        }
        self.tips.pending = None;
        let now = tx.clock();
        let grouped = self.tips.open.is_some() || now < self.tips.group_until;
        if grouped {
            self.tips.open = Some((key.to_owned(), false));
            self.tips.group_until = f64::INFINITY;
            tx.instant();
        } else if delay <= 0.0 {
            self.tips.open = Some((key.to_owned(), false));
            self.tips.group_until = f64::INFINITY;
        } else {
            self.tips.pending = Some((key.to_owned(), now + delay));
            self.wake(tx);
        }
    }

    pub(crate) fn tip_leave(&mut self, key: &str, close_delay: f64, tx: &mut Tx) {
        if self.tips.hover.as_deref() == Some(key) {
            self.tips.hover = None;
        }
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tip_open(key) {
            if close_delay <= 0.0 {
                self.close_tip(tx.clock());
            } else {
                self.tips.closing = Some((key.to_owned(), tx.clock() + close_delay));
                self.wake(tx);
            }
        }
    }

    pub(crate) fn tip_focus(&mut self, key: &str, tx: &mut Tx) {
        self.tips.pending = None;
        self.tips.closing = None;
        if self.tips.open.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.open = Some((key.to_owned(), true));
            return;
        }
        self.tips.open = Some((key.to_owned(), true));
        self.tips.group_until = f64::INFINITY;
        tx.instant();
    }

    pub(crate) fn tip_blur(&mut self, key: &str, close_delay: f64, tx: &mut Tx) {
        if self.tips.hover.as_deref() == Some(key) {
            if let Some((_, keys)) = &mut self.tips.open {
                *keys = false;
            }
            return;
        }
        if self.tip_open(key) {
            if close_delay <= 0.0 {
                self.close_tip(tx.clock());
                tx.instant();
            } else {
                self.tips.closing = Some((key.to_owned(), tx.clock() + close_delay));
                self.wake(tx);
            }
        }
    }

    pub(crate) fn tip_press(&mut self, key: &str, tx: &mut Tx) {
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tip_open(key) {
            self.close_tip(tx.clock());
            tx.instant();
        }
    }

    pub(crate) fn tip_escape(&mut self, key: &str, tx: &mut Tx) {
        self.tip_press(key, tx);
    }

    pub(crate) fn tip_hide(&mut self, key: &str, tx: &mut Tx) {
        let had = self.tip_open(key);
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tips.closing.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.closing = None;
        }
        if self.tips.hover.as_deref() == Some(key) {
            self.tips.hover = None;
        }
        if had {
            self.close_tip(tx.clock());
            tx.instant();
        }
    }

    fn close_tip(&mut self, now: f64) {
        self.tips.open = None;
        self.tips.closing = None;
        self.tips.group_until = now + GROUP_RESET;
    }

    pub(crate) fn pop_hover_open(&self, key: &str) -> bool {
        self.pop_hover.get(key).is_some_and(|p| p.open)
    }

    pub(crate) fn pop_hover_enter(&mut self, key: &str, delay: f64, tx: &mut Tx) {
        let now = tx.clock();
        let mut wake = false;
        let p = self.pop_hover.entry(key.to_owned()).or_default();
        p.hovered = true;
        p.delay = delay;
        p.due_close = None;
        if !p.open && p.due_open.is_none() {
            if delay <= 0.0 {
                p.open = true;
            } else {
                p.due_open = Some(now + delay);
                wake = true;
            }
        }
        if wake {
            self.wake(tx);
        }
    }

    pub(crate) fn pop_hover_leave(&mut self, key: &str, tx: &mut Tx) {
        let now = tx.clock();
        let mut wake = false;
        if let Some(p) = self.pop_hover.get_mut(key) {
            p.hovered = false;
            p.due_open = None;
            if p.open && p.due_close.is_none() {
                p.due_close = Some(now + HOVER_BRIDGE);
                wake = true;
            }
        }
        if wake {
            self.wake(tx);
        }
    }

    pub(crate) fn pop_hover_clear(&mut self, key: &str) {
        if let Some(p) = self.pop_hover.get_mut(key) {
            p.open = false;
            p.hovered = false;
            p.due_open = None;
            p.due_close = None;
        }
    }

    fn wake(&self, tx: &mut Tx) {
        let toasts = self.toasts.iter().filter(|_| !self.toasts_open).filter_map(|t| t.due);
        let rest = self.copied.iter().map(|c| c.1).chain(self.folding.values().copied());
        let tip = self.tips.pending.iter().map(|t| t.1).chain(self.tips.closing.iter().map(|t| t.1));
        let pops = self.pop_hover.values().flat_map(|p| [p.due_open, p.due_close]).flatten();
        if let Some(due) = toasts.chain(rest).chain(tip).chain(pops).min_by(f64::total_cmp) {
            tx.wake_at(due);
        }
    }
}

fn pin<T>(f: impl for<'a> Fn(StateAccess<'a>) -> &'a mut T) -> impl for<'a> Fn(StateAccess<'a>) -> &'a mut T {
    f
}

/// Reaches a value of the app's state without naming the state's type.
pub(crate) fn lens<S: 'static, T: 'static>(f: impl for<'a> Fn(&'a mut S) -> &'a mut T + 'static) -> Lens<T> {
    std::rc::Rc::new(pin(move |s| f(s.downcast::<S>())))
}
