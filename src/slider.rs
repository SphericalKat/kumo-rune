use std::rc::Rc;

use rune::{Cursor, El, StateAccess, col, el, row};
use rune_headless::{self as headless, RangeHandle};

use crate::Theme;
use crate::base::{SHADOW_SM, Size, fade, ringed, say};
use crate::type_::{SM, XS, tabular, weight};

const THUMB: f32 = 16.0;

type Change = Rc<dyn Fn(StateAccess<'_>, f32, f32)>;

/// A number, or a range between two numbers, on a track.
pub struct Slider {
    key: String,
    label: String,
    text: bool,
    low: Option<f32>,
    high: f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    size: Size,
    disabled: bool,
    format: Rc<dyn Fn(f32) -> String>,
    change: Option<Change>,
}

impl Slider {
    /// Screen readers read `label`. Call [`Slider::text`] to also show it.
    pub fn new(key: impl Into<String>, label: impl Into<String>, value: f32) -> Slider {
        Slider {
            key: key.into(),
            label: label.into(),
            text: false,
            low: None,
            high: value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            width: 192.0,
            size: Size::Base,
            disabled: false,
            format: Rc::new(|v| v.to_string()),
            change: None,
        }
    }

    /// A slider with two thumbs.
    pub fn range(key: impl Into<String>, label: impl Into<String>, low: f32, high: f32) -> Slider {
        Slider { low: Some(low), ..Slider::new(key, label, high) }
    }

    /// Shows the label above the track.
    pub fn text(mut self) -> Self {
        self.text = true;
        self
    }

    /// The ends of the track: 0 and 100 unless you set them.
    pub fn limits(mut self, min: f32, max: f32) -> Self {
        (self.min, self.max) = (min, max);
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// 192 points unless you set it.
    pub fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    /// `Size::Sm` is the small track; every other size is the normal one.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Writes a value as text, such as a price.
    pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format = Rc::new(f);
        self
    }

    /// Runs with the value while someone drags or presses an arrow key.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.change = Some(Rc::new(move |s, _, high| f(s.downcast::<S>(), high)));
        self
    }

    /// Runs with both values of a [`Slider::range`].
    pub fn on_range_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, f32) + 'static) -> Self {
        self.change = Some(Rc::new(move |s, low, high| f(s.downcast::<S>(), low, high)));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let small = matches!(self.size, Size::Xs | Size::Sm);
        let (h, outer, inner, font) = if small { (24.0, 6.0, 4.0, XS) } else { (32.0, 8.0, 6.0, SM) };
        let rail_h = h - 6.0;
        let span = (self.max - self.min).max(f32::EPSILON);
        let at = |v: f32| ((v - self.min) / span).clamp(0.0, 1.0) * (self.width - 6.0 - THUMB);
        let (badge, badge_ink) = if self.disabled { (k.fill, k.text_default) } else { (k.contrast, k.text_inverse) };
        let thumb = |v: f32| {
            let grip =
                el().absolute(7.0, rail_h / 4.0).size(2.0, rail_h / 2.0).radius(1.0).fill(fade(k.contrast, 0.25));
            let value = say((self.format)(v), weight(tabular(font), 500.0), badge_ink);
            let value = row().px(6.0).radius(4.0).fill(badge).child(value);
            let value = row().pin(Some(-40.0), Some(rail_h + 11.0), Some(-40.0), None).justify_center().child(value);
            el().absolute(at(v), 0.0)
                .size(THUMB, rail_h)
                .radius(inner)
                .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Grab })
                .child(grip)
                .child(value.inert().a11y_hidden())
        };
        let low = self.low.map_or(0.0, at);
        let filled = el().absolute(low, 0.0).size(at(self.high) - low + THUMB, rail_h).radius(inner).fill(k.overlay);
        let filled = ringed(filled, 1.0, k.line, SHADOW_SM);
        let rail = el().w_full().h(rail_h).child(filled);

        let control = match self.low {
            Some(low) => {
                let high = self.high;
                let mut slider = headless::RangeSlider::new(self.key, low, high)
                    .label(self.label.clone())
                    .range(self.min..=self.max)
                    .step(self.step)
                    .knob_size(THUMB)
                    .fallback_width(self.width - 6.0)
                    .low_value_text((self.format)(low))
                    .high_value_text((self.format)(high))
                    .low_handle(thumb(low).focus_ring(2.0, 0.0, k.focus))
                    .high_handle(thumb(high).focus_ring(2.0, 0.0, k.focus))
                    .container(rail)
                    .disabled(self.disabled);
                if let Some(f) = self.change {
                    let live = Rc::new(std::cell::Cell::new((low, high)));
                    slider = slider.on_change_handler(Rc::new(move |s, handle, value, _, _| {
                        let (low, high) = live.get();
                        live.set(if handle == RangeHandle::Low { (value, high) } else { (low, value) });
                        f(s, live.get().0, live.get().1);
                    }));
                }
                slider.build()
            }
            None => {
                let mut slider = headless::Slider::new(self.key, self.high)
                    .label(self.label.clone())
                    .range(self.min..=self.max)
                    .step(self.step)
                    .knob_size(THUMB)
                    .value_text((self.format)(self.high))
                    .content(rail.radius(inner).focus_ring(2.0, 0.0, k.focus).child(thumb(self.high)))
                    .disabled(self.disabled);
                if let Some(f) = self.change {
                    slider = slider.on_change_handler(Rc::new(move |s, value, _, _| f(s, value, value)));
                }
                slider.build()
            }
        };
        let track = ringed(row().w_full().h(h).padding(3.0).radius(outer).fill(k.recessed), 1.0, k.line, &[]);
        let end = |v: f32| say((self.format)(v), tabular(font), k.text_subtle);
        let scale = row().w_full().justify_between().a11y_hidden().child(end(self.min)).child(end(self.max));
        let e = col()
            .w(self.width)
            .gap(8.0)
            .children(self.text.then(|| say(self.label, weight(font, 500.0), k.text_default).a11y_hidden()))
            .child(scale.mt(h + 8.0))
            .child(track.absolute(0.0, 0.0).child(control));
        if self.disabled { e.layer_opacity(0.5) } else { e }
    }
}
