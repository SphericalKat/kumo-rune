//! The lines and bars a time series has on screen, and their way to a new place.

use std::cell::RefCell;
use std::rc::Rc;

use rune::Color;

use crate::chart::motion::{
    ENTER_SECONDS, Ease, Key, LEAVE_SECONDS, SETTLE_SECONDS, START_DELAY, Tween, UPDATE_SECONDS, Until,
};

/// ECharts lets a line jump when it would move further than this.
const LONGEST_MOVE: f32 = 3000.0;
/// Straight-line maps from data to points: `x = x[0] + x[1] * time`, and the same for `y`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mapping {
    pub x: [f64; 2],
    pub y: [f64; 2],
}

impl Mapping {
    fn point(self, p: [f64; 2]) -> [f32; 2] {
        [(self.x[0] + self.x[1] * p[0]) as f32, (self.y[0] + self.y[1] * p[1]) as f32]
    }
}

/// A series as ECharts sees it. The unfinished part of a line is a series of its own.
#[derive(Clone)]
pub(crate) struct Strand {
    pub key: Key,
    /// The chart series it belongs to.
    pub series: usize,
    pub color: Color,
    /// Whether it is an unfinished end of the series.
    pub unfinished: bool,
    pub data: Rc<[[f64; 2]]>,
    pub sorted: bool,
}

impl Strand {
    pub(crate) fn new(key: Key, series: usize, color: Color, unfinished: bool, data: Rc<[[f64; 2]]>) -> Strand {
        let sorted = data.windows(2).all(|w| w[0][0] <= w[1][0]);
        Strand { key, series, color, unfinished, data, sorted }
    }

    /// The point at exactly `time`.
    pub(crate) fn at(&self, time: f64) -> Option<[f64; 2]> {
        if self.sorted {
            let i = self.data.partition_point(|point| point[0] < time);
            self.data.get(i).copied().filter(|point| point[0] == time)
        } else {
            self.data.iter().copied().find(|point| point[0] == time)
        }
    }
}

/// A tick by its axis and value, and its place: the exact position, the position of its line, and two edges
/// of the plot.
pub(crate) type Mark = ((bool, u64), [f32; 4]);

/// Where everything goes in one step of a change.
pub(crate) struct Stage {
    pub mapping: Mapping,
    /// The bottom edge of areas.
    pub base: f32,
    pub visible: Vec<bool>,
    pub marks: Vec<Mark>,
    /// The bars of every series as x, base, width and signed height. A line chart has none.
    pub bars: Option<Vec<Vec<[f32; 4]>>>,
}

/// A strand as it looks at one moment.
pub(crate) struct StrandView {
    /// Its place among the strands of the chart.
    pub index: usize,
    pub series: usize,
    pub unfinished: bool,
    pub points: Vec<[f32; 2]>,
    pub base: f32,
    /// The share of the line that shows, from the left.
    pub reveal: f32,
    pub bars: Vec<[f32; 4]>,
}

/// Everything on screen at one moment. Bars that go have a fading colour of their own.
#[derive(Default)]
pub(crate) struct SceneView {
    /// The places of the ticks, in the order of the last stage.
    pub marks: Vec<[f32; 4]>,
    pub strands: Vec<StrandView>,
    pub leaving: Vec<([f32; 4], Color)>,
}

struct Line {
    from: Vec<[f32; 2]>,
    to: Vec<[f32; 2]>,
    /// The mapping behind `to`.
    mapping: Mapping,
    way: Tween<1>,
    base: Tween<1>,
    reveal: Tween<1>,
}

enum Shown {
    Hidden,
    Line(Line),
    Bars(Color, Vec<Tween<4>>),
}

#[derive(Default)]
struct State {
    size: [f32; 2],
    started: Option<f64>,
    marks: Vec<((bool, u64), Tween<4>)>,
    strands: Vec<(Key, Shown)>,
    leaving: Vec<(Tween<4>, Color, Tween<1>)>,
}

