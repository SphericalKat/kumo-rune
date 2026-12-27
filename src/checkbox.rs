use std::rc::Rc;

use rune::{Color, Cursor, El, GridTrack, Spring, TextStyle, col, el, row, row_reverse};
use rune_headless as headless;

use crate::Theme;
use crate::base::{On, glyph, keeps_focus, on, press_fill_feel, say, say_pretty, still};
use crate::choice::{Focus, Hover, control_box, divided, press_control_box};
use crate::field::Label;
use crate::icons;
use crate::type_::{BASE, SM, weight};
use crate::ui::Ui;

/// How a [`CheckboxGroup`] draws its options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxAppearance {
    #[default]
    List,
    /// A choice card with a border, padding, and a highlighted selected state.
    Card,
}

/// A box to tick.
///
/// ```
/// # use kumo_rune::{Checkbox, Theme};
/// let k = Theme::light();
/// let _ = Checkbox::new("Accept terms", true).build(k);
/// ```
pub struct Checkbox<'a> {
    name: String,
    label: Label<'a>,
    checked: bool,
    mixed: bool,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    control_first: bool,
    toggle: Option<On<bool>>,
}

impl<'a> Checkbox<'a> {
    pub fn new(label: impl Into<String>, checked: bool) -> Checkbox<'a> {
        let name = label.into();
        Checkbox {
            name: name.clone(),
            label: Label::new(name),
            checked,
            mixed: false,
            invalid: false,
            disabled: false,
            read_only: false,
            control_first: true,
            toggle: None,
        }
    }

    /// Shows a dash: some of what it stands for is on.
    pub fn indeterminate(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    /// Draws the box ring in the danger colour until it is ticked.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Dims the box, stops toggles and shows a not-allowed cursor on the label.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the state but does not let the pointer or keyboard change it.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Places the box after the label.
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

    /// Replaces the label text with an element of your own.
    pub fn content(mut self, content: El) -> Self {
        self.label = self.label.content(content);
        self
    }

    /// Runs with the new checked state after someone toggles it. It does not run while disabled or read-only.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let lit = self.checked || self.mixed;
        let hover = if self.disabled || lit { Hover::NONE } else { Hover { direct: Some(k.hairline), group: None } };
        let focus = if self.disabled {
            Focus::NONE
        } else {
            let ink = if lit { k.contrast } else { k.focus };
            let key = if lit { k.contrast } else { k.brand };
            Focus { pointer: Some((2.0, ink)), keyboard: Some((2.0, key)) }
        };
        let bare = self.name.is_empty();
        let pressable = !self.disabled && !self.read_only;
        let mut control =
            checkbox_control(lit, self.mixed, self.invalid, k.hairline, hover, focus, pressable, !bare, k);
        if self.disabled {
            control = control.layer_opacity(0.5);
        }
        let content = if bare {
            control
        } else {
            let label = self.label.build_weight(k, 400.0);
            let cursor = if self.disabled { Cursor::NotAllowed } else { Cursor::Pointer };
            let row = if self.control_first {
                row().items_start().gap(8.0).child(control.mt(2.0)).child(label)
            } else {
                row_reverse().items_start().justify_end().gap(8.0).child(control.mt(2.0)).child(label)
            };
            still(row).cursor(cursor).focus_ring(0.0, 0.0, Color::TRANSPARENT)
        };
        let mut checkbox = headless::Checkbox::new(self.checked, content)
            .indeterminate(self.mixed)
            .label(self.name)
            .disabled(self.disabled);
        if let Some(f) = self.toggle
            && !self.disabled
            && !self.read_only
        {
            checkbox = checkbox.on_toggle_handler(f(!self.checked));
        }
        let mut e = checkbox.build().invalid(self.invalid);
        if pressable && !bare {
            e = e.press_group();
        }
        let e = keeps_focus(e, self.disabled);
        if self.read_only { e.read_only(true) } else { e }
    }
}

#[allow(clippy::too_many_arguments)]
fn checkbox_control(
    lit: bool,
    mixed: bool,
    invalid: bool,
    idle: Color,
    hover: Hover,
    focus: Focus,
    enabled: bool,
    grouped: bool,
    k: &Theme,
) -> El {
    let fill = if lit { k.contrast } else { k.base };
    let ring = if lit {
        k.contrast
    } else if invalid {
        k.danger
    } else {
        idle
    };
    let children = lit
        .then(|| glyph(if mixed { &icons::MINUS_BOLD } else { &icons::CHECK_BOLD }, 12.0, k.text_inverse).key("mark"))
        .into_iter()
        .collect();
    press_control_box(control_box(16.0, 4.0, false, fill, ring, hover, focus, children), enabled, grouped, k)
        .key("box")
        .motion(Spring::NONE)
}

struct CheckboxItem {
    value: String,
    label: String,
    description: Option<String>,
    checked: bool,
    mixed: bool,
    disabled: bool,
    invalid: bool,
    appearance: Option<CheckboxAppearance>,
}

