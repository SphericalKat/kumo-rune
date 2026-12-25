use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, Curve, El, Icon, IntoPressHandler, Shape, Side, Transition, Tx, TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement};

use crate::base::{EASE, POPUP, SHADOW_LG, SHADOW_MD, glyph, on, ringed, say, still};
use crate::type_::{BASE, SM, weight};
use crate::ui::Ui;
use crate::{Button, Theme, icons};

const ARROW_FILL: &str = "M9.66437 2.60207L4.80758 6.97318C4.07308 7.63423 3.11989 8 2.13172 8H0V10H20V8H18.5349C17.5468 8 16.5936 7.63423 15.8591 6.97318L11.0023 2.60207C10.622 2.2598 10.0447 2.25979 9.66437 2.60207Z";
const ARROW_EDGE: &str = "M8.99542 1.85876C9.75604 1.17425 10.9106 1.17422 11.6713 1.85878L16.5281 6.22989C17.0789 6.72568 17.7938 7.00001 18.5349 7.00001L15.89 7L11.0023 2.60207C10.622 2.2598 10.0447 2.2598 9.66436 2.60207L4.77734 7L2.13171 7.00001C2.87284 7.00001 3.58774 6.72568 4.13861 6.22989L8.99542 1.85876Z";
const ARROW_STROKE: &str = "M10.3333 3.34539L5.47654 7.71648C4.55842 8.54279 3.36693 9 2.13172 9H0V8H2.13172C3.11989 8 4.07308 7.63423 4.80758 6.97318L9.66437 2.60207C10.0447 2.25979 10.622 2.2598 11.0023 2.60207L15.8591 6.97318C16.5936 7.63423 17.5468 8 18.5349 8H20V9H18.5349C17.2998 9 16.1083 8.54278 15.1901 7.71648L10.3333 3.34539Z";

/// The panel of a tooltip or a popover, with an arrow that follows the trigger.
#[expect(clippy::too_many_arguments, reason = "panel, anchor, placement and motion settings")]
fn arrowed(
    panel: El,
    ui: &Ui,
    key: &str,
    content_key: String,
    side: Side,
    align: rune::Align,
    natural: Option<(String, f32, f32)>,
    radius: f32,
    gap: f32,
    show_arrow: bool,
    k: &Theme,
) -> El {
    let shape = Shape::new()
        .fill_svg(ARROW_FILL, k.base)
        .fill_svg(ARROW_EDGE, k.arrow_edge)
        .fill_svg(ARROW_STROKE, k.arrow_stroke);
    let arrow = el().size(20.0, 10.0).shape(shape).inert().a11y_hidden();
    let placed = ui.popups.arrow(key);
    let side = placed.map_or(side, |a| a.side);
    let along = placed.map(|a| a.along);
    let holder = if !show_arrow {
        el()
    } else {
        match side {
            Side::Top | Side::Bottom => {
                let arrow = if side == Side::Top { arrow.rotate(PI) } else { arrow };
                let line = row().h(10.0).child(match along {
                    Some(x) => arrow.absolute(x - 10.0, 0.0),
                    None => arrow,
                });
                let line = if along.is_none() { line.justify_center() } else { line };
                let (top, bottom) = if side == Side::Top { (None, Some(-8.0)) } else { (Some(-8.0), None) };
                line.pin(Some(0.0), top, Some(0.0), bottom)
            }
            Side::Left | Side::Right => {
                let arrow = arrow.rotate(if side == Side::Left { FRAC_PI_2 } else { -FRAC_PI_2 });
                let line = col().w(20.0).child(match along {
                    Some(y) => arrow.absolute(0.0, y - 5.0),
                    None => arrow,
                });
                let line = if along.is_none() { line.justify_center() } else { line };
                let (left, right) = if side == Side::Left { (None, Some(-13.0)) } else { (Some(-13.0), None) };
                line.pin(left, Some(0.0), right, Some(0.0))
            }
        }
    };
    let ring = if k.dark && show_arrow { -1.0 } else { 0.0 };
    let edge = el()
        .pin(Some(-1.0 - ring), Some(-1.0 - ring), Some(-1.0 - ring), Some(-1.0 - ring))
        .radius(radius + 1.0 + ring)
        .border(1.0, k.line)
        .inert();
    let (lens, id) = (Rc::clone(&ui.lens), key.to_owned());
    let trigger = headless::trigger_key(key);
    let mut panel = panel.radius(radius).fill(k.base).shadow_outside();
    for shadow in SHADOW_MD {
        panel = panel.box_shadow(*shadow);
    }
    let preferred = side;
    panel.key(content_key).child(edge).child(holder).on_layout_any(move |rect, tx: &mut Tx| {
        let (lens, id) = (Rc::clone(&lens), id.clone());
        let trigger = trigger.clone();
        let place = move |panel_size: Option<[f32; 2]>, tx: &mut Tx| {
            let (lens, id) = (Rc::clone(&lens), id.clone());
            let trigger = trigger.clone();
            tx.read_layout_erased(trigger, move |_, anchor, tx| {
                let Some(anchor) = anchor else { return };
                let (lens, id) = (Rc::clone(&lens), id.clone());
                tx.read_layout_erased("kit-root", move |s, root, _| {
                    let Some(root) = root else { return };
                    let window = [root[0], root[1], root[0] + root[2], root[1] + root[3]];
                    let arrow = land(anchor, rect);
                    let [_, _, w, h] = rect;
                    let (w, h) = (w.max(1.0), h.max(1.0));
                    let origin = match arrow.side {
                        Side::Top => [arrow.along / w, (h + gap) / h],
                        Side::Bottom => [arrow.along / w, -gap / h],
                        Side::Left => [(w + gap) / w, arrow.along / h],
                        Side::Right => [-gap / w, arrow.along / h],
                    };
                    let [panel_w, panel_h] = panel_size.unwrap_or([w, h]);
                    let resolved = resolve_side(preferred, align, anchor, [panel_w, panel_h], window, gap, 5.0);
                    lens(s).popups.place(id, arrow, origin, resolved);
                });
            });
        };
        if let Some((key, pw, ph)) = natural.clone() {
            tx.read_layout_erased(key, move |_, body, tx| {
                place(body.map(|r| [r[2] + pw, r[3] + ph]), tx);
            });
        } else {
            place(None, tx);
        }
    })
}

