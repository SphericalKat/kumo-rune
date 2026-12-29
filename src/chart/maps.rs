//! Bubble and choropleth maps, drawn with ECharts' layout and Rune's shapes.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

use rune::el::handlers::{BoolHandler, LayoutHandler, MagnifyHandler, PointerHandler, WheelHandler};
use rune::{
    Color, Cursor, El, FillRule, LineCap, LineJoin, MagnifyEvent, Path, PointerEvent, Shadow, Shape, StrokeStyle, Tx,
    TxHandler, WheelEvent, col, el, row,
};

use crate::base::{On, on};
use crate::chart::color::ChartPalette;
use crate::chart::geo::{
    GeoView, GeoViewKey, MapGeoJson, MapProjection, circle_outline, circle_points, contains, projected_aspect,
};
use crate::chart::motion::{Channel, Ease, Key, LEAVE_SECONDS, SETTLE_SECONDS, START_DELAY, Tween, Until, keys, lift};
use crate::chart::{arial, arial_text, format_number, measure_text};
use crate::ui::{ChartHover, ChartMemory, ChartTarget};
use crate::{Theme, Ui};

const ENTER_SECONDS: f64 = 0.5;
const MAX_ZOOM_FACTOR: f32 = 8.0;

/// The content of a map tooltip.
///
/// A tooltip is built for each hovered row; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::MapTooltip;
/// let tip = MapTooltip::new("San Francisco").inline("SFO");
/// # let _ = tip;
/// ```
#[derive(Clone, Debug)]
pub struct MapTooltip {
    /// The first line, in the default text colour. `None` leaves the line out.
    pub title: Option<String>,
    /// The muted second line, or the same line when `inline` is set. `None` leaves it out.
    pub detail: Option<String>,
    /// One line, 12-point title and detail 8 points apart, instead of two stacked lines.
    pub inline: bool,
}

impl MapTooltip {
    /// A tooltip whose first line is `title`.
    pub fn new(title: impl Into<String>) -> MapTooltip {
        MapTooltip { title: Some(title.into()), detail: None, inline: false }
    }

    /// A second, muted line.
    pub fn detail(mut self, detail: impl Into<String>) -> MapTooltip {
        self.detail = Some(detail.into());
        self
    }

    /// A muted detail on the same line, 8 points after the title.
    pub fn inline(mut self, detail: impl Into<String>) -> MapTooltip {
        self.detail = Some(detail.into());
        self.inline = true;
        self
    }
}

type Accessor<'a, T, V> = Rc<dyn Fn(&T) -> V + 'a>;
type Formatter<'a, T> = Rc<dyn Fn(&T) -> MapTooltip + 'a>;

/// A map that draws a bubble at each row's longitude and latitude, sized by its value.
///
/// The app keeps `Ui` and the shared `MapGeoJson` between frames; `picked` is the app's own selection.
///
/// ```
/// # use std::rc::Rc;
/// # use kumo_rune::{BubbleMap, MapGeoJson, MapTooltip, Theme, Ui};
/// struct App { ui: Ui, geo: Rc<MapGeoJson>, picked: Option<usize> }
/// struct Office { city: &'static str, lon: f64, lat: f64, requests: f64 }
/// let k = Theme::light();
/// let geo = Rc::new(MapGeoJson::parse_compact("Square\t0,0 1,0 1,1 0,1\n"));
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui), geo, picked: None };
/// let offices = [Office { city: "London", lon: -0.12, lat: 51.5, requests: 1500.0 }];
/// let map = BubbleMap::new(&app.ui, "requests", Rc::clone(&app.geo), &offices)
///     .lng(|office| office.lon)
///     .lat(|office| office.lat)
///     .value(|office| office.requests)
///     .name(|office| office.city.to_owned())
///     .tooltip_formatter(|office| MapTooltip::new(office.city).inline("Europe"))
///     .on_bubble_click(|s: &mut App, index| s.picked = Some(index));
/// # let _ = map.build(k);
/// ```
pub struct BubbleMap<'a, T> {
    ui: &'a Ui,
    key: String,
    geo: Rc<MapGeoJson>,
    data: &'a [T],
    lng: Accessor<'a, T, f64>,
    lat: Accessor<'a, T, f64>,
    value: Accessor<'a, T, f64>,
    name: Option<Accessor<'a, T, String>>,
    min_radius: f32,
    max_radius: f32,
    bubble_size: Option<Rc<dyn Fn(f64) -> f32 + 'a>>,
    bubble_color: Option<Accessor<'a, T, Color>>,
    bubble_border_color: Option<Accessor<'a, T, Color>>,
    bubble_border_width: Option<Accessor<'a, T, f32>>,
    center: Option<[f64; 2]>,
    zoom: f32,
    roam: bool,
    projection: Option<MapProjection>,
    show_tooltip: bool,
    value_format: Rc<dyn Fn(f64) -> String + 'a>,
    tooltip_formatter: Option<Formatter<'a, T>>,
    on_bubble_hover: Option<On<Option<usize>>>,
    on_bubble_click: Option<On<usize>>,
    aspect_ratio: Option<f32>,
    height: Option<f32>,
    is_dark_mode: Option<bool>,
}

