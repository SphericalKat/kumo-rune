//! Chart motion with ECharts' curves. A track that changes its target starts from the value on screen.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use rune::Color;

/// How long ECharts takes to change between hover states, in seconds.
pub(crate) const STATE_SECONDS: f64 = 0.3;
/// ECharts starts an animation on the frame after the change.
pub(crate) const START_DELAY: f64 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ease {
    CubicOut,
    CubicInOut,
}

impl Ease {
    pub(crate) fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::CubicOut => 1.0 - (1.0 - t).powi(3),
            Ease::CubicInOut if t < 0.5 => 4.0 * t * t * t,
            Ease::CubicInOut => 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0,
        }
    }
}

/// The property of a chart part that a track moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Channel {
    /// How far the colour is lifted, from 0 to 1.
    Lift,
    Opacity,
    Scale,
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
    until: Cell<f64>,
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

    /// Whether the chart must be drawn again at `clock`, including once more after its motion ends.
    pub(crate) fn step(&self, clock: f64) -> bool {
        let until = self.until.get();
        if until <= 0.0 {
            return false;
        }
        if until <= clock {
            self.until.set(0.0);
        }
        true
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
