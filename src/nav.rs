use std::rc::Rc;

use rune::live::Property;
use rune::{
    Anim, BoolHandler, Color, Cursor, Curve, EditLens, El, Key, KeyEvent, KeyHandler, LayoutHandler,
    OverscrollBehavior, ScrollPos, StateAccess, TextEdit, Tx, TxHandler, col, el, row,
};
use rune_headless::{self as headless, Lens};

use crate::base::{
    EASE, EASE_OUT, FAST, On, PRESS_DOWN, PRESS_UP, SHADOW_SM, Size, fade, glyph, hover_ink, keyboard_rings, landed,
    oklab_stops, on, press_fill_feel, press_ink_feel, pressed_tone, recolor, ringed, say, selection_color,
    smooth_scroll_axis, still,
};
use crate::display::browser_focus;
use crate::input::bare;
use crate::type_::{BASE, SM, XS, tabular, weight};
use crate::ui::lens;
use crate::{Button, Select, Theme, Ui, icons};

struct TabEntry {
    label: String,
    content: Option<El>,
    disabled: bool,
}

/// A row of pages, one of them open.
///
/// ```
/// # use kumo_rune::{Tabs, Theme, Ui};
/// struct App { ui: Ui }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui) };
/// let k = Theme::light();
/// let _ = Tabs::new(&app.ui, "docs", "Documentation", 0).tab("Overview").tab("Settings").build(k);
/// ```
pub struct Tabs<'a> {
    ui: &'a Ui,
    key: String,
    label: String,
    selected: usize,
    tabs: Vec<TabEntry>,
    size: Size,
    underline: bool,
    activate_on_focus: bool,
    change: Option<On<usize>>,
    scroll_start: String,
    scroll_end: String,
}

