use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use crate::base::On;
use rune::{
    Anim, BoolHandler, Curve, Easing, El, Image, ImageCache, KeyEvent, KeyHandler, Live, PointerHandler, Side,
    StateAccess, Transition, Tx, TxHandler, el,
};
use rune_headless::Lens;

use crate::artifacts::PatchMemory;
use crate::chart::motion::Motion;
use crate::dropdown::{self, Close, Entry, highlight_under};
use crate::popup::{BRIDGE_WAIT, Bridge, PopupState, Step, inside};
use crate::toast::{self, ClipboardToast, Toast};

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
    invisible: HashSet<String>,
    pub(crate) copied: Option<(String, f64)>,
    pub(crate) popups: PopupState,
    /// The focused child of each button group or toolbar, and whether the keyboard focused it.
    pub(crate) group_focus: Rc<RefCell<HashMap<String, (usize, bool)>>>,
    pub(crate) toasts: crate::toast::Toasts,
    pub(crate) sensitive: SensitiveState,
    /// Folds that show any of their content: the open ones, and the closing ones until they are shut.
    pub(crate) unfolded: Rc<RefCell<HashSet<String>>>,
    dialogs: DialogState,
    /// Fields the person resized, by key.
    resized: HashMap<String, (f32, f32)>,
    /// Groups that contain focus, by key.
    focused: HashSet<String>,
    /// Small named booleans the library or a page remembers, and when each changes.
    flags: HashMap<String, bool>,
    timers: Vec<(String, bool, f64)>,
    /// What each select remembers while it is open or being typed into.
    pub(crate) selects: HashMap<String, SelectMem>,
    /// What each open menu remembers between frames.
    pub(crate) menus: HashMap<String, MenuMemory>,
    /// Scroll position and tab widths of each tab strip.
    pub(crate) tabs: HashMap<String, TabScroll>,
    /// Measured node sizes and canvas state for each [`crate::Flow`].
    pub(crate) flow: HashMap<String, crate::flow::FlowMemory>,
    /// Whether a trigger scrolled in or out of view since the last poll.
    visibility_dirty: bool,
    /// The window's logical clock at the last poll.
    pub(crate) now: f64,
    /// Per-chart layout size, hover target and running animation.
    pub(crate) charts: HashMap<String, ChartMemory>,
    /// Decoded pictures for the Artifacts previews.
    preview_images: PreviewImages,
    /// Files whose size consent gate has been accepted.
    preview_shown: HashSet<String>,
    /// Open or closed JSON preview nodes, keyed by file path and node path.
    preview_json: HashMap<String, bool>,
    /// The width a table or a bar of the Artifacts block was given, by key.
    measured_widths: HashMap<String, f32>,
    /// Layout and open files of patch previews, keyed by file path.
    preview_patches: HashMap<String, PatchMemory>,
}

/// Pictures decoded for previews, owned by the window's [`Ui`].
pub(crate) struct PreviewImages {
    cache: ImageCache,
    pictures: RefCell<HashMap<String, Picture>>,
}

struct Picture {
    image: Image,
    drawn: bool,
}

impl PreviewImages {
    fn new() -> PreviewImages {
        PreviewImages { cache: ImageCache::new(Arc::new(|| {})), pictures: RefCell::new(HashMap::new()) }
    }

    /// Decodes raster bytes, or reuses the last decode for `key`.
    pub(crate) fn raster(&self, key: &str, bytes: Arc<[u8]>) -> Image {
        if let Some(picture) = self.pictures.borrow().get(key) {
            return picture.image.clone();
        }
        let image = self.cache.load(bytes);
        self.pictures.borrow_mut().insert(key.to_owned(), Picture { image: image.clone(), drawn: false });
        image
    }

    /// Rasterizes SVG text at `size` points and `scale` device pixels per point.
    pub(crate) fn svg(&self, key: &str, bytes: Arc<[u8]>, size: f32, scale: f32) -> Image {
        if let Some(picture) = self.pictures.borrow().get(key) {
            return picture.image.clone();
        }
        let image = self.cache.svg(bytes, size, scale);
        self.pictures.borrow_mut().insert(key.to_owned(), Picture { image: image.clone(), drawn: false });
        image
    }

    /// Marks the picture shown ready or failed, so the next poll stops asking for a repaint.
    pub(crate) fn drawn(&self, key: &str) {
        if let Some(picture) = self.pictures.borrow_mut().get_mut(key) {
            picture.drawn = true;
        }
    }

    /// True while a requested picture is still decoding. Keeps the frame loop awake until it lands.
    fn pending(&self, tx: &mut Tx) -> bool {
        let pending = self.pictures.borrow().values().any(|picture| !picture.drawn);
        if pending {
            tx.wake_after(std::time::Duration::ZERO);
        }
        pending
    }
}

/// What a chart points at under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChartTarget {
    Node(usize),
    Link(usize),
    Slice(usize),
    Bubble(usize),
    /// The pointer is over the time-series plot; the tooltip follows its x position.
    Axis,
    /// The pointer is over one of the vertical markers.
    Marker(usize),
}

/// A select's highlight, typeahead prefix, anchor rect and focus modality.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SelectMem {
    pub active: bool,
    pub highlight: Option<usize>,
    pub typing: String,
    pub typing_at: f64,
    pub anchor: Option<[f32; 4]>,
    pub pointer_focus: bool,
    pub keyboard_focus: bool,
    pub force_ring: bool,
    /// A key was used since the list opened, so the focus ring shows.
    pub by_key: bool,
    /// The pointer is over the trigger of the open list.
    pub over_trigger: bool,
}

/// A chart's hovered item and the pointer's local position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ChartHover {
    pub target: ChartTarget,
    pub x: f32,
    pub y: f32,
}

impl ChartHover {
    /// The hovered bubble of a map chart.
    pub(crate) fn bubble(self) -> Option<usize> {
        match self.target {
            ChartTarget::Bubble(index) => Some(index),
            _ => None,
        }
    }
}

/// ECharts' shortest time between two moves of a tooltip that glides.
const TIP_MOVE_SECONDS: f64 = 0.05;

