use rune::{Color, El, el, row};

use crate::base::{PRESS_DOWN, PRESS_UP, keyboard_rings, pressed_tone};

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
///
/// When `press_enabled` is true, scaling and fill feedback apply to an inner face wrapper so focus
/// ring siblings stay at 1.0x and un-dimmed. Set `grouped` when an ancestor owns `.press_group()`.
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
    press_enabled: bool,
    grouped: bool,
) -> El {
    // Emit a single leaf rect for static disabled empty boxes so enclosing `layer_opacity(0.5)`
    // folds inline instead of opening an unfolded `Kind::Layer` that spills spatial scroll scopes.
    // Keep a zero-margin `size x size` wrapper so callers' `.mt(2.0)` cannot clobber the ring offset,
    // and require an opaque ring (or transparent fill) so Rune's `border_over` never bleeds `fill`.
    if !press_enabled
        && hover.direct.is_none()
        && hover.group.is_none()
        && focus.pointer.is_none()
        && focus.keyboard.is_none()
        && children.is_empty()
        && (fill.a == 0.0 || ring.a >= 1.0)
    {
        let mut leaf = el()
            .pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
            .radius(radius + 1.0)
            .fill(fill)
            .border(1.0, ring)
            .inert();
        if continuous {
            leaf = leaf.continuous_corners();
        }
        return el().size(size, size).child(leaf);
    }
    let mut e = row().size(size, size).center().radius(radius);
    if continuous {
        e = e.continuous_corners();
    }
    if hover.direct.is_some() {
        e = e.hover_group_pointer();
    }
    if press_enabled && !grouped {
        e = e.press_group();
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
    let mut face = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).fill(fill);
    if continuous {
        face = face.continuous_corners();
    }
    if press_enabled {
        face = face.group_press().press_fill(pressed_tone(fill)).press_motion(PRESS_DOWN, PRESS_UP).a11y_hidden();
    } else {
        face = face.inert();
    }
    let mut visual = row().size(size, size).center().radius(radius);
    if continuous {
        visual = visual.continuous_corners();
    }
    if press_enabled {
        visual = visual.group_press().press_scale(0.92).press_motion(PRESS_DOWN, PRESS_UP);
    }
    visual = visual.child(back).child(face).children(children);
    e = e.child(visual);
    for (ring, always) in [(focus.pointer, true), (focus.keyboard, false)] {
        let Some((width, color)) = ring else { continue };
        let mut f = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).inert().a11y_hidden();
        if continuous {
            f = f.continuous_corners();
        }
        f = f.focus_ring(width, 0.0, color);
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
