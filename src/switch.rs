use rune::{Color, Cursor, Curve, El, Shadow, Spring, TextStyle, col, el, row, row_reverse};
use rune_headless as headless;

use crate::base::{EASE_OUT, On, POPUP, Size, on, say, still};
use crate::field::Label;
use crate::type_::{BASE, SM, weight};
use crate::ui::Ui;
use crate::Theme;

/// An on/off switch.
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

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Grey instead of blue.
    pub fn neutral(mut self) -> Self {
        self.neutral = true;
        self
    }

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

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let mut control = switch_control(self.on, self.size, self.neutral, self.disabled, false, k);
        if self.disabled {
            control = control.layer_opacity(0.5);
        }
        let content = if self.text {
            let label = self.label.build_weight(k, 500.0);
            let row = if self.control_first {
                row().items_center().gap(8.0).child(control).child(label)
            } else {
                row_reverse().items_center().justify_end().gap(8.0).child(control).child(label)
            };
            still(row).focus_ring(0.0, 0.0, Color::TRANSPARENT)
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
        if self.read_only {
            e = e.read_only(true);
        }
        e
    }
}

fn switch_control(on: bool, size: Size, neutral: bool, disabled: bool, item: bool, k: &Theme) -> El {
    let h = match size {
        Size::Xs | Size::Sm => 16.0,
        Size::Base => 18.0,
        Size::Lg => 20.0,
    };
    let (track, ring, thumb) = match (neutral, on) {
        (false, true) => (k.switch_on, k.switch_on_ring, k.switch_on_thumb),
        (false, false) => (k.switch_off, k.switch_off_ring, k.base),
        (true, true) => (k.switch_neutral_on, k.switch_neutral_on_ring, k.switch_neutral_on_thumb),
        (true, false) => (k.switch_neutral_off, k.hairline, k.base),
    };
    let slide = Curve::tween(POPUP, EASE_OUT);
    let tone = Spring::new(POPUP, 0.0);
    let knob = el()
        .key("thumb")
        .size(h, h)
        .absolute(if on { h } else { 0.0 }, 0.0)
        .radius(5.0)
        .continuous_corners()
        .fill(thumb)
        .frame_motion(slide)
        .motion(tone)
        .box_shadow(Shadow { blur: 1.0, spread: 0.5, color: k.shadow_edge, ..Shadow::default() })
        .box_shadow(Shadow { y: 1.0, blur: 2.0, color: k.shadow_drop, ..Shadow::default() });
    let ring_el = el()
        .pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
        .radius(6.0)
        .continuous_corners()
        .border(1.0, ring)
        .motion(Spring::NONE)
        .inert();
    let mut track_el = el()
        .size(h * 2.0, h)
        .radius(5.0)
        .continuous_corners()
        .fill(track)
        .animated_changes()
        .motion(tone)
        .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer })
        .child(ring_el)
        .child(knob);
    if item {
        track_el = track_el.child(
            el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(5.0)
                .continuous_corners()
                .focus_ring(1.0, 0.0, k.focus_soft())
                .focus_ring_always()
                .motion(Spring::NONE)
                .inert(),
        );
    }
    track_el = track_el.child(
        el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(5.0)
            .continuous_corners()
            .focus_ring(2.0, 0.0, k.brand)
            .motion(Spring::NONE)
            .inert(),
    );
    track_el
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

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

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
                    true,
                    k,
                );
                let label = say(item.label.clone(), weight(BASE, 500.0), k.text_default).a11y_hidden();
                let row = if self.control_first {
                    row().items_center().gap(8.0).child(control).child(label)
                } else {
                    row_reverse().items_center().justify_end().gap(8.0).child(control).child(label)
                };
                let cursor = if item.disabled { Cursor::NotAllowed } else { Cursor::Pointer };
                let mut visual = still(row).cursor(cursor).focus_ring(0.0, 0.0, Color::TRANSPARENT);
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
                switch.build().busy(item.busy)
            })
            .collect::<Vec<_>>();
        let legend = (!self.legend_hidden).then(|| {
            let (style, color) = self.legend_style.unwrap_or((weight(BASE, 500.0), k.text_default));
            say(self.legend.clone(), style, color)
        });
        let error = self.error.map(|e| say(e, SM, k.text_danger));
        let description = self.description.map(|d| say(d, SM.lh(17.875), k.text_subtle).wrap());
        col()
            .role("group")
            .label(self.legend)
            .gap(16.0)
            .children(legend)
            .child(col().gap(8.0).children(items))
            .children(error)
            .children(description)
    }
}
