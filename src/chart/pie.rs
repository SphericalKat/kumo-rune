//! Pie charts, drawn with ECharts' layout and Rune's shapes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

use rune::el::handlers::{BoolHandler, LayoutHandler};
use rune::{Color, Cursor, El, LineCap, PointerHandler, Shape, TextStyle, el, row, text};

use crate::chart::color::ChartPalette;
use crate::chart::motion::{
    Channel, ENTER_SECONDS, Ease, Key, LEAVE_SECONDS, SETTLE_SECONDS, START_DELAY, Tween, UPDATE_SECONDS, Until, keys,
    lift,
};
use crate::ui::{ChartHover, ChartTarget};
use crate::{Theme, Ui};

use crate::chart::{arial, format_number, measure_text};

use super::sankey::{ChartTooltip, tooltip_colors, tooltip_position, tooltip_shell};

const START_ANGLE: f64 = 1.5 * PI;
/// How far the slice under the pointer grows.
const HOVER_GROWTH: f64 = 5.0;

/// One slice of a pie chart.
///
/// A slice is data only; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::PieSlice;
/// let slice = PieSlice::new("Cache", 70.0);
/// # let _ = slice;
/// ```
#[derive(Clone, Debug)]
pub struct PieSlice {
    /// The slice label. Data changes match slices by name.
    pub name: String,
    /// The slice's size on the chart. Negative or non-finite values count as zero.
    pub value: f64,
}

impl PieSlice {
    pub fn new(name: impl Into<String>, value: f64) -> PieSlice {
        PieSlice { name: name.into(), value }
    }
}

/// What a pie tooltip describes.
pub struct PieTooltipParams {
    /// The slice name.
    pub name: String,
    /// The slice's value as you passed it to [`PieSlice`].
    pub value: f64,
    /// The slice's share of the total, from 0 to 100. It is 0 when the total is 0.
    pub percent: f64,
    /// The slice colour in the dark or light palette.
    pub color: Color,
}

type Formatter = Rc<dyn Fn(PieTooltipParams) -> Option<ChartTooltip>>;

/// A pie chart, drawn natively.
///
/// The app keeps `Ui` between frames; it holds the chart's hover state.
///
/// ```
/// # use kumo_rune::{PieChart, PieSlice, Theme, Ui};
/// struct App { ui: Ui }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui) };
/// let k = Theme::light();
/// let slices = vec![PieSlice::new("Cache", 70.0), PieSlice::new("Origin", 30.0)];
/// let _ = PieChart::new(&app.ui, "traffic", slices).height(300.0).build(&k);
/// ```
pub struct PieChart<'a> {
    ui: &'a Ui,
    key: String,
    slices: Vec<PieSlice>,
    height: f32,
    animation_duration: f32,
    show_tooltip: bool,
    tooltip_formatter: Option<Formatter>,
    is_dark_mode: Option<bool>,
}

