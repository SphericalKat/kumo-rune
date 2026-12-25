//! Pie charts, drawn with ECharts' layout and Rune's shapes.

use std::f64::consts::PI;
use std::rc::Rc;

use rune::el::handlers::{BoolHandler, LayoutHandler};
use rune::{Color, Curve, Easing, El, LineCap, PointerHandler, Shape, TextStyle, el, row, text};

use crate::chart::color::ChartPalette;
use crate::ui::{ChartHover, ChartTarget};
use crate::{Theme, Ui};

use super::sankey::{
    ChartTooltip, arial, format_number, measure_text, tooltip_colors, tooltip_position, tooltip_shell,
};

/// One slice of a pie chart.
#[derive(Clone, Debug)]
pub struct PieSlice {
    pub name: String,
    pub value: f64,
}

impl PieSlice {
    pub fn new(name: impl Into<String>, value: f64) -> PieSlice {
        PieSlice { name: name.into(), value }
    }
}

/// What a pie tooltip describes.
pub struct PieTooltipParams {
    pub name: String,
    pub value: f64,
    pub percent: f64,
    pub color: Color,
}

type Formatter = Rc<dyn Fn(PieTooltipParams) -> Option<ChartTooltip>>;

/// A pie chart, drawn natively.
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

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The entrance animation in milliseconds.
    pub fn animation_duration(mut self, ms: f32) -> Self {
        self.animation_duration = ms;
        self
    }

    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }

    /// Builds the tooltip content yourself. Return `None` to hide it.
    pub fn tooltip_formatter(mut self, format: impl Fn(PieTooltipParams) -> Option<ChartTooltip> + 'static) -> Self {
        self.tooltip_formatter = Some(Rc::new(format));
        self
    }

    pub fn dark(mut self, dark: bool) -> Self {
        self.is_dark_mode = Some(dark);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let dark = self.is_dark_mode.unwrap_or(k.dark);
        let palette = Theme { dark, ..*k };
        let k = &palette;
        let ui = self.ui;
        let key = self.key.clone();
        let mem = ui.charts.get(&key);
        let width = mem.map_or(0.0, |m| m.width);
        let now = ui.now;
        let hover = mem.and_then(|m| m.hover);
        let elapsed = match mem {
            Some(m) => match m.started {
                Some(start) if m.duration > 0.0 => ((now - start) / m.duration).clamp(0.0, 1.0),
                Some(_) => 1.0,
                None => 0.0,
            },
            None => 1.0,
        };
        let progress = cubic_in_out(elapsed);
        let duration = (self.animation_duration / 1000.0) as f64;

        let lens = Rc::clone(&ui.lens);
        let layout_key = key.clone();
        let layout = LayoutHandler::from_erased(move |mut s, rect: [f32; 4], tx: &mut rune::Tx| {
            let ui = lens(s.reborrow());
            let clock = tx.clock();
            ui.now = clock;
            let memory = ui.charts.entry(layout_key.clone()).or_default();
            if (memory.width - rect[2]).abs() > 0.01 {
                memory.width = rect[2];
            }
            if memory.started.is_none() {
                memory.started = Some(clock);
                memory.duration = duration;
                memory.until = clock + duration;
            }
        });

        let mut root = el().key(key.clone()).w_full().h(self.height).pixel_snap(false).on_layout_handler(layout);
        if width <= 0.0 {
            return root;
        }

        let chart = self.compute(width, k, &hover, progress);
        let curve = Curve::tween(0.3, Easing::cubic(1.0 / 3.0, 1.0, 2.0 / 3.0, 1.0));
        let mut inner = el().absolute(0.0, 0.0).w(width).h(self.height);
        let origin_x = (chart.cx / width as f64) as f32;
        let origin_y = (chart.cy / self.height as f64) as f32;
        let scale = ((chart.r + 5.0) / chart.r) as f32;
        let hovered = hover.as_ref().and_then(|h| match h.target {
            ChartTarget::Slice(index) => Some(index),
            _ => None,
        });
        for (index, slice) in chart.slices.iter().enumerate() {
            if slice.points.is_empty() {
                continue;
            }
            let shape = Shape::new().fill(slice.points.clone(), slice.color);
            let is_hovered = hovered == Some(index);
            inner = inner.child(
                el().absolute(0.0, 0.0)
                    .w(width)
                    .h(self.height)
                    .shape(shape)
                    .origin(origin_x, origin_y)
                    .scale(if is_hovered { scale } else { 1.0 })
                    .animated_changes()
                    .scale_motion(curve)
                    .paint_order(if is_hovered { 1 } else { 0 }),
            );
        }
        for slice in &chart.slices {
            if let Some(line) = &slice.line {
                let shape = Shape::new().stroke_with(line.clone(), false, 1.0, LineCap::Butt, slice.color);
                inner = inner.child(el().absolute(0.0, 0.0).w(width).h(self.height).shape(shape));
            }
        }
        for slice in &chart.slices {
            if let Some(label) = &slice.label {
                inner = inner.child(
                    text(label.words.clone())
                        .font(label.style)
                        .color(label.color)
                        .absolute(label.x, label.y)
                        .a11y_hidden(),
                );
            }
        }
        let clipped = el().absolute(0.0, 0.0).w(width).h(self.height).clip_rounded(0.0).child(inner);
        root = root.child(clipped);

        if self.show_tooltip {
            if let Some(hover) = hover {
                if let Some(index) = hovered {
                    if let Some(tip) = chart.tooltip(
                        index,
                        hover,
                        k,
                        self.tooltip_formatter.as_deref(),
                        &self.slices,
                        self.height,
                        width,
                    ) {
                        root = root.child(tooltip_shell(tip.0, tip.1, tip.2, tip.3, k));
                    }
                }
            }
        }

        let geometry = Rc::new(chart.hit);
        let move_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let pointer = PointerHandler::from_erased(move |mut s, p: rune::PointerEvent, _tx: &mut rune::Tx| {
            let target = geometry.hit(p.x, p.y).map(ChartTarget::Slice);
            let ui = lens(s.reborrow());
            let memory = ui.charts.entry(move_key.clone()).or_default();
            let next = target.map(|target| ChartHover { target, x: p.x, y: p.y });
            if memory.hover != next {
                memory.hover = next;
            }
        });
        let leave_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let leave = BoolHandler::from_erased(move |mut s, inside, _tx| {
            if inside {
                return;
            }
            let ui = lens(s.reborrow());
            if let Some(memory) = ui.charts.get_mut(&leave_key) {
                memory.hover = None;
            }
        });
        root.on_pointer_move_local_handler(pointer).on_hover_change_handler(leave)
    }

    fn compute(&self, width: f32, k: &Theme, _hover: &Option<ChartHover>, progress: f64) -> PieChartGeometry {
        let height = self.height;
        let (w, h) = (width as f64, height as f64);
        let cx = w * 0.5;
        let cy = h * 0.5;
        let r = h.min(w) * 0.5 * 0.5;
        let r0 = 0.0;
        let total: f64 = self.slices.iter().map(|s| s.value).sum();
        let unit = if total != 0.0 { 2.0 * PI / total } else if !self.slices.is_empty() { 2.0 * PI / self.slices.len() as f64 } else { 0.0 };
        let start0 = 1.5 * PI;
        let mut current = start0;
        let mut angles = Vec::with_capacity(self.slices.len());
        for slice in &self.slices {
            let angle = slice.value * unit;
            angles.push((current, current + angle));
            current += angle;
        }
        let base = angles.first().map_or(start0, |a| a.0);
        let colors: Vec<Color> = (0..self.slices.len()).map(|i| ChartPalette::color(i, k)).collect();

        let mut slices = Vec::with_capacity(self.slices.len());
        for (i, _slice) in self.slices.iter().enumerate() {
            let (full_start, full_end) = angles[i];
            let start = base + (full_start - base) * progress;
            let end = base + (full_end - base) * progress;
            let points = if end - start > 1e-6 {
                sector_points(cx, cy, r, r0, start, end)
            } else {
                Vec::new()
            };
            slices.push(PieSliceGeometry {
                points,
                color: colors[i],
                line: None,
                label: None,
                start: full_start,
                end: full_end,
            });
        }

        let labels = self.label_layout(w, h, cx, cy, r, k, &angles, &self.slices);
        for (i, label) in labels.into_iter().enumerate() {
            if let Some(slice) = slices.get_mut(i) {
                slice.label = label.label;
                slice.line = label.line;
            }
        }
        let mut hit = HitPie { cx, cy, r, r0, start0, slices: Vec::new() };
        for (i, (start, end)) in angles.iter().enumerate() {
            hit.slices.push((*start, *end, i));
        }
        PieChartGeometry { cx, cy, r, slices, hit }
    }

    #[allow(clippy::too_many_arguments)]
    fn label_layout(
        &self,
        view_width: f64,
        view_height: f64,
        cx: f64,
        cy: f64,
        r: f64,
        k: &Theme,
        angles: &[(f64, f64)],
        slices: &[PieSlice],
    ) -> Vec<SliceLabel> {
        let style = arial(12.0, 400.0, 12.0);
        let label_color = if k.dark { Color::srgb(0xcccccc) } else { Color::srgb(0x333333) };
        let len = 15.0;
        let len2 = 30.0;
        let distance_to_line = 5.0;
        let bleed = if view_width.min(view_height) > 200.0 { 10.0 } else { 2.0 };
        let mut layouts: Vec<LabelLayout> = Vec::new();
        let mut results: Vec<SliceLabel> = (0..slices.len()).map(|_| SliceLabel::default()).collect();
        for (i, slice) in slices.iter().enumerate() {
            let (start, end) = angles[i];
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
                index: i,
                text: slice.name.clone(),
                anchor_x: text_x,
                anchor_y: text_y,
                align_right,
                width,
                height: 12.0,
                rect_x: text_x - if align_right { width } else { 0.0 },
                rect_y: text_y - 6.0 - 1.0,
                rect_w: width,
                rect_h: 14.0,
                line_points: Some([[x1, y1], [x2, y2], [x3, y3]]),
                surface: [nx, ny],
                unconstrained_width: width,
                target_width: 0.0,
                len,
                len2,
                bleed,
            });
        }
        // constrain text to the view
        for layout in &mut layouts {
            let target = if layout.anchor_x < cx {
                layout.anchor_x - bleed
            } else {
                view_width - layout.anchor_x - bleed
            };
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
        let mut rightmost = f64::NEG_INFINITY;
        let mut leftmost = f64::INFINITY;
        for layout in &layouts {
            if layout.anchor_x < cx {
                leftmost = leftmost.min(layout.anchor_x);
            } else {
                rightmost = rightmost.max(layout.anchor_x);
            }
        }
        let mut adjusted_right = shift_on_y(&mut right, &mut layouts, 0.0, view_height);
        let mut adjusted_left = shift_on_y(&mut left, &mut layouts, 0.0, view_height);
        if adjusted_right {
            recalc_x(&right, &mut layouts, cx, cy, r, 1.0, style);
            adjusted_right = false;
        }
        let _ = adjusted_right;
        if adjusted_left {
            recalc_x(&left, &mut layouts, cx, cy, r, -1.0, style);
            adjusted_left = false;
        }
        let _ = adjusted_left;
        let _ = (rightmost, leftmost);
        // final line geometry
        for layout in &mut layouts {
            if let Some(points) = &mut layout.line_points {
                let sign = if layout.anchor_x < cx { -1.0 } else { 1.0 };
                let x2 = points[1][0];
                let x3 = layout.anchor_x - sign * distance_to_line;
                points[1] = [x2, layout.anchor_y];
                points[2] = [x3, layout.anchor_y];
                let _ = layout.surface;
                let label_x = if layout.align_right {
                    layout.anchor_x - layout.width
                } else {
                    layout.anchor_x
                };
                results[layout.index] = SliceLabel {
                    label: Some(PieLabel {
                        words: layout.text.clone(),
                        style,
                        color: label_color,
                        x: label_x as f32,
                        y: (layout.anchor_y - 6.0) as f32,
                    }),
                    line: Some(points.iter().map(|p| [p[0] as f32, p[1] as f32]).collect()),
                };
            }
        }
        results
    }
}

