use std::collections::HashMap;
use std::rc::Rc;

use rune::{El, PointerHandler, Side, StateAccess, Tx, TxHandler, el};
use rune_headless::{self as headless, Lens};

use super::{Close, SubCtl, row_key};
use crate::base::{On, settle_at_once};
use crate::popup::{BRIDGE_WAIT, Bridge, Step, inside};
use crate::ui::{MenuMemory, Ui};

/// Hover opening and closing state of one menu.
#[derive(Clone, Debug, Default)]
pub(crate) struct Hover {
    /// When the pointer-rest timer opens the menu.
    pub open_at: Option<f64>,
    /// Whether hovering opened the menu.
    pub opened: bool,
    /// Whether the app has heard that hovering opened the menu.
    pub reported: bool,
    pub(super) reach: Reach,
    /// Whether a press just closed the menu, so pointer movement over its trigger must not reopen it.
    pub(super) suppressed: bool,
}

/// The pointer's way from a trigger to the panel it opened, and when that panel closes.
#[derive(Clone, Debug, Default)]
pub(crate) struct Reach {
    bridge: Option<Bridge>,
    pub(crate) close_at: Option<f64>,
    close_dispatched: bool,
}

impl Reach {
    /// The pointer is back on the trigger or the panel.
    pub(super) fn back(&mut self) {
        *self = Self::default();
    }

    /// Steps the pointer from the trigger or along its way to the panel, and returns what leaving asks for.
    pub(crate) fn step(&mut self, at: [f32; 2], clock: f64, geom: Option<Geometry>) -> Leave {
        let Some(g) = geom else {
            self.back();
            return Leave::Now;
        };
        let first = self.bridge.is_none();
        if first && (inside(at, g.panel) || inside(at, g.anchor)) {
            self.back();
            return Leave::Stay;
        }
        let bridge = self.bridge.get_or_insert_with(|| Bridge::new(at));
        match bridge.step(at, first, clock, g.side, g.anchor, g.panel) {
            Step::Stay => {
                self.close_at = None;
                Leave::Stay
            }
            Step::Wait => self.close_after(clock, BRIDGE_WAIT + g.close_delay),
            Step::Close => {
                self.bridge = None;
                self.close_after(clock, g.close_delay)
            }
        }
    }

    /// Starts closing a hover panel after its delay, or asks to close it now.
    pub(crate) fn close_after(&mut self, clock: f64, delay: f64) -> Leave {
        self.close_dispatched = false;
        if delay <= 0.0 {
            self.close_at = None;
            return Leave::Now;
        }
        let due = clock + delay;
        self.close_at = Some(due);
        Leave::After(due)
    }

    /// Whether the pointer has neither started a way to the panel nor a closing time.
    pub(super) fn is_idle(&self) -> bool {
        self.bridge.is_none() && self.close_at.is_none()
    }

    /// Keeps a closing time that is already running, or starts one after `delay`.
    pub(crate) fn keep_closing(&mut self, clock: f64, delay: f64) -> Leave {
        if let Some(due) = self.close_at {
            return Leave::After(due);
        }
        self.close_after(clock, delay)
    }
}

/// Open, pending and hover state of a menu's submenu.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sub {
    /// The submenu trigger whose submenu is open or requested open.
    pub id: Option<String>,
    /// The submenu waiting for the pointer-rest delay.
    pub pending: Option<String>,
    /// The submenu whose on_open_change last heard true.
    pub reported: Option<String>,
    /// Whether a pointer or key opened the submenu, rather than default or controlled state.
    pub natural: bool,
    /// Whether hovering opened the submenu and leaving closes it.
    pub hovered: bool,
    /// Seconds a hovered submenu waits before it closes.
    pub close_delay: f64,
    /// When the resting pointer opens the pending submenu.
    pub open_at: Option<f64>,
    pub(super) reach: Reach,
    /// The rect the submenu is placed against, when `anchor` names another element or a rect.
    pub anchor_rect: Option<[f32; 4]>,
    /// The open submenu's panel rect and the side of its trigger.
    pub panel: Option<([f32; 4], Side)>,
}

const STICKY_CLICK: f64 = 0.5;