impl<'a, T> BubbleMap<'a, T> {
    /// `key` names this map in [`Ui`]. Read coordinates, values and names with the accessors.
    pub fn new(ui: &'a Ui, key: impl Into<String>, geo: Rc<MapGeoJson>, data: &'a [T]) -> BubbleMap<'a, T> {
        BubbleMap {
            ui,
            key: key.into(),
            geo,
            data,
            lng: Rc::new(|_| 0.0),
            lat: Rc::new(|_| 0.0),
            value: Rc::new(|_| 1.0),
            name: None,
            min_radius: 6.0,
            max_radius: 26.0,
            bubble_size: None,
            bubble_color: None,
            bubble_border_color: None,
            bubble_border_width: None,
            center: None,
            zoom: 1.25,
            roam: false,
            projection: Some(MapProjection::mercator()),
            show_tooltip: true,
            value_format: Rc::new(format_number),
            tooltip_formatter: None,
            on_bubble_hover: None,
            on_bubble_click: None,
            aspect_ratio: None,
            height: None,
            is_dark_mode: None,
        }
    }

    /// Reads the longitude from a row.
    pub fn lng(mut self, f: impl Fn(&T) -> f64 + 'a) -> Self {
        self.lng = Rc::new(f);
        self
    }

    /// Reads the latitude from a row.
    pub fn lat(mut self, f: impl Fn(&T) -> f64 + 'a) -> Self {
        self.lat = Rc::new(f);
        self
    }

    /// Reads the value that sizes a bubble from a row.
    pub fn value(mut self, f: impl Fn(&T) -> f64 + 'a) -> Self {
        self.value = Rc::new(f);
        self
    }

    /// Reads the name shown in the default tooltip from a row.
    pub fn name(mut self, f: impl Fn(&T) -> String + 'a) -> Self {
        self.name = Some(Rc::new(f));
        self
    }

    /// Smallest bubble size in points. Default: `6`.
    pub fn min_radius(mut self, radius: f32) -> Self {
        self.min_radius = radius;
        self
    }

    /// Largest bubble size in points. Default: `26`.
    pub fn max_radius(mut self, radius: f32) -> Self {
        self.max_radius = radius;
        self
    }

    /// Sizes a bubble from its value, instead of `min_radius`…`max_radius`.
    pub fn bubble_size(mut self, f: impl Fn(f64) -> f32 + 'a) -> Self {
        self.bubble_size = Some(Rc::new(f));
        self
    }

    /// The bubble fill. Defaults to the chart blue.
    pub fn bubble_color(mut self, color: Color) -> Self {
        self.bubble_color = Some(Rc::new(move |_| color));
        self
    }

    /// The bubble fill for each row.
    pub fn bubble_color_fn(mut self, f: impl Fn(&T) -> Color + 'a) -> Self {
        self.bubble_color = Some(Rc::new(f));
        self
    }

    /// The bubble border colour. Default: transparent.
    pub fn bubble_border_color(mut self, color: Color) -> Self {
        self.bubble_border_color = Some(Rc::new(move |_| color));
        self
    }

    /// The bubble border colour for each row.
    pub fn bubble_border_color_fn(mut self, f: impl Fn(&T) -> Color + 'a) -> Self {
        self.bubble_border_color = Some(Rc::new(f));
        self
    }

    /// The bubble border width in points. Default: `0`.
    pub fn bubble_border_width(mut self, width: f32) -> Self {
        self.bubble_border_width = Some(Rc::new(move |_| width));
        self
    }

    /// The bubble border width for each row.
    pub fn bubble_border_width_fn(mut self, f: impl Fn(&T) -> f32 + 'a) -> Self {
        self.bubble_border_width = Some(Rc::new(f));
        self
    }

    /// Map centre as `[longitude, latitude]`. Defaults to the centre of the displayed window.
    pub fn center(mut self, center: [f64; 2]) -> Self {
        self.center = Some(center);
        self
    }

    /// Zoom level, multiplying the auto-fit scale. Default: `1.25`.
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom;
        self
    }

    /// Enables drag-to-pan and wheel-to-zoom. Default: `false`.
    pub fn roam(mut self, roam: bool) -> Self {
        self.roam = roam;
        self
    }

    /// Uses your own projection instead of Mercator.
    pub fn projection(mut self, projection: MapProjection) -> Self {
        self.projection = Some(projection);
        self
    }

    /// Plots raw longitude and latitude without a projection.
    pub fn raw_projection(mut self) -> Self {
        self.projection = None;
        self
    }

    /// Shows the tooltip. Default: `true`.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }

    /// Formats values in the default tooltip. Default: grouped numbers.
    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'a) -> Self {
        self.value_format = Rc::new(f);
        self
    }

    /// Builds the tooltip for a row yourself.
    pub fn tooltip_formatter(mut self, f: impl Fn(&T) -> MapTooltip + 'a) -> Self {
        self.tooltip_formatter = Some(Rc::new(f));
        self
    }

    /// Runs with the hovered row's index, or `None` when the pointer leaves every bubble.
    pub fn on_bubble_hover<S: 'static>(mut self, f: impl Fn(&mut S, Option<usize>) + 'static) -> Self {
        self.on_bubble_hover = Some(on::<S, Option<usize>>(f));
        self
    }

    /// Runs with the clicked row's index.
    pub fn on_bubble_click<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_bubble_click = Some(on::<S, usize>(f));
        self
    }

    /// Container width over height. Defaults to the projected window's aspect.
    pub fn aspect_ratio(mut self, aspect: f32) -> Self {
        self.aspect_ratio = Some(aspect);
        self
    }

    /// Fixed chart height in points. Overrides `aspect_ratio`.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Overrides the colour scheme of `k`.
    pub fn is_dark_mode(mut self, dark: bool) -> Self {
        self.is_dark_mode = Some(dark);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let dark = self.is_dark_mode.unwrap_or(k.dark);
        let k = if dark == k.dark { k } else { Theme::of(dark) };
        let palette_colors = ChartPalette::map_colors(k);
        let ui = self.ui;
        let key = self.key.clone();
        let mem = ui.charts.get(&key);
        if let Some(memory) = mem {
            memory.scheme(crate::ui::ThemeStamp::of(k), ui.now);
        }
        let width = mem.map_or(0.0, |m| m.width);
        let height = mem.map_or(0.0, |m| m.height);
        let now = ui.now;
        let hover = mem.and_then(|m| m.lit());
        let hover_index = hover.and_then(|h| h.bubble());
        let pan = mem.map_or([0.0, 0.0], |m| m.pan.get());
        let zoom_extra = mem.map_or(1.0, zoom_factor);
        let aspect = self
            .height
            .is_none()
            .then(|| self.aspect_ratio.unwrap_or_else(|| projected_aspect(self.projection.as_ref())));

        let values: Vec<f64> = self.data.iter().map(|row| (self.value)(row)).collect();
        let vmax = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let vmax = if values.is_empty() { 1.0 } else { vmax };
        let points: Vec<BubblePoint> = self
            .data
            .iter()
            .zip(&values)
            .map(|(row, &value)| {
                let radius = if let Some(size) = &self.bubble_size {
                    size(value)
                } else if vmax <= 0.0 {
                    self.min_radius
                } else {
                    let t = (value.max(0.0) / vmax).sqrt();
                    self.min_radius + t as f32 * (self.max_radius - self.min_radius)
                };
                BubblePoint {
                    lng: (self.lng)(row),
                    lat: (self.lat)(row),
                    value,
                    radius: radius / 2.0,
                    name: self.name.as_ref().map(|f| f(row)),
                    color: self.bubble_color.as_ref().map_or(palette_colors.bubble, |f| f(row)),
                    border_color: self.bubble_border_color.as_ref().map_or(Color::TRANSPARENT, |f| f(row)),
                    border_width: self.bubble_border_width.as_ref().map_or(0.0, |f| f(row)),
                }
            })
            .collect();

        let lens = Rc::clone(&ui.lens);
        let layout_key = key.clone();
        let layout = LayoutHandler::from_erased(move |mut s, rect: [f32; 4], tx: &mut Tx| {
            let ui = lens(s.reborrow());
            let clock = tx.clock();
            ui.now = clock;
            let memory = ui.charts.entry(layout_key.clone()).or_default();
            let changed = memory.place(rect) | memory.enter(clock, ENTER_SECONDS);
            if !changed {
                tx.live_only();
            }
        });
        let unmount_lens = Rc::clone(&ui.lens);
        let unmount_key = key.clone();
        let unmount = TxHandler::from_erased(move |mut s, tx| {
            if let Some(memory) = unmount_lens(s.reborrow()).charts.get_mut(&unmount_key) {
                memory.unmount();
            }
            tx.live_only();
        });

        let mut root = el().key(key.clone()).w_full().on_layout_handler(layout).on_unmount_handler(unmount);
        root = match self.height {
            Some(height) => root.h(height),
            None => root.aspect_ratio(aspect.unwrap_or(16.0 / 9.0)),
        };
        if width <= 0.0 {
            return root;
        }

        let geo = Rc::clone(&self.geo);
        let area = palette_colors.area;
        let projection = self.projection.clone();
        let center = self.center;
        let zoom = self.zoom;
        let (shown, leaving) =
            mem.map_or_else(Default::default, |m| m.bubbles.set(&points, [width, height], m.started.get(), now));
        let shape_points = points.clone();
        let states: Vec<f32> = (0..points.len())
            .map(|i| {
                let to = if hover_index == Some(i) { 1.0 } else { 0.0 };
                mem.map_or(to, |m| {
                    m.motion.fit(points.len());
                    m.motion.state(Channel::Lift, i, to, now)
                })
            })
            .collect();
        let shape = move |[w, h]: [f32; 2], _: f32| {
            let view = map_view(projection.as_ref(), [w, h], center, zoom, pan, zoom_extra);
            let mut shape = Shape::new();
            shape = draw_land(shape, &geo, &view, area);
            // As in ECharts, bubbles lie in the order of their appearance, and the one under the pointer on top.
            let mut order: Vec<usize> = (0..shape_points.len()).collect();
            order.sort_by_key(|&i| (hover_index == Some(i), shown.get(i).map(|bubble| bubble.1)));
            for (point, size) in &leaving {
                shape = draw_bubble(shape, &view, point, *size, 0.0);
            }
            for i in order {
                shape =
                    draw_bubble(shape, &view, &shape_points[i], shown.get(i).map_or(0.0, |bubble| bubble.0), states[i]);
            }
            shape
        };
        let land = el().pixel_snap(false).absolute(0.0, 0.0).w_full().h_full().clip_rounded(0.0).shape_with(shape);
        let mut canvas = mem.map_or_else(el, |m| m.canvas()).child(land);

        if self.show_tooltip
            && let Some(memory) = mem
            && let Some(tip) = memory.tip.get()
            && let Some(index) = tip.bubble()
            && let Some(point) = points.get(index)
            && let Some(row) = self.data.get(index)
        {
            let content = if let Some(format) = &self.tooltip_formatter {
                format(row)
            } else {
                let mut tip = MapTooltip { title: point.name.clone(), detail: None, inline: false };
                tip.detail = Some((self.value_format)(point.value));
                tip
            };
            canvas = canvas.child(tooltip_el(content, memory, [tip.x, tip.y], [width.floor(), height.floor()], k));
        }
        root = root.child(canvas);

        let hits: Rc<Vec<BubbleHit>> =
            Rc::new(points.iter().map(|p| BubbleHit { lng: p.lng, lat: p.lat, radius: p.radius }).collect());
        let pointer_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let pointer_projection = self.projection.clone();
        let pointer_center = self.center;
        let pointer_zoom = self.zoom;
        let roam = self.roam;
        let hover_cb = self.on_bubble_hover.clone();
        let pointer_hits = Rc::clone(&hits);
        let pointer = PointerHandler::from_erased(move |mut s, p: PointerEvent, tx: &mut Tx| {
            if roam {
                tx.set_cursor(p.pressing.then_some(Cursor::Grabbing));
            }
            let (target, panned) = {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(pointer_key.clone()).or_default();
                let old_pan = memory.pan.get();
                // As in ECharts, a drag looks for the part under the pointer before it moves the map.
                let view = map_view(
                    pointer_projection.as_ref(),
                    [p.w, p.h],
                    pointer_center,
                    pointer_zoom,
                    old_pan,
                    zoom_factor(memory),
                );
                drag_map(memory, &p, roam);
                (hit_bubble(&pointer_hits, &view, [p.x, p.y]), memory.pan.get() != old_pan)
            };
            let (old, mut changed);
            {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(pointer_key.clone()).or_default();
                old = memory.hover.get().and_then(|h| h.bubble());
                changed = panned
                    | memory.hover_on(target.map(|index| ChartHover {
                        target: ChartTarget::Bubble(index),
                        x: p.x,
                        y: p.y,
                    }));
                changed |= memory.point_tip(memory.hover.get(), tx);
            }
            if old != target
                && let Some(cb) = &hover_cb
            {
                cb(target).call(s.reborrow(), tx);
                changed = true;
            }
            if !changed {
                tx.live_only();
            }
        });
        let leave_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let leave_cb = self.on_bubble_hover;
        let leave = BoolHandler::from_erased(move |mut s, inside, tx: &mut Tx| {
            if inside {
                tx.live_only();
                return;
            }
            if roam {
                tx.set_cursor(None);
            }
            let (old, mut changed);
            {
                let ui = lens(s.reborrow());
                if let Some(memory) = ui.charts.get_mut(&leave_key) {
                    memory.last_pointer = None;
                    old = memory.hover.get().and_then(|h| h.bubble());
                    changed = memory.hover_out() | memory.point_tip(None, tx);
                } else {
                    old = None;
                    changed = false;
                }
            }
            if old.is_some()
                && let Some(cb) = &leave_cb
            {
                cb(None).call(s.reborrow(), tx);
                changed = true;
            }
            if !changed {
                tx.live_only();
            }
        });
        let press_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let click = self.on_bubble_click;
        let press_projection = self.projection.clone();
        let press_center = self.center;
        let press_zoom = self.zoom;
        let press_hits = Rc::clone(&hits);
        let press = TxHandler::from_erased(move |mut s, tx: &mut Tx| {
            let Some(point) = tx.press_point() else { return };
            let (pan, zoom_extra) = {
                let ui = lens(s.reborrow());
                ui.charts.get(&press_key).map_or(([0.0, 0.0], 1.0), |m| (m.pan.get(), zoom_factor(m)))
            };
            let view =
                map_view(press_projection.as_ref(), [point.w, point.h], press_center, press_zoom, pan, zoom_extra);
            if let Some(index) = hit_bubble(&press_hits, &view, [point.x, point.y])
                && let Some(cb) = &click
            {
                cb(index).call(s.reborrow(), tx);
            }
        });

        root = root.on_pointer_move_local_handler(pointer).on_hover_change_handler(leave).on_press(press);
        let on_data = mem.is_some_and(|memory| memory.hover.get().is_some());
        root = root.cursor(map_cursor(on_data, self.roam));
        if self.roam {
            let wheel_key = key.clone();
            let lens = Rc::clone(&ui.lens);
            let base_zoom = self.zoom;
            let wheel = WheelHandler::from_erased(move |mut s, ev: WheelEvent, _: &mut Tx| {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(wheel_key.clone()).or_default();
                // 40 points count as one notch.
                zoom_by(memory, ev.ticks.unwrap_or(ev.dy / 40.0), [ev.x, ev.y], base_zoom)
            });
            let pinch_key = key.clone();
            let lens = Rc::clone(&ui.lens);
            let pinch = MagnifyHandler::from_erased(move |mut s, ev: MagnifyEvent, _: &mut Tx| {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(pinch_key.clone()).or_default();
                zoom_by(memory, ev.ticks.unwrap_or(ev.delta), [ev.x, ev.y], base_zoom)
            });
            root = root.on_wheel_handler(wheel).on_magnify_handler(pinch);
        }
        root
    }
}

