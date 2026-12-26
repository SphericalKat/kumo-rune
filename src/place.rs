//! Places a floating panel beside its anchor, as Base UI does: side, align, align offset, flips and shift.
//! Popups, tooltips and lists share this placement. Arrows and scale origins stay with each owner.

use rune::{Align, Side};

/// The placement inputs for one panel.
#[derive(Clone, Copy)]
pub(crate) struct Request {
    pub(crate) side: Side,
    pub(crate) align: Align,
    pub(crate) gap: f32,
    pub(crate) margin: f32,
    pub(crate) align_offset: f32,
    pub(crate) contain: bool,
    /// Whether the panel may move to the sides beside its anchor when the sides along the edge do not fit. Popovers
    /// and tooltips do; lists do not, as Base UI's `fallbackAxisSide: 'none'`.
    pub(crate) beside: bool,
    /// Whether the panel has an arrow. The arrow must still reach the anchor when the panel shifts.
    pub(crate) arrow: bool,
}

/// Where a panel landed: its side and align after flips, its shift from the anchor's rectangle, and its rectangle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Landing {
    pub(crate) side: Side,
    pub(crate) align: Align,
    pub(crate) shift: [f32; 2],
    pub(crate) collide: f32,
    pub(crate) visual: [f32; 4],
}

/// The layouts of the window, the anchor and the panel.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    pub(crate) root: [f32; 4],
    pub(crate) anchor: [f32; 4],
    pub(crate) rect: [f32; 4],
}

/// What a panel sits beside: an element by key, or a rectangle in window coordinates.
#[derive(Clone, Copy)]
pub(crate) enum Source<'a> {
    Key(&'a str),
    Rect([f32; 4]),
}

/// The frame from this build's layouts, or `None` until the window, the anchor and the panel are all laid out.
/// `layout_with` would give places as if nothing were scrolled, and scrolling would not run the view again.
pub(crate) fn frame(source: &Source<'_>, content: &str) -> Option<Frame> {
    let root = rune::memo::window_layout_with("kit-root", |r| r)?;
    let anchor = match source {
        Source::Key(key) => rune::memo::window_layout_with(key, |r| r)?,
        Source::Rect(rect) => *rect,
    };
    let rect = rune::memo::window_layout_with(content, |r| r)?;
    Some(Frame { root, anchor, rect })
}

/// Places a panel of `panel_size`, or of its own rectangle, in the frame.
pub(crate) fn place_rect(req: Request, frame: Frame, panel_size: Option<[f32; 2]>) -> Landing {
    let Request { side: preferred, align: requested, gap, margin, align_offset, contain, beside, arrow } = req;
    let Frame { root, anchor, rect } = frame;
    let window = [root[0], root[1], root[0] + root[2], root[1] + root[3]];
    let [_, _, w, h] = rect;
    let (w, h) = (w.max(1.0), h.max(1.0));
    let size = panel_size.unwrap_or([w, h]);
    let side = resolve_side(preferred, requested, anchor, size, window, gap, margin, beside);
    let align = resolve_align(side, requested, anchor, size, window, gap, margin, align_offset);
    let (mut dx, mut dy) = align_shift(side, align, align_offset);
    let mut collide = 0.0_f32;
    if contain {
        // Kumo shifts a popup along its trigger's edge to keep it in the window. It does not move the popup
        // across the side, so a popup whose trigger left the window stays beside it.
        let horizontal = matches!(side, Side::Top | Side::Bottom);
        let (lo, hi, start) = if horizontal {
            (window[0] + margin, window[2] - margin - w, rect[0] + dx)
        } else {
            (window[1] + margin, window[3] - margin - h, rect[1] + dy)
        };
        let moved = if start < lo - 0.01 {
            lo - start
        } else if hi >= lo && start > hi + 0.01 {
            hi - start
        } else {
            0.0
        };
        // The shift ends where the panel would leave its anchor, as Base UI's `limitShift`: a panel whose anchor is
        // out of view goes out of view with it.
        let n = usize::from(!horizontal);
        let reach = match (arrow, horizontal) {
            (false, _) => 0.0,
            (true, true) => 10.0 + margin,
            (true, false) => 5.0 + margin,
        };
        let (near, far) = (anchor[n] - rect[n + 2] + reach, anchor[n] + anchor[n + 2] - reach);
        let moved = if moved > 0.0 { moved.min((far - start).max(0.0)) } else { moved.max((near - start).min(0.0)) };
        collide = moved;
        if horizontal {
            dx += moved;
        } else {
            dy += moved;
        }
        // Only when no side fits does the popup move across the side, to keep its top edge or all of it visible.
        if horizontal && !side_fits(side, align, anchor, size, window, gap, margin) {
            let top_min = window[1] + margin;
            let bottom_max = window[3] - margin;
            let top = rect[1] + dy;
            let bottom = top + h;
            if bottom > bottom_max + 0.01 {
                let wanted = if h <= bottom_max - top_min { bottom_max - h } else { top_min };
                dy += wanted - top;
            } else if top < top_min - 0.01 {
                dy += top_min - top;
            }
        }
    }
    let visual = [rect[0] + dx, rect[1] + dy, w, h];
    Landing { side, align, shift: [dx, dy], collide, visual }
}