/// Reads the side a popup landed on from the two rectangles.
fn land(anchor: [f32; 4], popup: [f32; 4]) -> Arrow {
    let [ax, ay, aw, ah] = anchor;
    let [x, y, w, h] = popup;
    let (cx, cy) = (ax + aw / 2.0, ay + ah / 2.0);
    let vertical = |side| Arrow { side, along: (cx - x).clamp(15.0, (w - 15.0).max(15.0)) };
    let horizontal = |side| Arrow { side, along: (cy - y).clamp(10.0, (h - 10.0).max(10.0)) };
    if y + h <= ay + 1.0 {
        vertical(Side::Top)
    } else if y >= ay + ah - 1.0 {
        vertical(Side::Bottom)
    } else if x + w <= ax + 1.0 {
        horizontal(Side::Left)
    } else {
        horizontal(Side::Right)
    }
}

fn align_offset(lo: f32, hi: f32, len: f32, align: rune::Align) -> f32 {
    match align {
        rune::Align::Start => lo,
        rune::Align::Center => lo + (hi - lo - len) * 0.5,
        rune::Align::End => hi - len,
    }
}

fn side_rect(side: Side, align: rune::Align, a: [f32; 4], w: f32, h: f32, gap: f32) -> [f32; 4] {
    let [ax, ay, aw, ah] = a;
    let x = align_offset(ax, ax + aw, w, align);
    let y = align_offset(ay, ay + ah, h, align);
    match side {
        Side::Top => [x, ay - gap - h, w, h],
        Side::Bottom => [x, ay + ah + gap, w, h],
        Side::Left => [ax - gap - w, y, w, h],
        Side::Right => [ax + aw + gap, y, w, h],
    }
}

fn side_overflow(side: Side, r: [f32; 4], win: [f32; 4], pad: f32) -> [f32; 3] {
    let [x, y, w, h] = r;
    let [l, t, rt, b] = win;
    match side {
        Side::Top => [t + pad - y, l + pad - x, x + w - (rt - pad)],
        Side::Bottom => [y + h - (b - pad), l + pad - x, x + w - (rt - pad)],
        Side::Left => [l + pad - x, t + pad - y, y + h - (b - pad)],
        Side::Right => [x + w - (rt - pad), t + pad - y, y + h - (b - pad)],
    }
}

