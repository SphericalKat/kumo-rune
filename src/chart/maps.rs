//! Bubble and choropleth maps, drawn with ECharts' layout and Rune's shapes.

use std::f32::consts::TAU;
use std::rc::Rc;

use rune::el::handlers::{BoolHandler, LayoutHandler, PointerHandler, WheelHandler};
use rune::{
    Color, El, Family, FillRule, LineCap, LineJoin, Path, PointerEvent, Shadow, Shape, StrokeStyle, TextStyle, Tx,
    TxHandler, WheelEvent, col, el, row, text,
};

use crate::base::{On, on};
use crate::chart::color::ChartPalette;
use crate::chart::geo::{GeoView, MapGeoJson, MapProjection, contains, projected_aspect};
use crate::ui::{ChartHover, ChartTarget};
use crate::{Theme, Ui};

const ENTER_SECONDS: f64 = 0.5;
const HOVER_SECONDS: f64 = 0.3;
const MAX_ZOOM_FACTOR: f32 = 8.0;

/// The content of a map tooltip.
#[derive(Clone, Debug)]
pub struct MapTooltip {
    pub title: Option<String>,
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

/// A bubble on a [`BubbleMap`].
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
        let palette = Theme { dark, ..*k };
        let k = &palette;
        let palette_colors = ChartPalette::map_colors(k);
        let ui = self.ui;
        let key = self.key.clone();
        let mem = ui.charts.get(&key);
        let width = mem.map_or(0.0, |m| m.width);
        let height = mem.map_or(0.0, |m| m.height);
        let now = ui.now;
        let hover = mem.and_then(|m| m.hover);
        let hover_index = map_hover(hover);
        let hover_since = mem.map_or(0.0, |m| m.hover_since);
        let hover_prev = mem.and_then(|m| m.hover_prev);
        let started = mem.and_then(|m| m.started);
        let duration = mem.map_or(ENTER_SECONDS, |m| m.duration);
        let entrance = started.map_or(0.0, |s| ((now - s) / duration).clamp(0.0, 1.0)) as f32;
        let pan = mem.map_or([0.0, 0.0], |m| m.pan);
        let zoom_extra = mem.map_or(1.0, |m| if m.zoom > 0.0 { m.zoom } else { 1.0 });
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
            .enumerate()
            .map(|(i, row)| {
                let value = values[i];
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
            if (memory.width - rect[2]).abs() > 0.01 || (memory.height - rect[3]).abs() > 0.01 {
                memory.width = rect[2];
                memory.height = rect[3];
            }
            if memory.started.is_none() {
                memory.started = Some(clock);
                memory.duration = ENTER_SECONDS;
                memory.until = clock + ENTER_SECONDS;
            }
        });

        let mut root = el().key(key.clone()).w_full().pixel_snap(false).on_layout_handler(layout);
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
        let shape_points = points.clone();
        let shape = move |[w, h]: [f32; 2], _: f32| {
            let view = GeoView::new(projection.as_ref(), [w.floor(), h.floor()], center, zoom, (pan, zoom_extra));
            let mut shape = Shape::new();
            shape = draw_land(shape, &geo, &view, area);
            for (i, point) in shape_points.iter().enumerate() {
                let (scale, alpha) = bubble_state(i, entrance, hover_index, hover_since, hover_prev, now);
                let radius = point.radius * scale;
                if radius <= 0.0 || alpha <= 0.0 {
                    continue;
                }
                let [cx, cy] = view.point([point.lng, point.lat]);
                let circle = circle_points(cx, cy, radius, 64);
                shape = shape.fill(circle.clone(), point.color.alpha(point.color.a * alpha));
                if point.border_width > 0.0 && point.border_color.a > 0.0 {
                    let style = StrokeStyle::new().with_cap(LineCap::Butt).with_join(LineJoin::Round);
                    shape = shape.stroke_styled(
                        circle,
                        true,
                        point.border_width,
                        style,
                        point.border_color.alpha(point.border_color.a * alpha),
                    );
                }
            }
            shape
        };
        root = root.child(el().absolute(0.0, 0.0).w_full().h_full().clip_rounded(0.0).shape_with(shape));

