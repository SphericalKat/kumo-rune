//! Chart motion with ECharts' curves. A track that changes its target starts from the value on screen.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use rune::Color;

use crate::chart::scene::Strand;

/// How long ECharts takes to change between hover states, in seconds.
pub(crate) const STATE_SECONDS: f64 = 0.3;
/// ECharts starts an animation on the frame after the change.
pub(crate) const START_DELAY: f64 = 1.0 / 60.0;
/// How long ECharts takes to draw a part, to move it to a new place, and to fade it when it goes, in seconds.
pub(crate) const ENTER_SECONDS: f64 = 1.0;
pub(crate) const UPDATE_SECONDS: f64 = 0.5;
pub(crate) const LEAVE_SECONDS: f64 = 0.2;
/// A new size this soon after the start belongs to the first layout, so it does not end the entrance.
pub(crate) const SETTLE_SECONDS: f64 = 0.1;

/// The name of a chart part, and how many earlier parts have the same one.
pub(crate) type Key = (String, usize);

/// Names every part, so that parts are found again after a change of data.
pub(crate) fn keys<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<Key> {
    let mut counts: HashMap<&'a str, usize> = HashMap::new();
    let mut keys: Vec<Key> = Vec::new();
    for name in names {
        let count = counts.entry(name).or_insert(0);
        let earlier = *count;
        *count += 1;
        keys.push((name.to_owned(), earlier));
    }
    keys
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ease {
    Linear,
    CubicOut,
    CubicInOut,
}

impl Ease {
    pub(crate) fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Linear => t,
            Ease::CubicOut => 1.0 - (1.0 - t).powi(3),
            Ease::CubicInOut if t < 0.5 => 4.0 * t * t * t,
            Ease::CubicInOut => 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0,
        }
    }
}

/// Numbers that move together from one place to another.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tween<const N: usize> {
    from: [f32; N],
    to: [f32; N],
    at: f64,
    seconds: f64,
    ease: Ease,
}

impl<const N: usize> Tween<N> {
    pub(crate) fn new(from: [f32; N], to: [f32; N], at: f64, seconds: f64, ease: Ease) -> Tween<N> {
        Tween { from, to, at, seconds, ease }
    }

    /// Numbers that are already at `to`.
    pub(crate) fn still(to: [f32; N]) -> Tween<N> {
        Tween::new(to, to, 0.0, 0.0, Ease::Linear)
    }

    pub(crate) fn to(&self) -> [f32; N] {
        self.to
    }

    pub(crate) fn end(&self) -> f64 {
        self.at + self.seconds
    }

    /// Where the next motion starts after a change at `now`: from the place on screen when it begins, or from the
    /// end of a motion that has not begun, as ECharts does for several changes at once.
    pub(crate) fn resume(&self, now: f64) -> [f32; N] {
        if self.at > now { self.to } else { self.now(now + START_DELAY) }
    }

    pub(crate) fn now(&self, now: f64) -> [f32; N] {
        if now >= self.end() {
            return self.to;
        }
        let t = self.ease.at(((now - self.at) / self.seconds) as f32);
        std::array::from_fn(|i| self.from[i] + (self.to[i] - self.from[i]) * t)
    }
}

/// When a chart's motion ends.
#[derive(Default)]
pub(crate) struct Until(Cell<f64>);

impl Until {
    pub(crate) fn set(&self, clock: f64) {
        self.0.set(clock);
    }

    /// Arms `until` when it is still in the future. An elapsed deadline is cleared so the final frame already being
    /// built does not request another poll.
    pub(crate) fn arm(&self, until: f64, now: f64) {
        self.0.set(if until > now { until } else { 0.0 });
    }

    /// Whether the chart must be drawn again at `clock`, including once more after its motion ends.
    pub(crate) fn step(&self, clock: f64) -> bool {
        let until = self.0.get();
        if until > 0.0 && until <= clock {
            self.0.set(0.0);
        }
        until > 0.0
    }
}

/// The property of a chart part that a track moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Channel {
    /// How far the colour is lifted, from 0 to 1.
    Lift,
    AreaLift,
    Opacity,
}

#[derive(Clone, Copy, Debug)]
struct Track {
    from: f32,
    to: f32,
    at: f64,
}

impl Track {
    fn value(self, now: f64) -> f32 {
        let t = Ease::CubicOut.at(((now - self.at) / STATE_SECONDS) as f32);
        self.from + (self.to - self.from) * t
    }
}

/// The hover-state tracks of one chart, by property and part.
#[derive(Default)]
pub(crate) struct Motion {
    tracks: RefCell<HashMap<(Channel, usize), Track>>,
    until: Until,
    parts: Cell<usize>,
}

