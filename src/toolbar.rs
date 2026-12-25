use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{BoolHandler, Cursor, El, row};
use rune_headless as headless;

use crate::base::{SHADOW_XS, Size, Wire, ringed, still, wired};
use crate::{Button, Input, InputGroup, Theme, Ui};

enum Tool<'a> {
    Button(Button),
    Link(Button),
    Input(Input<'a>),
    InputGroup(InputGroup<'a>),
    Control(El),
    Fill(El),
}

/// Buttons, links and fields joined in one bar.
pub struct Toolbar<'a> {
    label: String,
    size: Size,
    tools: Vec<Tool<'a>>,
    focus: Option<(Rc<RefCell<HashMap<String, (usize, bool)>>>, String, headless::Lens<Ui>)>,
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

    pub fn button(mut self, button: Button) -> Self {
        self.tools.push(Tool::Button(button));
        self
    }

    pub fn link(mut self, link: Button) -> Self {
        self.tools.push(Tool::Link(link));
        self
    }

    pub fn input(mut self, input: Input<'a>) -> Self {
        self.tools.push(Tool::Input(input));
        self
    }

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
        self.focus = Some((Rc::clone(&ui.group_focus), key.into(), Rc::clone(&ui.lens)));
        self
    }

    /// Changes the finished bar: a width, a maximum width.
    pub fn with(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
        self.wire.push(Box::new(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let last = self.tools.len().saturating_sub(1);
        let focused = self.focus.as_ref().and_then(|(map, key, _)| map.borrow().get(key).copied());
        let mut children = Vec::new();
        for (i, tool) in self.tools.into_iter().enumerate() {
            let corners = [
                if i == 0 { 8.0 } else { 0.0 },
                if i == last { 8.0 } else { 0.0 },
                if i == last { 8.0 } else { 0.0 },
                if i == 0 { 8.0 } else { 0.0 },
            ];
            let (h, e) = match tool {
                Tool::Button(b) => {
                    let h = height(b.size_of());
                    (h, b.in_toolbar(self.size).corners(corners).build(k))
                }
                Tool::Link(b) => {
                    let h = height(b.size_of());
                    (h, b.in_toolbar(self.size).corners(corners).build(k))
                }
                Tool::Input(input) => {
                    let h = height(self.size);
                    let input = input.size(self.size);
                    let width = input.width_of();
                    let face = input.face(k);
                    let mut line = still(row())
                        .items_center()
                        .h(h)
                        .corners(corners)
                        .focus_within_ring(1.5, 0.0, k.focus_soft())
                        .cursor(Cursor::Text)
                        .child(face);
                    line = match width {
                        Some(w) => line.w(w),
                        None => line.grow(1.0).min_w(0.0),
                    };
                    (h, line)
                }
                Tool::InputGroup(group) => {
                    let h = height(self.size);
                    let e = group.size(self.size).build(k);
                    (h, e.corners(corners).grow(1.0).min_w(0.0))
                }
                Tool::Control(e) => (height(self.size), e.corners(corners)),
                Tool::Fill(e) => (height(self.size), e.corners(corners).grow(1.0).min_w(0.0)),
            };
            let _ = h;
            let mut e = e;
            if i > 0 {
                e = e.border_sides([0.0, 0.0, 0.0, 1.0], k.line);
            }
            if let Some((_, _, lens)) = &self.focus {
                let (lens, key) = (Rc::clone(lens), self.focus.as_ref().map(|f| f.1.clone()).unwrap_or_default());
                e = e.on_focus_within_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                    let ui = lens(s);
                    if inside {
                        ui.focus_child(&key, i, tx.focus_visible());
                    } else {
                        ui.blur_child(&key, i);
                    }
                }));
            }
            if matches!(focused, Some((at, _)) if at == i) {
                e = e.paint_order(1);
            }
            children.push(e);
        }
        let bar = ringed(
            row().role("toolbar").label(self.label).w_fit().radius(8.0).fill(k.control).focus_group(),
            1.0,
            k.line,
            SHADOW_XS,
        )
        .children(children);
        wired(bar, self.wire)
    }
}

fn height(size: Size) -> f32 {
    match size {
        Size::Xs => 20.0,
        Size::Sm => 26.0,
        Size::Base => 36.0,
        Size::Lg => 40.0,
    }
}
