use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Live, Phase, StateAccess, Tx, col, el,
    row,
};
use rune_headless::{self as headless, RangeHandle, RangeSliderSpec};

use crate::Theme;
use crate::base::{PRESS_DOWN, PRESS_UP, SHADOW_SM, Size, fade, is_chord, ringed, say};
use crate::type_::{SM, XS, tabular, weight};

const THUMB: f32 = 16.0;

type Change = Rc<dyn Fn(StateAccess<'_>, f32, f32)>;

/// Where a thumb sits when its value is at an end of the track.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThumbAlignment {
    /// The middle of the thumb sits on the end of the track, so half of it hangs past the end.
    Center,
    /// The whole thumb stays on the track. This is the default.
    Edge,
}

/// What happens when you drag a thumb of a range into the other thumb.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThumbCollision {
    /// The thumb you drag pushes the other thumb along. This is the default.
    Push,
    /// The two thumbs trade places, and the thumb under the pointer keeps moving.
    Swap,
    /// The thumb you drag stops at the other thumb.
    None,
}

/// A number, or a range between two numbers, on a track.
///
/// ```
/// # use kumo_rune::{Slider, Theme};
/// let k = Theme::light();
/// let _ = Slider::new("volume", "Volume", 40.0).build(k);
/// ```
pub struct Slider {
    key: String,
    label: String,
    low: Option<f32>,
    high: f32,
    min: f32,
    max: f32,
    step: f32,
    min_steps: f32,
    large_step: f32,
    alignment: ThumbAlignment,
    collision: ThumbCollision,
    width: Option<f32>,
    size: Size,
    disabled: bool,
    format: Rc<dyn Fn(f32) -> String>,
    aria_label: Option<Rc<dyn Fn(usize) -> String>>,
    change: Option<Change>,
    committed: Option<Change>,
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
            min_steps: 0.0,
            large_step: LARGE_STEP,
            alignment: ThumbAlignment::Edge,
            collision: ThumbCollision::Push,
            width: None,
            size: Size::Base,
            disabled: false,
            format: Rc::new(|v| v.to_string()),
            aria_label: None,
            change: None,
            committed: None,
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

    /// The fewest steps that two thumbs of a range keep apart. Zero lets them touch.
    pub fn min_steps_between_values(mut self, steps: f32) -> Self {
        self.min_steps = steps;
        self
    }

    /// The jump that Page Up, Page Down, and Shift with an arrow key make. An arrow key moves by one `step`.
    pub fn large_step(mut self, step: f32) -> Self {
        self.large_step = step;
        self
    }

    /// Where a thumb sits at the ends of the track. `Center` puts the middle of the thumb on the end.
    pub fn thumb_alignment(mut self, alignment: ThumbAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// What a thumb of a range does when you drag it into the other thumb. The default is `Push`.
    pub fn thumb_collision(mut self, collision: ThumbCollision) -> Self {
        self.collision = collision;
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

    /// Runs with the value when someone lets go of a drag or presses a key.
    pub fn on_value_committed<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.committed = Some(Rc::new(move |s, _, high| f(s.downcast::<S>(), high)));
        self
    }

    /// Runs with both values of a [`Slider::range`] when someone lets go of a drag or presses a key.
    pub fn on_range_value_committed<S: 'static>(mut self, f: impl Fn(&mut S, f32, f32) + 'static) -> Self {
        self.committed = Some(Rc::new(move |s, low, high| f(s.downcast::<S>(), low, high)));
        self
    }