#[derive(Clone, PartialEq)]
struct BubblePoint {
    lng: f64,
    lat: f64,
    value: f64,
    radius: f32,
    name: Option<String>,
    color: Color,
    border_color: Color,
    border_width: f32,
}

#[derive(Default)]
struct BubbleState {
    size: [f32; 2],
    started: Option<f64>,
    /// Every bubble, its share of its full size and opacity, and its place in the order of appearance.
    parts: Vec<(Key, BubblePoint, Tween<1>, usize)>,
    next_rank: usize,
    leaving: Vec<(BubblePoint, Tween<1>)>,
}

/// Remembers the bubbles of a map. As in Kumo, bubbles are found by name after a change of data: new ones grow, ones
/// that are gone shrink, and the others land at once.
#[derive(Default)]
pub(crate) struct Bubbles {
    state: RefCell<BubbleState>,
    until: Until,
}

/// A bubble that goes, and its opacity.
type Leaving = (BubblePoint, f32);

impl Bubbles {
    /// Changes the map to `points` and returns the share and rank of every bubble at `now`, then the bubbles
    /// that are leaving.
    fn set(
        &self,
        points: &[BubblePoint],
        size: [f32; 2],
        started: Option<f64>,
        now: f64,
    ) -> (Vec<(f32, usize)>, Vec<Leaving>) {
        let mut state = self.state.borrow_mut();
        let settling = started.is_some_and(|started| now - started < SETTLE_SECONDS);
        if state.started != started || (state.size != size && settling) {
            *state = BubbleState { started, ..BubbleState::default() };
        }
        let fresh = state.parts.is_empty() && state.leaving.is_empty();
        let at = if fresh { started.unwrap_or(f64::INFINITY) } else { now + START_DELAY };
        let names = keys(points.iter().map(|point| point.name.as_deref().unwrap_or_default()));
        let same = state.size == size && state.parts.iter().map(|part| (&part.0, &part.1)).eq(names.iter().zip(points));
        state.size = size;
        if !same {
            let prev = std::mem::take(&mut state.parts);
            let mut index_by_key: HashMap<Key, usize> = HashMap::with_capacity(prev.len());
            let mut old: Vec<Option<(BubblePoint, Tween<1>, usize)>> = Vec::with_capacity(prev.len());
            for (i, (key, point, share, rank)) in prev.into_iter().enumerate() {
                index_by_key.entry(key).or_insert(i);
                old.push(Some((point, share, rank)));
            }
            for (key, point) in names.into_iter().zip(points) {
                let matched = index_by_key.remove(&key).and_then(|i| old[i].take());
                let (share, rank) = match matched {
                    Some((_, _, rank)) => (Tween::still([1.0]), rank),
                    None => (Tween::new([0.0], [1.0], at, ENTER_SECONDS, Ease::CubicInOut), state.next_rank),
                };
                state.next_rank = state.next_rank.max(rank + 1);
                state.parts.push((key, point.clone(), share, rank));
            }
            for (point, share, _) in old.into_iter().flatten() {
                let share = Tween::new(share.now(at), [0.0], at, LEAVE_SECONDS, Ease::CubicOut);
                state.leaving.push((point, share));
            }
        }
        state.leaving.retain(|(_, share)| share.end() > now);
        let ends = state.parts.iter().map(|part| part.2.end()).chain(state.leaving.iter().map(|gone| gone.1.end()));
        self.until.arm(if started.is_some() { ends.fold(0.0, f64::max) } else { 0.0 }, now);
        let leaving = state.leaving.iter().map(|(point, share)| (point.clone(), share.now(now)[0])).collect();
        (state.parts.iter().map(|part| (part.2.now(now)[0], part.3)).collect(), leaving)
    }

