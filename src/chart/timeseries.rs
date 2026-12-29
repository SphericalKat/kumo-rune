//! The time-series chart: line and stacked bar charts drawn with Rune shapes.

use std::f32::consts::PI;
use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, Drag, El, LineCap, LineJoin, LocalTime, PointerEvent, PointerHandler, Shadow,
    ShapeGradient, StateAccess, StrokeStyle, TextStyle, Transition, Tx, col, el, row,
};

use crate::base::{On, SHADOW_MD, on, ringed, say};
use crate::chart::color::{ChartPalette, TextColor};
use crate::chart::motion::{Channel, ENTER_SECONDS, Glow, Glows, Part, lift};
use crate::chart::scene::{Mapping, Mark, SceneView, Stage, Strand, StrandView, continued};
use crate::type_::{XS, weight};
use crate::ui::ChartHover;
use crate::{Theme, Ui};

/// The share of its slot that a bar fills.
const BAR_SHARE: f32 = 0.69;

fn label_style(bold: bool) -> TextStyle {
    crate::chart::arial(12.0, if bold { 700.0 } else { 400.0 }, 12.0)
}

fn label_text(words: impl Into<String>, bold: bool, color: Color) -> El {
    crate::chart::arial_text(words, label_style(bold), color)
}

/// Visual style of each series.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartKind {
    #[default]
    Line,
    Bar,
}

/// Line style of a vertical reference marker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerLineStyle {
    Solid,
    #[default]
    Dashed,
    Dotted,
}

/// One series of `[timestamp_ms, value]` points.
///
/// A series is data only; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::{ChartPalette, Semantic, Theme, TimeseriesData};
/// let k = Theme::light();
/// let series = TimeseriesData::new(
///     "Requests",
///     ChartPalette::semantic(Semantic::Neutral, &k),
///     [[1_700_000_000_000.0, 120.0], [1_700_000_060_000.0, 140.0]],
/// );
/// # let _ = series;
/// ```
#[derive(Clone, Debug)]
pub struct TimeseriesData {
    /// The series name shown in the tooltip.
    pub name: String,
    /// The `[timestamp_ms, value]` points in order.
    pub data: Vec<[f64; 2]>,
    /// The colour of the series line, bars and dots.
    pub color: Color,
}

impl TimeseriesData {
    /// Creates a series from `[timestamp_ms, value]` points.
    pub fn new(name: impl Into<String>, color: Color, data: impl IntoIterator<Item = [f64; 2]>) -> TimeseriesData {
        TimeseriesData { name: name.into(), data: data.into_iter().collect(), color }
    }
}

/// A vertical reference marker on the time axis.
///
/// A marker is data only; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::{MarkerLineStyle, TimeseriesMarker};
/// let marker = TimeseriesMarker::new(1_700_000_000_000.0)
///     .label("Deploy")
///     .description("New version released")
///     .line_style(MarkerLineStyle::Dotted);
/// # let _ = marker;
/// ```
#[derive(Clone, Debug)]
pub struct TimeseriesMarker {
    /// The time on the x axis in milliseconds.
    pub timestamp: f64,
    /// The label on the marker line and in its tooltip. The tooltip says "Reference marker" when it is unset.
    pub label: Option<String>,
    /// A second line of text in the marker's tooltip.
    pub description: Option<String>,
    /// The marker line and label colour. By default it uses the chart's axis text colour.
    pub color: Option<Color>,
    /// The dash pattern of the marker line. Dashed by default.
    pub line_style: MarkerLineStyle,
}

impl TimeseriesMarker {
    /// Creates a dashed marker at `timestamp` in milliseconds, with no label.
    pub fn new(timestamp: f64) -> TimeseriesMarker {
        TimeseriesMarker { timestamp, label: None, description: None, color: None, line_style: MarkerLineStyle::Dashed }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn line_style(mut self, style: MarkerLineStyle) -> Self {
        self.line_style = style;
        self
    }
}

/// A horizontal threshold line on the value axis.
///
/// A threshold is data only; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::{ChartPalette, Semantic, Theme, TimeseriesThreshold};
/// let k = Theme::light();
/// let limit = TimeseriesThreshold::new(100.0, ChartPalette::semantic(Semantic::Warning, &k)).label("Limit");
/// # let _ = limit;
/// ```
#[derive(Clone, Debug)]
pub struct TimeseriesThreshold {
    /// The value on the y axis where the line draws.
    pub value: f64,
    /// The text drawn at the right end of the threshold line. Without it the line has no text.
    pub label: Option<String>,
    /// The line and label colour.
    pub color: Color,
}

impl TimeseriesThreshold {
    /// Creates a threshold line at `value` with `color` and no label.
    pub fn new(value: f64, color: Color) -> TimeseriesThreshold {
        TimeseriesThreshold { value, label: None, color }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Which series rows a tooltip shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipMode {
    #[default]
    All,
    Single,
}

/// Which axes the tooltip follows the cursor on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FollowCursor {
    #[default]
    Both,
    X,
}

/// A time-series line or stacked bar chart.
///
/// The app keeps `Ui` between frames; it holds the chart's hover, drag and time-range state.
///
/// ```
/// # use kumo_rune::{
/// #     ChartPalette, MarkerLineStyle, Semantic, Theme, TimeseriesChart, TimeseriesData, TimeseriesMarker,
/// #     TimeseriesThreshold, Ui,
/// # };
/// struct App { ui: Ui, range: (f64, f64) }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui), range: (0.0, 0.0) };
/// let k = Theme::light();
/// let now = 1_700_000_000_000.0;
/// let requests = TimeseriesData::new(
///     "Requests",
///     ChartPalette::semantic(Semantic::Neutral, &k),
///     [[now - 60_000.0, 120.0], [now, 140.0]],
/// );
/// let errors = TimeseriesData::new(
///     "Errors",
///     ChartPalette::semantic(Semantic::Attention, &k),
///     [[now - 60_000.0, 3.0], [now, 5.0]],
/// );
/// let chart = TimeseriesChart::new(&app.ui, "requests", [requests, errors])
///     .markers([TimeseriesMarker::new(now - 30_000.0).label("Deploy").line_style(MarkerLineStyle::Dotted)])
///     .thresholds([TimeseriesThreshold::new(100.0, ChartPalette::semantic(Semantic::Warning, &k)).label("Limit")])
///     .on_time_range_change(|s: &mut App, from, to| s.range = (from, to));
/// # let _ = chart.build(&k);
/// ```
pub struct TimeseriesChart<'a> {
    ui: &'a Ui,
    key: String,
    kind: ChartKind,
    data: Vec<TimeseriesData>,
    markers: Vec<TimeseriesMarker>,
    thresholds: Vec<TimeseriesThreshold>,
    x_name: Option<String>,
    y_name: Option<String>,
    x_tick_count: usize,
    y_tick_count: Option<usize>,
    x_hide_overlap: bool,
    x_tick_format: Option<Rc<dyn Fn(f64) -> String>>,
    y_tick_format: Option<Rc<dyn Fn(f64) -> String>>,
    tooltip_value_format: Option<Rc<dyn Fn(f64) -> String>>,
    tooltip_timestamp_format: Option<Rc<dyn Fn(f64) -> String>>,
    tooltip_footer: Option<String>,
    tooltip_mode: TooltipMode,
    tooltip_max_items: usize,
    tooltip_follow: FollowCursor,
    tooltip_boundary: Option<[f32; 4]>,
    viewport: Option<[f32; 2]>,
    incomplete_before: Option<f64>,
    incomplete_after: Option<f64>,
    height: f32,
    gradient: bool,
    loading: bool,
    reduced_motion: bool,
    y_min_interval: Option<f64>,
    aria_description: Option<String>,
    highlighted: Option<String>,
    hidden: Vec<bool>,
    /// For each entry of `data` that newer data dropped, whether it is an unfinished end.
    dropped: Vec<Option<bool>>,
    on_time_range_change: Option<On<(f64, f64)>>,
}

impl<'a> TimeseriesChart<'a> {
    /// `key` must be unique in the window. `ui` keeps the chart's hover and drag state.
    pub fn new(
        ui: &'a Ui,
        key: impl Into<String>,
        data: impl IntoIterator<Item = TimeseriesData>,
    ) -> TimeseriesChart<'a> {
        TimeseriesChart {
            ui,
            key: key.into(),
            kind: ChartKind::Line,
            data: data.into_iter().collect(),
            markers: Vec::new(),
            thresholds: Vec::new(),
            x_name: None,
            y_name: None,
            x_tick_count: 5,
            y_tick_count: None,
            x_hide_overlap: true,
            x_tick_format: None,
            y_tick_format: None,
            tooltip_value_format: None,
            tooltip_timestamp_format: None,
            tooltip_footer: None,
            tooltip_mode: TooltipMode::All,
            tooltip_max_items: 10,
            tooltip_follow: FollowCursor::Both,
            tooltip_boundary: None,
            viewport: None,
            incomplete_before: None,
            incomplete_after: None,
            height: 350.0,
            gradient: false,
            loading: false,
            reduced_motion: false,
            y_min_interval: None,
            aria_description: None,
            highlighted: None,
            hidden: Vec::new(),
            dropped: Vec::new(),
            on_time_range_change: None,
        }
    }

