//! Timed refresh of Artifacts blocks, driven by [`crate::Ui::poll`].

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use rune::{Tx, WakeKey};

use super::compare::string_hash;

#[derive(Default)]
pub(crate) struct ArtifactsRefresh {
    entries: RefCell<HashMap<String, Entry>>,
    hidden_from: Cell<Option<f64>>,
}

struct Entry {
    wake: WakeKey,
    seconds: Option<f32>,
    due: f64,
    due_mark: bool,
}

impl ArtifactsRefresh {
    /// Registers the interval a built block asks for. `None` leaves it unset.
    pub(crate) fn register(&self, key: &str, seconds: Option<f32>, now: f64) {
        let seconds = seconds.filter(|seconds| seconds.is_finite() && *seconds > 0.0);
        let mut entries = self.entries.borrow_mut();
        if let Some(entry) = entries.get_mut(key) {
            if seconds.is_none() {
                entry.seconds = None;
                entry.due_mark = false;
            } else if entry.seconds != seconds {
                entry.seconds = seconds;
                entry.due = now + f64::from(seconds.unwrap_or(1.0));
                entry.due_mark = false;
            }
        } else if let Some(seconds) = seconds {
            entries.insert(
                key.to_owned(),
                Entry {
                    wake: WakeKey::new(string_hash(key)),
                    seconds: Some(seconds),
                    due: now + f64::from(seconds),
                    due_mark: false,
                },
            );
        }
    }

    /// True while this block owes a refresh from the last tick.
    pub(crate) fn due(&self, key: &str) -> bool {
        self.entries.borrow().get(key).is_some_and(|entry| entry.due_mark)
    }

    /// Clears the mark after the build added its refresh element.
    pub(crate) fn clear_due(&self, key: &str) {
        if let Some(entry) = self.entries.borrow_mut().get_mut(key) {
            entry.due_mark = false;
        }
    }

    /// Arms the wakes and marks blocks whose tick arrived in a visible window.
    pub(crate) fn poll(&self, clock: f64, tx: &mut Tx) -> bool {
        let mut entries = self.entries.borrow_mut();
        if entries.is_empty() {
            if tx.window_visible() {
                self.hidden_from.take();
            } else if self.hidden_from.get().is_none() {
                self.hidden_from.set(Some(clock));
            }
            return false;
        }
        let mut changed = false;
        let visible = tx.window_visible();
        // The clock of the first poll that saw the window hidden; cleared once it is visible again.
        let hidden_from = if visible {
            self.hidden_from.take()
        } else {
            let from = self.hidden_from.get().unwrap_or(clock);
            self.hidden_from.set(Some(from));
            None
        };
        let mut remove: Option<Vec<String>> = None;
        for (key, entry) in entries.iter_mut() {
            let Some(seconds) = entry.seconds else {
                tx.cancel_wake(entry.wake);
                remove.get_or_insert_with(Vec::new).push(key.clone());
                continue;
            };
            let step = f64::from(seconds);
            if clock >= entry.due {
                if entry.due_mark {
                    // No build has used the last tick's mark: the block left.
                    tx.cancel_wake(entry.wake);
                    remove.get_or_insert_with(Vec::new).push(key.clone());
                    continue;
                }
                // A tick due while the window was hidden, or one that came late, is dropped, as Kumo's interval drops it.
                let missed = hidden_from.is_some_and(|from| entry.due >= from);
                let on_time = clock - entry.due < step / 2.0;
                let mut next = entry.due + step;
                while next <= clock {
                    next += step;
                }
                entry.due = next;
                if on_time && !missed && visible {
                    entry.due_mark = true;
                    changed = true;
                }
            }
            tx.wake_at_key(entry.wake, entry.due);
        }
        if let Some(keys) = remove {
            for key in keys {
                entries.remove(&key);
            }
        }
        changed
    }
}
