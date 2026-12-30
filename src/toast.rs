use std::rc::Rc;
use std::time::Duration;

use rune::{
    Align, Beat, BoolHandler, Color, Drag, DragHandler, Easing, El, IntoPressHandler, Key, KeyEvent, KeyHandler,
    LayoutHandler, LiveRegion, PointerHandler, Sequence, Transition, Tx, TxHandler, col, el, row,
};

use crate::base::{SHADOW_LG, Size, browser_outline, fade, glyph, ringed, say, watch_window};
use crate::type_::{BASE, MD, XS, weight};
use crate::{Button, ButtonVariant, Theme, Ui, icons};

const GAP: f32 = 12.0;
const PEEK: f32 = 12.0;
const BRIDGE: f32 = 13.0;
const DEFAULT_SECONDS: f64 = 5.0;
const MOVE_SECS: f32 = 0.5;
const FADE_SECS: f32 = 0.5;
const HEIGHT_SECS: f32 = 0.15;
const CONTENT_SECS: f32 = 0.25;
const BUMP_SECS: f32 = 0.4;
const BUMP_PEAK: f32 = 0.08;
const SWIPE_THRESHOLD: f32 = 40.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastVariant {
    #[default]
    Default,
    Info,
    Success,
    Warning,
    Error,
}

/// How a screen reader announces a toast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastPriority {
    /// Announced when the screen reader is idle. The default.
    #[default]
    Low,
    /// Announced at once, interrupting. It keeps its place in the stack.
    High,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ToastDir {
    #[default]
    None,
    Down,
    Left,
    Right,
    Up,
}

/// A button in a toast's action row.
#[derive(Clone)]
pub struct ToastAction {
    label: String,
    variant: ButtonVariant,
    press: Option<TxHandler>,
}

impl ToastAction {
    pub fn new(label: impl Into<String>) -> ToastAction {
        ToastAction { label: label.into(), variant: ButtonVariant::Secondary, press: None }
    }

    pub fn primary(mut self) -> Self {
        self.variant = ButtonVariant::Primary;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.variant = ButtonVariant::Secondary;
        self
    }

    /// The style of the action button. Secondary by default.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Runs when someone presses the action button.
    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }
}

/// A short message in the corner of the window. Show it with [`Ui::toast`].
#[derive(Clone)]
///
/// Your app keeps one `Ui`; `Ui::toast` adds a toast and returns its id.
///
/// ```
/// # use kumo_rune::{Theme, Toast, ToastAction, Ui};
/// # use rune::Tx;
/// struct App { ui: Ui }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui) };
/// fn saved(s: &mut App, tx: &mut Tx) {
///     s.ui.toast(
///         Toast::new("Saved")
///             .description("Your changes are stored.")
///             .action_with(ToastAction::new("Undo").on_press(|_: &mut App, _: &mut Tx| {})),
///         tx,
///     );
/// }
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// kumo_rune::toasts(&app.ui, k, &mut layer);
/// let _ = saved;
/// ```
pub struct Toast {
    title: Option<String>,
    description: Option<String>,
    variant: ToastVariant,
    actions: Vec<ToastAction>,
    content: Option<El>,
    id: Option<String>,
    bump: Option<bool>,
    timeout: Option<Option<f64>>,
    loading: bool,
    priority: Option<ToastPriority>,
    on_close: Option<TxHandler>,
}

impl Toast {
    pub fn new(title: impl Into<String>) -> Toast {
        Toast {
            title: Some(title.into()),
            description: None,
            variant: ToastVariant::Default,
            actions: Vec::new(),
            content: None,
            id: None,
            bump: None,
            timeout: None,
            loading: false,
            priority: None,
            on_close: None,
        }
    }

    /// A toast with a description and no title.
    pub fn note(text: impl Into<String>) -> Toast {
        Toast { title: None, ..Toast::new("") }.description(text)
    }

