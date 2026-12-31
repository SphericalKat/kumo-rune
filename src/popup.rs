use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use rune::{
    Anim, AnyPressHandler, BoolHandler, Color, Cursor, Curve, El, EscapeBand, IntoPressHandler, Key, KeyHandler,
    LayoutHandler, PointerButton, PointerHandler, Shape, Side, StateAccess, Transition, Tx, TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement};

use crate::base::{
    Anchor, EASE, HolderLeave, Modality, On, POPUP, SHADOW_LG, SHADOW_MD, close_at_once, on, popup_holder, ringed, say,
    settle_at_once, settled, watch_window, whole_place,
};
use crate::place::{Frame, Landing, Request, Source, frame, place_rect, resolve_side};
use crate::type_::{BASE, SM, weight};
use crate::ui::Ui;
use crate::{Button, Theme};

const ARROW_FILL: &str = "M9.66437 2.60207L4.80758 6.97318C4.07308 7.63423 3.11989 8 2.13172 8H0V10H20V8H18.5349C17.5468 8 16.5936 7.63423 15.8591 6.97318L11.0023 2.60207C10.622 2.2598 10.0447 2.25979 9.66437 2.60207Z";
const ARROW_EDGE: &str = "M8.99542 1.85876C9.75604 1.17425 10.9106 1.17422 11.6713 1.85878L16.5281 6.22989C17.0789 6.72568 17.7938 7.00001 18.5349 7.00001L15.89 7L11.0023 2.60207C10.622 2.2598 10.0447 2.2598 9.66436 2.60207L4.77734 7L2.13171 7.00001C2.87284 7.00001 3.58774 6.72568 4.13861 6.22989L8.99542 1.85876Z";
const ARROW_STROKE: &str = "M10.3333 3.34539L5.47654 7.71648C4.55842 8.54279 3.36693 9 2.13172 9H0V8H2.13172C3.11989 8 4.07308 7.63423 4.80758 6.97318L9.66437 2.60207C10.0447 2.25979 10.622 2.2598 11.0023 2.60207L15.8591 6.97318C16.5936 7.63423 17.5468 8 18.5349 8H20V9H18.5349C17.2998 9 16.1083 8.54278 15.1901 7.71648L10.3333 3.34539Z";

/// Where a popover or tooltip points: its trigger, another keyed element, or a window-point rect.
#[derive(Clone, Debug)]
enum PlacementAnchor {
    Trigger,
    Key(String),
    Rect([f32; 4]),
}

/// Stores where a popup landed, the offset that keeps it inside the window, its arrow and its scale
/// origin. Returns `true` when any view-visible placement value changed.
#[expect(clippy::too_many_arguments, reason = "anchor, panel, placement and containment")]
fn store_placed(
    s: StateAccess<'_>,
    lens: &Lens<Ui>,
    id: &str,
    preferred: Side,
    align: rune::Align,
    gap: f32,
    margin: f32,
    align_offset: f32,
    contain: bool,
    show_arrow: bool,
    root: [f32; 4],
    anchor: [f32; 4],
    rect: [f32; 4],
    panel_size: Option<[f32; 2]>,
) -> bool {
    let placed =
        placement(preferred, align, gap, margin, align_offset, contain, show_arrow, root, anchor, rect, panel_size);
    let popups = &mut lens(s).popups;
    let placed_changed =
        popups.place(id.to_owned(), placed.arrow, placed.origin, placed.side, gap, [anchor, placed.visual]);
    let shift_changed = popups.set_shift(id, placed.shift);
    placed_changed || shift_changed
}

/// Where a popup with a rectangle lands: its shift, arrow, scale origin, side and rectangle after the shift.
struct Placed {
    shift: [f32; 2],
    origin: [f32; 2],
    arrow: Arrow,
    side: Side,
    anchor: [f32; 4],
    visual: [f32; 4],
}

/// The placement from the window, the anchor and the popup's rectangle. A pure function, so the first frame can use it.
#[expect(clippy::too_many_arguments, reason = "anchor, panel, placement and containment")]
fn placement(
    preferred: Side,
    align: rune::Align,
    gap: f32,
    margin: f32,
    align_offset: f32,
    contain: bool,
    show_arrow: bool,
    root: [f32; 4],
    anchor: [f32; 4],
    rect: [f32; 4],
    panel_size: Option<[f32; 2]>,
) -> Placed {
    let [_, _, w, h] = rect;
    let (w, h) = (w.max(1.0), h.max(1.0));
    let req = Request { side: preferred, align, gap, margin, align_offset, contain, beside: true, arrow: show_arrow };
    let Landing { side: resolved, align, shift: [dx, dy], collide, visual } =
        place_rect(req, Frame { root, anchor, rect }, panel_size);
    let arrow = land(anchor, visual);
    // Base UI: an aligned popup without an arrow grows from its aligned edge while the collision shift is at most
    // 1 point; otherwise from the arrow position, which is the centre without one. A panel moved over its trigger
    // by more than the gap grows from the trigger's centre on the side axis.
    let horizontal = matches!(resolved, Side::Top | Side::Bottom);
    let cross_len = if horizontal { w } else { h };
    let cross = if show_arrow {
        arrow.along / cross_len
    } else if align != rune::Align::Center && collide.abs() <= 1.0 {
        if align == rune::Align::End { 1.0 } else { 0.0 }
    } else {
        // Base UI's arrow position: the trigger's centre, measured in the panel. An align offset moves the panel,
        // so the centre moves with it.
        let anchor_mid =
            if horizontal { anchor[0] + anchor[2] / 2.0 - visual[0] } else { anchor[1] + anchor[3] / 2.0 - visual[1] };
        (anchor_mid / cross_len).clamp(0.0, 1.0)
    };
    let side = match arrow.side {
        Side::Top => (h + gap) / h,
        Side::Bottom => -gap / h,
        Side::Left => (w + gap) / w,
        Side::Right => -gap / w,
    };
    let side = if horizontal && dy.abs() > gap { (anchor[1] + anchor[3] / 2.0 - visual[1]) / h } else { side };
    let origin = if horizontal { [cross, side] } else { [side, cross] };
    Placed { shift: [dx, dy], origin, arrow, side: resolved, anchor, visual }
}

/// The placement of a popup in this build, from the layouts that settle in the same commit. `None` until the
/// popup, its anchor, its natural size and the window are all laid out.
#[expect(clippy::too_many_arguments, reason = "the same inputs as arrowed")]
fn placed_now(
    anchor: &PlacementAnchor,
    trigger: &str,
    preferred: Side,
    align: rune::Align,
    gap: f32,
    margin: f32,
    align_offset: f32,
    contain: bool,
    show_arrow: bool,
    content: &str,
    natural: Option<&(String, f32, f32)>,
) -> Option<Placed> {
    let source = match anchor {
        PlacementAnchor::Trigger => Source::Key(trigger),
        PlacementAnchor::Key(k) => Source::Key(k),
        PlacementAnchor::Rect(r) => Source::Rect(*r),
    };
    let Frame { root, anchor, rect } = frame(&source, content)?;
    let panel_size = match natural {
        Some((key, pw, ph)) => {
            let [w, h] = rune::memo::layout_size(key)?;
            Some([w + *pw, h + *ph])
        }
        None => None,
    };
    Some(placement(preferred, align, gap, margin, align_offset, contain, show_arrow, root, anchor, rect, panel_size))
}

/// The panel of a tooltip or a popover, with an arrow that follows the trigger. `inner_edge` draws the edge inside the
/// panel in dark mode, as Kumo does for all but the clipboard's tooltip. Also returns the side where the panel lands,
/// for Rune to place it on.
#[expect(clippy::too_many_arguments, reason = "panel, anchor, placement and motion settings")]
fn arrowed(
    panel: El,
    ui: &Ui,
    key: &str,
    content_key: String,
    anchor_kind: PlacementAnchor,
    side: Side,
    align: rune::Align,
    align_offset: f32,
    natural: Option<(String, f32, f32)>,
    radius: f32,
    gap: f32,
    margin: f32,
    contain: bool,
    show_arrow: bool,
    inner_edge: bool,
    k: &Theme,
) -> (El, Side) {
    let shape = Shape::new()
        .fill_svg(ARROW_FILL, k.base)
        .fill_svg(ARROW_EDGE, k.arrow_edge)
        .fill_svg(ARROW_STROKE, k.arrow_stroke);
    let arrow = el().size(20.0, 10.0).shape(shape).inert().a11y_hidden();
    // Placement always starts from the side asked for, so a popup that landed on another side returns once there is
    // room, as Floating UI does. The side of the last pass only serves until this build's layouts are there.
    let requested = side;
    let trigger = headless::trigger_key(key);
    let size_changed = rune::memo::layout_size(&content_key).zip(ui.popups.panel_rect(key)).is_some_and(
        |([w, h], [_, _, old_w, old_h])| (w.max(1.0) - old_w).abs() > 0.5 || (h.max(1.0) - old_h).abs() > 0.5,
    );
    let now = if matches!(anchor_kind, PlacementAnchor::Rect(_)) || ui.popups.arrow(key).is_none() || size_changed {
        placed_now(
            &anchor_kind,
            &trigger,
            requested,
            align,
            gap,
            margin,
            align_offset,
            contain,
            show_arrow,
            &content_key,
            natural.as_ref(),
        )
    } else {
        None
    };
    let placed = now.as_ref().map(|p| p.arrow).or_else(|| ui.popups.arrow(key));
    let landed = now.as_ref().map_or_else(|| ui.popups.side(key, requested), |p| p.side);
    let side = placed.map_or(landed, |a| a.side);
    let along = placed.map(|a| a.along);
    // A panel that covers its anchor on the side's axis has nothing for an arrow to point at.
    let covered = now.as_ref().map_or_else(|| ui.popups.covers_anchor(key, side), |p| covers(p.anchor, p.visual, side));
    let holder = if !show_arrow || covered {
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
    let ring = if k.dark && inner_edge { -1.0 } else { 0.0 };
    let edge = el()
        .pin(Some(-1.0 - ring), Some(-1.0 - ring), Some(-1.0 - ring), Some(-1.0 - ring))
        .radius(radius + 1.0 + ring)
        .border(1.0, k.line)
        .inert();
    let (lens, id) = (Rc::clone(&ui.lens), key.to_owned());
    let mut panel = panel.radius(radius).fill(k.base).shadow_outside();
    for shadow in SHADOW_MD {
        panel = panel.box_shadow(*shadow);
    }
    let (offset, origin) = match now {
        Some(p) => (p.shift, p.origin),
        None => {
            let shift = ui.popups.shift(key).unwrap_or((0.0, 0.0));
            ([shift.0, shift.1], ui.popups.origin(key, side))
        }
    };
    panel = panel.offset(offset[0], offset[1]).origin(origin[0], origin[1]);
    let preferred = requested;
    let panel = panel.key(content_key).child(edge).child(holder).on_layout_any(move |rect, tx: &mut Tx| {
        let panel_size: Rc<Cell<Option<[f32; 2]>>> = Rc::new(Cell::new(None));
        if let Some((key, pw, ph)) = natural.clone() {
            let slot = Rc::clone(&panel_size);
            tx.read_layout_erased(key, move |_, body, tx| {
                slot.set(body.map(|r| [r[2] + pw, r[3] + ph]));
                tx.live_only();
            });
        }
        let anchor_slot: Rc<Cell<Option<[f32; 4]>>> = Rc::new(Cell::new(match anchor_kind {
            PlacementAnchor::Rect(r) => Some(r),
            PlacementAnchor::Key(_) | PlacementAnchor::Trigger => None,
        }));
        match &anchor_kind {
            PlacementAnchor::Rect(_) => {}
            PlacementAnchor::Key(k) => {
                let slot = Rc::clone(&anchor_slot);
                tx.read_layout_erased(k.clone(), move |_, anchor, tx| {
                    slot.set(anchor);
                    tx.live_only();
                });
            }
            PlacementAnchor::Trigger => {
                let slot = Rc::clone(&anchor_slot);
                tx.read_layout_erased(trigger.clone(), move |_, anchor, tx| {
                    slot.set(anchor);
                    tx.live_only();
                });
            }
        }
        let (lens, id) = (Rc::clone(&lens), id.clone());
        tx.read_layout_erased("kit-root", move |s, root, tx| {
            let (Some(root), Some(anchor)) = (root, anchor_slot.get()) else {
                tx.live_only();
                return;
            };
            if !store_placed(
                s,
                &lens,
                &id,
                preferred,
                align,
                gap,
                margin,
                align_offset,
                contain,
                show_arrow,
                root,
                anchor,
                rect,
                panel_size.get(),
            ) {
                tx.live_only();
            }
        });
        tx.live_only();
    });
    (panel, landed)
}

/// Whether a panel covers its anchor along `side`'s axis.
fn covers([ax, ay, aw, ah]: [f32; 4], [px, py, pw, ph]: [f32; 4], side: Side) -> bool {
    match side {
        Side::Top | Side::Bottom => py < ay + ah && py + ph > ay,
        Side::Left | Side::Right => px < ax + aw && px + pw > ax,
    }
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

/// The motion of a tooltip panel and of its settled element. Kumo's copy hint has none.
fn panel_motion(motionless: bool) -> Anim {
    if motionless { Anim::INSTANT } else { Curve::tween_proportional(POPUP, EASE) }
}

fn centered(side: Side, align: rune::Align) -> Placement {
    Placement::from_parts(side, align)
}

/// Notes when a popup's trigger leaves view. A tooltip closes with its motion; a popover stays open
/// at the window's edge, as Kumo's does.
fn scrolled_away(lens: &Lens<Ui>, key: &str, tooltip: bool) -> BoolHandler {
    let (lens, key) = (Rc::clone(lens), key.to_owned());
    BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
        let ui = lens(s);
        let active = tooltip && ui.popups.tip_open(&key);
        let vis_changed = ui.set_visible(&key, on);
        let mut closed = false;
        if !on {
            ui.popups.gate_reset(&key);
            if tooltip {
                closed = ui.popups.tip_away(&key, tx);
            }
        }
        if !(active && vis_changed) && !closed {
            tx.live_only();
        }
    })
}