/// Remembers what a time series shows, and moves it when its data, its scale or its visible series change.
#[derive(Default)]
pub(crate) struct Scene {
    state: RefCell<State>,
    until: Until,
}

impl Scene {
    /// Whether a series showed in the last build. None when it is not on screen yet.
    pub(crate) fn showed(&self, name: &str) -> Option<bool> {
        let state = self.state.borrow();
        state.strands.iter().find(|(key, _)| key.0 == name).map(|(_, shown)| !matches!(shown, Shown::Hidden))
    }

    /// Moves the chart through `stages` and returns what it looks like at `now`.
    ///
    /// `started` is when the entrance began. Another start plays the entrance again.
    pub(crate) fn set(
        &self,
        strands: &[Strand],
        stages: &[Stage],
        size: [f32; 2],
        started: Option<f64>,
        now: f64,
    ) -> SceneView {
        let mut state = self.state.borrow_mut();
        let resized = state.size != size;
        let settling = started.is_some_and(|started| now - started < SETTLE_SECONDS);
        if state.started != started || (resized && settling) {
            *state = State { started, ..State::default() };
        }
        let fresh = state.strands.is_empty();
        let enter_at = if fresh { started.unwrap_or(f64::INFINITY) } else { now + START_DELAY };
        state.size = size;
        if fresh || resized {
            if let Some(stage) = stages.last() {
                state.apply(strands, stage, enter_at, now);
            }
            if !fresh {
                state.finish();
            }
        } else {
            for stage in stages {
                if state.differs(strands, stage) {
                    state.apply(strands, stage, enter_at, now);
                }
            }
        }
        state.leaving.retain(|(_, _, fade)| fade.end() > now);
        self.until.arm(if started.is_some() { state.end() } else { 0.0 }, now);
        state.view(strands, now)
    }

    /// The strands as they look at `now`.
    pub(crate) fn at(&self, strands: &[Strand], now: f64) -> Vec<StrandView> {
        self.state.borrow().view(strands, now).strands
    }

    pub(crate) fn step(&self, clock: f64) -> bool {
        self.until.step(clock)
    }
}

/// Which of the `old` series each strand continues.
///
/// As in ECharts, a series with an unknown name continues the first one that nothing else continues.
pub(crate) fn continued<'a>(old: impl Iterator<Item = &'a Key>, strands: &[Strand]) -> Vec<Option<usize>> {
    let old: Vec<&Key> = old.collect();
    let mut origins: Vec<Option<usize>> =
        strands.iter().map(|strand| old.iter().position(|key| **key == strand.key)).collect();
    for i in 0..origins.len() {
        if origins[i].is_none() {
            origins[i] = (0..old.len()).find(|j| !origins.contains(&Some(*j)));
        }
    }
    origins
}

impl State {
    fn differs(&self, strands: &[Strand], stage: &Stage) -> bool {
        !self.marks.iter().map(|(id, place)| (*id, place.to())).eq(stage.marks.iter().copied())
            || self.strands.len() != strands.len()
            || self.strands.iter().zip(strands).any(|((key, shown), strand)| {
                *key != strand.key
                    || match shown {
                        Shown::Hidden => stage.visible[strand.series],
                        _ if !stage.visible[strand.series] => true,
                        Shown::Line(line) => {
                            stage.bars.is_some()
                                || line.base.to() != [stage.base]
                                || !line.to.iter().copied().eq(strand.data.iter().map(|p| stage.mapping.point(*p)))
                        }
                        Shown::Bars(_, bars) => stage
                            .bars
                            .as_ref()
                            .is_none_or(|next| !bars.iter().map(Tween::to).eq(next[strand.series].iter().copied())),
                    }
            })
    }