        if self.show_tooltip
            && let Some(index) = hover_index
            && let Some(point) = points.get(index)
            && let Some(tip) = &hover
        {
            let content = if let Some(format) = &self.tooltip_formatter {
                format(&self.data[index])
            } else {
                let mut tip = MapTooltip { title: point.name.clone(), detail: None, inline: false };
                tip.detail = Some((self.value_format)(point.value));
                tip
            };
            root = root.child(tooltip_el(content, [tip.x, tip.y], [width.floor(), height.floor()], k));
        }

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
            let clock = tx.clock();
            let target = {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(pointer_key.clone()).or_default();
                let pan = memory.pan;
                let zoom_extra = if memory.zoom > 0.0 { memory.zoom } else { 1.0 };
                if roam && p.pressing {
                    if let Some(last) = memory.last_pointer {
                        memory.pan[0] += p.x - last[0];
                        memory.pan[1] += p.y - last[1];
                    }
                    memory.last_pointer = Some([p.x, p.y]);
                    (None, true)
                } else {
                    memory.last_pointer = Some([p.x, p.y]);
                    let view = GeoView::new(
                        pointer_projection.as_ref(),
                        [p.w.floor(), p.h.floor()],
                        pointer_center,
                        pointer_zoom,
                        (pan, zoom_extra),
                    );
                    let hit = hit_bubble(&pointer_hits, &view, [p.x, p.y]);
                    (hit, false)
                }
            };
            let target = target.0;
            let old;
            {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(pointer_key.clone()).or_default();
                old = map_hover(memory.hover);
                if old != target {
                    if let Some(index) = old {
                        memory.hover_prev = Some((index, clock));
                    }
                    memory.hover_since = clock;
                    memory.until = memory.until.max(clock + HOVER_SECONDS);
                }
                memory.hover = target.map(|index| ChartHover { target: ChartTarget::Map(index), x: p.x, y: p.y });
            }
            if old != target
                && let Some(cb) = &hover_cb
            {
                cb(target).call(s.reborrow(), tx);
            }
        });
        let leave_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let leave_cb = self.on_bubble_hover;
        let leave = BoolHandler::from_erased(move |mut s, inside, tx: &mut Tx| {
            if inside {
                return;
            }
            let clock = tx.clock();
            let old;
            {
                let ui = lens(s.reborrow());
                if let Some(memory) = ui.charts.get_mut(&leave_key) {
                    memory.last_pointer = None;
                    old = map_hover(memory.hover);
                    if old.is_some() {
                        memory.hover_prev = old.map(|index| (index, clock));
                        memory.hover_since = clock;
                        memory.until = memory.until.max(clock + HOVER_SECONDS);
                    }
                    memory.hover = None;
                } else {
                    old = None;
                }
            }
            if old.is_some()
                && let Some(cb) = &leave_cb
            {
                cb(None).call(s.reborrow(), tx);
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
                ui.charts
                    .get(&press_key)
                    .map_or(([0.0, 0.0], 1.0), |m| (m.pan, if m.zoom > 0.0 { m.zoom } else { 1.0 }))
            };
            let view = GeoView::new(
                press_projection.as_ref(),
                [point.w.floor(), point.h.floor()],
                press_center,
                press_zoom,
                (pan, zoom_extra),
            );
            if let Some(index) = hit_bubble(&press_hits, &view, [point.x, point.y])
                && let Some(cb) = &click
            {
                cb(index).call(s.reborrow(), tx);
            }
        });

        root = root.on_pointer_move_local_handler(pointer).on_hover_change_handler(leave).on_press(press);
        if self.roam {
            let wheel_key = key.clone();
            let lens = Rc::clone(&ui.lens);
            let base_zoom = self.zoom;
            let min_zoom = 1.0f32.min(base_zoom);
            let max_zoom = base_zoom * MAX_ZOOM_FACTOR;
            let wheel = WheelHandler::from_erased(move |mut s, ev: WheelEvent, _tx: &mut Tx| {
                if ev.dy == 0.0 {
                    return false;
                }
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(wheel_key.clone()).or_default();
                let old = if memory.zoom > 0.0 { memory.zoom } else { 1.0 };
                let total = (base_zoom * old * (-ev.dy * 0.01).exp()).clamp(min_zoom, max_zoom);
                let next = total / base_zoom;
                let cx = memory.width / 2.0;
                let cy = memory.height / 2.0;
                let ratio = next / old;
                memory.pan[0] = ev.x - cx - ((ev.x - cx - memory.pan[0]) / 1.0) * ratio;
                memory.pan[1] = ev.y - cy - ((ev.y - cy - memory.pan[1]) / 1.0) * ratio;
                memory.zoom = next;
                memory.hover = None;
                memory.until = memory.until.max(_tx.clock());
                true
            });
            root = root.on_wheel_handler(wheel);
        }
        root
    }
}

