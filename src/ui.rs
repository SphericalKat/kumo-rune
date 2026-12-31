use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, CopyError, Curve, Easing, El, KeyEvent, KeyHandler, Live, Side, StateAccess, Transition,
    Tx, TxHandler, el,
};
use rune_headless::Lens;

use crate::Theme;
use crate::artifacts::ArtifactsMemory;
use crate::chart::motion::Motion;
use crate::dropdown;
use crate::dropdown::hover::{Hover, Sub};
use crate::popup::PopupState;
use crate::theme::ChartTheme;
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
    /// The tab that Tab enters on in each tab bar, by key.
    pub(crate) tab_stops: TabStops,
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
    /// The window's logical clock at the last poll.
    pub(crate) now: f64,
    /// Per-chart layout size, hover target and running animation.
    pub(crate) charts: HashMap<String, ChartMemory>,
    /// Pictures, consent gates and layouts of the Artifacts block.
    pub(crate) artifacts: ArtifactsMemory,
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
    /// The rect of the element an open list is anchored to by key.
    pub element: Option<[f32; 4]>,
    /// The rect of the open list, so a press inside it does not close it.
    pub list: Option<[f32; 4]>,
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

/// Identifies the active theme so charts reset when switching between any two schemes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ThemeStamp {
    pub dark: bool,
    pub canvas: Color,
    pub brand: Color,
    pub chart: ChartTheme,
}

impl ThemeStamp {
    pub(crate) fn of(k: &Theme) -> Self {
        Self { dark: k.dark, canvas: k.canvas, brand: k.brand, chart: k.chart }
    }
}

/// The state a chart remembers between frames.
#[derive(Default)]
pub(crate) struct ChartMemory {
    pub mounted: bool,
    pub width: f32,
    pub height: f32,
    pub origin: [f32; 2],
    pub committed_edge: [f32; 2],
    /// When the entrance began, how long it takes, and when the chart stops redrawing for it.
    pub started: Cell<Option<f64>>,
    pub duration: Cell<f64>,
    pub until: Cell<f64>,
    /// Whether the last build showed the loading placeholder.
    pub loading: Cell<bool>,
    /// The colour scheme of the last build. ECharts plays the entrance again when it changes.
    pub theme_stamp: Cell<Option<ThemeStamp>>,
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
    /// Starts the entrance unless it already began. Returns whether it just started.
    pub(crate) fn enter(&self, clock: f64, seconds: f64) -> bool {
        if self.started.get().is_none() {
            self.duration.set(seconds);
            self.restart(clock);
            true
        } else {
            false
        }
    }

    /// Starts the shimmer when the chart begins to load. It has no end, unless it stands `still`.
    /// Returns whether loading just started.
    pub(crate) fn load(&self, clock: f64, still: bool) -> bool {
        if !self.loading.replace(true) {
            self.duration.set(if still { 0.0 } else { f64::INFINITY });
            self.restart(clock);
            true
        } else {
            false
        }
    }

    /// Stops background animation when a chart unmounts so `Ui::poll` does not keep waking for it.
    pub(crate) fn unmount(&mut self) {
        self.mounted = false;
        self.until.set(0.0);
        self.loading.set(false);
        self.hide_at = 0.0;
        self.tip_moves_at = 0.0;
        self.hover.set(None);
        self.outside.set(true);
    }

