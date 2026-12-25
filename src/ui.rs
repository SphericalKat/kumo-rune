use std::collections::HashMap;

use rune::{StateAccess, Tx};
use rune_headless::Lens;

use crate::toast::{self, Toast, ToastItem};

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
    pub(crate) toasts_hover: bool,
    pub(crate) toasts_focus: bool,
    pub(crate) toasts_leave_pending: bool,
    pub(crate) toasts_dirty: bool,
    /// Folds that are closing, and when each is shut.
    folding: HashMap<String, f64>,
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
            toasts_hover: false,
            toasts_focus: false,
            toasts_leave_pending: false,
            toasts_dirty: false,
            folding: HashMap::new(),
        }
    }

    /// Call this from the app's poll hook. It returns whether the view must be built again.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let mut changed = toast::poll(self, clock, tx);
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

    /// Shows a toast and returns its id. A toast with the same id bumps instead of stacking a copy.
    pub fn toast(&mut self, toast: Toast, tx: &mut Tx) -> String {
        let clock = tx.clock();
        toast::add(self, toast, clock)
    }

    /// Replaces the content of the toast with `id`, without bumping unless it asks to.
    pub fn update(&mut self, id: &str, toast: Toast, tx: &mut Tx) {
        let clock = tx.clock();
        toast::update(self, id, toast, clock);
    }

    /// Closes the toast with `id`, sliding it out.
    pub fn dismiss(&mut self, id: &str, tx: &mut Tx) {
        let clock = tx.clock();
        toast::dismiss(self, id, clock);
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
        let rest = self.copied.iter().map(|c| c.1).chain(self.folding.values().copied());
        if let Some(due) = rest.min_by(f64::total_cmp) {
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
