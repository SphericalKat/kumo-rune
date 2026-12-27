use std::rc::Rc;

use rune::{Color, Cursor, El, GridTrack, StateAccess, TextStyle, Tx, col, el, row, row_reverse};
use rune_headless as headless;

use crate::Theme;
use crate::base::{
    On, PRESS_DOWN, PRESS_UP, SHADOW_XS, keyboard_rings, on, press_fill_feel, pressable_text, ringed, say, say_pretty,
    still,
};
use crate::choice::{Focus, Hover, control_box, divided, press_control_box};
use crate::type_::{BASE, SM, weight};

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

/// Where a radio control sits in its row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioControlPosition {
    /// Before the label.
    #[default]
    Start,
    /// After the label.
    End,
}

struct RadioOption {
    label: String,
    label_el: Option<El>,
    description: Option<String>,
    disabled: bool,
    invalid: bool,
    appearance: Option<RadioAppearance>,
}

/// One choice from a few. Arrow keys move between the options.
///
/// ```
/// # use kumo_rune::{RadioGroup, Theme};
/// let k = Theme::light();
/// let _ = RadioGroup::new("plan", "Plan", Some(0)).option("Starter").option("Pro").build(k);
/// ```
pub struct RadioGroup {
    key: String,
    label: String,
    legend_style: Option<(TextStyle, Color)>,
    legend_hidden: bool,
    selected: Option<usize>,
    options: Vec<RadioOption>,
    appearance: RadioAppearance,
    horizontal: bool,
    control_position: Option<RadioControlPosition>,
    disabled: bool,
    read_only: bool,
    error: Option<String>,
    description: Option<String>,
    change: Option<On<usize>>,
}

impl RadioGroup {
    /// An empty group labelled `label`. `selected` is the chosen index, or `None` for no choice.
    pub fn new(key: impl Into<String>, label: impl Into<String>, selected: Option<usize>) -> RadioGroup {
        RadioGroup {
            key: key.into(),
            label: label.into(),
            legend_style: None,
            legend_hidden: false,
            selected,
            options: Vec::new(),
            appearance: RadioAppearance::List,
            horizontal: false,
            control_position: None,
            disabled: false,
            read_only: false,
            error: None,
            description: None,
            change: None,
        }
    }

    /// Adds a choice at the end of the group.
    pub fn option(mut self, label: impl Into<String>) -> Self {
        self.options.push(RadioOption {
            label: label.into(),
            label_el: None,
            description: None,
            disabled: false,
            invalid: false,
            appearance: None,
        });
        self
    }

    /// An option whose visible label is an element of your own, such as text with a badge.
    /// Screen readers read `a11y`.
    pub fn rich_option(mut self, label: El, a11y: impl Into<String>) -> Self {
        self = self.option(a11y);
        if let Some(option) = self.options.last_mut() {
            option.label_el = Some(label);
        }
        self
    }

    /// An option with a second line. Only [`RadioAppearance::Card`] shows it.
    pub fn described_option(mut self, label: impl Into<String>, description: impl Into<String>) -> Self {
        self = self.option(label);
        if let Some(option) = self.options.last_mut() {
            option.description = Some(description.into());
        }
        self
    }

    /// A described option whose visible label is an element of your own.
    pub fn rich_described_option(mut self, label: El, a11y: impl Into<String>, description: impl Into<String>) -> Self {
        self = self.rich_option(label, a11y);
        if let Some(option) = self.options.last_mut() {
            option.description = Some(description.into());
        }
        self
    }

    /// Turns off the option added last.
    pub fn disabled(mut self) -> Self {
        if let Some(option) = self.options.last_mut() {
            option.disabled = true;
        }
        self
    }

    /// Colours the option added last as an error.
    pub fn error_item(mut self) -> Self {
        if let Some(option) = self.options.last_mut() {
            option.invalid = true;
        }
        self
    }

    /// Overrides the group's appearance for the option added last. Segmented is group-only.
    pub fn item_appearance(mut self, appearance: RadioAppearance) -> Self {
        if let Some(option) = self.options.last_mut() {
            option.appearance = Some(appearance);
        }
        self
    }

