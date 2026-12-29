use rune::live::Property;
use rune::{Color, Cursor, Curve, El, Shadow, Spring, TextStyle, col, el, row, row_reverse};
use rune_headless as headless;

use crate::Theme;
use crate::base::{
    EASE_OUT, On, POPUP, PRESS_DOWN, PRESS_UP, Size, keeps_focus, keyboard_rings, on, pressable_text, pressed_tone,
    recolor, say, say_pretty, still,
};
use crate::button::instead_of;
use crate::field::Label;
use crate::type_::{BASE, SM, weight};
use crate::ui::Ui;

/// An on/off switch.
///
/// ```
/// # use kumo_rune::{Switch, Theme};
/// let k = Theme::light();
/// let _ = Switch::new("Notify", true).text().build(k);
/// ```
pub struct Switch<'a> {
    name: String,
    label: Label<'a>,
    on: bool,
    text: bool,
    size: Size,
    neutral: bool,
    disabled: bool,
    read_only: bool,
    busy: bool,
    control_first: bool,
    toggle: Option<On<bool>>,
}

impl<'a> Switch<'a> {
    /// Screen readers read `label`. Call [`Switch::text`] to also show it.
    pub fn new(label: impl Into<String>, on: bool) -> Switch<'a> {
        let name = label.into();
        Switch {
            name: name.clone(),
            label: Label::new(name),
            on,
            text: false,
            size: Size::Base,
            neutral: false,
            disabled: false,
            read_only: false,
            busy: false,
            control_first: true,
            toggle: None,
        }
    }

    /// Shows the label after the switch.
    pub fn text(mut self) -> Self {
        self.text = true;
        self
    }

    /// The height of the track. Base by default.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Grey instead of blue.
    pub fn neutral(mut self) -> Self {
        self.neutral = true;
        self
    }

    /// Dims the switch and stops toggles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the state but does not let the pointer or keyboard change it.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Marks the switch busy while a change is on its way.
    pub fn transitioning(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Places the switch after the label.
    pub fn control_first(mut self, control_first: bool) -> Self {
        self.control_first = control_first;
        self
    }

    /// Shows "(optional)" after the label when `required` is false.
    pub fn required(mut self, required: bool) -> Self {
        if !required {
            self.label = self.label.optional();
        }
        self
    }

    /// Adds an information button after the label. `key` must be unique in the window.
    pub fn tooltip(
        mut self,
        ui: &'a Ui,
        layer: &'a mut Vec<El>,
        key: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        self.label = self.label.tooltip(ui, layer, key, text);
        self
    }

    /// Runs with the new state after someone toggles it. It does not run while disabled or read-only.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let pressable = !self.disabled && !self.read_only;
        let mut control = switch_control(self.on, self.size, self.neutral, self.disabled, pressable, false, k);
        if self.disabled {
            control = control.layer_opacity(0.5);
        }
        let content = if self.text {
            let label = self.label.build(k);
            still(label_row(control, label, self.control_first)).focus_ring(0.0, 0.0, Color::TRANSPARENT)
        } else {
            control
        };
        let mut switch = headless::Switch::new(self.on, content).label(self.name).disabled(self.disabled);
        if let Some(f) = self.toggle
            && !self.disabled
            && !self.read_only
        {
            switch = switch.on_toggle_handler(f(!self.on));
        }
        let mut e = switch.build().busy(self.busy);
        if pressable {
            e = e.press_group();
        }
        let e = keeps_focus(e, self.disabled);
        if self.read_only { e.read_only(true) } else { e }
    }
}

struct SwitchItem {
    label: String,
    checked: bool,
    disabled: bool,
    neutral: bool,
    size: Option<Size>,
    busy: bool,
    toggle: Option<On<bool>>,
}

/// A set of switches under one legend.
///
/// ```
/// # use kumo_rune::{Switch, SwitchGroup, Theme};
/// let k = Theme::light();
/// let _ = SwitchGroup::new("Alerts").item("Email", true).build(k);
/// ```
pub struct SwitchGroup {
    legend: String,
    legend_style: Option<(TextStyle, Color)>,
    legend_hidden: bool,
    description: Option<String>,
    error: Option<String>,
    disabled: bool,
    control_first: bool,
    items: Vec<SwitchItem>,
}