fn resolve_side(
    preferred: Side,
    align: rune::Align,
    anchor: [f32; 4],
    size: [f32; 2],
    win: [f32; 4],
    gap: f32,
    margin: f32,
) -> Side {
    let pad = margin + 1.0;
    let opposite = match preferred {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    };
    let fallback = match preferred {
        Side::Top | Side::Bottom => [Side::Right, Side::Left],
        Side::Left | Side::Right => [Side::Bottom, Side::Top],
    };
    let same_axis = |side: Side| {
        let ov = side_overflow(side, side_rect(side, align, anchor, size[0], size[1], gap), win, pad);
        ov[0] <= 0.0
    };
    if same_axis(preferred) {
        return preferred;
    }
    if same_axis(opposite) {
        return opposite;
    }
    for side in fallback {
        let ov = side_overflow(side, side_rect(side, align, anchor, size[0], size[1], gap), win, pad);
        if ov[0] <= 0.0 {
            return side;
        }
    }
    let mut best = preferred;
    let mut best_cost = f32::INFINITY;
    for side in [preferred, opposite, fallback[0], fallback[1]] {
        let ov = side_overflow(side, side_rect(side, align, anchor, size[0], size[1], gap), win, pad);
        let cost: f32 = ov[0].max(0.0);
        if cost < best_cost {
            best_cost = cost;
            best = side;
        }
    }
    best
}

fn centered(side: Side, align: rune::Align) -> Placement {
    Placement::from_parts(side, align)
}

/// Hides a popup while its trigger is out of view, and forgets its open state when it leaves.
fn scrolled_away(lens: &Lens<Ui>, key: &str, tooltip: bool) -> BoolHandler {
    let (lens, key) = (Rc::clone(lens), key.to_owned());
    BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
        let ui = lens(s);
        ui.set_visible(&key, on);
        if !on && tooltip {
            ui.popups.tip_hide(&key, tx);
        } else if !on {
            ui.popups.pop_hover_clear(&key);
        }
        tx.instant();
    })
}

/// Seconds before a hovered trigger opens its tooltip.
const TIP_DELAY: f64 = 0.6;

/// A name or a hint that shows while the pointer rests on a control, or while the keyboard focuses it.
pub struct Tooltip<'a> {
    ui: &'a Ui,
    key: String,
    text: String,
    content: Option<El>,
    side: Side,
    align: rune::Align,
    open: bool,
    disabled: bool,
    delay: f64,
    close_delay: f64,
    arrow: bool,
    gap: f32,
    pad: (f32, f32),
}

impl<'a> Tooltip<'a> {
    /// `key` must be unique in the window.
    pub fn new(ui: &'a Ui, key: impl Into<String>, text: impl Into<String>) -> Tooltip<'a> {
        Tooltip {
            ui,
            key: key.into(),
            text: text.into(),
            content: None,
            side: Side::Top,
            align: rune::Align::Center,
            open: false,
            disabled: false,
            delay: TIP_DELAY,
            close_delay: 0.0,
            arrow: true,
            gap: 10.0,
            pad: (10.0, 6.0),
        }
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Alignment on the axis perpendicular to the side.
    pub fn align(mut self, align: rune::Align) -> Self {
        self.align = align;
        self
    }

    /// Keeps the tooltip open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Keeps the tooltip in place but off, as Kumo's `disabled` prop does.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Seconds before a hovered trigger opens the tooltip. The default is 0.6.
    pub fn delay(mut self, seconds: f64) -> Self {
        self.delay = seconds.max(0.0);
        self
    }

    /// Seconds the tooltip stays after the pointer leaves. The default is 0.
    pub fn close_delay(mut self, seconds: f64) -> Self {
        self.close_delay = seconds.max(0.0);
        self
    }

    /// An element in place of the text.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self
    }

    /// Whether the panel points at its trigger with an arrow. On unless you turn it off.
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// The gap between the trigger and the panel. 10 points unless you set it.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// The padding inside the panel, across and down. 10 and 6 unless you set them.
    pub fn padding(mut self, x: f32, y: f32) -> Self {
        self.pad = (x.max(0.0), y.max(0.0));
        self
    }

    pub fn build(self, trigger: El, k: &Theme, layer: &mut Vec<El>) -> El {
        let listening = !self.disabled && self.ui.popups.tip_open(&self.key);
        let wires = TipWires {
            lens: &self.ui.lens,
            key: &self.key,
            disabled: self.disabled,
            listening,
            delay: self.delay,
            close_delay: self.close_delay,
        };
        let tip = wires.attach(headless::Tooltip::new(self.key.clone()), trigger);
        self.surface(tip, k).build(layer)
    }

    /// The panel alone, for a trigger that [`Tips::trigger`] built.
    pub(crate) fn build_overlay(self, k: &Theme, layer: &mut Vec<El>) {
        let tip = headless::Tooltip::new(self.key.clone());
        self.surface(tip, k).build_overlay(layer);
    }

    fn surface(self, tip: headless::Tooltip, k: &Theme) -> headless::Tooltip {
        let visible = !self.disabled && self.ui.is_visible(&self.key);
        let open = !self.disabled && (self.open || self.ui.popups.tip_open(&self.key)) && visible;
        let placed_side = self.ui.popups.side(&self.key, self.side);
        let (pad_x, pad_y) = self.pad;
        let content = open.then(|| {
            let body = self.content.unwrap_or_else(|| say(self.text.clone(), SM, k.text_default).wrap());
            let body_key = format!("{}-body", self.key);
            let panel = col().px(pad_x).py(pad_y).child(body.key(body_key.clone())).inert();
            let panel = arrowed(
                panel,
                self.ui,
                &self.key,
                headless::tooltip_key(&self.key),
                self.side,
                self.align,
                Some((body_key, pad_x * 2.0, pad_y * 2.0)),
                6.0,
                self.gap,
                self.arrow,
                k,
            );
            let origin = self.ui.popups.origin(&self.key, self.side);
            let curve = Curve::tween(POPUP, EASE);
            panel.origin(origin[0], origin[1]).transition(Transition::scale(0.9)).transition_motion(curve, curve)
        });
        let tip = tip.label(self.text).open(open).floating(
            FloatingPlacement::new(centered(placed_side, self.align)).gap(self.gap).margin(5.0).fit(self.arrow),
        );
        match content {
            Some(content) => tip.content(content),
            None => tip,
        }
    }
}

/// What makes an element open and close the tooltip `key`.
struct TipWires<'a> {
    lens: &'a Lens<Ui>,
    key: &'a str,
    disabled: bool,
    /// The tooltip is open, so Escape closes it.
    listening: bool,
    delay: f64,
    close_delay: f64,
}

