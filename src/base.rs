use std::cell::{Cell, RefCell};
use std::f32::consts::PI;
use std::rc::Rc;

use rune::live::{Bound, Property};
use rune::{
    Anim, AnimExt, AnyPressHandler, BoolHandler, Color, Cursor, Curve, Easing, El, IconSource, KeyEvent, KeyHandler,
    Live, Pick, PointerButton, PointerHandler, ScrollPos, SelectionStyle, Shadow, Spring, StateAccess, TextStyle,
    Transition, Tx, TxHandler, el, icon, row, text,
};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use crate::Theme;

/// Where a popup or menu points: another element by key, or a rectangle in window points.
///
/// ```
/// # use kumo_rune::Anchor;
/// let by_key: Anchor = "add-button".into();
/// let by_rect: Anchor = [20.0, 40.0, 120.0, 36.0].into();
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum Anchor {
    /// The element with this key, such as a button elsewhere in the window.
    Key(String),
    /// A rect in window points, as `[x, y, width, height]`.
    Rect([f32; 4]),
}

impl From<&str> for Anchor {
    fn from(key: &str) -> Self {
        Anchor::Key(key.to_owned())
    }
}

impl From<String> for Anchor {
    fn from(key: String) -> Self {
        Anchor::Key(key)
    }
}

impl From<[f32; 4]> for Anchor {
    fn from(rect: [f32; 4]) -> Self {
        Anchor::Rect(rect)
    }
}

/// What an open dialog or popup allows outside itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modality {
    /// Nothing outside reacts, and Tab stays inside.
    Modal,
    /// The page outside keeps working, and Tab leaves the popup.
    NonModal,
    /// The page outside reacts to the pointer, but Tab stays inside.
    TrapFocus,
}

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
/// A part inside an element with `animated_changes`. Its own size and colours land at once.
///
/// Rune passes `animated_changes` on to everything inside, so without this the part springs to its size
/// while the element around it moves.
pub(crate) fn landed(e: El) -> El {
    e.instant_changes().frame_motion(Anim::INSTANT)
}

/// Chrome's smooth scroll. It lasts `sqrt(distance in device pixels) / 60` seconds.
const SCROLL: Easing = Easing::cubic(0.4, 0.0, 0.0, 1.0);
pub(crate) const FAST: f32 = 0.1;
pub(crate) const POPUP: f32 = 0.15;
pub(crate) const PRESS_DOWN: Anim = Curve::tween_proportional(0.06, EASE_OUT);
pub(crate) const PRESS_UP: Anim = Curve::tween_proportional(0.14, EASE_OUT);

/// Shifts `color` in OKLab lightness for pressed feedback: lifts near-black tones and deepens mid/light tones.
pub(crate) fn pressed_tone(color: Color) -> Color {
    let l = color.to_oklab()[0];
    if l < 0.28 { toward(color, 1.0, 0.22) } else { toward(color, 0.0, 0.16) }
}

/// A pinned background wash drawn over a gradient/accent fill and below foreground labels/icons while pressed.
pub(crate) fn press_emphasis_wash(tone: Color, corners: [f32; 4]) -> El {
    let wash = if tone.to_oklab()[0] < 0.28 { Color::WHITE.alpha(0.20) } else { Color::BLACK.alpha(0.16) };
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(corners)
        .fill(Color::TRANSPARENT)
        .group_press()
        .press_fill(wash)
        .press_motion(PRESS_DOWN, PRESS_UP)
        .a11y_hidden()
}

/// Deepens an element's fill while pressed without scaling it.
pub(crate) fn press_fill_feel(e: El, fill: Color) -> El {
    e.press_fill(fill).press_motion(PRESS_DOWN, PRESS_UP)
}

/// Gives a surface control a pressed fill and optional gentle scale.
pub(crate) fn press_surface(e: El, fill: Color, scale: bool) -> El {
    let e = e.press_fill(fill).press_motion(PRESS_DOWN, PRESS_UP);
    if scale { e.press_scale(0.97) } else { e }
}

/// Gives a solid emphasis control a polarity-aware pressed fill and optional gentle scale without dimming text/rings.
pub(crate) fn press_emphasis(e: El, tone: Color, scale: bool) -> El {
    let e = e.press_fill(pressed_tone(tone)).press_motion(PRESS_DOWN, PRESS_UP);
    if scale { e.press_scale(0.97) } else { e }
}

/// Gives a text/link/icon-only interactive element pressed ink feedback derived from its own resting ink colour.
pub(crate) fn press_ink_color(e: El, ink: Color) -> El {
    e.press_color(pressed_tone(ink)).press_motion(PRESS_DOWN, PRESS_UP)
}

/// Gives a text/link/icon-only interactive element subtle pressed ink feedback.
pub(crate) fn press_ink_feel(e: El, k: &Theme) -> El {
    press_ink_color(e, k.text_default)
}

/// Overlays a pressed colour on top of `focus_fill` / `focus_highlight` (which paint above `press_fill`).
pub(crate) fn press_overlay_feel(e: El, color: Color) -> El {
    e.press(color).press_motion(PRESS_DOWN, PRESS_UP)
}

/// Gives a bare unpadded/unrounded icon button pressed scale and ink feedback without a box fill.
pub(crate) fn press_icon_feel(e: El, k: &Theme) -> El {
    e.press_scale(0.92).press_color(pressed_tone(k.text_subtle)).press_motion(PRESS_DOWN, PRESS_UP)
}

pub(crate) type Wire = Box<dyn FnOnce(El) -> El>;

pub(crate) const fn drop(y: f32, blur: f32, spread: f32, alpha: f32) -> Shadow {
    Shadow { x: 0.0, y, blur, spread, color: Color { r: 0.0, g: 0.0, b: 0.0, a: alpha }, inset: false }
}