/// The row whose hover changed.
#[derive(Clone, Copy)]
pub(crate) struct Row<'a> {
    pub id: &'a str,
    pub row: &'a str,
    pub in_sub: bool,
    pub opens_sub: bool,
}

/// What leaving a row asks the handler to do.
pub(crate) struct RowLeave {
    pub leave: Leave,
    pub report: bool,
    pub closed: bool,
}

/// What the pointer leaving a safe area should do.
pub(crate) enum Leave {
    Stay,
    After(f64),
    Now,
}

/// The safe area from a trigger to its popup.
#[derive(Clone, Copy)]
pub(crate) struct Geometry {
    pub(crate) anchor: [f32; 4],
    pub(crate) panel: [f32; 4],
    pub(crate) side: Side,
    pub(crate) close_delay: f64,
}

impl MenuMemory {
    /// Opens or closes a submenu from a press or Right key. Returns the open state before and after.
    pub(crate) fn toggle_sub(
        &mut self,
        id: &str,
        controlled: Option<bool>,
        by_keys: bool,
        pointer_closes: bool,
        close_delay: f64,
    ) -> (bool, bool) {
        let was = controlled.unwrap_or(self.sub.id.as_deref() == Some(id));
        let now = !(was && (by_keys || pointer_closes));
        if now != was {
            if now {
                self.open_sub(id, false, true, close_delay);
            } else {
                self.close_sub();
            }
            self.sub_opened_by_keys = now && by_keys;
            self.sub_closed_by_keys = !now && by_keys;
        }
        self.by_keys = false;
        (was, now)
    }

    /// Opens a submenu with Right on its trigger. Returns whether it was already open.
    pub(crate) fn right_sub(&mut self, id: &str, controlled: Option<bool>, close_delay: f64) -> bool {
        let was = controlled.unwrap_or(self.sub.id.as_deref() == Some(id));
        if was {
            self.sub.id = Some(id.to_owned());
            self.sub.hovered = false;
        } else {
            self.open_sub(id, false, true, close_delay);
            self.sub_opened_by_keys = true;
        }
        self.active = Some(id.to_owned());
        self.by_keys = false;
        was
    }

    /// Closes the open submenu from a key and keeps its trigger highlighted.
    pub(crate) fn close_sub_key(&mut self, id: &str) {
        self.close_sub();
        self.sub_closed_by_keys = true;
        self.active = Some(id.to_owned());
    }

    /// Marks a row highlighted and returns whether on_item_highlighted should report it.
    pub(crate) fn lit_entered(&mut self, row: &str, id: &str) -> bool {
        let old = self.lit.clone();
        if old.as_deref() == Some(row) {
            return false;
        }
        self.lit = Some(row.to_owned());
        !(old.as_deref().is_some_and(|l| l.contains("-sub-")) && self.active.as_deref() == Some(id))
    }

    /// Clears a row's highlight unless it is a submenu trigger whose submenu stays open.
    pub(crate) fn lit_left(&mut self, row: &str, keep: bool) {
        if !keep && self.lit.as_deref() == Some(row) {
            self.lit = None;
        }
    }

    /// Closes the hovered submenu when its leave is due now, and reports whether it is closed.
    fn apply_sub_leave(&mut self, leave: &Leave) -> bool {
        if matches!(leave, Leave::Now) {
            self.sub.id = None;
        }
        self.sub.id.is_none()
    }

    /// Steps or starts closing the hovered submenu, keeping a bridge or closing time already running.
    fn close_hovered_sub(&mut self, at: [f32; 2], clock: f64) -> Leave {
        let leave = if self.sub.reach.is_idle() {
            let geom = self.sub_geometry();
            self.sub.reach.step(at, clock, geom)
        } else {
            let delay = self.sub.close_delay;
            self.sub.reach.keep_closing(clock, delay)
        };
        self.apply_sub_leave(&leave);
        leave
    }