/// The state a chart remembers between frames.
#[derive(Default)]
pub(crate) struct ChartMemory {
    pub width: f32,
    pub height: f32,
    pub origin: [f32; 2],
    /// When the entrance began, how long it takes, and when the chart stops redrawing for it.
    pub started: Cell<Option<f64>>,
    pub duration: Cell<f64>,
    pub until: Cell<f64>,
    /// Whether the last build showed the loading placeholder.
    pub loading: Cell<bool>,
    /// The colour scheme of the last build. ECharts plays the entrance again when it changes.
    pub dark: Cell<Option<bool>>,
    /// The hidden and the highlighted series of a time series that a change of colour scheme undid.
    pub hidden: Undone<Vec<bool>>,
    pub highlighted: Undone<Option<String>>,
    pub hover: Cell<Option<ChartHover>>,
    /// What the pointer was on last, whether it left the chart since, and whether that part stays without a highlight.
    pub last: Cell<Option<ChartTarget>>,
    pub outside: Cell<bool>,
    pub muted: Cell<bool>,
    /// The tooltip's target and pointer position, and when it hides.
    pub tip: Cell<Option<ChartHover>>,
    pub hide_at: f64,
    pub tip_shown: Cell<bool>,
    /// Whether the tooltip glides to its next place, as ECharts' does unless it was hidden for half a second.
    pub tip_glide: bool,
    /// Whether the tooltip fades. As in ECharts, it does not until the pointer moved while it was open.
    pub tip_fades: bool,
    pub tip_hidden_at: f64,
    /// Where the tooltip went last and when, where it goes next, and when it may.
    pub tip_place: Cell<[f32; 2]>,
    pub tip_next: Cell<[f32; 2]>,
    pub tip_moved_at: f64,
    pub tip_moves_at: f64,
    /// Map roam offset and zoom factor.
    pub pan: Cell<[f32; 2]>,
    pub zoom: Cell<f32>,
    pub last_pointer: Option<[f32; 2]>,
    /// The start and end of a time-series range drag, in local points.
    pub brush: Cell<Option<[f32; 2]>>,
    /// The time whose dots a finished range drag took away. They return at the next time.
    pub undotted: Option<f64>,
    /// Colour, opacity and size changes between hover states.
    pub motion: Motion,
    /// What a time series shows, and its move to new data or a new scale.
    pub scene: crate::chart::scene::Scene,
    /// The series of a time series as ECharts holds them: those that new data dropped are still there.
    pub held: RefCell<Vec<crate::chart::scene::Strand>>,
    /// The slices of a pie and the bubbles of a map, and their way to new data.
    pub slices: crate::chart::pie::Slices,
    pub bubbles: crate::chart::maps::Bubbles,
    pub borders: crate::chart::maps::Borders,
    /// How the pointer makes the series of a time series look.
    pub glows: RefCell<crate::chart::motion::Glows>,
    /// What the tooltip of a time series says, and where it stays after a change of colour scheme.
    pub rows: RefCell<crate::chart::timeseries::TooltipRows>,
    pub stale: Cell<Option<ChartHover>>,
}

/// Something the caller asked a chart to show, which a change of colour scheme undoes until it asks for something else.
#[derive(Default)]
pub(crate) struct Undone<T>(RefCell<Option<T>>);

impl<T: Clone + Default + PartialEq> Undone<T> {
    pub(crate) fn pass(&self, asked: T, switched: bool) -> T {
        let mut undone = self.0.borrow_mut();
        if switched {
            *undone = Some(asked.clone());
        }
        if undone.as_ref() == Some(&asked) {
            return T::default();
        }
        *undone = None;
        asked
    }
}

impl ChartMemory {
    /// Starts the entrance unless it already began.
    pub(crate) fn enter(&self, clock: f64, seconds: f64) {
        if self.started.get().is_none() {
            self.duration.set(seconds);
            self.restart(clock);
        }
    }

    /// Starts the shimmer when the chart begins to load. It has no end, unless it stands `still`.
    pub(crate) fn load(&self, clock: f64, still: bool) {
        if !self.loading.replace(true) {
            self.duration.set(if still { 0.0 } else { f64::INFINITY });
            self.restart(clock);
        }
    }

    /// Points the tooltip at `next`, or hides it 100 ms later as ECharts does.
    pub(crate) fn point_tip(&mut self, next: Option<ChartHover>, tx: &mut Tx) {
        let clock = tx.clock();
        self.move_tip(clock);
        if next.is_some() {
            self.tip_glide = self.tip_shown.get() || (self.tip.get().is_some() && clock - self.tip_hidden_at < 0.5);
            self.tip_fades = self.tip.get().is_some();
            self.tip.set(next);
            self.tip_shown.set(true);
            self.hide_at = 0.0;
            // ECharts shows the new content at once, but moves the tooltip at most every 50 ms.
            if clock - self.tip_moved_at >= TIP_MOVE_SECONDS {
                self.tip_moved_at = clock;
                self.tip_moves_at = 0.0;
            } else {
                self.tip_moves_at = self.tip_moved_at + TIP_MOVE_SECONDS;
                tx.wake_at(self.tip_moves_at);
            }
        } else if self.tip_shown.get() && self.hide_at == 0.0 {
            self.hide_at = clock + 0.1;
            tx.wake_at(self.hide_at);
        }
    }

    /// Sends the tooltip to its next place when its wait is over.
    fn move_tip(&mut self, clock: f64) -> bool {
        let due = self.tip_moves_at > 0.0 && self.tip_moves_at <= clock;
        if due {
            self.tip_moved_at = self.tip_moves_at;
            self.tip_moves_at = 0.0;
            self.tip_place.set(self.tip_next.get());
        }
        due
    }

    /// Gives a tooltip ECharts' motion: it glides to `x`, `y` in 400 ms and fades in 200 ms.
    pub(crate) fn float(&self, tip: El, x: f32, y: f32) -> El {
        self.tip_next.set([x.round(), y.round()]);
        if self.tip_moves_at == 0.0 {
            self.tip_place.set(self.tip_next.get());
        }
        let [x, y] = self.tip_place.get();
        let curve = |seconds| Curve::tween_proportional(seconds, Easing::cubic(0.23, 1.0, 0.32, 1.0));
        // The content of the next target replaces the old at once: it is an element of its own.
        let content = tip
            .key(format!("{:?}", self.tip.get().map(|tip| tip.target)))
            .transition(Transition::none())
            .instant_changes()
            .instant_entrances();
        let tip = el()
            .key("tooltip")
            .inert()
            .a11y_hidden()
            .child(content)
            .absolute(0.0, 0.0)
            .offset(x, y)
            .opacity(if self.tip_shown.get() { 1.0 } else { 0.0 })
            .animated_changes()
            .transition(Transition::none())
            .frame_motion(Anim::INSTANT)
            .opacity_motion(if self.tip_fades { curve(0.2) } else { Anim::INSTANT });
        tip.offset_motion(if self.tip_glide { curve(0.4) } else { Anim::INSTANT })
    }

    pub(crate) fn restart(&self, clock: f64) {
        self.started.set(Some(clock));
        self.until.set(clock + self.duration.get());
    }

    /// Remembers where the chart lies. As ECharts does, it counts its size in whole points.
    pub(crate) fn place(&mut self, [x, y, w, h]: [f32; 4]) {
        self.origin = [x, y];
        self.width = w.round();
        self.height = h.round();
    }

    /// The box that holds what the chart draws. A browser puts a canvas on whole pixels of the screen.
    pub(crate) fn canvas(&self) -> El {
        let [x, y] = self.origin.map(crate::base::to_pixel_edge);
        el().key("canvas").absolute(x, y).w(self.width).h(self.height)
    }