    /// Draws every series as lines or as stacked bars. Lines by default.
    pub fn kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }

    /// Replaces the vertical reference markers on the time axis.
    pub fn markers(mut self, markers: impl IntoIterator<Item = TimeseriesMarker>) -> Self {
        self.markers = markers.into_iter().collect();
        self
    }

    /// Replaces the horizontal threshold lines on the value axis.
    pub fn thresholds(mut self, thresholds: impl IntoIterator<Item = TimeseriesThreshold>) -> Self {
        self.thresholds = thresholds.into_iter().collect();
        self
    }

    /// A name centred under the time axis. It reserves space at the bottom.
    pub fn x_name(mut self, name: impl Into<String>) -> Self {
        self.x_name = Some(name.into());
        self
    }

    /// A name rotated along the left of the value axis. It reserves space on the left.
    pub fn y_name(mut self, name: impl Into<String>) -> Self {
        self.y_name = Some(name.into());
        self
    }

    /// How many time ticks to aim for. 5 by default; 0 counts as 1.
    pub fn x_tick_count(mut self, count: usize) -> Self {
        self.x_tick_count = count.max(1);
        self
    }

    /// How many value ticks to aim for. 5 by default; 0 counts as 1.
    pub fn y_tick_count(mut self, count: usize) -> Self {
        self.y_tick_count = Some(count.max(1));
        self
    }

    /// Hides x tick labels that would overlap a neighbour. On by default.
    pub fn x_hide_overlap(mut self, hide: bool) -> Self {
        self.x_hide_overlap = hide;
        self
    }

    /// Formats each x tick from its timestamp in milliseconds. The chart picks a time format by default.
    pub fn x_tick_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.x_tick_format = Some(Rc::new(f));
        self
    }

    /// Formats each y tick from its value.
    pub fn y_tick_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.y_tick_format = Some(Rc::new(f));
        self
    }

    /// Formats each series value in the tooltip. Whole numbers show as integers by default; others round to
    /// three decimals.
    pub fn tooltip_value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.tooltip_value_format = Some(Rc::new(f));
        self
    }

    /// Formats the tooltip timestamp, given in milliseconds. The default shows a month, day and time such as
    /// "Jan 1, 12:00:00".
    pub fn tooltip_timestamp_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.tooltip_timestamp_format = Some(Rc::new(f));
        self
    }

    /// A muted line at the bottom of the tooltip.
    pub fn tooltip_footer(mut self, footer: impl Into<String>) -> Self {
        self.tooltip_footer = Some(footer.into());
        self
    }

    /// All lists every series at the hovered time. Single lists only the series nearest the pointer's height.
    pub fn tooltip_mode(mut self, mode: TooltipMode) -> Self {
        self.tooltip_mode = mode;
        self
    }

    /// The most series rows a tooltip lists. 10 by default; extra rows show as a "+N more" line.
    pub fn tooltip_max_items(mut self, max: usize) -> Self {
        self.tooltip_max_items = max;
        self
    }

    /// Both lets the tooltip follow the pointer's height too. X pins it to the top and follows it sideways.
    pub fn tooltip_follow_cursor(mut self, follow: FollowCursor) -> Self {
        self.tooltip_follow = follow;
        self
    }

    /// The tooltip stays inside this rectangle, in the chart's own points.
    pub fn tooltip_boundary(mut self, boundary: [f32; 4]) -> Self {
        self.tooltip_boundary = Some(boundary);
        self
    }

    /// The window's size, for keeping the tooltip inside it.
    pub fn viewport(mut self, viewport: [f32; 2]) -> Self {
        self.viewport = Some(viewport);
        self
    }

    /// Draws the part of each line at or before this timestamp dashed, as an unfinished end. Bar charts ignore it.
    pub fn incomplete_before(mut self, at: f64) -> Self {
        self.incomplete_before = Some(at);
        self
    }

    /// Draws the part of each line at or after this timestamp dashed, as an unfinished end. Bar charts ignore it.
    pub fn incomplete_after(mut self, at: f64) -> Self {
        self.incomplete_after = Some(at);
        self
    }

    /// The chart's height in points. 350 by default.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Fills the area under each line with a vertical fading gradient. Off by default.
    pub fn gradient(mut self, on: bool) -> Self {
        self.gradient = on;
        self
    }

    /// Draws a skeleton in place of the chart while data loads. Off by default.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Stops the loading shimmer when the user prefers reduced motion.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced_motion = on;
        self
    }

    /// The smallest gap between y ticks, in value units. By default the chart picks the gap.
    pub fn y_min_interval(mut self, interval: f64) -> Self {
        self.y_min_interval = Some(interval);
        self
    }

    /// The accessible name of the chart. "Chart" by default.
    pub fn aria_description(mut self, description: impl Into<String>) -> Self {
        self.aria_description = Some(description.into());
        self
    }

    /// Blurs every series except this one.
    pub fn highlight(mut self, name: Option<&str>) -> Self {
        self.highlighted = name.map(str::to_owned);
        self
    }

    /// Hides the series whose flag is `true`, as a legend selection does.
    ///
    /// A switch between light and dark shows all series again, until you pass other flags.
    /// Reset your own flags at the same time, so your legend matches the chart.
    pub fn hidden(mut self, hidden: impl IntoIterator<Item = bool>) -> Self {
        self.hidden = hidden.into_iter().collect();
        self
    }

    /// Runs with the selected timestamps in milliseconds after someone drags across the plot.
    /// Setting it turns on drag selection and a crosshair cursor.
    pub fn on_time_range_change<S: 'static>(mut self, f: impl Fn(&mut S, f64, f64) + 'static) -> Self {
        self.on_time_range_change = Some(on(move |s: &mut S, (from, to): (f64, f64)| f(s, from, to)));
        self
    }

    fn visible(&self) -> Vec<bool> {
        self.data.iter().enumerate().map(|(i, _)| !self.hidden.get(i).copied().unwrap_or(false)).collect()
    }

    /// The series as Kumo hands them to ECharts: the unfinished ends of a line are dashed lines of their own.
    fn strands(&self) -> Vec<Strand> {
        let mut out: Vec<Strand> = Vec::new();
        for (series, s) in self.data.iter().enumerate() {
            let first = out.iter().filter(|other| other.key.0 == s.name).count();
            if let Some(unfinished) = self.dropped.get(series).copied().flatten() {
                let key = (s.name.clone(), first);
                out.push(Strand::new(key, series, s.color, unfinished, s.data.clone().into()));
                continue;
            }
            let line = self.kind == ChartKind::Line;
            let part = |at: Option<f64>, keep: fn(f64, f64) -> bool| -> Vec<[f64; 2]> {
                let Some(at) = at.filter(|_| line) else { return Vec::new() };
                s.data.iter().copied().filter(|p| keep(p[0], at)).collect()
            };
            let before = part(self.incomplete_before, |t, at| t <= at);
            let after = part(self.incomplete_after, |t, at| t >= at);
            let complete = complete_points(&s.data, &before, &after);
            let ends = [before, after].into_iter().filter(|part| !part.is_empty());
            for (i, data) in std::iter::once(complete).chain(ends).enumerate() {
                out.push(Strand::new((s.name.clone(), first + i), series, s.color, i > 0, data.into()));
            }
        }
        out
    }

    /// Brings back the series that new data dropped. ECharts merges new data into the old and goes on drawing them.
    fn keep_dropped(&mut self, mem: &crate::ui::ChartMemory) -> Rc<[Strand]> {
        let fresh = self.strands();
        let old = mem.held.take();
        let origins = continued(old.iter().map(|strand| &strand.key), &fresh);
        if (0..old.len()).any(|j| !origins.contains(&Some(j))) {
            let (own, hidden) = (std::mem::take(&mut self.data), std::mem::take(&mut self.hidden));
            let mut placed = vec![false; own.len()];
            let mut place = |chart: &mut Self, series: usize| {
                if !std::mem::replace(&mut placed[series], true) {
                    chart.data.push(own[series].clone());
                    chart.hidden.push(hidden.get(series).copied().unwrap_or(false));
                    chart.dropped.push(None);
                }
            };
            for (j, strand) in old.into_iter().enumerate() {
                if let Some(i) = origins.iter().position(|origin| *origin == Some(j)) {
                    place(self, fresh[i].series);
                    continue;
                }
                self.hidden.push(mem.scene.showed(&strand.key.0) == Some(false));
                self.dropped.push(Some(strand.unfinished));
                self.data.push(TimeseriesData { name: strand.key.0, data: strand.data.to_vec(), color: strand.color });
            }
            for series in 0..own.len() {
                place(self, series);
            }
            let next = self.strands();
            mem.held.replace(next.clone());
            Rc::from(next)
        } else {
            mem.held.replace(fresh.clone());
            Rc::from(fresh)
        }
    }

    pub fn build(mut self, k: &Theme) -> El {
        let key = self.key.clone();
        let lens = Rc::clone(&self.ui.lens);
        let ui = self.ui;
        let now = ui.now;
        let height = self.height;
        let loaded = ui.charts.get(&key);
        let width = loaded.map_or(0.0, |m| m.width);
        let origin = loaded.map_or([0.0, 0.0], |m| m.origin);
        if self.loading {
            return self.build_loading(k, &key, &lens, now);
        }

        let strands = if let Some(mem) = loaded {
            let pointed = mem.hover.get();
            let switched = mem.scheme(crate::ui::ThemeStamp::of(k), now);
            // Kumo draws this tooltip itself, so it stays as it was until the pointer moves.
            if switched && pointed.is_some() {
                mem.stale.set(pointed);
            }
            self.hidden = mem.hidden.pass(self.hidden, switched);
            self.highlighted = mem.highlighted.pass(self.highlighted, switched);
            if mem.loading.get() {
                mem.held.take();
            }
            self.keep_dropped(mem)
        } else {
            Rc::from(self.strands())
        };
        let hover = loaded.and_then(|m| m.hover.get());
        let brush = loaded.and_then(|m| m.brush.get());
        let undotted = loaded.and_then(|m| m.undotted);

        let visible = self.visible();
        let axis_text = ChartPalette::text(TextColor::Primary, k);
        let axis_line = k.chart.axis_line;
        let grid_line = k.chart.grid_line;
        let marker_label_bg = k.chart.marker_label_bg;
        let viewport = self.viewport.unwrap_or([width.max(1.0), height.max(1.0)]);

        let layout =
            Layout::new(&self, &visible, width, height, axis_text, axis_line, grid_line, marker_label_bg, k.dark);
        let highlight = self.highlighted.as_ref().and_then(|name| self.data.iter().position(|s| s.name == *name));
        let on_axis = hover.is_some_and(|h| matches!(h.target, crate::ui::ChartTarget::Axis));
        let marker = hover.and_then(|h| match h.target {
            crate::ui::ChartTarget::Marker(index) => Some(index),
            _ => None,
        });
        let mut looks: Vec<SeriesLook> = Vec::new();
        let mut scene =
            SceneView { marks: layout.marks().into_iter().map(|mark| mark.1).collect(), ..SceneView::default() };
        if let Some(mem) = loaded {
            if mem.loading.replace(false) {
                mem.duration.set(ENTER_SECONDS);
                mem.restart(now);
            }
            // Series hide and return one at a time, in order, so a line starts from the scale before the last step.
            let mut stages = Vec::new();
            let mut shown: Vec<bool> =
                self.data.iter().zip(&visible).map(|(s, &now)| mem.scene.showed(&s.name).unwrap_or(now)).collect();
            for i in 0..visible.len() {
                if shown[i] != visible[i] {
                    shown[i] = visible[i];
                    let step = Layout::new(
                        &self,
                        &shown,
                        width,
                        height,
                        axis_text,
                        axis_line,
                        grid_line,
                        marker_label_bg,
                        k.dark,
                    );
                    stages.push(step.stage(shown.clone()));
                }
            }
            stages.push(layout.stage(visible.clone()));
            scene = mem.scene.set(&strands, &stages, [width, height], mem.started.get(), now);
            let dimmed = |series: usize| match highlight {
                Some(highlight) => hover.is_none() && highlight != series,
                None => self.highlighted.is_some(),
            };
            let mut glows = mem.glows.borrow_mut();
            // New data can put another time under a resting pointer.
            if let Some(h) = hover.filter(|_| on_axis) {
                let at = glows.at();
                glows.go(at, Some(layout.nearest_timestamp(&self.data, &visible, h.x)), &strands);
            }
            looks.extend(strands.iter().enumerate().map(|(i, strand)| {
                let line = self.kind == ChartKind::Line;
                let [mut glow, mut area, dot] = glows.look(i);
                if hover.is_none() && highlight == Some(strand.series) {
                    (glow, area) = (Glow::Lifted, Glow::Lifted);
                } else if dimmed(strand.series) {
                    (glow, area) = (Glow::Faded, Glow::Faded);
                }
                let lifted = glow == Glow::Lifted;
                let bars: &[[f64; 2]] = if line { &[] } else { &strand.data };
                SeriesLook {
                    opacity: mem.motion.state(Channel::Opacity, i, if glow == Glow::Faded { 0.1 } else { 1.0 }, now),
                    dot,
                    lifted,
                    lift: mem.motion.state(Channel::Lift, i, if line && lifted { 1.0 } else { 0.0 }, now),
                    area_lifted: area == Glow::Lifted,
                    area_lift: mem.motion.state(
                        Channel::AreaLift,
                        i,
                        if area == Glow::Lifted { 1.0 } else { 0.0 },
                        now,
                    ),
                    top_bar: bars.iter().position(|point| lifted && glows.time() == Some(point[0])),
                    bar_lifts: bars
                        .iter()
                        .enumerate()
                        .map(|(bar, point)| {
                            let to = if lifted && glows.time() == Some(point[0]) { 1.0 } else { 0.0 };
                            mem.motion.state(Channel::Lift, (i + 1) << 24 | bar, to, now)
                        })
                        .collect(),
                }
            }));
        }
        let words = layout.texts(&scene.marks);
        let layout = Rc::new(layout);
        let brush_active = self.on_time_range_change.is_some();
        let follow = self.tooltip_follow;
        let boundary = self.tooltip_boundary;
        let axis_hover = hover.filter(|h| matches!(h.target, crate::ui::ChartTarget::Axis));

        let stale = loaded.and_then(|m| m.stale.get());
        let tip = if let Some(mem) = loaded
            && let Some(h) = hover.or(stale)
        {
            Some(build_tooltip(&self, &layout, h, mem, k, origin, viewport, follow, boundary))
        } else {
            None
        };
        let shared_data: Rc<[TimeseriesData]> = Rc::from(std::mem::take(&mut self.data));
        let shared_vis: Rc<[bool]> = Rc::from(visible);

        let l = Rc::clone(&layout);
        let data = Rc::clone(&shared_data);
        let thresholds = std::mem::take(&mut self.thresholds);
        let vis = Rc::clone(&shared_vis);
        let drawn = Rc::clone(&strands);
        let lshape = Rc::clone(&layout);
        let dot_halo = k.chart.pie_halo;
        let shape = move |_: [f32; 2], _: f32| -> rune::Shape {
            let mut s = rune::Shape::new();
            draw_chart(
                &mut s,
                &lshape,
                &data,
                &vis,
                &thresholds,
                &DrawOpts {
                    kind: l.kind,
                    gradient: l.gradient,
                    axis_text: l.axis_text,
                    axis_line: l.axis_line,
                    dark: l.dark,
                    dot_halo,
                    scene: &scene,
                    strands: &drawn,
                    looks: &looks,
                    hover: axis_hover,
                    marker,
                    undotted,
                    brush: brush.filter(|_| brush_active),
                },
            );
            s
        };

        let mut root = el()
            .key(key.clone())
            .w_full()
            .h(height)
            .role("img")
            .label(self.aria_description.clone().unwrap_or_else(|| "Chart".to_owned()));
        if let Some(mem) = loaded {
            root = root.child(mem.canvas().pixel_snap(false).shape_with(shape).children(words));
        }

        if let Some(tip) = tip {
            root = root.child(tip);
        }

        // Layout and entry animation.
        let lens_layout = Rc::clone(&lens);
        let key_layout = key.clone();
        let lens_unmount = Rc::clone(&lens);
        let key_unmount = key.clone();
        root = root
            .on_layout_handler(rune::LayoutHandler::from_erased(
                move |mut s: StateAccess<'_>, rect: [f32; 4], tx: &mut Tx| {
                    let ui = lens_layout(s.reborrow());
                    let clock = tx.clock();
                    ui.now = clock;
                    let c = ui.charts.entry(key_layout.clone()).or_default();
                    let changed = c.place(rect) | c.enter(clock, ENTER_SECONDS);
                    if !changed {
                        tx.live_only();
                    }
                },
            ))
            .on_unmount_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                if let Some(c) = lens_unmount(s.reborrow()).charts.get_mut(&key_unmount) {
                    c.unmount();
                }
                tx.live_only();
            }));

        // Pointer hover and emphasis.
        let lh = Rc::clone(&layout);
        let lens_hover = Rc::clone(&lens);
        let key_hover = key.clone();
        let data_hover = Rc::clone(&shared_data);
        let vis_hover = Rc::clone(&shared_vis);
        let markers_hover = std::mem::take(&mut self.markers);
        let strands_hover = Rc::clone(&strands);
        root = root.on_pointer_move_local_handler(PointerHandler::from_erased(
            move |mut s: StateAccess<'_>, ev: PointerEvent, tx: &mut Tx| {
                let ui = lens_hover(s.reborrow());
                let c = ui.charts.entry(key_hover.clone()).or_default();
                let mut changed = false;
                if c.stale.get().is_some() {
                    c.undotted = None;
                    changed = true;
                }
                let m = nearest_marker(&lh, &markers_hover, ev.x, ev.y);
                let g = lh.grid;
                let inside = g.contains(ev.x, ev.y);
                if m.is_none() && !inside {
                    changed |= c.glows.get_mut().go(None, None, &strands_hover);
                    changed |= c.point_at(None);
                    if !changed {
                        tx.live_only();
                    }
                    return;
                }
                let target = match m {
                    Some((i, _)) => crate::ui::ChartTarget::Marker(i),
                    None => crate::ui::ChartTarget::Axis,
                };
                let time = lh.nearest_timestamp(&data_hover, &vis_hover, ev.x);
                if c.undotted.is_some_and(|at| at != time) {
                    c.undotted = None;
                }
                c.point_at(Some(ChartHover { target, x: ev.x, y: ev.y }));
                if let Some(b) = c.brush.get() {
                    c.brush.set(Some([b[0], ev.x]));
                }
                let glows = c.glows.get_mut();
                if m.is_some() {
                    glows.go(None, None, &strands_hover);
                } else {
                    let dots = c.undotted.is_none();
                    let drawn = c.scene.at(&strands_hover, tx.clock());
                    let next = part_at(&lh, &strands_hover, &drawn, glows, dots, [ev.x, ev.y]);
                    glows.go(next, Some(time), &strands_hover);
                }
            },
        ));
        let lens_leave = Rc::clone(&lens);
        let key_leave = key.clone();
        root = root.on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
            if !on {
                let ui = lens_leave(s.reborrow());
                if let Some(c) = ui.charts.get_mut(&key_leave) {
                    let changed = c.glows.get_mut().leave() | c.point_at(None);
                    if !changed {
                        tx.live_only();
                    }
                    return;
                }
            }
            tx.live_only();
        }));

        // ECharts shows a hand over its bars, and the arrow over its lines.
        if self.kind == ChartKind::Bar && hover.is_some() && loaded.is_some_and(|c| c.glows.borrow().at().is_some()) {
            root = root.cursor(Cursor::Pointer);
        }

        // Brush selection.
        if brush_active {
            let lens_drag = Rc::clone(&lens);
            let key_drag = key.clone();
            let lc2 = Rc::clone(&layout);
            let data_drag = Rc::clone(&shared_data);
            let strands_drag = Rc::clone(&strands);
            let vis_drag = Rc::clone(&shared_vis);
            let range2 = self.on_time_range_change.clone();
            root = root.cursor(Cursor::Crosshair).on_drag_handler(rune::DragHandler::from_erased(
                move |mut s: StateAccess<'_>, drag: &mut Drag, tx: &mut Tx| {
                    let mut done: Option<(f64, f64)> = None;
                    {
                        let ui = lens_drag(s.reborrow());
                        let c = ui.charts.entry(key_drag.clone()).or_default();
                        let hover = lc2.grid.contains(drag.x, drag.y).then_some(ChartHover {
                            target: crate::ui::ChartTarget::Axis,
                            x: drag.x,
                            y: drag.y,
                        });
                        match drag.phase {
                            rune::Phase::Down => {
                                c.brush.set(Some([drag.x, drag.x]));
                                c.point_at(hover);
                            }
                            rune::Phase::Move => {
                                if let Some(b) = c.brush.get() {
                                    c.brush.set(Some([b[0], drag.x]));
                                }
                                c.point_at(hover);
                            }
                            rune::Phase::Up => {
                                if let Some([a, b]) = c.brush.take() {
                                    done = Some(lc2.times_at(a.min(b), a.max(b)));
                                    c.undotted = Some(lc2.nearest_timestamp(&data_drag, &vis_drag, drag.x));
                                }
                                c.point_at(hover);
                            }
                        }
                        let time = hover.map(|h| lc2.nearest_timestamp(&data_drag, &vis_drag, h.x));
                        c.glows.get_mut().go(None, time, &strands_drag);
                    }
                    if let (Some((from, to)), Some(range)) = (done, &range2) {
                        range((from, to)).call(s, tx);
                    }
                },
            ));
        }

        root
    }

    fn build_loading(self, k: &Theme, key: &str, lens: &rune_headless::Lens<Ui>, now: f64) -> El {
        let color = ChartPalette::semantic(crate::chart::color::Semantic::Skeleton, k);
        let dark = k.dark;
        let bar = self.kind == ChartKind::Bar;
        let height = self.height;
        let still = self.reduced_motion;
        let started = self.ui.charts.get(key).and_then(|m| {
            m.load(now, still);
            m.started.get()
        });
        let phase = (!still).then(|| started.map_or(0.0, |s| ((((now - s) % 1.8) + 1.8) % 1.8) as f32 / 1.8));
        let shape =
            move |[w, h]: [f32; 2], _scale: f32| -> rune::Shape { loading_shape(w, h, bar, color, dark, phase) };
        let lens_layout = Rc::clone(lens);
        let key_layout = key.to_owned();
        let lens_unmount = Rc::clone(lens);
        let key_unmount = key.to_owned();
        el().key(key.to_owned())
            .w_full()
            .h(height)
            .pixel_snap(false)
            .role("status")
            .label("Loading chart")
            .shape_with(shape)
            .on_layout_handler(rune::LayoutHandler::from_erased(
                move |mut s: StateAccess<'_>, rect: [f32; 4], tx: &mut Tx| {
                    let ui = lens_layout(s.reborrow());
                    let clock = tx.clock();
                    ui.now = clock;
                    let c = ui.charts.entry(key_layout.clone()).or_default();
                    let changed = c.place(rect) | c.load(clock, still);
                    if !changed {
                        tx.live_only();
                    }
                },
            ))
            .on_unmount_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                if let Some(c) = lens_unmount(s.reborrow()).charts.get_mut(&key_unmount) {
                    c.unmount();
                }
                tx.live_only();
            }))
    }
}