    /// Applies the pointer entering a row and returns when its hovered submenu should open.
    pub(crate) fn row_enter(
        &mut self,
        row: Row<'_>,
        hover_on: bool,
        ctl: Option<(bool, f64, f64)>,
        clock: f64,
    ) -> Option<f64> {
        self.hover.reach.back();
        if row.in_sub || row.opens_sub {
            self.sub.reach.back();
        }
        self.under = Some(row.row.to_owned());
        if hover_on {
            self.active = Some(row.id.to_owned());
        }
        let sub_open = !row.in_sub && self.sub.id.as_deref() == Some(row.id);
        if !row.in_sub && !sub_open {
            self.close_sub();
            if let Some((true, delay, close_delay)) = ctl {
                let due = clock + delay;
                self.sub.pending = Some(row.id.to_owned());
                self.sub.open_at = Some(due);
                self.sub.close_delay = close_delay;
                return Some(due);
            }
        }
        None
    }

    /// Applies the pointer leaving a row and returns what the handler must do next.
    pub(crate) fn row_leave(
        &mut self,
        row: Row<'_>,
        hover_on: bool,
        over_row: bool,
        ctl: Option<(bool, f64, f64)>,
        clock: f64,
    ) -> RowLeave {
        let mut out = RowLeave { leave: Leave::Stay, report: false, closed: false };
        if self.under.as_deref() != Some(row.row) {
            return out;
        }
        self.under = None;
        if self.sub.pending.as_deref() == Some(row.id) {
            self.sub.pending = None;
            self.sub.open_at = None;
        }
        out.report = hover_on && !over_row && self.lit.as_deref() == Some(row.row);
        if out.report {
            self.lit = None;
        }
        let sub_open = !row.in_sub && self.sub.id.as_deref() == Some(row.id);
        if sub_open && self.sub.hovered && ctl.is_some() {
            let geom = self.sub_geometry();
            let leave = self.sub.reach.step(self.pointer, clock, geom);
            out.closed = self.apply_sub_leave(&leave);
            out.leave = leave;
        }
        out
    }

    pub(crate) fn forget_hover(&mut self) {
        self.hover = Default::default();
    }

    /// Resets the menu for a click or keyboard opening and seeds any default-open submenu.
    pub(crate) fn reset_open(&mut self, by_keys: bool, up: bool, clock: f64, default_sub: Option<&str>) {
        self.active = None;
        self.by_keys = by_keys;
        self.closed_by_keys = false;
        self.from_up = up;
        self.under = None;
        self.lit = None;
        self.opened_at = clock;
        self.forget_hover();
        self.sub = Default::default();
        if let Some(id) = default_sub {
            self.open_sub(id, false, false, 0.0);
            // A submenu that opens with its menu takes the menu's motion, or none after a key.
            self.sub_opened_by_keys = by_keys;
            self.sub.reported = Some(id.to_owned());
        }
    }

    /// Whether a click soon after hover opening keeps the menu open as a click menu.
    pub(crate) fn sticky_hover(&self, clock: f64) -> bool {
        self.hover.opened && clock - self.opened_at < STICKY_CLICK
    }

    pub(crate) fn closing_due(&self, clock: f64) -> bool {
        self.hover.reach.close_at.is_some_and(|t| t <= clock)
    }

    /// Sets a new rest timer when the pointer moves over the closed trigger.
    pub(crate) fn rest_pointer(&mut self, at: [f32; 2], clock: f64, delay: f64) -> Option<f64> {
        let old = std::mem::replace(&mut self.pointer, at);
        if (at[0] - old[0]).powi(2) + (at[1] - old[1]).powi(2) < 2.0 && self.hover.open_at.is_some() {
            return None;
        }
        let due = clock + delay;
        self.hover.open_at = Some(due);
        Some(due)
    }

    /// Follows pointer movement over the trigger: tracks it while open, or restarts the hover timer while closed.
    pub(crate) fn pointer_moved(&mut self, at: [f32; 2], clock: f64, delay: f64, open: bool) -> Option<f64> {
        if open {
            self.pointer = at;
            self.hover.reach.back();
            None
        } else {
            let moved = (at[0] - self.pointer[0]).hypot(at[1] - self.pointer[1]);
            if self.hover.suppressed && moved < 2.0 {
                return None;
            }
            self.hover.suppressed = false;
            self.rest_pointer(at, clock, delay)
        }
    }

