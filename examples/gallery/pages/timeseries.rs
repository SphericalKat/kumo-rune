use std::cell::Cell;
use rune::time::{UNIX_EPOCH, system_now};

use kumo_rune::{
    ChartKind, ChartLegend, ChartPalette, FollowCursor, LayerCard, MarkerLineStyle, Select, SelectState, Semantic,
    Theme, TimeseriesChart, TimeseriesData, TimeseriesMarker, TimeseriesThreshold,
};
use rune::{El, LocalTime, ScrollSpec, col, el, row};

use super::Demos;

pub struct State {
    now: f64,
    data: Vec<Vec<Vec<[f64; 2]>>>,
    follow: SelectState,
    follow_x: bool,
    hovered: Option<String>,
    hidden: Cell<[bool; 4]>,
    /// The colour scheme of the last view. As on Kumo's page, another one empties the legend selection.
    dark: Cell<Option<bool>>,
    range: Option<(f64, f64)>,
}

impl Default for State {
    fn default() -> State {
        let (now, data) = load_data();
        State {
            now: now.unwrap_or_else(|| system_now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)),
            data,
            follow: SelectState::new(),
            follow_x: false,
            hovered: None,
            hidden: Cell::new([false; 4]),
            dark: Cell::new(None),
            range: None,
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.timeseries
}

type SeriesData = Vec<Vec<Vec<[f64; 2]>>>;

fn load_data() -> (Option<f64>, SeriesData) {
    let Ok(path) = std::env::var("GALLERY_TS_DATA") else { return (None, Vec::new()) };
    let Ok(text) = std::fs::read_to_string(path) else { return (None, Vec::new()) };
    let mut now = None;
    let mut demos: SeriesData = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("now") => now = it.next().and_then(|s| s.parse().ok()),
            Some("demo") => {
                let d: usize = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                while demos.len() <= d {
                    demos.push(Vec::new());
                }
            }
            Some("sen") => {
                let si: usize = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                if let Some(d) = demos.last_mut() {
                    while d.len() <= si {
                        d.push(Vec::new());
                    }
                }
            }
            Some("p") => {
                let ts: f64 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                let v: f64 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                if let Some(series) = demos.last_mut().and_then(|d| d.last_mut()) {
                    series.push([ts, v]);
                }
            }
            _ => {}
        }
    }
    (now, demos)
}

#[allow(clippy::too_many_arguments)]
fn data_for(
    page: &State,
    demo: usize,
    series: usize,
    now: f64,
    seed: f64,
    points: usize,
    step_ms: f64,
    scale: f64,
) -> Vec<[f64; 2]> {
    if let Some(d) = page.data.get(demo).and_then(|d| d.get(series))
        && !d.is_empty()
    {
        return d.clone();
    }
    series_data(now, seed, points, step_ms, scale)
}

fn series_data(now: f64, seed: f64, points: usize, step_ms: f64, scale: f64) -> Vec<[f64; 2]> {
    let start = now - (points as f64 - 1.0) * step_ms;
    let mut r = (seed as u64).wrapping_mul(9301).wrapping_add(49297) % 233_280;
    (0..points)
        .map(|i| {
            r = (r * 9301 + 49_297) % 233_280;
            let noise = (r as f64 / 233_280.0 - 0.5) * 8.0;
            let value = ((30.0 + seed * 15.0 + i as f64 * 0.15 + noise) * 100.0).round() / 100.0;
            [start + i as f64 * step_ms, value * scale]
        })
        .collect()
}

fn line(name: &str, color: rune::Color, data: Vec<[f64; 2]>) -> TimeseriesData {
    TimeseriesData::new(name, color, data)
}

const PERF: [(&str, &str); 4] = [("P99", "124"), ("P95", "76"), ("P75", "32"), ("P50", "10")];

fn perf_color(i: usize, k: &Theme) -> rune::Color {
    match i {
        0 => ChartPalette::semantic(Semantic::Attention, k),
        1 => ChartPalette::semantic(Semantic::Warning, k),
        _ => ChartPalette::semantic(Semantic::Neutral, k),
    }
}