/// The part of a series under the pointer, where the chart draws it at this moment. `dots` says whether the dots of the
/// time under the pointer show.
fn part_at(
    l: &Layout,
    strands: &[Strand],
    drawn: &[StrandView],
    glows: &Glows,
    dots: bool,
    [x, y]: [f32; 2],
) -> Option<(usize, Part)> {
    // The last bar lies over the others.
    let on_bar = |&[left, base, w, h]: &[f32; 4]| {
        x >= left && x <= left + w && y >= base.min(base + h) && y <= base.max(base + h)
    };
    if let Some(hit) =
        drawn.iter().rev().find_map(|view| Some((view.index, Part::Bar(view.bars.iter().rposition(on_bar)?))))
    {
        return Some(hit);
    }
    let mut order: Vec<&StrandView> = drawn.iter().filter(|view| !view.points.is_empty()).collect();
    order.sort_by_key(|view| glows.look(view.index)[0] == Glow::Lifted);
    let dot = glows.time().filter(|_| dots);
    let on_dot = |i: usize| {
        let Some(point) = dot.and_then(|time| strands[i].at(time)) else { return false };
        let [cx, cy] = [l.map_x(point[0]), l.map_y(point[1])];
        (x - cx).hypot(y - cy) <= dot_radius(glows.look(i)[2]) + if l.dark { 0.0 } else { 1.0 }
    };
    if let Some(view) = order.iter().rev().find(|view| on_dot(view.index)) {
        return Some((view.index, Part::Dot(dot.unwrap_or_default().to_bits())));
    }
    let on_line = |view: &StrandView| view.points.windows(2).any(|p| on_segment([x, y], p[0], p[1], 5.0));
    let in_area = |view: &StrandView| {
        l.gradient
            && !view.unfinished
            && view.points.windows(2).any(|p| {
                let (a, b) = (p[0], p[1]);
                a[0] <= x && x < b[0] && y >= a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
            })
    };
    let mut shapes: Vec<(u8, &StrandView, Part)> = Vec::new();
    for view in drawn.iter().filter(|view| !view.points.is_empty()) {
        let [line, area, _] = glows.look(view.index);
        shapes.push((layer(false, line == Glow::Lifted), view, Part::Line));
        shapes.push((layer(true, area == Glow::Lifted), view, Part::Area));
    }
    shapes.sort_by_key(|shape| shape.0);
    let hit = |view: &StrandView, part: Part| if part == Part::Area { in_area(view) } else { on_line(view) };
    shapes.iter().rev().find(|&&(_, view, part)| hit(view, part)).map(|&(_, view, part)| (view.index, part))
}

/// The CSS blur of the glow around a marker label. Kumo asks for 8, and the canvas of a browser blurs less than CSS.
const LABEL_GLOW: f32 = 5.12;

/// The layer of a line or an area. A lifted area lies over a line that is not lifted.
fn layer(area: bool, lifted: bool) -> u8 {
    u8::from(!area) + u8::from(lifted)
}

/// How large the dot of a series is under the pointer.
fn dot_radius(glow: Glow) -> f32 {
    if glow == Glow::Lifted { 3.3 } else { 3.0 }
}

/// Whether ECharts counts a point as on a line. Past its ends, a line reaches `width` further.
fn on_segment([x, y]: [f32; 2], a: [f32; 2], b: [f32; 2], width: f32) -> bool {
    let within = |v: f32, p: f32, q: f32| v >= p.min(q) - width && v <= p.max(q) + width;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    within(x, a[0], b[0])
        && within(y, a[1], b[1])
        && (dx * (y - a[1]) - dy * (x - a[0])).abs() <= width / 2.0 * dx.hypot(dy)
}

// ─── Layout ───────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Default)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn right(self) -> f32 {
        self.x + self.w
    }
    fn bottom(self) -> f32 {
        self.y + self.h
    }
    fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.right() && y >= self.y && y <= self.bottom()
    }
}

#[derive(Clone, Debug)]
struct XTick {
    value: f64,
    level: usize,
    not_nice: bool,
    x: f32,
    label: String,
    bold: bool,
    show: bool,
}

#[derive(Clone, Debug)]
struct YTick {
    value: f64,
    y: f32,
    label: String,
}

#[derive(Clone, Debug)]
struct MarkerCluster {
    timestamp: f64,
    label: Option<String>,
    color: Option<Color>,
    line_style: MarkerLineStyle,
    markers: Vec<TimeseriesMarker>,
}

struct Layout {
    kind: ChartKind,
    gradient: bool,
    dark: bool,
    axis_text: Color,
    axis_line: Color,
    grid_line: Color,
    marker_label_bg: Color,
    h: f32,
    grid: Rect,
    x_extent: [f64; 2],
    y_min: f64,
    y_max: f64,
    /// The width of one bar's slot. A line chart has none.
    band: Option<f32>,
    /// The bars of every series as x, base, width and signed height.
    bars: Vec<Vec<[f32; 4]>>,
    x_ticks: Vec<XTick>,
    y_ticks: Vec<YTick>,
    x_name: Option<String>,
    y_name: Option<String>,
    marker_clusters: Vec<MarkerCluster>,
    thresholds: Vec<TimeseriesThreshold>,
    marker_label_y: Vec<f32>,
    threshold_y: Vec<f32>,
    sorted: Vec<bool>,
}

impl Layout {
    #[allow(clippy::too_many_arguments)]
    fn new(
        chart: &TimeseriesChart,
        visible: &[bool],
        w: f32,
        h: f32,
        axis_text: Color,
        axis_line: Color,
        grid_line: Color,
        marker_label_bg: Color,
        dark: bool,
    ) -> Layout {
        let kind = chart.kind;
        // Visible data extents.
        let mut xmin = f64::INFINITY;
        let mut xmax = f64::NEG_INFINITY;
        let mut sorted = vec![true; chart.data.len()];
        for (i, s) in chart.data.iter().enumerate() {
            if !visible.get(i).copied().unwrap_or(true) {
                continue;
            }
            let mut prev_x = f64::NEG_INFINITY;
            for p in &s.data {
                if !matches!(p[0].partial_cmp(&prev_x), Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)) {
                    sorted[i] = false;
                }
                prev_x = p[0];
                xmin = xmin.min(p[0]);
                xmax = xmax.max(p[0]);
            }
        }
        if !xmin.is_finite() || !xmax.is_finite() {
            xmin = 0.0;
            xmax = 1.0;
        }
        if xmin == xmax {
            xmin -= 86_400_000.0;
            xmax += 86_400_000.0;
        }