    /// Remembers the part of the chart under the pointer.
    ///
    /// In ECharts, a pointer that leaves a chart and comes straight back to the same part does not highlight it.
    pub(crate) fn hover_on(&self, next: Option<ChartHover>) {
        self.hover.set(next);
        let (target, left) = (next.map(|hover| hover.target), self.outside.replace(false));
        if self.last.replace(target) != target {
            self.muted.set(false);
        } else if left {
            self.muted.set(target.is_some());
        }
    }

    /// Remembers that the pointer left the chart.
    pub(crate) fn hover_out(&self) {
        self.hover.set(None);
        self.outside.set(true);
    }

    /// What to highlight.
    pub(crate) fn lit(&self) -> Option<ChartHover> {
        self.hover.get().filter(|_| !self.muted.get())
    }

    /// Remembers what the pointer is on, and lets a tooltip go that stayed after a change of colour scheme.
    pub(crate) fn point_at(&self, next: Option<ChartHover>) {
        self.hover.set(next);
        self.stale.set(None);
    }

    /// Takes note of the colour scheme, and says whether it changed.
    ///
    /// Kumo makes a new ECharts chart then: the entrance plays again, and the pointer, the zoom and the selection of
    /// the old chart are gone.
    pub(crate) fn scheme(&self, dark: bool, now: f64) -> bool {
        let switched = self.dark.replace(Some(dark)).is_some_and(|old| old != dark);
        if switched {
            self.hover.set(None);
            self.last.set(None);
            self.held.take();
            self.muted.set(false);
            self.tip.set(None);
            self.tip_shown.set(false);
            self.glows.take();
            self.brush.set(None);
            self.pan.set([0.0, 0.0]);
            self.zoom.set(0.0);
            self.motion.clear();
            // The new chart draws one frame later.
            if self.started.get().is_some() {
                self.restart(now + crate::chart::motion::START_DELAY);
            }
        }
        switched
    }

    /// How far the entrance is, from 0 to 1.
    pub(crate) fn entrance(&self, now: f64) -> f32 {
        match self.started.get() {
            Some(start) if self.duration.get() > 0.0 => ((now - start) / self.duration.get()).clamp(0.0, 1.0) as f32,
            Some(_) => 1.0,
            None => 0.0,
        }
    }
}

/// The focused child of a button group or toolbar, remembered in [`Ui`] by key.
pub(crate) struct FocusTrack {
    key: String,
    lens: Lens<Ui>,
    at: Option<(usize, bool)>,
    all: Rc<RefCell<HashMap<String, (usize, bool)>>>,
}

impl FocusTrack {
    pub(crate) fn new(ui: &Ui, key: impl Into<String>) -> FocusTrack {
        let key = key.into();
        let all = Rc::clone(&ui.group_focus);
        let at = all.borrow().get(&key).copied();
        FocusTrack { at, key, lens: Rc::clone(&ui.lens), all }
    }

    /// Counts a clicked child as focused by the keyboard from the next key on, because its ring shows from then on.
    pub(crate) fn watch_keys(&self, group: El) -> El {
        let (all, key) = (Rc::clone(&self.all), self.key.clone());
        group.chain_on_key_preview_handler(KeyHandler::any(move |ev: &KeyEvent, tx: &mut Tx| {
            if let Some((_, keyboard @ false)) = all.borrow_mut().get_mut(&key)
                && !crate::base::is_chord(ev)
            {
                *keyboard = true;
                // Rune draws nothing for a key that no one takes.
                tx.invalidate_memos_by_prefix("");
            }
            false
        }))
    }

    /// The child that holds focus, and whether the keyboard focused it.
    pub(crate) fn at(&self) -> Option<(usize, bool)> {
        self.at
    }

    /// A handler that records `child` gaining or losing focus.
    pub(crate) fn watch(&self, child: usize) -> BoolHandler {
        let (lens, key) = (Rc::clone(&self.lens), self.key.clone());
        BoolHandler::from_erased(move |s, focused, tx| {
            let ui = lens(s);
            if focused {
                ui.focus_child(&key, child, tx.focus_visible());
            } else {
                ui.blur_child(&key, child);
            }
        })
    }
}

/// How far a tab strip is scrolled, and the width of each tab.
#[derive(Clone, Debug, Default)]
pub(crate) struct TabScroll {
    pub overflowing: bool,
    pub start: bool,
    pub end: bool,
    pub offset: f32,
    pub max: f32,
    pub viewport: f32,
    pub widths: Vec<f32>,
}

/// Hover opening and closing state of one menu.
#[derive(Clone, Debug, Default)]
pub(crate) struct Hover {
    /// When the pointer-rest timer opens the menu.
    pub open_at: Option<f64>,
    /// Whether hovering opened the menu.
    pub opened: bool,
    /// Whether the app has heard that hovering opened the menu.
    pub reported: bool,
    /// When the menu closes after the pointer left it.
    pub close_at: Option<f64>,
    /// The pointer's path from the trigger to the popup.
    pub bridge: Option<Bridge>,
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
    /// When the submenu closes after the pointer left it.
    pub close_at: Option<f64>,
    /// The pointer's path from the submenu trigger to its panel.
    pub bridge: Option<Bridge>,
    /// The open submenu's panel rect and the side of its trigger.
    pub panel: Option<([f32; 4], Side)>,
}

const STICKY_CLICK: f64 = 0.5;

/// What one row's hover change did.
#[derive(Default)]
pub(crate) struct RowHover {
    pub due: Option<f64>,
    pub leave: Option<Leave>,
    pub report: bool,
    pub closed: bool,
    pub ring: bool,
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

/// The highlight, the open submenu and the trigger's box of one menu.
#[derive(Clone, Debug, Default)]
pub(crate) struct MenuMemory {
    /// The highlighted item's id.
    pub active: Option<String>,
    /// Whether the keyboard opened the menu, which highlights its first item.
    pub by_keys: bool,
    /// Whether the keyboard opened the menu with Up, which highlights its last item.
    pub from_up: bool,
    /// The trigger's laid-out rect.
    pub trigger_rect: Option<[f32; 4]>,
    /// The open popup's laid-out rect.
    pub popup_rect: Option<[f32; 4]>,
    /// The window's size, for working out where a popup lands before it is drawn.
    pub window: Option<(f32, f32)>,
    /// The laid-out rect of each submenu trigger, by its id.
    pub sub_rects: HashMap<String, [f32; 4]>,
    /// Whether the keyboard moved the highlight last. The highlighted row then shows the focus ring.
    pub ring: bool,
    /// The highlighted item's element.
    pub lit: Option<String>,
    /// The item under the pointer.
    pub under: Option<String>,
    /// Where the pointer was last seen.
    pub pointer: [f32; 2],
    /// When a press on the trigger opened the menu.
    pub opened_at: f64,
    /// Hover state of the menu.
    pub hover: Hover,
    /// Submenu state.
    pub sub: Sub,
}

impl MenuMemory {
    /// Opens or closes a submenu from a press or Right key. Returns the open state before and after.
    pub(crate) fn toggle_sub(
        &mut self,
        id: &str,
        controlled: Option<bool>,
        by_keys: bool,
        close_delay: f64,
    ) -> (bool, bool) {
        let was = controlled.unwrap_or(self.sub.id.as_deref() == Some(id));
        let now = !(was && by_keys);
        if now != was {
            if now {
                self.open_sub(id, false, true, close_delay);
            } else {
                self.close_sub();
            }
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
        }
        self.active = Some(id.to_owned());
        self.by_keys = false;
        was
    }

