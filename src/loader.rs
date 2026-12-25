use rune::{Color, Easing, El, Icon, LoopSpec, col, el, icon};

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
}

impl Loader {
    pub fn new() -> Loader {
        Loader { size: 24.0, color: None }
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

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        spinner(self.size, self.color.unwrap_or(k.text_default)).role("status").label("Loading").busy(true)
    }
}

impl Default for Loader {
    fn default() -> Self {
        Self::new()
    }
}

/// A placeholder for one line of text.
pub struct SkeletonLine {
    width: f32,
    period: f64,
    delay: f64,
}

const SHIMMER: [(f32, f32); 3] = [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)];

impl SkeletonLine {
    /// `width` is the share of the parent's width, from 0 to 1.
    pub fn new(width: f32) -> SkeletonLine {
        SkeletonLine { width, period: 1.5, delay: 0.0 }
    }

    /// The seconds one sweep takes and the seconds before the first.
    pub fn timing(mut self, period: f64, delay: f64) -> Self {
        (self.period, self.delay) = (period, delay);
        self
    }

    /// `count` lines with uneven widths and timing, so they look like text.
    pub fn lines(count: usize, k: &Theme) -> El {
        let widths = [0.78, 1.0, 0.58, 0.91, 0.67];
        let periods = [1.65, 1.33, 1.57, 1.42, 1.61];
        let delays = [0.16, 0.13, 0.48, 0.3, 0.05];
        col().w_full().gap(8.0).children(
            (0..count).map(|i| SkeletonLine::new(widths[i % 5]).timing(periods[i % 5], delays[i % 5]).build(k)),
        )
    }

    pub fn build(self, k: &Theme) -> El {
        let (ink, peak) = if k.dark { (Color::WHITE, 0.05) } else { (Color::BLACK, 0.08) };
        let sweep = LoopSpec::slide(self.period, [-1.0, 0.0], [1.0, 0.0]).easing(Easing::EASE_IN_OUT);
        let shine = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .linear_gradient(std::f32::consts::FRAC_PI_2, SHIMMER.map(|(at, a)| (at, ink.alpha(a * peak))))
            .looping(LoopSpec { delay: self.delay, ..sweep });
        el().w_frac(self.width).h(8.0).radius(2.0).clip_rounded(2.0).fill(k.skeleton).a11y_hidden().child(shine)
    }
}

/// A skeleton bar of a fixed size and corner radius.
pub(crate) fn shimmer_line(width: f32, height: f32, radius: f32, k: &Theme) -> El {
    let (ink, peak) = if k.dark { (Color::WHITE, 0.05) } else { (Color::BLACK, 0.08) };
    let sweep = LoopSpec::slide(1.5, [-1.0, 0.0], [1.0, 0.0]).easing(Easing::EASE_IN_OUT);
    let shine = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .linear_gradient(std::f32::consts::FRAC_PI_2, SHIMMER.map(|(at, a)| (at, ink.alpha(a * peak))))
        .looping(sweep);
    el().w(width).h(height).radius(radius).clip_rounded(radius).fill(k.skeleton).a11y_hidden().child(shine)
}
