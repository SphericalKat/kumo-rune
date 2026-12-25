use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{StateAccess, Tx, TxHandler};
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
    /// The tooltip's key, and whether the keyboard opened it.
    pub(crate) tip: Option<(String, bool)>,
    pub(crate) copied: Option<(String, f64)>,
    pub(crate) arrows: HashMap<String, Arrow>,
    pub(crate) toasts: Vec<ToastItem>,
    pub(crate) toast_count: u64,
    pub(crate) toasts_open: bool,
    /// Folds that are closing, and when each is shut.
    folding: HashMap<String, f64>,
    /// Named on/off switches for components that have no state field of their own.
    flags: HashMap<String, bool>,
    /// The last place each keyed block showed, to focus its view on arrival.
    places: RefCell<HashMap<String, String>>,
}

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
            tip: None,
            copied: None,
            arrows: HashMap::new(),
            toasts: Vec::new(),
            toast_count: 0,
            toasts_open: false,
            folding: HashMap::new(),
            flags: HashMap::new(),
            places: RefCell::new(HashMap::new()),
        }
    }

    /// Whether the named switch is on.
    pub(crate) fn flag(&self, key: &str) -> bool {
        self.flags.get(key).copied().unwrap_or(false)
    }

    /// Turns the named switch on or off.
    pub(crate) fn set_flag(&mut self, key: &str, on: bool) {
        if on {
            self.flags.insert(key.to_owned(), true);
        } else {
            self.flags.remove(key);
        }
    }

    /// A toggle for a [`Dropdown`](crate::Dropdown) that remembers its open state in this `Ui`.
    pub(crate) fn flag_toggle(&self, key: &str) -> crate::base::On<bool> {
        let lens = Rc::clone(&self.lens);
        let key = key.to_owned();
        Rc::new(move |open| {
            let lens = Rc::clone(&lens);
            let key = key.clone();
            TxHandler::from_erased(move |mut s, _| lens(s.reborrow()).set_flag(&key, open))
        })
    }

    /// True once when `place` differs from the last place seen for `block`. The first place is not an arrival.
    pub(crate) fn arrived(&self, block: &str, place: &str) -> bool {
        let mut places = self.places.borrow_mut();
        let arrived = places.get(block).is_some_and(|seen| seen != place);
        if places.get(block).is_none_or(|seen| seen != place) {
            places.insert(block.to_owned(), place.to_owned());
        }
        arrived
    }

    /// Call this from the app's poll hook. It returns whether the view must be built again.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let before = self.toasts.len();
        if !self.toasts_open {
            self.toasts.retain(|t| t.due.is_none_or(|due| due > clock));
        }
        let mut changed = self.toasts.len() != before;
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

    fn wake(&self, tx: &mut Tx) {
        let toasts = self.toasts.iter().filter(|_| !self.toasts_open).filter_map(|t| t.due);
        let rest = self.copied.iter().map(|c| c.1).chain(self.folding.values().copied());
        if let Some(due) = toasts.chain(rest).min_by(f64::total_cmp) {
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