impl<'a> Tabs<'a> {
    /// Screen readers read `label` as the row's name.
    pub fn new(ui: &'a Ui, key: impl Into<String>, label: impl Into<String>, selected: usize) -> Tabs<'a> {
        Tabs {
            ui,
            key: key.into(),
            label: label.into(),
            selected,
            tabs: Vec::new(),
            size: Size::Base,
            underline: false,
            activate_on_focus: false,
            change: None,
            scroll_start: "Scroll tabs left".into(),
            scroll_end: "Scroll tabs right".into(),
        }
    }

    /// Adds a tab that shows `label`, after the tabs already added.
    pub fn tab(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        self.tabs.push(TabEntry { label, content: None, disabled: false });
        self
    }

    /// A tab whose label is any element, such as an icon, text and a badge. Screen readers read its text.
    pub fn tab_with(mut self, content: El) -> Self {
        self.tabs.push(TabEntry { label: String::new(), content: Some(content), disabled: false });
        self
    }

    /// Turns off the tab added last.
    pub fn disabled(mut self) -> Self {
        if let Some(tab) = self.tabs.last_mut() {
            tab.disabled = true;
        }
        self
    }

    /// `Size::Sm` is the small row; every other size is the normal one.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Marks the open tab with a line instead of a raised surface.
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    /// Arrow keys open the tab they move to, instead of only moving focus.
    pub fn activate_on_focus(mut self, on: bool) -> Self {
        self.activate_on_focus = on;
        self
    }

    /// Screen reader names for the two overflow buttons.
    pub fn scroll_labels(mut self, start: impl Into<String>, end: impl Into<String>) -> Self {
        self.scroll_start = start.into();
        self.scroll_end = end.into();
        self
    }

    /// Runs with the 0-based index of the tab someone opens.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.change = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        if self.tabs.is_empty() {
            return el().hidden(true);
        }
        // Kumo's default selects the first enabled tab, and a disabled tab never opens.
        let selected = match self.tabs.get(self.selected) {
            Some(tab) if !tab.disabled => self.selected,
            _ => self.tabs.iter().position(|tab| !tab.disabled).unwrap_or(0),
        };
        let small = matches!(self.size, Size::Xs | Size::Sm);
        let font = weight(if small { XS } else { BASE }, 500.0);
        let (h, pad, radius, gap, root_h) = match (self.underline, small) {
            (false, false) => (36.0, 10.0, 8.0, 0.0, 36.0),
            (false, true) => (26.0, 8.0, 6.0, 0.0, 26.0),
            (true, false) => (24.0, 8.0, 4.0, 16.0, 30.0),
            (true, true) => (20.0, 6.0, 4.0, 16.0, 26.0),
        };
        let scroll = self.ui.tabs.get(&self.key).cloned().unwrap_or_default();
        let (overflow, can_start, can_end) = (scroll.overflowing, scroll.start, scroll.end);
        let slide = Curve::tween_proportional(0.2, EASE);
        let list_key = format!("{}-list", self.key);
        let marks_h = if self.underline { root_h - 1.0 } else { h };
        let mut marks = row()
            .pin(Some(0.0), Some(0.0), Some(0.0), if self.underline { None } else { Some(0.0) })
            .h(marks_h)
            .gap(gap)
            .inert()
            .a11y_hidden();
        let mark = if self.underline {
            recolor(el().pin(Some(0.0), None, None, Some(0.0)).h(2.0).fill(k.brand), Property::Fill, k.brand, slide)
        } else {
            let mark = el().pin(Some(0.0), Some(0.0), None, Some(0.0)).radius(radius).fill(k.base);
            recolor(ringed(mark, 1.0, k.line, SHADOW_SM), Property::Fill, k.base, slide)
        };
        if scroll.widths.len() == self.tabs.len() {
            let left = scroll.widths[..selected].iter().sum::<f32>() + gap * selected as f32;
            let mark = mark.key(format!("{}-mark", self.key)).animated_changes().mount_whole();
            let mark = mark.offset(left, 0.0).offset_motion(slide).animated_width(scroll.widths[selected], slide);
            marks = marks.child(mark);
        } else {
            // The first frame, before the tabs are measured.
            for (i, tab) in self.tabs.iter().enumerate() {
                let ghost = match &tab.content {
                    Some(content) => content.clone().inert().a11y_hidden().layer_opacity(0.0),
                    None => say(tab.label.clone(), font, Color::TRANSPARENT),
                };
                let slot = row().h(marks_h).px(pad).child(ghost);
                let here = (i == selected).then(|| mark.clone().pin(Some(0.0), None, Some(0.0), Some(0.0)));
                marks = marks.child(slot.children(here));
            }
        }
        let ui_lens = Rc::clone(&self.ui.lens);
        let st_key = self.key.clone();
        let count = self.tabs.len();
        let stops = self.ui.tab_stops.clone();
        let labels: Vec<&str> = self.tabs.iter().map(|tab| tab.label.as_str()).collect();
        let entry = stops.entry(&self.key, selected, &labels);
        let inset = if self.underline { 0.0 } else { 2.0 };
        let items = self.tabs.into_iter().enumerate().map(|(i, tab)| {
            let ink = if i == selected { k.text_default } else { k.text_subtle };
            let mut e = still(row())
                .h(h)
                .items_center()
                .px(pad)
                .radius(radius)
                .unselectable()
                .cursor(if tab.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
                .hover_group_pointer();
            e = match tab.content {
                Some(content) => e.child(content),
                None => e.child(say(tab.label.clone(), font, ink).a11y_hidden().group_color(if tab.disabled {
                    ink
                } else {
                    k.text_default
                })),
            };
            if self.underline {
                e = e.hover_fill(if tab.disabled { Color::TRANSPARENT } else { k.tint });
            }
            if !tab.disabled {
                e = if self.underline { press_fill_feel(e, k.interact) } else { press_ink_feel(e, k) };
            }
            let ring = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).inert();
            let ring = ring.focus_ring(2.0, if self.underline { 0.0 } else { -2.0 }, k.brand);
            e = e.children(keyboard_rings(ring));
            if tab.disabled {
                e = e.layer_opacity(0.5);
            }
            let (layout_lens, layout_key) = (Rc::clone(&ui_lens), st_key.clone());
            e = e.on_layout_handler(LayoutHandler::from_erased(move |mut s, rect, tx| {
                let width = rect[2];
                let ui = layout_lens(s.reborrow());
                let state = ui.tabs.entry(layout_key.clone()).or_default();
                state.widths.resize(count, 0.0);
                if (state.widths[i] - width).abs() > 0.01 {
                    state.widths[i] = width;
                } else {
                    tx.live_only();
                }
            }));
            // A browser scrolls a tab that the keyboard focuses into view at once.
            let (ui_lens, st_key, view_key) = (Rc::clone(&ui_lens), self.key.clone(), list_key.clone());
            let stops = stops.clone();
            e = e.chain_on_focus_change_handler(BoolHandler::from_erased(move |s, on, tx| {
                stops.note_focus(&st_key, i, on);
                let target = ui_lens(s).tabs.get(&st_key).and_then(|state| {
                    let target = tab_scroll_target(state.viewport, &state.widths, state.offset, i, inset, gap)?;
                    Some(target.round().clamp(0.0, state.max))
                });
                if let Some(target) = target.filter(|_| on && tx.focus_visible()) {
                    tx.scroll_to_instant(view_key.clone(), target, 0.0);
                } else {
                    tx.live_only();
                }
            }));
            headless::TabItem::new(i.to_string(), tab.label).aria_disabled(tab.disabled).trigger(e)
        });
        let mut tabs = headless::Tabs::new(self.key.clone())
            .label(self.label)
            .selected(selected)
            .activation(if self.activate_on_focus {
                headless::TabActivation::Automatic
            } else {
                headless::TabActivation::Manual
            })
            .tabs(items)
            .tablist(row().gap(gap).h(h).w_fit().focus_group_active(format!("{}-tab-{entry}", self.key)));
        let (change, ui_lens, st_key, view_key) =
            (self.change, Rc::clone(&self.ui.lens), self.key.clone(), list_key.clone());
        tabs = tabs.on_select_handler(Rc::new(move |mut s, i, _, tx| {
            let target = {
                let ui = ui_lens(s.reborrow());
                ui.tabs
                    .get(&st_key)
                    .and_then(|state| tab_scroll_target(state.viewport, &state.widths, state.offset, i, inset, gap))
            };
            if let Some(target) = target {
                smooth_scroll_axis(view_key.clone(), 0, target, tx);
            }
            if let Some(f) = &change {
                f(i).call(s.reborrow(), tx);
            }
        }));
        let list = tabs.build_tablist();
        let content = row().w_fit().h(marks_h).items_start().child(marks).child(list);
        let mut view = row()
            .key(list_key.clone())
            .scroll_x()
            .shrink()
            .scroll_margin(48.0)
            .scroll_mouse_drag(true)
            .overscroll_behavior_x(OverscrollBehavior::Contain)
            .cursor(if overflow { Cursor::Grab } else { Cursor::Default });
        if self.underline {
            view = view.h(root_h - 1.0);
        } else {
            view = view.h(h + 8.0).my(-4.0).mx(-2.0).px(2.0).py(4.0);
        }
        let ui_lens = Rc::clone(&self.ui.lens);
        let st_key = self.key.clone();
        view = view.on_scroll_offset_handler(move |mut s: StateAccess, pos: ScrollPos, tx: &mut Tx| {
            let max = pos.max[0].max(0.0);
            let offset = pos.offset[0].clamp(0.0, max);
            let viewport = pos.viewport[0];
            let overflowing = max > 1.0;
            let start = offset > 1.0;
            let end = max - offset > 1.0;
            let ui = ui_lens(s.reborrow());
            let same = ui.tabs.get(&st_key).is_some_and(|state| {
                state.overflowing == overflowing
                    && state.start == start
                    && state.end == end
                    && (state.offset - offset).abs() <= 0.01
                    && (state.max - max).abs() <= 0.01
                    && (state.viewport - viewport).abs() <= 0.01
            });
            if same {
                tx.live_only();
            } else {
                let flags = ui
                    .tabs
                    .get(&st_key)
                    .is_some_and(|state| state.overflowing != overflowing || state.start != start || state.end != end);
                if flags {
                    tx.animated();
                }
                let state = ui.tabs.entry(st_key.clone()).or_default();
                state.overflowing = overflowing;
                state.start = start;
                state.end = end;
                state.offset = offset;
                state.max = max;
                state.viewport = viewport;
            }
        });
        if overflow {
            let left = scroll.offset.clamp(0.0, 48.0);
            let right = (scroll.max - scroll.offset).clamp(0.0, 48.0);
            view = view.clip_fade_x_linear(left, right);
        }
        let view = view.child(content);
        if self.underline {
            let bar = row().w_fit().h(root_h).shrink().min_w(0.0);
            return bar.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).child(view);
        }
        let bar = row().w_fit().h(h).radius(radius).fill(k.recessed).shrink().min_w(0.0);
        let mut root = ringed(bar, 1.0, fade(k.hairline, 0.7), &[]).child(view);
        for left in [true, false] {
            root = root.child(scroll_button(
                self.ui,
                &self.key,
                &list_key,
                left,
                if left { can_start } else { can_end },
                if left { &self.scroll_start } else { &self.scroll_end },
                small,
                h,
                radius,
                k,
            ));
        }
        root
    }
}