        // Y data extent: stacked totals for bars, raw values for lines.
        let (mut dmin, mut dmax) = (f64::INFINITY, f64::NEG_INFINITY);
        let stacks = if kind == ChartKind::Bar { stack(&chart.data, visible) } else { Vec::new() };
        if kind == ChartKind::Bar {
            for [_, top] in stacks.iter().flatten() {
                dmin = dmin.min(*top);
                dmax = dmax.max(*top);
            }
        } else {
            for (i, s) in chart.data.iter().enumerate() {
                if !visible.get(i).copied().unwrap_or(true) {
                    continue;
                }
                for p in &s.data {
                    dmin = dmin.min(p[1]);
                    dmax = dmax.max(p[1]);
                }
            }
        }
        if !dmin.is_finite() {
            dmin = 0.0;
            dmax = 1.0;
        }

        let has_thresholds = !chart.thresholds.is_empty();
        let (mut y_min, mut y_max) = if has_thresholds {
            let tmin = chart.thresholds.iter().map(|t| t.value).fold(f64::INFINITY, f64::min);
            let tmax = chart.thresholds.iter().map(|t| t.value).fold(f64::NEG_INFINITY, f64::max);
            (dmin.min(tmin), dmax.max(tmax))
        } else {
            let mut lo = dmin;
            let mut hi = dmax;
            if lo > 0.0 && hi > 0.0 {
                lo = 0.0;
            }
            if lo < 0.0 && hi < 0.0 {
                hi = 0.0;
            }
            if lo == hi {
                if lo != 0.0 {
                    let half = lo.abs() / 2.0;
                    lo -= half;
                    hi += half;
                } else {
                    hi = 1.0;
                }
            }
            (lo, hi)
        };
        if y_min > y_max {
            std::mem::swap(&mut y_min, &mut y_max);
        }

        let (y_values, y_min, y_max) =
            value_ticks(y_min, y_max, chart.y_tick_count, chart.y_min_interval, has_thresholds);
        let y_labels: Vec<String> = y_values
            .iter()
            .map(|v| match &chart.y_tick_format {
                Some(f) => f(*v),
                None => format_y_tick(*v),
            })
            .collect();
        let max_y_w = y_labels.iter().map(|s| sans_width(s)).fold(0.0f32, f32::max);

        let grid_x =
            if chart.y_name.is_some() { (40.0 + 20.0f32).max(max_y_w + 45.9) } else { 24.0f32.max(max_y_w + 18.0) };
        let grid_bottom = if chart.x_name.is_some() { h - 47.0 } else { h - 24.0 };
        let raw_w = (w - 24.0 - grid_x).max(0.0);

        let slots = if kind == ChartKind::Bar { bar_slots(&chart.data, visible) } else { 0.0 };

        let x_ticks_raw = time_ticks(xmin, xmax, chart.x_tick_count);
        let mut labels: Vec<(String, bool, bool, f64)> = x_ticks_raw
            .iter()
            .map(|t| {
                let (label, bold) = match &chart.x_tick_format {
                    Some(f) => (f(t.value), false),
                    None => (format_time_tick(t.value, t.unit), t.level >= 1),
                };
                (label, bold, t.not_nice, t.value)
            })
            .collect();
        // ECharts' outer bounds shrink the grid so x labels stay inside the canvas.
        let raw_band = (slots > 0.0).then(|| raw_w / slots);
        let raw_grid = Rect { x: grid_x, y: 24.0, w: raw_w, h: (grid_bottom - 24.0).max(0.0) };
        let (mut over_l, mut over_r) = (0.0f32, 0.0f32);
        for (label, _bold, _, v) in labels.iter().filter(|label| !label.2) {
            let cx = map_x(&raw_grid, raw_band, [xmin, xmax], *v);
            let half = sans_width(label) / 2.0;
            // A label moves with the grid by its share of the width, so the grid gives way by more than the overflow.
            let share = ((cx - raw_grid.x) / raw_w.max(f32::EPSILON)).clamp(1e-4, 1.0);
            over_l = over_l.max((3.0 - (cx - half)) / (1.0 - share).max(1e-4));
            over_r = over_r.max((cx + half + 3.0 - w) / share);
        }
        over_l = over_l.clamp(0.0, raw_w * 0.25);
        over_r = over_r.clamp(0.0, raw_w * 0.25);
        let grid = Rect {
            x: grid_x + over_l,
            y: 24.0,
            w: (raw_w - over_l - over_r).max(0.0),
            h: (grid_bottom - 24.0).max(0.0),
        };
        let band = (slots > 0.0).then(|| grid.w / slots);

        let bars = chart
            .data
            .iter()
            .zip(&stacks)
            .map(|(series, stack)| {
                let w = band.unwrap_or(0.0) * BAR_SHARE;
                let bar = |(p, ends): (&[f64; 2], &[f64; 2])| {
                    let [base, top] = ends.map(|v| map_y(&grid, y_min, y_max, v));
                    [map_x(&grid, band, [xmin, xmax], p[0]) - w / 2.0, base, w, top - base]
                };
                series.data.iter().zip(stack).map(bar).collect()
            })
            .collect();

        let mut x_ticks: Vec<XTick> = x_ticks_raw
            .into_iter()
            .zip(labels.drain(..))
            .map(|(t, (label, bold, not_nice, _))| {
                let x = map_x(&grid, band, [xmin, xmax], t.value);
                XTick { value: t.value, level: t.level, not_nice, x, label, bold, show: !t.not_nice }
            })
            .collect();
        // Hide overlapping x labels.
        if chart.x_hide_overlap {
            hide_overlapping(&mut x_ticks);
        }
        // Ticks not shown (boundary notNice) are removed from drawing and labels.
        x_ticks.retain(|t| !t.not_nice);

        let y_ticks: Vec<YTick> = y_values
            .iter()
            .zip(y_labels)
            .map(|(v, label)| YTick { value: *v, y: map_y(&grid, y_min, y_max, *v), label })
            .collect();

        // Marker clusters.
        let markers = &chart.markers;
        let marker_clusters = if markers.is_empty() {
            Vec::new()
        } else {
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;
            let mut count = 0usize;
            for (i, s) in chart.data.iter().enumerate() {
                if !visible.get(i).copied().unwrap_or(true) {
                    continue;
                }
                for p in &s.data {
                    min = min.min(p[0]);
                    max = max.max(p[0]);
                    count += 1;
                }
            }
            for m in markers {
                min = min.min(m.timestamp);
                max = max.max(m.timestamp);
                count += 1;
            }
            let interval = if count < 2 { 0.0 } else { (max - min) / chart.x_tick_count as f64 };
            cluster_markers(markers, interval)
        };
        let marker_label_y = marker_clusters.iter().map(|c| map_x(&grid, band, [xmin, xmax], c.timestamp)).collect();
        let threshold_y = chart.thresholds.iter().map(|t| map_y(&grid, y_min, y_max, t.value)).collect();

        Layout {
            kind,
            gradient: chart.gradient,
            dark,
            axis_text,
            axis_line,
            grid_line,
            marker_label_bg,
            h,
            grid,
            x_extent: [xmin, xmax],
            y_min,
            y_max,
            band,
            bars,
            x_ticks,
            y_ticks,
            x_name: chart.x_name.clone(),
            y_name: chart.y_name.clone(),
            marker_clusters,
            thresholds: chart.thresholds.clone(),
            marker_label_y,
            threshold_y,
            sorted,
        }
    }

    /// The place of every tick on the value axis, then on the time axis.
    fn marks(&self) -> Vec<Mark> {
        let g = self.grid;
        let across = self.y_ticks.iter().map(|t| ((false, t.value.to_bits()), [t.y, snap(t.y), g.x, g.right()]));
        let down = self.x_ticks.iter().map(|t| ((true, t.value.to_bits()), [t.x, snap(t.x), g.bottom(), g.bottom()]));
        across.chain(down).collect()
    }

    /// Where the series go when the chart has this layout.
    fn stage(&self, visible: Vec<bool>) -> Stage {
        let (g, band) = (self.grid, self.band.unwrap_or(0.0));
        let x1 = (g.w - band).max(0.0) as f64 / (self.x_extent[1] - self.x_extent[0]).max(f64::EPSILON);
        let y1 = -(g.h as f64) / (self.y_max - self.y_min).max(f64::EPSILON);
        let x = [(g.x + band / 2.0) as f64 - self.x_extent[0] * x1, x1];
        let mapping = Mapping { x, y: [g.bottom() as f64 - self.y_min * y1, y1] };
        // An area ends at zero, or at the end of the axis that is closest to zero.
        let base = self.map_y(0f64.clamp(self.y_min, self.y_max));
        let marks = self.marks();
        Stage { mapping, base, visible, marks, bars: (self.kind == ChartKind::Bar).then(|| self.bars.clone()) }
    }

    fn map_x(&self, ts: f64) -> f32 {
        map_x(&self.grid, self.band, self.x_extent, ts)
    }

    fn map_y(&self, v: f64) -> f32 {
        map_y(&self.grid, self.y_min, self.y_max, v)
    }

    fn nearest_timestamp(&self, data: &[TimeseriesData], visible: &[bool], px: f32) -> f64 {
        let mut best: Option<(f32, f64)> = None;
        for (i, s) in data.iter().enumerate() {
            if !visible.get(i).copied().unwrap_or(true) {
                continue;
            }
            if self.sorted.get(i).copied().unwrap_or(false) {
                let idx = s.data.partition_point(|p| self.map_x(p[0]) < px);
                if idx > 0 {
                    let ts = s.data[idx - 1][0];
                    let dx = (self.map_x(ts) - px).abs();
                    if best.is_none_or(|(bd, _)| dx < bd) {
                        best = Some((dx, ts));
                    }
                }
                if let Some(p) = s.data.get(idx) {
                    let dx = (self.map_x(p[0]) - px).abs();
                    if best.is_none_or(|(bd, _)| dx < bd) {
                        best = Some((dx, p[0]));
                    }
                }
            } else {
                for p in &s.data {
                    let dx = (self.map_x(p[0]) - px).abs();
                    if best.is_none_or(|(bd, _)| dx < bd) {
                        best = Some((dx, p[0]));
                    }
                }
            }
        }
        best.map(|(_, ts)| ts).unwrap_or(self.x_extent[0])
    }

    fn times_at(&self, x0: f32, x1: f32) -> (f64, f64) {
        let (span, gx, gw, band) = (self.x_extent[1] - self.x_extent[0], self.grid.x, self.grid.w, self.band);
        let inv = |x: f32| -> f64 {
            let f = if let Some(b) = band {
                ((x - gx - b / 2.0) / (gw - b).max(f32::EPSILON)) as f64
            } else {
                ((x - gx) / gw.max(f32::EPSILON)) as f64
            };
            self.x_extent[0] + f.clamp(0.0, 1.0) * span
        };
        (inv(x0), inv(x1))
    }

    fn marker_label_rect(&self, idx: usize) -> Option<[f32; 4]> {
        let c = self.marker_clusters.get(idx)?;
        let label = c.label.as_ref()?;
        let x = self.marker_label_y.get(idx).copied()?;
        let w = sans_width(label);
        Some([x - 21.0, self.grid.y + 5.0, 16.0, w + 8.0])
    }

    /// The words around the plot. `marks` are the ticks' places at this moment.
    fn texts(&self, marks: &[[f32; 4]]) -> Vec<El> {
        let mut out = Vec::new();
        if self.grid.w <= 0.0 {
            return out;
        }
        let (across, down) = marks.split_at(self.y_ticks.len().min(marks.len()));
        for (t, &[y, _, left, _]) in self.y_ticks.iter().zip(across) {
            let style = label_style(false);
            let w = crate::chart::measure_text(&t.label, style);
            let text = crate::chart::arial_text(t.label.clone(), style, self.axis_text);
            out.push(right_aligned(text, left - 15.0, y, w + 24.0));
        }
        for (t, &[x, _, bottom, _]) in self.x_ticks.iter().zip(down) {
            if !t.show {
                continue;
            }
            let style = label_style(t.bold);
            let w = crate::chart::measure_text(&t.label, style);
            let text = crate::chart::arial_text(t.label.clone(), style, self.axis_text);
            out.push(centered(text, x, bottom + 14.0, w + 24.0));
        }
        if let Some(name) = &self.x_name {
            let style = label_style(false);
            let w = crate::chart::measure_text(name, style);
            let text = crate::chart::arial_text(name.clone(), style, self.axis_text);
            out.push(centered(text, self.grid.x + self.grid.w / 2.0, self.h - 11.0, w + 24.0));
        }
        if let Some(name) = &self.y_name {
            let text = label_text(name.clone(), false, self.axis_text).rotate(-PI / 2.0);
            out.push(rotated_center(text, 14.0, self.grid.y + self.grid.h / 2.0));
        }
        for (t, y) in self.thresholds.iter().zip(&self.threshold_y) {
            if let Some(label) = &t.label {
                let style = label_style(false);
                let w = crate::chart::measure_text(label, style);
                let text = crate::chart::arial_text(label.clone(), style, t.color);
                out.push(right_aligned(text, self.grid.right() - 5.0, *y - 11.0, w + 24.0));
            }
        }
        for (idx, c) in self.marker_clusters.iter().enumerate() {
            let Some(label) = &c.label else { continue };
            if label.is_empty() {
                continue;
            }
            let x = self.marker_label_y[idx];
            let color = c.color.unwrap_or(self.axis_text);
            let bg = self.marker_label_bg;
            let style = label_style(false);
            let w = crate::chart::measure_text(label, style);
            let text = crate::chart::arial_text(label.clone(), style, color);
            let card = col()
                .rotate(-PI / 2.0)
                .px(4.0)
                .py(2.0)
                .radius(6.0)
                .fill(bg)
                .shadow_outside()
                .box_shadow(Shadow { x: 0.0, y: 0.0, blur: LABEL_GLOW, spread: 0.0, color: bg, inset: false })
                .child(text);
            let cx = x - 13.0;
            let cy = self.grid.y + 9.0 + w / 2.0;
            out.push(
                col()
                    .absolute(cx - 100.0, cy - 100.0)
                    .size(200.0, 200.0)
                    .justify_center()
                    .items_center()
                    .inert()
                    .a11y_hidden()
                    .child(card),
            );
        }
        out
    }
}