const A10: f32 = 26.0 / 255.0;
pub(crate) const SHADOW_XS: &[Shadow] = &[drop(1.0, 2.0, 0.0, 13.0 / 255.0)];
pub(crate) const SHADOW_SM: &[Shadow] = &[drop(1.0, 3.0, 0.0, A10), drop(1.0, 2.0, -1.0, A10)];
pub(crate) const SHADOW_MD: &[Shadow] = &[drop(4.0, 6.0, -1.0, A10), drop(2.0, 4.0, -2.0, A10)];
pub(crate) const SHADOW_LG: &[Shadow] = &[drop(10.0, 15.0, -3.0, A10), drop(4.0, 6.0, -4.0, A10)];
pub(crate) const SHADOW_DIALOG: &[Shadow] = &[drop(20.0, 25.0, -5.0, 0.03), drop(8.0, 10.0, -6.0, 0.03)];
/// The drawer curve, `cubic-bezier(0.32, 0.72, 0, 1)`.
pub(crate) const DRAWER: Easing = Easing::cubic(0.32, 0.72, 0.0, 1.0);

/// A CSS `box-shadow: 0 0 0 <width> <color>` ring outside the box, over `shadows`.
pub(crate) fn ringed(e: El, width: f32, color: Color, shadows: &[Shadow]) -> El {
    // Rune paints a later shadow over an earlier one, unlike CSS.
    let e = shadows.iter().fold(e.shadow_outside(), |e, shadow| e.box_shadow(*shadow));
    e.box_shadow(Shadow { spread: width, color, ..Shadow::default() })
}

/// The colour that, painted over `line`, looks as `color` does without the line. CSS replaces a ring by another one,
/// and Rune can only paint the second over the first. If the line hides `page`, the result is right on `page` alone.
pub(crate) fn instead_of(line: Color, color: Color, page: Color) -> Color {
    let a = if line.a < 1.0 { 1.0 - (1.0 - color.a) / (1.0 - line.a) } else { 1.0 };
    let (top, share) = (color.premul_srgb(1.0), if line.a < 1.0 { a - 1.0 } else { 1.0 - color.a });
    let below = if line.a < 1.0 { line } else { page }.premul_srgb(1.0);
    let [r, g, b] = std::array::from_fn(|i| ((top[i] + below[i] * share) / a * 255.0).round() as u8);
    Color::srgb_u8(r, g, b).alpha(a)
}

/// Turns the 1 px line ring of `e` into the focus colour while `e` has any focus, as Kumo's `focus:ring-kumo-focus/50`.
pub(crate) fn focus_line_ring(e: El, radius: f32, k: &Theme) -> El {
    let ring = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(radius)
        .focus_ring(1.0, 0.0, instead_of(k.line, k.focus_soft(), k.canvas))
        .focus_ring_always()
        .inert()
        .a11y_hidden();
    e.child(ring)
}

thread_local! {
    /// The pixels per point of the screen, as [`crate::Ui::poll`] last saw them.
    static SCREEN_SCALE: Cell<f32> = const { Cell::new(2.0) };
}

/// The browser's own focus outline, which Kumo's parts without a ring of their own show. It lies under later children.
/// With `always` it also shows when a press gave the focus.
pub(crate) fn browser_outline(e: El, radius: f32, always: bool, k: &Theme) -> El {
    let (accent, halo) = (k.focus_outline, k.focus_outline_halo);
    let layer = |width: f32, offset: f32, color: Color| {
        let e = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).focus_ring(width, offset, color);
        if always { e.focus_ring_always() } else { e }.motion(Spring::NONE).inert()
    };
    e.child(layer(2.0, -1.0, accent)).child(layer(1.0, 1.0, halo))
}

/// The two [`browser_outline`] layers, drawn over a sibling of the control keyed `key` so a
/// scrolling box does not clip them.
pub(crate) fn browser_outline_for(key: &str, corners: [f32; 4], always: bool, k: &Theme) -> El {
    let (accent, halo) = (k.focus_outline, k.focus_outline_halo);
    let layer = |width: f32, offset: f32, color: Color| {
        let e = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners(corners).focus_ring_for(
            key.to_string(),
            width,
            offset,
            color,
        );
        if always { e.focus_ring_always() } else { e }.motion(Spring::NONE).inert()
    };
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).child(layer(2.0, -1.0, accent)).child(layer(1.0, 1.0, halo))
}

/// Remembers the screen's scale, and says whether it changed.
pub(crate) fn set_screen_scale(scale: f32) -> bool {
    SCREEN_SCALE.replace(scale) != scale
}

/// The screen's scale in device pixels per point.
pub(crate) fn screen_scale() -> f32 {
    SCREEN_SCALE.get()
}

/// The way from this place to the nearest pixel edge of the screen.
pub(crate) fn to_pixel_edge(place: f32) -> f32 {
    let scale = f64::from(SCREEN_SCALE.get());
    let p = f64::from(place);
    ((p * scale).round() / scale - p) as f32
}

/// The width of one pixel of the screen, in points.
pub(crate) fn one_pixel() -> f32 {
    1.0 / SCREEN_SCALE.get()
}

/// This many points, rounded to whole pixels of the screen, but at least one pixel.
pub(crate) fn whole_pixels(points: f32) -> f32 {
    let scale = SCREEN_SCALE.get();
    (points * scale).round().max(1.0) / scale
}

/// Rounded to a quarter of a pixel of the screen. Chrome samples the edges of a canvas path four times per pixel.
pub(crate) fn quarter_pixel(place: f32) -> f32 {
    let quarters = SCREEN_SCALE.get() * 4.0;
    (place * quarters).round() / quarters
}

/// A place in the window, rounded to the pixels of the screen as Floating UI does it: halves go down and right.
pub(crate) fn whole_place(points: f64) -> f64 {
    let scale = f64::from(SCREEN_SCALE.get());
    (points * scale + 0.5).floor() / scale
}

/// The width a browser gives 20 characters of a field without a width: `(input, textarea)`.
///
/// It rounds the average width of a character to the pixels of the screen, so the width depends on the screen.
pub(crate) fn field_width(style: TextStyle) -> (f32, f32) {
    let scale = SCREEN_SCALE.get();
    match style.size > 12.0 {
        true if scale < 1.5 => (166.0, 175.0),
        true => (159.0, 168.0),
        false if scale < 1.25 => (145.0, 155.0),
        false => (136.0, 146.5),
    }
}