    /// A toast that shows content of your own instead of a title and description.
    pub fn custom(content: El) -> Toast {
        Toast { content: Some(content), ..Toast::new("") }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// A secondary button under the text.
    pub fn action<M>(mut self, label: impl Into<String>, press: impl IntoPressHandler<M>) -> Self {
        self.actions.push(ToastAction::new(label).on_press(press));
        self
    }

    /// Adds an action with its own style and callback.
    pub fn action_with(mut self, action: ToastAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Adds each action to the action row.
    pub fn actions(mut self, actions: impl IntoIterator<Item = ToastAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Replaces the title, description and actions with this element.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Repeated adds with the same id bump one toast instead of stacking copies.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Whether an add or update plays the bump.
    pub fn bump(mut self, bump: bool) -> Self {
        self.bump = Some(bump);
        self
    }

    /// How long it stays in seconds. The default is 5. `None`, or zero, keeps it until someone closes it.
    pub fn seconds(mut self, seconds: Option<f64>) -> Self {
        self.timeout = Some(seconds);
        self
    }

    /// A loading toast has no timer until you update it.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Whether a screen reader announces the toast at once or when idle. Low by default.
    pub fn priority(mut self, priority: ToastPriority) -> Self {
        self.priority = Some(priority);
        self
    }

    /// Runs once when the toast starts closing: after its time, on Close, on Escape, on a swipe, or
    /// with [`Ui::dismiss`].
    pub fn on_close<M>(mut self, f: impl IntoPressHandler<M>) -> Self {
        self.on_close = Some(f.into_tx_handler());
        self
    }
}

const BUMP_EASE: Easing = Easing::cubic(0.34, 1.56, 0.64, 1.0);
const BUMP: &[Beat] =
    &[Beat::new(0.0), Beat::new(0.1225).scale(1.04).easing(BUMP_EASE), Beat::new(0.35).scale(1.0).easing(BUMP_EASE)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Timer {
    None,
    Running { due: f64 },
    Paused { remaining: f64 },
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DragState {
    init_x: f32,
    init_y: f32,
    init_scale: f32,
    base: Option<(f32, f32)>,
    pub dx: f32,
    pub dy: f32,
    axis: Option<bool>,
    intended: ToastDir,
    max_disp: f32,
    cancelled: bool,
}

#[derive(Clone, Copy, Debug)]
struct Trans {
    from: f32,
    to: f32,
    start: f64,
    dur: f32,
    ease: Ease,
    /// Where a turn leads back to, and the share of the full time that this way takes.
    back: f32,
    share: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ease {
    Linear,
    Soft,
    Move,
    Content,
}

impl Trans {
    fn new(from: f32, to: f32, start: f64, dur: f32, ease: Ease) -> Trans {
        Trans { from, to, start, dur, ease, back: from, share: 1.0 }
    }

    /// Moves on to `to` from where it is. Like a CSS transition, a way back takes only the share of `dur` that the way
    /// there has covered.
    fn retarget(&self, to: f32, start: f64, dur: f32, ease: Ease) -> Trans {
        let from = self.sample(start);
        let next = Trans::new(from, to, start, dur, ease);
        if !self.active(start) || (self.back - to).abs() > 0.001 {
            return next;
        }
        let covered = (from - self.from) / (self.to - self.from);
        let share = (covered * self.share + 1.0 - self.share).clamp(0.0, 1.0);
        Trans { dur: dur * share, back: self.to, share, ..next }
    }

    fn sample(&self, clock: f64) -> f32 {
        if self.dur <= 0.0 || (self.to - self.from).abs() < 1e-5 {
            return self.to;
        }
        let t = ((clock - self.start) / f64::from(self.dur)).clamp(0.0, 1.0) as f32;
        if t <= 0.0 {
            return self.from;
        }
        if t >= 1.0 {
            return self.to;
        }
        let y = match self.ease {
            Ease::Linear => t,
            Ease::Soft => bezier(0.25, 0.1, 0.25, 1.0, t),
            Ease::Move => bezier(0.22, 1.0, 0.36, 1.0, t),
            Ease::Content => bezier(0.4, 0.0, 0.2, 1.0, t),
        };
        self.from + (self.to - self.from) * y
    }

    fn active(&self, clock: f64) -> bool {
        (self.to - self.from).abs() >= 1e-5 && clock < self.start + f64::from(self.dur)
    }
}

fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let curve_x = |u: f32| 3.0 * (1.0 - u) * (1.0 - u) * u * x1 + 3.0 * (1.0 - u) * u * u * x2 + u * u * u;
    let curve_y = |u: f32| 3.0 * (1.0 - u) * (1.0 - u) * u * y1 + 3.0 * (1.0 - u) * u * u * y2 + u * u * u;
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if curve_x(mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    curve_y((lo + hi) * 0.5)
}

fn bump_at(elapsed: f32) -> f32 {
    if elapsed <= 0.0 {
        1.0
    } else if elapsed < BUMP_PEAK {
        let y = bezier(0.34, 1.56, 0.64, 1.0, elapsed / BUMP_PEAK);
        1.0 + 0.02 * y
    } else if elapsed < BUMP_SECS {
        let y = bezier(0.34, 1.56, 0.64, 1.0, (elapsed - BUMP_PEAK) / (BUMP_SECS - BUMP_PEAK));
        1.02 - 0.02 * y
    } else {
        1.0
    }
}

pub(crate) struct ToastItem {
    pub key: String,
    pub toast: Toast,
    pub ending: bool,
    pub ending_start: f64,
    pub swipe_dir: ToastDir,
    pub swipe_x: f32,
    pub swipe_y: f32,
    pub bump_start: Option<f64>,
    pub update_key: u32,
    pub auto_bump: bool,
    added_at: f64,
    pub limited: bool,
    pub natural_h: f32,
    pub measured: bool,
    /// Its own content changed the height: this toast takes it at once, and the others move to it.
    resized: bool,
    pub drag: Option<DragState>,
    pub timer: Timer,
    pub initialized: bool,
    pub force_retarget: bool,
    pub bump_scale: f32,
    pub content_inert: bool,
    pub index_var: i32,
    x: Trans,
    y: Trans,
    scale: Trans,
    opacity: Trans,
    h: Trans,
    content: Trans,
    tgt: [f32; 6],
    pub vis_x: f32,
    pub vis_y: f32,
    pub vis_scale: f32,
    pub vis_opacity: f32,
    pub vis_h: f32,
    pub vis_content: f32,
}

impl ToastItem {
    fn new(key: String, toast: Toast, clock: f64, expanded: bool) -> ToastItem {
        let timeout = match toast.timeout {
            Some(value) => value,
            None => Some(DEFAULT_SECONDS),
        };
        let timer = if toast.loading {
            Timer::None
        } else {
            match timeout {
                Some(secs) if secs > 0.0 => {
                    if expanded {
                        Timer::Paused { remaining: secs }
                    } else {
                        Timer::Running { due: clock + secs }
                    }
                }
                _ => Timer::None,
            }
        };
        let zero = Trans::new(0.0, 0.0, clock, 0.0, Ease::Linear);
        ToastItem {
            key,
            toast,
            ending: false,
            ending_start: 0.0,
            swipe_dir: ToastDir::None,
            swipe_x: 0.0,
            swipe_y: 0.0,
            bump_start: None,
            update_key: 0,
            auto_bump: true,
            added_at: clock,
            limited: false,
            natural_h: 0.0,
            resized: false,
            measured: false,
            drag: None,
            timer,
            initialized: false,
            force_retarget: false,
            bump_scale: 1.0,
            content_inert: false,
            index_var: 0,
            x: zero,
            y: zero,
            scale: zero,
            opacity: zero,
            h: zero,
            content: zero,
            tgt: [0.0; 6],
            vis_x: 0.0,
            vis_y: 0.0,
            vis_scale: 1.0,
            vis_opacity: 0.0,
            vis_h: 0.0,
            vis_content: 0.0,
        }
    }

    fn bump_for(&self, bump: Option<bool>, auto: bool) -> bool {
        bump == Some(true) || (bump != Some(false) && auto && self.update_key > 0)
    }

    fn start_ending(&mut self, clock: f64, dir: ToastDir, swipe_x: f32, swipe_y: f32) -> Option<TxHandler> {
        self.ending = true;
        self.ending_start = clock;
        self.swipe_dir = dir;
        self.swipe_x = swipe_x;
        self.swipe_y = swipe_y;
        self.timer = Timer::None;
        self.drag = None;
        self.toast.on_close.take()
    }

    /// The move of a toast that leaves takes its full time, even when it goes back to where it came in: Kumo writes that
    /// place in another way, so CSS sees no way back.
    fn moved(&self, now: &Trans, to: f32, start: f64) -> Trans {
        if self.ending {
            Trans::new(now.sample(start), to, start, MOVE_SECS, Ease::Move)
        } else {
            now.retarget(to, start, MOVE_SECS, Ease::Move)
        }
    }

    fn retarget(&mut self, target: [f32; 6], start: f64) {
        let [tx, ty, ts, to, th, tc] = target;
        if self.force_retarget || !self.initialized {
            self.x = Trans::new(self.vis_x, tx, start, MOVE_SECS, Ease::Move);
            self.y = Trans::new(self.vis_y, ty, start, MOVE_SECS, Ease::Move);
            self.scale = Trans::new(self.vis_scale, ts, start, MOVE_SECS, Ease::Move);
            self.opacity = Trans::new(self.vis_opacity, to, start, FADE_SECS, Ease::Soft);
            self.h = Trans::new(self.vis_h, th, start, HEIGHT_SECS, Ease::Soft);
            self.content = Trans::new(self.vis_content, tc, start, CONTENT_SECS, Ease::Content);
            self.tgt = target;
            self.force_retarget = false;
            return;
        }
        if (self.tgt[0] - tx).abs() > 0.01 {
            self.x = self.moved(&self.x, tx, start);
        }
        if (self.tgt[1] - ty).abs() > 0.01 {
            self.y = self.moved(&self.y, ty, start);
        }
        if (self.tgt[2] - ts).abs() > 0.0005 {
            self.scale = self.moved(&self.scale, ts, start);
        }
        if (self.tgt[3] - to).abs() > 0.001 {
            self.opacity = self.opacity.retarget(to, start, FADE_SECS, Ease::Soft);
        }
        if (self.tgt[4] - th).abs() > 0.01 {
            self.h = if self.resized {
                Trans::new(th, th, start, HEIGHT_SECS, Ease::Soft)
            } else {
                self.h.retarget(th, start, HEIGHT_SECS, Ease::Soft)
            };
        }
        self.resized = false;
        if (self.tgt[5] - tc).abs() > 0.001 {
            self.content = self.content.retarget(tc, start, CONTENT_SECS, Ease::Content);
        }
        self.tgt = target;
    }
}

/// Handles the window-wide F6 capture for toasts: enter the viewport from anywhere, return from inside.
pub(crate) fn key_capture(ui: &mut Ui, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.key != Key::Function(6) || ui.toasts.items.is_empty() {
        return false;
    }
    if tx.focus_within("kumo-toasts") {
        restore_f6(ui, tx);
        return true;
    }
    ui.toasts.f6_from = Some(tx.focused().map(str::to_owned));
    tx.focus("kumo-toasts", true);
    true
}

fn restore_f6(ui: &mut Ui, tx: &mut Tx) -> bool {
    let Some(from) = ui.toasts.f6_from.take() else { return false };
    match from {
        Some(key) => tx.focus(key, true),
        None => tx.blur(),
    }
    true
}

/// Updates the toasts for this frame. Returns true when the view must be built again.
pub(crate) fn poll(ui: &mut Ui, clock: f64, tx: &mut Tx) -> bool {
    if !tx.focus_within("kumo-toasts") {
        ui.toasts.prev_focus = tx.focused().map(str::to_owned);
    }
    let mut changed = std::mem::take(&mut ui.toasts.dirty);
    let before_len = ui.toasts.items.len();

    if ui.toasts.leave_pending && !ui.toasts.items.iter().any(|t| t.ending) {
        ui.toasts.hover = false;
        ui.toasts.leave_pending = false;
        changed = true;
    }
    let expanded = ui.toasts.hover || ui.toasts.focus;

    if ui.toasts.items.iter().any(|t| t.ending && clock >= t.ending_start + f64::from(MOVE_SECS)) {
        ui.toasts.items.retain(|t| !(t.ending && clock >= t.ending_start + f64::from(MOVE_SECS)));
        if ui.toasts.items.len() != before_len {
            changed = true;
        }
        if ui.toasts.items.is_empty() {
            ui.toasts.hover = false;
            ui.toasts.focus = false;
            ui.toasts.leave_pending = false;
        }
    }

    let window_visible = tx.window_visible();
    for t in &mut ui.toasts.items {
        if t.ending {
            continue;
        }
        if expanded || !window_visible {
            if let Timer::Running { due } = t.timer {
                t.timer = Timer::Paused { remaining: (due - clock).max(0.0) };
            }
        } else if let Timer::Paused { remaining } = t.timer {
            t.timer = Timer::Running { due: clock + remaining };
        }
    }
    let due: Vec<usize> = ui
        .toasts
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, t)| match t.timer {
            Timer::Running { due } if !t.ending && due <= clock => Some(i),
            _ => None,
        })
        .collect();
    for i in due {
        if let Some(close) = ui.toasts.items[i].start_ending(clock, ToastDir::None, 0.0, 0.0) {
            ui.toasts.pending_closes.push(close);
        }
        changed = true;
    }

    let window_w = rune::memo::window_width().unwrap_or(1088.0);
    let stack_w = if window_w < 640.0 { window_w - 32.0 } else { 340.0 };
    let count = ui.toasts.items.len();
    let frontmost = ui.toasts.items.first().map_or(0.0, |t| if t.ending { 0.0 } else { t.natural_h });
    let mut visible_index = 0usize;
    let mut active_index = 0usize;
    let mut offset_y = 0.0f32;
    let mut meta = Vec::with_capacity(count);
    for t in &ui.toasts.items {
        if t.ending {
            meta.push((visible_index, offset_y, false, visible_index as i32));
            continue;
        }
        let limited = active_index >= 3;
        active_index += 1;
        meta.push((visible_index, offset_y, limited, visible_index as i32));
        visible_index += 1;
        offset_y += t.natural_h.max(0.0);
    }

    // The stack waits for the height of an arriving toast, then moves as if it had started together with it.
    let measuring = ui.toasts.items.iter().any(|t| !t.measured && !t.ending);
    let start =
        ui.toasts.items.iter().filter(|t| t.measured && !t.initialized).map(|t| t.added_at).fold(clock, f64::min);
    let mut active_anim = false;
    for (i, t) in ui.toasts.items.iter_mut().enumerate() {
        let (vis_idx, off_y, limited, idx_var) = meta[i];
        let own_h = t.natural_h.max(0.0);
        let idx = idx_var as f32;
        let (tx_x, tx_y, tx_s, tx_o, tx_h, tx_c);
        if t.ending {
            tx_h = own_h;
            tx_o = 0.0;
            tx_c = 1.0;
            tx_s = 1.0;
            let off_var = -off_y - idx * GAP + t.swipe_y;
            match t.swipe_dir {
                ToastDir::None => {
                    tx_x = 0.0;
                    tx_y = 1.5 * own_h;
                }
                ToastDir::Down => {
                    tx_x = 0.0;
                    tx_y = t.swipe_y + 1.5 * own_h;
                }
                ToastDir::Up => {
                    tx_x = 0.0;
                    tx_y = t.swipe_y - 1.5 * own_h;
                }
                ToastDir::Right => {
                    tx_x = t.swipe_x + 1.5 * stack_w;
                    tx_y = off_var;
                }
                ToastDir::Left => {
                    tx_x = t.swipe_x - 1.5 * stack_w;
                    tx_y = off_var;
                }
            }
        } else {
            tx_c = if expanded || vis_idx == 0 { 1.0 } else { 0.0 };
            tx_o = if limited { 0.0 } else { 1.0 };
            if expanded {
                tx_h = own_h;
                tx_s = 1.0;
                tx_x = 0.0;
                tx_y = -off_y - idx * GAP;
            } else {
                let hvar = if frontmost > 0.0 { frontmost } else { own_h };
                tx_h = hvar;
                tx_s = (1.0 - idx * 0.1).max(0.0);
                tx_x = 0.0;
                tx_y = -idx * PEEK - (1.0 - tx_s) * hvar;
            }
        }
        if t.limited != limited {
            t.limited = limited;
            changed = true;
        }
        if t.index_var != idx_var {
            t.index_var = idx_var;
        }
        let inert = tx_c < 0.5;
        if t.content_inert != inert {
            t.content_inert = inert;
            changed = true;
        }

        if !t.measured {
            t.vis_opacity = 0.0;
            t.vis_h = 0.0;
            t.vis_content = 0.0;
            active_anim = true;
            continue;
        }
        let target = [tx_x, tx_y, tx_s, tx_o, tx_h, tx_c];
        if !t.initialized {
            t.vis_x = 0.0;
            t.vis_y = 1.5 * own_h;
            t.vis_scale = 1.0;
            t.vis_opacity = 1.0;
            t.vis_h = own_h;
            t.vis_content = 1.0;
            t.force_retarget = true;
            t.initialized = true;
            t.retarget(target, start);
            changed = true;
        } else if !measuring {
            t.retarget(target, start);
        }

        let (old_x, old_y, old_s, old_o, old_h, old_c) =
            (t.vis_x, t.vis_y, t.vis_scale, t.vis_opacity, t.vis_h, t.vis_content);
        if let Some(drag) = t.drag {
            t.vis_x = drag.init_x + drag.dx;
            t.vis_y = drag.init_y + drag.dy;
            t.vis_scale = drag.init_scale;
            t.vis_opacity = t.opacity.sample(clock);
            t.vis_h = t.h.sample(clock);
            t.vis_content = t.content.sample(clock);
        } else {
            t.vis_x = t.x.sample(clock);
            t.vis_y = t.y.sample(clock);
            t.vis_scale = t.scale.sample(clock);
            t.vis_opacity = t.opacity.sample(clock);
            t.vis_h = t.h.sample(clock);
            t.vis_content = t.content.sample(clock);
        }
        if (old_x - t.vis_x).abs() > 0.001
            || (old_y - t.vis_y).abs() > 0.001
            || (old_s - t.vis_scale).abs() > 0.0005
            || (old_o - t.vis_opacity).abs() > 0.001
            || (old_h - t.vis_h).abs() > 0.001
            || (old_c - t.vis_content).abs() > 0.001
        {
            changed = true;
        }
        let old_bump = t.bump_scale;
        if let Some(start) = t.bump_start {
            let elapsed = (clock - start) as f32;
            if elapsed >= BUMP_SECS {
                t.bump_start = None;
                t.bump_scale = 1.0;
            } else {
                t.bump_scale = bump_at(elapsed);
            }
        } else {
            t.bump_scale = 1.0;
        }
        if (old_bump - t.bump_scale).abs() > 0.0005 {
            changed = true;
        }

        if t.x.active(clock)
            || t.y.active(clock)
            || t.scale.active(clock)
            || t.opacity.active(clock)
            || t.h.active(clock)
            || t.content.active(clock)
            || t.bump_start.is_some()
        {
            active_anim = true;
        }
        if t.ending && clock < t.ending_start + f64::from(MOVE_SECS) {
            active_anim = true;
        }
    }

    if ui.toasts.items.iter().any(|t| !t.measured) {
        active_anim = true;
    }
    if ui.toasts.items.iter().any(|t| !t.initialized && t.measured) {
        active_anim = true;
    }
    if active_anim {
        tx.wake_after(Duration::ZERO);
    }
    let next_due = ui
        .toasts
        .items
        .iter()
        .filter_map(|t| match t.timer {
            Timer::Running { due } if !t.ending => Some(due),
            _ => None,
        })
        .min_by(f64::total_cmp);
    if let Some(due) = next_due {
        tx.wake_at(due);
    }
    if ui.toasts.items.len() != before_len {
        changed = true;
    }
    changed
}

pub(crate) fn start_drag(ui: &mut Ui, key: &str) {
    if let Some(t) = ui.toasts.items.iter_mut().find(|t| t.key == key && !t.ending)
        && t.drag.is_none()
    {
        t.drag = Some(DragState {
            init_x: t.vis_x,
            init_y: t.vis_y,
            init_scale: t.vis_scale,
            base: None,
            dx: 0.0,
            dy: 0.0,
            axis: None,
            intended: ToastDir::None,
            max_disp: 0.0,
            cancelled: false,
        });
        ui.toasts.hover = true;
        ui.toasts.leave_pending = false;
        ui.toasts.dirty = true;
    }
}

pub(crate) fn move_drag(ui: &mut Ui, key: &str, drag: &Drag) {
    let Some(t) = ui.toasts.items.iter_mut().find(|t| t.key == key && !t.ending) else { return };
    let Some(state) = t.drag.as_mut() else { return };
    if state.base.is_none() {
        state.base = Some((drag.dx, drag.dy));
    }
    let (bx, by) = state.base.unwrap_or((drag.dx, drag.dy));
    let raw_x = drag.dx - bx;
    let raw_y = drag.dy - by;
    if state.axis.is_none() && raw_x.hypot(raw_y) >= 1.0 {
        state.axis = Some(raw_x.abs() > raw_y.abs());
    }
    let (dx, dy) = match state.axis {
        Some(true) => {
            let dx = if raw_x >= 0.0 { raw_x } else { -(-raw_x).sqrt() };
            (dx, 0.0)
        }
        Some(false) => {
            let dy = if raw_y >= 0.0 { raw_y } else { -(-raw_y).sqrt() };
            (0.0, dy)
        }
        None => (0.0, 0.0),
    };
    let candidate = match state.axis {
        Some(true) => {
            if raw_x > 0.0 {
                ToastDir::Right
            } else {
                ToastDir::Left
            }
        }
        Some(false) => {
            if raw_y > 0.0 {
                ToastDir::Down
            } else {
                ToastDir::Up
            }
        }
        None => ToastDir::None,
    };
    if state.intended == ToastDir::None && matches!(candidate, ToastDir::Down | ToastDir::Right) {
        state.intended = candidate;
        state.max_disp = 0.0;
    }
    if state.intended != ToastDir::None {
        let disp = match state.intended {
            ToastDir::Down => raw_y,
            ToastDir::Right => raw_x,
            _ => 0.0,
        };
        if disp > state.max_disp {
            state.max_disp = disp;
        }
        if disp > SWIPE_THRESHOLD {
            state.cancelled = false;
        } else if state.max_disp - disp >= 10.0 {
            state.cancelled = true;
        }
    }
    state.dx = dx;
    state.dy = dy;
    t.vis_x = state.init_x + dx;
    t.vis_y = state.init_y + dy;
    t.vis_scale = state.init_scale;
    ui.toasts.dirty = true;
}

pub(crate) fn end_drag(ui: &mut Ui, key: &str, clock: f64) {
    let Some(t) = ui.toasts.items.iter_mut().find(|t| t.key == key && !t.ending) else { return };
    let Some(state) = t.drag.take() else { return };
    let dx = state.dx;
    let dy = state.dy;
    let dismiss = if !state.cancelled && dy > SWIPE_THRESHOLD {
        Some(ToastDir::Down)
    } else if !state.cancelled && dx > SWIPE_THRESHOLD {
        Some(ToastDir::Right)
    } else {
        None
    };
    if let Some(dir) = dismiss
        && let Some(close) = t.start_ending(clock, dir, dx, dy)
    {
        ui.toasts.pending_closes.push(close);
    }
    t.force_retarget = true;
    ui.toasts.dirty = true;
}

pub(crate) fn add(ui: &mut Ui, toast: Toast, clock: f64) -> String {
    let expanded = ui.toasts.hover || ui.toasts.focus;
    if let Some(id) = toast.id.clone()
        && let Some(at) = ui.toasts.items.iter().position(|t| t.key == id)
    {
        if !ui.toasts.items[at].ending {
            let item = &mut ui.toasts.items[at];
            item.update_key += 1;
            item.auto_bump = true;
            let bump = toast.bump;
            item.toast.bump = bump;
            if let Some(timeout) = toast.timeout {
                apply_timeout(item, timeout, expanded, clock);
            }
            item.bump_start = item.bump_for(bump, true).then_some(clock);
            ui.toasts.dirty = true;
            return id;
        }
        ui.toasts.items.remove(at);
    }
    ui.toasts.count += 1;
    let key = toast.id.clone().unwrap_or_else(|| format!("toast-{}", ui.toasts.count));
    let mut item = ToastItem::new(key.clone(), toast, clock, expanded);
    if item.bump_for(item.toast.bump, true) {
        item.bump_start = Some(clock);
    }
    ui.toasts.items.insert(0, item);
    ui.toasts.dirty = true;
    key
}

pub(crate) fn update(ui: &mut Ui, id: &str, toast: Toast, clock: f64) {
    let expanded = ui.toasts.hover || ui.toasts.focus;
    let Some(item) = ui.toasts.items.iter_mut().find(|t| t.key == id && !t.ending) else { return };
    let was_loading = item.toast.loading;
    let bump = toast.bump;
    let timeout = toast.timeout;
    let loading = toast.loading;
    let mut toast = toast;
    if toast.on_close.is_none() {
        toast.on_close = item.toast.on_close.clone();
    }
    if toast.priority.is_none() {
        toast.priority = item.toast.priority;
    }
    item.toast = toast;
    item.update_key += 1;
    item.auto_bump = false;
    if item.bump_for(bump, false) {
        item.bump_start = Some(clock);
    } else {
        item.bump_start = None;
    }
    if loading {
        item.timer = Timer::None;
    } else if let Some(timeout) = timeout {
        apply_timeout(item, timeout, expanded, clock);
    } else if was_loading {
        apply_timeout(item, Some(DEFAULT_SECONDS), expanded, clock);
    }
    ui.toasts.dirty = true;
}

fn apply_timeout(item: &mut ToastItem, timeout: Option<f64>, expanded: bool, clock: f64) {
    match timeout {
        Some(secs) if secs > 0.0 => {
            item.timer =
                if expanded { Timer::Paused { remaining: secs } } else { Timer::Running { due: clock + secs } };
        }
        _ => item.timer = Timer::None,
    }
}

fn return_focus(ui: &mut Ui, closing: &str, tx: &mut Tx) {
    if !tx.focus_within(closing) {
        return;
    }
    if !tx.focus_visible() {
        match ui.toasts.prev_focus.clone() {
            Some(key) => tx.focus(key, false),
            None => tx.blur(),
        }
        return;
    }
    let next = ui
        .toasts
        .items
        .iter()
        .position(|t| t.key == closing)
        .and_then(|i| {
            let items = &ui.toasts.items;
            items.iter().skip(i + 1).find(|t| !t.ending).or_else(|| items[..i].iter().rev().find(|t| !t.ending))
        })
        .map(|t| t.key.clone());
    if let Some(key) = next {
        tx.focus(key, true);
    } else if !restore_f6(ui, tx) {
        tx.blur();
    }
}

pub(crate) fn dismiss(ui: &mut Ui, id: &str, clock: f64) {
    if let Some(t) = ui.toasts.items.iter_mut().find(|t| t.key == id && !t.ending) {
        if let Some(close) = t.start_ending(clock, ToastDir::None, 0.0, 0.0) {
            ui.toasts.pending_closes.push(close);
        }
        ui.toasts.dirty = true;
    }
}

pub(crate) fn set_hover(ui: &mut Ui, on: bool) {
    if on {
        ui.toasts.hover = true;
        ui.toasts.leave_pending = false;
    } else if ui.toasts.items.iter().any(|t| t.ending) {
        ui.toasts.leave_pending = true;
    } else {
        ui.toasts.hover = false;
        ui.toasts.leave_pending = false;
    }
    ui.toasts.dirty = true;
}

pub(crate) fn set_focus(ui: &mut Ui, on: bool) {
    ui.toasts.focus = on;
    ui.toasts.dirty = true;
}

/// Draws the toasts of `ui` over the window, in the bottom right corner.
///
/// Show a toast with [`Ui::toast`], and call [`Ui::key_capture`] from the app's `on_key_capture` hook
/// so that F6 can move focus into the toasts.
pub fn toasts(ui: &Ui, k: &Theme, layer: &mut Vec<El>) {
    let window_w = rune::memo::window_width().unwrap_or(1088.0);
    let small = window_w < 640.0;
    let inset = if small { 16.0 } else { 32.0 };
    let stack_w = if small { window_w - 32.0 } else { 340.0 };

    let mut top_d = 0.0f32;
    let mut bot_d = f32::INFINITY;
    for t in &ui.toasts.items {
        let d_bot = inset - t.vis_y - BRIDGE;
        let d_top = inset - t.vis_y + t.vis_h * t.vis_scale;
        bot_d = bot_d.min(d_bot);
        top_d = top_d.max(d_top);
    }
    let bot = if ui.toasts.items.is_empty() { 0.0 } else { bot_d.max(0.0) };
    let top = if ui.toasts.items.is_empty() { 0.0 } else { top_d.max(0.0) };
    let box_h = (top - bot).max(0.0);
    let pin_bottom = inset - bot;

    let lens_hover = Rc::clone(&ui.lens);
    let lens_move = Rc::clone(&ui.lens);
    let lens_focus = Rc::clone(&ui.lens);
    let lens_layout = Rc::clone(&ui.lens);
    let mut stack =
        el().key("kumo-toast-stack")
            .pin(None, None, Some(inset), Some(bot))
            .w(stack_w)
            .h(box_h)
            .on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
                lens_layout(s).toasts.stack_rect = Some(rect);
                tx.live_only();
            }))
            .on_pointer_move_local_handler(PointerHandler::from_erased(move |mut s, p, tx| {
                let ui = lens_move(s.reborrow());
                ui.toasts.pointer = Some([p.window_x, p.window_y]);
                let inside = ui.toasts.stack_rect.is_some_and(|r| {
                    p.window_x >= r[0] && p.window_x <= r[0] + r[2] && p.window_y >= r[1] && p.window_y <= r[1] + r[3]
                });
                if inside && !ui.toasts.hover {
                    set_hover(ui, true);
                } else {
                    tx.live_only();
                }
            }))
            .on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
                if !on {
                    let ui = lens_hover(s.reborrow());
                    let inside = ui.toasts.pointer.zip(ui.toasts.stack_rect).is_some_and(|(p, r)| {
                        p[0] >= r[0] && p[0] <= r[0] + r[2] && p[1] >= r[1] && p[1] <= r[1] + r[3]
                    });
                    if !inside && ui.toasts.hover {
                        set_hover(ui, false);
                        return;
                    }
                }
                tx.live_only();
            }))
            .on_focus_within_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
                let next = on && tx.focus_visible();
                let ui = lens_focus(s.reborrow());
                if ui.toasts.focus != next {
                    set_focus(ui, next);
                } else {
                    tx.live_only();
                }
            }));

    for item in &ui.toasts.items {
        stack = stack.child(card(item, ui, pin_bottom, stack_w, k));
    }

    let lens_region = Rc::clone(&ui.lens);
    let stack = stack
        .key("kumo-toasts")
        .modal_exempt(true)
        .role("region")
        .label("Notifications")
        .live_region(LiveRegion::Polite)
        .focusable(true)
        .tab_index(-1)
        .landmark_entry()
        .no_focus_ring()
        .on_key_handler(KeyHandler::from_erased(move |mut s, ev, tx| {
            let shift = ev.mods.shift;
            let from_region = tx.focused() == Some("kumo-toasts");
            if ev.key == Key::Escape && from_region {
                return true;
            }
            let ui = lens_region(s.reborrow());
            if ev.key == Key::Function(6) {
                if restore_f6(ui, tx) {
                    return true;
                }
                if let Some(key) = ui.toasts.prev_focus.clone() {
                    tx.focus(key, true);
                }
                return true;
            }
            if ev.key != Key::Tab {
                return false;
            }
            if from_region {
                return shift && restore_f6(ui, tx);
            }
            let active: Vec<&ToastItem> = ui.toasts.items.iter().filter(|t| !t.ending && !t.limited).collect();
            let first = active.first().map(|t| t.key.as_str());
            let last_close = active.last().map(|t| format!("{}-close", t.key));
            let focused = tx.focused();
            if shift {
                if focused.is_some() && focused == first {
                    return restore_f6(ui, tx);
                }
            } else if let (Some(close), Some(focused)) = (last_close.as_deref(), focused)
                && focused == close
            {
                return restore_f6(ui, tx);
            }
            false
        }));
    let lens_drain = Rc::clone(&ui.lens);
    let stack = stack.chain_on_layout_handler(LayoutHandler::from_erased(move |mut s, _, tx| {
        let pending = std::mem::take(&mut lens_drain(s.reborrow()).toasts.pending_closes);
        if pending.is_empty() {
            tx.live_only();
            return;
        }
        for close in pending {
            close.call(s.reborrow(), tx);
        }
    }));
    let lens_watch = Rc::clone(&ui.lens);
    let view = el().key("kumo-toast-layer").absolute(0.0, 0.0).w_full().h_full().child(stack);
    let view = watch_window(
        view,
        PointerHandler::from_erased(move |mut s, p, tx| {
            let ui = lens_watch(s.reborrow());
            ui.toasts.pointer = Some([p.window_x, p.window_y]);
            if ui.toasts.items.is_empty() && !ui.toasts.hover {
                tx.live_only();
                return;
            }
            if ui.toasts.items.iter().any(|t| t.drag.is_some()) {
                tx.live_only();
                return;
            }
            let inside = ui.toasts.stack_rect.is_some_and(|r| {
                p.window_x >= r[0] && p.window_x <= r[0] + r[2] && p.window_y >= r[1] && p.window_y <= r[1] + r[3]
            });
            if inside && !ui.toasts.hover {
                set_hover(ui, true);
            } else if !inside && ui.toasts.hover {
                set_hover(ui, false);
            } else {
                tx.live_only();
            }
        }),
    );
    layer.push(view);
    for toast in &ui.toasts.clipboard {
        layer.push(ringed(clipboard_panel(toast, &toast.anchor, k), 1.0, k.line, &[]).inert());
    }
}