/// The place of a one-point line on whole points, as ECharts rounds it.
fn snap(v: f32) -> f32 {
    let d = (v * 2.0).round();
    if ((d as i64) + 1) % 2 == 0 { d / 2.0 } else { (d + 1.0) / 2.0 }
}

fn centered(text: El, cx: f32, center_y: f32, width: f32) -> El {
    row().absolute(cx - width / 2.0, center_y - 6.0).w(width).justify_center().inert().a11y_hidden().child(text)
}

fn right_aligned(text: El, right: f32, center_y: f32, width: f32) -> El {
    row().absolute(right - width, center_y - 6.0).w(width).justify_end().inert().a11y_hidden().child(text)
}

fn rotated_center(text: El, cx: f32, cy: f32) -> El {
    col()
        .absolute(cx - 100.0, cy - 100.0)
        .size(200.0, 200.0)
        .justify_center()
        .items_center()
        .inert()
        .a11y_hidden()
        .child(text)
}

fn map_x(grid: &Rect, band: Option<f32>, extent: [f64; 2], ts: f64) -> f32 {
    let span = (extent[1] - extent[0]).max(f64::EPSILON);
    let f = ((ts - extent[0]) / span).clamp(0.0, 1.0) as f32;
    if let Some(b) = band { grid.x + b / 2.0 + f * (grid.w - b).max(0.0) } else { grid.x + f * grid.w }
}

fn map_y(grid: &Rect, min: f64, max: f64, v: f64) -> f32 {
    let span = (max - min).max(f64::EPSILON);
    grid.y + grid.h * (1.0 - ((v - min) / span) as f32)
}

/// The start and end value of every bar. As in ECharts, bars above zero and bars below zero stack on their own.
fn stack(data: &[TimeseriesData], visible: &[bool]) -> Vec<Vec<[f64; 2]>> {
    let mut ends: Vec<[f64; 2]> = Vec::new();
    data.iter()
        .enumerate()
        .map(|(i, series)| {
            if !visible.get(i).copied().unwrap_or(true) {
                return Vec::new();
            }
            ends.resize(ends.len().max(series.data.len()), [0.0; 2]);
            let bar = |(p, ends): (&[f64; 2], &mut [f64; 2])| {
                let end = &mut ends[usize::from(p[1] < 0.0)];
                let base = *end;
                *end += p[1];
                [base, *end]
            };
            series.data.iter().zip(&mut ends).map(bar).collect()
        })
        .collect()
}

/// How many bars fit side by side when the closest two just touch.
fn bar_slots(data: &[TimeseriesData], visible: &[bool]) -> f32 {
    let shown = data.iter().enumerate().filter(|(i, _)| visible.get(*i).copied().unwrap_or(true));
    let mut times: Vec<f64> = shown.flat_map(|(_, s)| s.data.iter().map(|p| p[0])).collect();
    times.sort_by(f64::total_cmp);
    times.dedup();
    let gap = times.windows(2).map(|t| t[1] - t[0]).fold(f64::INFINITY, f64::min);
    match (times.first(), times.last()) {
        (Some(first), Some(last)) if gap.is_finite() => ((last - first) / gap + 1.0) as f32,
        (Some(_), _) => 1.0,
        _ => 0.0,
    }
}

// ─── Drawing ──────────────────────────────────────────────────────────────────

struct DrawOpts<'a> {
    kind: ChartKind,
    gradient: bool,
    axis_text: Color,
    axis_line: Color,
    dark: bool,
    dot_halo: Color,
    scene: &'a SceneView,
    strands: &'a [Strand],
    looks: &'a [SeriesLook],
    hover: Option<ChartHover>,
    /// The marker cluster under the pointer.
    marker: Option<usize>,
    undotted: Option<f64>,
    brush: Option<[f32; 2]>,
}

/// How one strand looks at this moment.
struct SeriesLook {
    opacity: f32,
    /// Whether it lies over the others.
    lifted: bool,
    dot: Glow,
    lift: f32,
    area_lifted: bool,
    area_lift: f32,
    bar_lifts: Vec<f32>,
    /// The bar that the pointer lifts.
    top_bar: Option<usize>,
}

fn draw_chart(
    s: &mut rune::Shape,
    l: &Layout,
    data: &[TimeseriesData],
    visible: &[bool],
    thresholds: &[TimeseriesThreshold],
    o: &DrawOpts,
) {
    let grid = l.grid;
    if grid.w <= 0.0 || grid.h <= 0.0 {
        return;
    }
    let dash_style = |cap: LineCap, join: LineJoin, dash: Option<[f32; 2]>| {
        let mut st = StrokeStyle::new().with_cap(cap).with_join(join);
        if let Some(d) = dash {
            st = st.with_dash_array(d);
        }
        st
    };

    // Split lines.
    let (across, down) = o.scene.marks.split_at(l.y_ticks.len().min(o.scene.marks.len()));
    for &[_, y, left, right] in across {
        let st = dash_style(LineCap::Butt, LineJoin::Round, Some([4.0, 2.0]));
        s.ops.push(rune::shape::Op::StrokeStyled(Box::new(rune::shape::StyledStrokeOp {
            points: vec![[left, y], [right, y]],
            closed: false,
            width: 1.0,
            style: st,
            color: l.grid_line,
        })));
    }

    let clip_right = |strand: &StrandView| grid.x - 1.0 + (grid.w + 2.0).ceil() * strand.reveal;
    // Axis ticks.
    for &[_, y, left, _] in across {
        s.ops.push(rune::shape::Op::Segment {
            a: [left, y],
            b: [left - 5.0, y],
            width: 1.0,
            cap: LineCap::Butt,
            color: o.axis_line,
        });
    }
    for (t, &[_, x, bottom, _]) in l.x_ticks.iter().zip(down) {
        if !t.show {
            continue;
        }
        s.ops.push(rune::shape::Op::Segment {
            a: [x, bottom],
            b: [x, bottom + 5.0],
            width: 1.0,
            cap: LineCap::Butt,
            color: o.axis_line,
        });
    }

    // Areas, and lines or bars.
    let mut shapes: Vec<(u8, &StrandView, bool)> = Vec::new();
    for strand in &o.scene.strands {
        let Some(look) = o.looks.get(strand.index) else { continue };
        shapes.push((layer(false, o.kind == ChartKind::Line && look.lifted), strand, false));
        if o.kind == ChartKind::Line && o.gradient && !strand.unfinished {
            shapes.push((layer(true, look.area_lifted), strand, true));
        }
    }
    shapes.sort_by_key(|shape| shape.0);
    let mut top_bars = Vec::new();
    for (_, strand, area) in shapes {
        let (Some(series), Some(look)) = (data.get(strand.series), o.looks.get(strand.index)) else { continue };
        if area {
            draw_area(s, strand, lift(series.color, look.area_lift), look.opacity, clip_right(strand));
            continue;
        }
        for (i, bar) in strand.bars.iter().enumerate() {
            let lifted = look.bar_lifts.get(i).copied().unwrap_or(0.0);
            let color = lift(series.color, lifted).alpha(look.opacity);
            if look.top_bar == Some(i) {
                top_bars.push((*bar, color));
            } else {
                draw_bar(s, *bar, color);
            }
        }
        let color = lift(series.color, look.lift).alpha(look.opacity);
        draw_line(s, strand, color, clip_right(strand));
    }
    // Only the bars that the pointer lifts lie over the others, not their whole series.
    for (bar, color) in top_bars {
        draw_bar(s, bar, color);
    }
    for (bar, color) in &o.scene.leaving {
        draw_bar(s, *bar, *color);
    }

    // Threshold lines.
    for (t, y) in thresholds.iter().zip(&l.threshold_y) {
        let st = dash_style(LineCap::Butt, LineJoin::Round, Some([4.0, 2.0]));
        s.ops.push(rune::shape::Op::StrokeStyled(Box::new(rune::shape::StyledStrokeOp {
            points: vec![[grid.x, on_pixels(*y, 1.0)], [grid.right(), on_pixels(*y, 1.0)]],
            closed: false,
            width: 1.0,
            style: st,
            color: t.color,
        })));
    }

    // Marker lines.
    for (idx, c) in l.marker_clusters.iter().enumerate() {
        let x = l.marker_label_y[idx];
        let hovered = o.marker == Some(idx);
        let color = lift(c.color.unwrap_or(o.axis_text), if hovered { 1.0 } else { 0.0 });
        let width = if hovered { 2.0 } else { 1.0 };
        let dash = match c.line_style {
            MarkerLineStyle::Solid => None,
            MarkerLineStyle::Dashed => Some([4.0 * width, 2.0 * width]),
            MarkerLineStyle::Dotted => Some([width, width]),
        };
        let st = dash_style(LineCap::Butt, LineJoin::Round, dash);
        let x = on_pixels(x, width);
        s.ops.push(rune::shape::Op::StrokeStyled(Box::new(rune::shape::StyledStrokeOp {
            points: vec![[x, grid.bottom()], [x, grid.y]],
            closed: false,
            width,
            style: st,
            color,
        })));
    }

    // Axis pointer and hover dots.
    if let Some(h) = o.hover {
        if o.kind == ChartKind::Bar {
            if let Some(band) = l.band {
                let x = l.map_x(l.nearest_timestamp(data, visible, h.x)) - band / 2.0;
                s.ops.push(rune::shape::Op::Rect {
                    rect: [x, grid.y, band, grid.h],
                    radius: 0.0,
                    color: Color::srgb(0x818288).alpha(0.2),
                });
            }
        } else {
            let ts = l.nearest_timestamp(data, visible, h.x);
            let x = l.map_x(ts);
            for (strand, look) in o.strands.iter().zip(o.looks) {
                if !visible.get(strand.series).copied().unwrap_or(true) || o.undotted == Some(ts) {
                    continue;
                }
                if let Some(point) = strand.at(ts) {
                    let alpha = if look.dot == Glow::Faded { 0.1 } else { 1.0 };
                    circle(
                        s,
                        l.map_x(point[0]),
                        l.map_y(point[1]),
                        dot_radius(look.dot),
                        strand.color.alpha(alpha),
                        o.dark,
                        o.dot_halo,
                    );
                }
            }
            // ECharts draws this line above the dots.
            s.ops.push(rune::shape::Op::Rect {
                rect: [x - 0.5, grid.y, 1.0, grid.h],
                radius: 0.0,
                color: Color::srgb(0x818288).alpha(0.2),
            });
        }
    }

    // Brush selection rectangle.
    if let Some([a, b]) = o.brush {
        let (x0, x1) = (a.min(b).clamp(grid.x, grid.right()), a.max(b).clamp(grid.x, grid.right()));
        if x1 > x0 {
            s.ops.push(rune::shape::Op::Rect {
                rect: [x0, grid.y, x1 - x0, grid.h],
                radius: 0.0,
                color: Color::srgb(0x788CB4).alpha(0.3),
            });
            s.ops.push(rune::shape::Op::Stroke {
                points: vec![[x0, grid.y], [x1, grid.y], [x1, grid.bottom()], [x0, grid.bottom()]],
                closed: true,
                width: 1.0,
                cap: LineCap::Butt,
                color: Color::srgb(0x788CB4).alpha(0.8),
            });
        }
    }
}

fn complete_points(data: &[[f64; 2]], before: &[[f64; 2]], after: &[[f64; 2]]) -> Vec<[f64; 2]> {
    if before.is_empty() && after.is_empty() {
        return data.to_vec();
    }
    let start = before.len().saturating_sub(1).min(data.len());
    let end = data.len().saturating_sub(after.len()) + 1;
    let end = end.min(data.len());
    if end <= start { Vec::new() } else { data[start..end].to_vec() }
}

fn clip_line_x(pts: &[[f32; 2]], right: f32) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(pts.len());
    for (i, p) in pts.iter().enumerate() {
        if p[0] <= right {
            out.push(*p);
        } else {
            if i > 0 {
                let q = pts[i - 1];
                if q[0] < right && (p[0] - q[0]).abs() > 1e-6 {
                    let t = (right - q[0]) / (p[0] - q[0]);
                    out.push([right, q[1] + (p[1] - q[1]) * t]);
                }
            }
            break;
        }
    }
    out
}

