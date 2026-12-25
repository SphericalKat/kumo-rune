use rune::{Cursor, El, Key, KeyEvent, KeyHandler, TextEdit, Tx, row};

use crate::base::{SHADOW_XS, Size, Wire, is_chord, ringed, still, wired};
use crate::ui::FocusTrack;
use crate::{Button, Input, InputGroup, Theme, Ui};

enum Tool<'a> {
    Button(Button),
    Input(Input<'a>),
    InputGroup(InputGroup<'a>),
    Control(El),
    Fill(El),
}

/// Buttons, links and fields joined in one bar.
///
/// ```
/// # use kumo_rune::{Button, Theme, Toolbar};
/// let k = Theme::light();
/// let _ = Toolbar::new("Format").button(Button::new("Bold")).build(k);
/// ```
pub struct Toolbar<'a> {
    label: String,
    size: Size,
    tools: Vec<Tool<'a>>,
    focus: Option<FocusTrack>,
    wire: Vec<Wire>,
}

impl<'a> Toolbar<'a> {
    /// Screen readers read `label` as the bar's name.
    pub fn new(label: impl Into<String>) -> Toolbar<'a> {
        Toolbar { label: label.into(), size: Size::Base, tools: Vec::new(), focus: None, wire: Vec::new() }
    }

    /// The size every control in the bar uses.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the button of the Toolbar.
    pub fn button(mut self, button: Button) -> Self {
        self.tools.push(Tool::Button(button));
        self
    }

    /// A link, styled and joined like a toolbar button.
    pub fn link(mut self, link: Button) -> Self {
        self.tools.push(Tool::Button(link));
        self
    }

    /// Sets the input of the Toolbar.
    pub fn input(mut self, input: Input<'a>) -> Self {
        self.tools.push(Tool::Input(input));
        self
    }

    /// Sets the input group of the Toolbar.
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

    /// Builds the Toolbar element for the theme.
    pub fn build(self, k: &Theme) -> El {
        let last = self.tools.len().saturating_sub(1);
        let focused = self.focus.as_ref().and_then(FocusTrack::at);
        let mut children = Vec::new();
        let mut fields = Vec::new();
        for (i, tool) in self.tools.into_iter().enumerate() {
            let (left, right) = (if i == 0 { 8.0 } else { 0.0 }, if i == last { 8.0 } else { 0.0 });
            let corners = [left, right, right, left];
            fields.push(match &tool {
                Tool::Input(input) => Some(input.edit),
                Tool::InputGroup(group) => Some(group.edit),
                _ => None,
            });
            let mut e = match tool {
                Tool::Button(b) => b.in_toolbar(self.size, if i > 0 { 1.0 } else { 0.0 }).corners(corners).build(k),
                Tool::Input(input) => {
                    let input = input.size(self.size);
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
                    group.size(self.size).ringless().build(k).corners(corners).grow(1.0).min_w(0.0)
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
        if let Some(field) = fields.iter().flatten().next().filter(|_| count > 1) {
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
            children = children
                .into_iter()
                .zip(&fields)
                .enumerate()
                .map(|(i, (e, field))| match field {
                    Some(edit) => leave_at_ends(e, edit, &keys[(i + count - 1) % count], &keys[(i + 1) % count]),
                    None => e,
                })
                .collect();
        }
        let bar = ringed(
            row().role("toolbar").label(self.label).w_fit().radius(8.0).fill(k.control).focus_group(),
            1.0,
            k.line,
            SHADOW_XS,
        );
        wired(bar.children(children), self.wire)
    }
}

/// Moves the focus to the tool keyed `before` or `after` when an arrow key can't move the caret any further.
fn leave_at_ends(e: El, edit: &TextEdit, before: &str, after: &str) -> El {
    let caret = edit.anchor == edit.focus;
    let (at_start, at_end) = (caret && edit.focus == 0, caret && edit.focus == edit.text.len());
    let (before, after) = (before.to_owned(), after.to_owned());
    e.chain_on_key_preview_handler(KeyHandler::any(move |ev: &KeyEvent, tx: &mut Tx| {
        let to = match ev.key {
            _ if is_chord(ev) || ev.mods.shift => return false,
            Key::Left if at_start => &before,
            Key::Right if at_end => &after,
            _ => return false,
        };
        tx.focus(to.as_str(), true);
        true
    }))
}