    /// The list, cards, or segmented buttons. List by default.
    pub fn appearance(mut self, appearance: RadioAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// Places the options on one line, wrapping when they do not fit.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// Places the control before or after its label. Defaults to start for the list appearance and
    /// end for cards.
    pub fn control_position(mut self, position: RadioControlPosition) -> Self {
        self.control_position = Some(position);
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

    /// A line of help below the choices.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// The error text below the choices. Pass `None` to clear it.
    pub fn error(mut self, text: Option<impl Into<String>>) -> Self {
        self.error = text.map(Into::into);
        self
    }

    /// Stops every option from changing. Options keep their colours.
    pub fn disable_group(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the selected option but does not let the pointer or keyboard change it.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Runs with the chosen option's index when someone changes the selection.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.change = Some(on(f));
        self
    }

    pub fn build(mut self, k: &Theme) -> El {
        let options = std::mem::take(&mut self.options);
        let count = options.len();
        let items = options
            .into_iter()
            .enumerate()
            .map(|(i, option)| {
                let checked = self.selected == Some(i);
                let appearance = if self.appearance == RadioAppearance::Segmented {
                    RadioAppearance::Segmented
                } else {
                    option.appearance.unwrap_or(self.appearance)
                };
                let blocked = option.disabled || self.disabled;
                let visual = match appearance {
                    RadioAppearance::Segmented => segment(&option, checked, i, count, &self, k),
                    RadioAppearance::Card => card_row(&option, checked, i, count, &self, k),
                    RadioAppearance::List => list_row(&option, checked, &self, k),
                };
                // Kumo's segments are the exception: a press on a disabled one drops the focus.
                let keeps = blocked && appearance != RadioAppearance::Segmented;
                let visual = crate::base::keeps_focus(visual, keeps);
                headless::RadioItem::new(i.to_string(), option.label).disabled(blocked).visual(visual)
            })
            .collect::<Vec<_>>();
        let container = match self.appearance {
            RadioAppearance::List => {
                if self.horizontal {
                    row().flex_wrap().gap(8.0)
                } else {
                    col().gap(8.0)
                }
            }
            RadioAppearance::Card => {
                if self.horizontal {
                    el().w_full().radius(8.0).fill(k.base).clip_corners([8.0; 4]).grid_columns(&[GridTrack::fr(1.0); 2])
                } else {
                    col().radius(8.0).clip_corners([8.0; 4])
                }
            }
            RadioAppearance::Segmented => {
                ringed(row().w_fit().h(34.0).radius(8.0).fill(k.control).items_center(), 1.0, k.line, SHADOW_XS)
            }
        };
        let mut group = headless::RadioGroup::new(self.key)
            .label(self.label.clone())
            .selected_opt(self.selected)
            .items(items)
            .container(container)
            .disabled(self.disabled);
        if self.read_only {
            group = group.on_select_handler(Rc::new(|_: StateAccess<'_>, _: usize, _: &str, _: &mut Tx| {}));
        } else if let Some(f) = self.change {
            group = group.on_select_handler(Rc::new(move |s, i, _, tx| f(i).call(s, tx)));
        }
        let mut built = group.build();
        if self.read_only {
            built = built.read_only(true);
        }
        if self.appearance == RadioAppearance::Card {
            let wrapper = if self.horizontal { col().w_full().radius(8.0) } else { col().radius(8.0) };
            built = ringed(wrapper, 1.0, k.line, &[]).child(built);
        }
        let legend = (!self.legend_hidden).then(|| {
            let (style, color) = self.legend_style.unwrap_or((weight(BASE, 500.0), k.text_default));
            say(self.label.clone(), style, color)
        });
        let error = self.error.map(|e| say(e, SM, k.text_danger).wrap());
        let description = self.description.map(|d| say_pretty(d, SM.lh(17.875), k.text_subtle).wrap());
        let mut root = col().max_w_frac(1.0).gap(
            if matches!(self.appearance, RadioAppearance::Card | RadioAppearance::Segmented) { 8.0 } else { 16.0 },
        );
        if self.appearance == RadioAppearance::Card && self.horizontal {
            root = root.w_full();
        }
        root.children(legend).child(built).children(error).children(description)
    }
}

fn radio_control(checked: bool, invalid: bool, hover: Hover, focus: Focus, enabled: bool, k: &Theme) -> El {
    let fill = if checked { k.contrast } else { k.base };
    let ring = if invalid { k.danger } else { k.line };
    let dot = el().size(8.0, 8.0).radius(4.0).fill(k.base);
    press_control_box(control_box(16.0, 8.0, false, fill, ring, hover, focus, vec![dot]), enabled, true, k)
}

fn option_label(option: &RadioOption, card: bool, k: &Theme) -> El {
    if let Some(label) = &option.label_el {
        return label.clone();
    }
    let style = if card { weight(BASE, 500.0) } else { BASE };
    pressable_text(say(option.label.clone(), style, k.text_default).a11y_hidden(), k)
}

fn list_row(option: &RadioOption, checked: bool, group: &RadioGroup, k: &Theme) -> El {
    let position = group.control_position.unwrap_or(RadioControlPosition::Start);
    let blocked = option.disabled || group.disabled;
    let has_hover = !option.disabled && !option.invalid;
    let hover = if has_hover { Hover { direct: None, group: Some(k.hairline) } } else { Hover::NONE };
    let focus =
        if blocked { Focus::NONE } else { Focus { pointer: Some((2.0, k.focus)), keyboard: Some((2.0, k.brand)) } };
    let control = radio_control(checked, option.invalid, hover, focus, !blocked, k);
    let label = option_label(option, false, k);
    let cursor = if option.disabled { Cursor::NotAllowed } else { Cursor::Pointer };
    let mut e = if position == RadioControlPosition::End {
        row_reverse().justify_end().items_start().gap(8.0).child(control.mt(2.0)).child(label)
    } else {
        row().items_start().gap(8.0).child(control.mt(2.0)).child(label)
    };
    e = still(e).cursor(cursor).focus_ring(0.0, 0.0, Color::TRANSPARENT);
    if has_hover {
        e = e.hover_group_pointer();
    }
    if !blocked {
        e = e.press_group();
    }
    if option.disabled { e.layer_opacity(0.5) } else { e }
}

fn card_row(option: &RadioOption, checked: bool, index: usize, count: usize, group: &RadioGroup, k: &Theme) -> El {
    let blocked = option.disabled || group.disabled;
    let has_hover = !option.disabled && !option.invalid;
    let hover = if has_hover { Hover { direct: None, group: Some(k.hairline) } } else { Hover::NONE };
    let focus =
        if blocked { Focus::NONE } else { Focus { pointer: Some((1.0, k.focus)), keyboard: Some((2.0, k.brand)) } };
    let control = radio_control(checked, option.invalid, hover, focus, !blocked, k);
    let position = group.control_position.unwrap_or(RadioControlPosition::End);
    let words =
        col().grow(1.0).shrink().gap(2.0).child(option_label(option, true, k)).children(
            option.description.clone().map(|d| say_pretty(d, SM.lh(17.875), k.text_subtle).wrap().a11y_hidden()),
        );
    let fill = if checked && !option.invalid { k.tint } else { k.base };
    let mut e = if position == RadioControlPosition::Start { row_reverse() } else { row() };
    e = e
        .items_start()
        .gap(12.0)
        .padding(12.0)
        .fill(fill)
        .focus_ring(0.0, 0.0, Color::TRANSPARENT)
        .cursor(if blocked { Cursor::NotAllowed } else { Cursor::Pointer })
        .child(words)
        .child(control.mt(2.0));
    e = still(e);
    if !blocked && !option.invalid && !checked {
        e = e.hover_fill(k.elevated);
    }
    if has_hover {
        e = e.hover_group_pointer();
    }
    if !blocked {
        e = press_fill_feel(e.press_group(), k.interact);
    }
    if group.appearance == RadioAppearance::Card {
        let horizontal = group.horizontal;
        let bottom = index != count - 1 && !(horizontal && index == count - 2 && index.is_multiple_of(2));
        let right = horizontal && index.is_multiple_of(2) && !(index == count - 1 && count % 2 == 1);
        e = divided(e, right, bottom, k.line);
    } else {
        let border = if option.invalid {
            k.danger
        } else if checked {
            k.interact
        } else {
            k.hairline
        };
        e = e.radius(8.0).border(1.0, border).border_layout();
    }
    if blocked { e.layer_opacity(0.5) } else { e }
}

fn segment(option: &RadioOption, checked: bool, index: usize, count: usize, group: &RadioGroup, k: &Theme) -> El {
    let (first, last) = (index == 0, index == count - 1);
    let blocked = option.disabled || group.disabled;
    let ink = if checked { k.text_inverse } else { k.text_default };
    let (l, r) = (if first { 9.0 } else { 0.0 }, if last { 9.0 } else { 0.0 });
    let back = el()
        .pin(Some(if first { -1.0 } else { 0.0 }), Some(-1.0), Some(-1.0), Some(-1.0))
        .corners([l, r, r, l])
        .fill(if checked { k.contrast } else { Color::TRANSPARENT });
    let back = if checked || blocked { back } else { back.group_fill(k.contrast.alpha(0.07)) };
    let back = if blocked {
        back.inert()
    } else {
        let back = back.group_press().press_motion(PRESS_DOWN, PRESS_UP).a11y_hidden();
        if checked { back.press_brightness(if k.dark { 0.84 } else { 0.88 }) } else { back.press_fill(k.interact) }
    };
    let corners = [
        if first { 8.0 } else { 0.0 },
        if last { 8.0 } else { 0.0 },
        if last { 8.0 } else { 0.0 },
        if first { 8.0 } else { 0.0 },
    ];
    let mut e = still(row())
        .h(34.0)
        .items_center()
        .corners(corners)
        .pl(if first { 11.0 } else { 12.0 })
        .pr(if last { 11.0 } else { 12.0 })
        .no_focus_ring()
        .unselectable()
        .cursor(if blocked { Cursor::NotAllowed } else { Cursor::Pointer })
        .child(back)
        .child(say(option.label.clone(), weight(SM, 500.0), ink).a11y_hidden())
        .children(keyboard_rings(
            // The browser draws the outline around the border at the right too.
            el().pin(Some(0.0), Some(0.0), Some(if last { 0.0 } else { -1.0 }), Some(0.0))
                .corners(corners)
                .focus_ring(2.0, 2.0, k.brand)
                .inert(),
        ));
    if option.invalid {
        e = ringed(e, 1.0, k.danger, &[]);
    }
    if !last {
        e = e.border_sides([0.0, 1.0, 0.0, 0.0], k.line.alpha(k.line.a * 0.6)).border_layout();
    }
    if !first {
        e = e.ml(-1.0);
    }
    if !blocked {
        e = e.hover_group_pointer().press_group();
    }
    if blocked { e.layer_opacity(0.5) } else { e }
}