/// Seconds before a hovered trigger opens its tooltip.
const TIP_DELAY: f64 = 0.6;

/// Restarts the opening delay while the pointer moves over a trigger, and opens it when the
/// pointer comes onto a trigger that is already under it.
fn rest_on(trigger: El, lens: &Lens<Ui>, key: &str, track: bool, enter: BoolHandler) -> El {
    let (lens, key) = (Rc::clone(lens), key.to_owned());
    trigger.chain_on_pointer_move_local_handler(PointerHandler::from_erased(move |mut s, p, tx: &mut Tx| {
        if p.touch() {
            tx.live_only();
            return;
        }
        let (open, tracking_open) = {
            let ui = lens(s.reborrow());
            if track {
                ui.popups.tips.cursor.insert(key.clone(), [p.window_x, p.window_y]);
            }
            let open = ui.popups.gate_move(&key);
            ui.popups.rest(&key, [p.window_x, p.window_y], tx);
            let tracking_open = track && ui.popups.tip_open(&key);
            (open, tracking_open)
        };
        if open {
            enter.call(s, true, tx);
        }
        // A tracking tooltip places itself from the pointer while it builds, so the view must follow each move while open.
        if !(open || tracking_open) {
            tx.live_only();
        }
    }))
}

/// A hover handler that ignores a hover without a real pointer move.
fn hover_gate(
    lens: &Lens<Ui>,
    key: &str,
    still: impl Fn(&Ui, &Tx) -> bool + 'static,
    inner: BoolHandler,
) -> BoolHandler {
    let (lens, key) = (Rc::clone(lens), key.to_owned());
    BoolHandler::from_erased(move |mut s, on, tx| {
        let heard = if on {
            let still = still(lens(s.reborrow()), tx);
            lens(s.reborrow()).popups.gate_enter(&key, still)
        } else {
            lens(s.reborrow()).popups.gate_leave(&key)
        };
        if heard {
            inner.call(s, on, tx);
        } else {
            tx.live_only();
        }
    })
}

/// Follows the pointer, over this panel and over the whole window, while a popup that hovering opened is open.
fn hover_panel(panel: El, ui: &Ui, key: &str) -> El {
    let watch = Rc::clone(&ui.lens);
    let panel = watch_window(
        panel,
        PointerHandler::from_erased(move |s, p, tx: &mut Tx| {
            if !watch(s).popups.pointer_moved([p.window_x, p.window_y], tx) {
                tx.live_only();
            }
        }),
    );
    let (lens, key) = (Rc::clone(&ui.lens), key.to_owned());
    panel.on_hover_change_handler(BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
        lens(s).popups.panel_hover(&key, on, tx);
    }))
}

/// The way a Tab press moves the focus.
#[derive(Clone, Copy)]
enum Way {
    On,
    Back,
}

/// An invisible stop at one end of a popover's Tab order, as Base UI's focus guards are.
fn focus_guard(key: String, reached: impl Fn(StateAccess<'_>, &mut Tx) + 'static) -> El {
    el().key(key)
        .pin(Some(0.0), Some(0.0), None, None)
        .size(1.0, 1.0)
        .role("none")
        .a11y_hidden()
        .focusable(true)
        .no_focus_ring()
        .on_focus_change_handler(BoolHandler::from_erased(move |s, on, tx| {
            if on {
                reached(s, tx);
            } else {
                tx.live_only();
            }
        }))
}

fn guard_key(key: &str) -> String {
    format!("{key}-guard-start")
}

/// Moves the focus into a popover as it opens: to its initial focus key when that element is in the window, else to the panel.
fn focus_on_open(initial: Option<String>, content: String, by_keys: bool, tx: &mut Tx) {
    let Some(key) = initial else { return tx.focus_next_in(content, by_keys) };
    tx.read_elements_erased(move |_s, elements, tx| {
        if in_window(elements, &key) {
            tx.focus(key, by_keys);
        } else {
            tx.focus_next_in(content, by_keys);
        }
    });
}

/// Hands the focus to a popover's final focus key when that element is in the window, else to its trigger.
fn focus_after_close(
    final_focus: Option<String>,
    trigger: String,
    tx: &mut Tx,
    hand: impl Fn(&mut Tx, String) + 'static,
) {
    let Some(key) = final_focus else { return hand(tx, trigger) };
    tx.read_elements_erased(move |_s, elements, tx| {
        let target = if in_window(elements, &key) { key } else { trigger };
        hand(tx, target);
    });
}

fn in_window(elements: &[rune::ElementInfo], key: &str) -> bool {
    elements.iter().any(|e| e.path.split('/').any(|seg| seg == key))
}

/// Moves the focus into a popover as it opens, and ties its Tab order to the trigger's place in the page.
fn tab_loop(mut panel: El, ui: &Ui, key: &str, close: &TxHandler, initial: Option<String>) -> El {
    let (content, trigger) = (headless::content_key(key), headless::trigger_key(key));
    let start = {
        let (lens, content, trigger) = (Rc::clone(&ui.lens), content.clone(), trigger.clone());
        focus_guard(guard_key(key), move |s, tx| {
            let popups = &mut lens(s).popups;
            match popups.tabbing(tx.clock()) {
                Some(Way::Back) => tx.focus(trigger.clone(), true),
                Some(Way::On) => tx.focus_next_in(content.clone(), true),
                None => focus_on_open(initial.clone(), content.clone(), popups.entered_by_keys, tx),
            }
        })
    };
    let end = {
        let popup = key.to_owned();
        let (lens, close, trigger, content) = (Rc::clone(&ui.lens), close.clone(), trigger.clone(), content.clone());
        focus_guard(format!("{key}-guard-end"), move |mut s, tx| {
            let popups = &mut lens(s.reborrow()).popups;
            if popups.tabbing(tx.clock()).is_some() {
                popups.leaving = true;
                popups.mark_closed_at_once(&popup);
                close.call(s, tx);
                tx.focus(trigger.clone(), true);
            } else {
                tx.focus(content.clone(), false);
            }
        })
    };
    panel.children.insert(0, start);
    let (lens, on_panel) = (Rc::clone(&ui.lens), Rc::clone(&ui.lens));
    panel
        .child(end)
        .focusable(true)
        .tab_index(-1)
        .no_focus_ring()
        .on_focus_change_handler(BoolHandler::from_erased(move |s, on, _| on_panel(s).popups.on_panel = on))
        .chain_on_key_handler(KeyHandler::from_erased(move |s, ev, tx| {
            if ev.key != Key::Tab {
                return false;
            }
            let popups = &mut lens(s).popups;
            let back = ev.mods.shift && popups.on_panel;
            if back {
                tx.focus(trigger.clone(), true);
            } else {
                popups.tabbed = Some((tx.clock(), if ev.mods.shift { Way::Back } else { Way::On }));
            }
            back
        }))
}

/// Sends the focus from a trigger to the stop after it when Tab closed its popup.
pub(crate) fn pass_focus_on(trigger: El, ui: &Ui) -> El {
    let lens = Rc::clone(&ui.lens);
    trigger.chain_on_focus_change_handler(BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
        if on && std::mem::take(&mut lens(s).popups.leaving) {
            tx.focus_next_in("kit-root", true);
        } else {
            tx.live_only();
        }
    }))
}

/// The trigger's side of [`tab_loop`]: Tab enters the open popover, and Shift+Tab leaves and closes it. `close` is
/// there while the popover is open.
fn tab_owner(trigger: El, ui: &Ui, key: &str, close: Option<TxHandler>) -> El {
    let trigger = pass_focus_on(trigger, ui);
    let Some(close) = close else { return trigger };
    let (lens, guard, popup) = (Rc::clone(&ui.lens), guard_key(key), key.to_owned());
    trigger.chain_on_key_handler(KeyHandler::from_erased(move |mut s, ev, tx| {
        let enter = ev.key == Key::Tab && !ev.mods.shift;
        if enter {
            lens(s).popups.entered_by_keys = true;
            tx.focus(guard.clone(), false);
        } else if ev.key == Key::Tab {
            lens(s.reborrow()).popups.mark_closed_at_once(&popup);
            close.call(s, tx);
        }
        enter
    }))
}

