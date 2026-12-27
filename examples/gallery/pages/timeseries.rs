use std::cell::Cell;
use rune::time::{UNIX_EPOCH, system_now};

use kumo_rune::{
    ChartKind, ChartLegend, ChartPalette, ChartTheme, FollowCursor, LayerCard, MarkerLineStyle, Select, SelectState,
    Semantic, Theme, TimeseriesChart, TimeseriesData, TimeseriesMarker, TimeseriesThreshold,
};
use rune::{Color, El, LocalTime, ScrollSpec, col, el, row};

use super::Demos;

pub struct State {
    // code: Basic Line Chart | Discrete Count Data | Reference Markers | Thresholds | Custom Timestamp and Value Formats | Gradient Fill | Incomplete Data | Time Range Selection | Tooltip footer | Tooltip Cursor Tracking | Tooltip Boundary | Bar Chart | Legend Highlight | Legend Click
    now: f64,
    // end
    // code: Tooltip Cursor Tracking
    follow: SelectState,
    follow_x: bool,
    // end
    // code: Legend Highlight
    hovered: Option<String>,
    // end
    /// The colour scheme of the last view. As on Kumo's page, another one empties the legend selection.
    // code: Legend Click
    theme: Cell<Option<(bool, Color, Color, ChartTheme)>>,
    hidden: Cell<[bool; 4]>,
    // end
    // code: Time Range Selection
    range: Option<(f64, f64)>,
    // end
    data: Vec<Vec<Vec<[f64; 2]>>>,
}

impl Default for State {
    fn default() -> State {
        let (now, data) = load_data();
        let state = State {
            now: system_now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64),
            data: Vec::new(),
            follow: SelectState::new(),
            follow_x: false,
            hovered: None,
            hidden: Cell::new([false; 4]),
            theme: Cell::new(None),
            range: None,
        };
        // A capture can bring its own time and data.
        State { now: now.unwrap_or(state.now), data, ..state }
    }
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

/// The series that a capture put in for a demo, if there is one.
fn captured(s: &crate::State, demo: usize, series: usize) -> Option<Vec<[f64; 2]>> {
    s.pages.timeseries.data.get(demo)?.get(series).filter(|d| !d.is_empty()).cloned()
}