fn tabs_scroll_size(viewport: f32, widths: &[f32]) -> f32 {
    let container = viewport.round();
    let mut total = 0.0;
    for width in widths {
        let width = width.round();
        if total + width > container {
            return if total > 0.0 { total } else { container };
        }
        total += width;
    }
    (container * 0.8).floor().max(80.0)
}

pub(crate) fn tab_scroll_target(
    viewport: f32,
    widths: &[f32],
    offset: f32,
    i: usize,
    pad: f32,
    gap: f32,
) -> Option<f32> {
    let tab_width = *widths.get(i)?;
    let before: f32 = widths[..i].iter().sum();
    let left = pad + before + gap * i as f32 - offset;
    let right = left + tab_width;
    let max_pad = ((viewport - tab_width) / 2.0).max(0.0);
    let pad_left = 48.0f32.min(max_pad);
    let pad_right = 48.0f32.min(max_pad);
    let delta = if left < pad_left {
        left - pad_left
    } else if right > viewport - pad_right {
        right - (viewport - pad_right)
    } else {
        0.0
    };
    (delta.abs() >= 1.0).then_some(offset + delta)
}

#[allow(clippy::too_many_arguments)]
fn scroll_button(
    ui: &Ui,
    key: &str,
    list_key: &str,
    left: bool,
    visible: bool,
    label: &str,
    small: bool,
    h: f32,
    radius: f32,
    k: &Theme,
) -> El {
    let (width, span, inner_radius) = if small { (32.0, 20.0, 4.0) } else { (40.0, 24.0, 6.0) };
    let ckey = format!("{key}-scroll-{}", if left { "start" } else { "end" });
    let stops = [(0.0, k.recessed), (0.5, fade(k.recessed, 0.95)), (1.0, fade(k.recessed, 0.0))];
    let angle = if left { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 };
    let ui_lens = Rc::clone(&ui.lens);
    let st_key = key.to_owned();
    let view_key = list_key.to_owned();
    let mut button = row()
        .key(ckey.clone())
        .pin(if left { Some(0.0) } else { None }, Some(0.0), if left { None } else { Some(0.0) }, Some(0.0))
        .w(width)
        .h(h)
        .radius(radius)
        .items_center()
        .linear_gradient(angle, oklab_stops(&stops))
        .animated_changes()
        .instant_entrances()
        .opacity(if visible { 1.0 } else { 0.0 })
        .opacity_motion(Curve::tween_proportional(0.15, EASE))
        .role("button")
        .label(label)
        .focusable(visible)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .press_group()
        .on_press(TxHandler::from_erased(move |mut s, tx| {
            let ui = ui_lens(s.reborrow());
            let (viewport, widths, offset, max) = ui
                .tabs
                .get(&st_key)
                .map(|state| (state.viewport, state.widths.clone(), state.offset, state.max))
                .unwrap_or_default();
            let distance = tabs_scroll_size(viewport, &widths);
            let offset = offset.clamp(0.0, max.max(0.0));
            let target = if left { (offset - distance).max(0.0) } else { offset + distance };
            let target = target.clamp(0.0, max.max(0.0));
            smooth_scroll_axis(view_key.clone(), 0, target, tx);
        }));
    if left {
        button = button.justify_start();
    } else {
        button = button.justify_end();
    }
    if !visible {
        button = button.a11y_hidden();
    }
    let color_motion = Curve::tween_proportional(FAST, EASE);
    let icon = hover_ink(
        glyph(if left { &icons::SCROLL_LEFT } else { &icons::SCROLL_RIGHT }, 14.0, k.text_subtle),
        k.text_subtle,
        k.text_default,
        color_motion,
    )
    .group_press()
    .press_scale(0.92)
    .press_color(pressed_tone(k.text_default))
    .press_motion(PRESS_DOWN, PRESS_UP);
    let inner = row()
        .size(span, span)
        .radius(inner_radius)
        .items_center()
        .justify_center()
        .hover_group_pointer()
        .hover_motion(color_motion, color_motion)
        .focus_ring_for(ckey, 2.0, 0.0, k.brand)
        .child(icon);
    let inner = if left { inner.ml(4.0) } else { inner.mr(4.0) };
    button.child(landed(inner))
}