impl TipWires<'_> {
    fn attach(&self, tip: headless::Tooltip, trigger: El) -> headless::Tooltip {
        let TipWires { disabled, delay, close_delay, .. } = *self;
        let own = || (Rc::clone(self.lens), self.key.to_owned());
        let (lens, key) = own();
        let hover = BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
            if disabled {
                return;
            }
            let ui = lens(s);
            if on {
                ui.popups.tip_enter(&key, delay, tx);
            } else {
                ui.popups.tip_leave(&key, close_delay, tx);
            }
        });
        let (lens, key) = own();
        let focus = BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
            if disabled {
                return;
            }
            if on {
                if tx.focus_visible() {
                    lens(s).popups.tip_focus(&key, tx);
                }
            } else {
                lens(s).popups.tip_blur(&key, close_delay, tx);
            }
        });
        let (lens, key) = own();
        let mut trigger = trigger.cursor(Cursor::Default).chain_on_pressing_change_handler(BoolHandler::from_erased(
            move |s, down, tx| {
                if down {
                    lens(s).popups.tip_press(&key, tx);
                }
            },
        ));
        if self.listening {
            let (lens, key) = own();
            trigger = trigger
                .chain_on_escape_handler(TxHandler::from_erased(move |s, tx| lens(s).popups.tip_escape(&key, tx)));
        }
        trigger = trigger.on_visible_handler(scrolled_away(self.lens, self.key, true));
        tip.trigger(trigger).on_trigger_hover_handler(hover).on_trigger_focus_handler(focus)
    }
}

/// Tooltips for triggers built where no [`Ui`] is at hand, such as the rows of a virtual list.
///
/// The row calls [`Tips::trigger`]; the view around the list draws the open one with [`Tooltip::build_overlay`].
#[derive(Clone)]
pub(crate) struct Tips {
    lens: Lens<Ui>,
    prefix: String,
    open: Option<String>,
}

impl Tips {
    pub(crate) fn new(ui: &Ui, prefix: String) -> Tips {
        let open = ui.popups.open_tip().and_then(|key| key.strip_prefix(prefix.as_str())).map(str::to_owned);
        Tips { lens: Rc::clone(&ui.lens), prefix, open }
    }

    /// The part after the prefix of the tooltip that is open now.
    pub(crate) fn open(&self) -> Option<&str> {
        self.open.as_deref()
    }

    pub(crate) fn key(&self, name: &str) -> String {
        format!("{}{name}", self.prefix)
    }