/// Kumo states change at once; only the parts that say so animate.
pub(crate) fn still(e: El) -> El {
    e.instant_changes().hover_motion_within(Anim::INSTANT, Anim::INSTANT)
}

/// Marks the element that holds a menu's popup and its submenus, so that [`prepare_layer`] can find it.
pub(crate) struct PopupHolder;

/// Fuses stilling, colour-motion disabling, text selection, and pointer-watch extraction across `layer`
/// in a single in-place pass. A [`PopupHolder`] keeps its own motion and stills its children instead.
pub(crate) fn prepare_layer(layer: &mut [El], highlight: Color) -> Vec<PointerHandler> {
    let mut watches = Vec::new();
    for e in layer.iter_mut() {
        if e.cold.rare_get().is_some_and(|r| r.data.iter().any(|d| d.is::<PopupHolder>())) {
            take_own_watch(e, &mut watches);
            for child in &mut e.children {
                finish_subtree(child, highlight, Some(false), true, Some(&mut watches));
                *child = still(std::mem::replace(child, el()));
            }
        } else {
            finish_subtree(e, highlight, Some(false), true, Some(&mut watches));
            *e = still(std::mem::replace(e, el()));
        }
    }
    watches
}

/// How a popup's holder leaves when a page or a dialog removes it: the panel's scale, the window point it grows from,
/// and the exit curve.
pub(crate) struct HolderLeave {
    pub scale: f32,
    /// The scale origin as window fractions.
    pub origin: [f32; 2],
    pub curve: Anim,
}

/// The element that holds a popup and its submenus. It is in every build, so the build that removes the popup can
/// set its exit motion. A key that closes the popup then removes it at once, and other motion of that step stays.
pub(crate) fn popup_holder(key: &str, exit_at_once: bool, leave: Option<HolderLeave>, items: Vec<El>) -> El {
    let holder =
        el().key(format!("{key}-holder")).absolute(0.0, 0.0).w_full().h_full().data(PopupHolder).children(items);
    let holder = if exit_at_once {
        holder.child_exit_motion(Anim::INSTANT).child_exit_opacity_motion(Anim::INSTANT)
    } else {
        holder
    };
    match leave {
        Some(l) => popup_motion(holder.origin(l.origin[0], l.origin[1]), l.scale, Anim::INSTANT, l.curve),
        None => holder,
    }
}

/// Text that breaks its lines as a browser does. Rune and a browser on the same screen agree on the baseline.
pub fn say(words: impl Into<String>, style: TextStyle, color: Color) -> El {
    say_pretty(words, style, color).wrap_greedy()
}

/// Like [`say`], but a paragraph does not end on one short word. This is `text-wrap: pretty` in CSS.
pub fn say_pretty(words: impl Into<String>, style: TextStyle, color: Color) -> El {
    let words: String = words.into();
    text(words).font(style).color(color)
}

pub(crate) fn glyph(i: impl Into<IconSource>, size: f32, color: Color) -> El {
    icon(i, size).color(color).a11y_hidden()
}

/// A popup that fades and grows from `scale` while it opens (`enter`) and leaves (`exit`).
pub(crate) fn popup_motion(e: El, scale: f32, enter: Anim, exit: Anim) -> El {
    e.transition(Transition::scale(scale)).transition_motion(enter, exit).transition_opacity_motion(enter, exit)
}

/// A colour that the screen can't show loses only what is out of range, as in Chrome. Rune shifts the whole colour.
fn from_oklab_clipped(lab: [f32; 4]) -> Color {
    let c = Color::from_oklab_unclamped(lab);
    Color { r: c.r.clamp(0.0, 1.0), g: c.g.clamp(0.0, 1.0), b: c.b.clamp(0.0, 1.0), a: c.a }
}

