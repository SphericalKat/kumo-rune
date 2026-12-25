use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use rune::{BoolHandler, Image, ImageCache, ScrollGlide, Spring, StateAccess, Tx};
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
    tips: TipState,
    pop_hover: HashMap<String, PopHover>,
    invisible: HashSet<String>,
    pub(crate) copied: Option<(String, f64)>,
    pub(crate) arrows: HashMap<String, Arrow>,
    pub(crate) origins: HashMap<String, [f32; 2]>,
    pub(crate) sides: HashMap<String, rune::Side>,
    pub(crate) window: Option<[f32; 4]>,
    /// The focused child of each button group or toolbar, and whether the keyboard focused it.
    pub(crate) group_focus: Rc<RefCell<HashMap<String, (usize, bool)>>>,
    pub(crate) toasts: Vec<ToastItem>,
    pub(crate) toast_count: u64,
    pub(crate) toasts_hover: bool,
    pub(crate) toasts_focus: bool,
    pub(crate) toasts_leave_pending: bool,
    pub(crate) toasts_dirty: bool,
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
    /// Decoded pictures for the Artifacts previews.
    preview_images: PreviewImages,
    /// Files whose size consent gate has been accepted.
    preview_shown: HashSet<String>,
    /// Open or closed JSON preview nodes, keyed by file path and node path.
    preview_json: HashMap<String, bool>,
    /// The measured width of each Markdown preview table.
    preview_tables: HashMap<String, f32>,
    /// Dialogs whose description is condensed, and the measured height of each description.
    condensed: HashMap<String, bool>,
    desc_h: HashMap<String, f32>,
    sheet_drag: HashMap<String, f32>,
    scroll: HashMap<String, [f32; 3]>,
    panel: HashMap<String, [f32; 4]>,
    /// Dialogs playing their closing animation, and when each finishes.
    closing: HashMap<String, f64>,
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
    /// Scroll glides that start after a short delay, as a browser's smooth scroll does.
    scrolls: Vec<PendingScroll>,
    /// Measured node sizes and canvas state for each [`crate::Flow`].
    pub(crate) flow: HashMap<String, crate::flow::FlowMemory>,
    /// Whether a trigger scrolled in or out of view since the last poll.
    visibility_dirty: bool,
    /// The window's logical clock at the last poll.
    pub(crate) now: f64,
    /// Per-chart layout size, hover target and running animation.
    pub(crate) charts: HashMap<String, ChartMemory>,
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
        let mut options = rune::SvgRasterOptions::new(4096);
        for blob in crate::type_::FONTS {
            if let Ok(sfnt) = rune::text::decode_woff2(blob) {
                options = options.font_bytes(sfnt);
            }
        }
        let mut system_sans = false;
        for path in rune::text::fonts::system_fonts::system_font_files(&["arial"]) {
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("").to_ascii_lowercase();
            if matches!(name.as_str(), "arial.ttf" | "arial bold.ttf" | "arialbd.ttf")
                && let Ok(bytes) = std::fs::read(&path)
            {
                options = options.font_bytes(bytes);
                system_sans = true;
            }
        }
        options = options.fallback_family(if system_sans { "Arial" } else { crate::type_::FAMILIES.0 });
        let _ = ImageCache::set_default_svg_fonts_if_unset(&options);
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
    pub opened_by_key: bool,
    pub typing: String,
    pub typing_at: f64,
    pub anchor: Option<[f32; 4]>,
    pub pointer_focus: bool,
    pub keyboard_focus: bool,
    pub force_ring: bool,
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