    pub(crate) fn trigger(&self, name: &str, trigger: El) -> El {
        let key = self.key(name);
        let wires = TipWires {
            lens: &self.lens,
            key: &key,
            disabled: false,
            listening: self.open() == Some(name),
            delay: TIP_DELAY,
            close_delay: 0.0,
        };
        wires.attach(headless::Tooltip::new(key.clone()), trigger).build(&mut Vec::new())
    }
}

/// A small panel beside its trigger.
pub struct Popover<'a> {
    ui: &'a Ui,
    key: String,
    open: bool,
    side: Side,
    align: rune::Align,
    title: Option<String>,
    description: Option<String>,
    content: Option<El>,
    close: Option<TxHandler>,
    pad: Option<f32>,
    toggle: Option<crate::base::On<bool>>,
    hover_delay: Option<f64>,
    legacy: bool,
    width: Option<f32>,
    height: Option<f32>,
    fit: bool,
    backdrop: Option<El>,
    virtual_anchor: bool,
}

impl<'a> Popover<'a> {
    pub fn new(ui: &'a Ui, key: impl Into<String>, open: bool) -> Popover<'a> {
        Popover {
            ui,
            key: key.into(),
            open,
            side: Side::Bottom,
            align: rune::Align::Center,
            title: None,
            description: None,
            content: None,
            close: None,
            pad: None,
            toggle: None,
            hover_delay: None,
            legacy: false,
            width: None,
            height: None,
            fit: false,
            backdrop: None,
            virtual_anchor: false,
        }
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Alignment on the axis perpendicular to the side.
    pub fn align(mut self, align: rune::Align) -> Self {
        self.align = align;
        self
    }

    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = Some(text.into());
        self
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// An element under the text.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self
    }

    /// Equal padding on every side. 16 by 12 unless you set it.
    pub fn pad(mut self, points: f32) -> Self {
        self.pad = Some(points);
        self
    }

    /// Runs on Escape and on a press outside.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    /// The width of the panel, including its padding.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The height of the panel, including its padding.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Keeps the panel within the room on its side of the window.
    pub fn fit(mut self, fit: bool) -> Self {
        self.fit = fit;
        self
    }

    /// Fades the panel without scaling it, as the legacy `Popover.Content` does.
    pub fn legacy(mut self) -> Self {
        self.legacy = true;
        self
    }

    /// Opens the panel when the pointer rests on the trigger for `seconds`, and closes it when the pointer leaves.
    pub fn open_on_hover(mut self, seconds: f64) -> Self {
        self.hover_delay = Some(seconds.max(0.0));
        self
    }

    /// A full-window element under the panel. A press on it closes the popover.
    pub fn backdrop(mut self, e: El) -> Self {
        self.backdrop = Some(e);
        self
    }

    /// Uses the trigger only as the anchor: a press on it doesn't open or close the popover.
    pub fn virtual_anchor(mut self) -> Self {
        self.virtual_anchor = true;
        self
    }

    /// Opens and closes the popover: `.on_open_change(|s: &mut App, open| s.pop = open)`.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    /// A button that closes the popover when pressed.
    pub fn close_button(&self, button: Button) -> Button {
        let Some(toggle) = &self.toggle else { return button };
        let close = toggle(false);
        let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
        button.on_press(TxHandler::from_erased(move |mut s, tx| {
            lens(s.reborrow()).popups.pop_hover_clear(&key);
            close.call(s, tx);
        }))
    }

    pub fn build(self, trigger: El, k: &Theme, layer: &mut Vec<El>) -> El {
        let on_close = self.close.clone();
        let visible = self.ui.is_visible(&self.key);
        let hover_open = self.ui.popups.pop_hover_open(&self.key);
        let open = (self.open || hover_open) && visible;
        let close = self.toggle.as_ref().map(|toggle| {
            let handler = toggle(false);
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).popups.pop_hover_clear(&key);
                handler.call(s, tx);
            })
        });
        let mut trigger = trigger;
        if let Some(toggle) = &self.toggle
            && !self.virtual_anchor
        {
            let handler = toggle(!(self.open || hover_open));
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            trigger = trigger.on_press(TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).popups.pop_hover_clear(&key);
                handler.call(s, tx);
            }));
        }
        trigger = trigger.on_visible_handler(scrolled_away(&self.ui.lens, &self.key, false));
        if let Some(delay) = self.hover_delay {
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            trigger = trigger.on_hover_change_handler(BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
                let ui = lens(s);
                if on {
                    ui.popups.pop_hover_enter(&key, delay, tx);
                } else {
                    ui.popups.pop_hover_leave(&key, tx);
                }
            }));
        }
        let placed_side = self.ui.popups.side(&self.key, self.side);
        let mut pop = headless::Popover::new(self.key.clone()).open(open).modal(false).trigger(trigger).floating(
            FloatingPlacement::new(centered(placed_side, self.align))
                .gap(8.0)
                .margin(if self.fit { 4.5 } else { 5.0 })
                .fit(self.fit),
        );
        if let Some(close) = close.clone() {
            if self.hover_delay.is_some() {
                pop = pop.dismiss(headless::Dismiss::escape_only_handler(close));
            } else {
                pop = pop.on_close_handler(close);
            }
        }
        if let Some(handler) = on_close {
            pop = pop.on_close_handler(handler);
        }
        if open {
            let line = BASE.lh(24.0);
            let name = self.title.clone();
            let desc = self.description.clone();
            let (px, py) = self.pad.map_or((16.0, 12.0), |p| (p, p));
            let mut panel = col().px(px).py(py).max_w_full();
            if let Some(t) = self.title {
                panel = panel.child(say(t, weight(line, 500.0), k.text_default).wrap());
            }
            if let Some(d) = self.description {
                panel = panel.child(say(d, line, k.text_subtle).wrap());
            }
            if let Some(c) = self.content {
                panel = panel.child(c);
            }
            if let Some(w) = self.width {
                panel = panel.w(w);
            }
            if let Some(h) = self.height {
                panel = panel.h(h);
            }
            let mut panel = arrowed(
                panel,
                self.ui,
                &self.key,
                headless::content_key(&self.key),
                self.side,
                self.align,
                None,
                8.0,
                8.0,
                true,
                k,
            );
            let curve = Curve::tween(POPUP, EASE);
            if self.legacy {
                panel = panel.transition(Transition::opacity()).transition_motion(curve, curve);
            } else {
                let origin = self.ui.popups.origin(&self.key, self.side);
                panel = panel
                    .origin(origin[0], origin[1])
                    .transition(Transition::scale(0.9))
                    .transition_motion(curve, curve);
            }
            if self.hover_delay.is_some() {
                let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
                panel = panel.on_hover_change_handler(BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
                    let ui = lens(s);
                    if on {
                        ui.popups.pop_hover_enter(&key, 0.0, tx);
                    } else {
                        ui.popups.pop_hover_leave(&key, tx);
                    }
                }));
            }
            pop = pop.content(panel);
            if let Some(name) = name {
                pop = pop.label(name);
            }
            if let Some(desc) = desc {
                pop = pop.description(desc);
            }
            if let Some(mut b) = self.backdrop {
                b = b.absolute(0.0, 0.0).w_full().h_full().role("presentation").unselectable();
                if let Some(close) = close.clone() {
                    b = b.on_press(close);
                }
                layer.push(b);
            }
        }
        pop.build(layer)
    }
}