    pub(crate) fn step(&self, clock: f64) -> bool {
        self.until.step(clock)
    }
}

/// Draws a bubble at a share of its size and opacity, brighter and larger by its hover state.
fn draw_bubble(mut shape: Shape, view: &GeoView, point: &BubblePoint, share: f32, state: f32) -> Shape {
    let radius = point.radius * share * (1.0 + 0.2 * state);
    let alpha = share * (0.8 + 0.2 * state);
    if radius <= 0.0 || alpha <= 0.0 {
        return shape;
    }
    let [cx, cy] = view.point([point.lng, point.lat]);
    let circle = circle_points(cx, cy, radius, 64);
    let fill = lift(point.color, state);
    shape = shape.fill(circle, fill.alpha(fill.a * alpha));
    if point.border_width > 0.0 && point.border_color.a > 0.0 {
        let color = point.border_color.alpha(point.border_color.a * alpha);
        let outline = circle_outline(cx, cy, radius, point.border_width);
        shape = shape.fill_path_with(&outline, FillRule::EvenOdd, color);
    }
    shape
}

struct BubbleHit {
    lng: f64,
    lat: f64,
    radius: f32,
}

/// A region-shaded map. Data rows join to features by `name_property`.
///
/// The app keeps `Ui` and the shared `MapGeoJson` between frames; `picked` is the app's own selection.
///
/// ```
/// # use std::rc::Rc;
/// # use kumo_rune::{ChoroplethMap, MapGeoJson, Theme, Ui};
/// struct App { ui: Ui, geo: Rc<MapGeoJson>, picked: Option<usize> }
/// struct Country { name: &'static str, requests: f64 }
/// let k = Theme::light();
/// let geo = Rc::new(MapGeoJson::parse_compact("Square\t0,0 1,0 1,1 0,1\n"));
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui), geo, picked: None };
/// let traffic = [Country { name: "Square", requests: 4200.0 }];
/// let map = ChoroplethMap::new(&app.ui, "traffic", Rc::clone(&app.geo), &traffic)
///     .name(|country| country.name.to_owned())
///     .value(|country| country.requests)
///     .on_region_click(|s: &mut App, index| s.picked = Some(index));
/// # let _ = map.build(k);
/// ```
pub struct ChoroplethMap<'a, T> {
    ui: &'a Ui,
    key: String,
    geo: Rc<MapGeoJson>,
    data: &'a [T],
    name: Accessor<'a, T, String>,
    value: Accessor<'a, T, f64>,
    name_property: String,
    color_range: Option<Vec<Color>>,
    min: Option<f64>,
    max: Option<f64>,
    no_data_color: Option<Color>,
    show_legend: bool,
    show_tooltip: bool,
    value_format: Rc<dyn Fn(f64) -> String + 'a>,
    tooltip_formatter: Option<Formatter<'a, T>>,
    on_region_hover: Option<On<Option<usize>>>,
    on_region_click: Option<On<usize>>,
    center: Option<[f64; 2]>,
    zoom: f32,
    roam: bool,
    projection: Option<MapProjection>,
    aspect_ratio: Option<f32>,
    height: Option<f32>,
    is_dark_mode: Option<bool>,
}