/// A set of checkboxes under one legend.
///
/// ```
/// # use kumo_rune::{Checkbox, CheckboxGroup, Theme};
/// let k = Theme::light();
/// let _ = CheckboxGroup::new("Notifications").item("email", "Email", true).build(k);
/// ```
pub struct CheckboxGroup {
    legend: String,
    legend_style: Option<(TextStyle, Color)>,
    legend_hidden: bool,
    description: Option<String>,
    error: Option<String>,
    appearance: CheckboxAppearance,
    horizontal: bool,
    control_first: Option<bool>,
    disabled: bool,
    items: Vec<CheckboxItem>,
    change: Option<On<(String, bool)>>,
    legend_content: Option<El>,
}

impl CheckboxGroup {
    pub fn new(legend: impl Into<String>) -> CheckboxGroup {
        CheckboxGroup {
            legend: legend.into(),
            legend_style: None,
            legend_hidden: false,
            description: None,
            error: None,
            appearance: CheckboxAppearance::List,
            horizontal: false,
            control_first: None,
            disabled: false,
            items: Vec::new(),
            change: None,
            legend_content: None,
        }
    }

    /// `value` identifies the item when the group reports a change.
    pub fn item(mut self, value: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        self.items.push(CheckboxItem {
            value: value.into(),
            label: label.into(),
            description: None,
            checked,
            mixed: false,
            disabled: false,
            invalid: false,
            appearance: None,
        });
        self
    }

    /// An item with a second line. Only [`CheckboxAppearance::Card`] shows it.
    pub fn described_item(
        mut self,
        value: impl Into<String>,
        label: impl Into<String>,
        description: impl Into<String>,
        checked: bool,
    ) -> Self {
        self = self.item(value, label, checked);
        if let Some(item) = self.items.last_mut() {
            item.description = Some(description.into());
        }
        self
    }

    /// Turns off the item added last.
    pub fn item_disabled(mut self) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.disabled = true;
        }
        self
    }

    /// Gives the item added last a dash.
    pub fn item_indeterminate(mut self) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.mixed = true;
        }
        self
    }

    /// Colours the ring of the item added last as an error.
    pub fn item_invalid(mut self) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.invalid = true;
        }
        self
    }

    /// Overrides the group's appearance for the item added last.
    pub fn item_appearance(mut self, appearance: CheckboxAppearance) -> Self {
        if let Some(item) = self.items.last_mut() {
            item.appearance = Some(appearance);
        }
        self
    }

    /// How the items are drawn: plain rows or joined cards. List by default.
    pub fn appearance(mut self, appearance: CheckboxAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// Places the items on one line, wrapping when they do not fit.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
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

    /// Draws your own element in place of the legend. The `legend` you gave [`CheckboxGroup::new`] stays the
    /// group's name for screen readers.
    pub fn legend_content(mut self, content: El) -> Self {
        self.legend_content = Some(content);
        self
    }

    /// A hint under the options.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// A message under the options in the danger colour. It does not colour the boxes.
    pub fn error(mut self, text: Option<impl Into<String>>) -> Self {
        self.error = text.map(Into::into);
        self
    }

    /// Places the boxes before the labels. Defaults to true for the list appearance and false for cards.
    pub fn control_first(mut self, control_first: bool) -> Self {
        self.control_first = Some(control_first);
        self
    }

    /// Stops every item from changing. Items keep their colours.
    pub fn disable_group(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs with the item's value and its new checked state.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, String, bool) + 'static) -> Self {
        self.change = Some(on(move |s: &mut S, (value, checked): (String, bool)| f(s, value, checked)));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let last = self.items.len().saturating_sub(1);
        let items = self
            .items
            .into_iter()
            .enumerate()
            .map(|(i, item)| {
                checkbox_item(
                    item,
                    self.appearance,
                    self.horizontal,
                    self.control_first,
                    self.disabled,
                    i,
                    last + 1,
                    self.change.as_ref().map(Rc::clone),
                    k,
                )
            })
            .collect::<Vec<_>>();
        let container = match (self.appearance, self.horizontal) {
            (CheckboxAppearance::List, false) => col().gap(8.0).children(items),
            (CheckboxAppearance::List, true) => row().flex_wrap().gap(8.0).children(items),
            (CheckboxAppearance::Card, false) => crate::base::ringed(col().radius(8.0), 1.0, k.line, &[])
                .child(col().radius(8.0).clip_corners([8.0; 4]).children(items)),
            (CheckboxAppearance::Card, true) => crate::base::ringed(col().w_full().radius(8.0), 1.0, k.line, &[])
                .child(
                    el().w_full()
                        .radius(8.0)
                        .fill(k.base)
                        .clip_corners([8.0; 4])
                        .grid_columns(&[GridTrack::fr(1.0); 2])
                        .children(items),
                ),
        };
        let legend = (!self.legend_hidden).then(|| match self.legend_content {
            Some(content) => content,
            None => {
                let (style, color) = self.legend_style.unwrap_or((weight(BASE, 500.0), k.text_default));
                say(self.legend.clone(), style, color)
            }
        });
        let error = self.error.map(|e| say(e, SM, k.text_danger).wrap());
        let description = self.description.map(|d| say_pretty(d, SM.lh(17.875), k.text_subtle).wrap());
        let mut root = col()
            .max_w_frac(1.0)
            .role("group")
            .label(self.legend)
            .gap(if self.appearance == CheckboxAppearance::Card { 8.0 } else { 16.0 });
        if self.appearance == CheckboxAppearance::Card && self.horizontal {
            root = root.w_full();
        }
        root.children(legend).child(container).children(error).children(description)
    }
}