/// The shadow of the "Copied" toast at `anchor`. In Kumo the copy button covers it, so it draws in the page while the
/// toast itself stays in the layer, where no scroll area cuts it. `spot` lies where the button is.
pub(crate) fn clipboard_shadow(ui: &Ui, anchor: &str, spot: &str, k: &Theme) -> Option<El> {
    let toast = ui.toasts.clipboard.iter().find(|t| t.anchor == anchor)?;
    Some(ringed(clipboard_panel(toast, spot, k), 0.0, k.line, SHADOW_LG).inert())
}

fn clipboard_panel(toast: &ClipboardToast, spot: &str, k: &Theme) -> El {
    let mut panel = row()
        .items_center()
        .px(12.0)
        .py(6.0)
        .radius(6.0)
        .fill(k.base)
        .child(say(toast.text.clone(), XS, k.text_default))
        .transition(Transition::none());
    if toast.bumps > 0 {
        panel = panel.sequence(Sequence::new(BUMP));
    }
    panel.key(format!("clipboard-toast-{spot}-{}", toast.bumps)).anchored(spot, toast.side, Align::Center, 8.0)
}

fn card(item: &ToastItem, ui: &Ui, pin_bottom: f32, stack_w: f32, k: &Theme) -> El {
    let toast = &item.toast;
    let (ink, ring, tint, fill, icon) = match toast.variant {
        ToastVariant::Default => (None, k.line, Color::TRANSPARENT, k.base, None),
        ToastVariant::Info => (Some(k.text_info), k.info, fade(k.info_tint, 0.5), k.control, Some(&icons::INFO_FILL)),
        ToastVariant::Success => {
            (Some(k.text_success), k.success, fade(k.success_tint, 0.2), k.base, Some(&icons::CHECK_CIRCLE_FILL))
        }
        ToastVariant::Warning => {
            (Some(k.text_warning), k.warning, fade(k.warning_tint, 0.5), k.base, Some(&icons::WARNING_FILL))
        }
        ToastVariant::Error => {
            (Some(k.text_danger), k.danger, fade(k.danger_tint, 0.5), k.base, Some(&icons::WARNING_OCTAGON_FILL))
        }
    };
    let ring_w = if toast.variant == ToastVariant::Default { 1.0 } else { 0.3 };
    let title_ink = ink.unwrap_or(k.text_default);
    let desc_ink = ink.unwrap_or(k.text_subtle);
    let close_ink = ink.unwrap_or(k.text_subtle);

    let lens_close = Rc::clone(&ui.lens);
    let close_key = item.key.clone();
    let close = Button::icon_only(&icons::X, "Close")
        .key(format!("{}-close", item.key))
        .toast_close(close_ink)
        .on_press(TxHandler::from_erased(move |mut s, tx| {
            let clock = tx.clock();
            return_focus(lens_close(s.reborrow()), &close_key, tx);
            dismiss(lens_close(s.reborrow()), &close_key, clock);
        }))
        .build(k);
    let mut close = close.pin(None, Some(8.0), Some(8.0), None).paint_order(1);
    if item.content_inert || item.limited {
        close = close.inert();
    }

    let lens_layout = Rc::clone(&ui.lens);
    let layout_key = item.key.clone();
    let mut content = col().key("content").w_full().gap(4.0).pr(24.0).instant_changes().on_layout_handler(
        LayoutHandler::from_erased(move |mut s, rect, tx| {
            let ui = lens_layout(s.reborrow());
            let mut changed = false;
            if let Some(t) = ui.toasts.items.iter_mut().find(|t| t.key == layout_key) {
                let h = rect[3] + 24.0;
                if !t.measured || (t.natural_h - h).abs() > 0.01 {
                    t.resized = t.measured;
                    t.natural_h = h;
                    t.measured = true;
                    ui.toasts.dirty = true;
                    tx.wake_after(Duration::ZERO);
                    changed = true;
                }
            }
            if !changed {
                tx.live_only();
            }
        }),
    );
    if item.content_inert || item.limited {
        content = content.inert();
    }
    if let Some(custom) = &toast.content {
        content = content.child(custom.clone());
    } else {
        let mut body = row().w_full().items_start().gap(8.0);
        if let Some(icon) = icon {
            body = body.child(glyph(icon, 16.0, title_ink).mt(4.0).ml(-2.0));
        }
        let mut words = col().grow(1.0).shrink().gap(4.0);
        if let Some(title) = &toast.title
            && !title.is_empty()
        {
            words = words.child(say(title.clone(), weight(MD, 600.0), title_ink).wrap());
        }
        if let Some(desc) = &toast.description {
            words = words.child(say(desc.clone(), BASE, desc_ink).wrap());
        }
        if !toast.actions.is_empty() {
            let mut actions = row().mt(8.0).mb(4.0).gap(8.0).padding(1.0).min_w(0.0);
            for action in &toast.actions {
                actions = actions.child(action_button(action, toast.variant, k));
            }
            words = words.child(actions);
        }
        body = body.child(words);
        content = content.child(body);
    }

    let mut surface = el()
        .key("surface")
        .w_full()
        .items_start()
        .radius(12.0)
        .instant_changes()
        .origin(0.5, 0.5)
        .scale(item.bump_scale);
    if item.measured {
        surface = surface.h_full();
    }
    surface = ringed(surface, ring_w, ring, SHADOW_LG).fill(fill);
    if tint.a > 0.0 {
        surface = surface.child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(12.0).fill(tint).inert());
    }
    surface = surface.child(
        el().key("pad")
            .w_full()
            .pt(12.0)
            .pb(12.0)
            .pl(16.0)
            .pr(16.0)
            .opacity(item.vis_content)
            .instant_changes()
            .child(content)
            .child(close),
    );

    let lens_drag = Rc::clone(&ui.lens);
    let drag_key = item.key.clone();
    let lens_escape = Rc::clone(&ui.lens);
    let esc_key = item.key.clone();
    let label = toast
        .title
        .clone()
        .filter(|t| !t.is_empty())
        .or_else(|| toast.description.clone())
        .unwrap_or_else(|| "Notification".into());
    let mut_root = el().key(item.key.clone()).pin(None, None, Some(0.0), Some(pin_bottom)).w(stack_w);
    let mut root = if item.measured { mut_root.h(item.vis_h.max(0.0)) } else { mut_root };
    root = root
        .origin(0.5, 1.0)
        .offset(item.vis_x, item.vis_y)
        .scale(item.vis_scale)
        .opacity(item.vis_opacity)
        .paint_order((1000 - item.index_var).clamp(0, 32000) as i16)
        .role(if toast.priority == Some(ToastPriority::High) { "alertdialog" } else { "dialog" })
        .label(label)
        .focusable(true)
        .no_focus_ring()
        .live_region(if toast.priority == Some(ToastPriority::High) {
            LiveRegion::Assertive
        } else {
            LiveRegion::Polite
        })
        .transition(Transition::none())
        .instant_changes()
        .on_drag_handler(DragHandler::from_erased(move |mut s, drag, tx| {
            let clock = tx.clock();
            match drag.phase {
                rune::Phase::Down => start_drag(lens_drag(s.reborrow()), &drag_key),
                rune::Phase::Move => move_drag(lens_drag(s.reborrow()), &drag_key, drag),
                rune::Phase::Up => end_drag(lens_drag(s.reborrow()), &drag_key, clock),
            }
        }))
        .on_escape_handler(TxHandler::from_erased(move |mut s, tx| {
            let clock = tx.clock();
            return_focus(lens_escape(s.reborrow()), &esc_key, tx);
            dismiss(lens_escape(s.reborrow()), &esc_key, clock);
        }));
    root = browser_outline(root, 12.0, false, k).child(surface);
    if item.limited || item.vis_opacity <= 0.001 {
        root = root.inert();
    }
    root
}