/// Escape for a tooltip the pointer opened. It gives way to every other open popup, because those hold the focus.
const HOVERED_TIP: EscapeBand = EscapeBand::new("hovered tooltip", -1);

/// Which axis a tooltip follows the pointer along.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrackCursorAxis {
    /// Stays beside its trigger. The default.
    #[default]
    None,
    /// Follows the pointer sideways, along the trigger's edge.
    X,
    /// Follows the pointer up and down, along the trigger's edge.
    Y,
    /// Follows the pointer on both axes, pointing at it.
    Both,
}

/// A name or a hint that shows while the pointer rests on a control, or while the keyboard focuses it.
///
/// ```
/// # use kumo_rune::{Button, Theme, Tooltip, Ui};
/// struct App { ui: Ui }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui) };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let trigger = Button::new("Save").build(k);
/// let _ = Tooltip::new(&app.ui, "save", "Save changes").build(trigger, k, &mut layer);
/// ```
pub struct Tooltip<'a> {
    ui: &'a Ui,
    key: String,
    text: String,
    content: Option<El>,
    side: Side,
    align: rune::Align,
    open: bool,
    disabled: bool,
    group: Option<String>,
    delay: f64,
    close_delay: f64,
    arrow: bool,
    gap: f32,
    pad: (f32, f32),
    disable_hoverable: bool,
    track: TrackCursorAxis,
    on_open: Option<On<bool>>,
    on_complete: Option<On<bool>>,
    closes_on_press: bool,
    motionless: bool,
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
            group: None,
            delay: TIP_DELAY,
            close_delay: 0.0,
            arrow: true,
            gap: 10.0,
            pad: (10.0, 6.0),
            disable_hoverable: false,
            track: TrackCursorAxis::None,
            on_open: None,
            on_complete: None,
            closes_on_press: true,
            motionless: false,
        }
    }

    /// The preferred side of the panel. Top by default.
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

    /// Puts the tooltip in a group. After one tooltip of a group opens, the others open without a delay.
    pub fn group(mut self, key: impl Into<String>) -> Self {
        self.group = Some(key.into());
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

    /// Runs with `true` when the tooltip opens and `false` when it closes.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open = Some(on(f));
        self
    }

    /// Runs after the tooltip's opening or closing motion ends.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_complete = Some(on(f));
        self
    }

    /// Stops the tooltip panel from being hovered: leaving the trigger closes it, even if the
    /// pointer crosses the panel.
    pub fn disable_hoverable_popup(mut self, disable: bool) -> Self {
        self.disable_hoverable = disable;
        self
    }

    /// Opens and closes the panel without motion, as Kumo's copy hint does.
    pub(crate) fn without_motion(mut self) -> Self {
        self.motionless = true;
        self
    }

    /// Keeps the tooltip open when its trigger is pressed. Kumo's copy tooltip does this until the copy lands.
    pub(crate) fn keeps_open_on_press(mut self) -> Self {
        self.closes_on_press = false;
        self
    }

    /// Makes the tooltip follow the pointer along an axis while it is open.
    pub fn track_cursor_axis(mut self, axis: TrackCursorAxis) -> Self {
        self.track = axis;
        self
    }

    pub fn build(self, trigger: El, k: &Theme, layer: &mut Vec<El>) -> El {
        let popups = &self.ui.popups;
        let wires = TipWires {
            lens: &self.ui.lens,
            key: &self.key,
            group: self.group.as_deref(),
            disabled: self.disabled,
            focused: (self.open || popups.tip_open(&self.key)).then(|| popups.tip_focused(&self.key)),
            delay: self.delay,
            close_delay: self.close_delay,
            place: (self.side, self.align, self.gap),
            hoverable: !self.disable_hoverable,
            track: self.track,
            on_open: self.on_open.clone(),
            on_complete: self.on_complete.clone(),
            closes_on_press: self.closes_on_press,
        };
        let tip = wires.attach(headless::Tooltip::new(self.key.clone()), trigger);
        let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
        let curve = panel_motion(self.motionless);
        let shown = self.open || self.ui.popups.tip_open(&self.key);
        // A tooltip that is cut off has reported its end already.
        let cut = !shown && self.ui.popups.tips.cut.as_ref().is_some_and(|(key, _)| *key == self.key);
        let exit = if cut { Anim::INSTANT } else { curve };
        if let Some(settle) = settled(&self.key, shown, curve, exit, self.on_complete.as_ref()) {
            layer.push(
                el().key(format!("{}-host", self.key))
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .inert()
                    .a11y_hidden()
                    .child(settle),
            );
        }
        let notify = self.on_open.is_some() && !self.ui.popups.tips.ready.is_empty();
        if notify {
            layer.push(
                el().key(format!("{}-notify", self.key))
                    .absolute(0.0, 0.0)
                    .size(1.0, 1.0)
                    .inert()
                    .a11y_hidden()
                    .chain_on_layout_handler(deliver_changes(Rc::clone(&lens))),
            );
        }
        let trigger = self.surface(tip, k).build(layer);
        trigger.on_unmount_handler(trigger_gone(lens, key))
    }

    /// The panel alone, for a trigger that [`Tips::trigger`] built.
    pub(crate) fn build_overlay(self, k: &Theme, layer: &mut Vec<El>) {
        let tip = headless::Tooltip::new(self.key.clone());
        self.surface(tip, k).build_overlay(layer);
    }

    /// The rectangle a tooltip that tracks the pointer is placed against: a line or a point where the pointer is.
    /// `None` while it stays beside its trigger.
    fn tracked_rect(&self) -> Option<[f32; 4]> {
        let [x, y, w, h] = *self.ui.popups.triggers.get(&self.key)?;
        let [px, py] = *self.ui.popups.tips.cursor.get(&self.key)?;
        match self.track {
            TrackCursorAxis::None => None,
            TrackCursorAxis::X => Some([px, y, 0.0, h]),
            TrackCursorAxis::Y => Some([x, py, w, 0.0]),
            TrackCursorAxis::Both => Some([px, py, 0.0, 0.0]),
        }
    }

    fn surface(self, tip: headless::Tooltip, k: &Theme) -> headless::Tooltip {
        let motionless = self.motionless;
        // A tooltip that the app holds open stays beside its trigger out of view, as Kumo's does.
        let hovered = self.ui.popups.tip_open(&self.key) && self.ui.is_visible(&self.key);
        let open = !self.disabled && (self.open || hovered);
        let mut landed_side = self.ui.popups.side(&self.key, self.side);
        let (pad_x, pad_y) = self.pad;
        let cut = !open && self.ui.popups.tips.cut.as_ref().is_some_and(|(key, _)| *key == self.key);
        let tracked = self.tracked_rect();
        let content = (open || cut).then(|| {
            // Kumo gives a wrapped tooltip the whole available width; Rune shrinks it to its longest line.
            let stretch = self.content.is_none().then_some(()).and_then(|()| {
                let avail = rune::memo::window_size().map_or(f32::INFINITY, |(w, _)| w - 10.0);
                (rune::text::measure(&self.text, &[], SM, None).0 + 2.0 * pad_x > avail).then_some(avail)
            });
            let body = self.content.unwrap_or_else(|| say(self.text.clone(), SM, k.text_default).wrap());
            let body_key = format!("{}-body", self.key);
            let mut panel = col().px(pad_x).py(pad_y).child(body.key(body_key.clone()));
            if let Some(w) = stretch {
                panel = panel.w(w);
            }
            if self.open {
                let (lens, key, group) = (Rc::clone(&self.ui.lens), self.key.clone(), self.group.clone());
                panel = panel.on_mount_handler(TxHandler::from_erased(move |s, _| {
                    let tips = &mut lens(s).popups.tips;
                    tips.join(&key, group.as_deref());
                    tips.held.insert(key.clone());
                }));
            }
            {
                let (lens, key, controlled_open) = (Rc::clone(&self.ui.lens), self.key.clone(), self.open);
                panel = panel.on_unmount_handler(TxHandler::from_erased(move |s, tx| {
                    let popups = &mut lens(s).popups;
                    popups.panel_unmounted(&key);
                    if controlled_open {
                        popups.tips.held.remove(&key);
                        popups.tips.cool(&key, tx.clock());
                    }
                }));
            }
            let anchor = tracked.map_or(PlacementAnchor::Trigger, PlacementAnchor::Rect);
            let (panel, landed) = arrowed(
                panel,
                self.ui,
                &self.key,
                headless::tooltip_key(&self.key),
                anchor,
                self.side,
                self.align,
                0.0,
                Some((body_key, pad_x * 2.0, pad_y * 2.0)),
                6.0,
                self.gap,
                5.0,
                true,
                self.arrow,
                self.arrow,
                k,
            );
            landed_side = landed;
            let curve = panel_motion(motionless);
            let escape = {
                let (lens, key, done) = (Rc::clone(&self.ui.lens), self.key.clone(), self.on_complete.clone());
                TxHandler::from_erased(move |s, tx| close_now(&lens, &key, done.as_ref(), s, tx))
            };
            let tips = &self.ui.popups.tips;
            let sudden = tips.sudden && !self.open;
            // A tooltip that is not hoverable closes on the trigger leave, and entering its panel does not hold it open.
            let mut panel = if self.disable_hoverable { panel } else { hover_panel(panel, self.ui, &self.key) };
            if cut {
                panel = panel.opacity(0.0).instant_changes().inert();
            }
            panel
                .focusable(true)
                .tab_index(-1)
                .no_focus_ring()
                .on_press(TxHandler::from_erased(|_, _| {}))
                .chain_on_escape_handler(escape)
                .escape_band(HOVERED_TIP)
                .transition(Transition::scale(0.9))
                .transition_motion(if sudden { Anim::INSTANT } else { curve }, if cut { Anim::INSTANT } else { curve })
                // Kumo moves the positioner at once; only the popup's scale and opacity ease.
                .offset_motion(Anim::INSTANT)
        });
        let tip = tip.label(self.text).open(open || cut).floating(
            FloatingPlacement::new(centered(landed_side, self.align))
                .gap(self.ui.popups.whole_gap(&self.key, landed_side, self.gap))
                .margin(5.0)
                .shift(false)
                // Kumo caps the tooltip's width, never its height, so it may overhang the window bottom.
                .fit(false),
        );
        let tip = match tracked {
            Some(rect) => tip.anchor_rect(rect),
            None => tip,
        };
        match content {
            Some(content) => tip.content(content),
            None => tip,
        }
    }
}

/// Calls the open-change callbacks that tooltips queued in a timer, where no app state is at hand.
///
/// A tooltip builds this element for the frame that queued the calls. Rune runs its layout handler once after the
/// element first lays out, so the calls reach the app's state in that frame.
fn deliver_changes(lens: Lens<Ui>) -> LayoutHandler {
    LayoutHandler::from_erased(move |mut s, _, tx| {
        let calls = std::mem::take(&mut lens(s.reborrow()).popups.tips.ready);
        for (cb, open) in calls {
            cb(open).call(s.reborrow(), tx);
        }
    })
}

