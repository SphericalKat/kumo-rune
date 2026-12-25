use rune::{Color, Cursor, Curve, El, Shadow, Spring, col, el, row};
use rune_headless as headless;

use crate::Theme;
use crate::base::{EASE_OUT, On, POPUP, Size, glyph, on, ringed, say, still};
use crate::icons;
use crate::type_::{BASE, SM, weight};

/// An on/off switch.
pub struct Switch {
    on: bool,
    label: String,
    text: Option<String>,
    size: Size,
    neutral: bool,
    disabled: bool,
    toggle: Option<On<bool>>,
}

impl Switch {
    /// Screen readers read `label`. Call [`Switch::text`] to also show it.
    pub fn new(label: impl Into<String>, on: bool) -> Switch {
        Switch { on, label: label.into(), text: None, size: Size::Base, neutral: false, disabled: false, toggle: None }
    }

    /// Shows the label after the switch.
    pub fn text(mut self) -> Self {
        self.text = Some(self.label.clone());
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

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let half = match self.size {
            Size::Xs | Size::Sm => 16.0,
            Size::Base => 18.0,
            Size::Lg => 20.0,
        };
        let (track, ring, thumb) = match (self.neutral, self.on) {
            (false, true) => (k.switch_on, k.switch_on_ring, k.switch_on_thumb),
            (false, false) => (k.switch_off, k.switch_off_ring, k.base),
            (true, true) => (k.switch_neutral_on, k.switch_neutral_on_ring, k.switch_neutral_on_thumb),
            (true, false) => (k.switch_neutral_off, k.hairline, k.base),
        };
        let (slide, tone) = (Curve::tween(POPUP, EASE_OUT), Spring::new(POPUP, 0.0));
        let knob = el()
            .key("thumb")
            .size(half, half)
            .absolute(if self.on { half } else { 0.0 }, 0.0)
            .radius(5.0)
            .continuous_corners()
            .fill(thumb)
            .frame_motion(slide)
            .motion(tone)
            .box_shadow(Shadow { blur: 1.0, spread: 0.5, color: k.shadow_edge, ..Shadow::default() })
            .box_shadow(Shadow { y: 1.0, blur: 2.0, color: k.shadow_drop, ..Shadow::default() });
        let control = el().size(half * 2.0, half).radius(5.0).continuous_corners().fill(track).motion(tone);
        let control = ringed(control, 1.0, ring, &[]).focus_ring(2.0, 0.0, k.brand).child(knob);
        let content = row()
            .items_center()
            .gap(8.0)
            .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
            .focus_ring(0.0, 0.0, Color::TRANSPARENT)
            .child(control)
            .children(self.text.map(|t| say(t, BASE, k.text_default).a11y_hidden()));
        let mut switch = headless::Switch::new(self.on, content).label(self.label).disabled(self.disabled);
        if let Some(f) = self.toggle {
            switch = switch.on_toggle_handler(f(!self.on));
        }
        let e = switch.build();
        if self.disabled { e.layer_opacity(0.5) } else { e }
    }
}

fn check_box(on: bool, mixed: bool, ring: Color, k: &Theme) -> El {
    let lit = on || mixed;
    let control = row().size(16.0, 16.0).center().radius(4.0).fill(if lit { k.contrast } else { k.base });
    let icon = if mixed { &icons::MINUS_BOLD } else { &icons::CHECK_BOLD };
    ringed(control, 1.0, if lit { k.contrast } else { ring }, &[])
        .focus_ring(2.0, 0.0, if lit { k.contrast } else { k.brand })
        .children(lit.then(|| glyph(icon, 12.0, k.text_inverse)))
}

fn radio_dot(on: bool, k: &Theme) -> El {
    let control = row().size(16.0, 16.0).center().radius(8.0).fill(if on { k.contrast } else { k.base });
    ringed(control, 1.0, k.line, &[])
        .focus_ring(2.0, 0.0, k.brand)
        .children(on.then(|| el().size(8.0, 8.0).radius(4.0).fill(k.base)))
}

fn choice_row(control: El, words: El, disabled: bool) -> El {
    let control = if disabled { control.layer_opacity(0.5) } else { control };
    still(row())
        .items_start()
        .gap(8.0)
        .focus_ring(0.0, 0.0, Color::TRANSPARENT)
        .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer })
        .child(control.mt(2.0))
        .child(words)
}

/// A box to tick.
pub struct Checkbox {
    label: String,
    checked: bool,
    mixed: bool,
    invalid: bool,
    disabled: bool,
    toggle: Option<On<bool>>,
}

impl Checkbox {
    pub fn new(label: impl Into<String>, checked: bool) -> Checkbox {
        Checkbox { label: label.into(), checked, mixed: false, invalid: false, disabled: false, toggle: None }
    }

    /// Shows a dash: some of what it stands for is on.
    pub fn indeterminate(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let ring = if self.invalid { k.danger } else { k.hairline };
        let control = check_box(self.checked, self.mixed, ring, k);
        let words = say(self.label.clone(), BASE, k.text_default).a11y_hidden();
        let mut e = headless::Checkbox::new(self.checked, choice_row(control, words, self.disabled))
            .indeterminate(self.mixed)
            .label(self.label)
            .disabled(self.disabled);
        if let Some(f) = self.toggle {
            e = e.on_toggle_handler(f(!self.checked));
        }
        e.build().invalid(self.invalid)
    }
}

/// How a [`RadioGroup`] draws its options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioAppearance {
    #[default]
    List,
    /// One bordered row for each option.
    Card,
    /// Joined buttons on one line.
    Segmented,
}

struct RadioOption {
    label: String,
    description: Option<String>,
    disabled: bool,
}