impl SwitchGroup {
    pub fn new(legend: impl Into<String>) -> SwitchGroup {
        SwitchGroup {
            legend: legend.into(),
            legend_style: None,
            legend_hidden: false,
            description: None,
            error: None,
            disabled: false,
            control_first: true,
            items: Vec::new(),
        }
    }

    pub fn item(mut self, label: impl Into<String>, checked: bool) -> Self {
        self.items.push(SwitchItem {
            label: label.into(),
            checked,
            disabled: false,
            neutral: false,
            size: None,
            busy: false,
            toggle: None,
        });
        self
    }

    /// Turns off the switch added last.
    pub fn item_disabled(mut self) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.disabled = true;
        }
        self
    }

    /// Makes the switch added last grey instead of blue.
    pub fn item_neutral(mut self) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.neutral = true;
        }
        self
    }

    /// The height of the track of the switch added last.
    pub fn item_size(mut self, size: Size) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.size = Some(size);
        }
        self
    }

    /// Marks the switch added last busy while a change is on its way.
    pub fn item_transitioning(mut self, busy: bool) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.busy = busy;
        }
        self
    }

    /// Runs when the switch added last changes.
    pub fn item_on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.toggle = Some(on(f));
        }
        self
    }

    /// Uses another text style and colour for the legend.
    pub fn legend_style(mut self, style: TextStyle, color: Color) -> Self {
        self.legend_style = Some((style, color));
        self
    }

    /// Keeps the legend for screen readers but does not draw it.
    pub fn hide_legend(mut self) -> Self {
        self.legend_hidden = true;
        self
    }

    /// A hint under the switches.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// A message under the switches in the danger colour. It does not colour the switches.
    pub fn error(mut self, text: Option<impl Into<String>>) -> Self {
        self.error = text.map(Into::into);
        self
    }

    /// Stops every switch from changing. Switches keep their colours.
    pub fn disable_group(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Places the switches before the labels. True by default.
    pub fn control_first(mut self, control_first: bool) -> Self {
        self.control_first = control_first;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let items = self
            .items
            .into_iter()
            .map(|item| {
                let blocked = item.disabled || self.disabled;
                let control = switch_control(
                    item.checked,
                    item.size.unwrap_or(Size::Base),
                    item.neutral,
                    blocked,
                    !blocked,
                    true,
                    k,
                );
                let label =
                    pressable_text(say(item.label.clone(), weight(BASE, 500.0), k.text_default).a11y_hidden(), k);
                let cursor = if item.disabled { Cursor::NotAllowed } else { Cursor::Pointer };
                let mut visual = still(label_row(control, label, self.control_first)).cursor(cursor).focus_ring(
                    0.0,
                    0.0,
                    Color::TRANSPARENT,
                );
                if !blocked {
                    visual = visual.press_group();
                }
                if item.disabled {
                    visual = visual.layer_opacity(0.5);
                }
                let mut switch =
                    headless::Switch::new(item.checked, visual).label(item.label.clone()).disabled(blocked);
                if let Some(f) = item.toggle
                    && !blocked
                {
                    switch = switch.on_toggle_handler(f(!item.checked));
                }
                keeps_focus(switch.build().busy(item.busy), blocked)
            })
            .collect::<Vec<_>>();
        let legend = (!self.legend_hidden).then(|| {
            let (style, color) = self.legend_style.unwrap_or((weight(BASE, 500.0), k.text_default));
            say(self.legend.clone(), style, color)
        });
        let error = self.error.map(|e| say(e, SM, k.text_danger).wrap());
        let description = self.description.map(|d| say_pretty(d, SM.lh(17.875), k.text_subtle).wrap());
        col()
            .max_w_frac(1.0)
            .role("group")
            .label(self.legend)
            .gap(16.0)
            .children(legend)
            .child(col().gap(8.0).children(items))
            .children(error)
            .children(description)
    }
}

fn label_row(control: El, label: El, control_first: bool) -> El {
    if control_first {
        row().items_center().gap(8.0).child(control).child(label)
    } else {
        row_reverse().items_center().justify_end().gap(8.0).child(control).child(label)
    }
}

