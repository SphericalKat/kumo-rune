use rune::{Curve, El, col, el, row};

use crate::Theme;
use crate::base::EASE_OUT;
use crate::base::say;
use crate::type_::{SM, XS, tabular, weight};

/// A bar that shows how much of a limit is used.
///
/// ```
/// # use kumo_rune::{Meter, Theme};
/// let k = Theme::light();
/// let _ = Meter::new("Storage", 0.4).build(k);
/// ```
pub struct Meter {
    label: String,
    value: f32,
    actual: f32,
    min: f32,
    max: f32,
    text: Option<String>,
    a11y_text: Option<String>,
    show_value: bool,
}

impl Meter {
    /// `value` runs from 0 to 1 on the default 0 to 100 range.
    pub fn new(label: impl Into<String>, value: f32) -> Meter {
        let value = value.clamp(0.0, 1.0);
        Meter {
            label: label.into(),
            value,
            actual: value * 100.0,
            min: 0.0,
            max: 100.0,
            text: None,
            a11y_text: None,
            show_value: true,
        }
    }

    /// A meter over an arbitrary range, with Kumo's `value`, `min` and `max`.
    pub fn ranged(label: impl Into<String>, value: f32, min: f32, max: f32) -> Meter {
        let fraction = if max == min {
            if value > min { 1.0 } else { 0.0 }
        } else {
            ((value - min) / (max - min)).clamp(0.0, 1.0)
        };
        let actual = value.clamp(min.min(max), min.max(max));
        Meter { label: label.into(), value: fraction, actual, min, max, text: None, a11y_text: None, show_value: true }
    }

    /// Replaces the percentage shown beside the label, for example "100 / 5,000".
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Replaces the text screen readers announce, apart from the visible text.
    pub fn aria_value_text(mut self, text: impl Into<String>) -> Self {
        self.a11y_text = Some(text.into());
        self
    }

    /// Hides the percentage beside the label.
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Builds the meter.
    pub fn build(self, k: &Theme) -> El {
        let percent = format!("{:.0}%", self.value * 100.0);
        let shown = if self.text.is_some() || self.show_value {
            Some(self.text.clone().unwrap_or_else(|| percent.clone()))
        } else {
            None
        };
        let a11y = self.a11y_text.clone().unwrap_or(percent);
        let head = row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(16.0)
            .child(say(self.label.clone(), XS, k.text_subtle))
            .children(shown.map(|v| say(v, tabular(weight(SM, 500.0)), k.text_default)));
        let fill = el()
            .key("fill")
            .h_full()
            .w_frac(self.value)
            .radius(4.0)
            .fill(k.brand)
            .animated_changes()
            .instant_entrances()
            .frame_motion(Curve::tween_proportional(0.3, EASE_OUT));
        let track = row().w_full().h(8.0).radius(4.0).clip_rounded(4.0).fill(k.fill).child(fill);
        col()
            .role("meter")
            .label(self.label)
            .range_value(f64::from(self.actual), f64::from(self.min), f64::from(self.max))
            .a11y_value(a11y)
            .w_full()
            .gap(8.0)
            .child(head)
            .child(track)
    }
}
