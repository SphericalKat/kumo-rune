use rune::{Color, Cursor, El, FocusGroupAxis, Key, KeyEvent, KeyHandler, Orientation, TextEdit, Tx, el, row};

use crate::base::{SHADOW_XS, Size, Wire, is_chord, ringed, still, wired};
use crate::ui::FocusTrack;
use crate::{Button, Input, InputGroup, Theme, Ui};

enum Tool<'a> {
    Button(Button),
    Link(Button),
    Input(Input<'a>),
    InputGroup(InputGroup<'a>),
    Control(El),
    Fill(El),
}

/// The direction in which the arrow keys move focus through a toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarOrientation {
    /// Left and Right move focus.
    #[default]
    Horizontal,
    /// Up and Down move focus. The items still sit in a row.
    Vertical,
}

/// Buttons, links and fields joined in one bar.
///
/// ```
/// # use kumo_rune::{Button, Theme, Toolbar};
/// let k = Theme::light();
/// let _ = Toolbar::new("Format").button(Button::new("Bold")).disabled(true).build(k);
/// ```
pub struct Toolbar<'a> {
    label: String,
    size: Size,
    orientation: ToolbarOrientation,
    disabled: bool,
    loop_focus: bool,
    tools: Vec<Tool<'a>>,
    focus: Option<FocusTrack>,
    wire: Vec<Wire>,
}

