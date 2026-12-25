use rune::{Color, El, el, row};

use crate::base::keyboard_rings;

/// Ring colours while the pointer is over a choice control.
pub(crate) struct Hover {
    /// While the pointer is over the control itself.
    pub direct: Option<Color>,
    /// While the pointer is over the label row that holds the control.
    pub group: Option<Color>,
}

impl Hover {
    pub(crate) const NONE: Hover = Hover { direct: None, group: None };
}

/// Focus rings for the pointer and the keyboard.
pub(crate) struct Focus {
    pub pointer: Option<(f32, Color)>,
    pub keyboard: Option<(f32, Color)>,
}

impl Focus {
    pub(crate) const NONE: Focus = Focus { pointer: None, keyboard: None };
}

/// A filled choice control with a 1-point ring outside it and pointer and keyboard focus rings.
#[allow(clippy::too_many_arguments)]
pub(crate) fn control_box(
    size: f32,
    radius: f32,
    continuous: bool,
    fill: Color,
    ring: Color,
    hover: Hover,
    focus: Focus,
    children: Vec<El>,
) -> El {
    let mut e = row().size(size, size).center().radius(radius);
    if continuous {
        e = e.continuous_corners();
    }
    e = e.fill(fill);
    if hover.direct.is_some() {
        e = e.hover_group_pointer();
    }
    e = e.children(children);
    let mut ring_el = el().pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0)).radius(radius + 1.0).border(1.0, ring);
    if continuous {
        ring_el = ring_el.continuous_corners();
    }
    if let Some(c) = hover.group {
        ring_el = ring_el.group_border(c);
    }
    if let Some(c) = hover.direct {
        ring_el = ring_el.hover_border(c);
    } else {
        ring_el = ring_el.inert();
    }
    e = e.child(ring_el);
    for (ring, always) in [(focus.pointer, true), (focus.keyboard, false)] {
        let Some((width, color)) = ring else { continue };
        let mut f = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius);
        if continuous {
            f = f.continuous_corners();
        }
        f = f.focus_ring(width, 0.0, color).inert();
        e = if always { e.child(f.focus_ring_always()) } else { e.children(keyboard_rings(f)) };
    }
    e
}

/// Lines to the right of and below a joined card. The card's fill stops at them, as with `bg-clip-padding`.
pub(crate) fn divided(e: El, right: bool, bottom: bool, line: Color) -> El {
    if !right && !bottom {
        return e;
    }
    let [r, b] = [right, bottom].map(|on| if on { 1.0 } else { 0.0 });
    let lines = el().pin(Some(0.0), Some(0.0), Some(-r), Some(-b)).border_sides([0.0, r, b, 0.0], line).inert();
    e.mr(r).mb(b).child(lines)
}