/// Closes the tooltip `key` without motion, for Escape, a press on its trigger and a focus that leaves it.
///
/// Kumo removes the popup at once in these cases, and reports both changes in that frame. A settled element cannot
/// see an instant close, so this reports the end itself.
fn close_now(lens: &Lens<Ui>, key: &str, done: Option<&On<bool>>, mut s: StateAccess<'_>, tx: &mut Tx) {
    let open = lens(s.reborrow()).popups.tip_open(key);
    lens(s.reborrow()).popups.tip_press(key, tx);
    if open {
        let calls = std::mem::take(&mut lens(s.reborrow()).popups.tips.ready);
        for (cb, open) in calls {
            cb(open).call(s.reborrow(), tx);
        }
        if let Some(done) = done {
            done(false).call(s, tx);
        }
    }
}

thread_local! {
    /// The panels of open tooltips whose trigger left the page in this frame.
    static ORPHANS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Closes the tooltip `key` without motion, because its trigger left the page.
///
/// Rune has started the closing motion of the panel by then, so [`orphans`] draws the panel unseen in the next frame.
/// Not in this one: a second pass over the page in one frame stops every `animated_width` that has just begun.
fn trigger_gone(lens: Lens<Ui>, key: String) -> TxHandler {
    TxHandler::from_erased(move |s, tx| {
        tx.live_only();
        let popups = &mut lens(s).popups;
        let cut = popups.tips.cut.as_ref().is_some_and(|(cut, _)| *cut == key);
        if !cut && !popups.tip_open(&key) {
            popups.tip_hide(&key, tx);
            return;
        }
        let (lens, key) = (Rc::clone(&lens), key.clone());
        tx.after_presented_erased(move |s, _, tx| {
            ORPHANS.with_borrow_mut(|all| all.push(headless::tooltip_key(&key)));
            lens(s).popups.tip_hide(&key, tx);
        });
    })
}

/// Unseen panels that take the place of the tooltips whose trigger left the page.
pub(crate) fn orphans() -> impl Iterator<Item = El> {
    let unseen =
        |key| el().key(key).absolute(0.0, 0.0).size(0.0, 0.0).opacity(0.0).instant_changes().inert().a11y_hidden();
    ORPHANS.take().into_iter().map(unseen)
}

/// What makes an element open and close the tooltip `key`.
struct TipWires<'a> {
    lens: &'a Lens<Ui>,
    key: &'a str,
    group: Option<&'a str>,
    disabled: bool,
    /// While the tooltip is open: whether the keyboard focus opened it.
    focused: Option<bool>,
    delay: f64,
    close_delay: f64,
    /// The side, the alignment and the gap of the panel.
    place: (Side, rune::Align, f32),
    hoverable: bool,
    track: TrackCursorAxis,
    on_open: Option<On<bool>>,
    on_complete: Option<On<bool>>,
    /// Whether a press on the trigger closes the tooltip. A clipboard copy keeps it open until the copy lands.
    closes_on_press: bool,
}

impl TipWires<'_> {
    fn attach(&self, tip: headless::Tooltip, trigger: El) -> headless::Tooltip {
        let TipWires { disabled, delay, close_delay, place, hoverable, track, closes_on_press, .. } = *self;
        let use_bridge = hoverable && track != TrackCursorAxis::Both;
        let own = || (Rc::clone(self.lens), self.key.to_owned(), self.group.map(str::to_owned));
        let (lens, key, group) = own();
        let on_open = self.on_open.clone();
        let hover = BoolHandler::from_erased(move |mut s, on, tx: &mut Tx| {
            if disabled {
                tx.live_only();
                return;
            }
            lens(s.reborrow()).popups.tips.set_callbacks(&key, on_open.clone());
            let ui = lens(s);
            let changed = if on {
                foresee(&lens, &key, place, tx);
                ui.popups.tips.join(&key, group.as_deref());
                ui.popups.tip_enter(&key, delay, tx)
            } else if use_bridge {
                ui.popups.tip_leave(&key, close_delay, tx)
            } else {
                ui.popups.tip_leave_direct(&key, close_delay, tx)
            };
            if !changed {
                tx.live_only();
            }
        });
        let (lens, key, group) = own();
        let on_open = self.on_open.clone();
        let done = self.on_complete.clone();
        let focus = BoolHandler::from_erased(move |mut s, on, tx: &mut Tx| {
            if disabled {
                tx.live_only();
                return;
            }
            lens(s.reborrow()).popups.tips.set_callbacks(&key, on_open.clone());
            if on {
                if tx.focus_visible() {
                    let ui = lens(s);
                    ui.popups.tips.join(&key, group.as_deref());
                    ui.popups.tip_focus(&key, tx);
                } else {
                    tx.live_only();
                }
            } else if lens(s.reborrow()).popups.tip_focused(&key) {
                close_now(&lens, &key, done.as_ref(), s, tx);
            } else if lens(s.reborrow()).popups.tip_open(&key) {
                lens(s).popups.tip_blur(&key, tx);
            } else {
                tx.live_only();
            }
        });
        let (lens, key, _) = own();
        let done = self.on_complete.clone();
        // A button keeps its hand: in Kumo its `cursor-pointer` wins over the tooltip's `cursor-default`.
        let cursor = trigger.handlers.cursor.unwrap_or(Cursor::Default);
        let mut trigger = trigger.cursor(cursor).chain_on_pressing_change_handler(BoolHandler::from_erased(
            move |mut s, down, tx| {
                if down && closes_on_press && lens(s.reborrow()).popups.tip_open(&key) {
                    close_now(&lens, &key, done.as_ref(), s, tx);
                } else {
                    tx.live_only();
                }
            },
        ));
        if let Some(focused) = self.focused {
            let (lens, key, _) = own();
            let done = self.on_complete.clone();
            trigger = trigger
                .chain_on_escape_handler(TxHandler::from_erased(move |s, tx| {
                    close_now(&lens, &key, done.as_ref(), s, tx)
                }))
                .escape_band(if focused { EscapeBand::TOOLTIP } else { HOVERED_TIP });
        }
        let hover = if disabled {
            hover
        } else {
            trigger = rest_on(trigger, self.lens, self.key, track != TrackCursorAxis::None, hover.clone());
            let id = self.key.to_owned();
            hover_gate(self.lens, self.key, move |ui, tx| delay <= 0.0 || ui.popups.tip_warm(&id, tx.clock()), hover)
        };
        trigger = trigger.on_visible_handler(scrolled_away(self.lens, self.key, true));
        tip.trigger(trigger).on_trigger_hover_handler(hover).on_trigger_focus_handler(focus)
    }
}

/// Finds the side a tooltip will land on before it opens, so that its first frame already grows from its trigger.
fn foresee(lens: &Lens<Ui>, key: &str, (side, align, gap): (Side, rune::Align, f32), tx: &mut Tx) {
    /// About one line of text, with its padding.
    const SIZE: [f32; 2] = [80.0, 30.6];
    let anchor_slot: Rc<Cell<Option<[f32; 4]>>> = Rc::new(Cell::new(None));
    let slot = Rc::clone(&anchor_slot);
    tx.read_layout_erased(headless::trigger_key(key), move |_, anchor, tx| {
        slot.set(anchor);
        tx.live_only();
    });
    let (lens, id) = (Rc::clone(lens), key.to_owned());
    tx.read_layout_erased("kit-root", move |s, root, tx| {
        let (Some([x, y, w, h]), Some(anchor)) = (root, anchor_slot.get()) else {
            tx.live_only();
            return;
        };
        let landed = resolve_side(side, align, anchor, SIZE, [x, y, x + w, y + h], gap, 5.0, true);
        let origin = match landed {
            Side::Top => [0.5, 1.0 + gap / SIZE[1]],
            Side::Bottom => [0.5, -gap / SIZE[1]],
            Side::Left => [1.0 + gap / SIZE[0], 0.5],
            Side::Right => [-gap / SIZE[0], 0.5],
        };
        let popups = &mut lens(s).popups;
        let open = popups.tip_open(&id) || popups.tips.held.contains(&id);
        popups.set_trigger_rect(&id, anchor);
        popups.foresee(id, origin, landed);
        if !open {
            tx.live_only();
        }
    });
}

/// Tooltips for triggers built where no [`Ui`] is at hand, such as the rows of a virtual list.
///
/// The row calls [`Tips::trigger`]; the view around the list draws the open one with [`Tooltip::build_overlay`].
#[derive(Clone)]
pub(crate) struct Tips {
    lens: Lens<Ui>,
    prefix: String,
    open: Option<String>,
    /// Whether the keyboard focus opened it. Nothing for one that is cut and waits unseen for its removal.
    focused: Option<bool>,
}

impl Tips {
    pub(crate) fn new(ui: &Ui, prefix: String) -> Tips {
        let (key, focused) = ui.popups.drawn_tooltip(&prefix).unwrap_or_default();
        let open = key.strip_prefix(prefix.as_str()).map(str::to_owned);
        Tips { lens: Rc::clone(&ui.lens), prefix, open, focused }
    }

    /// The part after the prefix of the tooltip to draw now.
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
            group: None,
            disabled: false,
            focused: self.focused.filter(|_| self.open() == Some(name)),
            delay: TIP_DELAY,
            close_delay: 0.0,
            place: (Side::Top, rune::Align::Center, 10.0),
            hoverable: true,
            track: TrackCursorAxis::None,
            on_open: None,
            on_complete: None,
            closes_on_press: true,
        };
        let trigger = wires.attach(headless::Tooltip::new(key.clone()), trigger).build(&mut Vec::new());
        trigger.on_unmount_handler(trigger_gone(Rc::clone(&self.lens), key))
    }
}