/// The open page of a [`Pagination`] and the number being typed.
///
/// Keep one in your app state and pass it to [`Pagination::new`].
///
/// ```
/// # use kumo_rune::PageState;
/// let mut page = PageState::new(1);
/// page.set_page(3);
/// assert_eq!(page.page(), 3);
/// ```
#[derive(Clone, Debug)]
pub struct PageState {
    page: usize,
    edit: TextEdit,
    size_select: headless::SelectState,
    page_select: headless::SelectState,
    /// The names of the button under the pointer and of the one with the focus.
    raised: [Option<String>; 2],
}

impl PageState {
    /// Pages count from 1.
    pub fn new(page: usize) -> PageState {
        PageState {
            page,
            edit: TextEdit::new(page.to_string()),
            size_select: headless::SelectState::new(),
            page_select: headless::SelectState::new(),
            raised: [None, None],
        }
    }

    /// The open page, counting from 1.
    pub fn page(&self) -> usize {
        self.page
    }

    /// Moves to `page` from outside the controls; the typed page number follows.
    pub fn set_page(&mut self, page: usize) {
        self.page = page;
        self.edit.replace_text(page.to_string());
    }
}

/// Kumo's default page sizes.
const DEFAULT_PAGE_SIZES: [usize; 4] = [25, 50, 100, 250];

/// Screen reader names for the pagination controls.
///
/// The labels are plain data; keep them with your app's text or build them once.
///
/// ```
/// # use kumo_rune::{PageState, Pagination, PaginationLabels, Theme};
/// struct App { page: PageState }
/// let app = App { page: PageState::new(1) };
/// let k = Theme::light();
/// let labels = PaginationLabels { next_page: "Next".into(), ..PaginationLabels::default() };
/// let _ = Pagination::new("results", &app.page, 4, |s: &mut App| &mut s.page)
///     .total(100, 25)
///     .labels(labels)
///     .build(k);
/// ```
#[derive(Clone, Debug)]
pub struct PaginationLabels {
    /// The accessible name of the button bar. "Pagination" by default.
    pub navigation: String,
    /// The text before the page size selector. Empty shows none.
    pub per_page: String,
    /// The accessible name of the first-page button.
    pub first_page: String,
    /// The accessible name of the previous-page button.
    pub previous_page: String,
    /// The accessible name of the next-page button.
    pub next_page: String,
    /// The accessible name of the last-page button.
    pub last_page: String,
    /// The accessible name of the page number field or select.
    pub page_number: String,
    /// The accessible name of the page size select.
    pub page_size: String,
}

impl Default for PaginationLabels {
    fn default() -> Self {
        PaginationLabels {
            navigation: "Pagination".into(),
            per_page: "Per page:".into(),
            first_page: "First page".into(),
            previous_page: "Previous page".into(),
            next_page: "Next page".into(),
            last_page: "Last page".into(),
            page_number: "Page number".into(),
            page_size: "Page size".into(),
        }
    }
}

/// How the full controls choose a page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageSelector {
    /// A text field that takes a page number.
    #[default]
    Input,
    /// A select of every page number up to the last page.
    Dropdown,
}

enum InfoPart {
    Auto,
    Text(String),
    Custom(El),
}

enum Part {
    Info(InfoPart),
    Separator,
    PageSize { value: usize, options: Vec<usize>, change: On<usize> },
    Controls,
    Row(Vec<Part>),
}

/// Sub-parts of a [`Pagination`], for a compound layout.
///
/// The [`Pagination`] holds the state; `Parts` only describes the layout of its row.
///
/// ```
/// # use kumo_rune::{PageState, Pagination, Parts, Theme};
/// struct App { page: PageState, per_page: usize }
/// let app = App { page: PageState::new(1), per_page: 25 };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Pagination::new("results", &app.page, 4, |s: &mut App| &mut s.page)
///     .total(100, app.per_page)
///     .row(|parts: Parts| {
///         parts.controls().separator().page_size(app.per_page, |s: &mut App, size: usize| s.per_page = size)
///     })
///     .build_with(k, &mut layer);
/// ```
#[derive(Default)]
pub struct Parts {
    parts: Vec<Part>,
}

impl Parts {
    /// A vertical line between two parts.
    pub fn separator(mut self) -> Self {
        self.parts.push(Part::Separator);
        self
    }

