use std::cell::{Cell, RefCell};
use std::f32::consts::PI;
use std::rc::Rc;

use rune::{
    Anim, AnyPressHandler, Color, Curve, Easing, El, IconSource, KeyEvent, KeyHandler, Live, ScrollPos, Shadow,
    TextStyle, Transition, Tx, TxHandler, el, icon, text,
};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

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
/// A part inside an element with `animated_changes`. Its own size and colours land at once.
///
/// Rune passes `animated_changes` on to everything inside, so without this the part springs to its size
/// while the element around it moves.
pub(crate) fn landed(e: El) -> El {
    e.instant_changes().frame_motion(Anim::INSTANT)
}

/// Chrome's smooth scroll. It lasts `sqrt(distance) / 60` seconds.
const SCROLL: Easing = Easing::cubic(0.4, 0.0, 0.0, 1.0);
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
pub(crate) const SHADOW_DIALOG: &[Shadow] = &[drop(20.0, 25.0, -5.0, 0.03), drop(8.0, 10.0, -6.0, 0.03)];
/// The drawer curve, `cubic-bezier(0.32, 0.72, 0, 1)`.
pub(crate) const DRAWER: Easing = Easing::cubic(0.32, 0.72, 0.0, 1.0);

/// A CSS `box-shadow: 0 0 0 <width> <color>` ring outside the box, over `shadows`.
pub(crate) fn ringed(e: El, width: f32, color: Color, shadows: &[Shadow]) -> El {
    let mut e = e.shadow_outside().box_shadow(Shadow { spread: width, color, ..Shadow::default() });
    for shadow in shadows {
        e = e.box_shadow(*shadow);
    }
    e
}

thread_local! {
    /// The pixels per point of the screen, as [`crate::Ui::poll`] last saw them.
    static SCREEN_SCALE: Cell<f32> = const { Cell::new(2.0) };
}

/// Remembers the screen's scale, and says whether it changed.
pub(crate) fn set_screen_scale(scale: f32) -> bool {
    SCREEN_SCALE.replace(scale) != scale
}