#[derive(Clone)]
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

struct BubbleHit {
    lng: f64,
    lat: f64,
    radius: f32,
}

/// A region-shaded map. Data rows join to features by `name_property`.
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
        let palette = Theme { dark, ..*k };
        let k = &palette;
        let palette_colors = ChartPalette::map_colors(k);
        let ui = self.ui;
        let key = self.key.clone();
        let mem = ui.charts.get(&key);
        let width = mem.map_or(0.0, |m| m.width);
        let height = mem.map_or(0.0, |m| m.height);
        let now = ui.now;
        let hover = mem.and_then(|m| m.hover);
        let hover_index = map_hover(hover);
        let hover_since = mem.map_or(0.0, |m| m.hover_since);
        let hover_prev = mem.and_then(|m| m.hover_prev);
        let pan = mem.map_or([0.0, 0.0], |m| m.pan);
        let zoom_extra = mem.map_or(1.0, |m| if m.zoom > 0.0 { m.zoom } else { 1.0 });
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
        let feature_row: Vec<Option<usize>> = self
            .geo
            .features
            .iter()
            .map(|feature| names.iter().position(|name| feature.property(&self.name_property) == Some(name.as_str())))
            .collect();

        let lens = Rc::clone(&ui.lens);
        let layout_key = key.clone();
        let layout = LayoutHandler::from_erased(move |mut s, rect: [f32; 4], tx: &mut Tx| {
            let ui = lens(s.reborrow());
            ui.now = tx.clock();
            let memory = ui.charts.entry(layout_key.clone()).or_default();
            if (memory.width - rect[2]).abs() > 0.01 || (memory.height - rect[3]).abs() > 0.01 {
                memory.width = rect[2];
                memory.height = rect[3];
            }
        });
        let mut root = el().key(key.clone()).w_full().pixel_snap(false).on_layout_handler(layout);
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
        let shape = move |[w, h]: [f32; 2], _: f32| {
            let view = GeoView::new(projection.as_ref(), [w.floor(), h.floor()], center, zoom, (pan, zoom_extra));
            let mut shape = Shape::new();
            for (index, feature) in geo.features.iter().enumerate() {
                let fill = match shape_rows[index] {
                    Some(row) => scale_color(&shape_colors, shape_values[row], resolved_min, resolved_max),
                    None => no_data,
                };
                let opacity = region_opacity(index, hover_index, hover_since, hover_prev, now);
                let path = region_path(&view, feature);
                shape = shape.fill_path_with(&path, FillRule::NonZero, fill.alpha(fill.a * opacity));
            }
            shape
        };
        root = root.child(el().absolute(0.0, 0.0).w_full().h_full().clip_rounded(0.0).shape_with(shape));

        if self.show_tooltip
            && let Some(index) = hover_index
            && let (Some(tip), Some(row)) = (hover, feature_row[index])
        {
            let content = if let Some(format) = &self.tooltip_formatter {
                format(&self.data[row])
            } else {
                MapTooltip::new(names[row].clone()).detail((self.value_format)(values[row]))
            };
            root = root.child(tooltip_el(content, [tip.x, tip.y], [width.floor(), height.floor()], k));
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
            root = root.child(legend);
        }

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
            let clock = tx.clock();
            let (target, old_target) = {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(pointer_key.clone()).or_default();
                let old = map_hover(memory.hover);
                let target = if roam && p.pressing {
                    if let Some(last) = memory.last_pointer {
                        memory.pan[0] += p.x - last[0];
                        memory.pan[1] += p.y - last[1];
                    }
                    memory.last_pointer = Some([p.x, p.y]);
                    None
                } else {
                    memory.last_pointer = Some([p.x, p.y]);
                    let pan = memory.pan;
                    let zoom_extra = if memory.zoom > 0.0 { memory.zoom } else { 1.0 };
                    let view = GeoView::new(
                        pointer_projection.as_ref(),
                        [p.w.floor(), p.h.floor()],
                        pointer_center,
                        pointer_zoom,
                        (pan, zoom_extra),
                    );
                    hit_region(&geo_hit, &view, [p.x, p.y])
                };
                if old != target {
                    if let Some(index) = old {
                        memory.hover_prev = Some((index, clock));
                    }
                    memory.hover_since = clock;
                    memory.until = memory.until.max(clock + HOVER_SECONDS);
                }
                memory.hover = target.map(|index| ChartHover { target: ChartTarget::Map(index), x: p.x, y: p.y });
                (target, old)
            };
            if old_target != target {
                let next_row = target.and_then(|index| rows_hit[index]);
                let old_row = old_target.and_then(|index| rows_hit[index]);
                if (next_row != old_row || next_row.is_some() || old_row.is_some())
                    && let Some(cb) = &hover_cb
                {
                    cb(next_row).call(s.reborrow(), tx);
                }
            }
        });
        let leave_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let leave_cb = self.on_region_hover;
        let leave_rows = Rc::new(feature_row.clone());
        let leave = BoolHandler::from_erased(move |mut s, inside, tx: &mut Tx| {
            if inside {
                return;
            }
            let clock = tx.clock();
            let old_row;
            {
                let ui = lens(s.reborrow());
                if let Some(memory) = ui.charts.get_mut(&leave_key) {
                    memory.last_pointer = None;
                    let old = map_hover(memory.hover);
                    old_row = old.and_then(|index| leave_rows[index]);
                    if let Some(index) = old {
                        memory.hover_prev = Some((index, clock));
                        memory.hover_since = clock;
                        memory.until = memory.until.max(clock + HOVER_SECONDS);
                    }
                    memory.hover = None;
                } else {
                    old_row = None;
                }
            }
            if old_row.is_some()
                && let Some(cb) = &leave_cb
            {
                cb(None).call(s.reborrow(), tx);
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
                ui.charts
                    .get(&press_key)
                    .map_or(([0.0, 0.0], 1.0), |m| (m.pan, if m.zoom > 0.0 { m.zoom } else { 1.0 }))
            };
            let view = GeoView::new(
                press_projection.as_ref(),
                [point.w.floor(), point.h.floor()],
                press_center,
                press_zoom,
                (pan, zoom_extra),
            );
            if let Some(index) = hit_region(&press_geo, &view, [point.x, point.y])
                && let Some(row) = press_rows[index]
                && let Some(cb) = &click
            {
                cb(row).call(s.reborrow(), tx);
            }
        });
        root = root.on_pointer_move_local_handler(pointer).on_hover_change_handler(leave).on_press(press);
        if self.roam {
            let wheel_key = key.clone();
            let lens = Rc::clone(&ui.lens);
            let base_zoom = self.zoom;
            let min_zoom = 1.0f32.min(base_zoom);
            let max_zoom = base_zoom * MAX_ZOOM_FACTOR;
            let wheel = WheelHandler::from_erased(move |mut s, ev: WheelEvent, tx: &mut Tx| {
                if ev.dy == 0.0 {
                    return false;
                }
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(wheel_key.clone()).or_default();
                let old = if memory.zoom > 0.0 { memory.zoom } else { 1.0 };
                let total = (base_zoom * old * (-ev.dy * 0.01).exp()).clamp(min_zoom, max_zoom);
                let next = total / base_zoom;
                let cx = memory.width / 2.0;
                let cy = memory.height / 2.0;
                let ratio = next / old;
                memory.pan[0] = ev.x - cx - (ev.x - cx - memory.pan[0]) * ratio;
                memory.pan[1] = ev.y - cy - (ev.y - cy - memory.pan[1]) * ratio;
                memory.zoom = next;
                memory.hover = None;
                memory.until = memory.until.max(tx.clock());
                true
            });
            root = root.on_wheel_handler(wheel);
        }
        root
    }
}