/// A small panel beside its trigger.
///
/// ```
/// # use kumo_rune::{Button, Text, Theme, Ui, Popover};
/// struct App { ui: Ui }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui) };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let trigger = Button::new("Info").build(k);
/// let body = Text::new("Details").build(k);
/// let _ = Popover::new(&app.ui, "info", false).content(body).build(trigger, k, &mut layer);
/// ```
pub struct Popover<'a> {
    ui: &'a Ui,
    key: String,
    open: bool,
    side: Side,
    align: rune::Align,
    title: Option<String>,
    label: Option<String>,
    description: Option<String>,
    content: Option<El>,
    close: Option<TxHandler>,
    pad: Option<f32>,
    toggle: Option<crate::base::On<bool>>,
    complete: Option<On<bool>>,
    hover_delay: Option<f64>,
    close_delay: f64,
    legacy: bool,
    width: Option<f32>,
    height: Option<f32>,
    fit: bool,
    arrow: bool,
    gap: f32,
    align_offset: f32,
    anchor: Option<Anchor>,
    initial_focus: Option<String>,
    final_focus: Option<String>,
    modality: Modality,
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
            label: None,
            description: None,
            content: None,
            close: None,
            pad: None,
            toggle: None,
            complete: None,
            hover_delay: None,
            close_delay: 0.0,
            legacy: false,
            width: None,
            height: None,
            fit: false,
            arrow: true,
            gap: 8.0,
            align_offset: 0.0,
            anchor: None,
            initial_focus: None,
            final_focus: None,
            modality: Modality::NonModal,
            backdrop: None,
            virtual_anchor: false,
        }
    }

    /// The preferred side of the panel. Bottom by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Alignment on the axis perpendicular to the side.
    pub fn align(mut self, align: rune::Align) -> Self {
        self.align = align;
        self
    }

    /// The heading at the top of the panel. It is also the panel's accessible name.
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = Some(text.into());
        self
    }

    /// Names the panel for screen readers when it shows no title.
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// The text under the title in the subtle colour. It is also the panel's accessible description.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// An element under the text.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self
    }

    /// Sets the same padding on every side in points. Without it the padding is 16 points across and
    /// 12 down.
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

    /// Set `false` to hide the arrow.
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// Distance from the trigger. The default is 8 points.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Shifts the panel along the trigger's edge by this many points. A positive value moves a panel aligned to the
    /// start toward the end, and a panel aligned to the end toward the start. Zero by default.
    pub fn align_offset(mut self, points: f32) -> Self {
        self.align_offset = points;
        self
    }

    /// Places the panel next to another element by key, or next to a rectangle in window points, instead of
    /// the trigger.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = Some(anchor.into());
        self
    }

    /// What the page outside the open panel may do. The default is [`Modality::NonModal`].
    pub fn modal(mut self, modality: Modality) -> Self {
        self.modality = modality;
        self
    }

    /// Fades the panel without scaling it, as the legacy `Popover.Content` does.
    pub fn legacy(mut self) -> Self {
        self.legacy = true;
        self
    }

    /// The key of the control that takes the focus when the panel opens by the mouse or a key.
    /// Without it, the panel takes the focus. A panel opened by hover takes no focus.
    pub fn initial_focus(mut self, key: impl Into<String>) -> Self {
        self.initial_focus = Some(key.into());
        self
    }

    /// The key of the control that takes the focus when the panel closes. Without it, or when the
    /// key is not in the window, the trigger takes the focus.
    pub fn final_focus(mut self, key: impl Into<String>) -> Self {
        self.final_focus = Some(key.into());
        self
    }

    /// Opens the panel when the pointer rests on the trigger, and closes it when the pointer leaves.
    /// Pass the delay in seconds, or `None` for 0.3 seconds.
    pub fn open_on_hover(mut self, seconds: impl Into<Option<f64>>) -> Self {
        self.hover_delay = Some(seconds.into().unwrap_or(0.3).max(0.0));
        self
    }

    /// Seconds a hover-opened panel stays after the pointer leaves. The default is 0.
    pub fn close_delay(mut self, seconds: f64) -> Self {
        self.close_delay = seconds.max(0.0);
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

    /// Runs after the popover's opening or closing motion ends.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.complete = Some(on(f));
        self
    }

    pub(crate) fn on_open_handler(mut self, toggle: crate::base::On<bool>) -> Self {
        self.toggle = Some(toggle);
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
        let hover_open = self.ui.popups.pop_hover_open(&self.key);
        let open = self.open || hover_open;
        let exit_at_once = !open && self.ui.popups.closed_at_once(&self.key);
        let curve = Curve::tween_proportional(POPUP, EASE);
        let enter: Anim = if self.ui.popups.entering_at_once(&self.key) { Anim::INSTANT } else { curve };
        let exit: Anim = if exit_at_once { Anim::INSTANT } else { curve };
        let close = self.toggle.as_ref().map(|toggle| {
            let handler = toggle(false);
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).popups.pop_hover_clear(&key);
                handler.call(s, tx);
            })
        });
        let settle_done = self.complete.clone();
        let close_now = self.toggle.clone().map(|toggle| {
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            let done = settle_done.clone();
            TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).popups.pop_hover_clear(&key);
                lens(s.reborrow()).popups.mark_closed_at_once(&key);
                close_at_once(&toggle, done.as_ref(), s, tx);
            })
        });
        let instant_close = close_now.clone().or_else(|| close.clone());
        let mut trigger = trigger;
        if let Some(toggle) = &self.toggle
            && !self.virtual_anchor
        {
            let (show, hide) = (toggle(true), toggle(false));
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            let pressed_open = self.open;
            let (toggle_on, complete) = (toggle.clone(), settle_done.clone());
            trigger = trigger.on_press(TxHandler::from_erased(move |mut s, tx| {
                let popups = &mut lens(s.reborrow()).popups;
                let stick = popups.pop_just_hovered(&key, tx.clock());
                let hovered = popups.pop_hover_open(&key);
                popups.pop_hover_clear(&key);
                popups.unmark_closed_at_once(&key);
                popups.entered_by_keys = tx.by_keys();
                if tx.by_keys() && !open {
                    popups.begin_opening_at_once(&key);
                }
                if !open || (hovered && stick) {
                    tx.focus(guard_key(&key), false);
                }
                if pressed_open || (hovered && !stick) {
                    if tx.by_keys() {
                        lens(s.reborrow()).popups.mark_closed_at_once(&key);
                        close_at_once(&toggle_on, complete.as_ref(), s, tx);
                    } else {
                        hide.call(s, tx);
                    }
                } else if tx.by_keys() {
                    settle_at_once(true, Some(&toggle_on), complete.as_ref(), s, tx);
                } else {
                    show.call(s, tx);
                }
            }));
        }
        let dismiss = on_close.or_else(|| close.clone());
        let scrim_close = (self.modality == Modality::Modal && !hover_open).then(|| dismiss.clone()).flatten();
        trigger = trigger.on_visible_handler(scrolled_away(&self.ui.lens, &self.key, false));
        trigger = tab_owner(trigger, self.ui, &self.key, instant_close.clone().filter(|_| open && !hover_open));
        if let Some(delay) = self.hover_delay {
            let (lens, key, close_delay) = (Rc::clone(&self.ui.lens), self.key.clone(), self.close_delay);
            let hover = BoolHandler::from_erased(move |s, on, tx: &mut Tx| {
                let ui = lens(s);
                let changed = if on {
                    ui.popups.pop_hover_enter(&key, delay, tx)
                } else {
                    ui.popups.pop_hover_leave(&key, close_delay, tx)
                };
                if !changed {
                    tx.live_only();
                }
            });
            trigger = rest_on(trigger, &self.ui.lens, &self.key, false, hover.clone());
            let gated = hover_gate(&self.ui.lens, &self.key, move |_, _| delay <= 0.0, hover);
            trigger = trigger.on_hover_change_handler(gated);
        }
        let mut landed_side = self.ui.popups.side(&self.key, self.side);
        trigger = trigger.chain_on_layout_handler(LayoutHandler::from_erased({
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            move |s, rect, tx| {
                lens(s).popups.set_trigger_rect(&key, rect);
                tx.live_only();
            }
        }));
        let margin = if self.fit { 4.5 } else { 5.0 };
        let mut pop = headless::Popover::new(self.key.clone()).open(open).modal(false).trigger(trigger);
        if open {
            let line = BASE.lh(24.0);
            let name = self.label.or_else(|| self.title.clone());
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
            let anchor_kind = match &self.anchor {
                None => PlacementAnchor::Trigger,
                Some(Anchor::Key(k)) => PlacementAnchor::Key(k.clone()),
                Some(Anchor::Rect(r)) => PlacementAnchor::Rect(*r),
            };
            let (mut panel, landed) = arrowed(
                panel,
                self.ui,
                &self.key,
                headless::content_key(&self.key),
                anchor_kind,
                self.side,
                self.align,
                self.align_offset,
                None,
                8.0,
                self.gap,
                margin,
                true,
                self.arrow,
                true,
                k,
            );
            landed_side = landed;
            if self.ui.popups.panel_entering(&self.key) {
                panel = panel.instant_entrances();
            }
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            panel = panel.on_mount_handler(TxHandler::from_erased(move |s, _| {
                lens(s).popups.panel_mounted(&key);
            }));
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            panel = panel.on_unmount_handler(TxHandler::from_erased(move |s, _| {
                lens(s).popups.panel_unmounted(&key);
            }));
            if self.legacy {
                panel = panel.transition(Transition::opacity()).transition_motion(enter, exit);
            } else {
                panel = panel.transition(Transition::scale(0.9)).transition_motion(enter, exit);
            }
            if hover_open {
                panel = hover_panel(panel, self.ui, &self.key);
            }
            if let Some(close) = dismiss {
                let (lens, key, outside) = (Rc::clone(&self.ui.lens), self.key.clone(), close.clone());
                let final_focus = self.final_focus.clone();
                let instant = instant_close.clone().unwrap_or_else(|| close.clone());
                let (escape, tab_close) = (instant.clone(), instant.clone());
                let content = headless::content_key(&self.key);
                panel = panel.on_any_press_handler(AnyPressHandler::from_erased(move |mut s, button, p, tx| {
                    if button == PointerButton::Primary
                        && lens(s.reborrow()).popups.pressed_outside(&key, [p.window_x, p.window_y], tx.clock())
                    {
                        lens(s.reborrow()).popups.pop_hover_clear(&key);
                        let opened_by_keys = lens(s.reborrow()).popups.entered_by_keys;
                        // A press that takes the focus out of the popover closes it at once, any other press with motion.
                        // Another popup's trigger counts as a place that takes no focus, as in Base UI.
                        let (outside, held, instant) = (outside.clone(), tx.focus_within(&content), instant.clone());
                        let (owner, back) = (headless::trigger_key(&key), final_focus.clone());
                        tx.read_elements_erased(move |s, elements, tx| {
                            if held && press_takes_focus(elements, [p.window_x, p.window_y]) {
                                instant.call(s, tx);
                            } else {
                                outside.call(s, tx);
                                if held {
                                    let target = back.filter(|k| in_window(elements, k)).unwrap_or(owner);
                                    tx.return_focus(target, opened_by_keys);
                                }
                            }
                        });
                    }
                }));
                if !hover_open {
                    panel = tab_loop(panel, self.ui, &self.key, &tab_close, self.initial_focus.clone());
                }
                let (owner, back) = (headless::trigger_key(&self.key), self.final_focus.clone());
                panel = panel.chain_on_escape_handler(TxHandler::from_erased(move |s, tx| {
                    if !hover_open {
                        focus_after_close(back.clone(), owner.clone(), tx, |tx, key| tx.return_focus(key, true));
                    }
                    escape.call(s, tx);
                }));
            }
            pop = pop.content(panel);
            if let Some(name) = name {
                pop = pop.label(name);
            }
            if let Some(desc) = desc {
                pop = pop.description(desc);
            }
            if let Some(b) = self.backdrop {
                layer.push(b.absolute(0.0, 0.0).w_full().h_full().role("presentation").unselectable().hit());
            } else if let Some(close) = scrim_close {
                // Modal: a press outside closes the popover, and nothing else on the page gets the pointer.
                let scrim = el().key(format!("{}-scrim", self.key)).absolute(0.0, 0.0).w_full().h_full();
                layer.push(scrim.role("presentation").unselectable().hit().on_press(close));
            }
        }
        if let Some(settle) = settled(&self.key, open, enter, exit, self.complete.as_ref()) {
            layer.push(
                el().key(format!("{}-host", self.key))
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .inert()
                    .a11y_hidden()
                    .child(settle),
            );
        }
        pop = pop.floating(
            FloatingPlacement::new(centered(landed_side, self.align))
                .gap(self.ui.popups.whole_gap(&self.key, landed_side, self.gap))
                .margin(margin)
                .shift(false)
                .fit(self.fit),
        );
        let mut own = Vec::new();
        let trigger = pop.build(&mut own);
        let leave = self
            .ui
            .popups
            .panel_rect(&self.key)
            .zip(rune::memo::window_size())
            .filter(|(_, (ww, wh))| *ww > 0.0 && *wh > 0.0)
            .map(|(r, (ww, wh))| {
                let o = self.ui.popups.origin(&self.key, self.side);
                HolderLeave { scale: 0.9, origin: [(r[0] + o[0] * r[2]) / ww, (r[1] + o[1] * r[3]) / wh], curve }
            });
        layer.push(popup_holder(&self.key, exit_at_once, leave, own));
        trigger
    }
}