    /// A "Per page:" label and a select of the default page sizes, 25, 50, 100 and 250. `f` receives the chosen size.
    pub fn page_size<S: 'static>(self, value: usize, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.page_size_options(value, DEFAULT_PAGE_SIZES, f)
    }

    /// A "Per page:" label and a select of your page sizes. `f` receives the chosen size.
    pub fn page_size_options<S: 'static>(
        mut self,
        value: usize,
        options: impl IntoIterator<Item = usize>,
        f: impl Fn(&mut S, usize) + 'static,
    ) -> Self {
        self.parts.push(Part::PageSize { value, options: options.into_iter().collect(), change: on(f) });
        self
    }

    /// The first, previous, page number, next and last controls.
    pub fn controls(mut self) -> Self {
        self.parts.push(Part::Controls);
        self
    }
}

type Go = Rc<dyn for<'s, 't> Fn(StateAccess<'s>, Option<usize>, &'t mut Tx)>;

struct PagerCtx<'a> {
    key: String,
    state: &'a PageState,
    access: Lens<PageState>,
    page: usize,
    max_page: usize,
    total_count: Option<usize>,
    has_next_page: Option<bool>,
    known_total: bool,
    simple: bool,
    page_selector: PageSelector,
    labels: PaginationLabels,
    range: String,
}

/// Buttons and a field that move between pages.
///
/// Keep the [`PageState`] in your app state. It holds the open page and the number being typed.
///
/// ```
/// # use kumo_rune::{PageState, Pagination, Theme};
/// struct App { page: PageState, shown: usize }
/// let app = App { page: PageState::new(1), shown: 1 };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Pagination::new("results", &app.page, 10, |s: &mut App| &mut s.page)
///     .total(100, 10)
///     .on_change(|s: &mut App, page| s.shown = page)
///     .build_with(k, &mut layer);
/// # let _ = app.shown;
/// ```
pub struct Pagination<'a> {
    key: String,
    state: &'a PageState,
    access: Lens<PageState>,
    pages: usize,
    per_page: Option<usize>,
    total_count: Option<usize>,
    has_next_page: Option<bool>,
    info: Option<String>,
    simple: bool,
    page_selector: PageSelector,
    labels: PaginationLabels,
    change: Option<On<usize>>,
    parts: Vec<Part>,
    compound: bool,
}

impl<'a> Pagination<'a> {
    /// `access` reaches the [`PageState`] in your state; `pages` is the number of the last page.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &'a PageState,
        pages: usize,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut PageState + 'static,
    ) -> Pagination<'a> {
        Pagination {
            key: key.into(),
            state,
            access: lens(access),
            pages: pages.max(1),
            per_page: None,
            total_count: None,
            has_next_page: None,
            info: None,
            simple: false,
            page_selector: PageSelector::Input,
            labels: PaginationLabels::default(),
            change: None,
            parts: Vec::new(),
            compound: false,
        }
    }

    /// Quiet text at the start of the row, such as "Showing 1-10 of 100".
    pub fn info(mut self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.info = Some(text.clone());
        self.parts.push(Part::Info(InfoPart::Text(text)));
        self
    }

    /// The automatic "Showing X-Y of Z" text, in a compound layout.
    pub fn info_auto(mut self) -> Self {
        self.compound = true;
        self.parts.push(Part::Info(InfoPart::Auto));
        self
    }

    /// Any element of your own as the info text, in a compound layout.
    pub fn info_el(mut self, content: El) -> Self {
        self.compound = true;
        self.parts.push(Part::Info(InfoPart::Custom(content)));
        self
    }

    /// A vertical line between two parts, in a compound layout.
    pub fn separator(mut self) -> Self {
        self.compound = true;
        self.parts.push(Part::Separator);
        self
    }

    /// A "Per page:" label and select of the default page sizes, in a compound layout.
    pub fn page_size<S: 'static>(self, value: usize, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.page_size_options(value, DEFAULT_PAGE_SIZES, f)
    }

    /// A "Per page:" label and select of your page sizes, in a compound layout.
    pub fn page_size_options<S: 'static>(
        mut self,
        value: usize,
        options: impl IntoIterator<Item = usize>,
        f: impl Fn(&mut S, usize) + 'static,
    ) -> Self {
        self.compound = true;
        self.parts.push(Part::PageSize { value, options: options.into_iter().collect(), change: on(f) });
        self
    }

    /// The page controls, in a compound layout.
    pub fn controls(mut self) -> Self {
        self.compound = true;
        self.parts.push(Part::Controls);
        self
    }

    /// A row of parts, in a compound layout.
    pub fn row(mut self, f: impl FnOnce(Parts) -> Parts) -> Self {
        self.compound = true;
        self.parts.push(Part::Row(f(Parts::default()).parts));
        self
    }

    /// The number of items on a page, for the automatic info text.
    pub fn per_page(mut self, per_page: usize) -> Self {
        self.per_page = Some(per_page);
        self
    }

    /// The total number of items, for the automatic info text and the last page.
    pub fn total_count(mut self, count: usize) -> Self {
        self.total_count = Some(count);
        self
    }

    /// The total count and page size together.
    pub fn total(mut self, count: usize, per_page: usize) -> Self {
        self.total_count = Some(count);
        self.per_page = Some(per_page);
        self
    }

    /// Whether another page exists when the total is unknown. Hides the first, last and page number controls.
    pub fn has_next_page(mut self, has_next: bool) -> Self {
        self.has_next_page = Some(has_next);
        self
    }

    /// Shows only the previous and next buttons.
    pub fn simple(mut self) -> Self {
        self.simple = true;
        self
    }

    /// Screen reader names for the navigation and its controls.
    pub fn labels(mut self, labels: PaginationLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Chooses a text field or a select for the page number.
    pub fn page_selector(mut self, selector: PageSelector) -> Self {
        self.page_selector = selector;
        self
    }

    /// Runs with the new page number when someone moves to another page.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.change = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        self.build_with(k, &mut Vec::new())
    }

    /// Builds a pagination whose page size or page number select puts its popup in `layer`.
    pub fn build_with(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let total_count = self.total_count;
        let known_total = total_count.is_some();
        let unknown_total = !known_total && self.has_next_page.is_some();
        let per_page = self.per_page;
        let max_page = if unknown_total {
            usize::MAX
        } else if let Some(total) = total_count {
            let per = per_page.unwrap_or(1).max(1);
            total.div_ceil(per).max(1)
        } else {
            self.pages.max(1)
        };
        let page = self.state.page;
        let (access, change) = (Rc::clone(&self.access), self.change);
        let go: Go = Rc::new(move |mut s: StateAccess<'_>, target: Option<usize>, tx: &mut Tx| {
            let state = access(s.reborrow());
            let next = match target {
                Some(p) if unknown_total => p.max(1),
                Some(p) => p.clamp(1, max_page),
                None => state.page,
            };
            let moved = next != state.page;
            state.set_page(next);
            if let Some(f) = change.as_ref().filter(|_| moved) {
                f(next).call(s, tx);
            }
        });
        let ctx = PagerCtx {
            key: self.key.clone(),
            state: self.state,
            access: Rc::clone(&self.access),
            page,
            max_page,
            total_count,
            has_next_page: self.has_next_page,
            known_total,
            simple: self.simple || unknown_total,
            page_selector: self.page_selector,
            labels: self.labels,
            range: showing_range(page, per_page, total_count),
        };
        if self.compound {
            let mut row = row().w_full().items_center().gap(8.0);
            for part in self.parts {
                row = row.child(render_part(part, &ctx, &go, k, layer));
            }
            return row;
        }
        let info = match self.info {
            Some(text) => info_box(Some(say(text, SM, k.text_subtle)), true),
            None => match total_count.filter(|&total| total > 0) {
                Some(total) => info_box(Some(auto_info(&ctx.range, total, k)), true),
                None => info_box(None, true),
            },
        };
        row().key(self.key).w_full().items_center().gap(8.0).child(info).child(controls(&ctx, &go, k, layer))
    }
}