    /// Closes the open submenu from a key and keeps its trigger highlighted.
    pub(crate) fn close_sub_key(&mut self, id: &str) {
        self.close_sub();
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

    /// Applies one row's hover change and returns what the handler must do next.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn row_hover(
        &mut self,
        id: &str,
        row: &str,
        on: bool,
        hover_on: bool,
        in_sub: bool,
        opens_sub: bool,
        over_row: bool,
        ctl: Option<(bool, f64, f64)>,
        clock: f64,
    ) -> RowHover {
        let mut out = RowHover { ring: self.ring, ..RowHover::default() };
        if on {
            self.pointer_back();
            if in_sub || opens_sub {
                self.sub_pointer_back();
            }
            self.under = Some(row.to_owned());
            if hover_on {
                self.active = Some(id.to_owned());
            }
            let sub_open = !in_sub && self.sub.id.as_deref() == Some(id);
            if !in_sub && !sub_open {
                self.close_sub();
                if let Some((true, delay, close_delay)) = ctl {
                    let due = clock + delay;
                    self.sub.pending = Some(id.to_owned());
                    self.sub.open_at = Some(due);
                    self.sub.close_delay = close_delay;
                    out.due = Some(due);
                }
            }
            return out;
        }
        if self.under.as_deref() != Some(row) {
            return out;
        }
        self.under = None;
        if self.sub.pending.as_deref() == Some(id) {
            self.sub.pending = None;
            self.sub.open_at = None;
        }
        out.report = hover_on && !over_row && self.lit.as_deref() == Some(row);
        if out.report {
            self.lit = None;
        }
        let sub_open = !in_sub && self.sub.id.as_deref() == Some(id);
        if sub_open && self.sub.hovered && ctl.is_some() {
            let geom = self.sub_geometry();
            out.leave = Some(self.start_bridge(true, clock, geom));
            out.closed = self.sub.id.is_none();
        }
        out
    }

    /// Forgets that hovering opened the menu.
    pub(crate) fn forget_hover(&mut self) {
        self.hover = Default::default();
    }

    /// Resets the menu for a click or keyboard opening and seeds any default-open submenu.
    pub(crate) fn reset_open(&mut self, by_keys: bool, up: bool, clock: f64, default_sub: Option<&str>) {
        self.active = None;
        self.by_keys = by_keys;
        self.from_up = up;
        self.under = None;
        self.lit = None;
        self.opened_at = clock;
        self.forget_hover();
        self.sub = Default::default();
        if let Some(id) = default_sub {
            self.open_sub(id, false, false, 0.0);
            self.sub.reported = Some(id.to_owned());
        }
    }

    /// The pointer is back on the menu: stop closing and forget the way back.
    pub(crate) fn pointer_back(&mut self) {
        self.hover.close_at = None;
        self.hover.bridge = None;
    }

    /// The pointer is back on the submenu: stop closing and forget the way to its panel.
    pub(crate) fn sub_pointer_back(&mut self) {
        self.sub.close_at = None;
        self.sub.bridge = None;
    }

    /// Whether a click soon after hover opening keeps the menu open as a click menu.
    pub(crate) fn sticky_hover(&self, clock: f64) -> bool {
        self.hover.opened && clock - self.opened_at < STICKY_CLICK
    }

    /// Whether a hover menu is due to close at `clock`.
    pub(crate) fn closing_due(&self, clock: f64) -> bool {
        self.hover.close_at.is_some_and(|t| t <= clock)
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
            self.pointer_back();
            None
        } else {
            self.rest_pointer(at, clock, delay)
        }
    }

