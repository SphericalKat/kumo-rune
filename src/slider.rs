use std::cell::Cell;
use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, StateAccess, Tx, col, el, row,
};
use rune_headless::{self as headless, RangeHandle, RangeSliderSpec};

use crate::Theme;
use crate::base::{SHADOW_SM, Size, fade, is_chord, ringed, say};
use crate::type_::{SM, XS, tabular, weight};

const THUMB: f32 = 16.0;

type Change = Rc<dyn Fn(StateAccess<'_>, f32, f32)>;

/// A number, or a range between two numbers, on a track.
pub struct Slider {
    key: String,
    label: String,
    low: Option<f32>,
    high: f32,
    min: f32,
    max: f32,
    step: f32,
    width: Option<f32>,
    size: Size,
    disabled: bool,
    format: Rc<dyn Fn(f32) -> String>,
    aria_label: Option<Rc<dyn Fn(usize) -> String>>,
    change: Option<Change>,
}

impl Slider {
    /// Screen readers read `label`, which also shows above the track.
    pub fn new(key: impl Into<String>, label: impl Into<String>, value: f32) -> Slider {
        Slider {
            key: key.into(),
            label: label.into(),
            low: None,
            high: value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            width: None,
            size: Size::Base,
            disabled: false,
            format: Rc::new(|v| v.to_string()),
            aria_label: None,
            change: None,
        }
    }

    /// A slider with two thumbs.
    pub fn range(key: impl Into<String>, label: impl Into<String>, low: f32, high: f32) -> Slider {
        Slider { low: Some(low), ..Slider::new(key, label, high) }
    }

    /// The ends of the track: 0 and 100 unless you set them.
    pub fn limits(mut self, min: f32, max: f32) -> Self {
        (self.min, self.max) = (min, max);
        self
    }

    /// The distance between values.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Fills the parent's width unless you set one.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// `Size::Sm` is the small track; every other size is the normal one.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Stops dragging and dims the slider.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Writes a value as text, such as a price.
    pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format = Rc::new(f);
        self
    }

    /// The accessible name of each thumb, by index.
    pub fn get_aria_label(mut self, f: impl Fn(usize) -> String + 'static) -> Self {
        self.aria_label = Some(Rc::new(f));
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

    /// Draws the slider.
    pub fn build(self, k: &Theme) -> El {
        let small = matches!(self.size, Size::Xs | Size::Sm);
        let (h, outer, inner, font) = if small { (24.0, 6.0, 4.0, XS) } else { (32.0, 8.0, 6.0, SM) };
        let rail_h = h - 6.0;
        let span = (self.max - self.min).max(f32::EPSILON);
        let frac = |v: f32| ((v - self.min) / span).clamp(0.0, 1.0);
        let (badge, badge_ink) = if self.disabled { (k.fill, k.text_default) } else { (k.contrast, k.text_inverse) };
        let thumb = |v: f32, f: f32| {
            let grip =
                el().absolute(7.0, rail_h / 4.0).size(2.0, rail_h / 2.0).radius(1.0).fill(fade(k.contrast, 0.25));
            let value = say((self.format)(v), weight(tabular(font), 500.0), badge_ink);
            let value = row().px(6.0).radius(4.0).fill(badge).child(value);
            let value = row().pin(Some(-40.0), Some(rail_h + 11.0), Some(-40.0), None).justify_center().child(value);
            el().absolute_frac(f, 0.0)
                .offset(-f * THUMB, 0.0)
                .offset_motion(Anim::INSTANT)
                .size(THUMB, rail_h)
                .radius(inner)
                .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Grab })
                .child(grip)
                .child(value.inert().a11y_hidden())
        };
        // The indicator spans the thumb centres, then extends a full thumb to the right.
        let indicator = |l: f32, r: f32| {
            row().pin(Some(0.0), Some(0.0), Some(THUMB), Some(0.0)).child(
                row().pin_frac(Some(l), Some(0.0), Some(1.0 - r), Some(0.0)).child(ringed(
                    row().pin(Some(0.0), Some(0.0), Some(-THUMB), Some(0.0)).radius(inner).fill(k.overlay),
                    1.0,
                    k.line,
                    SHADOW_SM,
                )),
            )
        };

        let mut root = col().gap(8.0);
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };
        if !self.label.is_empty() {
            root = root.child(say(self.label.clone(), weight(font, 500.0), k.text_default));
        }

        let mut keys = None;
        let control = match self.low {
            Some(low) => {
                let high = self.high;
                let spec = RangeSliderSpec::new(low, high, self.min..=self.max, self.step, 0.0, THUMB, 0.0);
                let (lf, hf) = (frac(spec.low), frac(spec.high));
                let mut rail = row().w_full().h(rail_h).child(indicator(lf, hf));
                if let Some(change) = self.change.clone().filter(|_| !self.disabled) {
                    let b = spec;
                    rail = rail.cursor(Cursor::Default).on_drag_handler(DragHandler::from_erased(
                        move |s: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
                            let (w, x) = (d.w, d.x);
                            if w <= THUMB || !x.is_finite() {
                                return;
                            }
                            let pick = |lo: f32, hi: f32, x: f32| {
                                let low_c = THUMB / 2.0 + b.frac(lo) * (w - THUMB);
                                let high_c = THUMB / 2.0 + b.frac(hi) * (w - THUMB);
                                if (x - low_c).abs() < (x - high_c).abs() {
                                    RangeHandle::Low
                                } else {
                                    RangeHandle::High
                                }
                            };
                            let (handle, lo, hi) = match d.phase {
                                Phase::Down => {
                                    let (lo, hi) = (b.low, b.high);
                                    let handle = pick(lo, hi, x);
                                    d.data = if handle == RangeHandle::Low { 0.0 } else { 1.0 };
                                    d.data_xy = [lo, hi];
                                    (handle, lo, hi)
                                }
                                Phase::Move | Phase::Up => {
                                    let handle = if d.data < 0.5 { RangeHandle::Low } else { RangeHandle::High };
                                    (handle, d.data_xy[0], d.data_xy[1])
                                }
                            };
                            if d.phase == Phase::Up {
                                tx.set_cursor(None);
                                return;
                            }
                            let f = ((x - THUMB / 2.0) / (w - THUMB)).clamp(0.0, 1.0);
                            let (bmin, bmax) = b.bounds(handle, lo, hi);
                            let next = b.value_from_frac(f, bmin, bmax);
                            let (lo, hi) = match handle {
                                RangeHandle::Low => (next, hi),
                                RangeHandle::High => (lo, next),
                            };
                            d.data_xy = [lo, hi];
                            tx.set_cursor(Some(Cursor::Grabbing));
                            change(s, lo, hi);
                        },
                    ));
                }
                let aria = self.aria_label.clone();
                let mut slider = headless::RangeSlider::new(self.key.clone(), low, high)
                    .label(self.label.clone())
                    .range(self.min..=self.max)
                    .step(self.step)
                    .knob_size(THUMB)
                    .low_value_text((self.format)(low))
                    .high_value_text((self.format)(high))
                    .low_handle(thumb(low, lf).focus_ring(2.0, 0.0, k.focus))
                    .high_handle(thumb(high, hf).focus_ring(2.0, 0.0, k.focus))
                    .container(rail)
                    .disabled(self.disabled);
                if let Some(aria) = aria {
                    slider = slider.low_label(aria(0)).high_label(aria(1));
                }
                if let Some(f) = self.change {
                    let (moved, min, max, step) = (Rc::clone(&f), self.min, self.max, self.step);
                    let (low_key, high_key) = (format!("{}-low", self.key), format!("{}-high", self.key));
                    keys = Some(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                        let on_low = tx.focused() == Some(low_key.as_str());
                        if !on_low && tx.focused() != Some(high_key.as_str()) {
                            return false;
                        }
                        let (at, from, to) = if on_low { (low, min, high) } else { (high, low, max) };
                        let Some(next) = large_move(ev, at, min, step) else { return false };
                        let next = next.clamp(from, to);
                        let (low, high) = if on_low { (next, high) } else { (low, next) };
                        moved(s, low, high);
                        tx.focus(if on_low { low_key.as_str() } else { high_key.as_str() }, true);
                        true
                    }));
                    let live = Rc::new(Cell::new((low, high)));
                    slider = slider.on_change_handler(Rc::new(move |s, handle, value, _, _| {
                        let (low, high) = live.get();
                        live.set(if handle == RangeHandle::Low { (value, high) } else { (low, value) });
                        f(s, live.get().0, live.get().1);
                    }));
                }
                slider.build()
            }
            None => {
                let f = frac(self.high);
                let mut slider = headless::Slider::new(self.key.clone(), self.high)
                    .label(self.label.clone())
                    .range(self.min..=self.max)
                    .step(self.step)
                    .knob_size(THUMB)
                    .value_text((self.format)(self.high))
                    .disabled(self.disabled);
                let mut content = row()
                    .w_full()
                    .h(rail_h)
                    .no_focus_ring()
                    .cursor(Cursor::Default)
                    .child(indicator(0.0, f))
                    .child(thumb(self.high, f).focus_ring_for(self.key.clone(), 2.0, 0.0, k.focus));
                if !self.disabled {
                    content = content.on_pressing_change_handler(BoolHandler::from_erased(|_, down, tx| {
                        tx.set_cursor(down.then_some(Cursor::Grabbing));
                    }));
                }
                if let Some(change) = self.change {
                    let (moved, key) = (Rc::clone(&change), self.key.clone());
                    let (at, min, max, step) = (self.high, self.min, self.max, self.step);
                    keys = Some(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                        let Some(next) = large_move(ev, at, min, step) else { return false };
                        let next = next.clamp(min, max);
                        moved(s, next, next);
                        tx.focus(key.as_str(), true);
                        true
                    }));
                    slider = slider.on_change_handler(Rc::new(move |s, value, _, _| change(s, value, value)));
                }
                slider.content(content).build()
            }
        };
        let control = match keys.filter(|_| !self.disabled) {
            Some(keys) => control.chain_on_key_preview_handler(keys),
            None => control,
        };
        let track = ringed(row().w_full().h(h).padding(3.0).radius(outer).fill(k.recessed), 1.0, k.line, &[]);
        let end = |v: f32| say((self.format)(v), tabular(font), k.text_subtle);
        let scale = row().w_full().justify_between().a11y_hidden().child(end(self.min)).child(end(self.max));
        let root = if self.disabled { root.opacity(0.5) } else { root };
        root.child(track.child(control)).child(scale)
    }
}

/// Where a key that takes the large step leads from `at`, before the slider's limits. The large step is 10 whatever the
/// small one is, as in Kumo, and Shift turns an arrow into it.
fn large_move(ev: &KeyEvent, at: f32, min: f32, step: f32) -> Option<f32> {
    const LARGE: f32 = 10.0;
    if is_chord(ev) {
        return None;
    }
    let shift = ev.mods.shift;
    let by = match ev.key {
        Key::PageUp => LARGE,
        Key::PageDown => -LARGE,
        Key::Up | Key::Right if shift => LARGE,
        Key::Down | Key::Left if shift => -LARGE,
        Key::Home if shift => return Some(f32::NEG_INFINITY),
        Key::End if shift => return Some(f32::INFINITY),
        _ => return None,
    };
    let snapped = if step > 0.0 { min + ((at - min) / step).round() * step } else { at };
    Some(snapped + by)
}