fn map_hover(hover: Option<ChartHover>) -> Option<usize> {
    hover.and_then(|h| match h.target {
        ChartTarget::Map(index) => Some(index),
        _ => None,
    })
}

fn cubic_out(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

fn cubic_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}

fn bubble_state(
    index: usize,
    entrance: f32,
    hover: Option<usize>,
    hover_since: f64,
    prev: Option<(usize, f64)>,
    now: f64,
) -> (f32, f32) {
    let ease_in = cubic_in_out(entrance);
    let (scale, opacity) = if hover == Some(index) {
        let t = cubic_out(((now - hover_since) / HOVER_SECONDS).clamp(0.0, 1.0) as f32);
        (1.0 + 0.2 * t, 0.8 + 0.2 * t)
    } else if let Some((_, since)) = prev.filter(|(i, _)| *i == index) {
        let t = cubic_out(((now - since) / HOVER_SECONDS).clamp(0.0, 1.0) as f32);
        (1.2 - 0.2 * t, 1.0 - 0.2 * t)
    } else {
        (1.0, 0.8)
    };
    (ease_in * scale, ease_in * opacity)
}

fn region_opacity(index: usize, hover: Option<usize>, hover_since: f64, prev: Option<(usize, f64)>, now: f64) -> f32 {
    let Some(hovered) = hover else {
        return match prev {
            Some((prev_index, since)) if prev_index != index => {
                let t = cubic_out(((now - since) / HOVER_SECONDS).clamp(0.0, 1.0) as f32);
                0.45 + 0.55 * t
            }
            _ => 1.0,
        };
    };
    if hovered == index {
        return if prev.is_some_and(|(i, _)| i != hovered) {
            let t = cubic_out(((now - hover_since) / HOVER_SECONDS).clamp(0.0, 1.0) as f32);
            0.45 + 0.55 * t
        } else {
            1.0
        };
    }
    let t = cubic_out(((now - hover_since) / HOVER_SECONDS).clamp(0.0, 1.0) as f32);
    match prev {
        Some((prev_index, _)) if prev_index == index => 1.0 - 0.55 * t,
        Some(_) => 0.45,
        None => 1.0 - 0.55 * t,
    }
}