fn perf_items(page: &State, k: &Theme, highlight: bool, click: bool) -> Vec<El> {
    PERF.iter()
        .enumerate()
        .map(|(i, (name, value))| {
            let mut item = ChartLegend::large(*name, perf_color(i, k), *value)
                .unit("ms")
                .inactive(match (highlight, click) {
                    (true, _) => page.hovered.as_deref().is_some_and(|h| h != *name),
                    (_, true) => page.hidden.get()[i],
                    _ => false,
                });
            if highlight {
                let n = *name;
                item = item.on_hover_change(move |s: &mut crate::State, on| {
                    let p = state(s);
                    if on {
                        p.hovered = Some(n.to_owned());
                    } else if p.hovered.as_deref() == Some(n) {
                        p.hovered = None;
                    }
                });
            }
            if click {
                let n = *name;
                item = item.on_press(move |s: &mut crate::State| {
                    let p = state(s);
                    let mut hidden = p.hidden.get();
                    let is_isolated = PERF.iter().enumerate().all(|(j, (sn, _))| {
                        if *sn == n {
                            !hidden[j]
                        } else {
                            hidden[j]
                        }
                    });
                    for (j, (sn, _)) in PERF.iter().enumerate() {
                        hidden[j] = !is_isolated && *sn != n;
                    }
                    p.hidden.set(hidden);
                });
            }
            let mut built = item.build(k);
            if highlight || click {
                if i > 0 {
                    built = built.pl(16.0);
                }
                if i < PERF.len() - 1 {
                    built = built.border_sides([0.0, 1.0, 0.0, 0.0], k.line);
                }
            } else if i < PERF.len() - 1 {
                built = built.border_sides([0.0, 1.0, 0.0, 0.0], k.hairline);
            }
            built
        })
        .collect()
}

fn utc_hm(ts: f64) -> String {
    let t = LocalTime::at_offset(ts.round() as i64, 0);
    let h = t.hour % 12;
    let h = if h == 0 { 12 } else { h };
    format!("{:02}:{:02} {}", h, t.minute, if t.hour >= 12 { "PM" } else { "AM" })
}

fn utc_medium(ts: f64) -> String {
    let t = LocalTime::at_offset(ts.round() as i64, 0);
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let h = t.hour % 12;
    let h = if h == 0 { 12 } else { h };
    format!(
        "{} {}, {}, {}:{:02}:{:02} {}",
        months[(t.month as usize).clamp(1, 12) - 1],
        t.day,
        t.year,
        h,
        t.minute,
        t.second,
        if t.hour >= 12 { "PM" } else { "AM" }
    )
}