impl<'a> Toolbar<'a> {
    /// Screen readers read `label` as the bar's name.
    pub fn new(label: impl Into<String>) -> Toolbar<'a> {
        Toolbar {
            label: label.into(),
            size: Size::Base,
            orientation: ToolbarOrientation::Horizontal,
            disabled: false,
            loop_focus: true,
            tools: Vec::new(),
            focus: None,
            wire: Vec::new(),
        }
    }

    /// The size every control in the bar uses.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The arrow keys that move focus through the bar: Left and Right, or Up and Down.
    pub fn orientation(mut self, orientation: ToolbarOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Disables the buttons and fields the bar builds itself. They stay in the focus order and ignore
    /// presses. Links, and elements you add with `control` or `fill`, are not disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the arrow keys wrap from the last control back to the first. On by default.
    pub fn loop_focus(mut self, loop_focus: bool) -> Self {
        self.loop_focus = loop_focus;
        self
    }

    /// Adds a button to the end of the bar.
    pub fn button(mut self, button: Button) -> Self {
        self.tools.push(Tool::Button(button));
        self
    }

    /// A link, styled and joined like a toolbar button. A disabled bar does not disable it.
    pub fn link(mut self, link: Button) -> Self {
        self.tools.push(Tool::Link(link));
        self
    }

    /// Adds a single-line field to the bar.
    pub fn input(mut self, input: Input<'a>) -> Self {
        self.tools.push(Tool::Input(input));
        self
    }

    /// Adds an input group to the bar.
    pub fn input_group(mut self, group: InputGroup<'a>) -> Self {
        self.tools.push(Tool::InputGroup(group));
        self
    }

    /// A prebuilt toolbar control that fits its content, such as a Select in toolbar mode.
    pub fn control(mut self, e: El) -> Self {
        self.tools.push(Tool::Control(e));
        self
    }

    /// A prebuilt toolbar control that fills the remaining width, such as a Combobox.
    pub fn fill(mut self, e: El) -> Self {
        self.tools.push(Tool::Fill(e));
        self
    }

    /// Remembers which control holds focus, so it paints above its neighbours.
    pub fn track(mut self, ui: &Ui, key: impl Into<String>) -> Self {
        self.focus = Some(FocusTrack::new(ui, key));
        self
    }

    /// Changes the finished bar: a width, a maximum width.
    pub fn with(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
        self.wire.push(Box::new(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let last = self.tools.len().saturating_sub(1);
        let focused = self.focus.as_ref().and_then(FocusTrack::at);
        let mut children = Vec::new();
        let mut fields = Vec::new();
        for (i, tool) in self.tools.into_iter().enumerate() {
            let (left, right) = (if i == 0 { 8.0 } else { 0.0 }, if i == last { 8.0 } else { 0.0 });
            let corners = [left, right, right, left];
            fields.push(match &tool {
                Tool::Input(input) => Some((input.edit, self.disabled || input.is_disabled())),
                Tool::InputGroup(group) => Some((group.edit, self.disabled)),
                _ => None,
            });
            let border = if i > 0 { 1.0 } else { 0.0 };
            let mut e = match tool {
                Tool::Button(b) => {
                    lock_button(b, self.disabled, corners, k).in_toolbar(self.size, border).corners(corners).build(k)
                }
                Tool::Link(b) => b.in_toolbar(self.size, border).corners(corners).build(k),
                Tool::Input(input) => {
                    let item_off = input.is_disabled();
                    let keeps_focus = input.keeps_focus_when_disabled();
                    let input = input.size(self.size).disabled(false);
                    let off = self.disabled || item_off;
                    // Kumo's disabled toolbar input does not take focus from a press, but it stays in the arrow-key
                    // order. It also keeps its look and blocks edits.
                    let input = if off {
                        input.read_only(true).with(|e| e.keyboard_focus_only().aria_disabled(true))
                    } else {
                        input
                    };
                    let input = if off && !keeps_focus { input.with(|e| e.focusable(false)) } else { input };
                    let width = input.width_of();
                    let face = input.face(k);
                    let line = still(row())
                        .items_center()
                        .h(self.size.points())
                        .corners(corners)
                        .focus_within_ring(1.5, 0.0, k.focus_soft())
                        .cursor(Cursor::Text)
                        .child(face);
                    match width {
                        Some(w) => line.w(w),
                        None => line.grow(1.0).min_w(0.0),
                    }
                }
                Tool::InputGroup(group) => {
                    group.size(self.size).read_only(self.disabled).in_toolbar(corners, self.disabled, k)
                }
                Tool::Control(e) => e.corners(corners),
                Tool::Fill(e) => e.corners(corners).grow(1.0).min_w(0.0),
            };
            if i > 0 {
                e = e.border_sides([0.0, 0.0, 0.0, 1.0], k.line).border_layout();
            }
            if let Some(track) = &self.focus {
                e = e.on_focus_within_change_handler(track.watch(i));
            }
            if matches!(focused, Some((at, _)) if at == i) {
                e = e.paint_order(1);
            }
            children.push(e);
        }
        // A field keeps the arrow keys while the caret can move. At its end they lead to the next tool, as from a button.
        // The field's address tells apart two bars with the same label.
        let count = children.len();
        if let Some((field, _)) = fields.iter().flatten().next().filter(|_| count > 1) {
            let scope = *field as *const TextEdit as usize;
            let keys: Vec<String> = children
                .iter_mut()
                .enumerate()
                .map(|(i, e)| {
                    let key = e.key_ref().map_or_else(|| format!("tool-{scope:x}-{i}"), str::to_owned);
                    e.set_key(key.clone());
                    key
                })
                .collect();
            let wrap = self.loop_focus;
            children = children
                .into_iter()
                .zip(&fields)
                .enumerate()
                .map(|(i, (e, field))| match field {
                    Some((edit, locked)) => {
                        let before = (wrap || i > 0).then(|| keys[(i + count - 1) % count].clone());
                        let after = (wrap || i + 1 < count).then(|| keys[(i + 1) % count].clone());
                        leave_at_ends(e, edit, before, after, self.orientation, *locked)
                    }
                    None => e,
                })
                .collect();
        }
        let (axis, orientation) = match self.orientation {
            ToolbarOrientation::Horizontal => (FocusGroupAxis::Horizontal, Orientation::Horizontal),
            ToolbarOrientation::Vertical => (FocusGroupAxis::Vertical, Orientation::Vertical),
        };
        let bar = ringed(
            row()
                .role("toolbar")
                .label(self.label)
                .orientation(orientation)
                .w_fit()
                .radius(8.0)
                .fill(k.control)
                .focus_group()
                .focus_group_axis(axis)
                .focus_group_wrap(self.loop_focus),
            1.0,
            k.line,
            SHADOW_XS,
        );
        wired(bar.children(children), self.wire)
    }
}

/// Locks a disabled or loading button, or a button in a disabled bar, as a toolbar item. Kumo keeps it in the
/// focus order by default, announced through `aria-disabled`, with its enabled look and a hover tint. A button
/// that is not focusable is left as built, which is natively disabled.
fn lock_button(button: Button, bar_disabled: bool, corners: [f32; 4], k: &Theme) -> Button {
    let off = button.is_off();
    if !off && !bar_disabled {
        return button;
    }
    let keeps_focus = button.keeps_focus_when_disabled();
    if off && !button.is_hard_disabled() {
        // A titled button builds itself unavailable and focusable. A toolbar only takes it out of the focus order.
        return if keeps_focus { button } else { button.with(|e| e.focusable(false)) };
    }
    if off && !keeps_focus {
        return button;
    }
    // An untitled item that stays focusable looks enabled. Only `disabled` dims it and blocks the pointer.
    let (disabled, tint) = (button.is_disabled(), k.tint);
    let button = if off {
        button.disabled(false).loading_look_enabled().no_press_feedback()
    } else {
        button.no_press_feedback()
    };
    button.with(move |e| {
        let e = e.aria_disabled(true);
        let e = if disabled { e.cursor(Cursor::NotAllowed) } else { e };
        let e = tint_on_hover(e, corners, tint);
        if disabled { e.layer_opacity(0.5) } else { e }
    })
}

/// Adds Kumo's hover tint to a toolbar button announced as disabled. Rune gives an `aria-disabled` element no
/// hover of its own, so an inert layer takes the tint while the pointer is over the button's hover group.
fn tint_on_hover(e: El, corners: [f32; 4], tint: Color) -> El {
    let layer = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(corners)
        .fill(Color::TRANSPARENT)
        .group_fill(tint)
        .inert()
        .a11y_hidden();
    row().hover_group_pointer().child(layer).child(e)
}

/// Moves the focus to the tool before or after this field when an arrow key can't move the caret any further.
/// A horizontal bar uses Left and Right, a vertical one Up and Down.
fn leave_at_ends(
    e: El,
    edit: &TextEdit,
    before: Option<String>,
    after: Option<String>,
    orientation: ToolbarOrientation,
    locked: bool,
) -> El {
    // A disabled input has no caret: an arrow key always leaves it, as in Kumo.
    let caret = edit.anchor == edit.focus;
    let (at_start, at_end) = (locked || caret && edit.focus == 0, locked || caret && edit.focus == edit.text.len());
    let (back, forward) = match orientation {
        ToolbarOrientation::Horizontal => (Key::Left, Key::Right),
        ToolbarOrientation::Vertical => (Key::Up, Key::Down),
    };
    e.chain_on_key_preview_handler(KeyHandler::any(move |ev: &KeyEvent, tx: &mut Tx| {
        if is_chord(ev) || ev.mods.shift {
            return false;
        }
        let to = if ev.key == back && at_start {
            before.as_deref()
        } else if ev.key == forward && at_end {
            after.as_deref()
        } else {
            None
        };
        match to {
            Some(to) => {
                tx.focus(to, true);
                true
            }
            None if locked => true,
            None => false,
        }
    }))
}
