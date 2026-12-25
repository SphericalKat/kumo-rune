use std::f32::consts::PI;
use std::rc::Rc;

use rune::{Anim, Color, Curve, Easing, El, IconSource, Shadow, TextStyle, Transition, TxHandler, icon, text};

use crate::Theme;

/// The four control heights: 20, 26, 36 and 40 points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    Xs,
    Sm,
    #[default]
    Base,
    Lg,
}

impl Size {
    /// The control height in points.
    pub(crate) const fn points(self) -> f32 {
        match self {
            Size::Xs => 20.0,
            Size::Sm => 26.0,
            Size::Base => 36.0,
            Size::Lg => 40.0,
        }
    }
}

pub(crate) const EASE: Easing = Easing::cubic(0.4, 0.0, 0.2, 1.0);
pub(crate) const EASE_OUT: Easing = Easing::cubic(0.0, 0.0, 0.2, 1.0);
pub(crate) const FAST: f32 = 0.1;
pub(crate) const POPUP: f32 = 0.15;

pub(crate) type Wire = Box<dyn FnOnce(El) -> El>;

pub(crate) const fn drop(y: f32, blur: f32, spread: f32, alpha: f32) -> Shadow {
    Shadow { x: 0.0, y, blur, spread, color: Color { r: 0.0, g: 0.0, b: 0.0, a: alpha }, inset: false }
}

const A10: f32 = 26.0 / 255.0;
pub(crate) const SHADOW_XS: &[Shadow] = &[drop(1.0, 2.0, 0.0, 13.0 / 255.0)];
pub(crate) const SHADOW_SM: &[Shadow] = &[drop(1.0, 3.0, 0.0, A10), drop(1.0, 2.0, -1.0, A10)];
pub(crate) const SHADOW_MD: &[Shadow] = &[drop(4.0, 6.0, -1.0, A10), drop(2.0, 4.0, -2.0, A10)];
pub(crate) const SHADOW_LG: &[Shadow] = &[drop(10.0, 15.0, -3.0, A10), drop(4.0, 6.0, -4.0, A10)];
pub(crate) const SHADOW_DIALOG: &[Shadow] = &[drop(20.0, 25.0, -5.0, 8.0 / 255.0), drop(8.0, 10.0, -6.0, 8.0 / 255.0)];

/// A CSS `box-shadow: 0 0 0 <width> <color>` ring outside the box, over `shadows`.
pub(crate) fn ringed(e: El, width: f32, color: Color, shadows: &[Shadow]) -> El {
    let mut e = e.shadow_outside().box_shadow(Shadow { spread: width, color, ..Shadow::default() });
    for shadow in shadows {
        e = e.box_shadow(*shadow);
    }
    e
}

/// Kumo states change at once; only the parts that say so animate.
pub(crate) fn still(e: El) -> El {
    e.instant_changes().hover_motion_within(Anim::INSTANT, Anim::INSTANT)
}

/// Text placed on the same baseline as a browser.
pub fn say(words: impl Into<String>, style: TextStyle, color: Color) -> El {
    let words: String = words.into();
    text(words).font(style).color(color).offset(0.0, browser_shift(style))
}

/// How far a browser draws a line of text below where Rune does.
///
/// Both round the font's ascent and descent, and round the space above the line down. A browser rounds to whole points,
/// Rune to the pixels of the screen, so the two agree on a 1x screen and can differ by half a point on a 2x screen.
pub(crate) fn browser_shift(style: TextStyle) -> f32 {
    // The ascent and descent of Inter and of Menlo, for a font size of 1.
    let (up, down) = if style.family == rune::Family::Mono { (0.928, 0.236) } else { (0.96875, 0.2412) };
    let baseline = |scale: f32| {
        let (up, down) = ((up * style.size * scale).round(), (down * style.size * scale).round());
        (up + ((style.line_px() * scale - up - down) / 2.0).floor()) / scale
    };
    // Rune rounds the shifted baseline again. Three quarters of the way reaches the right pixel on both screens.
    (baseline(1.0) - baseline(2.0)) * 0.75
}

pub(crate) fn glyph(i: impl Into<IconSource>, size: f32, color: Color) -> El {
    icon(i, size).color(color).a11y_hidden()
}

/// A popup that fades and grows from `scale` over 150 ms, and leaves the same way.
pub(crate) fn popup_motion(e: El, scale: f32) -> El {
    let curve = Curve::tween(POPUP, EASE);
    e.transition(Transition::scale(scale)).transition_motion(curve, curve)
}

/// CSS `linear-gradient(to bottom in oklab, top, bottom)`.
pub(crate) fn oklab_gradient(e: El, top: Color, bottom: Color) -> El {
    let (a, b) = (top.to_oklab(), bottom.to_oklab());
    let stops: [(f32, Color); 9] = std::array::from_fn(|i| {
        let t = i as f32 / 8.0;
        (t, Color::from_oklab(std::array::from_fn(|c| a[c] + (b[c] - a[c]) * t)))
    });
    e.linear_gradient(PI, stops)
}

/// Stops interpolated in OKLab between each pair of `(position, colour)` stops.
pub(crate) fn oklab_stops(stops: &[(f32, Color)]) -> Vec<(f32, Color)> {
    let mut out = Vec::new();
    for pair in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (pair[0], pair[1]);
        let (a, b) = (c0.to_oklab(), c1.to_oklab());
        for i in 0..8 {
            let f = i as f32 / 8.0;
            out.push((t0 + (t1 - t0) * f, Color::from_oklab(std::array::from_fn(|c| a[c] + (b[c] - a[c]) * f))));
        }
    }
    if let Some(&(t, c)) = stops.last() {
        out.push((t, c));
    }
    out
}

/// CSS `color-mix(in oklch, color, white|black <amount>)`: the hue stays, lightness and chroma move.
pub(crate) fn toward(color: Color, lightness: f32, amount: f32) -> Color {
    let [l, a, b, alpha] = color.to_oklab();
    let keep = 1.0 - amount;
    Color::from_oklab_unclamped([l * keep + lightness * amount, a * keep, b * keep, alpha])
}

pub(crate) fn fade(color: Color, amount: f32) -> Color {
    color.alpha(color.a * amount)
}

/// Kumo's keyboard focus ring.
pub(crate) fn focus_ring(e: El, k: &Theme) -> El {
    e.focus_ring(2.0, 0.0, k.brand)
}

/// A callback that takes one value, with the app's state type erased.
pub(crate) type On<T> = Rc<dyn Fn(T) -> TxHandler>;

pub(crate) fn on<S: 'static, T: Clone + 'static>(f: impl Fn(&mut S, T) + 'static) -> On<T> {
    let f = Rc::new(f);
    Rc::new(move |value: T| {
        let f = Rc::clone(&f);
        TxHandler::new(move |s: &mut S, _| f(s, value.clone()))
    })
}

/// Reads one part of the app's state.
pub(crate) type Access<S, T> = Rc<dyn Fn(&mut S) -> &mut T>;

pub(crate) fn wired(e: El, wire: Vec<Wire>) -> El {
    wire.into_iter().fold(e, |e, f| f(e))
}