fn js_num(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn state_ref(s: &crate::State) -> &State {
    &s.pages.timeseries
}

fn vp(s: &crate::State) -> [f32; 2] {
    let (w, h) = s.window.get();
    [w, h]
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    const NAMES: [&str; 16] = [
        "Basic Line Chart",
        "Discrete Count Data",
        "Reference Markers",
        "Thresholds",
        "Custom Timestamp and Value Formats",
        "Gradient Fill",
        "Incomplete Data",
        "Time Range Selection",
        "Tooltip footer",
        "Tooltip Cursor Tracking",
        "Tooltip Boundary",
        "Bar Chart",
        "Legend Highlight",
        "Legend Click",
        "Loading State (Line)",
        "Loading State (Bar)",
    ];
    NAMES
        .iter()
        .enumerate()
        .map(|(i, name)| {
            if s.demo.is_some() && s.demo != Some(i) {
                return (*name, el());
            }
            let e = match i {
                0 => demo_basic(s, k),
                1 => demo_integer(s, k),
                2 => demo_markers(s, k),
                3 => demo_thresholds(s, k),
                4 => demo_custom(s, k),
                5 => demo_gradient(s, k),
                6 => demo_incomplete(s, k),
                7 => demo_range(s, k),
                8 => demo_example(s, k),
                9 => demo_follow(s, k, layer),
                10 => demo_boundary(s, k),
                11 => demo_bar(s, k),
                12 => demo_highlight(s, k),
                13 => demo_click(s, k),
                14 => demo_loading(s, k, false),
                _ => demo_loading(s, k, true),
            };
            (*name, e)
        })
        .collect()
}

fn demo_basic(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let data = vec![
        line("Requests", neutral, data_for(page, 0, 0, now, 0.0, 50, 60_000.0, 1.0)),
        line("Errors", attention, data_for(page, 0, 1, now, 1.0, 50, 60_000.0, 0.3)),
    ];
    TimeseriesChart::new(&s.ui, "ts-basic", data).viewport(vp(s)).x_name("Time (UTC)").y_name("Count").build(k)
}

fn demo_integer(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let values = [0.0, 1.0, 3.0, 2.0, 5.0, 4.0, 7.0, 3.0, 6.0, 2.0, 4.0, 1.0];
    let generated: Vec<[f64; 2]> = values
        .iter()
        .enumerate()
        .map(|(i, v)| [now - (values.len() - i - 1) as f64 * 60_000.0, *v])
        .collect();
    let data = vec![line(
        "Requests",
        neutral,
        page.data.get(1).and_then(|d| d.first()).filter(|d| !d.is_empty()).cloned().unwrap_or(generated),
    )];
    TimeseriesChart::new(&s.ui, "ts-integer", data).viewport(vp(s))
        .x_name("Time (UTC)")
        .y_name("Requests")
        .y_min_interval(1.0)
        .build(k)
}

fn demo_markers(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let data = vec![
        line("Requests", neutral, data_for(page, 2, 0, now, 0.0, 50, 60_000.0, 1.0)),
        line("Errors", attention, data_for(page, 2, 1, now, 1.0, 50, 60_000.0, 0.3)),
    ];
    let markers = vec![
        TimeseriesMarker::new(data.first().and_then(|d| d.data.get(15)).map_or(now, |p| p[0]))
            .label("change a1b2c3d4")
            .description("Configuration change applied"),
        TimeseriesMarker::new(data.first().and_then(|d| d.data.get(16)).map_or(now, |p| p[0]))
            .label("change b2c3d4e5")
            .description("Routing rule updated"),
        TimeseriesMarker::new(data.first().and_then(|d| d.data.get(17)).map_or(now, |p| p[0]))
            .label("change c3d4e5f6")
            .description("Limit adjusted"),
        TimeseriesMarker::new(data.first().and_then(|d| d.data.get(34)).map_or(now, |p| p[0]))
            .label("change e5f6g7h8")
            .description("New version released")
            .line_style(MarkerLineStyle::Dotted),
    ];
    TimeseriesChart::new(&s.ui, "ts-markers", data).viewport(vp(s))
        .markers(markers)
        .x_name("Time (UTC)")
        .y_name("Count")
        .build(k)
}

fn demo_thresholds(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let data = vec![line("Memory used", neutral, data_for(page, 3, 0, now, 0.0, 50, 60_000.0, 1.0))];
    TimeseriesChart::new(&s.ui, "ts-thresholds", data).viewport(vp(s))
        .thresholds([TimeseriesThreshold::new(55.0, attention).label("Memory limit")])
        .x_name("Time (UTC)")
        .y_name("Memory (MB)")
        .build(k)
}

fn demo_custom(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let data = vec![line("Requests", neutral, data_for(page, 4, 0, now, 0.0, 50, 60_000.0, 1000.0))];
    TimeseriesChart::new(&s.ui, "ts-custom", data).viewport(vp(s))
        .x_name("Time (UTC)")
        .y_name("Requests")
        .x_tick_format(utc_hm)
        .y_tick_format(|v| if v >= 1000.0 { format!("{}k", js_num(v / 1000.0)) } else { js_num(v) })
        .tooltip_value_format(|v| format!("{:.1}k requests", v / 1000.0))
        .tooltip_timestamp_format(utc_medium)
        .build(k)
}

fn demo_gradient(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let data = vec![
        line("Requests", neutral, data_for(page, 5, 0, now, 0.0, 50, 60_000.0, 1.0)),
        line("Errors", attention, data_for(page, 5, 1, now, 1.0, 50, 60_000.0, 0.3)),
    ];
    TimeseriesChart::new(&s.ui, "ts-gradient", data).viewport(vp(s))
        .x_name("Time (UTC)")
        .y_name("Count")
        .gradient(true)
        .build(k)
}

fn demo_incomplete(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let cat0 = ChartPalette::color(0, k);
    let d = data_for(page, 6, 0, now, 0.0, 50, 60_000.0, 1.0);
    let at = d.get(d.len().saturating_sub(5)).map_or(now, |p| p[0]);
    let data = vec![line("Bandwidth", cat0, d)];
    TimeseriesChart::new(&s.ui, "ts-incomplete", data).viewport(vp(s))
        .x_name("Time (UTC)")
        .y_name("Mbps")
        .incomplete_after(at)
        .build(k)
}

fn demo_range(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let cat0 = ChartPalette::color(0, k);
    let data = vec![line("CPU Usage", cat0, data_for(page, 7, 0, now, 0.0, 50, 60_000.0, 1.0))];
    TimeseriesChart::new(&s.ui, "ts-range", data).viewport(vp(s))
        .x_name("Time (UTC)")
        .y_name("%")
        .on_time_range_change(|s: &mut crate::State, from, to| state(s).range = Some((from, to)))
        .build(k)
}

fn demo_example(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let warning = ChartPalette::semantic(Semantic::Warning, k);
    let data = vec![
        line("P99", attention, data_for(page, 8, 0, now, 3.0, 30, 60_000.0, 1.0)),
        line("P95", warning, data_for(page, 8, 1, now, 2.0, 30, 60_000.0, 0.6)),
        line("P75", neutral, data_for(page, 8, 2, now, 1.0, 30, 60_000.0, 0.4)),
        line("P50", neutral, data_for(page, 8, 3, now, 0.0, 30, 60_000.0, 0.2)),
    ];
    let legend_row = row().mb(8.0).gap(16.0).px(8.0).children(perf_items(page, k, false, false));
    let chart = TimeseriesChart::new(&s.ui, "ts-example", data).viewport(vp(s))
        .x_name("Time (UTC)")
        .height(300.0)
        .tooltip_footer("Percentiles use a five-minute rolling window.")
        .build(k);
    LayerCard::new("Read latency", col().w_full().gap(8.0).child(legend_row).child(chart), k).build(k)
}

fn demo_follow(s: &crate::State, k: &Theme, layer: &mut Vec<El>) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let data = vec![
        line("P99", attention, data_for(page, 9, 0, now, 0.0, 50, 60_000.0, 1.0)),
        line("P50", neutral, data_for(page, 9, 1, now, 1.0, 50, 60_000.0, 0.4)),
    ];
    let select = Select::new(
        &s.ui,
        "ts-follow",
        &page.follow,
        |s: &mut crate::State| &mut s.pages.timeseries.follow,
    )
    .label("Tooltip follow cursor")
    .option("both", "Both axes")
    .option("x", "X-axis only")
    .current(Some(if page.follow_x { "x" } else { "both" }))
    .width(if page.follow_x { 120.0 } else { 111.0 })
    .on_change(|s: &mut crate::State, id| state(s).follow_x = id == "x")
    .build(k, layer);
    let chart = TimeseriesChart::new(&s.ui, "ts-follow-chart", data).viewport(vp(s))
        .x_name("Time (UTC)")
        .y_name("Latency (ms)")
        .tooltip_follow_cursor(if page.follow_x { FollowCursor::X } else { FollowCursor::Both })
        .build(k);
    col().w_full().gap(16.0).child(select).child(chart)
}