fn showing_range(page: usize, per_page: Option<usize>, total_count: Option<usize>) -> String {
    let page = page as i64;
    let per = per_page.map(|n| n as i64);
    let total = total_count.unwrap_or(0) as i64;
    let lower = page * per.unwrap_or(1) - per.unwrap_or(0) + 1;
    let upper = (page * per.unwrap_or(0)).min(total);
    format!("{lower}-{upper}")
}

fn info_box(content: Option<El>, grow: bool) -> El {
    let mut e = el();
    if grow {
        e = e.grow(1.0).live_region(rune::LiveRegion::Polite);
    }
    match content {
        Some(content) => e.child(content),
        None => e,
    }
}

fn auto_info(range: &str, total: usize, k: &Theme) -> El {
    row()
        .items_center()
        .child(say("Showing ", SM, k.text_subtle))
        .child(say(range, tabular(SM), k.text_subtle))
        .child(say(" of ", SM, k.text_subtle))
        .child(say(total.to_string(), tabular(SM), k.text_subtle))
}

fn render_part(part: Part, ctx: &PagerCtx, go: &Go, k: &Theme, layer: &mut Vec<El>) -> El {
    match part {
        Part::Info(info) => {
            let content = match info {
                InfoPart::Auto => {
                    ctx.total_count.filter(|&total| total > 0).map(|total| auto_info(&ctx.range, total, k))
                }
                InfoPart::Text(text) => Some(say(text, SM, k.text_subtle)),
                InfoPart::Custom(content) => Some(content),
            };
            info_box(content, false)
        }
        Part::Separator => el().w(1.0).h(24.0).mx(8.0).fill(k.hairline),
        Part::PageSize { value, options, change } => page_size(ctx, value, &options, &change, k, layer),
        Part::Controls => controls(ctx, go, k, layer),
        Part::Row(parts) => {
            let mut row = row().items_center().gap(8.0);
            for part in parts {
                row = row.child(render_part(part, ctx, go, k, layer));
            }
            row
        }
    }
}

fn page_select_lens(
    access: Lens<PageState>,
    pick: fn(&mut PageState) -> &mut headless::SelectState,
) -> Lens<headless::SelectState> {
    Rc::new(move |s| pick(access(s)))
}

fn size_select(s: &mut PageState) -> &mut headless::SelectState {
    &mut s.size_select
}

fn number_select(s: &mut PageState) -> &mut headless::SelectState {
    &mut s.page_select
}

fn page_size(
    ctx: &PagerCtx,
    value: usize,
    options: &[usize],
    change: &On<usize>,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let current = value.to_string();
    let mut select = Select::lensed(
        format!("{}-page-size", ctx.key),
        &ctx.labels.page_size,
        &ctx.state.size_select,
        page_select_lens(Rc::clone(&ctx.access), size_select),
    )
    .current(Some(current.as_str()))
    .menu_min(0.0);
    for option in options {
        let text = option.to_string();
        select = select.option(text.clone(), text);
    }
    let change = Rc::clone(change);
    select = select.on_choose_handler(Rc::new(move |s, id, tx| {
        if let Ok(size) = id.parse::<usize>() {
            change(size).call(s, tx);
        }
    }));
    let mut line = row().items_center().gap(8.0);
    if !ctx.labels.per_page.is_empty() {
        line = line.child(say(ctx.labels.per_page.clone(), SM, k.text_subtle));
    }
    line.child(select.build(k, layer))
}