fn circle_points(cx: f32, cy: f32, radius: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..steps)
        .map(|i| {
            let a = i as f32 * TAU / steps as f32;
            let (sin, cos) = a.sin_cos();
            [cx + cos * radius, cy + sin * radius]
        })
        .collect()
}

fn region_path(view: &GeoView, feature: &crate::MapFeature) -> Path {
    let mut path = Path::new();
    for polygon in &feature.polygons {
        for ring in polygon {
            if ring.len() < 3 {
                continue;
            }
            let points = view.ring(ring);
            path = path.move_to(points[0]);
            for &point in &points[1..] {
                path = path.line_to(point);
            }
            path = path.close();
        }
    }
    path
}

fn draw_land(mut shape: Shape, geo: &MapGeoJson, view: &GeoView, color: Color) -> Shape {
    let style = StrokeStyle::new().with_cap(LineCap::Butt).with_join(LineJoin::Miter).with_miter_limit(10.0);
    for feature in &geo.features {
        let path = region_path(view, feature);
        shape = shape.fill_path_with(&path, FillRule::NonZero, color);
        shape = shape.stroke_path_styled(&path, 0.5, &style, color);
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

fn hit_region(geo: &MapGeoJson, view: &GeoView, point: [f32; 2]) -> Option<usize> {
    geo.features.iter().enumerate().rev().find_map(|(i, feature)| {
        let polygons: Vec<Vec<Vec<[f32; 2]>>> =
            feature.polygons.iter().map(|polygon| polygon.iter().map(|ring| view.ring(ring)).collect()).collect();
        contains(&polygons, point).then_some(i)
    })
}

fn srgb_bytes(color: Color) -> [f64; 3] {
    let hex = color.hex();
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_or(0.0, f64::from);
    [byte(1), byte(3), byte(5)]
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
    let a = srgb_bytes(stops[left]);
    let b = srgb_bytes(stops[right]);
    let channel = |i: usize| (a[i] + (b[i] - a[i]) * dv).round().clamp(0.0, 255.0) as u8;
    Color::srgb_u8(channel(0), channel(1), channel(2))
}

fn arial(size: f32, weight: f32, line_height: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Arial")).lh(line_height)
}

fn arial_shift(style: TextStyle) -> f32 {
    let (up, down) = (0.9052734, 0.2119141);
    let (up, down, line) = (up * style.size, down * style.size, style.line_px());
    let browser = up.round() + ((line - up.round() - down.round()) / 2.0).floor();
    browser - ((line - up - down) / 2.0 + up)
}

fn arial_text(words: impl Into<String>, style: TextStyle, color: Color) -> El {
    text(words.into()).font(style).color(color).offset(0.0, arial_shift(style))
}

fn measure_text(words: &str, style: TextStyle) -> f32 {
    rune::text::measure(words, &[], style, None).0
}

fn tooltip_el(tip: MapTooltip, pointer: [f32; 2], view: [f32; 2], k: &Theme) -> El {
    let title_style = arial(if tip.inline { 12.0 } else { 13.0 }, 700.0, 20.0);
    let detail_style = arial(if tip.inline { 12.0 } else { 13.0 }, 400.0, 20.0);
    let title_w = tip.title.as_deref().map_or(0.0, |s| measure_text(s, title_style));
    let detail_w = tip.detail.as_deref().map_or(0.0, |s| measure_text(s, detail_style));
    let (width, height) = if tip.inline {
        let w = title_w + if tip.title.is_some() && tip.detail.is_some() { 8.0 } else { 0.0 } + detail_w + 18.0;
        (w, 38.0)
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
        line.gap(8.0)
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
    let x = if pointer[0] + width + 20.0 + 2.0 > view[0] { pointer[0] - width - 20.0 } else { pointer[0] + 20.0 };
    let y = if pointer[1] + height + 20.0 > view[1] { pointer[1] - height - 20.0 } else { pointer[1] + 20.0 };
    let shadow = Shadow { x: 1.0, y: 2.0, blur: 10.0, spread: 0.0, color: Color::BLACK.alpha(0.2), inset: false };
    el().absolute(x.round(), y.round())
        .padding(8.0)
        .border(1.0, k.line)
        .border_layout()
        .radius(8.0)
        .fill(k.base)
        .box_shadow(shadow)
        .inert()
        .a11y_hidden()
        .child(content)
}

/// Formats a number with commas, as `Number.toLocaleString` does.
pub fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let rounded = (value * 1000.0).round() / 1000.0;
    let negative = rounded < 0.0;
    let abs = rounded.abs();
    let mut whole = abs.trunc() as u64;
    let mut frac = ((abs - abs.trunc()) * 1000.0).round() as u32;
    if frac >= 1000 {
        whole += 1;
        frac -= 1000;
    }
    let mut parts = Vec::new();
    let mut n = whole;
    loop {
        parts.push(n % 1000);
        n /= 1000;
        if n == 0 {
            break;
        }
    }
    let mut out = String::new();
    if negative && (whole != 0 || frac != 0) {
        out.push('-');
    }
    for (i, part) in parts.iter().enumerate().rev() {
        if i + 1 != parts.len() {
            out.push_str(&format!("{part:03}"));
        } else {
            out.push_str(&part.to_string());
        }
        if i != 0 {
            out.push(',');
        }
    }
    if frac != 0 {
        let mut digits = format!("{frac:03}");
        while digits.ends_with('0') {
            digits.pop();
        }
        out.push('.');
        out.push_str(&digits);
    }
    out
}