    /// Handles the pointer leaving the trigger of an open hover menu.
    pub(crate) fn trigger_left(&mut self, clock: f64, side: Side, close_delay: f64) -> Option<Leave> {
        if self.hover.opened && self.sub.id.is_none() {
            let geom = self.hover_geometry(side, close_delay);
            Some(self.start_bridge(false, clock, geom))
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

    /// Follows the pointer on its way to a popup. Returns what leaving the safe area asks for.
    pub(crate) fn pointer_left(&mut self, at: [f32; 2], clock: f64, geom: Option<Geometry>) -> Leave {
        self.pointer = at;
        let sub = self.sub.bridge.is_some();
        let Some(geom) = geom else {
            if sub {
                self.sub.id = None;
                return Leave::Stay;
            }
            self.hover.bridge = None;
            return Leave::Now;
        };
        let Some(bridge) = (if sub { self.sub.bridge.as_mut() } else { self.hover.bridge.as_mut() }) else {
            return Leave::Stay;
        };
        let step = bridge.step(at, false, clock, geom.side, geom.anchor, geom.panel);
        let close = if sub { &mut self.sub.close_at } else { &mut self.hover.close_at };
        match step {
            Step::Stay => {
                *close = None;
                Leave::Stay
            }
            Step::Wait => {
                let due = clock + BRIDGE_WAIT + geom.close_delay;
                *close = Some(due);
                Leave::After(due)
            }
            Step::Close if sub => {
                self.sub.bridge = None;
                if geom.close_delay <= 0.0 {
                    self.sub.id = None;
                    Leave::Stay
                } else {
                    let due = clock + geom.close_delay;
                    self.sub.close_at = Some(due);
                    Leave::After(due)
                }
            }
            Step::Close => {
                self.hover.bridge = None;
                if geom.close_delay <= 0.0 {
                    self.hover.close_at = None;
                    Leave::Now
                } else {
                    let due = clock + geom.close_delay;
                    self.hover.close_at = Some(due);
                    Leave::After(due)
                }
            }
        }
    }

    /// Steps a new bridge from the trigger to a popup.
    pub(crate) fn start_bridge(&mut self, sub: bool, clock: f64, geom: Option<Geometry>) -> Leave {
        let from = self.pointer;
        let Some(geom) = geom else {
            if sub {
                self.sub.bridge = None;
                return Leave::Stay;
            }
            self.hover.bridge = None;
            return Leave::Now;
        };
        let mut bridge = Bridge::new(from);
        let step = bridge.step(from, true, clock, geom.side, geom.anchor, geom.panel);
        match step {
            Step::Stay => {
                if sub {
                    self.sub.bridge = Some(bridge);
                    self.sub.close_at = None;
                } else {
                    self.hover.bridge = Some(bridge);
                    self.hover.close_at = None;
                }
                Leave::Stay
            }
            Step::Wait => {
                let due = clock + BRIDGE_WAIT + geom.close_delay;
                if sub {
                    self.sub.bridge = Some(bridge);
                    self.sub.close_at = Some(due);
                } else {
                    self.hover.bridge = Some(bridge);
                    self.hover.close_at = Some(due);
                }
                Leave::After(due)
            }
            Step::Close => {
                if sub {
                    self.sub.bridge = None;
                    if geom.close_delay <= 0.0 {
                        self.sub.id = None;
                        Leave::Stay
                    } else {
                        let due = clock + geom.close_delay;
                        self.sub.close_at = Some(due);
                        Leave::After(due)
                    }
                } else {
                    self.hover.bridge = None;
                    if geom.close_delay <= 0.0 {
                        self.hover.close_at = None;
                        Leave::Now
                    } else {
                        let due = clock + geom.close_delay;
                        self.hover.close_at = Some(due);
                        Leave::After(due)
                    }
                }
            }
        }
    }

    /// Starts closing the hover menu or submenu after its delay, or closes it now.
    pub(crate) fn start_close(&mut self, sub: bool, clock: f64, delay: f64) -> Leave {
        let at = if sub { self.sub.close_at } else { self.hover.close_at };
        if let Some(due) = at {
            return Leave::After(due);
        }
        if delay <= 0.0 {
            if sub {
                self.sub.id = None;
                return Leave::Stay;
            }
            return Leave::Now;
        }
        let due = clock + delay;
        if sub {
            self.sub.close_at = Some(due);
        } else {
            self.hover.close_at = Some(due);
        }
        Leave::After(due)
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
                m.sub_pointer_back();
                m.pointer_back();
            } else if m.sub.bridge.is_some() {
                touched = true;
                let geom = m.sub_geometry();
                sub_leave = Some(m.pointer_left(at, tx.clock(), geom));
                sub_closed = had_sub && m.sub.id.is_none();
            } else if m.hover.bridge.is_some() {
                touched = true;
                let geom = m.hover_geometry(side, close_delay);
                root_leave = Some(m.pointer_left(at, tx.clock(), geom));
            } else if inside_root {
                m.pointer_back();
                if had_sub && m.sub.hovered {
                    let delay = m.sub.close_delay;
                    sub_leave = Some(m.start_close(true, tx.clock(), delay));
                    sub_closed = had_sub && m.sub.id.is_none();
                }
            } else if had_sub && m.sub.hovered {
                let delay = m.sub.close_delay;
                sub_leave = Some(m.start_close(true, tx.clock(), delay));
                sub_closed = had_sub && m.sub.id.is_none();
            } else if m.sub.id.is_none() && m.hover.opened {
                root_leave = Some(m.start_close(false, tx.clock(), close_delay));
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
    {
        let m = (lens)(s.reborrow()).menus.entry(key.to_owned()).or_default();
        if open {
            m.sub.reported = Some(id.to_owned());
        } else if m.sub.reported.as_deref() == Some(id) {
            m.sub.reported = None;
        }
    }
    if let Some(toggle) = toggle {
        toggle(open).call(s, tx);
    }
}

pub(crate) fn default_sub_id(entries: &[Entry]) -> Option<String> {
    let mut at = 0usize;
    for entry in entries {
        match entry {
            Entry::Item(_) | Entry::Submenu { .. } => {
                if let Entry::Submenu { content, .. } = entry
                    && content.seeded()
                {
                    return Some(at.to_string());
                }
                at += 1;
            }
            Entry::RadioGroup(items) => at += items.len(),
            Entry::Label { .. } | Entry::Separator => {}
        }
    }
    None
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
    mount_el(format!("{prefix}-sub-{id}-report-{want}"), move |mut s, tx| {
        {
            let m = (rl)(s.reborrow()).menus.entry(rk.clone()).or_default();
            if want {
                m.sub.reported = Some(rid.clone());
            } else if m.sub.reported.as_deref() == Some(rid.as_str()) {
                m.sub.reported = None;
            }
        }
        if let Some(t) = &toggle {
            t(want).call(s, tx);
        }
    })
}

/// Copy and focus state of sensitive inputs, inline copies and their reveals.
#[derive(Default)]
pub(crate) struct SensitiveState {
    /// Masked clipboard texts showing their value.
    revealed: HashSet<String>,
    /// The inline copy control under the pointer.
    inline_hover: Option<String>,
    /// The inline copy control with focus, and whether the keyboard put it there.
    inline_focus: Option<(String, bool)>,
    /// Sensitive inputs with focus inside.
    focus: HashSet<String>,
    /// Sensitive inputs under the pointer.
    hover: HashSet<String>,
    /// Smoothed visibility of each sensitive input's copy button.
    opacity: RefCell<HashMap<String, Live<f32>>>,
}

/// How long the scrollbar of a dialog stays after the last scroll, in seconds.
const SCROLLBAR_SECS: f64 = 0.5;

/// A drag on a phone sheet, as Base UI's drawer follows it. Speeds are in points per millisecond.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Sheet {
    /// How far the sheet is below its place.
    pub y: f32,
    pub swiping: bool,
    /// The seconds the sheet takes to leave after a swipe that closes it.
    pub leaving: Option<f32>,
    /// The pointer's travel and the time at the first move. The sheet follows from there.
    start: Option<(f32, f64)>,
    last: Option<(f32, f64)>,
    rested: bool,
    speed: f32,
}

impl Sheet {
    pub(crate) fn grab(&mut self) {
        *self = Sheet { swiping: true, ..Sheet::default() };
    }

    pub(crate) fn pull(&mut self, travel: f32, now: f64) {
        let (from, _) = *self.start.get_or_insert((travel, now));
        let travel = travel - from;
        self.y = if travel < 0.0 { -(-travel).sqrt() } else { travel };
        if let Some((y, at)) = self.last.filter(|(_, at)| now > *at) {
            // One move that hardly moves can come right before the release and does not count.
            let resting = (self.y - y).abs() < 1.0;
            if resting && !std::mem::replace(&mut self.rested, resting) {
                return;
            }
            self.rested = resting;
            self.speed = (self.y - y) / millis(at, now).max(4.0);
        }
        self.last = Some((self.y, now));
    }

    /// Ends the drag. Returns whether the sheet closes; if not, it goes back to its place.
    pub(crate) fn release(&mut self, height: f32, now: f64) -> bool {
        self.swiping = false;
        let average = self.start.map_or(0.0, |(_, at)| self.y / millis(at, now).max(50.0));
        if self.y <= 0.0 || (average < 0.5 && self.y <= (height * 0.5).max(10.0)) {
            self.y = 0.0;
            return false;
        }
        let recent = self.last.is_some_and(|(_, at)| millis(at, now) <= 80.0);
        let speed = if recent && self.speed != 0.0 { self.speed } else { average };
        let left = height - self.y;
        let share = if left <= 0.0 || speed <= 0.2 {
            1.0
        } else {
            0.1 + 0.9 * ((left / speed.min(4.0)).clamp(80.0, 360.0) - 80.0) / 280.0
        };
        self.leaving = Some(share * 0.4);
        true
    }
}

fn millis(from: f64, to: f64) -> f32 {
    ((to - from) * 1000.0) as f32
}

/// Measured geometry and scroll state of dialogs and sheets.
#[derive(Default)]
struct DialogState {
    /// Dialogs whose description is condensed.
    condensed: HashSet<String>,
    desc_h: HashMap<String, f32>,
    sheets: HashMap<String, Sheet>,
    /// Dialogs whose content has the pointer over it.
    hovered: HashSet<String>,
    /// Dialogs whose content scrolled, and when their scrollbar goes.
    scrolled: HashMap<String, f64>,
    scroll: HashMap<String, [f32; 3]>,
    panel: HashMap<String, [f32; 4]>,
    /// Dialogs playing their closing animation, and when each finishes.
    closing: HashMap<String, f64>,
    /// Dialogs whose mounted panel is showing.
    shown: HashSet<String>,
    /// How each dialog opened last, until its closing period starts.
    opened: HashMap<String, Opening>,
}

/// When a dialog's panel appeared, and the seconds and easing it opens with.
struct Opening {
    at: f64,
    seconds: f32,
    easing: rune::Easing,
}

impl Ui {
    /// `access` reaches this value in your state.
    ///
    /// This turns on Rune's pretty wrapping for the whole app: a paragraph does not end on one short word. Kumo needs it
    /// for dialogs and descriptions. Use [`El::wrap_greedy`] to keep your own text out of it.
    pub fn new<S: 'static>(access: impl for<'a> Fn(&'a mut S) -> &'a mut Ui + 'static) -> Ui {
        rune::text::set_pretty_wrap(true);
        Ui {
            lens: std::rc::Rc::new(pin(move |s| access(s.downcast::<S>()))),
            invisible: HashSet::new(),
            copied: None,
            popups: PopupState::default(),
            group_focus: Rc::new(RefCell::new(HashMap::new())),
            toasts: crate::toast::Toasts::default(),
            sensitive: SensitiveState::default(),
            unfolded: Rc::default(),
            dialogs: DialogState::default(),
            resized: HashMap::new(),
            focused: HashSet::new(),
            flags: HashMap::new(),
            timers: Vec::new(),
            tabs: HashMap::new(),
            flow: HashMap::new(),
            visibility_dirty: false,
            now: 0.0,
            charts: HashMap::new(),
            menus: HashMap::new(),
            selects: HashMap::new(),
            preview_images: PreviewImages::new(),
            preview_shown: HashSet::new(),
            preview_json: HashMap::new(),
            measured_widths: HashMap::new(),
            preview_patches: HashMap::new(),
        }
    }

    /// Call this from the app's poll hook. It returns whether the view must be built again.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        self.now = clock;
        let mut changed = crate::base::set_screen_scale(tx.scale());
        changed |= self.popups.tick(clock, &self.invisible, tx);
        changed |= dropdown::poll(&mut self.menus, clock, tx);
        if self.visibility_dirty {
            self.visibility_dirty = false;
            changed = true;
        }
        changed |= toast::poll(self, clock, tx);
        changed |= crate::code::poll(tx);
        if self.copied.as_ref().is_some_and(|(_, until)| *until <= clock) {
            self.copied = None;
            tx.animated();
            changed = true;
        }
        let clipboard = self.toasts.clipboard.len();
        self.toasts.clipboard.retain(|t| t.due > clock);
        changed |= self.toasts.clipboard.len() != clipboard;
        let closing = self.dialogs.closing.len();
        self.dialogs.closing.retain(|_, until| *until > clock);
        changed |= self.dialogs.closing.len() != closing;
        let scrolled = self.dialogs.scrolled.len();
        self.dialogs.scrolled.retain(|_, until| *until > clock);
        if self.dialogs.scrolled.len() != scrolled {
            tx.animated();
            changed = true;
        }
        let before_timers = self.timers.len();
        let mut due = Vec::new();
        self.timers.retain(|timer| {
            if timer.2 <= clock {
                due.push((timer.0.clone(), timer.1));
                false
            } else {
                true
            }
        });
        for (key, on) in due {
            self.flags.insert(key, on);
        }
        changed |= self.timers.len() != before_timers;
        let mut active = false;
        let mut wake_tip: Option<f64> = None;
        for chart in self.charts.values_mut() {
            if chart.motion.step(clock)
                | chart.scene.step(clock)
                | chart.slices.step(clock)
                | chart.bubbles.step(clock)
                | (chart.until.get() > clock)
            {
                active = true;
            } else if chart.until.get() > 0.0 {
                chart.until.set(0.0);
                changed = true;
            }
            if chart.hide_at > 0.0 {
                if chart.hide_at <= clock {
                    chart.hide_at = 0.0;
                    chart.tip_shown.set(false);
                    chart.tip_hidden_at = clock;
                    tx.animated();
                    changed = true;
                } else {
                    wake_tip = Some(wake_tip.map_or(chart.hide_at, |w: f64| w.min(chart.hide_at)));
                }
            }
            if chart.move_tip(clock) {
                tx.animated();
                changed = true;
            } else if chart.tip_moves_at > 0.0 {
                wake_tip = Some(wake_tip.map_or(chart.tip_moves_at, |w: f64| w.min(chart.tip_moves_at)));
            }
        }
        if let Some(due) = wake_tip {
            tx.wake_at(due);
        }
        // The view builds after this poll and may start chart motion, so look again on the next frame.
        if active || (!self.charts.is_empty() && tx.input_waiting()) {
            tx.wake_after(std::time::Duration::ZERO);
        }
        changed |= active;
        self.wake(tx);
        let pending = self.preview_images.pending(tx);
        changed |= pending;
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

    /// Moves focus into the toasts and back when you press F6. Call it from the app's `on_key_capture` hook.
    ///
    /// Returns whether it used the key. While no toast shows, F6 stays free for the app.
    pub fn key_capture(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        toast::key_capture(self, ev, tx)
    }

    /// Copies `text` and shows the copied state for `seconds`.
    pub fn copy_for(&mut self, key: impl Into<String>, text: impl Into<String>, seconds: f64, tx: &mut Tx) {
        tx.copy(text.into());
        self.copied = Some((key.into(), tx.clock() + seconds));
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
        side: Side,
        seconds: f64,
        tx: &mut Tx,
    ) {
        tx.copy(text);
        let due = tx.clock() + seconds;
        self.copied = Some((key.to_owned(), due));
        if let Some(toast) = self.toasts.clipboard.iter_mut().find(|t| t.anchor == anchor) {
            toast.text = copied_text.to_owned();
            toast.side = side;
            toast.due = due;
            toast.bumps += 1;
        } else {
            self.toasts.clipboard.push(ClipboardToast {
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
            self.sensitive.focus.insert(key.to_owned());
        } else {
            self.sensitive.focus.remove(key);
        }
    }

    pub(crate) fn is_sensitive_focus(&self, key: &str) -> bool {
        self.sensitive.focus.contains(key)
    }

    pub(crate) fn set_sensitive_hover(&mut self, key: &str, inside: bool) {
        if inside {
            self.sensitive.hover.insert(key.to_owned());
        } else {
            self.sensitive.hover.remove(key);
        }
    }

    pub(crate) fn is_sensitive_hover(&self, key: &str) -> bool {
        self.sensitive.hover.contains(key)
    }

    pub(crate) fn sensitive_copy_opacity(&self, key: &str, visible: bool) -> Live<f32> {
        let target = if visible { 1.0 } else { 0.0015 };
        let live =
            self.sensitive.opacity.borrow_mut().entry(key.to_owned()).or_insert_with(|| Live::new(target)).clone();
        live.set(target);
        live
    }

    pub(crate) fn set_inline_hover(&mut self, key: &str, on: bool) {
        if on {
            self.sensitive.inline_hover = Some(key.to_owned());
        } else if self.sensitive.inline_hover.as_deref() == Some(key) {
            self.sensitive.inline_hover = None;
        }
    }

    pub(crate) fn set_inline_focus(&mut self, key: &str, on: bool, visible: bool) {
        if on {
            self.sensitive.inline_focus = Some((key.to_owned(), visible));
        } else if self.sensitive.inline_focus.as_ref().is_some_and(|(k, _)| k == key) {
            self.sensitive.inline_focus = None;
        }
    }

    /// Whether the inline copy control with `key` is hovered or keyboard-focused.
    pub(crate) fn inline_lit(&self, key: &str) -> bool {
        self.sensitive.inline_hover.as_deref() == Some(key)
            || self.sensitive.inline_focus.as_ref().is_some_and(|(k, visible)| k == key && *visible)
    }

    /// Whether the inline copy control with `key` was focused by pointer.
    pub(crate) fn inline_pointer_focus(&self, key: &str) -> bool {
        self.sensitive.inline_focus.as_ref().is_some_and(|(k, visible)| k == key && !visible)
    }

    /// Whether the sensitive input with `key` shows its value.
    pub(crate) fn is_revealed(&self, key: &str) -> bool {
        self.sensitive.revealed.contains(key)
    }

    pub(crate) fn toggle_revealed(&mut self, key: &str) {
        if !self.sensitive.revealed.remove(key) {
            self.sensitive.revealed.insert(key.to_owned());
        }
    }

    /// Whether `key` shows the copied state.
    pub fn is_copied(&self, key: &str) -> bool {
        self.copied.as_ref().is_some_and(|(k, _)| k == key)
    }

    pub(crate) fn clear_copied(&mut self, key: &str) {
        if self.copied.as_ref().is_some_and(|(k, _)| k == key) {
            self.copied = None;
        }
    }

    pub(crate) fn focus_child(&mut self, key: &str, child: usize, keyboard: bool) {
        self.group_focus.borrow_mut().insert(key.to_owned(), (child, keyboard));
    }

    pub(crate) fn blur_child(&mut self, key: &str, child: usize) {
        let mut focus = self.group_focus.borrow_mut();
        if matches!(focus.get(key), Some((at, _)) if *at == child) {
            focus.remove(key);
        }
    }

    pub(crate) fn is_visible(&self, key: &str) -> bool {
        !self.invisible.contains(key)
    }

    pub(crate) fn set_visible(&mut self, key: &str, on: bool) -> bool {
        let changed = if on { self.invisible.remove(key) } else { self.invisible.insert(key.to_owned()) };
        if changed {
            self.visibility_dirty = true;
        }
        changed
    }

    /// Whether the dialog's description is condensed.
    pub(crate) fn condensed(&self, key: &str) -> bool {
        self.dialogs.condensed.contains(key)
    }

    pub(crate) fn set_condensed(&mut self, key: &str, condensed: bool) {
        if condensed {
            self.dialogs.condensed.insert(key.to_owned());
        } else {
            self.dialogs.condensed.remove(key);
        }
    }

    pub(crate) fn desc_h(&self, key: &str) -> f32 {
        self.dialogs.desc_h.get(key).copied().unwrap_or(0.0)
    }

    pub(crate) fn set_desc_h(&mut self, key: &str, height: f32) {
        self.dialogs.desc_h.insert(key.to_owned(), height);
    }

    pub(crate) fn sheet(&self, key: &str) -> Sheet {
        self.dialogs.sheets.get(key).copied().unwrap_or_default()
    }

    pub(crate) fn sheet_mut(&mut self, key: &str) -> &mut Sheet {
        self.dialogs.sheets.entry(key.to_owned()).or_default()
    }

    /// Whether the scrollbar of the dialog's content shows.
    pub(crate) fn bar_shown(&self, key: &str) -> bool {
        self.dialogs.hovered.contains(key) || self.dialogs.scrolled.contains_key(key)
    }

    pub(crate) fn set_bar_hover(&mut self, key: &str, on: bool) {
        if on {
            self.dialogs.hovered.insert(key.to_owned());
        } else {
            self.dialogs.hovered.remove(key);
        }
    }

    pub(crate) fn scroll_pos(&self, key: &str) -> Option<[f32; 3]> {
        self.dialogs.scroll.get(key).copied()
    }

    pub(crate) fn set_scroll_pos(&mut self, key: &str, pos: [f32; 3], tx: &mut Tx) {
        if self.dialogs.scroll.get(key).is_some_and(|old| (old[0] - pos[0]).abs() >= 0.01) {
            self.dialogs.scrolled.insert(key.to_owned(), tx.clock() + SCROLLBAR_SECS);
            self.wake(tx);
        }
        let same = self.dialogs.scroll.get(key).is_some_and(|old| {
            (old[0] - pos[0]).abs() < 0.01 && (old[1] - pos[1]).abs() < 0.01 && (old[2] - pos[2]).abs() < 0.01
        });
        if !same {
            self.dialogs.scroll.insert(key.to_owned(), pos);
        }
    }

    pub(crate) fn panel_rect(&self, key: &str) -> Option<[f32; 4]> {
        self.dialogs.panel.get(key).copied()
    }

    pub(crate) fn set_panel_rect(&mut self, key: &str, rect: [f32; 4]) {
        let same = self.dialogs.panel.get(key).is_some_and(|old| {
            (old[0] - rect[0]).abs() < 0.01
                && (old[1] - rect[1]).abs() < 0.01
                && (old[2] - rect[2]).abs() < 0.01
                && (old[3] - rect[3]).abs() < 0.01
        });
        if !same {
            self.dialogs.panel.insert(key.to_owned(), rect);
        }
    }

    /// Records that the panel of the dialog `key` is on screen, for as long as it is. It opens in `seconds`.
    pub(crate) fn watch_dialog(&self, key: &str, panel: rune::El, seconds: f32, easing: rune::Easing) -> rune::El {
        let (lens, id) = (Rc::clone(&self.lens), key.to_owned());
        let (gone_lens, gone_id) = (Rc::clone(&self.lens), key.to_owned());
        panel
            .on_mount_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                let dialogs = &mut lens(s.reborrow()).dialogs;
                dialogs.shown.insert(id.clone());
                dialogs.opened.insert(id.clone(), Opening { at: tx.clock(), seconds, easing });
            }))
            .on_unmount_handler(rune::TxHandler::from_erased(move |mut s, _| {
                gone_lens(s.reborrow()).dialogs.shown.remove(&gone_id);
            }))
    }

    pub(crate) fn begin_close(&mut self, key: &str, seconds: f64, tx: &mut Tx) {
        self.dialogs.closing.insert(key.to_owned(), tx.clock() + seconds);
        self.wake(tx);
    }

    /// Takes over from a dialog panel that has gone: starts its closing period and forgets the panel.
    ///
    /// A panel that turns back before it is fully open needs only the share of `seconds` that it has opened by, as in a
    /// browser.
    fn take_closing(&mut self, key: &str, seconds: f64, tx: &mut Tx) {
        let share = self.dialogs.opened.remove(key).map_or(1.0, |o| {
            let passed = (tx.clock() - o.at) as f32 / o.seconds;
            o.easing.eval(passed.clamp(0.0, 1.0))
        });
        let seconds = seconds * f64::from(share);
        self.clear_dialog(key);
        self.begin_close(key, seconds, tx);
    }

    /// Stands in for a dialog while it plays its closing animation, as its fading panel does on the web: it holds the
    /// focus, which goes back to the trigger when the panel is gone. With `blocks` a cover swallows presses too.
    pub(crate) fn closing_shield(&self, key: &str, seconds: f64, blocks: bool, layer: &mut Vec<rune::El>) {
        if !self.dialogs.shown.contains(key) && !self.dialogs.closing.contains_key(key) {
            return;
        }
        let (lens, id) = (std::rc::Rc::clone(&self.lens), key.to_owned());
        let shield = rune::col()
            .key(format!("{key}-shield"))
            .role("none")
            .modal_trap()
            .focusable(true)
            .no_focus_ring()
            .on_mount_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).take_closing(&id, seconds, tx);
            }))
            .on_press(rune::TxHandler::any(|tx| tx.live_only()));
        // The modal reaches only its own empty box: Escape goes to the dialog below at once, and so do presses.
        let host = format!("{key}-shield-host");
        layer.push(
            rune::col()
                .key(host.clone())
                .absolute(0.0, 0.0)
                .size(0.0, 0.0)
                .child(shield.size(0.0, 0.0).modal_scope(host)),
        );
        if blocks {
            layer.push(
                rune::el()
                    .key(format!("{key}-cover"))
                    .role("none")
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .modal_exempt(true)
                    .preserve_focus_on_press(true)
                    .on_press(rune::TxHandler::any(|tx| tx.live_only())),
            );
        }
    }

    pub(crate) fn clear_dialog(&mut self, key: &str) {
        self.dialogs.shown.remove(key);
        self.dialogs.condensed.remove(key);
        self.dialogs.desc_h.remove(key);
        self.dialogs.sheets.remove(key);
        self.dialogs.hovered.remove(key);
        self.dialogs.scrolled.remove(key);
        self.dialogs.scroll.remove(key);
    }

    /// The size a resizable field was dragged to, if it has been.
    pub(crate) fn resized(&self, key: &str) -> Option<(f32, f32)> {
        self.resized.get(key).copied()
    }

    pub(crate) fn set_resized(&mut self, key: &str, size: (f32, f32)) {
        self.resized.insert(key.to_owned(), size);
    }

    pub(crate) fn focus_within(&self, key: &str) -> bool {
        self.focused.contains(key)
    }

    /// A named boolean, such as whether a group is loading.
    pub fn flag(&self, key: &str) -> bool {
        self.flags.get(key).copied().unwrap_or(false)
    }

    /// Sets a named boolean now, and drops the changes [`Ui::after_flag`] still had waiting for it.
    pub fn set_flag(&mut self, key: &str, on: bool) {
        self.timers.retain(|t| t.0 != key);
        self.flags.insert(key.to_owned(), on);
    }

    /// Sets a named boolean after `seconds`.
    pub fn after_flag(&mut self, key: &str, on: bool, seconds: f64, tx: &mut Tx) {
        self.timers.push((key.to_owned(), on, tx.clock() + seconds));
        self.wake(tx);
    }

    pub(crate) fn set_focus_within(&mut self, key: &str, inside: bool) {
        if inside {
            self.focused.insert(key.to_owned());
        } else {
            self.focused.remove(key);
        }
    }

    pub(crate) fn preview_images(&self) -> &PreviewImages {
        &self.preview_images
    }

    pub(crate) fn preview_shown(&self, key: &str) -> bool {
        self.preview_shown.contains(key)
    }

    pub(crate) fn show_preview(&mut self, key: &str) {
        self.preview_shown.insert(key.to_owned());
    }

    pub(crate) fn json_open(&self, key: &str, default: bool) -> bool {
        self.preview_json.get(key).copied().unwrap_or(default)
    }

    pub(crate) fn set_json_open(&mut self, key: &str, open: bool) {
        self.preview_json.insert(key.to_owned(), open);
    }

    pub(crate) fn preview_patch(&self, key: &str) -> Option<&PatchMemory> {
        self.preview_patches.get(key)
    }

    pub(crate) fn preview_patch_mut(&mut self, key: &str) -> &mut PatchMemory {
        self.preview_patches.entry(key.to_owned()).or_default()
    }

    pub(crate) fn measured_width(&self, key: &str) -> Option<f32> {
        self.measured_widths.get(key).copied()
    }

    pub(crate) fn set_measured_width(&mut self, key: &str, width: f32) {
        self.measured_widths.insert(key.to_owned(), width);
    }

    fn wake(&self, tx: &mut Tx) {
        let rest = self
            .copied
            .iter()
            .map(|c| c.1)
            .chain(self.timers.iter().map(|t| t.2))
            .chain(self.toasts.clipboard.iter().map(|t| t.due));
        let pops = self.popups.next_due();
        let closings = self.dialogs.closing.values().chain(self.dialogs.scrolled.values()).copied();
        if let Some(due) = rest.chain(pops).chain(closings).min_by(f64::total_cmp) {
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