fn demo_boundary(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let data = vec![
        line("Requests", neutral, data_for(page, 10, 0, now, 0.0, 50, 60_000.0, 1.0)),
        line("Errors", attention, data_for(page, 10, 1, now, 1.0, 50, 60_000.0, 0.3)),
    ];
    let chart = TimeseriesChartBoundary::new(&s.ui, data, vp(s)).build(k);
    el().w_full()
        .h(300.0)
        .radius(8.0)
        .border(1.0, k.line)
        .padding(1.0)
        .scroll(ScrollSpec::default())
        .child(chart)
}

struct TimeseriesChartBoundary<'a> {
    ui: &'a kumo_rune::Ui,
    data: Vec<TimeseriesData>,
    viewport: [f32; 2],
}

impl<'a> TimeseriesChartBoundary<'a> {
    fn new(ui: &'a kumo_rune::Ui, data: Vec<TimeseriesData>, viewport: [f32; 2]) -> Self {
        Self { ui, data, viewport }
    }
    fn build(self, k: &Theme) -> El {
        TimeseriesChart::new(self.ui, "ts-boundary", self.data)
            .viewport(self.viewport)
            .x_name("Time (UTC)")
            .y_name("Count")
            .height(280.0)
            .tooltip_boundary([-1.0, -1.0, 641.0, 300.0])
            .build(k)
    }
}