fn cubic_in_out(t: f64) -> f64 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

fn sector_points(cx: f64, cy: f64, r: f64, r0: f64, start: f64, end: f64) -> Vec<[f32; 2]> {
    let sweep = end - start;
    let steps = ((sweep.abs() / (PI / 180.0 * 0.5)).ceil() as usize).clamp(2, 2048);
    let mut points = Vec::with_capacity(steps + 2);
    for i in 0..=steps {
        let a = start + sweep * (i as f64 / steps as f64);
        points.push([(cx + a.cos() * r) as f32, (cy + a.sin() * r) as f32]);
    }
    if r0 > 0.0 {
        for i in (0..=steps).rev() {
            let a = start + sweep * (i as f64 / steps as f64);
            points.push([(cx + a.cos() * r0) as f32, (cy + a.sin() * r0) as f32]);
        }
    } else if sweep.abs() < 2.0 * PI - 1e-4 {
        points.push([cx as f32, cy as f32]);
    }
    points
}

#[derive(Default)]
struct SliceLabel {
    label: Option<PieLabel>,
    line: Option<Vec<[f32; 2]>>,
}

struct PieLabel {
    words: String,
    style: TextStyle,
    color: Color,
    x: f32,
    y: f32,
}

struct PieSliceGeometry {
    points: Vec<[f32; 2]>,
    color: Color,
    line: Option<Vec<[f32; 2]>>,
    label: Option<PieLabel>,
    start: f64,
    end: f64,
}