    /// Handles the pointer leaving the trigger of an open hover menu.
    pub(crate) fn trigger_left(&mut self, clock: f64, side: Side, close_delay: f64) -> Option<Leave> {
        if self.hover.opened && self.sub.id.is_none() {
            let geom = self.hover_geometry(side, close_delay);
            Some(self.hover.reach.step(self.pointer, clock, geom))
        } else {
            self.hover.open_at = None;
            None
        }
    }

    pub(crate) fn hover_geometry(&self, side: Side, close_delay: f64) -> Option<Geometry> {
        self.trigger_rect.zip(self.popup_rect).map(|(anchor, panel)| Geometry { anchor, panel, side, close_delay })
    }

    pub(crate) fn sub_geometry(&self) -> Option<Geometry> {
        self.sub_rect().zip(self.sub.panel).map(|(anchor, (panel, side))| Geometry {
            anchor,
            panel,
            side,
            close_delay: self.sub.close_delay,
        })
    }

    pub(crate) fn reset(&mut self) {
        self.active = None;
        self.by_keys = false;
        self.from_up = false;
        self.under = None;
        self.lit = None;
        self.forget_hover();
        self.hover.suppressed = true;
        self.sub = Default::default();
    }

    /// Whether a point is on the trigger, the menu or its open submenu.
    pub(super) fn covers(&self, at: [f32; 2]) -> bool {
        let sub = self.sub.panel.filter(|_| self.sub.id.is_some()).map(|(r, _)| r);
        [self.trigger_rect, self.popup_rect, sub].into_iter().flatten().any(|r| inside(at, r))
    }

    /// The box of the open submenu's trigger.
    pub(crate) fn sub_rect(&self) -> Option<[f32; 4]> {
        self.sub.id.as_ref().and_then(|id| self.sub_rects.get(id)).copied()
    }

    pub(crate) fn open_sub(&mut self, id: &str, hovered: bool, natural: bool, close_delay: f64) {
        let reported = self.sub.reported.take();
        self.sub = Sub { id: Some(id.to_owned()), hovered, natural, close_delay, ..Sub::default() };
        self.sub.reported = reported;
        self.active = Some(id.to_owned());
        self.sub_opened_by_keys = false;
        self.sub_closed_by_keys = false;
    }

    pub(crate) fn close_sub(&mut self) {
        let reported = self.sub.reported.take();
        self.sub = Default::default();
        self.sub.reported = reported;
        self.sub_opened_by_keys = false;
        self.sub_closed_by_keys = false;
    }
}

