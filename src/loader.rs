use std::f32::consts::FRAC_PI_2;

use rune::{Color, Easing, El, Icon, LoopSpec, col, el, icon, row};

use crate::Theme;
use crate::base::Size;

static SPINNER: Icon = Icon::svg(
    "kumo_loader",
    r#"<svg viewBox="0 0 24 24" stroke="currentColor"><circle cx="12" cy="12" r="9.5" fill="none" stroke-width="2" stroke-linecap="round"><animateTransform attributeName="transform" type="rotate" from="0 12 12" to="360 12 12" dur="2s" repeatCount="indefinite"/><animate attributeName="stroke-dasharray" values="0 150;42 150;42 150" keyTimes="0;0.5;1" dur="1.5s" repeatCount="indefinite"/><animate attributeName="stroke-dashoffset" values="0;-16;-59" keyTimes="0;0.5;1" dur="1.5s" repeatCount="indefinite"/></circle><circle cx="12" cy="12" r="9.5" fill="none" opacity="0.1" stroke-width="2" stroke-linecap="round"/></svg>"#,
);

pub(crate) fn spinner(size: f32, color: Color) -> El {
    icon(&SPINNER, size).color(color).icon_anim_fps(60.0)
}

/// A turning ring for work without a known end.
pub struct Loader {
    size: f32,
    color: Option<Color>,
    label: Option<String>,
}

impl Loader {
    pub fn new() -> Loader {
        Loader { size: 24.0, color: None, label: None }
    }

    /// An exact size in points.
    pub fn points(mut self, points: f32) -> Self {
        self.size = points;
        self
    }

    /// 16 points for `Sm` and smaller, 24 for `Base`, 32 for `Lg`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Xs | Size::Sm => 16.0,
            Size::Base => 24.0,
            Size::Lg => 32.0,
        };
        self
    }

    /// A size in points.
    pub fn size_points(mut self, points: f32) -> Self {
        self.size = points;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// What screen readers announce. The default is "Loading".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let label = self.label.unwrap_or_else(|| "Loading".into());
        spinner(self.size, self.color.unwrap_or(k.text_default)).role("status").label(label).busy(true)
    }
}

impl Default for Loader {
    fn default() -> Self {
        Self::new()
    }
}

/// How a [`SkeletonLine`] looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonVariant {
    /// A flat bar with a sliding shimmer.
    #[default]
    Default,
    /// A wireframe bar with an outline and strokes that overshoot each corner by 4 points.
    Sketch,
}

/// A placeholder for one line of text.
pub struct SkeletonLine {
    seed: u64,
    min_width: f32,
    max_width: f32,
    min_duration: f64,
    max_duration: f64,
    min_delay: f64,
    max_delay: f64,
    width: Option<f32>,
    width_points: Option<f32>,
    height: f32,
    variant: SkeletonVariant,
    block_height: Option<f32>,
    exact_duration: Option<f64>,
    exact_delay: Option<f64>,
}

impl Default for SkeletonLine {
    fn default() -> Self {
        SkeletonLine {
            seed: 0,
            min_width: 30.0,
            max_width: 100.0,
            min_duration: 1.3,
            max_duration: 1.7,
            min_delay: 0.0,
            max_delay: 0.5,
            width: None,
            width_points: None,
            height: 8.0,
            variant: SkeletonVariant::Default,
            block_height: None,
            exact_duration: None,
            exact_delay: None,
        }
    }
}

impl SkeletonLine {
    pub fn new() -> SkeletonLine {
        SkeletonLine::default()
    }