/// The surface of a menu or a list of options.
pub(crate) fn menu_surface(fill: Color, k: &Theme) -> El {
    ringed(col().min_w(144.0).radius(8.0).fill(fill), 1.0, k.line, SHADOW_LG)
}

/// One row of a menu or a list of options.
pub(crate) fn menu_row(label: &str, ink: Color, disabled: bool) -> El {
    let e = still(row())
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .unselectable()
        .child(say(label, BASE, ink).a11y_hidden().grow(1.0).shrink());
    if disabled { e.layer_opacity(0.5) } else { e }
}

/// A row of a select's or an autocomplete's list.
pub(crate) fn option_row(label: &str, selected: bool, disabled: bool, ink: Color) -> El {
    static CHECK: &Icon = &icons::CHECK;
    menu_row(label, ink, disabled)
        .mx(6.0)
        .radius(4.0)
        .cursor(Cursor::Pointer)
        .children(selected.then(|| glyph(CHECK, 14.0, ink)))
}

/// Where each popup landed beside its trigger.
#[derive(Default)]
pub(crate) struct PopupState {
    arrows: HashMap<String, Arrow>,
    origins: HashMap<String, [f32; 2]>,
    sides: HashMap<String, rune::Side>,
    tips: TipState,
    pop_hover: HashMap<String, PopHover>,
}

impl PopupState {
    /// The arrow position of the popup with `key`.
    pub(crate) fn arrow(&self, key: &str) -> Option<Arrow> {
        self.arrows.get(key).copied()
    }

    /// The scale origin of the popup with `key`.
    pub(crate) fn origin(&self, key: &str, side: rune::Side) -> [f32; 2] {
        self.origins.get(key).copied().unwrap_or_else(|| default_origin(side))
    }

