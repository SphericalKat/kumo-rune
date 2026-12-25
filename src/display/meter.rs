use rune::{Curve, El, col, el, row};

use crate::Theme;
use crate::base::EASE_OUT;
use crate::base::say;
use crate::type_::{SM, XS, tabular, weight};

/// How much of a limit is used.
pub struct Meter {
    label: String,
    value: f32,
    text: Option<String>,
    show_value: bool,
}

impl Meter {
    /// `value` runs from 0 to 1.
    pub fn new(label: impl Into<String>, value: f32) -> Meter {
        Meter { label: label.into(), value: value.clamp(0.0, 1.0), text: None, show_value: true }
    }

    /// Replaces the percentage, for example "100 / 5,000".
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Hides the percentage beside the label.
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let value = self.text.clone().unwrap_or_else(|| format!("{:.0}%", self.value * 100.0));
        let shown = if self.text.is_some() || self.show_value { Some(value.clone()) } else { None };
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
            .range_value(f64::from(self.value * 100.0), 0.0, 100.0)
            .a11y_value(value)
            .w_full()
            .gap(8.0)
            .child(head)
            .child(track)
    }
}