impl<'a> PieChart<'a> {
    /// Creates a chart with `key` for the slices. Height is 400 points and the tooltip shows by default.
    pub fn new(ui: &'a Ui, key: impl Into<String>, slices: Vec<PieSlice>) -> PieChart<'a> {
        PieChart {
            ui,
            key: key.into(),
            slices,
            height: 400.0,
            animation_duration: 1000.0,
            show_tooltip: true,
            tooltip_formatter: None,
            is_dark_mode: None,
        }
    }

    /// The chart's height in points. 400 by default.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The entrance animation in milliseconds.
    pub fn animation_duration(mut self, ms: f32) -> Self {
        self.animation_duration = ms;
        self
    }

    /// Sets whether the PieChart shows its tooltip.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }

    /// Builds the tooltip content yourself. Return `None` to hide it.
    pub fn tooltip_formatter(mut self, format: impl Fn(PieTooltipParams) -> Option<ChartTooltip> + 'static) -> Self {
        self.tooltip_formatter = Some(Rc::new(format));
        self
    }

    /// Picks the dark or light palette. It follows the theme by default.
    pub fn dark(mut self, dark: bool) -> Self {
        self.is_dark_mode = Some(dark);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let dark = self.is_dark_mode.unwrap_or(k.dark);
        let k = if dark == k.dark { k } else { Theme::of(dark) };
        let ui = self.ui;
        let key = self.key.clone();
        let mem = ui.charts.get(&key);
        if let Some(memory) = mem {
            memory.scheme(crate::ui::ThemeStamp::of(k), ui.now);
        }
        let width = mem.map_or(0.0, |m| m.width);
        let now = ui.now;
        let hover = mem.and_then(|m| m.lit());
        let tip_hover = mem.and_then(|m| m.tip.get());
        let duration = (self.animation_duration / 1000.0) as f64;

        let lens = Rc::clone(&ui.lens);
        let layout_key = key.clone();
        let layout = LayoutHandler::from_erased(move |mut s, rect: [f32; 4], tx: &mut rune::Tx| {
            let ui = lens(s.reborrow());
            let clock = tx.clock();
            ui.now = clock;
            let memory = ui.charts.entry(layout_key.clone()).or_default();
            let changed = memory.place(rect) | memory.enter(clock, duration);
            if !changed {
                tx.live_only();
            }
        });
        let unmount_lens = Rc::clone(&ui.lens);
        let unmount_key = key.clone();
        let unmount = rune::TxHandler::from_erased(move |mut s, tx| {
            if let Some(memory) = unmount_lens(s.reborrow()).charts.get_mut(&unmount_key) {
                memory.unmount();
            }
            tx.live_only();
        });

        let mut root =
            el().key(key.clone()).w_full().h(self.height).on_layout_handler(layout).on_unmount_handler(unmount);
        if width <= 0.0 {
            return root;
        }

        let hovered = hover.as_ref().and_then(|h| match h.target {
            ChartTarget::Slice(index) => Some(index),
            _ => None,
        });
        let states: Vec<f32> = (0..self.slices.len())
            .map(|i| {
                let to = if hovered == Some(i) { 1.0 } else { 0.0 };
                mem.map_or(to, |m| {
                    m.motion.fit(self.slices.len());
                    m.motion.state(Channel::Lift, i, to, now)
                })
            })
            .collect();
        let Some(memory) = mem else { return root };
        let targets = self.targets(width, k);
        let entrance = (memory.started.get(), duration);
        let shown = memory.slices.set(&targets.slices, [width, self.height], entrance, now);
        let layer = |shape: Shape| el().absolute(0.0, 0.0).w(width).h(self.height).shape(shape);
        let mut inner = el().absolute(0.0, 0.0).w(width).h(self.height);
        for (slice, target) in shown.slices.iter().zip(&targets.slices) {
            let mut line = slice.line.clone();
            // The level part of a stroke one point wide: its middle lies half a point from its edges.
            for end in &mut line[1..] {
                end[1] = crate::base::quarter_pixel(end[1] - 0.5) + 0.5;
            }
            let line = first_part(&line, slice.fade);
            let shape = Shape::new().stroke_with(line, false, 1.0, LineCap::Butt, target.color);
            inner = inner.child(layer(shape));
        }
        for sector in &shown.sectors {
            let state = sector.slice.map_or(0.0, |index| states[index]);
            let points = targets.sector(sector.start, sector.end, state);
            if points.is_empty() {
                continue;
            }
            let order = i16::from(hovered.is_some() && sector.slice == hovered);
            inner = inner.child(layer(Shape::new().fill(points, lift(sector.color, state))).paint_order(order));
        }
        // ECharts outlines its labels in the colour of the background, so they stay readable over a slice.
        let halo = k.chart.pie_halo;
        for (index, (slice, target)) in shown.slices.iter().zip(&targets.slices).enumerate() {
            let label = &target.label;
            let [x, y] = slice.anchor;
            let mut words = text(label.words.clone())
                .font(targets.style)
                .color(targets.label_color)
                .opacity(slice.fade)
                .absolute(if label.align_right { x - label.width } else { x }, y - 6.0)
                .paint_order(i16::from(hovered == Some(index)))
                .a11y_hidden();
            for i in 0..8 {
                let (dy, dx) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                words = words.text_shadow(dx, dy, 0.0, halo);
            }
            inner = inner.child(words);
        }
        let clipped = el().pixel_snap(false).absolute(0.0, 0.0).w(width).h(self.height).clip_rounded(0.0).child(inner);
        let mut canvas = mem.map_or_else(el, |m| m.canvas()).child(clipped);

        if self.show_tooltip
            && let Some(hover) = tip_hover
            && let ChartTarget::Slice(index) = hover.target
        {
            if let Some((x, y, border, content)) =
                targets.tooltip(index, hover, k, self.tooltip_formatter.as_deref(), &self.slices, self.height, width)
            {
                canvas = canvas.child(memory.float(tooltip_shell(border, content, k), x, y));
            } else {
                let (x, y) = tooltip_position(hover.x, hover.y, 0.0, 0.0, width, self.height);
                canvas = canvas.child(memory.float_empty(x, y));
            }
        }
        root = root.child(canvas);

        let hit = targets.hit(&shown);
        let show_tooltip = self.show_tooltip;
        let move_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let pointer = PointerHandler::from_erased(move |mut s, p: rune::PointerEvent, tx: &mut rune::Tx| {
            let target = hit.hit(p.x, p.y).map(ChartTarget::Slice);
            let ui = lens(s.reborrow());
            let memory = ui.charts.entry(move_key.clone()).or_default();
            let next = target.map(|target| ChartHover { target, x: p.x, y: p.y });
            let mut changed = memory.hover_on(next);
            if show_tooltip {
                changed |= memory.point_tip(next, tx);
            }
            if !changed {
                tx.live_only();
            }
        });
        let leave_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let leave = BoolHandler::from_erased(move |mut s, inside, tx| {
            if !inside {
                let ui = lens(s.reborrow());
                if let Some(memory) = ui.charts.get_mut(&leave_key) {
                    let mut changed = memory.hover_out();
                    if show_tooltip {
                        changed |= memory.point_tip(None, tx);
                    }
                    if !changed {
                        tx.live_only();
                    }
                    return;
                }
            }
            tx.live_only();
        });
        // ECharts shows a hand over its slices.
        let cursor = if mem.is_some_and(|m| m.hover.get().is_some()) { Cursor::Pointer } else { Cursor::Default };
        root.on_pointer_move_local_handler(pointer).on_hover_change_handler(leave).cursor(cursor)
    }

    /// Where every slice and label belongs.
    fn targets(&self, width: f32, k: &Theme) -> PieTargets {
        let (w, h) = (width as f64, self.height.max(0.0) as f64);
        let (cx, cy, r) = (w * 0.5, h * 0.5, h.min(w) * 0.25);
        let values: Vec<f64> = self.slices.iter().map(|s| finite_non_negative(s.value)).collect();
        let total: f64 = values.iter().sum();
        let unit = if total > 0.0 { 2.0 * PI / total } else { 2.0 * PI / self.slices.len().max(1) as f64 };
        let mut current = START_ANGLE;
        let mut angles = Vec::with_capacity(self.slices.len());
        for value in &values {
            let angle = value * unit;
            angles.push((current, current + angle));
            current += angle;
        }
        let style = arial(12.0, 400.0, 12.0);
        let labels = self.label_layout(w, h, cx, cy, r, style, &angles);
        let slices = keys(self.slices.iter().map(|slice| slice.name.as_str()))
            .into_iter()
            .zip(angles)
            .zip(labels)
            .enumerate()
            .map(|(i, ((key, (start, end)), label))| SliceTarget {
                key,
                color: ChartPalette::color(i, k),
                angles: [start as f32, end as f32],
                label,
            })
            .collect();
        let label_color = k.chart.pie_label;
        PieTargets { cx, cy, r, style, label_color, slices }
    }

    #[allow(clippy::too_many_arguments)]
    fn label_layout(
        &self,
        view_width: f64,
        view_height: f64,
        cx: f64,
        cy: f64,
        r: f64,
        style: TextStyle,
        angles: &[(f64, f64)],
    ) -> Vec<SliceLabel> {
        let slices = &self.slices;
        let len = 15.0;
        let len2 = 30.0;
        let distance_to_line = 5.0;
        let bleed = if view_width.min(view_height) > 200.0 { 10.0 } else { 2.0 };
        let mut layouts: Vec<LabelLayout> = Vec::with_capacity(slices.len());
        for (slice, &(start, end)) in slices.iter().zip(angles) {
            let mid = (start + end) / 2.0;
            let nx = mid.cos();
            let ny = mid.sin();
            let x1 = cx + r * nx;
            let y1 = cy + r * ny;
            let x2 = x1 + nx * len;
            let y2 = y1 + ny * len;
            let x3 = x2 + if nx < 0.0 { -len2 } else { len2 };
            let y3 = y2;
            let text_x = x3 + if nx < 0.0 { -distance_to_line } else { distance_to_line };
            let text_y = y3;
            let align_right = nx < 0.0;
            let width = measure_text(&slice.name, style) as f64;
            layouts.push(LabelLayout {
                text: slice.name.clone(),
                anchor_x: text_x,
                anchor_y: text_y,
                align_right,
                width,
                rect_y: text_y - 6.0 - 1.0,
                rect_w: width,
                rect_h: 14.0,
                line_points: [[x1, y1], [x2, y2], [x3, y3]],
                unconstrained_width: width,
                target_width: 0.0,
                len,
                len2,
            });
        }
        // constrain text to the view
        for layout in &mut layouts {
            let target =
                if layout.anchor_x < cx { layout.anchor_x - bleed } else { view_width - layout.anchor_x - bleed };
            layout.target_width = target;
            constrain(layout, target, false, style);
        }
        // avoid overlap on both sides
        let mut left: Vec<usize> = Vec::new();
        let mut right: Vec<usize> = Vec::new();
        for (i, layout) in layouts.iter().enumerate() {
            if layout.anchor_x < cx {
                left.push(i);
            } else {
                right.push(i);
            }
        }
        if shift_on_y(&mut right, &mut layouts) {
            recalc_x(&right, &mut layouts, cx, cy, r, 1.0, style);
        }
        if shift_on_y(&mut left, &mut layouts) {
            recalc_x(&left, &mut layouts, cx, cy, r, -1.0, style);
        }
        let mut results = Vec::with_capacity(layouts.len());
        for layout in &mut layouts {
            let points = &mut layout.line_points;
            let sign = if layout.anchor_x < cx { -1.0 } else { 1.0 };
            let x2 = points[1][0];
            let x3 = layout.anchor_x - sign * distance_to_line;
            points[1] = [x2, layout.anchor_y];
            points[2] = [x3, layout.anchor_y];
            results.push(SliceLabel {
                words: layout.text.clone(),
                width: layout.width as f32,
                align_right: layout.align_right,
                anchor: [layout.anchor_x as f32, layout.anchor_y as f32],
                line: points.map(|p| [p[0] as f32, p[1] as f32]),
            });
        }
        results
    }
}

/// The value as drawn: finite and not negative.
fn finite_non_negative(value: f64) -> f64 {
    if value.is_finite() { value.max(0.0) } else { 0.0 }
}

fn sector_points(cx: f64, cy: f64, r: f64, start: f64, end: f64) -> Vec<[f32; 2]> {
    let sweep = end - start;
    let steps = ((sweep.abs() / (PI / 180.0 * 0.5)).ceil() as usize).clamp(2, 2048);
    let mut points = Vec::with_capacity(steps + 2);
    for i in 0..=steps {
        let a = start + sweep * (i as f64 / steps as f64);
        points.push([(cx + a.cos() * r) as f32, (cy + a.sin() * r) as f32]);
    }
    if sweep.abs() < 2.0 * PI - 1e-4 {
        points.push([cx as f32, cy as f32]);
    }
    points
}

struct SliceLabel {
    words: String,
    width: f32,
    align_right: bool,
    /// The end of the text at its line.
    anchor: [f32; 2],
    line: [[f32; 2]; 3],
}

struct SliceTarget {
    key: Key,
    color: Color,
    angles: [f32; 2],
    label: SliceLabel,
}

struct PieTargets {
    cx: f64,
    cy: f64,
    r: f64,
    style: TextStyle,
    label_color: Color,
    slices: Vec<SliceTarget>,
}

/// A sector on screen. One that is leaving belongs to no slice.
struct SectorView {
    slice: Option<usize>,
    start: f32,
    end: f32,
    color: Color,
}

/// The label of a slice at one moment.
struct SliceView {
    anchor: [f32; 2],
    line: Vec<[f32; 2]>,
    /// The opacity of the label, and the share of its line that shows.
    fade: f32,
}

struct PieView {
    slices: Vec<SliceView>,
    /// From the lowest to the topmost.
    sectors: Vec<SectorView>,
}

struct SlicePart {
    key: Key,
    /// Its place in the order of appearance. As in ECharts, later sectors lie over earlier ones.
    rank: usize,
    color: Color,
    angles: Tween<2>,
    /// The label's anchor, then the three points of its line.
    label: Tween<8>,
    fade: Tween<1>,
}

#[derive(Default)]
struct SliceState {
    size: [f32; 2],
    started: Option<f64>,
    parts: Vec<SlicePart>,
    leaving: Vec<(SlicePart, Tween<1>)>,
    next_rank: usize,
}

/// Remembers the slices of a pie, and moves them when the data changes. As in ECharts, slices are found by name.
#[derive(Default)]
pub(crate) struct Slices {
    state: RefCell<SliceState>,
    until: Until,
}

impl Slices {
    /// Moves the pie to `targets` and returns what it looks like at `now`. `entrance` is its start and length.
    fn set(&self, targets: &[SliceTarget], size: [f32; 2], entrance: (Option<f64>, f64), now: f64) -> PieView {
        let mut state = self.state.borrow_mut();
        let started = entrance.0;
        let resized = state.size != size;
        let settling = started.is_some_and(|started| now - started < SETTLE_SECONDS);
        if state.started != started || (resized && settling) {
            *state = SliceState { started, ..SliceState::default() };
        }
        state.size = size;
        let same = |(part, target): (&SlicePart, &SliceTarget)| {
            part.key == target.key && part.angles.to() == target.angles && part.label.to() == target.label.place()
        };
        if state.parts.is_empty() {
            let base = targets.first().map_or(START_ANGLE as f32, |target| target.angles[0]);
            let at = started.unwrap_or(f64::INFINITY);
            state.parts = targets
                .iter()
                .enumerate()
                .map(|(rank, target)| SlicePart {
                    key: target.key.clone(),
                    rank,
                    color: target.color,
                    angles: Tween::new([base; 2], target.angles, at, entrance.1, Ease::CubicInOut),
                    label: Tween::still(target.label.place()),
                    fade: Tween::new([0.0], [1.0], at, entrance.1, Ease::CubicInOut),
                })
                .collect();
            state.next_rank = targets.len();
        } else if state.parts.len() != targets.len() || !state.parts.iter().zip(targets).all(same) {
            state.change(targets, resized, now);
        }
        for (part, target) in state.parts.iter_mut().zip(targets) {
            part.color = target.color;
        }
        state.leaving.retain(|(_, fade)| fade.end() > now);
        let parts = state.parts.iter().map(|part| part.angles.end().max(part.label.end()).max(part.fade.end()));
        let end = parts.chain(state.leaving.iter().map(|(_, fade)| fade.end())).fold(0.0, f64::max);
        self.until.arm(if started.is_some() { end } else { 0.0 }, now);
        state.view(now)
    }