fn clip_poly_x(poly: &[[f32; 2]], right: f32) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let ain = a[0] <= right;
        let bin = b[0] <= right;
        if ain {
            out.push(a);
        }
        if ain != bin && (b[0] - a[0]).abs() > 1e-6 {
            let t = (right - a[0]) / (b[0] - a[0]);
            out.push([right, a[1] + (b[1] - a[1]) * t]);
        }
    }
    out
}

/// The place of a level or upright line whose edges lie on whole points: ECharts' `subPixelOptimize`.
fn on_pixels(place: f32, width: f32) -> f32 {
    let halves = (place * 2.0 + 0.5).floor();
    if (halves + width.round()) % 2.0 == 0.0 { halves / 2.0 } else { (halves + 1.0) / 2.0 }
}

fn draw_area(s: &mut rune::Shape, strand: &StrandView, color: Color, dim: f32, clip_right: f32) {
    let (pts, bottom) = (&strand.points, strand.base);
    if pts.len() < 2 {
        return;
    }
    let mut poly: Vec<[f32; 2]> = pts.to_vec();
    poly.push([pts[pts.len() - 1][0], bottom]);
    poly.push([pts[0][0], bottom]);
    let clipped = clip_poly_x(&poly, clip_right);
    if clipped.len() < 3 {
        return;
    }
    let top = clipped.iter().fold(f32::INFINITY, |top, p| top.min(p[1]));
    let bottom = clipped.iter().fold(top, |low, p| low.max(p[1]));
    // Rune fills a gradient in bands, too few for the eye on a dark page. One stop per colour level gives
    // the bands of a browser. Rune drops the stops after the 64th.
    let strong = 0.4 * 0.7 * dim;
    let levels = (strong * 255.0).ceil().clamp(1.0, 63.0);
    let stops: Vec<(f32, Color)> =
        (0..=levels as u32).map(|i| i as f32 / levels).map(|t| (t, color.alpha(strong * (1.0 - t)))).collect();
    let grad = ShapeGradient::linear([0.0, top], [0.0, bottom], stops);
    let idx = s.push_gradient(grad);
    s.ops.push(rune::shape::Op::FillGradient { points: clipped, gradient: idx });
}

fn draw_line(s: &mut rune::Shape, strand: &StrandView, color: Color, clip_right: f32) {
    let pts = clip_line_x(&strand.points, clip_right);
    if pts.len() < 2 {
        return;
    }
    let mut st = StrokeStyle::new().with_cap(LineCap::Butt).with_join(LineJoin::Bevel);
    if strand.unfinished {
        // ECharts' dashes are four times as long as the line is wide.
        st = st.with_dash_array([8.0, 4.0]);
    }
    s.ops.push(rune::shape::Op::StrokeStyled(Box::new(rune::shape::StyledStrokeOp {
        points: pts,
        closed: false,
        width: 2.0,
        style: st,
        color,
    })));
}

fn draw_bar(s: &mut rune::Shape, [x, base, w, h]: [f32; 4], color: Color) {
    if h != 0.0 {
        s.ops.push(rune::shape::Op::Rect { rect: [x, base.min(base + h), w, h.abs()], radius: 0.0, color });
    }
}

fn circle(s: &mut rune::Shape, cx: f32, cy: f32, r: f32, color: Color, dark: bool, halo: Color) {
    let n = 24;
    let pts: Vec<[f32; 2]> = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            [cx + a.cos() * r, cy + a.sin() * r]
        })
        .collect();
    if dark {
        s.ops.push(rune::shape::Op::Fill { points: pts, color, anti_alias: true });
    } else {
        s.ops.push(rune::shape::Op::Fill { points: pts.clone(), color: halo.alpha(color.a), anti_alias: true });
        s.ops.push(rune::shape::Op::Stroke { points: pts, closed: true, width: 2.0, cap: LineCap::Butt, color });
    }
}

// ─── Hover and tooltips ───────────────────────────────────────────────────────

fn nearest_marker(l: &Layout, markers: &[TimeseriesMarker], px: f32, py: f32) -> Option<(usize, f64)> {
    if markers.is_empty() {
        return None;
    }
    for (idx, c) in l.marker_clusters.iter().enumerate() {
        let x = l.marker_label_y[idx];
        // The line sits on a half point, and ECharts reaches 2.5 points around it.
        if (px - x.floor() - 0.5).abs() <= 2.5 && py >= l.grid.y - 2.5 && py <= l.grid.bottom() + 2.5 {
            return Some((idx, c.timestamp));
        }
        if let Some(rect) = l.marker_label_rect(idx)
            && px >= rect[0]
            && px <= rect[0] + rect[2]
            && py >= rect[1]
            && py <= rect[1] + rect[3]
        {
            return Some((idx, c.timestamp));
        }
    }
    None
}

fn find_nearest(data: &[[f64; 2]], ts: f64) -> Option<(f64, f64)> {
    if data.is_empty() {
        return None;
    }
    let mut lo = 0usize;
    let mut hi = data.len() - 1;
    while lo < hi {
        let mid = (lo + hi) >> 1;
        if data[mid][0] < ts {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo > 0 && (data[lo - 1][0] - ts).abs() < (data[lo][0] - ts).abs() {
        lo -= 1;
    }
    Some((data[lo][0], data[lo][1]))
}

#[derive(Clone)]
struct TooltipRow {
    name: String,
    value: f64,
    color: Color,
}

/// What the tooltip says: a time, the series rows it shows, how many more there are, and its markers.
#[derive(Clone, Default)]
pub(crate) struct TooltipRows {
    time: f64,
    rows: Vec<TooltipRow>,
    hidden: usize,
    /// The reference markers it lists, and the colour of those without one.
    marker: Option<(MarkerCluster, Color)>,
}

fn tooltip_rows(data: &[TimeseriesData], visible: &[bool], ts: f64) -> Vec<TooltipRow> {
    let mut seen = Vec::new();
    let mut rows = Vec::new();
    for (i, s) in data.iter().enumerate() {
        if !visible.get(i).copied().unwrap_or(true) {
            continue;
        }
        if seen.contains(&s.name) {
            continue;
        }
        seen.push(s.name.clone());
        if let Some((_, v)) = find_nearest(&s.data, ts) {
            rows.push(TooltipRow { name: s.name.clone(), value: v, color: s.color });
        }
    }
    rows.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap_or(std::cmp::Ordering::Equal));
    rows
}

fn limit_rows(rows: Vec<TooltipRow>, max: usize) -> (Vec<TooltipRow>, usize) {
    let hidden = rows.len().saturating_sub(max);
    let mut rows = rows;
    rows.truncate(max);
    (rows, hidden)
}

#[allow(clippy::too_many_arguments)]
fn build_tooltip(
    chart: &TimeseriesChart,
    l: &Layout,
    h: ChartHover,
    mem: &crate::ui::ChartMemory,
    k: &Theme,
    origin: [f32; 2],
    viewport: [f32; 2],
    follow: FollowCursor,
    boundary: Option<[f32; 4]>,
) -> El {
    let visible = chart.visible();
    // Kumo lists the series of the newest data only.
    let own: Vec<bool> =
        visible.iter().enumerate().map(|(i, on)| *on && chart.dropped.get(i).copied().flatten().is_none()).collect();
    let latest = |rows: &dyn Fn() -> TooltipRows| {
        if mem.stale.get().is_none() {
            mem.rows.replace(rows());
        }
        mem.rows.borrow().clone()
    };
    let format_ts = |ts: f64| -> String {
        match &chart.tooltip_timestamp_format {
            Some(f) => f(ts),
            None => default_timestamp(ts),
        }
    };
    let format_val = |v: f64| -> String {
        match &chart.tooltip_value_format {
            Some(f) => f(v),
            None => default_value(v),
        }
    };
    let mut content = col().w_full();
    // Rune fades a colour when an element is reused, so each kind of content is its own element.
    let mut identity = String::from("axis");
    let mut est_w: f32 = 0.0;
    let mut est_h: f32 = 16.0; // padding top+bottom
    let marker_idx = match h.target {
        crate::ui::ChartTarget::Marker(i) => Some(i),
        _ => None,
    };
    if let Some(idx) = marker_idx {
        identity = format!("marker-{idx}");
        let TooltipRows { rows, hidden, marker, .. } = latest(&|| {
            let Some(c) = l.marker_clusters.get(idx) else { return TooltipRows::default() };
            let all = tooltip_rows(&chart.data, &own, c.timestamp);
            let (rows, hidden) = limit_rows(all, chart.tooltip_max_items);
            let marker = Some((c.clone(), c.color.unwrap_or(l.axis_text)));
            TooltipRows { time: c.timestamp, rows, hidden, marker }
        });
        if let Some((c, state_color)) = marker {
            if c.markers.len() == 1 {
                let ts_text = format_ts(c.markers[0].timestamp);
                est_w = est_w.max(inter_width(&ts_text, 600));
                content = content.child(say(ts_text, weight(XS, 600.0), k.text_default).mb(4.0));
                est_h += 20.0;
            }
            let mut list = col().w_full().gap(4.0);
            let multi = c.markers.len() > 1;
            for m in &c.markers {
                let color = m.color.unwrap_or(state_color);
                let dot = el().size(12.0, 12.0).radius(6.0).fill(color);
                let label = m.label.clone().unwrap_or_else(|| "Reference marker".to_owned());
                let mut line = row().items_center().gap(8.0).child(dot).child(say(
                    label.clone(),
                    weight(XS, 500.0),
                    k.text_default,
                ));
                let mut row_w = 12.0 + 8.0 + inter_width(&label, 500);
                if multi {
                    let ts_text = format_ts(m.timestamp);
                    row_w += 8.0 + inter_width(&ts_text, 400);
                    line = line.child(say(ts_text, XS, k.text_subtle));
                }
                est_w = est_w.max(row_w);
                let mut item = col().w_full().child(line);
                est_h += 16.0;
                if let Some(desc) = &m.description {
                    let desc_w = inter_width(desc, 400);
                    est_w = est_w.max(20.0 + desc_w);
                    item = item.child(say(desc.clone(), XS, k.text_default).mt(2.0).ml(20.0));
                    est_h += 18.0;
                }
                list = list.child(item);
            }
            content = content.child(list);
            if !rows.is_empty() {
                est_h += 17.0; // mt8 + border 1 + pt8
                let section = series_rows(&rows, hidden, &format_val, k, &mut est_w, &mut est_h);
                content = content.child(
                    col()
                        .w_full()
                        .mt(8.0)
                        .child(el().w_full().h(1.0).fill(k.line))
                        .child(col().w_full().pt(8.0).child(section.w_full())),
                );
            }
        }
    } else {
        let TooltipRows { time, rows, hidden, .. } = latest(&|| {
            let time = l.nearest_timestamp(&chart.data, &visible, h.x);
            let all = tooltip_rows(&chart.data, &own, time);
            let (rows, hidden) = if chart.tooltip_mode == TooltipMode::Single {
                let cursor_value =
                    l.y_min + (1.0 - ((h.y - l.grid.y) / l.grid.h.max(f32::EPSILON)) as f64) * (l.y_max - l.y_min);
                let away = |row: &TooltipRow| (row.value - cursor_value).abs();
                (all.into_iter().min_by(|a, b| away(a).total_cmp(&away(b))).into_iter().collect(), 0)
            } else {
                limit_rows(all, chart.tooltip_max_items)
            };
            TooltipRows { time, rows, hidden, marker: None }
        });
        if let ([row], TooltipMode::Single) = (rows.as_slice(), chart.tooltip_mode) {
            identity = format!("axis-{}", row.name);
        }
        let ts_text = format_ts(time);
        est_w = est_w.max(inter_width(&ts_text, 600));
        content = content.child(say(ts_text, weight(XS, 600.0), k.text_default).mb(4.0));
        est_h += 20.0;
        let section = series_rows(&rows, hidden, &format_val, k, &mut est_w, &mut est_h);
        content = content.child(section);
    }
    if let Some(footer) = &chart.tooltip_footer {
        est_w = est_w.max(inter_width(footer, 400));
        est_h += 20.0;
        content = content.child(say(footer.clone(), XS, k.text_subtle).mt(4.0));
    }
    let width = (est_w + 16.0).clamp(150.0, 320.0);
    let height = est_h;
    let (x, y) = tooltip_pos(h, width, height, origin, viewport, boundary, follow);
    let x = (origin[0] + x).floor() - origin[0];
    let y = (origin[1] + y).floor() - origin[1];
    let tip = col()
        .absolute(x, y)
        .w(width)
        .padding(8.0)
        .radius(8.0)
        .fill(k.base)
        .inert()
        .a11y_hidden()
        .transition(Transition::none())
        .instant_changes()
        .instant_entrances()
        .child(content.key(identity).transition(Transition::none()).w_full());
    ringed(tip, 1.0, k.line, SHADOW_MD)
}

fn series_rows(
    rows: &[TooltipRow],
    hidden: usize,
    format_val: &impl Fn(f64) -> String,
    k: &Theme,
    est_w: &mut f32,
    est_h: &mut f32,
) -> El {
    let mut out = col().w_full();
    for r in rows {
        let val = format_val(r.value);
        *est_w = est_w.max(12.0 + 8.0 + inter_width(&r.name, 500) + 16.0 + inter_width(&val, 600));
        *est_h += 20.0;
        let dot = el().size(12.0, 12.0).radius(6.0).fill(r.color);
        let name = say(r.name.clone(), weight(XS, 500.0), k.text_default);
        let left = row().items_center().gap(8.0).min_w(0.0).shrink().child(dot).child(name.shrink());
        let value = say(val, weight(XS, 600.0), k.text_default);
        out = out.child(row().w_full().justify_between().gap(16.0).py(2.0).child(left).child(value));
    }
    if hidden > 0 {
        *est_w = est_w.max(inter_width(&format!("+{hidden} more"), 400));
        *est_h += 20.0;
        out = out.child(say(format!("+{hidden} more"), XS, k.text_subtle).mt(4.0));
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn tooltip_pos(
    h: ChartHover,
    width: f32,
    height: f32,
    origin: [f32; 2],
    viewport: [f32; 2],
    boundary: Option<[f32; 4]>,
    follow: FollowCursor,
) -> (f32, f32) {
    let (bx, by, bw, bh) = match boundary {
        Some(b) => (b[0], b[1], b[2], b[3]),
        None => (-origin[0], -origin[1], viewport[0].max(1.0), viewport[1].max(1.0)),
    };
    let pad = 8.0;
    let (left_lim, top_lim, right_lim, bottom_lim) = (bx + pad, by + pad, bx + bw - pad, by + bh - pad);
    let anchor_y = match follow {
        FollowCursor::Both => h.y,
        FollowCursor::X => 0.0,
    };
    let mut x = h.x + 12.0;
    let mut y = anchor_y;
    if x + width > right_lim {
        // Flip to the left of the cursor.
        x = h.x - 12.0 - width;
    }
    if x < left_lim {
        x = left_lim;
    }
    if x + width > right_lim {
        x = (right_lim - width).max(left_lim);
    }
    if y + height > bottom_lim {
        y = bottom_lim - height;
    }
    if y < top_lim {
        y = top_lim;
    }
    (x, y)
}

// ─── Value axis ───────────────────────────────────────────────────────────────

fn nice_round(val: f64) -> f64 {
    if val <= 0.0 || !val.is_finite() {
        return 1.0;
    }
    let exp = val.log10().floor();
    let exp10 = 10f64.powf(exp);
    let f = val / exp10;
    let nf = if f < 1.5 {
        1.0
    } else if f < 2.5 {
        2.0
    } else if f < 4.0 {
        3.0
    } else if f < 7.0 {
        5.0
    } else {
        10.0
    };
    nf * exp10
}

fn precision_of(val: f64) -> i32 {
    let v = val.abs();
    if v > 1e-14 {
        let mut e = 1.0f64;
        for i in 0..15 {
            if (v * e).round() / e == v {
                return i;
            }
            e *= 10.0;
        }
    }
    let s = format!("{}", v);
    match s.split_once('.') {
        Some((_, d)) => d.trim_end_matches('0').len() as i32,
        None => 0,
    }
}

const POW10: [f64; 16] = [1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15];

fn round_to(x: f64, precision: i32) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let p = precision.clamp(0, 15) as usize;
    let factor = POW10[p];
    let scaled = x * factor;
    if !scaled.is_finite() {
        return x;
    }
    let rounded = scaled.round() / factor;
    if rounded == 0.0 { 0.0 } else { rounded }
}

fn value_ticks(
    min: f64,
    max: f64,
    split_number: Option<usize>,
    min_interval: Option<f64>,
    fixed: bool,
) -> (Vec<f64>, f64, f64) {
    let split = split_number.unwrap_or(5).max(1) as f64;
    let span = max - min;
    let mut interval = nice_round(span / split);
    if let Some(mi) = min_interval
        && interval < mi
    {
        interval = mi;
    }
    let precision = precision_of(interval) + 2;
    let nice_min = round_to((min / interval).ceil() * interval, precision);
    let nice_max = round_to((max / interval).floor() * interval, precision);
    let (ext_min, ext_max) = if fixed {
        (min, max)
    } else {
        (
            round_to((min / interval).floor() * interval, precision),
            round_to((max / interval).ceil() * interval, precision),
        )
    };
    let mut ticks = Vec::new();
    if ext_min < nice_min {
        ticks.push(ext_min);
    }
    let mut tick = nice_min;
    let mut guard = 0;
    loop {
        if tick > nice_max + interval * 1e-9 || !tick.is_finite() {
            break;
        }
        if ticks.last().is_none_or(|last: &f64| (tick - last).abs() > 1e-9) {
            ticks.push(tick);
        }
        let next = round_to(tick + interval, precision);
        if next == tick {
            break;
        }
        tick = next;
        guard += 1;
        if guard > 3000 {
            break;
        }
    }
    if let Some(last) = ticks.last().copied() {
        if ext_max > last + 1e-9 {
            ticks.push(ext_max);
        }
    } else {
        ticks.push(ext_min);
    }
    (ticks, ext_min, ext_max)
}

fn format_y_tick(v: f64) -> String {
    let p = precision_of(v).max(0) as usize;
    let s = format!("{:.*}", p, if v == 0.0 { 0.0 } else { v });
    add_commas(&s)
}

fn add_commas(s: &str) -> String {
    let (sign, rest) = match s.strip_prefix('-') {
        Some(r) => ("-", r),
        None => ("", s),
    };
    let (int, frac) = match rest.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (rest, None),
    };
    let mut out = String::new();
    let bytes = int.as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*b as char);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    format!("{sign}{out}")
}