/// The state a chart remembers between frames.
#[derive(Default)]
pub(crate) struct ChartMemory {
    pub width: f32,
    pub height: f32,
    pub origin: [f32; 2],
    pub started: Option<f64>,
    pub duration: f64,
    pub until: f64,
    pub hover: Option<ChartHover>,
    /// The tooltip's target and pointer position, and when it hides.
    pub tip: Option<ChartHover>,
    pub hide_at: f64,
    /// When the current map hover began, and the target that just left.
    pub hover_since: f64,
    pub hover_prev: Option<(usize, f64)>,
    /// Map roam offset and zoom factor.
    pub pan: [f32; 2],
    pub zoom: f32,
    pub last_pointer: Option<[f32; 2]>,
    /// The start and end of a time-series range drag, in local points.
    pub brush: Option<[f32; 2]>,
    /// The time-series drawing pose, the previous pose it moves from, and when the move began.
    pub pose_ok: Cell<bool>,
    pub pose_from: Cell<[f32; 8]>,
    pub pose_to: Cell<[f32; 8]>,
    pub pose_at: Cell<f64>,
    pub pose_until: Cell<f64>,
    /// The time-series series under the pointer, when emphasis began, and the one fading out.
    pub emph: Option<usize>,
    pub emph_at: f64,
    pub emph_left: Option<(usize, f64)>,
}

/// The focused child of a button group or toolbar, remembered in [`Ui`] by key.
pub(crate) struct FocusTrack {
    key: String,
    lens: Lens<Ui>,
    at: Option<(usize, bool)>,
}

impl FocusTrack {
    pub(crate) fn new(ui: &Ui, key: impl Into<String>) -> FocusTrack {
        let key = key.into();
        FocusTrack { at: ui.group_focus.borrow().get(&key).copied(), key, lens: Rc::clone(&ui.lens) }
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

pub(crate) struct PendingScroll {
    due: f64,
    key: String,
    x: f32,
    spring: Spring,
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

/// The highlight, the open submenu and the trigger's box of one menu.
#[derive(Clone, Debug, Default)]
pub(crate) struct MenuMemory {
    /// The highlighted item's id.
    pub active: Option<String>,
    /// The id of the submenu trigger whose submenu is open.
    pub sub: Option<String>,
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
    /// The submenu trigger's laid-out rect.
    pub sub_rect: Option<[f32; 4]>,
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
const HOVER_BRIDGE: f64 = 0.0;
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
    ///
    /// This turns on Rune's pretty wrapping for the whole app: a paragraph does not end on one short word. Kumo needs it
    /// for dialogs and descriptions. Use [`El::wrap_greedy`] to keep your own text out of it.
    pub fn new<S: 'static>(access: impl for<'a> Fn(&'a mut S) -> &'a mut Ui + 'static) -> Ui {
        rune::text::set_pretty_wrap(true);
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
            group_focus: Rc::new(RefCell::new(HashMap::new())),
            toasts: Vec::new(),
            toast_count: 0,
            toasts_hover: false,
            toasts_focus: false,
            toasts_leave_pending: false,
            toasts_dirty: false,
            clipboard: Vec::new(),
            revealed: HashSet::new(),
            inline_hover: None,
            inline_focus: None,
            sensitive_focus: HashSet::new(),
            folding: HashMap::new(),
            preview_images: PreviewImages::new(),
            preview_shown: HashSet::new(),
            preview_json: HashMap::new(),
            preview_tables: HashMap::new(),
            condensed: HashMap::new(),
            desc_h: HashMap::new(),
            sheet_drag: HashMap::new(),
            scroll: HashMap::new(),
            panel: HashMap::new(),
            closing: HashMap::new(),
            resized: HashMap::new(),
            focused: HashSet::new(),
            flags: HashMap::new(),
            timers: Vec::new(),
            tabs: HashMap::new(),
            scrolls: Vec::new(),
            flow: HashMap::new(),
            visibility_dirty: false,
            now: 0.0,
            charts: HashMap::new(),
            menus: HashMap::new(),
            selects: HashMap::new(),
        }
    }

    /// Call this from the app's poll hook. It returns whether the view must be built again.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        self.now = clock;
        let mut changed = self.tick(clock, tx);
        if self.visibility_dirty {
            self.visibility_dirty = false;
            changed = true;
        }
        changed |= toast::poll(self, clock, tx);
        if self.copied.as_ref().is_some_and(|(_, until)| *until <= clock) {
            self.copied = None;
            tx.animated();
            changed = true;
        }
        let clipboard = self.clipboard.len();
        self.clipboard.retain(|t| t.due > clock);
        changed |= self.clipboard.len() != clipboard;
        let folds = self.folding.len();
        self.folding.retain(|_, shut| *shut > clock);
        changed |= self.folding.len() != folds;
        let closing = self.closing.len();
        self.closing.retain(|_, until| *until > clock);
        changed |= self.closing.len() != closing;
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
            if chart.until > clock || chart.pose_until.get() > clock {
                active = true;
            } else if chart.until > 0.0 {
                chart.until = 0.0;
                changed = true;
            }
            if chart.hide_at > 0.0 {
                if chart.hide_at <= clock {
                    chart.hide_at = 0.0;
                    chart.tip = None;
                    changed = true;
                } else {
                    wake_tip = Some(wake_tip.map_or(chart.hide_at, |w: f64| w.min(chart.hide_at)));
                }
            }
        }
        if let Some(due) = wake_tip {
            tx.wake_at(due);
        }
        if active {
            changed = true;
            tx.wake_after(std::time::Duration::ZERO);
        }
        let mut due = Vec::new();
        let mut i = 0;
        while i < self.scrolls.len() {
            if self.scrolls[i].due <= clock {
                due.push(self.scrolls.remove(i));
            } else {
                i += 1;
            }
        }
        for scroll in due {
            tx.scroll_to_glide(scroll.key, scroll.x, 0.0, ScrollGlide::new().spring(scroll.spring));
        }
        self.wake(tx);
        changed |= self.preview_images.pending(tx);
        changed
    }