impl<'a, T> ChoroplethMap<'a, T> {
    /// `key` names this map in [`Ui`]. Read region names and values with the accessors.
    pub fn new(ui: &'a Ui, key: impl Into<String>, geo: Rc<MapGeoJson>, data: &'a [T]) -> ChoroplethMap<'a, T> {
        ChoroplethMap {
            ui,
            key: key.into(),
            geo,
            data,
            name: Rc::new(|_| String::new()),
            value: Rc::new(|_| 0.0),
            name_property: "name".to_owned(),
            color_range: None,
            min: None,
            max: None,
            no_data_color: None,
            show_legend: false,
            show_tooltip: true,
            value_format: Rc::new(format_number),
            tooltip_formatter: None,
            on_region_hover: None,
            on_region_click: None,
            center: None,
            zoom: 1.25,
            roam: false,
            projection: Some(MapProjection::mercator()),
            aspect_ratio: None,
            height: None,
            is_dark_mode: None,
        }
    }

    /// Reads the region name from a row.
    pub fn name(mut self, f: impl Fn(&T) -> String + 'a) -> Self {
        self.name = Rc::new(f);
        self
    }

    /// Reads the value that colours a region from a row.
    pub fn value(mut self, f: impl Fn(&T) -> f64 + 'a) -> Self {
        self.value = Rc::new(f);
        self
    }

    /// The feature property to join on. Default: `"name"`.
    pub fn name_property(mut self, property: impl Into<String>) -> Self {
        self.name_property = property.into();
        self
    }

    /// Sequential colours from low to high. Defaults to the Kumo choropleth blues.
    pub fn color_range(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.color_range = Some(colors.into_iter().collect());
        self
    }

    /// Lower bound of the colour scale. Defaults to the data minimum.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// Upper bound of the colour scale. Defaults to the data maximum.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// Fill for regions without a matching row. Defaults to the neutral land colour.
    pub fn no_data_color(mut self, color: Color) -> Self {
        self.no_data_color = Some(color);
        self
    }

    /// Shows the continuous colour legend. Default: `false`.
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// Shows the tooltip. Default: `true`.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }

    /// Formats values in the default tooltip. Default: grouped numbers.
    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'a) -> Self {
        self.value_format = Rc::new(f);
        self
    }

    /// Builds the tooltip for a row yourself.
    pub fn tooltip_formatter(mut self, f: impl Fn(&T) -> MapTooltip + 'a) -> Self {
        self.tooltip_formatter = Some(Rc::new(f));
        self
    }

    /// Runs with the hovered row's index, or `None` when no region with data is hovered.
    pub fn on_region_hover<S: 'static>(mut self, f: impl Fn(&mut S, Option<usize>) + 'static) -> Self {
        self.on_region_hover = Some(on::<S, Option<usize>>(f));
        self
    }

    /// Runs with the clicked row's index.
    pub fn on_region_click<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_region_click = Some(on::<S, usize>(f));
        self
    }

    /// Map centre as `[longitude, latitude]`. Defaults to the centre of the displayed window.
    pub fn center(mut self, center: [f64; 2]) -> Self {
        self.center = Some(center);
        self
    }

    /// Zoom level, multiplying the auto-fit scale. Default: `1.25`.
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom;
        self
    }

    /// Enables drag-to-pan and wheel-to-zoom. Default: `false`.
    pub fn roam(mut self, roam: bool) -> Self {
        self.roam = roam;
        self
    }

    /// Uses your own projection instead of Mercator.
    pub fn projection(mut self, projection: MapProjection) -> Self {
        self.projection = Some(projection);
        self
    }

    /// Plots raw longitude and latitude without a projection.
    pub fn raw_projection(mut self) -> Self {
        self.projection = None;
        self
    }

    /// Container width over height. Defaults to the projected window's aspect.
    pub fn aspect_ratio(mut self, aspect: f32) -> Self {
        self.aspect_ratio = Some(aspect);
        self
    }

    /// Fixed chart height in points. Overrides `aspect_ratio`.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Overrides the colour scheme of `k`.
    pub fn is_dark_mode(mut self, dark: bool) -> Self {
        self.is_dark_mode = Some(dark);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let dark = self.is_dark_mode.unwrap_or(k.dark);
        let k = if dark == k.dark { k } else { Theme::of(dark) };
        let palette_colors = ChartPalette::map_colors(k);
        let ui = self.ui;
        let key = self.key.clone();
        let mem = ui.charts.get(&key);
        if let Some(memory) = mem {
            memory.scheme(crate::ui::ThemeStamp::of(k), ui.now);
        }
        let width = mem.map_or(0.0, |m| m.width);
        let height = mem.map_or(0.0, |m| m.height);
        let now = ui.now;
        let hover = mem.and_then(|m| m.lit());
        let hover_index = hover.and_then(|h| h.bubble());
        let pan = mem.map_or([0.0, 0.0], |m| m.pan.get());
        let zoom_extra = mem.map_or(1.0, zoom_factor);
        let aspect = self
            .height
            .is_none()
            .then(|| self.aspect_ratio.unwrap_or_else(|| projected_aspect(self.projection.as_ref())));

        let values: Vec<f64> = self.data.iter().map(|row| (self.value)(row)).collect();
        let names: Vec<String> = self.data.iter().map(|row| (self.name)(row)).collect();
        let vmin = values.iter().copied().fold(f64::INFINITY, f64::min);
        let vmax = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let vmin = if values.is_empty() { 0.0 } else { vmin };
        let vmax = if values.is_empty() { 1.0 } else { vmax };
        let resolved_min = self.min.unwrap_or(vmin);
        let resolved_max = self.max.unwrap_or(if vmax > vmin { vmax } else { vmin + 1.0 });
        let colors = self.color_range.clone().unwrap_or_else(|| palette_colors.scale.to_vec());
        let no_data = self.no_data_color.unwrap_or(palette_colors.area);
        let mut name_index: HashMap<&str, usize> = HashMap::with_capacity(names.len());
        for (i, name) in names.iter().enumerate() {
            name_index.entry(name.as_str()).or_insert(i);
        }
        let feature_row: Vec<Option<usize>> = self
            .geo
            .features
            .iter()
            .map(|feature| feature.property(&self.name_property).and_then(|name| name_index.get(name).copied()))
            .collect();

        let lens = Rc::clone(&ui.lens);
        let layout_key = key.clone();
        let layout = LayoutHandler::from_erased(move |mut s, rect: [f32; 4], tx: &mut Tx| {
            let ui = lens(s.reborrow());
            ui.now = tx.clock();
            let memory = ui.charts.entry(layout_key.clone()).or_default();
            if !memory.place(rect) {
                tx.live_only();
            }
        });
        let unmount_lens = Rc::clone(&ui.lens);
        let unmount_key = key.clone();
        let unmount = TxHandler::from_erased(move |mut s, tx| {
            if let Some(memory) = unmount_lens(s.reborrow()).charts.get_mut(&unmount_key) {
                memory.unmount();
            }
            tx.live_only();
        });
        let mut root = el().key(key.clone()).w_full().on_layout_handler(layout).on_unmount_handler(unmount);
        root = match self.height {
            Some(height) => root.h(height),
            None => root.aspect_ratio(aspect.unwrap_or(16.0 / 9.0)),
        };
        if width <= 0.0 {
            return root;
        }

        let geo = Rc::clone(&self.geo);
        let projection = self.projection.clone();
        let center = self.center;
        let zoom = self.zoom;
        let shape_rows = feature_row.clone();
        let shape_colors = colors.clone();
        let shape_values = values.clone();
        let opacities: Vec<f32> = (0..geo.features.len())
            .map(|i| {
                let to = if hover_index.is_some_and(|h| h != i) { 0.45 } else { 1.0 };
                mem.map_or(to, |m| {
                    m.motion.fit(geo.features.len());
                    m.motion.state(Channel::Opacity, i, to, now)
                })
            })
            .collect();
        let borders = mem.map_or_else(|| shared_borders(&geo).into(), |m| m.borders.get(&geo));
        let shape = move |[w, h]: [f32; 2], _: f32| {
            let view = map_view(projection.as_ref(), [w, h], center, zoom, pan, zoom_extra);
            let fills: Vec<Color> = (shape_rows.iter().zip(&opacities))
                .map(|(row, opacity)| {
                    let fill = match row.and_then(|row| shape_values.get(row)) {
                        Some(&value) => scale_color(&shape_colors, value, resolved_min, resolved_max),
                        None => no_data,
                    };
                    fill.alpha(fill.a * opacity)
                })
                .collect();
            let mut shape = close_borders(Shape::new(), &borders, &view, &fills);
            let projected = projected_features(&geo, &view);
            for (feature, &fill) in projected.iter().zip(&fills) {
                shape = shape.fill_path_with(&feature.path, FillRule::NonZero, fill);
            }
            shape
        };
        let land = el().pixel_snap(false).absolute(0.0, 0.0).w_full().h_full().clip_rounded(0.0).shape_with(shape);
        let mut canvas = mem.map_or_else(el, |m| m.canvas()).child(land);

        if self.show_tooltip
            && let Some(memory) = mem
            && let Some(tip) = memory.tip.get()
            && let Some(index) = tip.bubble()
        {
            canvas = canvas.child(
                if let Some(&Some(row)) = feature_row.get(index)
                    && let (Some(row), Some(name), Some(&value)) = (self.data.get(row), names.get(row), values.get(row))
                {
                    let content = if let Some(format) = &self.tooltip_formatter {
                        format(row)
                    } else {
                        MapTooltip::new(name.clone()).detail((self.value_format)(value))
                    };
                    tooltip_el(content, memory, [tip.x, tip.y], [width.floor(), height.floor()], k)
                } else {
                    let [x, y] = tooltip_place([tip.x, tip.y], [0.0, 0.0], [width.floor(), height.floor()]);
                    memory.float_empty(x, y)
                },
            );
        }

        if self.show_legend {
            let text_color = ChartPalette::text(crate::chart::color::TextColor::Primary, k);
            let bar = el().w(140.0).h(20.0).radius(3.0).linear_gradient(
                std::f32::consts::FRAC_PI_2,
                colors
                    .iter()
                    .enumerate()
                    .map(|(i, color)| {
                        let t = if colors.len() > 1 { i as f32 / (colors.len() - 1) as f32 } else { 0.0 };
                        (t, *color)
                    })
                    .collect::<Vec<_>>(),
            );
            let style = arial(11.0, 400.0, 20.0);
            let legend = row()
                .absolute(5.0, (height - 8.0 - 5.0 - 20.0).max(0.0))
                .h(20.0)
                .items_center()
                .gap(10.0)
                .child(arial_text("Low", style, text_color))
                .child(bar)
                .child(arial_text("High", style, text_color))
                .inert()
                .a11y_hidden();
            canvas = canvas.child(legend);
        }
        root = root.child(canvas);

        let geo_hit = Rc::clone(&self.geo);
        let rows_hit = Rc::new(feature_row.clone());
        let pointer_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let pointer_projection = self.projection.clone();
        let pointer_center = self.center;
        let pointer_zoom = self.zoom;
        let roam = self.roam;
        let hover_cb = self.on_region_hover.clone();
        let pointer = PointerHandler::from_erased(move |mut s, p: PointerEvent, tx: &mut Tx| {
            if roam {
                tx.set_cursor(p.pressing.then_some(Cursor::Grabbing));
            }
            let (target, old_target, mut changed) = {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(pointer_key.clone()).or_default();
                let old = memory.hover.get().and_then(|h| h.bubble());
                let old_pan = memory.pan.get();
                let view = map_view(
                    pointer_projection.as_ref(),
                    [p.w, p.h],
                    pointer_center,
                    pointer_zoom,
                    old_pan,
                    zoom_factor(memory),
                );
                drag_map(memory, &p, roam);
                let target = hit_region(&geo_hit, &view, [p.x, p.y]);
                let mut changed = (memory.pan.get() != old_pan)
                    | memory.hover_on(target.map(|index| ChartHover {
                        target: ChartTarget::Bubble(index),
                        x: p.x,
                        y: p.y,
                    }));
                // A region without a row has a tooltip too, but an empty one.
                changed |= memory.point_tip(memory.hover.get(), tx);
                (target, old, changed)
            };
            if old_target != target {
                let next_row = target.and_then(|index| rows_hit.get(index).copied().flatten());
                let old_row = old_target.and_then(|index| rows_hit.get(index).copied().flatten());
                if (next_row != old_row || next_row.is_some() || old_row.is_some())
                    && let Some(cb) = &hover_cb
                {
                    cb(next_row).call(s.reborrow(), tx);
                    changed = true;
                }
            }
            if !changed {
                tx.live_only();
            }
        });
        let leave_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let leave_cb = self.on_region_hover;
        let leave_rows = Rc::new(feature_row.clone());
        let leave = BoolHandler::from_erased(move |mut s, inside, tx: &mut Tx| {
            if inside {
                tx.live_only();
                return;
            }
            if roam {
                tx.set_cursor(None);
            }
            let (old_row, mut changed);
            {
                let ui = lens(s.reborrow());
                if let Some(memory) = ui.charts.get_mut(&leave_key) {
                    memory.last_pointer = None;
                    let old = memory.hover.get().and_then(|h| h.bubble());
                    old_row = old.and_then(|index| leave_rows.get(index).copied().flatten());
                    changed = memory.hover_out() | memory.point_tip(None, tx);
                } else {
                    old_row = None;
                    changed = false;
                }
            }
            if old_row.is_some()
                && let Some(cb) = &leave_cb
            {
                cb(None).call(s.reborrow(), tx);
                changed = true;
            }
            if !changed {
                tx.live_only();
            }
        });
        let press_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let click = self.on_region_click;
        let press_geo = Rc::clone(&self.geo);
        let press_rows = Rc::new(feature_row.clone());
        let press_projection = self.projection.clone();
        let press_center = self.center;
        let press_zoom = self.zoom;
        let press = TxHandler::from_erased(move |mut s, tx: &mut Tx| {
            let Some(point) = tx.press_point() else { return };
            let (pan, zoom_extra) = {
                let ui = lens(s.reborrow());
                ui.charts.get(&press_key).map_or(([0.0, 0.0], 1.0), |m| (m.pan.get(), zoom_factor(m)))
            };
            let view =
                map_view(press_projection.as_ref(), [point.w, point.h], press_center, press_zoom, pan, zoom_extra);
            if let Some(index) = hit_region(&press_geo, &view, [point.x, point.y])
                && let Some(&Some(row)) = press_rows.get(index)
                && let Some(cb) = &click
            {
                cb(row).call(s.reborrow(), tx);
            }
        });
        root = root.on_pointer_move_local_handler(pointer).on_hover_change_handler(leave).on_press(press);
        let region = mem.and_then(|memory| memory.hover.get()).and_then(|hover| hover.bubble());
        let on_data = region.is_some_and(|index| feature_row.get(index).is_some_and(Option::is_some));
        root = root.cursor(map_cursor(on_data, self.roam));
        if self.roam {
            let wheel_key = key.clone();
            let lens = Rc::clone(&ui.lens);
            let base_zoom = self.zoom;
            let wheel = WheelHandler::from_erased(move |mut s, ev: WheelEvent, _: &mut Tx| {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(wheel_key.clone()).or_default();
                // 40 points count as one notch.
                zoom_by(memory, ev.ticks.unwrap_or(ev.dy / 40.0), [ev.x, ev.y], base_zoom)
            });
            let pinch_key = key.clone();
            let lens = Rc::clone(&ui.lens);
            let pinch = MagnifyHandler::from_erased(move |mut s, ev: MagnifyEvent, _: &mut Tx| {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(pinch_key.clone()).or_default();
                zoom_by(memory, ev.ticks.unwrap_or(ev.delta), [ev.x, ev.y], base_zoom)
            });
            root = root.on_wheel_handler(wheel).on_magnify_handler(pinch);
        }
        root
    }
}