    pub(crate) fn step(&self, clock: f64) -> bool {
        self.until.step(clock)
    }
}

impl SliceState {
    /// Slices turn from where they are, and labels move from where they last belonged. A slice that is new opens at
    /// its start while its label fades in, and one that is gone fades.
    fn change(&mut self, targets: &[SliceTarget], resized: bool, now: f64) {
        let at = now + START_DELAY;
        let prev = std::mem::take(&mut self.parts);
        let mut index_by_key: HashMap<Key, usize> = HashMap::with_capacity(prev.len());
        let mut old: Vec<Option<SlicePart>> = Vec::with_capacity(prev.len());
        for (i, part) in prev.into_iter().enumerate() {
            index_by_key.entry(part.key.clone()).or_insert(i);
            old.push(Some(part));
        }
        for target in targets {
            let place = target.label.place();
            let old = index_by_key.remove(&target.key).and_then(|i| old[i].take());
            let rank = old.as_ref().map_or(self.next_rank, |old| old.rank);
            self.next_rank = self.next_rank.max(rank + 1);
            let (angles, label, fade) = match old {
                _ if resized => (Tween::still(target.angles), Tween::still(place), Tween::still([1.0])),
                Some(old) => (
                    Tween::new(old.angles.resume(now), target.angles, at, UPDATE_SECONDS, Ease::CubicInOut),
                    Tween::new(old.label.to(), place, at, UPDATE_SECONDS, Ease::CubicInOut),
                    Tween::still([1.0]),
                ),
                None => (
                    Tween::new([target.angles[0]; 2], target.angles, at, UPDATE_SECONDS, Ease::CubicInOut),
                    Tween::still(place),
                    Tween::new([0.0], [1.0], at, ENTER_SECONDS, Ease::CubicInOut),
                ),
            };
            self.parts.push(SlicePart { key: target.key.clone(), rank, color: target.color, angles, label, fade });
        }
        for gone in old.into_iter().flatten().filter(|_| !resized) {
            self.leaving.push((gone, Tween::new([1.0], [0.0], at, LEAVE_SECONDS, Ease::CubicOut)));
        }
    }