fn controls(ctx: &PagerCtx, go: &Go, k: &Theme, layer: &mut Vec<El>) -> El {
    let page = ctx.page;
    let at_start = page <= 1;
    let at_end = if ctx.known_total { page >= ctx.max_page } else { ctx.has_next_page != Some(true) };
    let button = |icon, name: &str, to: usize, off: bool, first: bool, last: bool| {
        let go = Rc::clone(go);
        let line = k.line;
        let focus = k.focus_soft();
        // The page this button leads to is its last: it turns off, and a browser then drops the focus.
        let ends =
            if first || name == ctx.labels.previous_page { to <= 1 } else { ctx.known_total && to >= ctx.max_page };
        let e = Button::icon_only(icon, name)
            .icon_size(16.0)
            .joined(!first, !last)
            .ringless()
            .focus_ring(0.0, Color::TRANSPARENT)
            .disabled(off)
            .on_press(TxHandler::from_erased(move |s, tx| {
                go(s, Some(to), tx);
                if ends {
                    tx.blur();
                }
            }));
        let e = if off { e.ink(k.text_inactive) } else { e };
        let fill = if off { k.overlay } else { k.base };
        // The buttons share their borders. The hovered one covers its neighbours', and the focused one covers it.
        // At the end the faded buttons lie over the border of the one before them.
        let base = i16::from(off && !first && name != ctx.labels.previous_page);
        let order =
            ctx.state.raised.iter().rposition(|n| n.as_deref() == Some(name)).map_or(base, |i| base + i as i16 + 1);
        let raise = |i: usize| {
            let (access, name) = (Rc::clone(&ctx.access), name.to_owned());
            BoolHandler::from_erased(move |s, on, tx| {
                let raised = &mut access(s).raised[i];
                if on {
                    if raised.as_deref() != Some(name.as_str()) {
                        *raised = Some(name.clone());
                    } else {
                        tx.live_only();
                    }
                } else if raised.as_deref() == Some(name.as_str()) {
                    *raised = None;
                } else {
                    tx.live_only();
                }
            })
        };
        let (hover, focused) = (raise(0), raise(1));
        let e = e
            .with(move |e| {
                let e = e.paint_order(order).on_hover_change_handler(hover).on_focus_change_handler(focused);
                e.w(42.0).fill(fill).border(1.0, line).focus_ring(0.0, 0.0, Color::TRANSPARENT).focus_border(focus)
            })
            .build(k);
        if first { e } else { e.ml(-1.0) }
    };
    let mut bar = row()
        .key(format!("{}-controls", ctx.key))
        .role("navigation")
        .label(&ctx.labels.navigation)
        .h(36.0)
        .radius(8.0)
        .fill(k.control);
    if !ctx.simple {
        bar = bar.child(button(&icons::CARET_DOUBLE_LEFT, &ctx.labels.first_page, 1, at_start, true, false));
    }
    bar = bar.child(button(
        &icons::CARET_LEFT,
        &ctx.labels.previous_page,
        page.saturating_sub(1),
        at_start,
        ctx.simple,
        false,
    ));
    if !ctx.simple {
        match ctx.page_selector {
            PageSelector::Input => {
                let (edit, submit, blur) = (Rc::clone(&ctx.access), Rc::clone(go), Rc::clone(go));
                let typed = |s: &mut PageState| s.edit.text.trim().parse::<usize>().ok();
                let (submitted, left) = (Rc::clone(&edit), Rc::clone(&edit));
                let lens = EditLens::from_erased(move |s| &mut edit(s).edit);
                let field = bare(&ctx.state.edit, BASE, k, "")
                    .key(format!("{}-page", ctx.key))
                    .label(&ctx.labels.page_number)
                    .align(rune::Align::Center)
                    .w(50.0)
                    .h(36.0)
                    .pt(7.5)
                    .px(13.0)
                    .selection_color(selection_color(k))
                    .border(1.0, if ctx.state.edit.focused { Color::TRANSPARENT } else { k.line })
                    .ml(-1.0)
                    .on_edit_handler(lens.clone())
                    .chain_on_focus_within_change_handler(crate::base::tab_select(lens, true))
                    .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                        if ev.key != Key::Enter {
                            return false;
                        }
                        let to = typed(submitted(s.reborrow()));
                        submit(s, to, tx);
                        true
                    }))
                    .on_focus_lost_handler(TxHandler::from_erased(move |mut s, tx| {
                        let to = typed(left(s.reborrow()));
                        blur(s, to, tx);
                    }));
                bar = bar.child(field);
            }
            PageSelector::Dropdown => {
                let current = page.to_string();
                let mut select = Select::lensed(
                    format!("{}-page-select", ctx.key),
                    &ctx.labels.page_number,
                    &ctx.state.page_select,
                    page_select_lens(Rc::clone(&ctx.access), number_select),
                )
                .current(Some(current.as_str()))
                .flat()
                .menu_min(0.0);
                for number in 1..=ctx.max_page {
                    let text = number.to_string();
                    select = select.option(text.clone(), text);
                }
                let go = Rc::clone(go);
                select = select.on_choose_handler(Rc::new(move |s, id, tx| {
                    if let Ok(number) = id.parse::<usize>() {
                        go(s, Some(number), tx);
                    }
                }));
                bar = bar.child(select.build(k, layer));
            }
        }
    }
    let next = if ctx.known_total { page.saturating_add(1).min(ctx.max_page) } else { page.saturating_add(1) };
    bar = bar.child(button(&icons::CARET_RIGHT, &ctx.labels.next_page, next, at_end, false, ctx.simple));
    if !ctx.simple {
        bar = bar.child(button(&icons::CARET_DOUBLE_RIGHT, &ctx.labels.last_page, ctx.max_page, at_end, false, true));
    }
    if ctx.state.edit.focused && !ctx.simple && ctx.page_selector == PageSelector::Input {
        // Over the buttons on both sides, which overlap the field by a point.
        bar = bar.child(el().absolute(82.0, 0.0).w(50.0).h(36.0).border(1.0, k.focus_soft()).paint_order(2).inert());
    }
    col().grow(1.0).items_end().child(bar)
}