fn default_value(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    let rounded = (v * 1000.0).round() / 1000.0;
    let s = format!("{:.3}", rounded);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    add_commas(s)
}

// ─── Time axis ────────────────────────────────────────────────────────────────

const ONE_SECOND: f64 = 1000.0;
const ONE_MINUTE: f64 = 60.0 * ONE_SECOND;
const ONE_HOUR: f64 = 60.0 * ONE_MINUTE;
const ONE_DAY: f64 = 24.0 * ONE_HOUR;
const ONE_YEAR: f64 = 365.0 * ONE_DAY;

const SCALE_INTERVALS: [(&str, f64); 12] = [
    ("second", ONE_SECOND),
    ("minute", ONE_MINUTE),
    ("hour", ONE_HOUR),
    ("quarter-day", 6.0 * ONE_HOUR),
    ("half-day", 12.0 * ONE_HOUR),
    ("day", ONE_DAY * 1.2),
    ("half-week", ONE_DAY * 3.5),
    ("week", ONE_DAY * 7.0),
    ("month", ONE_DAY * 31.0),
    ("quarter", ONE_DAY * 95.0),
    ("half-year", ONE_YEAR / 2.0),
    ("year", ONE_YEAR),
];

const UNITS: [&str; 7] = ["year", "month", "day", "hour", "minute", "second", "millisecond"];

fn primary_unit(unit: &str) -> &'static str {
    match unit {
        "half-year" | "quarter" | "month" => "month",
        "week" | "half-week" | "day" => "day",
        "half-day" | "quarter-day" | "hour" => "hour",
        "year" => "year",
        "minute" => "minute",
        "second" => "second",
        _ => "millisecond",
    }
}

fn offset_ms(ms: f64) -> f64 {
    LocalTime::at(ms.round() as i64).offset as f64 * 1000.0
}

fn to_local(ms: f64) -> f64 {
    ms + offset_ms(ms)
}

fn from_local(local: f64) -> f64 {
    let g = local - offset_ms(local);
    local - offset_ms(g)
}

fn civil_of_local(local: f64) -> (i32, u32, u32, u32, u32, u32, u32) {
    let lt = LocalTime::at_offset(local.floor() as i64, 0);
    let ms = local.rem_euclid(1000.0).round() as u32;
    (lt.year, lt.month, lt.day, lt.hour, lt.minute, lt.second, ms)
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn local_from_civil(y: i32, m: u32, d: u32, hh: u32, mm: u32, ss: u32, ms: u32) -> f64 {
    days_from_civil(y, m, d) as f64 * 86_400_000.0
        + hh as f64 * 3_600_000.0
        + mm as f64 * 60_000.0
        + ss as f64 * 1000.0
        + ms as f64
}

fn add_unit(ts: f64, unit: &str, n: i64) -> f64 {
    let local = to_local(ts);
    let new_local = match unit {
        "year" | "month" => {
            let (y, m, d, hh, mm, ss, ms) = civil_of_local(local);
            let total = y as i64 * 12 + (m as i64 - 1) + if unit == "year" { n * 12 } else { n };
            let ny = total.div_euclid(12) as i32;
            let nm = total.rem_euclid(12) as u32 + 1;
            local_from_civil(ny, nm, d, hh, mm, ss, ms)
        }
        "day" => local + n as f64 * ONE_DAY,
        "hour" => local + n as f64 * ONE_HOUR,
        "minute" => local + n as f64 * ONE_MINUTE,
        "second" => local + n as f64 * ONE_SECOND,
        _ => local + n as f64,
    };
    from_local(new_local)
}

fn round_time(ts: f64, unit: &str) -> f64 {
    let local = to_local(ts);
    let (y, m, d, hh, mm, ss, _ms) = civil_of_local(local);
    let nl = match unit {
        "year" => local_from_civil(y, 1, 1, 0, 0, 0, 0),
        "month" => local_from_civil(y, m, 1, 0, 0, 0, 0),
        "day" => local_from_civil(y, m, d, 0, 0, 0, 0),
        "hour" => local_from_civil(y, m, d, hh, 0, 0, 0),
        "minute" => local_from_civil(y, m, d, hh, mm, 0, 0),
        "second" => local_from_civil(y, m, d, hh, mm, ss, 0),
        _ => local.floor(),
    };
    from_local(nl)
}

fn unit_of_value(ts: f64) -> &'static str {
    let local = to_local(ts);
    let (_, m, d, hh, mm, ss, ms) = civil_of_local(local);
    let is_second = ms == 0;
    let is_minute = is_second && ss == 0;
    let is_hour = is_minute && mm == 0;
    let is_day = is_hour && hh == 0;
    let is_month = is_day && d == 1;
    let is_year = is_month && m == 1;
    if is_year {
        "year"
    } else if is_month {
        "month"
    } else if is_day {
        "day"
    } else if is_hour {
        "hour"
    } else if is_minute {
        "minute"
    } else if is_second {
        "second"
    } else {
        "millisecond"
    }
}

#[derive(Clone, Debug)]
struct RawTimeTick {
    value: f64,
    level: usize,
    unit: &'static str,
    not_nice: bool,
}

fn get_date_interval(approx: f64) -> i64 {
    let a = approx / ONE_DAY;
    if a > 16.0 {
        16
    } else if a > 7.5 {
        7
    } else if a > 3.5 {
        4
    } else if a > 1.5 {
        2
    } else {
        1
    }
}

fn get_month_interval(approx: f64) -> i64 {
    let a = approx / (30.0 * ONE_DAY);
    if a > 6.0 {
        6
    } else if a > 3.0 {
        3
    } else if a > 2.0 {
        2
    } else {
        1
    }
}

fn get_hour_interval(approx: f64) -> i64 {
    let a = approx / ONE_HOUR;
    if a > 12.0 {
        12
    } else if a > 6.0 {
        6
    } else if a > 3.5 {
        4
    } else if a > 2.0 {
        2
    } else {
        1
    }
}

fn get_min_sec_interval(approx: f64, minutes: bool) -> i64 {
    let a = approx / if minutes { ONE_MINUTE } else { ONE_SECOND };
    if a > 30.0 {
        30
    } else if a > 20.0 {
        20
    } else if a > 15.0 {
        15
    } else if a > 10.0 {
        10
    } else if a > 5.0 {
        5
    } else if a > 2.0 {
        2
    } else {
        1
    }
}