impl Motion {
    /// Forgets every state when the chart shows a different number of parts.
    pub(crate) fn fit(&self, parts: usize) {
        if self.parts.replace(parts) != parts {
            self.clear();
        }
    }

    /// Moves a part's property towards `to` and returns its value at `now`.
    /// The first call for a part lands at once.
    pub(crate) fn state(&self, channel: Channel, part: usize, to: f32, now: f64) -> f32 {
        let mut tracks = self.tracks.borrow_mut();
        let track = tracks.entry((channel, part)).or_insert(Track { from: to, to, at: now });
        if track.to != to {
            let at = now + START_DELAY;
            *track = Track { from: track.value(now), to, at };
            self.until.set(at + STATE_SECONDS);
        }
        track.value(now)
    }

    /// Forgets every state, so the next one lands at once.
    pub(crate) fn clear(&self) {
        self.tracks.borrow_mut().clear();
        self.until.set(0.0);
    }

    pub(crate) fn step(&self, clock: f64) -> bool {
        self.until.step(clock)
    }
}

/// How the pointer makes a series look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Glow {
    #[default]
    Plain,
    Lifted,
    Faded,
}

/// The part of a series under the pointer. A dot goes by its time, and a bar by its place in the data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Part {
    Line,
    Area,
    Dot(u64),
    Bar(usize),
}

/// The looks of the series of a time series, as ECharts arrives at them.
///
/// Both the time under the pointer and the part under it set them, and the last one to change wins.
#[derive(Default)]
pub(crate) struct Glows {
    /// The part under the pointer. It stays when the pointer leaves the chart, so coming straight back to the same part
    /// is no change.
    at: Option<(usize, Part)>,
    time: Option<f64>,
    /// Each series: its line or bars, its area, and its dot.
    looks: Vec<[Glow; 3]>,
}

impl Glows {
    pub(crate) fn at(&self) -> Option<(usize, Part)> {
        self.at
    }

    pub(crate) fn time(&self) -> Option<f64> {
        self.time
    }

    /// How the line or bars, the area and the dot of series `index` look.
    pub(crate) fn look(&self, index: usize) -> [Glow; 3] {
        self.looks.get(index).copied().unwrap_or_default()
    }

    /// Moves the pointer to `at` and `time`. `strands` says which series have a point at a time.
    /// Returns whether the highlighted part or time changed.
    pub(crate) fn go(&mut self, at: Option<(usize, Part)>, time: Option<f64>, strands: &[Strand]) -> bool {
        let changed = self.at != at || self.time != time;
        self.looks.resize(strands.len(), [Glow::Plain; 3]);
        let crossed = self.at != at;
        if let Some((index, part)) = self.at.filter(|_| crossed) {
            for look in self.looks.iter_mut().flatten().filter(|look| **look == Glow::Faded) {
                *look = Glow::Plain;
            }
            self.touch(index, part, Glow::Plain);
        }
        if self.time != time {
            let has = |strand: &Strand, time: Option<f64>| time.is_some_and(|time| strand.at(time).is_some());
            for (look, strand) in self.looks.iter_mut().zip(strands) {
                if has(strand, time) {
                    *look = [Glow::Lifted; 3];
                } else if has(strand, self.time) {
                    *look = [Glow::Plain; 3];
                }
            }
            self.time = time;
        }
        if let Some((index, part)) = at.filter(|_| crossed) {
            for (other, look) in self.looks.iter_mut().enumerate() {
                if other != index {
                    *look = [Glow::Faded; 3];
                }
            }
            self.touch(index, part, Glow::Lifted);
        }
        self.at = at;
        changed
    }

    /// The pointer leaves the chart. Returns whether any highlight state was cleared.
    pub(crate) fn leave(&mut self) -> bool {
        let had = self.time.is_some() || !self.looks.is_empty();
        self.time = None;
        self.looks.clear();
        had
    }

    /// Bars follow the time alone.
    fn touch(&mut self, index: usize, part: Part, glow: Glow) {
        if let Some([line, area, dot]) = self.looks.get_mut(index) {
            match part {
                Part::Line => *line = glow,
                Part::Area => *area = glow,
                Part::Dot(_) => *dot = glow,
                Part::Bar(_) => {}
            }
        }
    }
}

/// ECharts' hover colour: each channel 10% brighter, cut to a whole number.
pub(crate) fn lift(color: Color, amount: f32) -> Color {
    if amount <= 0.0 {
        return color;
    }
    let up = |linear: f32| {
        let encoded = if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };
        let c = (encoded * 255.0).round();
        let lifted = (c * 1.1).floor().min(255.0);
        (c + (lifted - c) * amount).floor() as u8
    };
    Color::srgb_u8(up(color.r), up(color.g), up(color.b)).alpha(color.a)
}