/// The surface of a menu or a list of options.
pub(crate) fn menu_surface(fill: Color, k: &Theme) -> El {
    ringed(col().min_w(144.0).radius(8.0).fill(fill), 1.0, k.line, SHADOW_LG)
}

/// Where each popup landed beside its trigger.
#[derive(Default)]
pub(crate) struct PopupState {
    /// The popovers that closed at once, by a key or a press that takes the focus. Their panel leaves without motion,
    /// until the next build that sees them open.
    closed_at_once: HashSet<String>,
    /// The popovers that a key is opening. The value is `false` until the panel is there, then `true`. A popover
    /// with an entry enters without motion, and only the panel built in the first step has instant entrances.
    opening_at_once: HashMap<String, bool>,
    arrows: HashMap<String, Arrow>,
    origins: HashMap<String, [f32; 2]>,
    sides: HashMap<String, rune::Side>,
    /// Visual offsets that keep each popup inside the window, and pick up its alignment offset.
    shifts: HashMap<String, (f32, f32)>,
    /// The trigger's laid-out rect for each popup.
    triggers: HashMap<String, [f32; 4]>,
    tips: TipState,
    pop_hover: HashMap<String, PopHover>,
    /// What each hover trigger has heard from the pointer.
    gates: HashMap<String, HoverGate>,
    /// The trigger's and the panel's rects of each popup.
    rects: HashMap<String, [[f32; 4]; 2]>,
    /// The committed pixel-snapped gap for each popup, keyed by `(side, base_gap, [pw, ph], snapped_gap)`.
    committed_gaps: HashMap<String, (Side, f32, [f32; 2], f32)>,
    /// The pointer on its way from a trigger to the popup that hovering opened.
    bridge: Option<Bridge>,
    /// Where the pointer was last seen.
    pointer: [f32; 2],
    /// When a popover last took a press on itself. The popovers behind it ignore that press.
    press_taken: f64,
    /// Whether the keyboard moves the focus into the opening popover, which then shows its ring.
    entered_by_keys: bool,
    /// The last Tab press inside a popover.
    tabbed: Option<(f64, Way)>,
    /// Whether the focus is on a popover's panel and not on a control in it.
    on_panel: bool,
    /// Whether the focus passes the trigger on its way out of a popover.
    pub(crate) leaving: bool,
}

fn compute_whole_gap([[x, y, w, h], [.., pw, ph]]: [[f32; 4]; 2], side: Side, gap: f32) -> f32 {
    let away = |edge: f32| (whole_place(f64::from(edge) + f64::from(gap)) - f64::from(edge)) as f32;
    let toward = |edge: f32, size: f32| {
        (f64::from(edge) - f64::from(size) - whole_place(f64::from(edge) - f64::from(size) - f64::from(gap))) as f32
    };
    match side {
        Side::Bottom => away(y + h),
        Side::Right => away(x + w),
        Side::Top => toward(y, ph),
        Side::Left => toward(x, pw),
    }
}

impl PopupState {
    /// Marks the popover with `key` as one that leaves without motion.
    pub(crate) fn mark_closed_at_once(&mut self, key: &str) {
        self.closed_at_once.insert(key.to_owned());
    }

    /// Whether the popover with `key` was closed at once, and has not opened since.
    pub(crate) fn closed_at_once(&self, key: &str) -> bool {
        self.closed_at_once.contains(key)
    }

    /// Removes the mark of the popover with `key`, once it is open.
    pub(crate) fn unmark_closed_at_once(&mut self, key: &str) {
        self.closed_at_once.remove(key);
    }

    /// Whether a key opened the popover with `key` and its panel has not left yet.
    fn entering_at_once(&self, key: &str) -> bool {
        self.opening_at_once.contains_key(key)
    }

    /// Whether the panel of `key` is not in the window yet, so this build brings it in.
    fn panel_entering(&self, key: &str) -> bool {
        self.opening_at_once.get(key) == Some(&false)
    }

    /// Records that a key opens the popover with `key`. The press handler calls this before it settles the open.
    fn begin_opening_at_once(&mut self, key: &str) {
        self.opening_at_once.insert(key.to_owned(), false);
    }

    /// Records that the panel of `key` is in the window. An app that opens the popover later animates again, once
    /// it has closed.
    fn panel_mounted(&mut self, key: &str) {
        if let Some(there) = self.opening_at_once.get_mut(key) {
            *there = true;
        }
        self.closed_at_once.remove(key);
    }

    /// Forgets the key when its panel leaves the window.
    fn panel_unmounted(&mut self, key: &str) {
        self.opening_at_once.remove(key);
        self.arrows.remove(key);
        self.shifts.remove(key);
        self.committed_gaps.remove(key);
    }

    /// The arrow position of the popup with `key`.
    pub(crate) fn arrow(&self, key: &str) -> Option<Arrow> {
        self.arrows.get(key).copied()
    }

    /// The scale origin of the popup with `key`.
    /// The panel's rect in window points, from its last layout.
    pub(crate) fn panel_rect(&self, key: &str) -> Option<[f32; 4]> {
        self.rects.get(key).map(|r| r[1])
    }

    pub(crate) fn origin(&self, key: &str, side: rune::Side) -> [f32; 2] {
        self.origins.get(key).copied().unwrap_or_else(|| default_origin(side))
    }

    /// The side the popup with `key` landed on.
    pub(crate) fn side(&self, key: &str, preferred: rune::Side) -> rune::Side {
        self.sides.get(key).copied().unwrap_or(preferred)
    }

    /// The visual shift of the popup with `key` from its anchored place.
    pub(crate) fn shift(&self, key: &str) -> Option<(f32, f32)> {
        self.shifts.get(key).copied()
    }

    fn set_shift(&mut self, key: &str, shift: [f32; 2]) -> bool {
        let changed =
            self.shifts.get(key).is_none_or(|old| (old.0 - shift[0]).abs() > 0.001 || (old.1 - shift[1]).abs() > 0.001);
        if changed {
            self.shifts.insert(key.to_owned(), (shift[0], shift[1]));
        }
        changed
    }

    pub(crate) fn set_trigger_rect(&mut self, key: &str, rect: [f32; 4]) -> bool {
        let same = self.triggers.get(key).is_some_and(|old| {
            (old[0] - rect[0]).abs() < 0.01
                && (old[1] - rect[1]).abs() < 0.01
                && (old[2] - rect[2]).abs() < 0.01
                && (old[3] - rect[3]).abs() < 0.01
        });
        if !same {
            self.triggers.insert(key.to_owned(), rect);
        }
        !same
    }

    /// The gap that puts the popup with `key` on a whole pixel of the screen, as Floating UI rounds its place. Rune
    /// rounds each edge on its own, and a place between two pixels the other way.
    fn whole_gap(&self, key: &str, side: Side, gap: f32) -> f32 {
        self.committed_gaps
            .get(key)
            .copied()
            .filter(|&(s, g, _, _)| s == side && (g - gap).abs() < 0.001)
            .map_or(gap, |(_, _, _, wg)| wg)
    }

    /// Records where the popup with `key` landed.
    /// Whether the placed panel covers its anchor along `side`'s axis. Then an arrow would point at nothing.
    pub(crate) fn covers_anchor(&self, key: &str, side: Side) -> bool {
        self.rects.get(key).is_some_and(|[anchor, panel]| covers(*anchor, *panel, side))
    }

    pub(crate) fn place(
        &mut self,
        key: String,
        arrow: Arrow,
        origin: [f32; 2],
        side: rune::Side,
        gap: f32,
        rects: [[f32; 4]; 2],
    ) -> bool {
        let old_covers = self.covers_anchor(&key, side);
        let [_, _, pw, ph] = rects[1];
        let old_gap = self
            .committed_gaps
            .get(&key)
            .copied()
            .filter(|&(s, g, [old_pw, old_ph], _)| {
                s == side && (g - gap).abs() < 0.001 && (old_pw - pw).abs() < 0.01 && (old_ph - ph).abs() < 0.01
            })
            .map(|(_, _, _, wg)| wg);
        let mut changed = false;
        self.rects.insert(key.clone(), rects);
        let new_covers = covers(rects[0], rects[1], side);
        if old_covers != new_covers || old_gap.is_none() {
            let new_gap = compute_whole_gap(rects, side, gap);
            self.committed_gaps.insert(key.clone(), (side, gap, [pw, ph], new_gap));
            changed = true;
        }
        let arrow_changed =
            self.arrows.get(&key).is_none_or(|old| old.side != arrow.side || (old.along - arrow.along).abs() > 0.001);
        let origin_changed = self
            .origins
            .get(&key)
            .is_none_or(|old| (old[0] - origin[0]).abs() > 0.001 || (old[1] - origin[1]).abs() > 0.001);
        if arrow_changed || origin_changed {
            self.arrows.insert(key.clone(), arrow);
            self.origins.insert(key.clone(), origin);
            changed = true;
        }
        if self.sides.get(&key) != Some(&side) {
            self.sides.insert(key, side);
            changed = true;
        }
        changed
    }