    fn view(&self, now: f64) -> PieView {
        let slice = |part: &SlicePart| {
            let [x, y, x1, y1, x2, y2, x3, y3] = part.label.now(now);
            let [fade] = part.fade.now(now);
            SliceView { anchor: [x, y], line: vec![[x1, y1], [x2, y2], [x3, y3]], fade }
        };
        let sector = |part: &SlicePart, slice: Option<usize>, opacity: f32| {
            let [start, end] = part.angles.now(now);
            (part.rank, SectorView { slice, start, end, color: part.color.alpha(part.color.a * opacity) })
        };
        let staying = self.parts.iter().enumerate().map(|(i, part)| sector(part, Some(i), 1.0));
        let leaving = self.leaving.iter().map(|(part, fade)| sector(part, None, fade.now(now)[0]));
        let mut sectors: Vec<(usize, SectorView)> = staying.chain(leaving).collect();
        sectors.sort_by_key(|(rank, _)| *rank);
        PieView {
            slices: self.parts.iter().map(slice).collect(),
            sectors: sectors.into_iter().map(|(_, sector)| sector).collect(),
        }
    }
}

impl SliceLabel {
    fn place(&self) -> [f32; 8] {
        let ([x, y], [[x1, y1], [x2, y2], [x3, y3]]) = (self.anchor, self.line);
        [x, y, x1, y1, x2, y2, x3, y3]
    }
}

/// The first part of a line, by its length.
fn first_part(line: &[[f32; 2]], share: f32) -> Vec<[f32; 2]> {
    let length = |pair: &[[f32; 2]]| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
    let mut left = line.windows(2).map(length).sum::<f32>() * share;
    if share >= 1.0 || left <= 0.0 {
        return if share >= 1.0 { line.to_vec() } else { Vec::new() };
    }
    let mut out = vec![line[0]];
    for pair in line.windows(2) {
        let whole = length(pair);
        if left < whole {
            let t = left / whole;
            out.push([pair[0][0] + (pair[1][0] - pair[0][0]) * t, pair[0][1] + (pair[1][1] - pair[0][1]) * t]);
            break;
        }
        out.push(pair[1]);
        left -= whole;
    }
    out
}

struct HitPie {
    cx: f64,
    cy: f64,
    r: f64,
    slices: Vec<(f64, f64, usize)>,
}

impl HitPie {
    fn hit(&self, x: f32, y: f32) -> Option<usize> {
        if self.r <= 0.0 || !self.r.is_finite() {
            return None;
        }
        let dx = x as f64 - self.cx;
        let dy = y as f64 - self.cy;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > self.r {
            return None;
        }
        let mut angle = dy.atan2(dx);
        if angle < 0.0 {
            angle += 2.0 * PI;
        }
        let start0 = START_ANGLE % (2.0 * PI);
        if angle < start0 {
            angle += 2.0 * PI;
        }
        for &(start, end, index) in &self.slices {
            if angle >= start && angle <= end {
                return Some(index);
            }
        }
        None
    }
}

impl PieTargets {
    /// The outline of a slice, larger by its hover state.
    fn sector(&self, start: f32, end: f32, state: f32) -> Vec<[f32; 2]> {
        if end - start <= 1e-6 {
            return Vec::new();
        }
        sector_points(self.cx, self.cy, self.r + HOVER_GROWTH * state as f64, start as f64, end as f64)
    }