/// One choice from a few. Arrow keys move between the options.
pub struct RadioGroup {
    key: String,
    label: String,
    selected: Option<usize>,
    options: Vec<RadioOption>,
    appearance: RadioAppearance,
    error: Option<String>,
    change: Option<On<usize>>,
}

impl RadioGroup {
    pub fn new(key: impl Into<String>, label: impl Into<String>, selected: Option<usize>) -> RadioGroup {
        RadioGroup {
            key: key.into(),
            label: label.into(),
            selected,
            options: Vec::new(),
            appearance: RadioAppearance::List,
            error: None,
            change: None,
        }
    }

    pub fn option(mut self, label: impl Into<String>) -> Self {
        self.options.push(RadioOption { label: label.into(), description: None, disabled: false });
        self
    }

    /// An option with a second line. Only [`RadioAppearance::Card`] shows it.
    pub fn described_option(mut self, label: impl Into<String>, description: impl Into<String>) -> Self {
        self.options.push(RadioOption { label: label.into(), description: Some(description.into()), disabled: false });
        self
    }

    /// Turns off the option added last.
    pub fn disabled(mut self) -> Self {
        if let Some(option) = self.options.last_mut() {
            option.disabled = true;
        }
        self
    }

    pub fn appearance(mut self, appearance: RadioAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn error(mut self, text: Option<impl Into<String>>) -> Self {
        self.error = text.map(Into::into);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.change = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let last = self.options.len().saturating_sub(1);
        let items = self.options.into_iter().enumerate().map(|(i, option)| {
            let checked = self.selected == Some(i);
            let visual = match self.appearance {
                RadioAppearance::List => choice_row(
                    radio_dot(checked, k),
                    say(option.label.clone(), BASE, k.text_default).a11y_hidden(),
                    option.disabled,
                ),
                RadioAppearance::Card => card_row(&option, checked, i == 0, i == last, k),
                RadioAppearance::Segmented => segment(&option, checked, i == 0, i == last, k),
            };
            headless::RadioItem::new(i.to_string(), option.label).disabled(option.disabled).visual(visual)
        });
        let container = match self.appearance {
            RadioAppearance::List => col().gap(8.0),
            RadioAppearance::Card => ringed(col().w_full().radius(8.0), 1.0, k.line, &[]),
            RadioAppearance::Segmented => {
                ringed(row().w_fit().h(34.0).radius(8.0).fill(k.control), 1.0, k.line, crate::base::SHADOW_XS)
            }
        };
        let mut group = headless::RadioGroup::new(self.key)
            .label(self.label.clone())
            .selected_opt(self.selected)
            .items(items)
            .container(container);
        if self.appearance == RadioAppearance::Segmented {
            group = group.axis(headless::RovingAxis::Horizontal);
        }
        if let Some(f) = self.change {
            group = group.on_select_handler(std::rc::Rc::new(move |s, i, _, tx| f(i).call(s, tx)));
        }
        col()
            .gap(if self.appearance == RadioAppearance::List { 16.0 } else { 8.0 })
            .child(say(self.label, weight(BASE, 500.0), k.text_default).a11y_hidden())
            .child(group.build())
            .children(self.error.map(|e| say(e, SM, k.text_danger).role("alert").wrap()))
    }
}

fn card_row(option: &RadioOption, checked: bool, first: bool, last: bool, k: &Theme) -> El {
    let (top, bottom) = (if first { 8.0 } else { 0.0 }, if last { 8.0 } else { 0.0 });
    let words = col()
        .grow(1.0)
        .shrink()
        .gap(2.0)
        .child(say(option.label.clone(), weight(BASE, 500.0), k.text_default).a11y_hidden())
        .children(option.description.clone().map(|d| say(d, SM.lh(17.875), k.text_subtle).wrap().a11y_hidden()));
    let mut e = still(row())
        .w_full()
        .items_start()
        .gap(12.0)
        .padding(12.0)
        .corners([top, top, bottom, bottom])
        .fill(if checked { k.tint } else { k.base })
        .focus_ring(0.0, 0.0, Color::TRANSPARENT)
        .cursor(if option.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
        .child(words)
        .child(radio_dot(checked, k).mt(2.0));
    if !last {
        e = e.border_sides([0.0, 0.0, 1.0, 0.0], k.line).border_layout();
    }
    match (option.disabled, checked) {
        (true, _) => e.layer_opacity(0.5),
        (false, false) => e.hover_fill(k.elevated),
        _ => e,
    }
}

fn segment(option: &RadioOption, checked: bool, first: bool, last: bool, k: &Theme) -> El {
    let ink = if checked { k.text_inverse } else { k.text_default };
    let (l, r) = (if first { 9.0 } else { 0.0 }, if last { 9.0 } else { 0.0 });
    let back = el()
        .pin(Some(if first { -1.0 } else { 0.0 }), Some(-1.0), Some(-1.0), Some(-1.0))
        .corners([l, r, r, l])
        .fill(if checked { k.contrast } else { Color::TRANSPARENT })
        .inert();
    let back = if checked || option.disabled { back } else { back.group_fill(k.contrast.alpha(0.07)) };
    let mut e = still(row())
        .h(34.0)
        .items_center()
        .pl(if first { 11.0 } else { 12.0 })
        .pr(if last { 11.0 } else { 12.0 })
        .hover_group_pointer()
        .focus_ring(2.0, 2.0, k.brand)
        .unselectable()
        .cursor(if option.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
        .child(back)
        .child(say(option.label.clone(), weight(SM, 500.0), ink).a11y_hidden());
    if !last {
        e = e.border_sides([0.0, 1.0, 0.0, 0.0], k.line.alpha(k.line.a * 0.6)).border_layout();
    }
    if !first {
        e = e.ml(-1.0);
    }
    if option.disabled { e.layer_opacity(0.5) } else { e }
}