    /// The side the popup with `key` landed on.
    pub(crate) fn side(&self, key: &str, preferred: rune::Side) -> rune::Side {
        self.sides.get(key).copied().unwrap_or(preferred)
    }

    /// Records where the popup with `key` landed.
    pub(crate) fn place(&mut self, key: String, arrow: Arrow, origin: [f32; 2], side: rune::Side) {
        if self.arrows.get(&key) != Some(&arrow) || self.origins.get(&key) != Some(&origin) {
            self.arrows.insert(key.clone(), arrow);
            self.origins.insert(key.clone(), origin);
        }
        if self.sides.get(&key) != Some(&side) {
            self.sides.insert(key, side);
        }
    }

    fn wake(&self, tx: &mut Tx) {
        if let Some(due) = self.next_due().min_by(f64::total_cmp) {
            tx.wake_at(due);
        }
    }

    /// The next time a tooltip or hover popover changes state.
    pub(crate) fn next_due(&self) -> impl Iterator<Item = f64> {
        let tips = self.tips.pending.iter().map(|t| t.1).chain(self.tips.closing.iter().map(|t| t.1));
        let pops = self.pop_hover.values().flat_map(|p| [p.due_open, p.due_close]).flatten();
        tips.chain(pops)
    }

    /// Advances timers for tooltips and hover popovers.
    pub(crate) fn tick(&mut self, clock: f64, invisible: &HashSet<String>, tx: &mut Tx) -> bool {
        let mut changed = false;
        if let Some((key, due)) = self.tips.pending.clone()
            && due <= clock + 1e-4
        {
            self.tips.pending = None;
            if self.tips.hover.as_deref() == Some(key.as_str()) && !invisible.contains(&key) {
                self.tips.open = Some((key, false));
                self.tips.group_until = f64::INFINITY;
                changed = true;
                tx.animated();
            }
        }
        if let Some((key, due)) = self.tips.closing.clone()
            && due <= clock + 1e-4
        {
            self.tips.closing = None;
            if self.tips.open.as_ref().is_some_and(|(k, _)| *k == key)
                && self.tips.hover.as_deref() != Some(key.as_str())
            {
                self.tips.open = None;
                self.tips.group_until = clock + GROUP_RESET;
                changed = true;
                tx.animated();
            }
        }
        let keys: Vec<String> = self.pop_hover.keys().cloned().collect();
        for key in keys {
            let visible = !invisible.contains(&key);
            let mut opened = false;
            let mut closed = false;
            if let Some(p) = self.pop_hover.get_mut(&key) {
                if p.due_open.is_some_and(|d| d <= clock + 1e-4) {
                    p.due_open = None;
                    if p.hovered && visible && !p.open {
                        p.open = true;
                        opened = true;
                    }
                }
                if p.due_close.is_some_and(|d| d <= clock + 1e-4) {
                    p.due_close = None;
                    if !p.hovered && p.open {
                        p.open = false;
                        closed = true;
                    }
                }
            }
            if opened || closed {
                changed = true;
                tx.animated();
            }
        }
        changed
    }

    pub(crate) fn open_tip(&self) -> Option<&str> {
        self.tips.open.as_ref().map(|(key, _)| key.as_str())
    }

    pub(crate) fn tip_open(&self, key: &str) -> bool {
        self.tips.open.as_ref().is_some_and(|(k, _)| k == key)
    }

    pub(crate) fn tip_enter(&mut self, key: &str, delay: f64, tx: &mut Tx) {
        self.tips.hover = Some(key.to_owned());
        self.tips.closing = None;
        if self.tip_open(key) {
            self.tips.pending = None;
            return;
        }
        self.tips.pending = None;
        let now = tx.clock();
        let grouped = self.tips.open.is_some() || now < self.tips.group_until;
        if grouped {
            self.tips.open = Some((key.to_owned(), false));
            self.tips.group_until = f64::INFINITY;
            tx.instant();
        } else if delay <= 0.0 {
            self.tips.open = Some((key.to_owned(), false));
            self.tips.group_until = f64::INFINITY;
        } else {
            self.tips.pending = Some((key.to_owned(), now + delay));
            self.wake(tx);
        }
    }

    pub(crate) fn tip_leave(&mut self, key: &str, close_delay: f64, tx: &mut Tx) {
        if self.tips.hover.as_deref() == Some(key) {
            self.tips.hover = None;
        }
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tip_open(key) {
            if close_delay <= 0.0 {
                self.close_tip(tx.clock());
            } else {
                self.tips.closing = Some((key.to_owned(), tx.clock() + close_delay));
                self.wake(tx);
            }
        }
    }