/// Flips an aligned panel to the other edge when it overflows across the side and the other edge overflows less,
/// as Floating UI does for Base UI's `align: 'flip'`. The align offset counts, so each test uses the offset rectangle.
#[expect(clippy::too_many_arguments, reason = "the same inputs as resolve_side")]
fn resolve_align(
    side: Side,
    requested: Align,
    anchor: [f32; 4],
    size: [f32; 2],
    win: [f32; 4],
    gap: f32,
    margin: f32,
    align_offset: f32,
) -> Align {
    if requested == Align::Center {
        return requested;
    }
    let other = if requested == Align::End { Align::Start } else { Align::End };
    let overflow = |align: Align| {
        let (dx, dy) = align_shift(side, align, align_offset);
        let mut rect = side_rect(side, align, anchor, size[0], size[1], gap);
        rect[0] += dx;
        rect[1] += dy;
        let [_, across_lo, across_hi] = side_overflow(side, rect, win, margin + 1.0);
        across_lo.max(0.0) + across_hi.max(0.0)
    };
    if overflow(requested) > 0.0 && overflow(other) < overflow(requested) { other } else { requested }
}

/// The shift that applies an alignment offset on the side a popup landed. Kumo shifts a centred popup
/// too, and an end-aligned popup the other way.
pub(crate) fn align_shift(side: Side, align: rune::Align, align_offset: f32) -> (f32, f32) {
    if align_offset == 0.0 {
        return (0.0, 0.0);
    }
    let amount = if align == rune::Align::End { -align_offset } else { align_offset };
    match side {
        Side::Top | Side::Bottom => (amount, 0.0),
        Side::Left | Side::Right => (0.0, amount),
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

/// Whether a popup of `size` fits on `side` of its anchor, along that side's axis.
fn side_fits(
    side: Side,
    align: rune::Align,
    anchor: [f32; 4],
    size: [f32; 2],
    win: [f32; 4],
    gap: f32,
    margin: f32,
) -> bool {
    let pad = margin + 1.0;
    side_overflow(side, side_rect(side, align, anchor, size[0], size[1], gap), win, pad)[0] <= 0.0
}

#[expect(clippy::too_many_arguments, reason = "the same inputs as resolve_align, plus beside")]
pub(crate) fn resolve_side(
    preferred: Side,
    align: rune::Align,
    anchor: [f32; 4],
    size: [f32; 2],
    win: [f32; 4],
    gap: f32,
    margin: f32,
    beside: bool,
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
    let same_axis = |side: Side| side_fits(side, align, anchor, size, win, gap, margin);
    if same_axis(preferred) {
        return preferred;
    }
    if same_axis(opposite) {
        return opposite;
    }
    if beside {
        for side in fallback {
            if same_axis(side) {
                return side;
            }
        }
    }
    // No side has room. The one that runs out least wins. Without `beside`, only the two sides on the axis compete.
    let sides = [preferred, opposite, fallback[0], fallback[1]];
    let count = if beside && !matches!(preferred, Side::Top | Side::Bottom) { 4 } else { 2 };
    let sides = &sides[..count];
    let mut best = preferred;
    let mut best_cost = f32::INFINITY;
    for &side in sides {
        let mut rect = side_rect(side, align, anchor, size[0], size[1], gap);
        // Kumo moves a centred popup along the edge of the window before it compares.
        if align == rune::Align::Center {
            let n = usize::from(matches!(side, Side::Left | Side::Right));
            rect[n] = rect[n].min(win[n + 2] - pad - rect[n + 2]).max(win[n] + pad);
        }
        let cost: f32 = side_overflow(side, rect, win, pad).iter().map(|over| over.max(0.0)).sum();
        if cost < best_cost {
            best_cost = cost;
            best = side;
        }
    }
    best
}