    /// Starts a horizontal scroll glide after 45 ms, as a browser's smooth scroll does.
    pub(crate) fn scroll_later(&mut self, key: String, x: f32, spring: Spring, tx: &mut Tx) {
        self.scrolls.push(PendingScroll { due: tx.clock() + 0.045, key, x, spring });
        self.wake(tx);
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
        self.copy_for(key, text, COPIED_SECS, tx);
    }

    pub(crate) fn copy_within(&mut self, key: &str, text: &str, seconds: f64, tx: &mut Tx) {
        self.copy_for(key, text, seconds, tx);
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

    pub(crate) fn preview_table_width(&self, key: &str) -> Option<f32> {
        self.preview_tables.get(key).copied()
    }

    pub(crate) fn set_preview_table_width(&mut self, key: &str, width: f32) {
        self.preview_tables.insert(key.to_owned(), width);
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
        let changed = if on { self.invisible.remove(key) } else { self.invisible.insert(key.to_owned()) };
        if changed {
            self.visibility_dirty = true;
        }
        changed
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
        let same = self.scroll.get(key).is_some_and(|old| {
            (old[0] - pos[0]).abs() < 0.01 && (old[1] - pos[1]).abs() < 0.01 && (old[2] - pos[2]).abs() < 0.01
        });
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

    pub(crate) fn begin_close(&mut self, key: &str, seconds: f64, tx: &mut Tx) {
        self.closing.insert(key.to_owned(), tx.clock() + seconds);
        self.wake(tx);
    }

    /// Swallows presses while a dialog plays its closing animation, as its fading scrim does on the web.
    pub(crate) fn closing_shield(&self, key: &str, layer: &mut Vec<rune::El>) {
        if self.closing.contains_key(key) {
            layer.push(
                rune::col()
                    .key(format!("{key}-shield"))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .w_full()
                    .h_full()
                    .role("none")
                    .on_press(rune::TxHandler::any(|tx| tx.live_only())),
            );
        }
    }

    pub(crate) fn clear_dialog(&mut self, key: &str) {
        self.condensed.remove(key);
        self.desc_h.remove(key);
        self.sheet_drag.remove(key);
        self.scroll.remove(key);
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

    /// Sets a named boolean.
    pub fn set_flag(&mut self, key: &str, on: bool) {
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
            .chain(self.folding.values().copied())
            .chain(self.timers.iter().map(|t| t.2))
            .chain(self.clipboard.iter().map(|t| t.due));
        let tip = self.tips.pending.iter().map(|t| t.1).chain(self.tips.closing.iter().map(|t| t.1));
        let pops = self.pop_hover.values().flat_map(|p| [p.due_open, p.due_close]).flatten();
        let scrolls = self.scrolls.iter().map(|s| s.due);
        let closings = self.closing.values().copied();
        if let Some(due) = rest.chain(tip).chain(pops).chain(scrolls).chain(closings).min_by(f64::total_cmp) {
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