    /// Records where the closed tooltip with `key` will land, unless it already landed on that side once.
    fn foresee(&mut self, key: String, origin: [f32; 2], side: Side) {
        if !self.tip_open(&key) && !self.tips.held.contains(&key) && self.sides.get(&key) != Some(&side) {
            self.arrows.remove(&key);
            self.shifts.remove(&key);
            self.committed_gaps.remove(&key);
            self.origins.insert(key.clone(), origin);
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
        let tips = tips.chain(self.tips.cut.iter().map(|t| t.1));
        tips.chain(pops).chain(self.bridge.iter().filter_map(|b| b.close_at))
    }

    /// Advances timers for tooltips and hover popovers.
    pub(crate) fn tick(&mut self, clock: f64, invisible: &HashSet<String>, tx: &mut Tx) -> bool {
        let mut changed = self.tips.cut.take_if(|(_, until)| *until <= clock + 1e-4).is_some();
        if self.bridge.as_ref().is_some_and(|b| b.close_at.is_some_and(|at| at <= clock + 1e-4)) {
            changed |= self.leave_bridge(clock);
            tx.animated();
        }
        if let Some((key, due)) = self.tips.pending.clone()
            && due <= clock + 1e-4
        {
            self.tips.pending = None;
            if self.tips.hover.as_deref() == Some(key.as_str()) && !invisible.contains(&key) {
                self.open_tip(&key, false, false, clock);
                changed = true;
                tx.animated();
            }
        }
        if let Some((key, due)) = self.tips.closing.clone()
            && due <= clock + 1e-4
        {
            self.tips.closing = None;
            if self.tip_open(&key) {
                self.tips.open = None;
                self.tips.cool(&key, clock);
                changed = true;
                tx.animated();
            }
        }
        if !self.pop_hover.is_empty() {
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
                            p.opened_at = clock;
                            opened = true;
                        }
                    }
                    if p.due_close.is_some_and(|d| d <= clock + 1e-4) {
                        p.due_close = None;
                        if p.open {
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
        }
        changed
    }

    /// The tooltip under `prefix` to draw: the open one with whether the keyboard focus opened it, or the cut one.
    fn drawn_tooltip(&self, prefix: &str) -> Option<(&str, Option<bool>)> {
        let open = self.tips.open.iter().map(|(key, focused)| (key.as_str(), Some(*focused)));
        let cut = self.tips.cut.iter().map(|(key, _)| (key.as_str(), None));
        open.chain(cut).find(|(key, _)| key.starts_with(prefix))
    }

    pub(crate) fn tip_open(&self, key: &str) -> bool {
        self.tips.open.as_ref().is_some_and(|(k, _)| k == key)
    }

    /// Whether the keyboard focus opened the tooltip with `key`.
    fn tip_focused(&self, key: &str) -> bool {
        self.tips.open.as_ref().is_some_and(|(k, focused)| k == key && *focused)
    }

    pub(crate) fn tip_enter(&mut self, key: &str, delay: f64, tx: &mut Tx) -> bool {
        self.tips.hover = Some(key.to_owned());
        self.tips.pending = None;
        if self.tip_open(key) {
            self.tips.closing = None;
            self.bridge = None;
            return false;
        }
        let now = tx.clock();
        if let Some(warmth) = self.tips.warm(key, now) {
            // The tooltip that closed a moment ago comes back with its motion, from where it is.
            self.open_tip(key, false, warmth == Warmth::Neighbour, now);
            true
        } else if delay <= 0.0 {
            self.open_tip(key, false, false, now);
            true
        } else {
            self.tips.pending = Some((key.to_owned(), now + delay));
            self.tips.delay = delay;
            self.wake(tx);
            false
        }
    }

    pub(crate) fn tip_leave(&mut self, key: &str, close_delay: f64, tx: &mut Tx) -> bool {
        if self.tips.hover.as_deref() == Some(key) {
            self.tips.hover = None;
        }
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        let was_open = self.tip_open(key);
        if was_open {
            self.cross(key, true, close_delay, tx);
        }
        was_open
    }

    /// Closes a non-hoverable tooltip after the trigger is left, without a safe polygon to the panel.
    pub(crate) fn tip_leave_direct(&mut self, key: &str, close_delay: f64, tx: &mut Tx) -> bool {
        if self.tips.hover.as_deref() == Some(key) {
            self.tips.hover = None;
        }
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tip_open(key) {
            if close_delay > 0.0 {
                let due = tx.clock() + close_delay;
                self.tips.closing = Some((key.to_owned(), due));
                self.wake(tx);
                false
            } else {
                self.close_tip(tx.clock());
                tx.animated();
                true
            }
        } else {
            false
        }
    }

    pub(crate) fn tip_focus(&mut self, key: &str, tx: &mut Tx) {
        self.tips.pending = None;
        self.open_tip(key, true, true, tx.clock());
    }

    fn open_tip(&mut self, key: &str, focused: bool, sudden: bool, now: f64) {
        self.tips.closing = None;
        // A tooltip opened by focus leaves a popover's pointer bridge alone, as each popup keeps its own hover intent.
        if self.bridge.as_ref().is_some_and(|b| b.tip) {
            self.bridge = None;
        }
        let old = self.tips.open.as_ref().map(|(k, _)| k.clone()).filter(|k| k != key);
        if let Some(old) = old {
            self.tips.notify(&old, false);
        }
        if !self.tip_open(key) {
            if sudden {
                self.tips.cut(now);
            }
            if self.tips.cut.as_ref().is_some_and(|(cut, _)| cut == key) {
                self.tips.cut = None;
            }
            self.tips.sudden = sudden;
            self.tips.notify(key, true);
        }
        self.tips.open = Some((key.to_owned(), focused));
    }

    pub(crate) fn tip_blur(&mut self, key: &str, tx: &mut Tx) {
        if self.tip_open(key) {
            if self.tip_focused(key) {
                self.tips.cut(tx.clock());
            }
            self.close_tip(tx.clock());
        }
    }

    pub(crate) fn tip_press(&mut self, key: &str, tx: &mut Tx) {
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tip_open(key) {
            self.tips.cut(tx.clock());
            self.close_tip(tx.clock());
        }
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
            self.tips.cut(tx.clock());
            self.close_tip(tx.clock());
        }
    }

    /// Closes a tooltip because its trigger scrolled out of view, with its closing motion.
    pub(crate) fn tip_away(&mut self, key: &str, tx: &mut Tx) -> bool {
        if self.tips.pending.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.pending = None;
        }
        if self.tips.closing.as_ref().is_some_and(|(k, _)| k == key) {
            self.tips.closing = None;
        }
        if self.tips.hover.as_deref() == Some(key) {
            self.tips.hover = None;
        }
        if self.tip_open(key) {
            self.close_tip(tx.clock());
            tx.animated();
            true
        } else {
            false
        }
    }

    fn close_tip(&mut self, now: f64) {
        if let Some((key, _)) = self.tips.open.take() {
            self.tips.notify(&key, false);
            self.tips.cool(&key, now);
        }
        self.tips.closing = None;
        if self.bridge.as_ref().is_some_and(|b| b.tip) {
            self.bridge = None;
        }
    }

    fn gate_enter(&mut self, key: &str, without_move: bool) -> bool {
        let g = self.gates.entry(key.to_owned()).or_default();
        g.over = true;
        if !g.entered && (g.moved || without_move) {
            g.entered = true;
            true
        } else {
            false
        }
    }

    fn gate_leave(&mut self, key: &str) -> bool {
        self.gates.remove(key).is_some_and(|g| g.entered)
    }

    fn gate_move(&mut self, key: &str) -> bool {
        let g = self.gates.entry(key.to_owned()).or_default();
        g.moved = true;
        if g.over && !g.entered {
            g.entered = true;
            true
        } else {
            false
        }
    }

    fn gate_reset(&mut self, key: &str) {
        self.gates.remove(key);
    }

    /// Whether a tooltip with `key` opens at once because its group is active.
    pub(crate) fn tip_warm(&self, key: &str, now: f64) -> bool {
        self.tips.warm(key, now).is_some()
    }

    pub(crate) fn pop_hover_open(&self, key: &str) -> bool {
        self.pop_hover.get(key).is_some_and(|p| p.open)
    }

    /// The way the focus goes if a Tab press inside a popover moves it.
    fn tabbing(&self, now: f64) -> Option<Way> {
        self.tabbed.filter(|(at, _)| now - at < 0.05).map(|(_, way)| way)
    }

    /// Whether a press missed the popover with `key`, its trigger, and every popover in front of it.
    fn pressed_outside(&mut self, key: &str, at: [f32; 2], now: f64) -> bool {
        let Some([anchor, panel]) = self.rects.get(key) else { return true };
        if inside(at, *panel) {
            self.press_taken = now;
        }
        let trigger = self.triggers.get(key).is_some_and(|r| inside(at, *r));
        self.press_taken != now && !inside(at, *anchor) && !trigger
    }

    /// Whether hovering opened the popover less than half a second ago. A press then keeps it open.
    fn pop_just_hovered(&self, key: &str, now: f64) -> bool {
        self.pop_hover.get(key).is_some_and(|p| p.open && now - p.opened_at < PATIENT_PRESS)
    }

    pub(crate) fn pop_hover_enter(&mut self, key: &str, delay: f64, tx: &mut Tx) -> bool {
        let now = tx.clock();
        self.closed_at_once.remove(key);
        self.bridge = None;
        let p = self.pop_hover.entry(key.to_owned()).or_default();
        p.hovered = true;
        p.delay = delay;
        p.due_close = None;
        if !p.open {
            if delay <= 0.0 {
                p.open = true;
                p.opened_at = now;
                return true;
            }
            p.due_open = Some(now + delay);
            self.wake(tx);
        }
        false
    }

    pub(crate) fn pop_hover_leave(&mut self, key: &str, close_delay: f64, tx: &mut Tx) -> bool {
        let Some(p) = self.pop_hover.get_mut(key) else { return false };
        p.hovered = false;
        p.due_open = None;
        let was_open = p.open;
        if was_open {
            self.cross(key, false, close_delay, tx);
        }
        was_open
    }

    /// Starts the opening delay again when the pointer moves by more than a point.
    fn rest(&mut self, key: &str, at: [f32; 2], tx: &mut Tx) {
        let [dx, dy] = [at[0] - self.pointer[0], at[1] - self.pointer[1]];
        self.pointer = at;
        if dx * dx + dy * dy < 2.0 {
            return;
        }
        let now = tx.clock();
        if let Some((k, due)) = &mut self.tips.pending
            && k == key
        {
            *due = now + self.tips.delay;
            self.wake(tx);
        }
        if let Some(p) = self.pop_hover.get_mut(key)
            && p.due_open.is_some()
        {
            p.due_open = Some(now + p.delay);
            self.wake(tx);
        }
    }

    /// Lets the pointer travel from a trigger to its open popup.
    fn cross(&mut self, key: &str, tip: bool, close_delay: f64, tx: &mut Tx) {
        self.bridge = Some(Bridge { key: key.to_owned(), tip, close_delay, ..Bridge::new(self.pointer) });
        self.travel(true, tx);
    }

    /// Reports whether a popup closed.
    fn pointer_moved(&mut self, at: [f32; 2], tx: &mut Tx) -> bool {
        self.pointer = at;
        self.bridge.is_some() && self.travel(false, tx)
    }

    fn panel_hover(&mut self, key: &str, on: bool, tx: &mut Tx) {
        if on {
            if self.tips.closing.as_ref().is_some_and(|(k, _)| k == key) {
                self.tips.closing = None;
            }
            if let Some(p) = self.pop_hover.get_mut(key) {
                p.due_close = None;
            }
        } else if self.bridge.as_ref().is_some_and(|b| b.key == key) {
            let over_trigger = self.rects.get(key).is_some_and(|[anchor, _]| inside(self.pointer, *anchor));
            if !over_trigger {
                self.travel(true, tx);
            }
        }
    }

    /// Checks the pointer against the way to the popup, and closes the popup when it strays.
    fn travel(&mut self, leaving: bool, tx: &mut Tx) -> bool {
        let now = tx.clock();
        let at = self.pointer;
        let Some(bridge) = &mut self.bridge else { return false };
        bridge.close_at = None;
        let placed = self.rects.get(&bridge.key).zip(self.arrows.get(&bridge.key));
        let step = placed
            .map_or(Step::Close, |([anchor, panel], arrow)| bridge.step(at, leaving, now, arrow.side, *anchor, *panel));
        match step {
            Step::Stay => false,
            Step::Wait => {
                bridge.close_at = Some(now + BRIDGE_WAIT);
                self.wake(tx);
                false
            }
            Step::Close => {
                let closed = self.leave_bridge(now);
                if closed {
                    tx.animated();
                } else {
                    self.wake(tx);
                }
                closed
            }
        }
    }

    /// Closes the popup the pointer walked away from, or starts its closing delay.
    fn leave_bridge(&mut self, now: f64) -> bool {
        let Some(bridge) = self.bridge.take() else { return false };
        let due = now + bridge.close_delay;
        if bridge.close_delay > 0.0 {
            if bridge.tip {
                self.tips.closing = Some((bridge.key, due));
            } else if let Some(p) = self.pop_hover.get_mut(&bridge.key) {
                p.due_close = Some(due);
            }
            return false;
        }
        if bridge.tip {
            if !self.tip_open(&bridge.key) {
                return false;
            }
            self.close_tip(now);
        } else {
            self.pop_hover_clear(&bridge.key);
        }
        true
    }

    pub(crate) fn pop_hover_clear(&mut self, key: &str) {
        if let Some(p) = self.pop_hover.get_mut(key) {
            p.open = false;
            p.hovered = false;
            p.due_open = None;
            p.due_close = None;
        }
        if self.bridge.as_ref().is_some_and(|b| b.key == key) {
            self.bridge = None;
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
    /// The tooltip that goes without its motion, and until when it stays unseen before it is removed. An element leaves
    /// the way it was last built, and `Tx::instant` would also take the motion from whatever else the same
    /// press changes.
    cut: Option<(String, f64)>,
    /// Whether the open tooltip came without its motion.
    sudden: bool,
    /// The tooltips that the app keeps open.
    held: HashSet<String>,
    hover: Option<String>,
    pending: Option<(String, f64)>,
    /// The opening delay of the pending tooltip.
    delay: f64,
    closing: Option<(String, f64)>,
    /// The group of each tooltip that has one.
    groups: HashMap<String, String>,
    /// The tooltip of each group that closed last, and until when the group opens without a delay after it.
    closed: HashMap<String, (String, f64)>,
    on_open: HashMap<String, On<bool>>,
    /// Open-change callbacks waiting for the next layout with the app's state.
    ready: Vec<(On<bool>, bool)>,
    /// The pointer's last place over each tooltip trigger while it tracks the pointer.
    cursor: HashMap<String, [f32; 2]>,
}

/// Which tooltip of a group lets another one open without a delay.
#[derive(PartialEq, Eq)]
enum Warmth {
    Neighbour,
    Itself,
}

impl TipState {
    fn set_callbacks(&mut self, key: &str, on_open: Option<On<bool>>) {
        match on_open {
            Some(cb) => {
                self.on_open.insert(key.to_owned(), cb);
            }
            None => {
                self.on_open.remove(key);
            }
        }
    }

    fn notify(&mut self, key: &str, open: bool) {
        if let Some(cb) = self.on_open.get(key) {
            self.ready.push((cb.clone(), open));
        }
    }

    /// Takes the open tooltip off the screen without its motion.
    fn cut(&mut self, now: f64) {
        self.cut = self.open.as_ref().map(|(key, _)| (key.clone(), now + UNSEEN));
    }

    fn join(&mut self, key: &str, group: Option<&str>) {
        match group {
            Some(group) => self.groups.insert(key.to_owned(), group.to_owned()),
            None => self.groups.remove(key),
        };
    }

    /// The tooltip of the same group that is open or closed a moment ago, if there is one.
    fn warm(&self, key: &str, now: f64) -> Option<Warmth> {
        let group = self.groups.get(key)?;
        let mut open = self.open.iter().map(|(key, _)| key).chain(&self.held);
        if open.any(|key| self.groups.get(key) == Some(group)) {
            return Some(Warmth::Neighbour);
        }
        let (last, until) = self.closed.get(group)?;
        (now < *until).then(|| if last == key { Warmth::Itself } else { Warmth::Neighbour })
    }

    fn cool(&mut self, key: &str, now: f64) {
        if let Some(group) = self.groups.get(key) {
            self.closed.insert(group.clone(), (key.to_owned(), now + GROUP_RESET));
        }
    }
}

#[derive(Default)]
struct HoverGate {
    over: bool,
    moved: bool,
    entered: bool,
}

#[derive(Default)]
struct PopHover {
    hovered: bool,
    open: bool,
    opened_at: f64,
    delay: f64,
    due_open: Option<f64>,
    due_close: Option<f64>,
}

/// How long a tooltip without a closing motion stays unseen, so that it is built once more in every case.
const UNSEEN: f64 = 0.03;
/// How long the pointer may stop on its way to a popup.
pub(crate) const BRIDGE_WAIT: f64 = 0.04;
/// How long after hovering opened a popover a press on its trigger keeps it open.
const PATIENT_PRESS: f64 = 0.5;
/// The pointer speed, in points per second, under which it no longer heads for the popup.
const SLOW: f32 = 100.0;

/// The pointer's way from a trigger to its popup, as Base UI's `safePolygon` checks it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Bridge {
    key: String,
    tip: bool,
    close_delay: f64,
    /// Where the pointer left the trigger.
    from: [f32; 2],
    landed: bool,
    last: Option<([f32; 2], f64)>,
    pub close_at: Option<f64>,
}

