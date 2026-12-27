use rune::{Color, El, el, row};

use crate::Theme;
use crate::base::{PRESS_DOWN, PRESS_UP, keyboard_rings};

/// Applies press feedback (scale and brightness) to a choice control box when enabled.
/// Set `grouped` when the press is captured by an ancestor with `.press_group()`.
pub(crate) fn press_control_box(e: El, enabled: bool, grouped: bool, k: &Theme) -> El {
    if enabled {
        let e = if grouped { e.group_press() } else { e };
        e.press_scale(0.92).press_brightness(if k.dark { 0.88 } else { 0.90 }).press_motion(PRESS_DOWN, PRESS_UP)
    } else {
        e
    }
}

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
    let mut back = el().pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0)).radius(radius + 1.0).fill(ring);
    if continuous {
        back = back.continuous_corners();
    }
    if let Some(c) = hover.group {
        back = back.group_fill(c);
    }
    if let Some(c) = hover.direct {
        back = back.hover_fill(c);
    } else {
        back = back.inert();
    }
    e = e.child(back);
    for (ring, always) in [(focus.pointer, true), (focus.keyboard, false)] {
        let Some((width, color)) = ring else { continue };
        let mut f = el().pin(Some(0.5), Some(0.5), Some(0.5), Some(0.5)).radius(radius - 0.5).inert();
        if continuous {
            f = f.continuous_corners();
        }
        f = f.focus_ring(width + 0.5, 0.0, color);
        e = if always { e.child(f.focus_ring_always()) } else { e.children(keyboard_rings(f)) };
    }
    let mut face = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).fill(fill).inert();
    if continuous {
        face = face.continuous_corners();
    }
    e = e.child(face);
    e.children(children)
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