#[allow(clippy::too_many_arguments)]
fn checkbox_item(
    item: CheckboxItem,
    group_appearance: CheckboxAppearance,
    horizontal: bool,
    group_control_first: Option<bool>,
    group_disabled: bool,
    index: usize,
    count: usize,
    change: Option<On<(String, bool)>>,
    k: &Theme,
) -> El {
    let appearance = item.appearance.unwrap_or(group_appearance);
    let is_card = appearance == CheckboxAppearance::Card;
    let is_joined = is_card && group_appearance == CheckboxAppearance::Card;
    let control_first = group_control_first.unwrap_or(!is_card);
    let lit = item.checked || item.mixed;
    let blocked = item.disabled || group_disabled;
    let hover = if is_card {
        if blocked || item.invalid || lit { Hover::NONE } else { Hover { direct: None, group: Some(k.hairline) } }
    } else if blocked || lit {
        Hover::NONE
    } else {
        Hover { direct: Some(k.hairline), group: None }
    };
    let focus = if blocked {
        Focus::NONE
    } else if is_card {
        Focus {
            pointer: Some((1.0, if lit { k.contrast } else { k.focus })),
            keyboard: Some((2.0, if lit { k.contrast } else { k.brand })),
        }
    } else {
        Focus {
            pointer: Some((2.0, if lit { k.contrast } else { k.focus })),
            keyboard: Some((2.0, if lit { k.contrast } else { k.brand })),
        }
    };
    let idle = if is_card { k.line } else { k.hairline };
    let mut control = checkbox_control(lit, item.mixed, item.invalid, idle, hover, focus, !blocked, true, k);
    if !is_card && !blocked {
        control = crate::base::browser_outline(control, 4.0, false, k);
    }
    let visual = if is_card {
        card_item(&item, control, lit, is_joined, horizontal, control_first, blocked, index, count, k)
    } else {
        list_item(&item, control, control_first, item.disabled, blocked, k)
    };
    let mut e = headless::Checkbox::new(item.checked, visual)
        .indeterminate(item.mixed)
        .label(item.label.clone())
        .disabled(blocked);
    if let Some(change) = change
        && !blocked
    {
        e = e.on_toggle_handler(change((item.value.clone(), !item.checked)));
    }
    let e = e.build().invalid(item.invalid);
    keeps_focus(e, blocked)
}

fn list_item(
    item: &CheckboxItem,
    control: El,
    control_first: bool,
    item_disabled: bool,
    blocked: bool,
    k: &Theme,
) -> El {
    let label = say(item.label.clone(), BASE, k.text_default).a11y_hidden();
    let cursor = if item_disabled { Cursor::NotAllowed } else { Cursor::Pointer };
    let row = if control_first {
        row().items_start().gap(8.0).child(control.mt(2.0)).child(label)
    } else {
        row_reverse().items_start().justify_end().gap(8.0).child(control.mt(2.0)).child(label)
    };
    let mut row = still(row).cursor(cursor).focus_ring(0.0, 0.0, Color::TRANSPARENT);
    if !blocked {
        row = row.press_group();
    }
    if item_disabled { row.layer_opacity(0.5) } else { row }
}

#[allow(clippy::too_many_arguments)]
fn card_item(
    item: &CheckboxItem,
    control: El,
    lit: bool,
    is_joined: bool,
    horizontal: bool,
    control_first: bool,
    blocked: bool,
    index: usize,
    count: usize,
    k: &Theme,
) -> El {
    let words = col()
        .grow(1.0)
        .shrink()
        .gap(2.0)
        .child(say(item.label.clone(), weight(BASE, 500.0), k.text_default).a11y_hidden())
        .children(item.description.clone().map(|d| say_pretty(d, SM.lh(17.875), k.text_subtle).wrap().a11y_hidden()));
    let fill = if item.checked && !item.mixed && !item.invalid { k.tint } else { k.base };
    let mut e = if control_first { row_reverse() } else { row() };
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
    if !blocked && !item.invalid && !lit {
        e = e.hover_fill(k.elevated);
    }
    if !blocked {
        e = press_fill_feel(e.press_group(), k.interact);
    }
    if is_joined {
        let bottom = index != count - 1 && !(horizontal && index == count - 2 && index.is_multiple_of(2));
        let right = horizontal && index.is_multiple_of(2) && !(index == count - 1 && !count.is_multiple_of(2));
        e = divided(e, right, bottom, k.line);
        e
    } else {
        let border = if item.invalid {
            k.danger
        } else if lit {
            k.interact
        } else {
            k.hairline
        };
        e.radius(8.0).border(1.0, border).border_layout()
    }
}