/// ECharts' pointer shapes: a hand over data, and an open or closed hand over a map that moves.
fn map_cursor(on_data: bool, roam: bool) -> Cursor {
    match (on_data, roam) {
        (true, _) => Cursor::Pointer,
        (false, true) => Cursor::Grab,
        (false, false) => Cursor::Default,
    }
}

fn zoom_factor(memory: &ChartMemory) -> f32 {
    if memory.zoom.get() > 0.0 { memory.zoom.get() } else { 1.0 }
}

fn map_view(
    projection: Option<&MapProjection>,
    size: [f32; 2],
    center: Option<[f64; 2]>,
    zoom: f32,
    pan: [f32; 2],
    zoom_extra: f32,
) -> GeoView {
    GeoView::new(projection, [size[0].floor(), size[1].floor()], center, zoom, (pan, zoom_extra))
}

/// Moves a map with the pressed pointer.
fn drag_map(memory: &mut ChartMemory, p: &PointerEvent, roam: bool) {
    if let Some(last) = memory.last_pointer.replace([p.x, p.y])
        && roam
        && p.pressing
    {
        memory.pan.get_mut()[0] += p.x - last[0];
        memory.pan.get_mut()[1] += p.y - last[1];
    }
}

/// Zooms a map around `at`. ECharts zooms in steps that follow the notches of the wheel only roughly.
fn zoom_by(memory: &mut ChartMemory, turned: f32, at: [f32; 2], base_zoom: f32) -> bool {
    if turned == 0.0 {
        return false;
    }
    let step: f32 = match turned.abs() {
        far if far > 3.0 => 1.4,
        some if some > 1.0 => 1.2,
        _ => 1.1,
    };
    let step = if turned > 0.0 { step } else { 1.0 / step };
    let old = zoom_factor(memory);
    let total = (base_zoom * old * step).clamp(1.0f32.min(base_zoom), base_zoom * MAX_ZOOM_FACTOR);
    let next = total / base_zoom;
    let ratio = next / old;
    let cx = memory.width / 2.0;
    let cy = memory.height / 2.0;
    memory.pan.get_mut()[0] = at[0] - cx - (at[0] - cx - memory.pan.get()[0]) * ratio;
    memory.pan.get_mut()[1] = at[1] - cy - (at[1] - cy - memory.pan.get()[1]) * ratio;
    memory.zoom.set(next);
    true
}