    /// Points the tooltip at `next`, or hides it 100 ms later as ECharts does.
    /// Returns whether visible tooltip state changed immediately (requiring a view commit).
    pub(crate) fn point_tip(&mut self, next: Option<ChartHover>, tx: &mut Tx) -> bool {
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
            true
        } else {
            if self.tip_shown.get() && self.hide_at == 0.0 {
                self.hide_at = clock + 0.1;
                tx.wake_at(self.hide_at);
            }
            false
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

    /// A tooltip with nothing to say. As in ECharts it goes at once but follows the pointer, so the next one glides
    /// from there.
    pub(crate) fn float_empty(&self, x: f32, y: f32) -> El {
        self.float(el(), x, y).opacity(1.0).opacity_motion(Anim::INSTANT).offset_motion(Anim::INSTANT)
    }

    pub(crate) fn restart(&self, clock: f64) {
        self.started.set(Some(clock));
        self.until.set(clock + self.duration.get());
    }

    /// Remembers where the chart lies. As ECharts does, it counts its size in whole points.
    /// Returns whether the stored geometry changed in a way that affects view output.
    pub(crate) fn place(&mut self, [x, y, w, h]: [f32; 4]) -> bool {
        let was_mounted = self.mounted;
        self.mounted = true;
        let next_w = w.round();
        let next_h = h.round();
        let new_edge = [x, y].map(crate::base::to_pixel_edge);
        let edge_changed = (self.committed_edge[0] - new_edge[0]).abs() > 0.001
            || (self.committed_edge[1] - new_edge[1]).abs() > 0.001;
        let tooltip_active = self.hover.get().is_some() || self.stale.get().is_some();
        let origin_changed = tooltip_active && self.origin != [x, y];
        let size_changed = self.width != next_w || self.height != next_h;
        self.origin = [x, y];
        self.width = next_w;
        self.height = next_h;
        let changed = !was_mounted || size_changed || edge_changed || origin_changed;
        if changed {
            self.committed_edge = new_edge;
        }
        changed
    }

    /// The box that holds what the chart draws. A browser puts a canvas on whole pixels of the screen.
    pub(crate) fn canvas(&self) -> El {
        let [x, y] = self.committed_edge;
        el().key("canvas").absolute(x, y).w(self.width).h(self.height)
    }

    /// Remembers the part of the chart under the pointer.
    ///
    /// In ECharts, a pointer that leaves a chart and comes straight back to the same part does not highlight it.
    /// Returns whether highlight target or hover presence changed.
    pub(crate) fn hover_on(&self, next: Option<ChartHover>) -> bool {
        let old_lit = self.lit().map(|h| h.target);
        let old_some = self.hover.get().is_some();
        self.hover.set(next);
        let (target, left) = (next.map(|hover| hover.target), self.outside.replace(false));
        if self.last.replace(target) != target {
            self.muted.set(false);
        } else if left {
            self.muted.set(target.is_some());
        }
        self.lit().map(|h| h.target) != old_lit || self.hover.get().is_some() != old_some
    }

    /// Remembers that the pointer left the chart. Returns whether hover state changed.
    pub(crate) fn hover_out(&self) -> bool {
        let had = self.hover.replace(None).is_some();
        self.outside.set(true);
        had
    }

    /// What to highlight.
    pub(crate) fn lit(&self) -> Option<ChartHover> {
        self.hover.get().filter(|_| !self.muted.get())
    }

    /// Remembers what the pointer is on, and lets a tooltip go that stayed after a change of colour scheme.
    /// Returns whether the stored hover or stale state changed.
    pub(crate) fn point_at(&self, next: Option<ChartHover>) -> bool {
        let old_hover = self.hover.replace(next);
        let old_stale = self.stale.replace(None);
        old_hover != next || old_stale.is_some()
    }

    /// Takes note of the colour scheme, and says whether it changed.
    ///
    /// Kumo makes a new ECharts chart then: the entrance plays again, and the pointer, the zoom and the selection of
    /// the old chart are gone.
    pub(crate) fn scheme(&self, stamp: ThemeStamp, now: f64) -> bool {
        let switched = self.theme_stamp.replace(Some(stamp)).is_some_and(|old| old != stamp);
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
    pub fade_left: f32,
    pub fade_right: f32,
    pub widths: Vec<f32>,
}

/// The tab a tab bar's Tab key enters on, and what the bar last saw.
#[derive(Clone, Debug, Default)]
struct TabStop {
    /// The last tab that had focus, or the selected tab after a selection change while focus was outside.
    index: usize,
    /// The selected tab at the last build.
    selected: usize,
    /// Whether focus is on a tab of this bar.
    in_bar: bool,
    /// The labels of the tabs at the last build, so the entry can follow its tab when tabs move.
    labels: Vec<String>,
}

/// The tab that Tab enters on in each tab bar, by key. Clones share the same memory.
#[derive(Clone, Default)]
pub(crate) struct TabStops(Rc<RefCell<HashMap<String, TabStop>>>);

impl TabStops {
    /// The tab that Tab enters on in the bar `key`, given its tab `labels` and `selected` tab.
    ///
    /// The entry follows its tab when other tabs move. It falls back to the selected tab when its
    /// tab is gone. A selection change moves the entry to the selected tab only while focus is outside the bar.
    pub(crate) fn entry(&self, key: &str, selected: usize, labels: &[&str]) -> usize {
        let mut stops = self.0.borrow_mut();
        let stop = stops.entry(key.to_owned()).or_insert_with(|| TabStop {
            index: selected,
            selected,
            in_bar: false,
            labels: Vec::new(),
        });
        // The app moved its selection when the tab it selected last time is not the one it selects now.
        let moved = follow(&stop.labels, labels, stop.selected) != Some(selected);
        stop.index =
            if moved && !stop.in_bar { selected } else { follow(&stop.labels, labels, stop.index).unwrap_or(selected) };
        stop.selected = selected;
        stop.labels = labels.iter().map(|label| label.to_string()).collect();
        stop.index
    }

    /// Remembers that tab `index` of the bar `key` gained or lost focus.
    pub(crate) fn note_focus(&self, key: &str, index: usize, on: bool) {
        let mut stops = self.0.borrow_mut();
        let stop = stops.entry(key.to_owned()).or_default();
        stop.in_bar = on;
        if on {
            stop.index = index;
        }
    }
}

/// Where the tab at `index` of the last build is now, in `labels`.
///
/// It keeps `index` when its label is unchanged or when the tab count is unchanged, so a renamed tab stays.
/// Otherwise it takes the tab with the same label that is nearest to `index`, or none when no tab has that label.
fn follow(old: &[String], labels: &[&str], index: usize) -> Option<usize> {
    let before = old.get(index).filter(|name| !name.is_empty());
    if before.is_some_and(|name| labels.get(index) == Some(&name.as_str())) {
        return Some(index);
    }
    if old.len() == labels.len() && index < labels.len() {
        return Some(index);
    }
    let name = before?;
    labels
        .iter()
        .enumerate()
        .filter(|(_, label)| **label == name.as_str())
        .map(|(at, _)| at)
        .min_by_key(|at| at.abs_diff(index))
}

/// The highlight, the open submenu and the trigger's box of one menu.
#[derive(Clone, Debug, Default)]
pub(crate) struct MenuMemory {
    /// The highlighted item's id.
    pub active: Option<String>,
    /// Whether the keyboard opened the menu, which highlights its first item.
    pub by_keys: bool,
    /// Whether the last close of the menu came from a key. `reset_open` clears it, so it lasts while the menu is closed.
    pub closed_by_keys: bool,
    /// Whether a key opened the open submenu.
    pub sub_opened_by_keys: bool,
    /// Whether a key closed the last submenu.
    pub sub_closed_by_keys: bool,
    /// Whether the keyboard opened the menu with Up, which highlights its last item.
    pub from_up: bool,
    /// The trigger's laid-out rect.
    pub trigger_rect: Option<[f32; 4]>,
    /// The rect the popup is placed against, when `anchor` names another element or a rect.
    pub anchor_rect: Option<[f32; 4]>,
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
    /// How far the sheet has moved along its swipe direction. A positive value moves it toward the closing edge.
    pub y: f32,
    pub swiping: bool,
    /// The seconds the sheet takes to leave after a swipe that closes it.
    pub leaving: Option<f32>,
    /// The time of the first move. The average speed of the swipe counts from there.
    started: Option<f64>,
    last: Option<(f32, f64)>,
    rested: bool,
    speed: f32,
}

impl Sheet {
    pub(crate) fn grab(&mut self) {
        *self = Sheet { swiping: true, ..Sheet::default() };
    }

    /// Follows the finger. `travel` is how far it moved along the swipe direction, from the origin that the
    /// swipe member set. Movement against the direction is damped with a square root, as Base UI does.
    pub(crate) fn pull(&mut self, travel: f32, now: f64) {
        self.started.get_or_insert(now);
        self.y = if travel > 0.0 { travel } else { -(-travel).sqrt() };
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

    /// Ends the drag. `size` is the sheet's size along the swipe direction. Returns whether the sheet closes;
    /// if not, it goes back to its place.
    pub(crate) fn release(&mut self, size: f32, now: f64) -> bool {
        self.swiping = false;
        let average = self.started.map_or(0.0, |at| self.y / millis(at, now).max(50.0));
        if self.y <= 0.0 || (average < 0.5 && self.y <= (size * 0.5).max(10.0)) {
            self.y = 0.0;
            return false;
        }
        let recent = self.last.is_some_and(|(_, at)| millis(at, now) <= 80.0);
        let speed = if recent && self.speed != 0.0 { self.speed } else { average };
        let left = size - self.y;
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
    /// Per dialog: whether a finger on its scrim moved the page. A `RefCell` because the builder holds `&Ui`.
    scrim_pan: RefCell<HashMap<String, Rc<Cell<bool>>>>,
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
    /// The control that gets the focus when the closing shield of a dialog goes, and whether the keyboard closed it.
    returns: HashMap<String, (String, bool)>,
}

/// When a dialog's panel appeared, and the seconds and easing it opens with.
struct Opening {
    at: f64,
    seconds: f32,
    easing: rune::Easing,
}

/// The anchored toast that a copy shows beside its control.
pub(crate) struct CopyToast {
    pub(crate) anchor: String,
    pub(crate) text: String,
    pub(crate) side: Side,
}

impl Ui {
    /// `access` reaches this value in your state.
    ///
    /// This turns on Rune's pretty wrapping for the whole app: a paragraph does not end on one short word.
    /// Kumo needs it for dialogs and descriptions. Use [`El::wrap_greedy`] to keep your own text out of it.
    pub fn new<S: 'static>(access: impl for<'a> Fn(&'a mut S) -> &'a mut Ui + 'static) -> Ui {
        rune::text::set_pretty_wrap(true);
        Ui {
            lens: std::rc::Rc::new(pin(move |s| access(s.downcast::<S>()))),
            invisible: HashSet::new(),
            copied: None,
            popups: PopupState::default(),
            group_focus: Rc::new(RefCell::new(HashMap::new())),
            tab_stops: TabStops::default(),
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
            now: 0.0,
            charts: HashMap::new(),
            menus: HashMap::new(),
            selects: HashMap::new(),
            artifacts: ArtifactsMemory::default(),
        }
    }

    /// Call this from the app's poll hook. It returns whether the view must be built again.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        self.now = clock;
        let scale_changed = crate::base::set_screen_scale(tx.scale());
        if scale_changed {
            for chart in self.charts.values_mut() {
                chart.committed_edge = chart.origin.map(crate::base::to_pixel_edge);
            }
        }
        let mut changed = scale_changed;
        changed |= self.popups.tick(clock, &self.invisible, tx);
        changed |= dropdown::poll(&mut self.menus, clock, tx);
        changed |= toast::poll(self, clock, tx);
        changed |= crate::code::poll(tx);
        changed |= crate::flow::poll(&mut self.flow, clock, tx);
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
        let mut any_mounted = false;
        let mut wake_tip: Option<f64> = None;
        let visible = tx.window_visible();
        for chart in self.charts.values_mut() {
            if !chart.mounted {
                continue;
            }
            any_mounted = true;
            let until_active = chart.until.get() > clock && (!chart.loading.get() || visible);
            if chart.motion.step(clock)
                | chart.scene.step(clock)
                | chart.slices.step(clock)
                | chart.bubbles.step(clock)
                | until_active
            {
                active = true;
            } else if chart.until.get() > 0.0 && chart.until.get() <= clock {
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
        if active || (any_mounted && tx.input_waiting()) {
            tx.wake_after(std::time::Duration::ZERO);
        }
        changed |= active;
        self.wake(tx);
        changed |= self.artifacts.poll(clock, tx);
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

    /// Moves focus into the toasts and back when you press F6.
    ///
    /// Call it with the event and `tx` from the app's `on_key_capture` hook.
    /// Without that call, F6 does nothing.
    /// Returns whether it used the key. While no toast shows, it returns `false` and leaves F6 to the app.
    pub fn key_capture(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        toast::key_capture(self, ev, tx)
    }

    /// Copies `text`, then calls `done` on a later frame with whether the clipboard took it.
    ///
    /// `done` does not run when a newer copy replaced this one: the newer one reports its own result.
    pub(crate) fn copy_then(
        text: impl Into<String>,
        tx: &mut Tx,
        done: impl FnOnce(StateAccess<'_>, &mut Tx, bool) + 'static,
    ) {
        tx.copy_then_erased(text, move |s, result, tx| match result {
            Err(CopyError::Superseded) => {}
            result => done(s, tx, result.is_ok()),
        });
    }

    /// Copies `text` and shows the copied state for `seconds`.
    ///
    /// The copied state shows only after the clipboard takes the text. When the clipboard refuses it, nothing shows.
    pub fn copy_for(&mut self, key: impl Into<String>, text: impl Into<String>, seconds: f64, tx: &mut Tx) {
        self.copy_shown(key.into(), text.into(), seconds, None, None, tx);
    }

    /// Copies `text` and, once the clipboard takes it, shows the copied state for `key`.
    ///
    /// With `toast`, a toast beside its anchor shows as well. `then` runs only after a successful copy.
    pub(crate) fn copy_shown(
        &mut self,
        key: String,
        text: String,
        seconds: f64,
        toast: Option<CopyToast>,
        then: Option<TxHandler>,
        tx: &mut Tx,
    ) {
        let lens = Rc::clone(&self.lens);
        Ui::copy_then(text, tx, move |mut s, tx, worked| {
            let ui = lens(s.reborrow());
            if !worked {
                ui.clear_copied(&key);
                tx.animated();
                return;
            }
            ui.show_copied(key, seconds, toast, tx);
            if let Some(then) = &then {
                then.call(s, tx);
            }
        });
    }

    /// Marks `key` copied for `seconds` from now, and bumps or adds the anchored toast.
    fn show_copied(&mut self, key: String, seconds: f64, toast: Option<CopyToast>, tx: &mut Tx) {
        tx.animated();
        let due = tx.clock() + seconds;
        if let Some(CopyToast { anchor, text, side }) = toast {
            if let Some(toast) = self.toasts.clipboard.iter_mut().find(|t| t.anchor == anchor) {
                toast.text = text;
                toast.side = side;
                toast.due = due;
                toast.bumps += 1;
            } else {
                self.toasts.clipboard.push(ClipboardToast { anchor, text, side, due, bumps: 0 });
            }
        }
        self.copied = Some((key, due));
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
        if on { self.invisible.remove(key) } else { self.invisible.insert(key.to_owned()) }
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

    /// The cell that notes whether a finger on dialog `key`'s scrim moved the page.
    pub(crate) fn scrim_pan(&self, key: &str) -> Rc<Cell<bool>> {
        Rc::clone(self.dialogs.scrim_pan.borrow_mut().entry(key.to_owned()).or_default())
    }

    pub(crate) fn set_bar_hover(&mut self, key: &str, on: bool) -> bool {
        if on { self.dialogs.hovered.insert(key.to_owned()) } else { self.dialogs.hovered.remove(key) }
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

    pub(crate) fn set_panel_rect(&mut self, key: &str, rect: [f32; 4]) -> bool {
        let same = self.dialogs.panel.get(key).is_some_and(|old| {
            (old[0] - rect[0]).abs() < 0.01
                && (old[1] - rect[1]).abs() < 0.01
                && (old[2] - rect[2]).abs() < 0.01
                && (old[3] - rect[3]).abs() < 0.01
        });
        if !same {
            self.dialogs.panel.insert(key.to_owned(), rect);
        }
        !same
    }

    /// Records that the panel of the dialog `key` is on screen, for as long as it is. It opens in `seconds`.
    pub(crate) fn watch_dialog(&self, key: &str, panel: rune::El, seconds: f32, easing: rune::Easing) -> rune::El {
        let (lens, id) = (Rc::clone(&self.lens), key.to_owned());
        let (gone_lens, gone_id) = (Rc::clone(&self.lens), key.to_owned());
        panel
            .on_mount_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                let dialogs = &mut lens(s.reborrow()).dialogs;
                dialogs.shown.insert(id.clone());
                dialogs.returns.remove(&id);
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
    ///
    /// With `final_focus`, the focus goes to that control when the shield goes, not to the trigger.
    pub(crate) fn closing_shield(
        &self,
        key: &str,
        seconds: f64,
        blocks: bool,
        final_focus: Option<String>,
        layer: &mut Vec<rune::El>,
    ) {
        if !self.dialogs.shown.contains(key) && !self.dialogs.closing.contains_key(key) {
            return;
        }
        let (lens, id) = (std::rc::Rc::clone(&self.lens), key.to_owned());
        let (lens_gone, gone_id) = (std::rc::Rc::clone(&self.lens), key.to_owned());
        let shield = rune::col()
            .key(format!("{key}-shield"))
            .role("none")
            .modal_trap()
            .focusable(true)
            .no_focus_ring()
            .on_mount_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                let ui = lens(s.reborrow());
                ui.take_closing(&id, seconds, tx);
                if let Some(target) = &final_focus {
                    ui.dialogs.returns.insert(id.clone(), (target.clone(), tx.by_keys()));
                }
            }))
            .on_unmount_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                // A dialog that opened meanwhile keeps the focus.
                let dialogs = &mut lens_gone(s.reborrow()).dialogs;
                let pending = dialogs.returns.remove(&gone_id);
                if let Some((target, ring)) = pending.filter(|_| dialogs.shown.is_empty()) {
                    tx.return_focus(target, ring);
                }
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
