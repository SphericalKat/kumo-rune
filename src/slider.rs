use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Live, Phase, StateAccess, Tx, col, el,
    row,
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
            root = root.child(say(self.label.clone(), weight(font, 500.0), k.text_default).unselectable());
        }

        let mut keys = None;
        let control = match self.low {
            Some(low) => {
                let high = self.high;
                let name = self.key.clone();
                let spec = RangeSliderSpec::new(low, high, self.min..=self.max, self.step, 0.0, THUMB, 0.0);
                let (lf, hf) = (frac(spec.low), frac(spec.high));
                let mut rail = row().w_full().h(rail_h).child(indicator(lf, hf));
                // Where the rail is in the window. A thumb takes its own presses, and measures them from the rail.
                let (place, points) = (Live::new([0.0; 4]), Live::new(0.0));
                let mut drag = None;
                if let Some(change) = self.change.clone().filter(|_| !self.disabled) {
                    let (b, place, points) = (spec, place.clone(), points.clone());
                    let handle_keys = [format!("{}-low", self.key), format!("{}-high", self.key)];
                    let name = self.key.clone();
                    let handler = DragHandler::from_erased(move |s: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
                        let ([left, _, drawn, _], w) = (place.get(), points.get());
                        let x = (d.window_point()[0] - left) * w / drawn;
                        if w <= THUMB || !x.is_finite() {
                            return;
                        }
                        let on_high = match d.phase {
                            Phase::Down => {
                                let centers = [b.low, b.high].map(|v| THUMB / 2.0 + b.frac(v) * (w - THUMB));
                                let last_low = LOW_LAST.with_borrow(|l| l.contains(&name));
                                let (on_high, grab) = grabbed(x, centers, last_low, b.low >= b.max);
                                // A drag keeps one number and one pair, so the number carries both the thumb and
                                // how far from its middle the pointer holds it.
                                d.data = grab.unwrap_or(0.0) + if on_high { HIGH } else { 0.0 };
                                d.data_xy = [b.low, b.high];
                                tx.focus(handle_keys[usize::from(on_high)].as_str(), false);
                                tx.set_cursor(Some(Cursor::Grabbing));
                                if grab.is_some() {
                                    return;
                                }
                                on_high
                            }
                            Phase::Move => d.data > HIGH / 2.0,
                            Phase::Up => {
                                tx.set_cursor(None);
                                return;
                            }
                        };
                        let grab = if on_high { d.data - HIGH } else { d.data };
                        let f = ((x - grab - THUMB / 2.0) / (w - THUMB)).clamp(0.0, 1.0);
                        let next = b.value_from_frac(f, f64::from(b.min), f64::from(b.max));
                        // The thumb that moves pushes the other one along.
                        let [low, high] = d.data_xy;
                        let (low, high) = if on_high { (low.min(next), next) } else { (next, high.max(next)) };
                        if d.data_xy != [low, high] || d.phase == Phase::Down {
                            d.data_xy = [low, high];
                            change(s, low, high);
                        }
                    });
                    rail = rail.cursor(Cursor::Default).on_drag_handler(handler.clone());
                    drag = Some(handler);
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
                let (group, mut low, mut high) = slider.build_parts();
                // Rune's own drag of a thumb stops at the other one.
                if let Some(drag) = drag {
                    (low, high) = (low.on_drag_handler(drag.clone()), high.on_drag_handler(drag));
                }
                let used = |low: bool| {
                    let name = name.clone();
                    BoolHandler::from_erased(move |_, focused, _| {
                        if focused {
                            LOW_LAST.with_borrow_mut(|l| if low { l.insert(name.clone()) } else { l.remove(&name) });
                        }
                    })
                };
                low = low.on_focus_change_handler(used(true));
                high = high.on_focus_change_handler(used(false));
                if LOW_LAST.with_borrow(|l| l.contains(&name)) {
                    low = low.paint_order(1);
                }
                let group = group.drawn_rect_and_layout_width_into(&place, &points);
                group.child(low).child(high)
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
        let track =
            ringed(row().w_full().h(h).padding(3.0).radius(outer).fill(k.recessed), 1.0, k.line, &[]).paint_order(1);
        let end = |v: f32| say((self.format)(v), tabular(font), k.text_subtle);
        let scale = row().w_full().justify_between().a11y_hidden().child(end(self.min)).child(end(self.max));
        let root = if self.disabled { root.opacity(0.5) } else { root };
        root.child(track.child(control)).child(scale)
    }
}

thread_local! {
    /// The sliders whose low thumb was used last. It then paints above the high one and takes the presses they share.
    static LOW_LAST: RefCell<HashSet<String>> = RefCell::default();
}

/// Marks the high thumb in the number a drag keeps. It only has to be larger than any distance within a thumb.
const HIGH: f32 = 100.0;

/// Which of two thumbs a press at `x` takes: the high one or not, and how far from its middle the press is, if it is on
/// the thumb at all. Of two thumbs under the pointer the last used one is on top, but at the end of the track only the
/// low one can still move.
fn grabbed(x: f32, [low, high]: [f32; 2], last_low: bool, at_end: bool) -> (bool, Option<f32>) {
    let on = |center: f32| (x - center).abs() <= THUMB / 2.0;
    let (on_low, on_high) = (on(low), on(high));
    let take_high = match (on_low, on_high) {
        (true, true) => !last_low && !at_end,
        (false, false) => (x - high).abs() <= (x - low).abs(),
        _ => on_high,
    };
    let center = if take_high { high } else { low };
    (take_high, on(center).then_some(x - center))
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