pub(crate) enum Step {
    Stay,
    Wait,
    Close,
}

impl Bridge {
    pub(crate) fn new(from: [f32; 2]) -> Bridge {
        Bridge { from, ..Bridge::default() }
    }

    pub(crate) fn step(
        &mut self,
        at: [f32; 2],
        leaving: bool,
        now: f64,
        side: Side,
        anchor: [f32; 4],
        panel: [f32; 4],
    ) -> Step {
        if inside(at, panel) {
            self.landed = true;
            if !leaving {
                return Step::Stay;
            }
        }
        if inside(at, anchor) {
            self.landed = !leaving;
            if !leaving {
                return Step::Stay;
            }
        }
        let edges = |r: [f32; 4]| [r[0], r[1], r[0] + r[2], r[1] + r[3]];
        let (a, p) = (edges(anchor), edges(panel));
        let [x, y] = self.from;
        let away = match side {
            Side::Top => y >= a[3] - 1.0,
            Side::Bottom => y <= a[1] + 1.0,
            Side::Left => x >= a[2] - 1.0,
            Side::Right => x <= a[0] + 1.0,
        };
        if away {
            return Step::Close;
        }
        let wider = panel[2] > anchor[2];
        let taller = panel[3] > anchor[3];
        let across = if wider { a } else { p };
        let along = if taller { a } else { p };
        let trough = match side {
            Side::Top => [across[0], a[1] + 1.0, across[2], p[3] - 1.0],
            Side::Bottom => [across[0], p[1] + 1.0, across[2], a[3] - 1.0],
            Side::Left => [p[2] - 1.0, along[3], a[0] + 1.0, along[1]],
            Side::Right => [a[2] - 1.0, along[3], p[0] + 1.0, along[1]],
        };
        let between = |v: f32, a: f32, b: f32| v >= a.min(b) && v <= a.max(b);
        if between(at[0], trough[0], trough[2]) && between(at[1], trough[1], trough[3]) {
            return Step::Stay;
        }
        if self.landed && !inside(at, anchor) {
            return Step::Close;
        }
        if !leaving && self.slow(at, now) {
            return Step::Close;
        }
        if !in_quad(at, self.quad(side, p, if matches!(side, Side::Top | Side::Bottom) { wider } else { taller })) {
            Step::Close
        } else if self.landed {
            Step::Stay
        } else {
            Step::Wait
        }
    }

    fn slow(&mut self, at: [f32; 2], now: f64) -> bool {
        let last = self.last.replace((at, now));
        let Some((from, then)) = last.filter(|(_, then)| now > *then) else { return false };
        (at[0] - from[0]).hypot(at[1] - from[1]) < SLOW * (now - then) as f32
    }

    /// The corners of the area between the point where the pointer left and the popup's near edge.
    fn quad(&self, side: Side, p: [f32; 4], larger: bool) -> [[f32; 2]; 4] {
        const BUFFER: f32 = 0.5;
        let vertical = matches!(side, Side::Top | Side::Bottom);
        let before = matches!(side, Side::Top | Side::Left);
        let [x, y] = self.from;
        let (cross, main) = if vertical { (x, y) } else { (y, x) };
        let (cross_lo, cross_hi) = if vertical { (p[0], p[2]) } else { (p[1], p[3]) };
        let (start, end) = if vertical { (p[1], p[3]) } else { (p[0], p[2]) };
        let from_end = cross > f32::midpoint(cross_lo, cross_hi);
        let off = if larger { BUFFER / 2.0 } else { BUFFER * 4.0 };
        let one = if larger || from_end { cross + off } else { cross - off };
        let two = if !larger && from_end { cross + off } else { cross - off };
        let tip = if before { main + BUFFER + 1.0 } else { main - BUFFER };
        let near = if before { end - BUFFER } else { start + BUFFER };
        let far = if before { start } else { end };
        let first = if from_end || larger { near } else { far };
        let last = if from_end && !larger { far } else { near };
        let quad = [[one, tip], [two, tip], [cross_lo, first], [cross_hi, last]];
        if vertical { quad } else { quad.map(|[a, b]| [b, a]) }
    }
}

pub(crate) fn inside(at: [f32; 2], r: [f32; 4]) -> bool {
    at[0] >= r[0] && at[0] <= r[0] + r[2] && at[1] >= r[1] && at[1] <= r[1] + r[3]
}

/// Whether a press at `at` lands on a control that takes focus from an open popup.
///
/// Such a press closes the popup at once; other outside presses close it with motion. Another
/// popup's trigger counts as a place that takes no focus, as in Base UI.
pub(crate) fn press_takes_focus(elements: &[rune::ElementInfo], at: [f32; 2]) -> bool {
    elements.iter().any(|e| {
        e.focusable && !e.inert && !e.path.split('/').any(|seg| seg.ends_with("-trigger")) && inside(at, e.rect)
    })
}

fn in_quad([x, y]: [f32; 2], q: [[f32; 2]; 4]) -> bool {
    (0..4).fold(false, |odd, i| {
        let ([xi, yi], [xj, yj]) = (q[i], q[(i + 1) % 4]);
        odd ^ ((yi >= y) != (yj >= y) && x <= (xj - xi) * (y - yi) / (yj - yi) + xi)
    })
}

/// How long adjacent tooltips skip their open delay after one closes.
const GROUP_RESET: f64 = 0.4;

/// Where a popup landed beside its trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arrow {
    pub side: rune::Side,
    /// The trigger's centre, along the popup's edge.
    pub along: f32,
}