#[allow(clippy::too_many_arguments)]
fn data_for(
    s: &crate::State,
    demo: usize,
    series: usize,
    now: f64,
    seed: f64,
    points: usize,
    step_ms: f64,
    scale: f64,
) -> Vec<[f64; 2]> {
    if let Some(data) = captured(s, demo, series) {
        return data;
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

fn vp(s: &crate::State) -> [f32; 2] {
    let (w, h) = s.window.get();
    [w, h]
}

// code: Custom Timestamp and Value Formats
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
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let shown = |i: usize| s.demo.is_none() || s.demo == Some(i);

    let basic = if shown(0) {
        // code: Basic Line Chart
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let data = vec![
            TimeseriesData::new("Requests", neutral, data_for(s, 0, 0, now, 0.0, 50, 60_000.0, 1.0)),
            TimeseriesData::new("Errors", attention, data_for(s, 0, 1, now, 1.0, 50, 60_000.0, 0.3)),
        ];
        TimeseriesChart::new(&s.ui, "ts-basic", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Count")
            .build(k)
        // end
    } else {
        el()
    };

    let discrete = if shown(1) {
        // code: Discrete Count Data
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let values = [0.0, 1.0, 3.0, 2.0, 5.0, 4.0, 7.0, 3.0, 6.0, 2.0, 4.0, 1.0];
        let generated: Vec<[f64; 2]> = values
            .iter()
            .enumerate()
            .map(|(i, v)| [now - (values.len() - i - 1) as f64 * 60_000.0, *v])
            .collect();
        let data = vec![TimeseriesData::new("Requests", neutral, captured(s, 1, 0).unwrap_or(generated))];
        TimeseriesChart::new(&s.ui, "ts-integer", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Requests")
            .y_min_interval(1.0)
            .build(k)
        // end
    } else {
        el()
    };

    let markers = if shown(2) {
        // code: Reference Markers
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let data = vec![
            TimeseriesData::new("Requests", neutral, data_for(s, 2, 0, now, 0.0, 50, 60_000.0, 1.0)),
            TimeseriesData::new("Errors", attention, data_for(s, 2, 1, now, 1.0, 50, 60_000.0, 0.3)),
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
        TimeseriesChart::new(&s.ui, "ts-markers", data)
            .viewport(vp(s))
            .markers(markers)
            .x_name("Time (UTC)")
            .y_name("Count")
            .build(k)
        // end
    } else {
        el()
    };

    let thresholds = if shown(3) {
        // code: Thresholds
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let data = vec![TimeseriesData::new("Memory used", neutral, data_for(s, 3, 0, now, 0.0, 50, 60_000.0, 1.0))];
        TimeseriesChart::new(&s.ui, "ts-thresholds", data)
            .viewport(vp(s))
            .thresholds([TimeseriesThreshold::new(55.0, attention).label("Memory limit")])
            .x_name("Time (UTC)")
            .y_name("Memory (MB)")
            .build(k)
        // end
    } else {
        el()
    };

    let custom = if shown(4) {
        // code: Custom Timestamp and Value Formats
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let data = vec![TimeseriesData::new("Requests", neutral, data_for(s, 4, 0, now, 0.0, 50, 60_000.0, 1000.0))];
        TimeseriesChart::new(&s.ui, "ts-custom", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Requests")
            .x_tick_format(utc_hm)
            .y_tick_format(|v| if v >= 1000.0 { format!("{}k", js_num(v / 1000.0)) } else { js_num(v) })
            .tooltip_value_format(|v| format!("{:.1}k requests", v / 1000.0))
            .tooltip_timestamp_format(utc_medium)
            .build(k)
        // end
    } else {
        el()
    };

    let gradient = if shown(5) {
        // code: Gradient Fill
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let data = vec![
            TimeseriesData::new("Requests", neutral, data_for(s, 5, 0, now, 0.0, 50, 60_000.0, 1.0)),
            TimeseriesData::new("Errors", attention, data_for(s, 5, 1, now, 1.0, 50, 60_000.0, 0.3)),
        ];
        TimeseriesChart::new(&s.ui, "ts-gradient", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Count")
            .gradient(true)
            .build(k)
        // end
    } else {
        el()
    };

    let incomplete = if shown(6) {
        // code: Incomplete Data
        let now = s.pages.timeseries.now;
        let cat0 = ChartPalette::color(0, k);
        let points = data_for(s, 6, 0, now, 0.0, 50, 60_000.0, 1.0);
        let at = points.get(points.len().saturating_sub(5)).map_or(now, |p| p[0]);
        let data = vec![TimeseriesData::new("Bandwidth", cat0, points)];
        TimeseriesChart::new(&s.ui, "ts-incomplete", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Mbps")
            .incomplete_after(at)
            .build(k)
        // end
    } else {
        el()
    };

    let range = if shown(7) {
        // code: Time Range Selection
        let now = s.pages.timeseries.now;
        let cat0 = ChartPalette::color(0, k);
        let data = vec![TimeseriesData::new("CPU Usage", cat0, data_for(s, 7, 0, now, 0.0, 50, 60_000.0, 1.0))];
        TimeseriesChart::new(&s.ui, "ts-range", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("%")
            .on_time_range_change(|s: &mut crate::State, from, to| s.pages.timeseries.range = Some((from, to)))
            .build(k)
        // end
    } else {
        el()
    };

    let example = if shown(8) {
        // code: Tooltip footer
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let warning = ChartPalette::semantic(Semantic::Warning, k);
        let data = vec![
            TimeseriesData::new("P99", attention, data_for(s, 8, 0, now, 3.0, 30, 60_000.0, 1.0)),
            TimeseriesData::new("P95", warning, data_for(s, 8, 1, now, 2.0, 30, 60_000.0, 0.6)),
            TimeseriesData::new("P75", neutral, data_for(s, 8, 2, now, 1.0, 30, 60_000.0, 0.4)),
            TimeseriesData::new("P50", neutral, data_for(s, 8, 3, now, 0.0, 30, 60_000.0, 0.2)),
        ];
        let legend = [
            ChartLegend::large("P99", attention, "124").unit("ms").build(k).border_sides([0.0, 1.0, 0.0, 0.0], k.hairline),
            ChartLegend::large("P95", warning, "76").unit("ms").build(k).border_sides([0.0, 1.0, 0.0, 0.0], k.hairline),
            ChartLegend::large("P75", neutral, "32").unit("ms").build(k).border_sides([0.0, 1.0, 0.0, 0.0], k.hairline),
            ChartLegend::large("P50", neutral, "10").unit("ms").build(k),
        ];
        let legend_row = row().mb(8.0).gap(16.0).px(8.0).children(legend);
        let chart = TimeseriesChart::new(&s.ui, "ts-example", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .height(300.0)
            .tooltip_footer("Percentiles use a five-minute rolling window.")
            .build(k);
        LayerCard::new("Read latency", col().w_full().gap(8.0).child(legend_row).child(chart), k).build(k)
        // end
    } else {
        el()
    };

    let follow = if shown(9) {
        // code: Tooltip Cursor Tracking
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let data = vec![
            TimeseriesData::new("P99", attention, data_for(s, 9, 0, now, 0.0, 50, 60_000.0, 1.0)),
            TimeseriesData::new("P50", neutral, data_for(s, 9, 1, now, 1.0, 50, 60_000.0, 0.4)),
        ];
        let select = Select::new(&s.ui, "ts-follow", &s.pages.timeseries.follow, |s: &mut crate::State| {
            &mut s.pages.timeseries.follow
        })
        .label("Tooltip follow cursor")
        .option("both", "Both axes")
        .option("x", "X-axis only")
        .current(Some(if s.pages.timeseries.follow_x { "x" } else { "both" }))
        .width(if s.pages.timeseries.follow_x { 120.0 } else { 111.0 })
        .on_change(|s: &mut crate::State, id| s.pages.timeseries.follow_x = id == "x")
        .build(k, layer);
        let chart = TimeseriesChart::new(&s.ui, "ts-follow-chart", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Latency (ms)")
            .tooltip_follow_cursor(if s.pages.timeseries.follow_x { FollowCursor::X } else { FollowCursor::Both })
            .build(k);
        col().w_full().gap(16.0).child(select).child(chart)
        // end
    } else {
        el()
    };

    let boundary = if shown(10) {
        // code: Tooltip Boundary
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let data = vec![
            TimeseriesData::new("Requests", neutral, data_for(s, 10, 0, now, 0.0, 50, 60_000.0, 1.0)),
            TimeseriesData::new("Errors", attention, data_for(s, 10, 1, now, 1.0, 50, 60_000.0, 0.3)),
        ];
        let chart = TimeseriesChart::new(&s.ui, "ts-boundary", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Count")
            .height(280.0)
            .tooltip_boundary([-1.0, -1.0, 641.0, 300.0])
            .build(k);
        el().w_full()
            .h(300.0)
            .radius(8.0)
            .border(1.0, k.line)
            .padding(1.0)
            .scroll(ScrollSpec::default())
            .child(chart)
        // end
    } else {
        el()
    };

    let bar = if shown(11) {
        // code: Bar Chart
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let data = vec![
            TimeseriesData::new(
                "Requests where age > 10",
                neutral,
                data_for(s, 11, 0, now, 0.0, 20, 3_600_000.0, 1.0),
            ),
            TimeseriesData::new("Errors", attention, data_for(s, 11, 1, now, 1.0, 20, 3_600_000.0, 0.3)),
        ];
        TimeseriesChart::new(&s.ui, "ts-bar", data)
            .viewport(vp(s))
            .kind(ChartKind::Bar)
            .x_name("Time (UTC)")
            .y_name("Count")
            .tooltip_value_format(|r| format!("{r:.2}"))
            .build(k)
        // end
    } else {
        el()
    };

    let highlight = if shown(12) {
        // code: Legend Highlight
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let warning = ChartPalette::semantic(Semantic::Warning, k);
        let colors = [attention, warning, neutral, neutral];
        let names = ["P99", "P95", "P75", "P50"];
        let values = ["124", "76", "32", "10"];
        let data = vec![
            TimeseriesData::new("P99", attention, data_for(s, 12, 0, now, 3.0, 30, 60_000.0, 1.0)),
            TimeseriesData::new("P95", warning, data_for(s, 12, 1, now, 2.0, 30, 60_000.0, 0.8)),
            TimeseriesData::new("P75", neutral, data_for(s, 12, 2, now, 1.0, 30, 60_000.0, 0.6)),
            TimeseriesData::new("P50", neutral, data_for(s, 12, 3, now, 0.0, 30, 60_000.0, 0.4)),
        ];
        let items: Vec<El> = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let name = *name;
                let mut item = ChartLegend::large(name, colors[i], values[i])
                    .unit("ms")
                    .inactive(s.pages.timeseries.hovered.as_deref().is_some_and(|h| h != name))
                    .on_hover_change(move |s: &mut crate::State, on| {
                        if on {
                            s.pages.timeseries.hovered = Some(name.to_owned());
                        } else if s.pages.timeseries.hovered.as_deref() == Some(name) {
                            s.pages.timeseries.hovered = None;
                        }
                    })
                    .build(k);
                if i > 0 {
                    item = item.pl(16.0);
                }
                if i < 3 {
                    item = item.border_sides([0.0, 1.0, 0.0, 0.0], k.line);
                }
                item
            })
            .collect();
        let legend_row = row().mb(8.0).px(8.0).children(items);
        let chart = TimeseriesChart::new(&s.ui, "ts-legend-highlight", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .height(300.0)
            .highlight(s.pages.timeseries.hovered.as_deref())
            .build(k);
        LayerCard::new("Read latency", col().w_full().gap(8.0).child(legend_row).child(chart), k).build(k)
        // end
    } else {
        el()
    };

    let click = if shown(13) {
        // code: Legend Click
        let stamp = (k.dark, k.canvas, k.brand, k.chart);
        if s.pages.timeseries.theme.replace(Some(stamp)).is_some_and(|old| old != stamp) {
            s.pages.timeseries.hidden.set([false; 4]);
        }
        let now = s.pages.timeseries.now;
        let neutral = ChartPalette::semantic(Semantic::Neutral, k);
        let attention = ChartPalette::semantic(Semantic::Attention, k);
        let warning = ChartPalette::semantic(Semantic::Warning, k);
        let colors = [attention, warning, neutral, neutral];
        let names = ["P99", "P95", "P75", "P50"];
        let values = ["124", "76", "32", "10"];
        let data = vec![
            TimeseriesData::new("P99", attention, data_for(s, 13, 0, now, 3.0, 30, 60_000.0, 1.0)),
            TimeseriesData::new("P95", warning, data_for(s, 13, 1, now, 2.0, 30, 60_000.0, 0.8)),
            TimeseriesData::new("P75", neutral, data_for(s, 13, 2, now, 1.0, 30, 60_000.0, 0.6)),
            TimeseriesData::new("P50", neutral, data_for(s, 13, 3, now, 0.0, 30, 60_000.0, 0.4)),
        ];
        let items: Vec<El> = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let mut item = ChartLegend::large(*name, colors[i], values[i])
                    .unit("ms")
                    .inactive(s.pages.timeseries.hidden.get()[i])
                    .on_press(move |s: &mut crate::State| {
                        let mut hidden = s.pages.timeseries.hidden.get();
                        let is_isolated = (0..4).all(|j| if j == i { !hidden[j] } else { hidden[j] });
                        for (j, value) in hidden.iter_mut().enumerate() {
                            *value = !is_isolated && j != i;
                        }
                        s.pages.timeseries.hidden.set(hidden);
                    })
                    .build(k);
                if i > 0 {
                    item = item.pl(16.0);
                }
                if i < 3 {
                    item = item.border_sides([0.0, 1.0, 0.0, 0.0], k.line);
                }
                item
            })
            .collect();
        let legend_row = row().mb(8.0).px(8.0).children(items);
        let chart = TimeseriesChart::new(&s.ui, "ts-legend-click", data)
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .height(300.0)
            .hidden(s.pages.timeseries.hidden.get())
            .build(k);
        LayerCard::new("Read latency", col().w_full().gap(8.0).child(legend_row).child(chart), k).build(k)
        // end
    } else {
        el()
    };

    let loading = if shown(14) {
        // code: Loading State (Line)
        TimeseriesChart::new(&s.ui, "ts-loading", Vec::new())
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Count")
            .loading(true)
            .build(k)
        // end
    } else {
        el()
    };

    let loading_bar = if shown(15) {
        // code: Loading State (Bar)
        TimeseriesChart::new(&s.ui, "ts-loading-bar", Vec::new())
            .viewport(vp(s))
            .x_name("Time (UTC)")
            .y_name("Count")
            .loading(true)
            .kind(ChartKind::Bar)
            .build(k)
        // end
    } else {
        el()
    };

    vec![
        ("Basic Line Chart", basic),
        ("Discrete Count Data", discrete),
        ("Reference Markers", markers),
        ("Thresholds", thresholds),
        ("Custom Timestamp and Value Formats", custom),
        ("Gradient Fill", gradient),
        ("Incomplete Data", incomplete),
        ("Time Range Selection", range),
        ("Tooltip footer", example),
        ("Tooltip Cursor Tracking", follow),
        ("Tooltip Boundary", boundary),
        ("Bar Chart", bar),
        ("Legend Highlight", highlight),
        ("Legend Click", click),
        ("Loading State (Line)", loading),
        ("Loading State (Bar)", loading_bar),
    ]
}