    fn apply(&mut self, strands: &[Strand], stage: &Stage, enter_at: f64, now: f64) {
        self.move_marks(&stage.marks, now);
        let mut old: Vec<Option<(Key, Shown)>> = std::mem::take(&mut self.strands).into_iter().map(Some).collect();
        let origins = continued(old.iter().flatten().map(|old| &old.0), strands);
        for (strand, origin) in strands.iter().zip(origins) {
            let previous = origin.and_then(|j| old[j].take()).map_or(Shown::Hidden, |old| old.1);
            let shown = if !stage.visible[strand.series] {
                self.leave(previous, now);
                Shown::Hidden
            } else if let Some(bars) = &stage.bars {
                Shown::Bars(strand.color, self.move_bars(previous, &bars[strand.series], enter_at, now))
            } else {
                Shown::Line(move_line(previous, strand, stage, enter_at, now))
            };
            self.strands.push((strand.key.clone(), shown));
        }
        for (_, shown) in old.into_iter().flatten() {
            self.leave(shown, now);
        }
    }

    /// A tick whose value was on the axis before moves from its place on screen. Others appear in place.
    fn move_marks(&mut self, marks: &[Mark], now: f64) {
        let old = std::mem::take(&mut self.marks);
        let at = now + START_DELAY;
        let place = |&(id, to): &Mark| match old.iter().find(|old| old.0 == id) {
            Some((_, old)) => (id, Tween::new(old.resume(now), to, at, UPDATE_SECONDS, Ease::CubicInOut)),
            None => (id, Tween::still(to)),
        };
        self.marks = marks.iter().map(place).collect();
    }

    /// Bars grow from their base when they enter. Every bar that stays starts again from where it is.
    fn move_bars(&mut self, previous: Shown, bars: &[[f32; 4]], enter_at: f64, now: f64) -> Vec<Tween<4>> {
        let (color, old) = match previous {
            Shown::Bars(color, old) => (color, old),
            _ => (Color::TRANSPARENT, Vec::new()),
        };
        let at = now + START_DELAY;
        for gone in old.iter().skip(bars.len()) {
            self.fade(*gone, color, now);
        }
        bars.iter()
            .enumerate()
            .map(|(i, &to)| match old.get(i) {
                Some(old) => Tween::new(old.resume(now), to, at, UPDATE_SECONDS, Ease::CubicInOut),
                None => Tween::new([to[0], to[1], to[2], 0.0], to, enter_at, ENTER_SECONDS, Ease::CubicInOut),
            })
            .collect()
    }

    /// Lines go at once, and bars fade.
    fn leave(&mut self, shown: Shown, now: f64) {
        if let Shown::Bars(color, bars) = shown {
            for bar in bars {
                self.fade(bar, color, now);
            }
        }
    }

    fn fade(&mut self, bar: Tween<4>, color: Color, now: f64) {
        let fade = Tween::new([1.0], [0.0], now + START_DELAY, LEAVE_SECONDS, Ease::CubicOut);
        self.leaving.push((bar, color, fade));
    }

    /// Ends all motion at once.
    fn finish(&mut self) {
        self.leaving.clear();
        self.marks.iter_mut().for_each(|(_, place)| *place = Tween::still(place.to()));
        for (_, shown) in &mut self.strands {
            match shown {
                Shown::Hidden => {}
                Shown::Line(line) => {
                    line.way = Tween::still([1.0]);
                    line.base = Tween::still(line.base.to());
                    line.reveal = Tween::still([1.0]);
                }
                Shown::Bars(_, bars) => bars.iter_mut().for_each(|bar| *bar = Tween::still(bar.to())),
            }
        }
    }

    fn end(&self) -> f64 {
        let marks = self.marks.iter().map(|(_, place)| place.end());
        let strands = self.strands.iter().map(|(_, shown)| match shown {
            Shown::Hidden => 0.0,
            Shown::Line(line) => line.way.end().max(line.reveal.end()),
            Shown::Bars(_, bars) => bars.iter().map(Tween::end).fold(0.0, f64::max),
        });
        marks.chain(strands).chain(self.leaving.iter().map(|(_, _, fade)| fade.end())).fold(0.0, f64::max)
    }