fn switch_control(
    on: bool,
    size: Size,
    neutral: bool,
    disabled: bool,
    pressable: bool,
    in_group: bool,
    k: &Theme,
) -> El {
    let h = match size {
        Size::Xs | Size::Sm => 16.0,
        Size::Base => 18.0,
        Size::Lg => 20.0,
    };
    // Kumo's squircle radius of 10 points clamps to half the height.
    let radius = 5.0 * h / 18.0;
    let (track_off, track_on, thumb_on) = if neutral {
        (k.switch_neutral_off, k.switch_neutral_on, k.switch_neutral_on_thumb)
    } else {
        (k.switch_off, k.switch_on, k.switch_on_thumb)
    };
    let thumb_off = k.base;
    let ring = match (neutral, on) {
        (false, true) => k.switch_on_ring,
        (false, false) => k.switch_off_ring,
        (true, true) => k.switch_neutral_on_ring,
        (true, false) => k.hairline,
    };
    let slide = Curve::tween_proportional(POPUP, EASE_OUT);
    let edge = Shadow { blur: 1.0, spread: 0.5, color: k.shadow_edge, ..Shadow::default() };
    let drop = Shadow { y: 1.0, blur: 2.0, color: k.shadow_drop, ..Shadow::default() };
    let round = |e: El, shadow: Shadow| {
        let e = e.radius(radius).continuous_corners().animated_changes().box_shadow(shadow);
        recolor(e, Property::Shadow, shadow.color, slide)
    };
    // Rune moves the colour of an element's first shadow only, so each shadow has its own element.
    let face = round(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)), edge);
    let face_color = if on { thumb_on } else { thumb_off };
    let face = recolor(face.fill(face_color), Property::Fill, face_color, slide);
    let face = if pressable {
        face.group_press().press_scale(0.92).press_motion(PRESS_DOWN, PRESS_UP).a11y_hidden()
    } else {
        face.inert()
    };
    let knob = round(el().key("thumb").size(h, h).absolute(if on { h } else { 0.0 }, 0.0).frame_motion(slide), drop)
        .child(face);
    let track = if on { track_on } else { track_off };
    // Under an opaque track the ring is a full shape, so that no page shows between the two at the corners.
    let solid = !neutral;
    // The ring changes at once: it is a shadow in Kumo, and `transition-colors` leaves shadows out.
    let ring_el = el()
        .pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
        .radius(radius + 1.0)
        .continuous_corners()
        .motion(Spring::NONE)
        .inert();
    let ring_el = if solid { ring_el.fill(ring) } else { ring_el.border(1.0, ring) };
    let face_track =
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).continuous_corners().fill(track);
    let face_track = recolor(face_track, Property::Fill, track, slide);
    let face_track = if pressable {
        let press_track = if track.a == 0.0 { k.interact } else { pressed_tone(track) };
        face_track.group_press().press_fill(press_track).press_motion(PRESS_DOWN, PRESS_UP).a11y_hidden()
    } else {
        face_track.inert()
    };
    let track_el = el().key("track").size(h * 2.0, h).radius(radius).continuous_corners().animated_changes();
    let mut track_el = track_el.cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer });
    if !solid {
        track_el = track_el.child(face_track.clone());
    }
    track_el = track_el.child(ring_el);
    // Kumo's rings are shadows under the thumb, so the thumb's shadows darken them.
    if in_group {
        let focus = instead_of(ring, k.focus_soft(), k.canvas);
        track_el = track_el.child(focus_ring(1.0, focus, radius, solid).focus_ring_always());
    }
    track_el = track_el.children(keyboard_rings(focus_ring(2.0, k.brand, radius, solid)));
    if solid {
        track_el = track_el.child(face_track);
    }
    track_el.child(knob)
}

fn focus_ring(width: f32, color: Color, radius: f32, solid: bool) -> El {
    let radius = if solid { radius - 0.4 * (width - 1.0) } else { radius - 0.3 * width };
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(radius)
        .continuous_corners()
        .focus_ring(width, 0.0, color)
        .motion(Spring::NONE)
        .inert()
}