    /// The slices as they are on screen, for finding the one under the pointer.
    fn hit(&self, view: &PieView) -> HitPie {
        let slices = view.sectors.iter().filter_map(|s| Some((s.start as f64, s.end as f64, s.slice?))).collect();
        HitPie { cx: self.cx, cy: self.cy, r: self.r, slices }
    }

    #[allow(clippy::too_many_arguments)]
    fn tooltip(
        &self,
        index: usize,
        hover: ChartHover,
        k: &Theme,
        formatter: Option<&dyn Fn(PieTooltipParams) -> Option<ChartTooltip>>,
        slices: &[PieSlice],
        height: f32,
        width: f32,
    ) -> Option<(f32, f32, Color, El)> {
        let slice = slices.get(index)?;
        let color = self.slices.get(index)?.color;
        let total: f64 = slices.iter().map(|s| finite_non_negative(s.value)).sum();
        let percent = if total > 0.0 { finite_non_negative(slice.value) / total * 100.0 } else { 0.0 };
        let (content, w, h) = if let Some(format) = formatter {
            let tip = format(PieTooltipParams { name: slice.name.clone(), value: slice.value, percent, color })?;
            (tip.content, tip.width, tip.height)
        } else {
            default_tooltip(&slice.name, slice.value, color, k)
        };
        let (x, y) = tooltip_position(hover.x, hover.y, w, h, width, height);
        Some((x, y, color, content))
    }
}

fn default_tooltip(name: &str, value: f64, color: Color, k: &Theme) -> (El, f32, f32) {
    let (fg, _) = tooltip_colors(k);
    let name_style = arial(14.0, 400.0, 14.0);
    let value_style = arial(14.0, 900.0, 14.0);
    let value = format_number(value);
    let content = row()
        .items_center()
        .child(el().size(10.0, 10.0).radius(5.0).fill(color))
        .child(text(name.to_owned()).font(name_style).color(fg).ml(6.0))
        .child(text(value.clone()).font(value_style).color(fg).ml(20.0));
    let width = 10.0 + 6.0 + measure_text(name, name_style) + 20.0 + measure_text(&value, value_style) + 22.0;
    (content, width, 14.0 + 22.0)
}

struct LabelLayout {
    text: String,
    anchor_x: f64,
    anchor_y: f64,
    align_right: bool,
    width: f64,
    rect_y: f64,
    rect_w: f64,
    rect_h: f64,
    line_points: [[f64; 2]; 3],
    unconstrained_width: f64,
    target_width: f64,
    len: f64,
    len2: f64,
}

fn constrain(layout: &mut LabelLayout, available: f64, force: bool, style: TextStyle) {
    let old = layout.rect_w;
    if available < old || force {
        let new_width = if available < old {
            available
        } else if available > layout.unconstrained_width {
            f64::INFINITY
        } else {
            available
        };
        if new_width.is_finite() {
            let truncated = truncate_text(&layout.text, new_width, style);
            let w = measure_text(&truncated, style) as f64;
            layout.text = truncated;
            layout.width = w;
            layout.rect_w = w;
            layout.rect_y = layout.anchor_y - 7.0;
            layout.rect_h = 14.0;
        }
    }
}

fn truncate_text(text: &str, width: f64, style: TextStyle) -> String {
    let container = (width - 1.0).max(0.0);
    let ellipsis_width = measure_text("...", style) as f64;
    let (ellipsis, ellipsis_width) = if ellipsis_width > container { ("", 0.0) } else { ("...", ellipsis_width) };
    let content = container - ellipsis_width;
    let cn = measure_text("国", style) as f64;
    let mut line: Vec<char> = text.chars().collect();
    let mut mut_width = measure_text(text, style) as f64;
    if mut_width <= container {
        return text.to_owned();
    }
    let ellipsis = ellipsis.to_owned();
    let mut j = 0;
    loop {
        if mut_width <= content || j >= 2 {
            let s: String = line.iter().collect();
            return format!("{s}{ellipsis}");
        }
        let sub_length = if j == 0 {
            let mut w = 0.0;
            let mut i = 0;
            while i < line.len() && w < content {
                let code = line[i] as u32;
                w += if code <= 127 { measure_text(&line[i].to_string(), style) as f64 } else { cn };
                i += 1;
            }
            i
        } else if mut_width > 0.0 {
            ((line.len() as f64) * content / mut_width).floor() as usize
        } else {
            0
        };
        line.truncate(sub_length);
        let s: String = line.iter().collect();
        mut_width = measure_text(&s, style) as f64;
        j += 1;
    }
}

fn shift_on_y(items: &mut [usize], layouts: &mut [LabelLayout]) -> bool {
    if items.len() < 2 {
        return false;
    }
    items.sort_by(|&a, &b| layouts[a].rect_y.total_cmp(&layouts[b].rect_y));
    let mut last_pos = 0.0;
    let mut adjusted = false;
    for &i in items.iter() {
        let delta = layouts[i].rect_y - last_pos;
        if delta < 0.0 {
            layouts[i].rect_y -= delta;
            layouts[i].anchor_y -= delta;
            adjusted = true;
        }
        last_pos = layouts[i].rect_y + layouts[i].rect_h;
    }
    adjusted
}

fn recalc_x(items: &[usize], layouts: &mut [LabelLayout], cx: f64, cy: f64, r: f64, dir: f64, style: TextStyle) {
    let mut top = Semi { r_b: f64::NAN, max_y: 0.0 };
    let mut bottom = Semi { r_b: f64::NAN, max_y: 0.0 };
    for &i in items {
        let layout = &layouts[i];
        let dy = (layout.anchor_y - cy).abs();
        let semi = if layout.anchor_y > cy { &mut bottom } else { &mut top };
        if dy >= semi.max_y {
            let dx = layout.anchor_x - cx - layout.len2 * dir;
            let r_a = r + layout.len;
            semi.r_b = if dx.abs() < r_a { (dy * dy / (1.0 - dx * dx / r_a / r_a)).sqrt() } else { r_a };
            semi.max_y = dy;
        }
    }
    for (is_bottom, semi) in [(false, top), (true, bottom)] {
        if !semi.r_b.is_finite() || semi.r_b <= 0.0 {
            continue;
        }
        let r_b2 = semi.r_b * semi.r_b;
        for &i in items {
            let layout = &mut layouts[i];
            if (layout.anchor_y > cy) != is_bottom {
                continue;
            }
            let dy = (layout.anchor_y - cy).abs();
            let r_a = r + layout.len;
            let dx = ((1.0 - dy * dy / r_b2) * r_a * r_a).abs().sqrt();
            let new_x = cx + (dx + layout.len2) * dir;
            let delta_x = new_x - layout.anchor_x;
            let new_target = layout.target_width - delta_x * dir;
            layout.anchor_x = new_x;
            constrain(layout, new_target, true, style);
        }
    }
}

struct Semi {
    r_b: f64,
    max_y: f64,
}