    fn view(&self, strands: &[Strand], now: f64) -> SceneView {
        let view = |(index, (strand, (_, shown))): (usize, (&Strand, &(Key, Shown)))| {
            let mut view = StrandView {
                index,
                series: strand.series,
                unfinished: strand.unfinished,
                points: Vec::new(),
                base: 0.0,
                reveal: 0.0,
                bars: Vec::new(),
            };
            match shown {
                Shown::Hidden => return None,
                Shown::Line(line) => {
                    let [t] = line.way.now(now);
                    let mix = |a: f32, b: f32| if t >= 1.0 { b } else { a + (b - a) * t };
                    let between = |(a, b): (&[f32; 2], &[f32; 2])| [mix(a[0], b[0]), mix(a[1], b[1])];
                    view.points = line.from.iter().zip(&line.to).map(between).collect();
                    [view.base] = line.base.now(now);
                    [view.reveal] = line.reveal.now(now);
                }
                Shown::Bars(_, bars) => view.bars = bars.iter().map(|bar| bar.now(now)).collect(),
            }
            Some(view)
        };
        let faded =
            |(bar, color, fade): &(Tween<4>, Color, Tween<1>)| (bar.now(now), color.alpha(color.a * fade.now(now)[0]));
        SceneView {
            marks: self.marks.iter().map(|(_, place)| place.now(now)).collect(),
            strands: strands.iter().zip(&self.strands).enumerate().filter_map(view).collect(),
            leaving: self.leaving.iter().map(faded).collect(),
        }
    }
}

/// A line keeps its points by their place in the data. It starts from where its last move ends, even when that move is
/// not over, and points that are new to it start where the old scale puts them. A line whose points stay goes on.
fn move_line(previous: Shown, strand: &Strand, stage: &Stage, enter_at: f64, now: f64) -> Line {
    let to: Vec<[f32; 2]> = strand.data.iter().map(|p| stage.mapping.point(*p)).collect();
    let Shown::Line(mut line) = previous else {
        return Line {
            from: to.clone(),
            to,
            mapping: stage.mapping,
            way: Tween::still([1.0]),
            base: Tween::still([stage.base]),
            reveal: Tween::new([0.0], [1.0], enter_at, ENTER_SECONDS, Ease::Linear),
        };
    };
    let at = now + START_DELAY;
    if line.reveal.end() > now {
        line.reveal = Tween::new(line.reveal.now(at), [1.0], at, ENTER_SECONDS, Ease::Linear);
    }
    if line.to != to || line.base.to() != [stage.base] {
        let start = |(i, p): (usize, &[f64; 2])| line.to.get(i).copied().unwrap_or_else(|| line.mapping.point(*p));
        let from: Vec<[f32; 2]> = strand.data.iter().enumerate().map(start).collect();
        if longest_move(&from, &to) > LONGEST_MOVE {
            line.way = Tween::still([1.0]);
            line.base = Tween::still([stage.base]);
        } else {
            line.way = Tween::new([0.0], [1.0], at, UPDATE_SECONDS, Ease::CubicInOut);
            line.base = Tween::new(line.base.to(), [stage.base], at, UPDATE_SECONDS, Ease::CubicInOut);
        }
        line.from = from;
        line.to = to;
    }
    line.mapping = stage.mapping;
    line
}

/// How far the sides of the box around the points move.
fn longest_move(from: &[[f32; 2]], to: &[[f32; 2]]) -> f32 {
    let bounds = |points: &[[f32; 2]]| {
        points.iter().fold([f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY], |b, p| {
            [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]
        })
    };
    if from.is_empty() {
        return 0.0;
    }
    bounds(from).iter().zip(bounds(to)).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
}
