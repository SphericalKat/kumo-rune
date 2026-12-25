use rune::{Color, El, Spring, el, row};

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

/// A small choice control: a filled box with a 1-point ring outside it, a ring that can
/// change on hover, and separate rings for pointer and keyboard focus.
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
    e = e.fill(fill).motion(Spring::NONE);
    if hover.direct.is_some() {
        e = e.hover_group_pointer();
    }
    e = e.children(children);
    let mut ring_el = el()
        .pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
        .radius(radius + 1.0)
        .border(1.0, ring)
        .motion(Spring::NONE);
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
    if let Some((width, color)) = focus.pointer {
        let mut f = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius);
        if continuous {
            f = f.continuous_corners();
        }
        e = e.child(f.focus_ring(width, 0.0, color).focus_ring_always().motion(Spring::NONE).inert());
    }
    if let Some((width, color)) = focus.keyboard {
        let mut f = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius);
        if continuous {
            f = f.continuous_corners();
        }
        e = e.child(f.focus_ring(width, 0.0, color).motion(Spring::NONE).inert());
    }
    e
}