/// This many points, rounded to whole pixels of the screen, but at least one pixel.
pub(crate) fn whole_pixels(points: f32) -> f32 {
    let scale = SCREEN_SCALE.get();
    (points * scale).round().max(1.0) / scale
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

/// Chrome's default text selection highlight.
pub(crate) fn selection_color(k: &Theme) -> Color {
    if k.dark { Color::srgb(0x365373) } else { Color::srgb(0xb3d7fe) }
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
    from: f32,
    last: f32,
    start: f64,
    run: u64,
}

thread_local! {
    /// The newest glide of each scroll view, by key. An older one stops.
    static GLIDES: RefCell<HashMap<String, u64>> = RefCell::default();
}

/// Scrolls the view `key` along `axis` to `to`, as CSS `scroll-behavior: smooth` does in Chrome.
///
/// Rune glides on springs only, so this sets the offset in each frame. It stops when something else scrolls the view.
pub fn smooth_scroll(key: impl Into<String>, axis: usize, to: f32, tx: &mut Tx) {
    let key = key.into();
    let start = tx.clock();
    tx.read_scroll_offset_erased(key.clone(), move |_, pos, tx| {
        if let Some(pos) = pos {
            glide_from(key, axis, &pos, to, start, tx);
        }
    });
}

/// [`smooth_scroll`] for a view whose position is known. `start` is the time of the event that asked for it.
pub(crate) fn glide_from(key: String, axis: usize, pos: &ScrollPos, to: f32, start: f64, tx: &mut Tx) {
    let run = GLIDES.with_borrow_mut(|glides| {
        let run = glides.get(&key).copied().unwrap_or(0) + 1;
        glides.insert(key.clone(), run);
        run
    });
    let from = pos.offset[axis];
    // A browser comes to rest on a whole point, and counts whole points of overflow.
    let to = to.round().clamp(0.0, pos.max[axis].floor());
    glide_frame(key, axis, to, Glide { from, last: from, start, run }, tx);
}

fn glide_frame(key: String, axis: usize, to: f32, glide: Glide, tx: &mut Tx) {
    // `Tx::clock` reads 0 in the callback of `read_scroll_offset`, so take the time here.
    tx.after_presented_erased(move |_, _, tx| {
        tx.live_only();
        let now = tx.clock();
        tx.read_scroll_offset_erased(key.clone(), move |_, pos, tx| {
            tx.live_only();
            let newest = GLIDES.with_borrow(|glides| glides.get(&key) == Some(&glide.run));
            let Some(pos) = pos.filter(|pos| newest && (pos.offset[axis] - glide.last).abs() <= 1.0) else { return };
            let seconds = (to - glide.from).abs().sqrt() / 60.0;
            let part = if seconds > 0.0 { ((now - glide.start) as f32 / seconds).min(1.0) } else { 1.0 };
            let mut at = pos.offset;
            at[axis] = glide.from + (to - glide.from) * SCROLL.eval(part);
            tx.scroll_to_instant(key.clone(), at[0], at[1]);
            if part < 1.0 {
                glide_frame(key, axis, to, Glide { last: at[axis], ..glide }, tx);
            }
        });
    });
}

/// 1 from the first key after a press until the next press, else 0.
///
/// A browser shows `:focus-visible` on a clicked control as soon as any key goes down. Rune waits for a key that moves
/// focus, so Space or a letter would leave a clicked control without its ring.
static KEYED: LazyLock<Live<f32>> = LazyLock::new(|| Live::new(0.0));

/// Watches keys and presses for [`keyboard_rings`]. The page and each layer need it, because a modal keeps its keys.
pub(crate) fn watch_keys(e: El) -> El {
    e.chain_on_key_preview_handler(KeyHandler::any(|ev: &KeyEvent, tx: &mut Tx| {
        if tx.focus_visible() {
            KEYED.set(0.0);
        } else if !is_chord(ev) {
            KEYED.set(1.0);
        }
        false
    }))
}

/// Whether a modifier other than Shift is down. Such a key does not show the focus ring in a browser.
pub(crate) fn is_chord(ev: &KeyEvent) -> bool {
    ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.logo
}

/// Ends what [`watch_keys`] started.
pub(crate) fn watch_presses(e: El) -> El {
    e.on_any_press_handler(AnyPressHandler::any(|_, _, _| {
        KEYED.set(0.0);
    }))
}

/// `ring` as CSS `:focus-visible` shows it: after Tab, and after a click followed by any key.
/// `ring` is an overlay that carries the focus ring and nothing else.
pub(crate) fn keyboard_rings(ring: El) -> [El; 2] {
    [ring.clone(), ring.focus_ring_always().live_opacity(&*KEYED)]
}

/// Two colours of one state, crossfaded: `off` fills `e`, `on` fades over it with `motion`.
///
/// Rune moves a fill by a spring only, so a CSS duration and curve need a second layer.
pub(crate) fn fade_fill(e: El, off: Color, on: Color, lit: bool, radius: f32, motion: Anim) -> El {
    let cover = el()
        .key("on")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(radius)
        .continuous_corners()
        .fill(on)
        .opacity(if lit { 1.0 } else { 0.0 })
        .animated_changes()
        .opacity_motion(motion)
        .inert();
    e.fill(off).child(cover)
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

/// Marks a layer element as part of a modal dialog so [`crate::root`] can order it against popups.
#[derive(Clone)]
pub(crate) struct ModalLayer {
    pub id: String,
    pub owner: Option<String>,
    pub scrim: bool,
}

/// The anchor key an out-of-flow overlay follows, if it is anchored.
fn anchor_key(e: &El) -> Option<String> {
    e.cold.rare_get().and_then(|r| r.above.as_ref()).and_then(|a| a.scope_key()).map(str::to_owned)
}

fn modal_tag(e: &El) -> Option<ModalLayer> {
    e.cold.rare_get().and_then(|r| r.data.iter().find_map(|d| d.downcast_ref::<ModalLayer>())).cloned()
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
                        id: tag.id,
                        owner: tag.owner,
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
    let mut page_overlays: Vec<(usize, El)> = Vec::new();
    for (i, e) in anchored {
        let key = anchor_key(&e);
        match key.and_then(|k| keys.iter().position(|set| set.contains(&k))) {
            Some(g) => groups[g].overlays.push(e),
            None => page_overlays.push((i, e)),
        }
    }
    let mut owned: Vec<Option<usize>> = vec![None; groups.len()];
    for i in 0..groups.len() {
        if let Some(owner) = &groups[i].owner
            && let Some(parent) = keys.iter().position(|set| set.contains(owner))
            && parent != i
        {
            owned[i] = Some(parent);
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