const PROJECTED_CACHE_CAP: usize = 8;

struct ProjectedFeature {
    path: Path,
    polygons: Vec<Vec<Vec<[f32; 2]>>>,
    bbox: [f32; 4],
}

struct ProjectedEntry {
    geo: Weak<MapGeoJson>,
    len: usize,
    view: GeoViewKey,
    features: Rc<[ProjectedFeature]>,
}

thread_local! {
    static PROJECTED_CACHE: RefCell<Vec<ProjectedEntry>> = const { RefCell::new(Vec::new()) };
}

fn projected_features(geo: &Rc<MapGeoJson>, view: &GeoView) -> Rc<[ProjectedFeature]> {
    let view_key = view.cache_key();
    let len = geo.features.len();
    if let Some(cached) = PROJECTED_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let index = cache.iter().position(|entry| {
            entry.len == len && entry.view == view_key && entry.geo.upgrade().is_some_and(|g| Rc::ptr_eq(&g, geo))
        })?;
        let entry = cache.remove(index);
        let features = Rc::clone(&entry.features);
        cache.push(entry);
        Some(features)
    }) {
        return cached;
    }

    let mut features = Vec::with_capacity(len);
    for feature in &geo.features {
        let mut path = Path::new();
        let mut polygons = Vec::with_capacity(feature.polygons.len());
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for polygon in &feature.polygons {
            let mut rings = Vec::with_capacity(polygon.len());
            for ring in polygon {
                if ring.len() < 3 {
                    continue;
                }
                let points = view.ring(ring);
                if let Some((&first, rest)) = points.split_first() {
                    path = path.move_to(first);
                    min_x = min_x.min(first[0]);
                    min_y = min_y.min(first[1]);
                    max_x = max_x.max(first[0]);
                    max_y = max_y.max(first[1]);
                    for &point in rest {
                        path = path.line_to(point);
                        min_x = min_x.min(point[0]);
                        min_y = min_y.min(point[1]);
                        max_x = max_x.max(point[0]);
                        max_y = max_y.max(point[1]);
                    }
                    path = path.close();
                }
                rings.push(points);
            }
            if !rings.is_empty() {
                polygons.push(rings);
            }
        }
        features.push(ProjectedFeature { path, polygons, bbox: [min_x, min_y, max_x, max_y] });
    }

    let features: Rc<[ProjectedFeature]> = features.into();
    PROJECTED_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.retain(|entry| entry.geo.strong_count() > 0);
        if cache.len() >= PROJECTED_CACHE_CAP {
            cache.remove(0);
        }
        cache.push(ProjectedEntry { geo: Rc::downgrade(geo), len, view: view_key, features: Rc::clone(&features) });
    });
    features
}

/// The borders that two regions of a map share.
#[derive(Default)]
pub(crate) struct Borders(RefCell<Option<Bordered>>);

struct Bordered {
    geo: Rc<MapGeoJson>,
    borders: Rc<[Border]>,
}

struct Border {
    lower: usize,
    upper: usize,
    points: Vec<[f32; 2]>,
}

impl Borders {
    fn get(&self, geo: &Rc<MapGeoJson>) -> Rc<[Border]> {
        let mut kept = self.0.borrow_mut();
        if kept.as_ref().is_none_or(|kept| !Rc::ptr_eq(&kept.geo, geo)) {
            *kept = None;
        }
        let new = || Bordered { geo: Rc::clone(geo), borders: shared_borders(geo).into() };
        Rc::clone(&kept.get_or_insert_with(new).borders)
    }
}

fn shared_borders(geo: &MapGeoJson) -> Vec<Border> {
    // Neighbours round the same point differently.
    let place = |point: [f32; 2]| point.map(|degrees| (degrees * 100.0).round() as i32);
    let mut regions: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
    for (index, feature) in geo.features.iter().enumerate() {
        for &point in feature.polygons.iter().flatten().flatten() {
            let at = regions.entry(place(point)).or_default();
            if at.last() != Some(&index) {
                at.push(index);
            }
        }
    }
    let mut seen = HashSet::new();
    let mut borders: Vec<Border> = Vec::new();
    for (index, feature) in geo.features.iter().enumerate() {
        for ring in feature.polygons.iter().flatten() {
            // Regions share an edge when they share both its ends. One of them can have more points between.
            let mut last = None;
            for (&from, &to) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                if place(from) == place(to) {
                    continue;
                }
                let ends = &regions[&place(to)];
                let mut edge = [place(from), place(to)];
                edge.sort_unstable();
                let other = regions[&place(from)]
                    .iter()
                    .copied()
                    .find(|other| *other != index && ends.contains(other))
                    .filter(|_| seen.insert(edge));
                match (other, borders.last_mut()) {
                    (Some(_), Some(border)) if last == other => border.points.push(to),
                    (Some(other), _) => {
                        let (lower, upper) = (index.min(other), index.max(other));
                        borders.push(Border { lower, upper, points: vec![from, to] });
                    }
                    (None, _) => {}
                }
                last = other;
            }
        }
    }
    borders
}