    /// Picks the width and timing from `seed`. The same seed always gives the same values.
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Picks the width and timing from `key`. The same key always gives the same values.
    pub fn key(mut self, key: &str) -> Self {
        self.seed = key.bytes().fold(0xcbf29ce4846e7b97, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
        self
    }

    pub fn variant(mut self, variant: SkeletonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The smallest width, as a percent of the parent, from 0 to 100.
    pub fn min_width(mut self, percent: f32) -> Self {
        self.min_width = percent;
        self
    }

    /// The largest width, as a percent of the parent, from 0 to 100.
    pub fn max_width(mut self, percent: f32) -> Self {
        self.max_width = percent;
        self
    }

    /// The shortest sweep, in seconds.
    pub fn min_duration(mut self, seconds: f64) -> Self {
        self.min_duration = seconds;
        self
    }

    /// The longest sweep, in seconds.
    pub fn max_duration(mut self, seconds: f64) -> Self {
        self.max_duration = seconds;
        self
    }

    /// The shortest wait before the first sweep, in seconds.
    pub fn min_delay(mut self, seconds: f64) -> Self {
        self.min_delay = seconds;
        self
    }

    /// The longest wait before the first sweep, in seconds.
    pub fn max_delay(mut self, seconds: f64) -> Self {
        self.max_delay = seconds;
        self
    }

    /// A fixed width as a fraction of the parent's width.
    pub fn width(mut self, fraction: f32) -> Self {
        self.width = Some(fraction);
        self
    }

    /// A fixed width in points.
    pub fn width_points(mut self, points: f32) -> Self {
        self.width_points = Some(points);
        self
    }

    /// The line's height in points. The default is 8.
    pub fn height(mut self, points: f32) -> Self {
        self.height = points;
        self
    }

    /// The seconds one sweep takes and the seconds before the first.
    pub fn timing(mut self, period: f64, delay: f64) -> Self {
        self.exact_duration = Some(period);
        self.exact_delay = Some(delay);
        self
    }

    /// Centers the line in a block of this height.
    pub fn block_height(mut self, points: f32) -> Self {
        self.block_height = Some(points);
        self
    }

    /// `count` lines with uneven widths and timing, so they look like text.
    pub fn lines(count: usize, k: &Theme) -> El {
        col().w_full().gap(8.0).children((0..count).map(|i| SkeletonLine::new().seed(i as u64).build(k)))
    }

    pub fn build(self, k: &Theme) -> El {
        let width_percent =
            self.min_width + (sample(self.seed, 1) * f64::from(self.max_width - self.min_width + 1.0)).floor() as f32;
        let duration = self.exact_duration.unwrap_or_else(|| cents(self.min_duration, self.max_duration, self.seed, 2));
        let delay = self.exact_delay.unwrap_or_else(|| cents(self.min_delay, self.max_delay, self.seed, 3));
        let sweep = LoopSpec::slide(duration, [-1.0, 0.0], [1.0, 0.0]).easing(Easing::EASE_IN_OUT);
        let sweep = LoopSpec { delay, ..sweep };
        let with_width = |e: El| match (self.width_points, self.width) {
            (Some(points), _) => e.w(points),
            (None, Some(fraction)) => e.w_frac(fraction),
            (None, None) => e.w_frac(width_percent / 100.0),
        };
        let line = match self.variant {
            SkeletonVariant::Default => {
                let ink = if k.dark { Color::WHITE } else { Color::BLACK };
                let peak = if k.dark { 0.05 } else { 0.08 };
                let shine = el()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .linear_gradient(FRAC_PI_2, [(0.0, ink.alpha(0.0)), (0.5, ink.alpha(peak)), (1.0, ink.alpha(0.0))])
                    .looping(sweep);
                with_width(el())
                    .h(self.height)
                    .radius(2.0)
                    .clip_rounded(2.0)
                    .fill(k.skeleton)
                    .a11y_hidden()
                    .child(shine)
            }
            SkeletonVariant::Sketch => {
                let fill = el()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(8.0)
                    .clip_rounded(8.0)
                    .fill(k.recessed)
                    .child(
                        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .linear_gradient(
                                FRAC_PI_2,
                                [
                                    (0.0, k.contrast.alpha(0.0)),
                                    (0.5, k.contrast.alpha(0.08)),
                                    (1.0, k.contrast.alpha(0.0)),
                                ],
                            )
                            .looping(sweep),
                    );
                with_width(el())
                    .h(self.height)
                    .a11y_hidden()
                    .child(fill)
                    .child(el().pin(Some(-4.0), Some(0.0), Some(-4.0), None).h(1.0).fill(k.fill))
                    .child(el().pin(Some(-4.0), None, Some(-4.0), Some(0.0)).h(1.0).fill(k.fill))
                    .child(el().pin(Some(0.0), Some(-4.0), None, Some(-4.0)).w(1.0).fill(k.fill))
                    .child(el().pin(None, Some(-4.0), Some(0.0), Some(-4.0)).w(1.0).fill(k.fill))
                    .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(8.0).border(1.0, k.interact))
            }
        };
        match self.block_height {
            Some(height) => row().items_center().h(height).child(line),
            None => line,
        }
    }
}

fn cents(min: f64, max: f64, seed: u64, salt: u64) -> f64 {
    let lo = (min * 100.0).round() as i64;
    let hi = (max * 100.0).round() as i64;
    (lo + (sample(seed, salt) * (hi - lo + 1) as f64).floor() as i64) as f64 / 100.0
}

fn sample(seed: u64, salt: u64) -> f64 {
    let z = mix(seed.wrapping_add(salt.wrapping_mul(0x9e3779b97f4a7c15)));
    (z >> 11) as f64 / (1u64 << 53) as f64
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// A skeleton bar of a fixed size and corner radius.
pub(crate) fn shimmer_line(width: f32, height: f32, radius: f32, k: &Theme) -> El {
    let (ink, peak) = if k.dark { (Color::WHITE, 0.05) } else { (Color::BLACK, 0.08) };
    let sweep = LoopSpec::slide(1.5, [-1.0, 0.0], [1.0, 0.0]).easing(Easing::EASE_IN_OUT);
    let shine = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .linear_gradient(FRAC_PI_2, [(0.0, ink.alpha(0.0)), (0.5, ink.alpha(peak)), (1.0, ink.alpha(0.0))])
        .looping(sweep);
    el().w(width).h(height).radius(radius).clip_rounded(radius).fill(k.skeleton).a11y_hidden().child(shine)
}
