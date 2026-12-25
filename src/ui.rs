use std::collections::HashMap;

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
    /// The tooltip's key, and whether the keyboard opened it.
    pub(crate) tip: Option<(String, bool)>,
    pub(crate) copied: Option<(String, f64)>,
    pub(crate) arrows: HashMap<String, Arrow>,
    pub(crate) toasts: Vec<ToastItem>,
    pub(crate) toast_count: u64,
    pub(crate) toasts_open: bool,
    /// Folds that are closing, and when each is shut.
    folding: HashMap<String, f64>,
    /// Dialogs whose description is condensed, and the measured height of each description.
    condensed: HashMap<String, bool>,
    desc_h: HashMap<String, f32>,
    sheet_drag: HashMap<String, f32>,
    scroll: HashMap<String, [f32; 3]>,
    panel: HashMap<String, [f32; 4]>,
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
            condensed: HashMap::new(),
            desc_h: HashMap::new(),
            sheet_drag: HashMap::new(),
            scroll: HashMap::new(),
            panel: HashMap::new(),
        }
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

    pub(crate) fn clear_copied(&mut self, key: &str) {
        if self.copied.as_ref().is_some_and(|(k, _)| k == key) {
            self.copied = None;
        }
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

    /// Whether the dialog's description is condensed.
    pub(crate) fn condensed(&self, key: &str) -> bool {
        self.condensed.get(key).copied().unwrap_or(false)
    }

    pub(crate) fn set_condensed(&mut self, key: &str, condensed: bool) {
        if condensed {
            self.condensed.insert(key.to_owned(), true);
        } else {
            self.condensed.remove(key);
        }
    }

    pub(crate) fn desc_h(&self, key: &str) -> f32 {
        self.desc_h.get(key).copied().unwrap_or(0.0)
    }

    pub(crate) fn set_desc_h(&mut self, key: &str, height: f32) {
        self.desc_h.insert(key.to_owned(), height);
    }

    pub(crate) fn sheet_drag(&self, key: &str) -> f32 {
        self.sheet_drag.get(key).copied().unwrap_or(0.0)
    }

    pub(crate) fn set_sheet_drag(&mut self, key: &str, y: f32) {
        if y <= 0.0 {
            self.sheet_drag.remove(key);
        } else {
            self.sheet_drag.insert(key.to_owned(), y);
        }
    }

    pub(crate) fn scroll_pos(&self, key: &str) -> Option<[f32; 3]> {
        self.scroll.get(key).copied()
    }

    pub(crate) fn set_scroll_pos(&mut self, key: &str, pos: [f32; 3]) {
        let same = self
            .scroll
            .get(key)
            .is_some_and(|old| (old[0] - pos[0]).abs() < 0.01 && (old[1] - pos[1]).abs() < 0.01 && (old[2] - pos[2]).abs() < 0.01);
        if !same {
            self.scroll.insert(key.to_owned(), pos);
        }
    }

    pub(crate) fn panel_rect(&self, key: &str) -> Option<[f32; 4]> {
        self.panel.get(key).copied()
    }

    pub(crate) fn set_panel_rect(&mut self, key: &str, rect: [f32; 4]) {
        let same = self.panel.get(key).is_some_and(|old| {
            (old[0] - rect[0]).abs() < 0.01
                && (old[1] - rect[1]).abs() < 0.01
                && (old[2] - rect[2]).abs() < 0.01
                && (old[3] - rect[3]).abs() < 0.01
        });
        if !same {
            self.panel.insert(key.to_owned(), rect);
        }
    }

    pub(crate) fn clear_dialog(&mut self, key: &str) {
        self.condensed.remove(key);
        self.desc_h.remove(key);
        self.sheet_drag.remove(key);
        self.scroll.remove(key);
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