fn action_button(action: &ToastAction, toast_variant: ToastVariant, k: &Theme) -> El {
    let accent = match toast_variant {
        ToastVariant::Default => None,
        ToastVariant::Info => Some((k.info, k.text_info)),
        ToastVariant::Success => Some((k.success, k.text_success)),
        ToastVariant::Warning => Some((k.warning, k.text_warning)),
        ToastVariant::Error => Some((k.danger, k.text_danger)),
    };
    let mut variant = action.variant;
    let mut button = Button::new(action.label.clone()).size(Size::Sm);
    if let Some((tone, ink)) = accent {
        match variant {
            ButtonVariant::Primary => {
                button = button.variant(ButtonVariant::Primary).tone(tone);
            }
            ButtonVariant::Secondary => {
                variant = ButtonVariant::Outline;
                button = button.variant(variant).accent(tone, ink);
            }
            _ => {
                button = button.variant(variant);
            }
        }
    } else {
        button = button.variant(variant);
    }
    if let Some(press) = &action.press {
        button = button.on_press(press.clone());
    }
    button.build(k)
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

/// Toasts, clipboard messages and the stack state they share.
#[derive(Default)]
pub(crate) struct Toasts {
    pub(crate) items: Vec<ToastItem>,
    pub(crate) count: u64,
    pub(crate) hover: bool,
    pub(crate) focus: bool,
    pub(crate) leave_pending: bool,
    pub(crate) dirty: bool,
    /// Where focus was before it entered the toasts.
    pub(crate) prev_focus: Option<String>,
    /// Where F6 took focus from: `Some(None)` means the page had no focus.
    pub(crate) f6_from: Option<Option<String>>,
    /// Clipboard toasts anchored to their copy button.
    pub(crate) clipboard: Vec<ClipboardToast>,
    /// The pointer's last place in the window, and the toast stack's box there.
    pub(crate) pointer: Option<[f32; 2]>,
    pub(crate) stack_rect: Option<[f32; 4]>,
    /// `on_close` callbacks of toasts that have started closing, run at the next layout.
    pub(crate) pending_closes: Vec<TxHandler>,
}