/// Carries out what the pointer leaving a safe area asks for.
pub(crate) fn perform_leave(
    leave: Leave,
    s: StateAccess<'_>,
    tx: &mut Tx,
    on_now: impl FnOnce(StateAccess<'_>, &mut Tx),
) -> bool {
    match leave {
        Leave::Stay => false,
        Leave::After(due) => {
            tx.wake_at(due);
            true
        }
        Leave::Now => {
            on_now(s, tx);
            true
        }
    }
}

/// Closes a menu whose open state belongs to the app, or forgets a hover menu without a callback.
pub(crate) fn close_root(close: Option<&Close>, lens: &Lens<Ui>, key: &str, s: StateAccess<'_>, tx: &mut Tx) {
    if let Some(close) = close {
        close(s, tx);
    } else {
        lens(s).menus.entry(key.to_owned()).or_default().reset();
    }
}

/// Follows every pointer move while a menu is open: keeps the hover bridge and closes on leaving.
pub(crate) fn pointer_watcher(
    lens: &Lens<Ui>,
    key: &str,
    close: Option<Close>,
    side: Side,
    close_delay: f64,
) -> PointerHandler {
    let (lens, key) = (Rc::clone(lens), key.to_owned());
    PointerHandler::from_erased(move |mut s, p, tx: &mut Tx| {
        let at = [p.window_x, p.window_y];
        let (mut root_leave, mut sub_leave) = (None, None);
        let (mut sub_closed, mut touched) = (false, false);
        {
            let m = lens(s.reborrow()).menus.entry(key.clone()).or_default();
            m.pointer = at;
            let inside_root =
                m.trigger_rect.is_some_and(|r| inside(at, r)) || m.popup_rect.is_some_and(|r| inside(at, r));
            let inside_sub = m.sub.panel.is_some_and(|(r, _)| inside(at, r));
            let over_sub = m.sub.id.as_ref().and_then(|id| m.sub_rects.get(id)).is_some_and(|r| inside(at, *r));
            let had_sub = m.sub.id.is_some();
            if inside_sub || over_sub {
                m.sub.reach.back();
                m.hover.reach.back();
            } else if m.sub.reach.bridge.is_some() {
                touched = true;
                let geom = m.sub_geometry();
                let leave = m.sub.reach.step(at, tx.clock(), geom);
                sub_closed = had_sub && m.apply_sub_leave(&leave);
                sub_leave = Some(leave);
            } else if m.hover.reach.bridge.is_some() {
                touched = true;
                let geom = m.hover_geometry(side, close_delay);
                root_leave = Some(m.hover.reach.step(at, tx.clock(), geom));
            } else if inside_root || (had_sub && m.sub.hovered) {
                if inside_root {
                    m.hover.reach.back();
                }
                if had_sub && m.sub.hovered {
                    sub_leave = Some(m.close_hovered_sub(at, tx.clock()));
                    sub_closed = had_sub && m.sub.id.is_none();
                }
            } else if m.sub.id.is_none() && m.hover.opened {
                root_leave = Some(if m.hover.reach.is_idle() {
                    let geom = m.hover_geometry(side, close_delay);
                    m.hover.reach.step(at, tx.clock(), geom)
                } else {
                    m.hover.reach.keep_closing(tx.clock(), close_delay)
                });
            }
        }
        let mut changed = touched;
        if sub_closed {
            let mem = lens(s.reborrow()).menus.entry(key.clone()).or_default().clone();
            highlight_under(&mem, &key, tx);
            changed = true;
        }
        if let Some(leave) = sub_leave {
            changed |= perform_leave(leave, s.reborrow(), tx, |_, _| {});
        }
        if let Some(leave) = root_leave {
            let (l, k, c) = (Rc::clone(&lens), key.clone(), close.clone());
            changed |= perform_leave(leave, s.reborrow(), tx, |s, tx| close_root(c.as_ref(), &l, &k, s, tx));
        }
        if !changed {
            tx.live_only();
        }
    })
}

/// An invisible zero-size element that runs a handler once when it mounts.
pub(crate) fn mount_el(key: String, f: impl Fn(StateAccess<'_>, &mut Tx) + 'static) -> El {
    el().key(key).absolute(0.0, 0.0).size(0.0, 0.0).inert().a11y_hidden().on_mount_handler(TxHandler::from_erased(f))
}

/// Reports a submenu's open state to the app and remembers what it heard.
pub(crate) fn report_sub(
    lens: &Lens<Ui>,
    key: &str,
    id: &str,
    open: bool,
    toggle: Option<&On<bool>>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    mark_sub_reported(lens, key, id, open, s.reborrow());
    if let Some(toggle) = toggle {
        toggle(open).call(s, tx);
    }
}

/// Like [`report_sub`], for a change without motion. The submenu's `onOpenChangeComplete` reports the end at once.
pub(crate) fn report_sub_at_once(
    lens: &Lens<Ui>,
    key: &str,
    id: &str,
    open: bool,
    ctl: &SubCtl,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    mark_sub_reported(lens, key, id, open, s.reborrow());
    settle_at_once(open, ctl.toggle.as_ref(), ctl.complete.as_ref(), s, tx);
}

fn mark_sub_reported(lens: &Lens<Ui>, key: &str, id: &str, open: bool, mut s: StateAccess<'_>) {
    let m = (lens)(s.reborrow()).menus.entry(key.to_owned()).or_default();
    if open {
        m.sub.reported = Some(id.to_owned());
    } else if m.sub.reported.as_deref() == Some(id) {
        m.sub.reported = None;
    }
}

/// The invisible elements that report a hover menu opening or closing to the app.
pub(crate) fn hover_mounts(
    lens: &Lens<Ui>,
    key: &str,
    toggle: Option<&On<bool>>,
    content: &str,
    close: Option<&Close>,
    memory: &MenuMemory,
    now: f64,
) -> Vec<El> {
    let mut out = Vec::new();
    if memory.hover.opened && !memory.hover.reported {
        let (hl, hk, ht, hc) = (Rc::clone(lens), key.to_owned(), toggle.cloned(), content.to_owned());
        out.push(mount_el(format!("{key}-hover-open"), move |mut s, tx| {
            let ui = (hl)(s.reborrow());
            let m = ui.menus.entry(hk.clone()).or_default();
            m.hover.reported = true;
            m.opened_at = tx.clock();
            if let Some(t) = &ht {
                t(true).call(s.reborrow(), tx);
            }
            tx.focus_when_shown(hc.clone(), false);
        }));
    }
    if memory.closing_due(now) {
        let (hl, hk, hc) = (Rc::clone(lens), key.to_owned(), close.cloned());
        out.push(mount_el(format!("{key}-hover-close"), move |s, tx| {
            close_root(hc.as_ref(), &hl, &hk, s, tx);
        }));
    }
    out
}

/// The invisible element that tells a submenu's on_open_change what changed.
pub(crate) fn sub_sync_el(
    lens: &Lens<Ui>,
    key: &str,
    prefix: &str,
    id: &str,
    want: bool,
    toggle: Option<On<bool>>,
) -> El {
    let (rl, rk, rid) = (Rc::clone(lens), key.to_owned(), id.to_owned());
    mount_el(format!("{prefix}-sub-{id}-report-{want}"), move |s, tx| {
        report_sub(&rl, &rk, &rid, want, toggle.as_ref(), s, tx);
    })
}

/// Highlights the row that the closed submenu's shield kept from the pointer.
pub(crate) fn highlight_under(m: &MenuMemory, key: &str, tx: &mut Tx) {
    let (menu, ring) = (headless::content_key(key), m.ring);
    tx.animated();
    tx.element_at_in_erased(menu.clone(), m.pointer[0], m.pointer[1], move |_, picked, tx| {
        if let Some(row) = picked.and_then(|p| row_key(&menu, p.path())) {
            tx.focus(row, ring);
        }
    });
}

/// Whether a timer is due, or waits for it.
fn due(at: Option<f64>, clock: f64, tx: &mut Tx) -> bool {
    let Some(due) = at else { return false };
    if due <= clock {
        return true;
    }
    tx.wake_at(due);
    false
}

/// Runs the hover timers and submenu delays, returning whether the menu changed.
pub(crate) fn poll(menus: &mut HashMap<String, MenuMemory>, clock: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    for (key, m) in menus.iter_mut() {
        if due(m.hover.open_at, clock, tx) {
            m.hover.open_at = None;
            if !m.hover.opened {
                m.hover.opened = true;
                m.hover.reported = false;
                changed = true;
            }
        }
        if due(m.hover.reach.close_at, clock, tx) {
            if !m.hover.opened {
                m.hover.reach.close_at = None;
                m.hover.reach.close_dispatched = false;
            } else if !m.hover.reach.close_dispatched {
                m.hover.reach.close_dispatched = true;
                changed = true;
            } else {
                // Menu was unmounted before `hover_mounts` could run `close_root`; stop polling forever.
                m.hover.opened = false;
                m.hover.reported = false;
                m.hover.reach.back();
            }
        }
        if due(m.sub.open_at, clock, tx) {
            if let Some(id) = m.sub.pending.take() {
                let row = format!("{}-item-{}", headless::content_key(key), id);
                let lit = m.lit.as_deref() == Some(row.as_str());
                let previous = m.active.clone();
                let delay = m.sub.close_delay;
                m.open_sub(&id, true, true, delay);
                if !lit {
                    m.active = previous;
                }
                tx.animated();
                changed = true;
            } else {
                m.sub.open_at = None;
            }
        }
        if due(m.sub.reach.close_at, clock, tx) {
            m.close_sub();
            highlight_under(m, key, tx);
            changed = true;
        }
    }
    changed
}