/// A title that folds its content away.
///
/// Keep the open flag in your app state. [`Ui`] remembers the panel's fold under `key`.
///
/// ```
/// # use kumo_rune::{Collapsible, Text, Theme, Ui};
/// struct App { ui: Ui, open: bool }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui), open: false };
/// let k = Theme::light();
/// let _ = Collapsible::new(&app.ui, "details", "Details", Text::new("More information.").build(k), app.open)
///     .on_toggle(|s: &mut App, open| s.open = open)
///     .build(k);
/// ```
pub struct Collapsible<'a> {
    ui: &'a Ui,
    key: String,
    title: String,
    open: bool,
    content: El,
    trigger: Option<El>,
    toggle: Option<On<bool>>,
    disabled: bool,
    plain: bool,
}

impl<'a> Collapsible<'a> {
    /// `key` must be unique in the window.
    pub fn new(
        ui: &'a Ui,
        key: impl Into<String>,
        title: impl Into<String>,
        content: El,
        open: bool,
    ) -> Collapsible<'a> {
        Collapsible {
            ui,
            key: key.into(),
            title: title.into(),
            open,
            content,
            trigger: None,
            toggle: None,
            disabled: false,
            plain: false,
        }
    }

    /// Replaces the title and its caret with an element of your own. The default panel keeps its line and animation;
    /// call [`Collapsible::plain_panel`] to draw the content as it is.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Stops the trigger from folding the content. The panel keeps its appearance.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws the content without the default panel's line, padding and animation.
    pub fn plain_panel(mut self) -> Self {
        self.plain = true;
        self
    }

    /// Runs with whether the panel is open after someone presses the trigger.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let curve = Curve::tween_proportional(FAST, EASE_OUT);
        let trigger = self.trigger.unwrap_or_else(|| {
            let caret = glyph(&icons::CARET_DOWN_BOLD, 12.0, k.text_default)
                .mx(2.0)
                .animated_changes()
                .instant_entrances()
                .rotate(if self.open { std::f32::consts::PI } else { 0.0 })
                .rotate_motion(curve);
            let ring = el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .focus_ring(2.0, -1.0, browser_focus(k))
                .focus_ring_radius(3.0)
                .inert()
                .a11y_hidden();
            let e = row()
                .items_center()
                .gap(4.0)
                .unselectable()
                .cursor(Cursor::Pointer)
                .child(say(self.title.clone(), weight(BASE, 500.0), k.text_default).a11y_hidden())
                .child(caret)
                .children(keyboard_rings(ring))
                .no_focus_ring();
            if self.disabled { e } else { press_ink_feel(e, k) }
        });
        let mut fold = headless::Disclosure::new(self.key.clone(), self.open)
            .label(self.title)
            .trigger(trigger)
            .disabled(self.disabled);
        if let Some(toggle) = self.toggle {
            fold = fold.on_toggle_handler(toggle(!self.open));
        }
        if self.plain {
            let content = self.open.then_some(self.content);
            return col().w_full().items_start().child(fold.build()).children(content);
        }
        let line = el().pin(Some(0.0), Some(0.0), None, Some(0.0)).w(2.0).fill(k.fill);
        let body = col().w_full().gap(16.0).pt(4.0).pr(4.0).pb(4.0).pl(18.0).child(line).child(self.content);
        let mut panel = col()
            .key(format!("{}-panel", self.key))
            .animated_changes()
            .instant_entrances()
            .animated_height_auto(self.open, Anim { token: if self.open { 2 } else { 1 }, ..curve })
            .opacity(if self.open { 1.0 } else { 0.0 })
            .opacity_motion(curve)
            .self_stretch()
            .child(landed(col().w_full().py(8.0).child(body)));
        let unfolded = &self.ui.unfolded;
        if self.open {
            unfolded.borrow_mut().insert(self.key.clone());
        } else {
            panel = panel.inert().a11y_hidden();
            // A shut panel takes no width, as if it were not there.
            if unfolded.borrow().contains(&self.key) {
                let (unfolded, key) = (Rc::clone(unfolded), self.key.clone());
                panel = panel.on_anim_complete_handler(move |_, token, finished, _| {
                    if finished && token == 1 {
                        unfolded.borrow_mut().remove(&key);
                    }
                });
            } else {
                panel = panel.w(0.0);
            }
        }
        col().items_start().child(fold.build()).child(panel)
    }
}