    pub(crate) fn tip_focus(&mut self, key: &str, tx: &mut Tx) {
        self.tips.pending = None;
        self.tips.closing = None;
        if self.tips.open.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.open = Some((key.to_owned(), true));
            return;
        }
        self.tips.open = Some((key.to_owned(), true));
        self.tips.group_until = f64::INFINITY;
        tx.instant();
    }

    pub(crate) fn tip_blur(&mut self, key: &str, close_delay: f64, tx: &mut Tx) {
        if self.tips.hover.as_deref() == Some(key) {
            if let Some((_, keys)) = &mut self.tips.open {
                *keys = false;
            }
            return;
        }
        if self.tip_open(key) {
            if close_delay <= 0.0 {
                self.close_tip(tx.clock());
                tx.instant();
            } else {
                self.tips.closing = Some((key.to_owned(), tx.clock() + close_delay));
                self.wake(tx);
            }
        }
    }

    pub(crate) fn tip_press(&mut self, key: &str, tx: &mut Tx) {
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tip_open(key) {
            self.close_tip(tx.clock());
            tx.instant();
        }
    }

    pub(crate) fn tip_escape(&mut self, key: &str, tx: &mut Tx) {
        self.tip_press(key, tx);
    }

    pub(crate) fn tip_hide(&mut self, key: &str, tx: &mut Tx) {
        let had = self.tip_open(key);
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tips.closing.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.closing = None;
        }
        if self.tips.hover.as_deref() == Some(key) {
            self.tips.hover = None;
        }
        if had {
            self.close_tip(tx.clock());
            tx.instant();
        }
    }

    fn close_tip(&mut self, now: f64) {
        self.tips.open = None;
        self.tips.closing = None;
        self.tips.group_until = now + GROUP_RESET;
    }

    pub(crate) fn pop_hover_open(&self, key: &str) -> bool {
        self.pop_hover.get(key).is_some_and(|p| p.open)
    }

    pub(crate) fn pop_hover_enter(&mut self, key: &str, delay: f64, tx: &mut Tx) {
        let now = tx.clock();
        let mut wake = false;
        let p = self.pop_hover.entry(key.to_owned()).or_default();
        p.hovered = true;
        p.delay = delay;
        p.due_close = None;
        if !p.open && p.due_open.is_none() {
            if delay <= 0.0 {
                p.open = true;
            } else {
                p.due_open = Some(now + delay);
                wake = true;
            }
        }
        if wake {
            self.wake(tx);
        }
    }

    pub(crate) fn pop_hover_leave(&mut self, key: &str, tx: &mut Tx) {
        let now = tx.clock();
        let mut wake = false;
        if let Some(p) = self.pop_hover.get_mut(key) {
            p.hovered = false;
            p.due_open = None;
            if p.open && p.due_close.is_none() {
                p.due_close = Some(now + HOVER_BRIDGE);
                wake = true;
            }
        }
        if wake {
            self.wake(tx);
        }
    }

    pub(crate) fn pop_hover_clear(&mut self, key: &str) {
        if let Some(p) = self.pop_hover.get_mut(key) {
            p.open = false;
            p.hovered = false;
            p.due_open = None;
            p.due_close = None;
        }
    }
}

fn default_origin(side: rune::Side) -> [f32; 2] {
    match side {
        rune::Side::Top => [0.5, 1.0],
        rune::Side::Bottom => [0.5, 0.0],
        rune::Side::Left => [1.0, 0.5],
        rune::Side::Right => [0.0, 0.5],
    }
}

#[derive(Default)]
struct TipState {
    open: Option<(String, bool)>,
    hover: Option<String>,
    pending: Option<(String, f64)>,
    closing: Option<(String, f64)>,
    group_until: f64,
}

#[derive(Default)]
struct PopHover {
    hovered: bool,
    open: bool,
    delay: f64,
    due_open: Option<f64>,
    due_close: Option<f64>,
}

/// How long a hover-opened popover waits for the pointer to cross the gap.
const HOVER_BRIDGE: f64 = 0.0;
/// How long adjacent tooltips skip their open delay after one closes.
const GROUP_RESET: f64 = 0.4;

/// Where a popup landed beside its trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arrow {
    pub side: rune::Side,
    /// The trigger's centre, along the popup's edge.
    pub along: f32,
}