    /// Draws the slider.
    pub fn build(self, k: &Theme) -> El {
        let small = matches!(self.size, Size::Xs | Size::Sm);
        let (h, outer, inner, font) = if small { (24.0, 6.0, 4.0, XS) } else { (32.0, 8.0, 6.0, SM) };
        let rail_h = h - 6.0;
        let span = (self.max - self.min).max(f32::EPSILON);
        let frac = |v: f32| ((v - self.min) / span).clamp(0.0, 1.0);
        let centred = self.alignment == ThumbAlignment::Center;
        let (badge, badge_ink) = if self.disabled { (k.fill, k.text_default) } else { (k.contrast, k.text_inverse) };
        let thumb = |v: f32, f: f32, own_group: bool| {
            let grip =
                el().absolute(7.0, rail_h / 4.0).size(2.0, rail_h / 2.0).radius(1.0).fill(fade(k.contrast, 0.25));
            let grip = if self.disabled {
                grip
            } else {
                grip.group_press().press_fill(k.contrast).press_scale(1.15).press_motion(PRESS_DOWN, PRESS_UP)
            };
            let value = say((self.format)(v), weight(tabular(font), 500.0), badge_ink);
            let value = row().px(6.0).radius(4.0).fill(badge).child(value);
            let value = row().pin(Some(-40.0), Some(rail_h + 11.0), Some(-40.0), None).justify_center().child(value);
            let shift = if centred { THUMB / 2.0 } else { f * THUMB };
            let thumb = el()
                .absolute_frac(f, 0.0)
                .offset(-shift, 0.0)
                .offset_motion(Anim::INSTANT)
                .size(THUMB, rail_h)
                .radius(inner)
                .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Grab })
                .child(grip)
                .child(value.inert().a11y_hidden());
            if !self.disabled && own_group { thumb.press_group() } else { thumb }
        };
        // The indicator spans the thumb centres, then extends a full thumb to the right. A centred thumb has no
        // inset, so the indicator starts at the track end and `pad` extends it to the left for a range.
        let indicator = |l: f32, r: f32, pad: f32| {
            if centred {
                return row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).child(
                    row().pin_frac(Some(l), Some(0.0), Some(1.0 - r), Some(0.0)).child(ringed(
                        row().pin(Some(-pad), Some(0.0), Some(-THUMB / 2.0), Some(0.0)).radius(inner).fill(k.overlay),
                        1.0,
                        k.line,
                        SHADOW_SM,
                    )),
                );
            }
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
                let mut rail = row().w_full().h(rail_h).child(indicator(lf, hf, THUMB / 2.0));
                // Where the rail is in the window. A thumb takes its own presses, and measures them from the rail.
                let (place, points) = (Live::new([0.0; 4]), Live::new(0.0));
                let mut drag = None;
                let gap = self.step * self.min_steps;
                let span = Span { min: self.min, max: self.max, gap };
                let (mode, step, large) = (self.collision, self.step, self.large_step);
                let committed = self.committed.clone();
                if let Some(change) = self.change.clone().filter(|_| !self.disabled) {
                    let (b, place, points) = (spec, place.clone(), points.clone());
                    let committed = committed.clone();
                    let handle_keys = [format!("{}-low", self.key), format!("{}-high", self.key)];
                    let name = self.key.clone();
                    let handler = DragHandler::from_erased(move |mut s: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
                        let ([left, _, drawn, _], w) = (place.get(), points.get());
                        let x = (d.window_point()[0] - left) * w / drawn;
                        if w <= THUMB || !x.is_finite() {
                            return;
                        }
                        let on_high = match d.phase {
                            Phase::Down => {
                                let centers = [b.low, b.high].map(|v| centre_x(b.frac(v), w, centred));
                                let last_low = LOW_LAST.with_borrow(|l| l.contains(&in_window(tx, &name)));
                                let (on_high, grab) = grabbed(x, centers, last_low, b.low >= b.max);
                                // A drag keeps one number and one pair, so the number carries both the thumb and
                                // how far from its middle the pointer holds it.
                                d.data = grab.unwrap_or(0.0) + if on_high { HIGH } else { 0.0 };
                                d.data_xy = [b.low, b.high];
                                use_thumb(tx, &name, !on_high);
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
                                if let Some(c) = &committed {
                                    let [low, high] = d.data_xy;
                                    c(s, low, high);
                                }
                                return;
                            }
                        };
                        let grab = if on_high { d.data - HIGH } else { d.data };
                        let f = frac_at(x - grab, w, centred).clamp(0.0, 1.0);
                        let next = b.value_from_frac(f, f64::from(b.min), f64::from(b.max));
                        let (values, index) = collide(mode, d.data_xy, usize::from(on_high), next, span);
                        d.data = grab + if index == 1 { HIGH } else { 0.0 };
                        if d.data_xy != values || d.phase == Phase::Down {
                            d.data_xy = values;
                            change(s.reborrow(), values[0], values[1]);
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
                    .low_handle(thumb(low, lf, true).focus_ring(2.0, 0.0, k.focus))
                    .high_handle(thumb(high, hf, true).focus_ring(2.0, 0.0, k.focus))
                    .container(rail)
                    .disabled(self.disabled);
                if let Some(aria) = aria {
                    slider = slider.low_label(aria(0)).high_label(aria(1));
                }
                if let Some(f) = self.change {
                    let (moved, min, max) = (Rc::clone(&f), self.min, self.max);
                    let (low_key, high_key) = (format!("{}-low", self.key), format!("{}-high", self.key));
                    let committed = committed.clone();
                    keys = Some(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                        if is_chord(ev) {
                            return false;
                        }
                        let index = match tx.focused() {
                            Some(key) if key == low_key.as_str() => 0,
                            Some(key) if key == high_key.as_str() => 1,
                            _ => return false,
                        };
                        // Home and End go to the track end or the neighbour's limit. Other keys move by a step, then
                        // stay on their side of the other thumb. A value that breaks the gap is ignored, as in Base UI.
                        let next = match ev.key {
                            Key::Home => Some(if index == 1 { low + gap } else { min }),
                            Key::End => Some(if index == 0 { high - gap } else { max }),
                            _ => key_move(ev, [low, high][index], min, step, large, true),
                        };
                        let Some(next) = next else { return false };
                        let (values, fits) = if index == 0 {
                            let next = next.clamp(min, max).min(high);
                            ([next, high], high - next >= gap)
                        } else {
                            let next = next.clamp(min, max).max(low);
                            ([low, next], next - low >= gap)
                        };
                        if fits && values != [low, high] {
                            moved(s.reborrow(), values[0], values[1]);
                            if let Some(c) = &committed {
                                c(s, values[0], values[1]);
                            }
                        }
                        tx.focus(if index == 0 { low_key.as_str() } else { high_key.as_str() }, true);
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
                // A press focuses the thumb that lies on top before the drag has chosen one, so only the keyboard counts here.
                let used = |low: bool| {
                    let name = name.clone();
                    BoolHandler::from_erased(move |_, focused, tx| {
                        if !(focused && tx.focus_visible() && use_thumb(tx, &name, low)) {
                            tx.live_only();
                        }
                    })
                };
                low = low.on_focus_change_handler(used(true));
                high = high.on_focus_change_handler(used(false));
                // The view does not know its window. The order only shows in how two rings overlap; the drag asks again.
                if LOW_LAST.with_borrow(|l| l.iter().any(|(_, slider)| *slider == name)) {
                    low = low.paint_order(1);
                }
                let group = group.drawn_rect_and_layout_width_into(&place, &points);
                group.child(low).child(high)
            }
            None => {
                let f = frac(self.high);
                let knob = if centred { 0.0 } else { THUMB };
                let mut slider = headless::Slider::new(self.key.clone(), self.high)
                    .label(self.label.clone())
                    .range(self.min..=self.max)
                    .step(self.step)
                    .knob_size(knob)
                    .value_text((self.format)(self.high))
                    .disabled(self.disabled);
                let mut content = row()
                    .w_full()
                    .h(rail_h)
                    .no_focus_ring()
                    .cursor(Cursor::Default)
                    .child(indicator(0.0, f, 0.0))
                    .child(thumb(self.high, f, false).focus_ring_for(self.key.clone(), 2.0, 0.0, k.focus));
                if !self.disabled {
                    content =
                        content.press_group().on_pressing_change_handler(BoolHandler::from_erased(|_, down, tx| {
                            tx.set_cursor(down.then_some(Cursor::Grabbing));
                            tx.live_only();
                        }));
                }
                if let Some(change) = self.change {
                    let (moved, key) = (Rc::clone(&change), self.key.clone());
                    let (at, min, max, step, large) = (self.high, self.min, self.max, self.step, self.large_step);
                    let committed = self.committed.clone();
                    let committed_on_done = self.committed.clone();
                    keys = Some(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                        let Some(next) = key_move(ev, at, min, step, large, false) else { return false };
                        let next = next.clamp(min, max);
                        moved(s.reborrow(), next, next);
                        if let Some(c) = &committed {
                            c(s, next, next);
                        }
                        tx.focus(key.as_str(), true);
                        true
                    }));
                    slider = slider.on_change_handler(Rc::new(move |mut s, value, done, _| {
                        change(s.reborrow(), value, value);
                        if let (true, Some(c)) = (done, &committed_on_done) {
                            c(s, value, value);
                        }
                    }));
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
    /// The sliders whose low thumb was used last, each with its window. It then paints above the high one and takes the
    /// presses they share.
    static LOW_LAST: RefCell<HashSet<(Option<String>, String)>> = RefCell::default();
}

/// A slider's name together with the window of `tx`.
fn in_window(tx: &Tx, slider: &str) -> (Option<String>, String) {
    (tx.window_key().map(str::to_owned), slider.to_owned())
}

/// Notes the thumb that was used last in the window of `tx`. Returns whether it changed.
fn use_thumb(tx: &Tx, slider: &str, low: bool) -> bool {
    let at = in_window(tx, slider);
    LOW_LAST.with_borrow_mut(|l| if low { l.insert(at) } else { l.remove(&at) })
}

/// The default distance that Page Up, Page Down, and Shift with an arrow key move a value.
const LARGE_STEP: f32 = 10.0;

/// Marks the high thumb in the number a drag keeps. It only has to be larger than any distance within a thumb.
const HIGH: f32 = 100.0;

/// The limits two thumbs of a range keep to: the track ends, and the smallest gap between the thumbs.
#[derive(Clone, Copy)]
struct Span {
    min: f32,
    max: f32,
    gap: f32,
}

/// Clamps `v` into `[lo, hi]`. Unlike `f32::clamp`, it does not panic when `lo` is larger than `hi`.
fn within(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

/// The x position of the middle of a thumb at fraction `f` of a track `w` points wide. An edge-aligned thumb stays
/// inside the track, so its middle moves over the half-thumb at each end.
fn centre_x(f: f32, w: f32, centred: bool) -> f32 {
    if centred { f * w } else { THUMB / 2.0 + f * (w - THUMB) }
}

/// The fraction of the track under x. It inverts [`centre_x`].
fn frac_at(x: f32, w: f32, centred: bool) -> f32 {
    if centred { x / w } else { (x - THUMB / 2.0) / (w - THUMB) }
}

/// Sets the thumb at `index` to `next`. It returns both values, and the index of the thumb that now moves.
fn collide(mode: ThumbCollision, values: [f32; 2], index: usize, next: f32, span: Span) -> ([f32; 2], usize) {
    let Span { min, max, gap } = span;
    let next = within(next, min, max);
    let other = values[1 - index];
    let crosses = if index == 0 { next >= other } else { next <= other };
    match mode {
        ThumbCollision::Push => {
            let mut out = values;
            if index == 0 {
                out[0] = within(next, min, max - gap);
                out[1] = within(values[1], out[0] + gap, max);
            } else {
                out[1] = within(next, min + gap, max);
                out[0] = within(values[0], min, out[1] - gap);
            }
            (out, index)
        }
        ThumbCollision::Swap if crosses && index == 0 => ([other, within(next, other + gap, max)], 1),
        ThumbCollision::Swap if crosses => ([within(next, min, other - gap), other], 0),
        ThumbCollision::Swap | ThumbCollision::None => {
            let mut out = values;
            out[index] = if index == 0 { within(next, min, other - gap) } else { within(next, other + gap, max) };
            (out, index)
        }
    }
}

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

/// Where a key that moves a value by a step, or by the large step, leads from `at`. Arrow keys move by `step` only in a
/// range, where `arrows` is true. Otherwise they leave the key to Rune. Shift turns an arrow into the large step.
fn key_move(ev: &KeyEvent, at: f32, min: f32, step: f32, large: f32, arrows: bool) -> Option<f32> {
    if is_chord(ev) {
        return None;
    }
    let shift = ev.mods.shift;
    let by = match ev.key {
        Key::PageUp => large,
        Key::PageDown => -large,
        Key::Up | Key::Right if shift => large,
        Key::Down | Key::Left if shift => -large,
        Key::Up | Key::Right if arrows => step,
        Key::Down | Key::Left if arrows => -step,
        Key::Home if shift && !arrows => return Some(f32::NEG_INFINITY),
        Key::End if shift && !arrows => return Some(f32::INFINITY),
        _ => return None,
    };
    let snapped = if step > 0.0 { min + ((at - min) / step).round() * step } else { at };
    Some(snapped + by)
}
