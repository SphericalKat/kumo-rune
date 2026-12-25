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
    /// The tooltip's key, and whether the keyboard opened it.
    pub(crate) tip: Option<(String, bool)>,
    pub(crate) copied: Option<(String, f64)>,
    pub(crate) arrows: HashMap<String, Arrow>,
    pub(crate) toasts: Vec<ToastItem>,
    pub(crate) toast_count: u64,
    pub(crate) toasts_open: bool,
    /// Tooltips waiting out their hover delay, and when each opens.
    pub(crate) tip_at: Option<(String, f64)>,
    /// Clipboard toasts anchored to their copy button.
    pub(crate) clipboard: Vec<ClipboardToast>,
    /// Masked clipboard texts showing their value.
    pub(crate) revealed: HashSet<String>,
    /// The inline copy control under the pointer.
    pub(crate) inline_hover: Option<String>,
    /// The inline copy control with focus, and whether the keyboard put it there.
    pub(crate) inline_focus: Option<(String, bool)>,
    /// Sensitive inputs with focus inside.
    pub(crate) sensitive_focus: HashSet<String>,
    /// Folds that are closing, and when each is shut.
    folding: HashMap<String, f64>,
}

/// A short message that shows beside a copy button after a copy.
#[derive(Clone, Debug)]
pub(crate) struct ClipboardToast {
    pub anchor: String,
    pub text: String,
    pub side: rune::Side,
    pub due: f64,
    pub bumps: u32,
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
            tip_at: None,
            clipboard: Vec::new(),
            revealed: HashSet::new(),
            inline_hover: None,
            inline_focus: None,
            sensitive_focus: HashSet::new(),
            folding: HashMap::new(),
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
            tx.animated();
            changed = true;
        }
        if self.tip_at.as_ref().is_some_and(|(_, due)| *due <= clock) {
            if let Some((key, _)) = self.tip_at.take() {
                self.tip = Some((key, false));
                changed = true;
            }
        }
        let clipboard = self.clipboard.len();
        self.clipboard.retain(|t| t.due > clock);
        changed |= self.clipboard.len() != clipboard;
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
        self.copy_for(key, text, COPIED_SECS, tx);
    }

    /// Copies `text` and keeps the copied state on `key` for `seconds`.
    pub(crate) fn copy_for(&mut self, key: &str, text: &str, seconds: f64, tx: &mut Tx) {
        tx.copy(text);
        self.copied = Some((key.to_owned(), tx.clock() + seconds));
        self.wake(tx);
    }

    /// Copies `text`, marks `key` copied, and shows an anchored toast beside `anchor`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn copy_toast(
        &mut self,
        key: &str,
        anchor: &str,
        text: &str,
        copied_text: &str,
        side: rune::Side,
        seconds: f64,
        tx: &mut Tx,
    ) {
        tx.copy(text);
        let due = tx.clock() + seconds;
        self.copied = Some((key.to_owned(), due));
        if let Some(toast) = self.clipboard.iter_mut().find(|t| t.anchor == anchor) {
            toast.text = copied_text.to_owned();
            toast.side = side;
            toast.due = due;
            toast.bumps += 1;
        } else {
            self.clipboard.push(ClipboardToast {
                anchor: anchor.to_owned(),
                text: copied_text.to_owned(),
                side,
                due,
                bumps: 0,
            });
        }
        self.wake(tx);
    }

    pub(crate) fn set_sensitive_focus(&mut self, key: &str, inside: bool) {
        if inside {
            self.sensitive_focus.insert(key.to_owned());
        } else {
            self.sensitive_focus.remove(key);
        }
    }

    pub(crate) fn is_sensitive_focus(&self, key: &str) -> bool {
        self.sensitive_focus.contains(key)
    }

    pub(crate) fn set_inline_hover(&mut self, key: &str, on: bool) {
        if on {
            self.inline_hover = Some(key.to_owned());
        } else if self.inline_hover.as_deref() == Some(key) {
            self.inline_hover = None;
        }
    }

    pub(crate) fn set_inline_focus(&mut self, key: &str, on: bool, visible: bool) {
        if on {
            self.inline_focus = Some((key.to_owned(), visible));
        } else if self.inline_focus.as_ref().is_some_and(|(k, _)| k == key) {
            self.inline_focus = None;
        }
    }

    pub(crate) fn is_revealed(&self, key: &str) -> bool {
        self.revealed.contains(key)
    }

    pub(crate) fn toggle_revealed(&mut self, key: &str) {
        if !self.revealed.remove(key) {
            self.revealed.insert(key.to_owned());
        }
    }

    /// A pointer entered or left a clipboard button's tooltip trigger.
    pub(crate) fn tip_hover(&mut self, key: &str, on: bool, tx: &mut Tx) {
        if on {
            if self.tip.as_ref().is_some_and(|(k, _)| k == key) {
                return;
            }
            self.tip_at = Some((key.to_owned(), tx.clock() + 0.6));
            self.wake(tx);
        } else {
            if self.tip_at.as_ref().is_some_and(|(k, _)| k == key) {
                self.tip_at = None;
            }
            if self.tip.as_ref().is_some_and(|(k, _)| k == key) {
                self.tip = None;
            }
        }
    }

    /// Keyboard focus entered or left a clipboard button's tooltip trigger.
    pub(crate) fn tip_focus(&mut self, key: &str, on: bool) {
        if on {
            self.tip_at = None;
            self.tip = Some((key.to_owned(), true));
        } else {
            if self.tip_at.as_ref().is_some_and(|(k, _)| k == key) {
                self.tip_at = None;
            }
            if self.tip.as_ref().is_some_and(|(k, _)| k == key) {
                self.tip = None;
            }
        }
    }

    /// Hides the tooltip for `key`, as disabling it does.
    pub(crate) fn hide_tip(&mut self, key: &str) {
        if self.tip_at.as_ref().is_some_and(|(k, _)| k == key) {
            self.tip_at = None;
        }
        if self.tip.as_ref().is_some_and(|(k, _)| k == key) {
            self.tip = None;
        }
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
        let rest = self
            .copied
            .iter()
            .map(|c| c.1)
            .chain(self.folding.values().copied())
            .chain(self.clipboard.iter().map(|t| t.due))
            .chain(self.tip_at.iter().map(|(_, due)| *due));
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