struct PieChartGeometry {
    cx: f64,
    cy: f64,
    r: f64,
    slices: Vec<PieSliceGeometry>,
    hit: HitPie,
}

struct HitPie {
    cx: f64,
    cy: f64,
    r: f64,
    r0: f64,
    start0: f64,
    slices: Vec<(f64, f64, usize)>,
}

impl HitPie {
    fn hit(&self, x: f32, y: f32) -> Option<usize> {
        let dx = x as f64 - self.cx;
        let dy = y as f64 - self.cy;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > self.r || dist < self.r0 {
            return None;
        }
        let mut angle = dy.atan2(dx);
        if angle < 0.0 {
            angle += 2.0 * PI;
        }
        let start0 = self.start0 % (2.0 * PI);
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

struct TipData {
    x: f32,
    y: f32,
    border: Color,
    content: El,
}

impl PieChartGeometry {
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
        let total: f64 = slices.iter().map(|s| s.value).sum();
        let percent = if total != 0.0 { slice.value / total * 100.0 } else { 0.0 };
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
    index: usize,
    text: String,
    anchor_x: f64,
    anchor_y: f64,
    align_right: bool,
    width: f64,
    height: f64,
    rect_x: f64,
    rect_y: f64,
    rect_w: f64,
    rect_h: f64,
    line_points: Option<[[f64; 2]; 3]>,
    surface: [f64; 2],
    unconstrained_width: f64,
    target_width: f64,
    len: f64,
    len2: f64,
    bleed: f64,
}

fn constrain(layout: &mut LabelLayout, available: f64, force: bool, style: TextStyle) {
    let old = layout.rect_w;
    if available < old || force {
        let new_width = if available < old {
            available
        } else if force {
            if available > layout.unconstrained_width { f64::INFINITY } else { available }
        } else {
            f64::INFINITY
        };
        if new_width.is_finite() {
            let truncated = truncate_text(&layout.text, new_width, style);
            let w = measure_text(&truncated, style) as f64;
            layout.text = truncated;
            layout.width = w;
            layout.rect_w = w;
            layout.rect_x = layout.anchor_x - if layout.align_right { w } else { 0.0 };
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
    let asc = measure_text("a", style) as f64;
    let cn = measure_text("国", style) as f64;
    let mut line: Vec<char> = text.chars().collect();
    let mut mut_width = measure_text(text, style) as f64;
    if mut_width <= container {
        return text.to_owned();
    }
    let ellipsis = ellipsis.to_owned();
    for j in 0..2 {
        if mut_width <= content || j == 1 {
            let s: String = line.iter().collect();
            return format!("{s}{ellipsis}");
        }
        let sub_length = if j == 0 {
            let mut w = 0.0;
            let mut i = 0;
            while i < line.len() && w < content {
                let code = line[i] as u32;
                w += if code <= 127 { asc } else { cn };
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
    }
    let s: String = line.iter().collect();
    format!("{s}{ellipsis}")
}

fn shift_on_y(items: &mut [usize], layouts: &mut [LabelLayout], min_bound: f64, max_bound: f64) -> bool {
    let len = items.len();
    if len < 2 {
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
    let first = items[0];
    let last = *items.last().unwrap();
    let min_gap = layouts[first].rect_y - min_bound;
    let max_gap = max_bound - layouts[last].rect_y - layouts[last].rect_h;
    let _ = (min_gap, max_gap);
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
        if semi.r_b.is_nan() {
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