fn time_ticks(extent0: f64, extent1: f64, split_number: usize) -> Vec<RawTimeTick> {
    let split = split_number.max(1) as f64;
    let approx = (extent1 - extent0) / split;
    let mut lo = 0usize;
    let mut hi = SCALE_INTERVALS.len();
    while lo < hi {
        let mid = (lo + hi) >> 1;
        if SCALE_INTERVALS[mid].1 < approx {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let idx = lo.min(SCALE_INTERVALS.len() - 1);
    let min_level_unit = SCALE_INTERVALS[idx.saturating_sub(1)].0;
    create_interval_ticks(min_level_unit, approx, extent0, extent1)
}

fn create_interval_ticks(bottom_unit: &str, approx: f64, extent0: f64, extent1: f64) -> Vec<RawTimeTick> {
    let span = extent1 - extent0;
    let mut levels_ticks: Vec<Vec<f64>> = Vec::new();
    let mut current: Vec<f64> = Vec::new();
    let mut tick_count = 0usize;
    let mut last_level_tick_count: usize;

    let primary_units = UNITS;
    for (ui, unit) in primary_units.iter().enumerate() {
        let pu = primary_unit(unit);
        let next_primary = primary_units.get(ui + 1).map(|u| primary_unit(u));
        if next_primary == Some(pu) {
            continue;
        }
        add_level_ticks(unit, &levels_ticks, &mut current, approx, extent0, extent1);
        if pu != next_primary.unwrap_or("") {
            if !current.is_empty() {
                last_level_tick_count = tick_count;
                current.sort_by(|a, b| a.total_cmp(b));
                let mut dedup: Vec<f64> = Vec::new();
                for (i, t) in current.iter().enumerate() {
                    if i == 0 || (current[i - 1] - t).abs() > 1e-6 {
                        dedup.push(*t);
                        if *t >= extent0 - 1e-6 && *t <= extent1 + 1e-6 {
                            tick_count += 1;
                        }
                    }
                }
                let target = span / approx;
                if tick_count as f64 > target * 1.5 && last_level_tick_count as f64 > target / 1.5 {
                    break;
                }
                // The tick past the end stays: the next level fills the space up to it.
                levels_ticks.push(dedup);
                if tick_count as f64 > target || bottom_unit == *unit {
                    break;
                }
            }
            current = Vec::new();
        }
    }

    let in_extent: Vec<Vec<f64>> = levels_ticks
        .into_iter()
        .map(|level| level.into_iter().filter(|v| *v >= extent0 - 1e-6 && *v <= extent1 + 1e-6).collect::<Vec<_>>())
        .filter(|level| !level.is_empty())
        .collect();
    let max_level = in_extent.len().saturating_sub(1);
    let mut ticks: Vec<RawTimeTick> = Vec::new();
    for (i, level) in in_extent.iter().enumerate() {
        for v in level {
            let u = unit_of_value(*v);
            ticks.push(RawTimeTick { value: *v, level: max_level - i, unit: u, not_nice: false } as RawTimeTick);
        }
    }
    // Deduplicate by value, then sort.
    ticks.sort_by(|a, b| a.value.partial_cmp(&b.value).unwrap_or(std::cmp::Ordering::Equal));
    ticks.dedup_by(|a, b| (a.value - b.value).abs() < 1e-6);
    let first = ticks.first().map(|t| t.value);
    let last = ticks.last().map(|t| t.value);
    if first.is_none_or(|v| v > extent0 + 1e-6) {
        ticks.insert(0, RawTimeTick { value: extent0, level: 0, unit: unit_of_value(extent0), not_nice: true });
    }
    if last.is_none_or(|v| v < extent1 - 1e-6) {
        ticks.push(RawTimeTick { value: extent1, level: 0, unit: unit_of_value(extent1), not_nice: true });
    }
    ticks
}

fn add_level_ticks(unit: &str, levels_ticks: &[Vec<f64>], out: &mut Vec<f64>, approx: f64, extent0: f64, extent1: f64) {
    let pu = primary_unit(unit);
    if (round_time(extent0, pu) - round_time(extent1, pu)).abs() < 1e-6 {
        return;
    }
    let last: Vec<f64> = match levels_ticks.last() {
        Some(l) if !l.is_empty() => l.clone(),
        _ => vec![get_first_timestamp_of_unit(extent0, unit), extent1],
    };
    let mut new_added: Vec<f64> = Vec::new();
    for pair in last.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        if (start - end).abs() < 1e-6 {
            continue;
        }
        let interval: i64 = match unit {
            "year" => ((approx / ONE_DAY / 365.0).round() as i64).max(1),
            "month" => get_month_interval(approx),
            "day" => get_date_interval(approx),
            "hour" => get_hour_interval(approx),
            "minute" => get_min_sec_interval(approx, true),
            "second" => get_min_sec_interval(approx, false),
            _ => nice_round(approx).max(1.0) as i64,
        };
        if end >= extent0 - 1e-6 && start <= extent1 + 1e-6 {
            add_ticks_in_span(unit, interval, start, end, extent1, &mut new_added);
        }
    }
    out.extend(new_added);
}

fn add_ticks_in_span(unit: &str, interval: i64, min_ts: f64, max_ts: f64, extent1: f64, out: &mut Vec<f64>) {
    let mut t = min_ts;
    let mut guard = 0;
    while t < max_ts - 1e-6 && t <= extent1 + 1e-6 {
        out.push(t);
        let next = add_unit(t, unit, interval);
        if (next - t).abs() < 1e-6 {
            break;
        }
        t = next;
        guard += 1;
        if guard > 3000 {
            break;
        }
    }
    // ECharts adds the next tick too, even past the end: the ticks of the next level need it.
    out.push(t);
}

fn get_first_timestamp_of_unit(ts: f64, unit: &str) -> f64 {
    let idx = UNITS.iter().position(|u| *u == primary_unit(unit)).unwrap_or(0);
    let upper = UNITS[idx.saturating_sub(1)];
    round_time(ts, upper)
}

fn format_time_tick(ts: f64, unit: &str) -> String {
    let local = to_local(ts);
    let (y, m, d, hh, mm, ss, ms) = civil_of_local(local);
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    match unit {
        "year" => format!("{y:04}"),
        "month" => months[(m as usize).clamp(1, 12) - 1].to_owned(),
        "day" => format!("{d}"),
        "hour" | "minute" => format!("{hh:02}:{mm:02}"),
        "second" => format!("{hh:02}:{mm:02}:{ss:02}"),
        _ => format!("{hh:02}:{mm:02}:{ss:02} {ms:03}"),
    }
}

fn default_timestamp(ts: f64) -> String {
    let local = to_local(ts);
    let (_, m, d, hh, mm, ss, _) = civil_of_local(local);
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {}, {:02}:{:02}:{:02}", months[(m as usize).clamp(1, 12) - 1], d, hh, mm, ss)
}

// ─── Text metrics ─────────────────────────────────────────────────────────────

/// Width of text in Chrome's 12-point sans-serif, used for ECharts' grid layout.
fn sans_width(s: &str) -> f32 {
    let mut w = 0.0f32;
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        w += sans_char(b as char);
        if i > 0 && bytes[i - 1] == b'1' && b == b'1' {
            w -= 0.885;
        }
    }
    w
}

fn sans_char(c: char) -> f32 {
    match c {
        '0'..='9' => 6.674,
        ' ' | '!' | ',' | '.' | '/' | ':' | ';' | '[' | '\\' | ']' | 'i' | 'j' | 'l' => 3.334,
        'f' | 't' | 'I' | '-' | '(' | ')' | 'r' => 3.996,
        '\'' => 2.291,
        '"' => 4.26,
        'k' | 's' | 'v' | 'x' | 'y' | 'z' | 'J' => 6.0,
        'a' | 'b' | 'c' | 'd' | 'e' | 'g' | 'h' | 'n' | 'o' | 'p' | 'q' | 'u' | 'L' | 'T' | 'Z' | 'F' => 6.674,
        'm' | 'w' | 'M' => 10.0,
        'A' | 'B' | 'E' | 'K' | 'P' | 'S' | 'V' | 'X' | 'Y' => 8.004,
        'C' | 'D' | 'H' | 'N' | 'R' | 'U' => 8.666,
        'G' | 'O' | 'Q' => 9.334,
        'W' => 11.326,
        '%' => 10.67,
        '&' => 8.004,
        '+' | '<' | '=' | '>' | '~' => 7.008,
        '?' => 6.674,
        '@' => 12.182,
        '*' => 4.67,
        '#' | '$' | '_' => 6.674,
        '^' => 5.631,
        '`' => 3.996,
        '{' | '}' => 4.008,
        '|' => 3.117,
        _ => 6.674,
    }
}

/// The width of one line of tooltip text.
fn inter_width(words: &str, thickness: u32) -> f32 {
    rune::text::measure(words, &[], weight(XS, thickness as f32), None).0
}

fn hide_overlapping(ticks: &mut [XTick]) {
    let mut order: Vec<usize> = (0..ticks.len()).filter(|&i| !ticks[i].not_nice).collect();
    order.sort_by(|&a, &b| ticks[b].level.cmp(&ticks[a].level));
    let mut shown: Vec<(f32, f32)> = Vec::new();
    for &i in &order {
        let w = sans_width(&ticks[i].label).max(6.0) + 4.0;
        let (l, r) = (ticks[i].x - w / 2.0 - 0.6, ticks[i].x + w / 2.0 + 0.6);
        let overlaps = shown.iter().any(|&(sl, sr)| l < sr && r > sl);
        if overlaps {
            ticks[i].show = false;
        } else {
            shown.push((l, r));
        }
    }
}

// ─── Loading skeleton ─────────────────────────────────────────────────────────

fn wave(theta: f32) -> f32 {
    0.45 * (3.0 * theta).sin() + 0.3 * (5.0 * theta + 0.9).sin() + 0.25 * (7.0 * theta + 2.1).sin()
}

fn ease_in_out(t: f32) -> f32 {
    // CSS ease-in-out is cubic-bezier(0.42, 0, 0.58, 1).
    let bx = |u: f32| 3.0 * (1.0 - u).powi(2) * u * 0.42 + 3.0 * (1.0 - u) * u * u * 0.58 + u * u * u;
    let by = |u: f32| 3.0 * (1.0 - u) * u * u + u * u * u;
    let mut u = t;
    for _ in 0..8 {
        let cx = bx(u) - t;
        let dx = 3.0 * (1.0 - u).powi(2) * 0.42 + 6.0 * (1.0 - u) * u * (0.58 - 0.42) + 3.0 * u * u * (1.0 - 0.58);
        if dx.abs() < 1e-6 {
            break;
        }
        u = (u - cx / dx).clamp(0.0, 1.0);
    }
    by(u)
}

/// The loading placeholder. `phase` is how far the shimmer is in its cycle, or none when it stands still.
fn loading_shape(w: f32, h: f32, bar: bool, color: Color, dark: bool, phase: Option<f32>) -> rune::Shape {
    let mut s = rune::Shape::new();
    let sx = w / 400.0;
    let stroke_op = if dark { 0.36 } else { 0.6 };
    let fill_op = if dark { 0.07 } else { 0.1 };
    let shine_op = if dark { 0.16 } else { 0.24 };
    let bar_fill_op = if dark { 0.12 } else { 0.16 };
    let mid = h / 2.0;
    let amp = (h * 0.18).min(40.0);
    let tx = phase.map_or(0.0, |phase| -400.0 + ease_in_out(phase) * 800.0);
    // The shimmer is a band as wide as the chart, clear at both ends.
    let shine = ShapeGradient::linear(
        [tx * sx, 0.0],
        [(tx + 400.0) * sx, 0.0],
        [(0.0, color.alpha(0.0)), (0.5, color.alpha(shine_op)), (1.0, color.alpha(0.0))],
    );
    if bar {
        let slot = 400.0 / 24.0;
        let bar_w = slot * 0.65;
        let (min_h, max_h) = (h * 0.15, h * 0.85);
        for i in 0..24 {
            let theta = (i as f32 + 0.5) / 24.0 * std::f32::consts::TAU;
            let norm = (wave(theta) + 1.0) / 2.0;
            let bar_h = min_h + norm * (max_h - min_h);
            let x = (i as f32 * slot + (slot - bar_w) / 2.0) * sx;
            let bw = bar_w * sx;
            let y = h - bar_h;
            s.ops.push(rune::shape::Op::Rect { rect: [x, y, bw, bar_h], radius: 0.0, color: color.alpha(bar_fill_op) });
            s = s.rect_gradient([x, y, bw, bar_h], shine.clone());
        }
        return s;
    }
    // Wave line and area.
    let samples = 80usize;
    let point = |i: usize| -> [f32; 2] {
        let x = i as f32 / samples as f32 * 400.0;
        let theta = x / 400.0 * std::f32::consts::TAU;
        let y = mid - wave(theta) * amp;
        [x * sx, y]
    };
    let line_pts: Vec<[f32; 2]> = (0..=samples).map(point).collect();
    let mut area_pts = line_pts.clone();
    area_pts.push([w, h]);
    area_pts.push([0.0, h]);
    let grad = ShapeGradient::vertical(color.alpha(fill_op), color.alpha(0.0));
    let gi = s.push_gradient(grad);
    s.ops.push(rune::shape::Op::FillGradient { points: area_pts.clone(), gradient: gi });
    s.ops.push(rune::shape::Op::Stroke {
        points: line_pts,
        closed: false,
        width: 1.0,
        cap: LineCap::Butt,
        color: color.alpha(stroke_op),
    });
    s.fill_gradient(area_pts, shine)
}

fn cluster_markers(markers: &[TimeseriesMarker], interval: f64) -> Vec<MarkerCluster> {
    let mut sorted = markers.to_vec();
    sorted.sort_by(|a, b| a.timestamp.partial_cmp(&b.timestamp).unwrap_or(std::cmp::Ordering::Equal));
    let mut clusters: Vec<Vec<TimeseriesMarker>> = Vec::new();
    for m in sorted {
        let fits = clusters.last().and_then(|c| c.last()).is_some_and(|last| m.timestamp - last.timestamp <= interval);
        if fits {
            if let Some(c) = clusters.last_mut() {
                c.push(m);
            }
        } else {
            clusters.push(vec![m]);
        }
    }
    clusters
        .into_iter()
        .map(|c| {
            let first = &c[0];
            MarkerCluster {
                timestamp: first.timestamp,
                label: if c.len() == 1 { first.label.clone() } else { Some(format!("{} changes", c.len())) },
                color: first.color,
                line_style: first.line_style,
                markers: c,
            }
        })
        .collect()
}