fn demo_bar(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let now = page.now;
    let neutral = ChartPalette::semantic(Semantic::Neutral, k);
    let attention = ChartPalette::semantic(Semantic::Attention, k);
    let data = vec![
        line("Requests where age > 10", neutral, data_for(page, 11, 0, now, 0.0, 20, 3_600_000.0, 1.0)),
        line("Errors", attention, data_for(page, 11, 1, now, 1.0, 20, 3_600_000.0, 0.3)),
    ];
    TimeseriesChart::new(&s.ui, "ts-bar", data).viewport(vp(s))
        .kind(ChartKind::Bar)
        .x_name("Time (UTC)")
        .y_name("Count")
        .tooltip_value_format(|r| format!("{r:.2}"))
        .build(k)
}

fn legend_data(page: &State, demo: usize, now: f64, k: &Theme) -> Vec<TimeseriesData> {
    PERF.iter()
        .enumerate()
        .map(|(i, (name, _))| {
            line(
                name,
                perf_color(i, k),
                data_for(page, demo, i, now, 3.0 - i as f64, 30, 60_000.0, 1.0 - i as f64 * 0.2),
            )
        })
        .collect()
}

fn demo_highlight(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    let legend_row = row().mb(8.0).px(8.0).children(perf_items(page, k, true, false));
    let chart = TimeseriesChart::new(&s.ui, "ts-legend-highlight", legend_data(page, 12, page.now, k)).viewport(vp(s))
        .x_name("Time (UTC)")
        .height(300.0)
        .highlight(page.hovered.as_deref())
        .build(k);
    LayerCard::new("Read latency", col().w_full().gap(8.0).child(legend_row).child(chart), k).build(k)
}

fn demo_click(s: &crate::State, k: &Theme) -> El {
    let page = state_ref(s);
    if page.dark.replace(Some(k.dark)).is_some_and(|old| old != k.dark) {
        page.hidden.set([false; 4]);
    }
    let legend_row = row().mb(8.0).px(8.0).children(perf_items(page, k, false, true));
    let chart = TimeseriesChart::new(&s.ui, "ts-legend-click", legend_data(page, 13, page.now, k)).viewport(vp(s))
        .x_name("Time (UTC)")
        .height(300.0)
        .enable_legend_selection(true)
        .hidden(page.hidden.get())
        .build(k);
    LayerCard::new("Read latency", col().w_full().gap(8.0).child(legend_row).child(chart), k).build(k)
}

fn demo_loading(s: &crate::State, k: &Theme, bar: bool) -> El {
    let mut chart = TimeseriesChart::new(&s.ui, if bar { "ts-loading-bar" } else { "ts-loading" }, Vec::new()).viewport(vp(s))
        .x_name("Time (UTC)")
        .y_name("Count")
        .loading(true);
    if bar {
        chart = chart.kind(ChartKind::Bar);
    }
    chart.build(k)
}