/// CSS `linear-gradient(to bottom in oklab, top, bottom)`.
pub(crate) fn oklab_gradient(e: El, top: Color, bottom: Color) -> El {
    const MAX_GRADIENTS: usize = 256;
    type GradientKey = ([u32; 4], [u32; 4]);
    thread_local! {
        static GRADIENTS: RefCell<HashMap<GradientKey, Vec<(f32, Color)>>> = RefCell::default();
    }
    let key =
        ([top.r, top.g, top.b, top.a].map(f32::to_bits), [bottom.r, bottom.g, bottom.b, bottom.a].map(f32::to_bits));
    let stops = GRADIENTS.with_borrow_mut(|cache| {
        if let Some(cached) = cache.get(&key) {
            return cached.clone();
        }
        let (a, b) = (top.to_oklab(), bottom.to_oklab());
        let at = |t: f32| from_oklab_clipped(std::array::from_fn(|c| a[c] + (b[c] - a[c]) * t));
        // Rune draws straight lines in sRGB between the stops. Put stops where a channel runs out of range and where
        // the curve bends most, as Chrome follows the OKLab path through the bend.
        let (start, end) = (Color::from_oklab_unclamped(a), Color::from_oklab_unclamped(b));
        let mut positions = vec![0.0_f32, 1.0];
        for (from, to) in [(start.r, end.r), (start.g, end.g), (start.b, end.b)] {
            for edge in [0.0, 1.0] {
                if (from - edge) * (to - edge) < 0.0 {
                    positions.push((edge - from) / (to - from));
                }
            }
        }
        positions.sort_by(f32::total_cmp);
        let mut stops: Vec<(f32, Color)> = positions.iter().map(|&t| (t, at(t))).collect();
        while stops.len() < 12 {
            let (mut worst, mut most) = (0.0_f32, 0.0_f32);
            for pair in stops.windows(2) {
                let ((t0, c0), (t1, c1)) = (pair[0], pair[1]);
                let (p0, p1) = (c0.premul_srgb(1.0), c1.premul_srgb(1.0));
                for step in 1..8 {
                    let f = step as f32 / 8.0;
                    let t = t0 + (t1 - t0) * f;
                    let drawn = at(t).premul_srgb(1.0);
                    let error = (0..3).map(|c| (p0[c] + (p1[c] - p0[c]) * f - drawn[c]).abs()).fold(0.0, f32::max);
                    if error > most {
                        (most, worst) = (error, t);
                    }
                }
            }
            if most < 0.5 / 255.0 {
                break;
            }
            stops.push((worst, at(worst)));
            stops.sort_by(|x, y| x.0.total_cmp(&y.0));
        }
        if cache.len() >= MAX_GRADIENTS {
            cache.clear();
        }
        cache.insert(key, stops.clone());
        stops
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

/// Chrome's default text selection highlight.
pub(crate) fn selection_color(k: &Theme) -> Color {
    k.selection
}

pub(crate) fn fade(color: Color, amount: f32) -> Color {
    color.alpha(color.a * amount)
}

/// Kumo's keyboard focus ring.
pub(crate) fn focus_ring(e: El, k: &Theme) -> El {
    e.focus_ring(2.0, 0.0, k.brand)
}

#[derive(Clone, Copy)]
struct Glide {
    initial: f32,
    target: f32,
    pending: Option<f32>,
    start: f64,
    seconds: f32,
    last: f32,
    frame_at: f64,
    scale: f32,
    /// The number of the glide, from [`RUNS`]: a frame of an earlier glide does not match it.
    run: u64,
}

/// The scroll view a glide moves: its key, and the window that shows it. One window's glide never moves a view of
/// another window.
#[derive(Clone, PartialEq, Eq, Hash)]
struct GlideKey {
    window: Option<String>,
    view: String,
}

impl Glide {
    fn value(&self, now: f64) -> f32 {
        if self.seconds <= 0.0 {
            return self.target;
        }
        let part = ((now - self.start) as f32 / self.seconds).clamp(0.0, 1.0);
        self.initial + (self.target - self.initial) * SCROLL.eval(part)
    }
}

thread_local! {
    /// The glide that runs in each scroll view of each window. A glide that ends leaves the map.
    static GLIDES: RefCell<HashMap<GlideKey, Glide>> = RefCell::default();
    /// The number of the last glide started on this thread.
    static RUNS: Cell<u64> = const { Cell::new(0) };
}

/// Chrome's programmatic smooth scroll: `cubic-bezier(0.4, 0, 0, 1)`, lasting `sqrt(device pixels) / 60` seconds,
/// capped at 1.5 seconds.
fn scroll_duration(delta: f32, scale: f32) -> f32 {
    let device_pixels = (delta.abs() * scale).sqrt();
    device_pixels.min(90.0) / 60.0
}

/// Scrolls the view keyed `key` vertically to `to`, in a smooth glide.
/// Asking again for the target that the view already glides to does nothing. A new target starts a new glide.
/// Use the key of an element that has [`rune::El::scroll`].
pub fn smooth_scroll(key: impl Into<String>, to: f32, tx: &mut Tx) {
    smooth_scroll_axis(key, 1, to, tx);
}

/// [`smooth_scroll`] along one axis: 0 horizontal, 1 vertical.
pub(crate) fn smooth_scroll_axis(key: impl Into<String>, axis: usize, to: f32, tx: &mut Tx) {
    let key = key.into();
    let start = tx.clock();
    let scale = tx.scale();
    tx.read_scroll_offset_erased(key.clone(), move |_, pos, tx| {
        if let Some(pos) = pos {
            glide_from(key, axis, &pos, to, start, scale, tx);
        }
    });
}

/// [`smooth_scroll`] for a view whose position is known. `start` is the time of the event that asked for it.
pub(crate) fn glide_from(key: String, axis: usize, pos: &ScrollPos, to: f32, start: f64, scale: f32, tx: &mut Tx) {
    let from = pos.offset[axis];
    // Chrome rests on whole device pixels: whole points at 1x, half points at 2x.
    let scale = scale.max(1.0);
    let max = (pos.max[axis] * scale).floor() / scale;
    let to = ((to * scale).round() / scale).clamp(0.0, max);
    let key = GlideKey { window: tx.window_key().map(str::to_owned), view: key };
    let mut schedule = None;
    GLIDES.with_borrow_mut(|glides| {
        // A glide last framed well before or after `start` belongs to a clock that has stopped: its window closed.
        if glides.get(&key).is_some_and(|glide| (start - glide.frame_at).abs() > 0.25) {
            glides.remove(&key);
        }
        if let Some(glide) = glides.get_mut(&key) {
            let target = glide.pending.unwrap_or(glide.target);
            if (target - to).abs() < 0.01 {
                return;
            }
            glide.pending = Some(to);
            return;
        }
        let run = RUNS.get() + 1;
        RUNS.set(run);
        glides.insert(
            key.clone(),
            Glide {
                initial: from,
                target: to,
                pending: None,
                start,
                seconds: scroll_duration(to - from, scale),
                last: from,
                frame_at: start,
                scale,
                run,
            },
        );
        schedule = Some(run);
    });
    if let Some(run) = schedule {
        glide_frame(key, axis, run, tx);
    }
}

fn glide_frame(key: GlideKey, axis: usize, run: u64, tx: &mut Tx) {
    // `Tx::clock` reads 0 in the callback of `read_scroll_offset`, so take the time here.
    tx.after_presented_erased(move |_, _, tx| {
        tx.live_only();
        let now = tx.clock();
        let view = key.view.clone();
        tx.read_scroll_offset_erased(view.clone(), move |_, pos, tx| {
            tx.live_only();
            let Some(pos) = pos else {
                clear_glide(&key, run);
                return;
            };
            let step = GLIDES.with_borrow_mut(|glides| {
                let glide = glides.get_mut(&key)?;
                if glide.run != run {
                    return None;
                }
                if (pos.offset[axis] - glide.last).abs() > 1.0 {
                    glides.remove(&key);
                    return None;
                }
                if let Some(target) = glide.pending.take() {
                    // Chrome starts the new animation from the offset the frame before it showed.
                    let at = glide.frame_at;
                    let from = glide.value(at);
                    glide.initial = from;
                    glide.target = target;
                    glide.start = at;
                    glide.seconds = scroll_duration(target - from, glide.scale);
                }
                let value = glide.value(now);
                let running = now - glide.start < glide.seconds as f64 && glide.seconds > 0.0;
                glide.frame_at = now;
                glide.last = value;
                if !running {
                    glides.remove(&key);
                }
                Some((value, running))
            });
            let Some((value, running)) = step else { return };
            let mut at = pos.offset;
            at[axis] = value;
            tx.scroll_to_instant(view.clone(), at[0], at[1]);
            if running {
                glide_frame(key, axis, run, tx);
            }
        });
    });
}

fn clear_glide(key: &GlideKey, run: u64) {
    GLIDES.with_borrow_mut(|glides| {
        if glides.get(key).is_some_and(|glide| glide.run == run) {
            glides.remove(key);
        }
    });
}

/// 1 from the first key after a press until the next press, else 0.
///
/// A browser shows `:focus-visible` on a clicked control as soon as any key goes down. Rune waits for a key that moves
/// focus, so Space or a letter would leave a clicked control without its ring.
static KEYED: LazyLock<Live<f32>> = LazyLock::new(|| Live::new(0.0));

thread_local! {
    /// The control that had the focus at the last key, by window. A click on it keeps its ring.
    static KEYED_AT: RefCell<HashMap<Option<String>, String>> = RefCell::default();
}

/// Notes the focused control of the window of `tx` as the one that had the focus at the last key. No focus clears it.
fn set_keyed_at(tx: &Tx) {
    let window = tx.window_key().map(str::to_owned);
    KEYED_AT.with_borrow_mut(|at| match tx.focused_path() {
        Some(path) => {
            at.insert(window, path.to_owned());
        }
        None => {
            at.remove(&window);
        }
    });
}

/// Notes the focus that comes into `e` with its ring, for [`keyboard_rings`]: by a key that brings it in from nowhere,
/// which reaches no key handler, or back from a popup.
pub(crate) fn watch_focus(e: El) -> El {
    e.chain_on_focus_within_change_handler(BoolHandler::from_erased(|_, inside, tx| {
        if inside && tx.focus_visible() {
            // Rune shows its own ring now. A see-through ring drawn twice is too dark.
            KEYED.set(0.0);
            set_keyed_at(tx);
        }
        tx.live_only();
    }))
}

thread_local! {
    /// Whether a key other than Tab or Shift+Tab came after the last press. A key with no focus does not reach a key
    /// handler, so a Tab that brings in the first focus leaves this flag as it was. Only the keys that reach a handler
    /// set it, so the flag is false by default and after a press.
    static OTHER_KEY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the focus came from Tab or Shift+Tab, so a field selects its text, as in a browser. The focus has a ring
/// and no other key came since the last press. A click, a label press or a script's focus puts the caret where it was.
pub(crate) fn focus_from_tab(tx: &Tx) -> bool {
    !OTHER_KEY.get() && tx.focus_visible()
}

/// The focus handler that selects a field's text when Tab moved the focus into it. Other ways of focusing keep the
/// caret. `when` is false where a field keeps its caret even after Tab, such as a combobox while its list is open.
pub(crate) fn tab_select(lens: rune::EditLens, when: bool) -> rune::BoolHandler {
    rune::BoolHandler::from_erased(move |states, on, tx| {
        if on
            && when
            && focus_from_tab(tx)
            && let Some(edit) = (lens.0)(states.into_inner())
        {
            let end = edit.text.len();
            edit.set_selection(0, end);
        } else {
            tx.live_only();
        }
    })
}

/// Watches keys and presses for [`keyboard_rings`]. The page and each layer need it, because a modal keeps its keys.
pub(crate) fn watch_keys(e: El) -> El {
    let e = watch_focus(e);
    e.chain_on_key_preview_handler(KeyHandler::any(|ev: &KeyEvent, tx: &mut Tx| {
        if tx.focus_visible() {
            KEYED.set(0.0);
        } else if !is_chord(ev) {
            KEYED.set(1.0);
        }
        OTHER_KEY.set(!(ev.key == rune::Key::Tab && !is_chord(ev)));
        if !is_chord(ev) {
            set_keyed_at(tx);
            // Tab and the arrows move the focus after this. The read asks for nothing; it is the call that Rune answers
            // after the layout.
            tx.read_highlights_after_layout_erased("", [""; 0], |_, _, tx| set_keyed_at(tx));
        }
        false
    }))
}

/// Whether a modifier other than Shift is down. Such a key does not show the focus ring in a browser.
pub(crate) fn is_chord(ev: &KeyEvent) -> bool {
    ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.logo
}

/// Ends what [`watch_keys`] started, unless the press is on the control that had the ring. Rune moves the focus only
/// after this, so the place of the press has to tell.
pub(crate) fn watch_presses(e: El) -> El {
    e.on_any_press_handler(AnyPressHandler::any(|_, press, tx| {
        KEYED.set(0.0);
        OTHER_KEY.set(false);
        tx.live_only();
        let window = tx.window_key().map(str::to_owned);
        let Some(ringed) = KEYED_AT.with_borrow_mut(|at| at.remove(&window)).filter(|at| tx.focused_path() == Some(at))
        else {
            return;
        };
        tx.element_at_with_erased(press.x, press.y, Pick::new().interactive(true), move |_, hit, tx| {
            tx.live_only();
            let inside =
                |path: &str| path.strip_prefix(&ringed).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
            if hit.is_some_and(|hit| inside(hit.path.as_str())) {
                KEYED.set(1.0);
                KEYED_AT.with_borrow_mut(|at| at.insert(window, ringed));
            }
        });
    }))
}

/// `ring` as CSS `:focus-visible` shows it: after Tab, and after a click followed by any key.
/// `ring` is an overlay that carries the focus ring and nothing else.
pub(crate) fn keyboard_rings(ring: El) -> [El; 2] {
    [ring.clone(), ring.focus_ring_always().live_opacity(&*KEYED)]
}

/// Finishes `e` in place: sets `Spring::NONE` on the root (and re-applies it below any node with an explicit
/// [`El::motion`], letting Rune inherit `Spring::NONE` everywhere else without allocating `cold`/`vis.cold` per
/// node), and enables text selection outside pressable/unselectable/input subtrees.
pub(crate) fn finish_tree(e: &mut El, highlight: Color) {
    finish_subtree(e, highlight, Some(false), true, None);
}

fn finish_subtree(
    e: &mut El,
    highlight: Color,
    motion_none_inherited: Option<bool>,
    can_select: bool,
    mut watches: Option<&mut Vec<PointerHandler>>,
) {
    if let Some(out) = watches.as_deref_mut() {
        take_own_watch(e, out);
    }
    let next_motion = motion_none_inherited.map(|inherited| {
        let has_motion = e.cold.rare_get().is_some_and(|r| r.motion.is_some());
        if has_motion {
            false
        } else {
            if !inherited {
                e.cold_mut().motion = Some(Spring::NONE);
            }
            true
        }
    });
    let next_can_select = if can_select {
        let presses = e.handlers.get().is_some_and(|h| {
            h.on_press.is_some()
                || h.rare_get().is_some_and(|r| r.on_drag.is_some())
                || matches!(h.cursor, Some(Cursor::Pointer | Cursor::NotAllowed))
        });
        !(presses || e.cold.a11y.unselectable || e.cold.input.is_some())
    } else {
        false
    };
    if next_can_select && e.text.is_some() {
        e.set_selectable(true);
        if let Some(t) = &mut e.text {
            t.cold.selection_style = Some(SelectionStyle::new(highlight));
        }
    }
    if next_motion.is_none() && !next_can_select && watches.is_none() {
        return;
    }
    for child in &mut e.children {
        finish_subtree(child, highlight, next_motion, next_can_select, watches.as_deref_mut());
    }
}

/// Lets people select the texts in `e`, as on a web page, with the highlight of Chrome in `highlight`.
///
/// A text inside something that takes a press or a drag stays out, as in a button or a link. So does everything
/// inside [`El::unselectable`], which stands for `user-select: none`.
pub(crate) fn selectable_texts(mut e: El, highlight: Color) -> El {
    finish_subtree(&mut e, highlight, None, true, None);
    e
}

fn selectable(text: El, highlight: Color) -> El {
    text.selectable(true).selection_style(SelectionStyle::new(highlight))
}

/// A text inside something to press that people can select too: a click presses, a drag selects.
pub(crate) fn pressable_text(text: El, k: &Theme) -> El {
    selectable(text, k.selection_page)
}

/// What Chrome lays over a page's selected text: one see-through colour, whatever is behind the text.
pub(crate) fn page_highlight(dark: bool) -> Color {
    if dark { Color::srgb(0x3e638b).alpha(0.8) } else { Color::srgb(0x80bcfd).alpha(0.6) }
}

/// Paints a row's highlight behind its content: `color` while `on`, clear otherwise.
///
/// A row with a motion fades between the two as CSS `transition-colors` does, from whatever colour it has.
/// It starts clear when it mounts highlighted.
pub(crate) fn row_fill(e: El, on: bool, color: Color, motion: Anim) -> El {
    row_fill_with(e, on, color, motion, true)
}

/// Like [`row_fill`], but a row that already mounts highlighted keeps it without a fade.
pub(crate) fn row_fill_steady(e: El, on: bool, color: Color, motion: Anim) -> El {
    row_fill_with(e, on, color, motion, false)
}

/// Like [`row_fill`], plus pressed fill feedback driven through the row and its tint overlay.
pub(crate) fn row_fill_press(e: El, on: bool, color: Color, press_color: Color, motion: Anim) -> El {
    row_fill_with_press(e, on, color, Some(press_color), motion, true)
}

/// Like [`row_fill_steady`], plus pressed fill feedback driven through the row and its tint overlay.
pub(crate) fn row_fill_steady_press(e: El, on: bool, color: Color, press_color: Color, motion: Anim) -> El {
    row_fill_with_press(e, on, color, Some(press_color), motion, false)
}

fn row_fill_with(e: El, on: bool, color: Color, motion: Anim, fade_on_mount: bool) -> El {
    row_fill_with_press(e, on, color, None, motion, fade_on_mount)
}

fn row_fill_with_press(
    e: El,
    on: bool,
    color: Color,
    press_color: Option<Color>,
    motion: Anim,
    fade_on_mount: bool,
) -> El {
    let target = if on { color } else { Color::TRANSPARENT };
    if motion.is_instant() {
        let e = e.fill(target);
        return match press_color {
            Some(press) => press_fill_feel(e, press),
            None => e,
        };
    }
    const MAX_LIVE_CACHE: usize = 512;
    thread_local!(static OPACITIES: RefCell<HashMap<u32, Live<f32>>> = RefCell::default());
    let value: f32 = if on { 1.0 } else { 0.0 };
    let bits = value.to_bits();
    let live = OPACITIES.with_borrow_mut(|map| {
        if let Some(live) = map.get(&bits) {
            return live.clone();
        }
        if map.len() >= MAX_LIVE_CACHE {
            map.clear();
        }
        let live = Live::new(value);
        map.insert(bits, live.clone());
        live
    });
    let mut bound = Bound::new(live.smooth_with(motion), Property::Opacity);
    bound.mark_pending_set();
    let mut tint = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(e.vis.radii())
        .fill(color)
        .opacity(value)
        .animated_changes();
    if fade_on_mount {
        tint = tint
            .transition(Transition::opacity())
            .transition_motion(motion, Anim::INSTANT)
            .enter_in_instant()
            // A plain fade rides an entering palette; a tiny delay gives the row its own fade.
            .enter_delay(0.0001);
    }
    let mut tint = if let Some(press) = press_color {
        tint.paint_order(-1).group_press().press_fill(press).press_motion(PRESS_DOWN, PRESS_UP).a11y_hidden()
    } else {
        tint.inert().a11y_hidden()
    };
    tint.bind_live(bound);
    let e = match press_color {
        Some(press) if !on => e.press_group().press_fill(press).press_motion(PRESS_DOWN, PRESS_UP),
        Some(_) => e.press_group(),
        None => e,
    };
    e.child(recolor(tint, Property::Fill, color, motion))
}

/// Moves one colour of `e` to `color` with `motion` whenever it changes, as a CSS `transition` does.
///
/// On its own Rune moves a colour by a spring only. A live value takes any curve but holds one colour, so each colour
/// gets a value of its own, and an element that changes its colour changes the value it follows.
pub(crate) fn recolor(mut e: El, part: Property, color: Color, motion: Anim) -> El {
    const MAX_LIVE_CACHE: usize = 512;
    thread_local!(static COLORS: RefCell<HashMap<[u32; 4], Live<Color>>> = RefCell::default());
    let bits = [color.r, color.g, color.b, color.a].map(f32::to_bits);
    let live = COLORS.with_borrow_mut(|c| {
        if let Some(live) = c.get(&bits) {
            return live.clone();
        }
        if c.len() >= MAX_LIVE_CACHE {
            c.clear();
        }
        let live = Live::new(color);
        c.insert(bits, live.clone());
        live
    });
    let mut bound = Bound::new(live.smooth_with(motion), part);
    // Without this the element jumps to a value it has not followed before.
    bound.mark_pending_set();
    e.bind_live(bound);
    e
}

/// A fill shown under the pointer group, which also fades when its colour changes with the theme.
pub(crate) fn hover_wash(corners: [f32; 4], color: Color, motion: Anim) -> El {
    recolor(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .corners(corners)
            .fill(color)
            .group_opacity(0.0, 1.0)
            .group_motion(motion, motion),
        Property::Fill,
        color,
        motion,
    )
}

/// A text or icon that goes from `rest` to `lit` under the pointer group. Both colours also move when they change
/// themselves, as with the theme.
///
/// These are two copies that fade against each other. They add up inside `dissolve`; laid over each other, they
/// would thicken the edges of the letters on the way.
///
/// The group needs `motion` as its `hover_motion`. With a `group_motion` of their own, the copies would lose the hover
/// inside a disabled element (`member_flip` in Rune).
pub(crate) fn hover_ink(e: El, rest: Color, lit: Color, motion: Anim) -> El {
    let base = recolor(e.clone(), Property::TextColor, rest, motion).group_opacity(1.0, 0.0);
    let over = recolor(e, Property::TextColor, lit, motion)
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .unselectable()
        .a11y_hidden()
        .group_opacity(0.0, 1.0);
    row().dissolve().child(base).child(over)
}

/// A disabled control that leaves the focus where it was when pressed, as Kumo's switch, radio and checkbox do.
///
/// Rune takes no press on a disabled element and moves the focus away, unless the element has a press of its own.
pub(crate) fn keeps_focus(e: El, disabled: bool) -> El {
    if disabled { e.preserve_focus_on_press(true).on_press(TxHandler::from_erased(|_, _| {})) } else { e }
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

/// Runs `close` when a primary press lands at a point `outside` accepts.
///
/// The press is not stopped, so the page under it still gets it. Use this for a popup that must not cover the page.
pub(crate) fn close_on_outside_press(
    surface: El,
    outside: impl Fn(StateAccess<'_>, [f32; 2]) -> bool + 'static,
    close: impl Fn(StateAccess<'_>, &mut Tx) + 'static,
) -> El {
    surface.on_any_press_handler(AnyPressHandler::from_erased(move |mut s, button, p, tx| {
        if button == PointerButton::Primary && outside(s.reborrow(), [p.window_x, p.window_y]) {
            close(s, tx);
        }
    }))
}

/// Closes a popup without motion and reports the end, which [`settled`] cannot see then.
///
/// It calls `toggle` with `false` first, then `done` with `false`, as Base UI does for `onOpenChange` and
/// `onOpenChangeComplete`.
pub(crate) fn close_at_once(toggle: &On<bool>, done: Option<&On<bool>>, s: StateAccess<'_>, tx: &mut Tx) {
    settle_at_once(false, Some(toggle), done, s, tx);
}

/// Sets a popup open or closed, then reports the end at once. The popup's own motion comes from its key flags
/// (`by_keys`, `closed_by_keys`), not from this call. `toggle` is optional, for a popup that has no `onOpenChange`.
pub(crate) fn settle_at_once(
    open: bool,
    toggle: Option<&On<bool>>,
    done: Option<&On<bool>>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if let Some(toggle) = toggle {
        toggle(open).call(s.reborrow(), tx);
    }
    if let Some(done) = done {
        done(open).call(s, tx);
    }
}

/// An unseen element that calls `done` when the opening or closing motion of a popup has ended.
///
/// It stays in the layer while the popup is closed. Its offset depends on `open`, so Rune animates the change with the
/// popup's own curve and reports the end. `done` gets `true` after the opening motion and `false` after the closing
/// motion.
///
/// Place the element inside the popup's own host, such as the `place` or layer host that the panel is in. Outside that
/// host Rune does not report its motion end, so the callback never runs.
pub(crate) fn settled(key: &str, open: bool, enter: Anim, exit: Anim, done: Option<&On<bool>>) -> Option<El> {
    let done = Rc::clone(done?);
    let anim = if open { enter } else { exit };
    let host = el()
        .key(format!("{key}-settled"))
        .size(1.0, 1.0)
        .inert()
        .a11y_hidden()
        .animated_changes()
        .offset(0.0, if open { 0.0 } else { 1.0 })
        .offset_motion(anim.completion(1));
    // An instant step has no motion to end. settle_at_once reports its end at once, so this must not report it again.
    if anim.is_instant() {
        return Some(host);
    }
    Some(host.on_anim_complete_handler(move |mut s, token, finished, tx| {
        if token == 1 && finished {
            done(open).call(s.reborrow(), tx);
        }
    }))
}

/// Reads one part of the app's state.
pub(crate) type Access<S, T> = Rc<dyn Fn(&mut S) -> &mut T>;

pub(crate) fn wired(e: El, wire: Vec<Wire>) -> El {
    wire.into_iter().fold(e, |e, f| f(e))
}

/// Marks a layer element as part of a modal dialog so [`crate::root`] can order it against popups.
#[derive(Clone)]
pub(crate) struct ModalLayer {
    pub id: String,
    pub owner: Option<String>,
    pub scrim: bool,
}

/// Marks a popup in the layer whose pointer-move handler belongs to the whole window.
struct WatchesPointer;

/// Sends every pointer move in the window to `handler` while the popup `e` is open. [`crate::root`] connects it.
pub(crate) fn watch_window(e: El, handler: PointerHandler) -> El {
    e.data(WatchesPointer).on_pointer_move_local_handler(handler)
}

fn take_own_watch(e: &mut El, out: &mut Vec<PointerHandler>) {
    if e.cold.rare_get().is_some_and(|r| r.data.iter().any(|d| d.is::<WatchesPointer>()))
        && let Some(handler) = e.handlers.on_pointer_move.take()
    {
        out.push(PointerHandler(handler));
    }
}

/// Keeps a layer that has no place of its own directly below the popup of the trigger with this key.
pub(crate) struct Beneath(pub String);

/// The anchor key an out-of-flow overlay follows, if it is anchored.
fn anchor_key(e: &El) -> Option<&str> {
    let rare = e.cold.rare_get()?;
    if let Some(beneath) = rare.data.iter().find_map(|d| d.downcast_ref::<Beneath>()) {
        return Some(beneath.0.as_str());
    }
    rare.above.as_ref().and_then(|a| a.scope_key())
}

fn modal_tag(e: &El) -> Option<&ModalLayer> {
    e.cold.rare_get().and_then(|r| r.data.iter().find_map(|d| d.downcast_ref::<ModalLayer>()))
}

fn collect_keys(e: &El, out: &mut HashSet<String>) {
    if let Some(k) = e.key_ref() {
        out.insert(k.to_owned());
    }
    for c in &e.children {
        collect_keys(c, out);
    }
}

struct ModalGroup {
    id: String,
    owner: Option<String>,
    scrim: Option<El>,
    panel: Option<El>,
    order: usize,
    overlays: Vec<El>,
}

/// Places page popups below dialogs and dialog popups above their own dialog, whatever order the
/// app built them in.
pub(crate) fn order_layers(layer: Vec<El>) -> Vec<El> {
    if layer.iter().all(|e| modal_tag(e).is_none()) {
        return layer;
    }
    let mut groups: Vec<ModalGroup> = Vec::new();
    let mut loose: Vec<(usize, El)> = Vec::new();
    let mut anchored: Vec<(usize, El)> = Vec::new();
    for (i, e) in layer.into_iter().enumerate() {
        if let Some(tag) = modal_tag(&e) {
            let group = match groups.iter_mut().find(|g| g.id == tag.id) {
                Some(g) => g,
                None => {
                    groups.push(ModalGroup {
                        id: tag.id.clone(),
                        owner: tag.owner.clone(),
                        scrim: None,
                        panel: None,
                        order: i,
                        overlays: Vec::new(),
                    });
                    groups.last_mut().unwrap()
                }
            };
            if tag.scrim {
                group.scrim = Some(e);
            } else {
                group.panel = Some(e);
            }
        } else if anchor_key(&e).is_some() {
            anchored.push((i, e));
        } else {
            loose.push((i, e));
        }
    }
    let mut page_overlays: Vec<(usize, El)> = Vec::new();
    let mut owned: Vec<Option<usize>> = vec![None; groups.len()];
    if !anchored.is_empty() || groups.iter().any(|g| g.owner.is_some()) {
        let keys: Vec<HashSet<String>> = groups
            .iter()
            .map(|g| {
                let mut set = HashSet::new();
                if let Some(p) = &g.panel {
                    collect_keys(p, &mut set);
                }
                set
            })
            .collect();
        for (i, e) in anchored {
            match anchor_key(&e).and_then(|k| keys.iter().position(|set| set.contains(k))) {
                Some(g) => groups[g].overlays.push(e),
                None => page_overlays.push((i, e)),
            }
        }
        for i in 0..groups.len() {
            if let Some(owner) = &groups[i].owner
                && let Some(parent) = keys.iter().position(|set| set.contains(owner))
                && parent != i
            {
                owned[i] = Some(parent);
            }
        }
    }
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); groups.len()];
    let mut roots: Vec<usize> = Vec::new();
    for (i, owner) in owned.iter().enumerate() {
        match owner {
            Some(p) => children[*p].push(i),
            None => roots.push(i),
        }
    }
    roots.sort_by_key(|&i| groups[i].order);
    for list in &mut children {
        list.sort_by_key(|&i| groups[i].order);
    }
    let mut slots: Vec<Option<ModalGroup>> = groups.into_iter().map(Some).collect();
    let mut out = Vec::new();
    page_overlays.sort_by_key(|(i, _)| *i);
    out.extend(page_overlays.into_iter().map(|(_, e)| e));
    for r in roots {
        if let Some(g) = slots[r].take() {
            emit_group(g, r, &children, &mut slots, &mut out);
        }
    }
    loose.sort_by_key(|(i, _)| *i);
    out.extend(loose.into_iter().map(|(_, e)| e));
    out
}

fn emit_group(g: ModalGroup, idx: usize, children: &[Vec<usize>], slots: &mut [Option<ModalGroup>], out: &mut Vec<El>) {
    out.extend(g.scrim);
    out.extend(g.panel);
    out.extend(g.overlays);
    for &c in &children[idx] {
        if let Some(child) = slots[c].take() {
            emit_group(child, c, children, slots, out);
        }
    }
}