/// Lays the colour of the lower region under each border of two regions. Without it the page shines through the
/// soft edges of both, as a hairline that a browser does not show.
fn close_borders(mut shape: Shape, borders: &[Border], view: &GeoView, fills: &[Color]) -> Shape {
    for border in borders {
        let color = under_color(fills[border.lower], fills[border.upper].a);
        // Rune cuts a longer stroke into triangles in every frame, but not a single segment.
        for ends in view.ring(&border.points).windows(2) {
            shape = shape.segment(ends[0], ends[1], 1.0, LineCap::Butt, color);
        }
    }
    shape
}

/// The colour under a border: just strong enough that a pixel shared in half by both regions lets as much of the
/// page through as the regions do.
fn under_color(lower: Color, upper: f32) -> Color {
    let through = (1.0 - lower.a / 2.0) * (1.0 - upper / 2.0);
    lower.alpha(1.0 - (1.0 - (lower.a + upper) / 2.0) / through)
}

fn draw_land(mut shape: Shape, geo: &Rc<MapGeoJson>, view: &GeoView, color: Color) -> Shape {
    let style = StrokeStyle::new().with_cap(LineCap::Butt).with_join(LineJoin::Miter).with_miter_limit(10.0);
    let projected = projected_features(geo, view);
    for feature in projected.iter() {
        shape = shape.fill_path_with(&feature.path, FillRule::NonZero, color);
        shape = shape.stroke_path_styled(&feature.path, 0.5, &style, color);
    }
    shape
}

fn hit_bubble(hits: &[BubbleHit], view: &GeoView, point: [f32; 2]) -> Option<usize> {
    hits.iter().enumerate().rev().find_map(|(i, bubble)| {
        let center = view.point([bubble.lng, bubble.lat]);
        let dx = point[0] - center[0];
        let dy = point[1] - center[1];
        (dx * dx + dy * dy <= bubble.radius * bubble.radius).then_some(i)
    })
}

fn hit_region(geo: &Rc<MapGeoJson>, view: &GeoView, point: [f32; 2]) -> Option<usize> {
    let projected = projected_features(geo, view);
    projected.iter().enumerate().rev().find_map(|(i, feature)| {
        let [min_x, min_y, max_x, max_y] = feature.bbox;
        if point[0] < min_x || point[0] > max_x || point[1] < min_y || point[1] > max_y {
            return None;
        }
        contains(&feature.polygons, point).then_some(i)
    })
}

fn srgb_bytes(color: Color) -> [f64; 3] {
    let byte = |linear: f32| {
        let encoded = if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };
        f64::from((encoded * 255.0).round() as u8)
    };
    [byte(color.r), byte(color.g), byte(color.b)]
}

fn scale_color(stops: &[Color], value: f64, min: f64, max: f64) -> Color {
    let Some(first) = stops.first() else { return Color::TRANSPARENT };
    if stops.len() == 1 {
        return *first;
    }
    let span = max - min;
    let t = if span == 0.0 { 0.5 } else { ((value - min) / span).clamp(0.0, 1.0) };
    let pos = t * (stops.len() - 1) as f64;
    let left = pos.floor() as usize;
    let right = pos.ceil() as usize;
    let dv = pos - left as f64;
    let (Some(&left_color), Some(&right_color)) = (stops.get(left), stops.get(right)) else {
        return Color::TRANSPARENT;
    };
    let a = srgb_bytes(left_color);
    let b = srgb_bytes(right_color);
    let channel = |i: usize| (a[i] + (b[i] - a[i]) * dv).round().clamp(0.0, 255.0) as u8;
    Color::srgb_u8(channel(0), channel(1), channel(2))
}

/// How high a line of 12-point text is among 13-point text in a browser.
const INLINE_LINE: f32 = 20.5;

fn tooltip_el(tip: MapTooltip, memory: &ChartMemory, pointer: [f32; 2], view: [f32; 2], k: &Theme) -> El {
    let title_style = arial(if tip.inline { 12.0 } else { 13.0 }, 700.0, 20.0);
    let detail_style = arial(if tip.inline { 12.0 } else { 13.0 }, 400.0, 20.0);
    let title_w = tip.title.as_deref().map_or(0.0, |s| measure_text(s, title_style));
    let detail_w = tip.detail.as_deref().map_or(0.0, |s| measure_text(s, detail_style));
    let (width, height) = if tip.inline {
        let w = title_w + if tip.title.is_some() && tip.detail.is_some() { 8.0 } else { 0.0 } + detail_w + 18.0;
        (w, INLINE_LINE + 18.0)
    } else {
        let lines = usize::from(tip.title.is_some()) + usize::from(tip.detail.is_some());
        let gap = if lines > 1 { 2.0 } else { 0.0 };
        (title_w.max(detail_w) + 18.0, lines as f32 * 20.0 + gap + 18.0)
    };
    let content = if tip.inline {
        let mut line = row();
        if let Some(title) = &tip.title {
            line = line.child(arial_text(title.clone(), title_style, k.text_default));
        }
        if let Some(detail) = &tip.detail {
            line = line.child(arial_text(detail.clone(), detail_style, k.text_subtle));
        }
        line.gap(8.0).items_start().h(INLINE_LINE)
    } else {
        let mut column = col().gap(2.0);
        if let Some(title) = &tip.title {
            column = column.child(arial_text(title.clone(), title_style, k.text_default));
        }
        if let Some(detail) = &tip.detail {
            column = column.child(arial_text(detail.clone(), detail_style, k.text_subtle));
        }
        column
    };
    let [x, y] = tooltip_place(pointer, [width, height], view);
    let shadow = Shadow { x: 1.0, y: 2.0, blur: 10.0, spread: 0.0, color: Color::BLACK.alpha(0.2), inset: false };
    let shell = el()
        .padding(8.0)
        .border(1.0, k.line)
        .border_layout()
        .radius(8.0)
        .fill(k.base)
        .box_shadow(shadow)
        .inert()
        .a11y_hidden()
        .child(content);
    memory.float(shell, x, y)
}

/// Where ECharts puts a tooltip: 20 points below and right of the pointer, or on the other side where that does not fit.
fn tooltip_place(pointer: [f32; 2], [width, height]: [f32; 2], view: [f32; 2]) -> [f32; 2] {
    [
        if pointer[0] + width + 20.0 + 2.0 > view[0] { pointer[0] - width - 20.0 } else { pointer[0] + 20.0 },
        if pointer[1] + height + 20.0 > view[1] { pointer[1] - height - 20.0 } else { pointer[1] + 20.0 },
    ]
}
