use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, EditLens, El, HasPopup, IconSource, InputPressHandler, Key, KeyEvent, KeyHandler,
    LayoutHandler, ScrollSpec, StateAccess, TextEdit, Tx, TxHandler, col, row,
};
use rune_headless::{FloatingPlacement, Lens, Placement, StrHandler};

use crate::base::{Size, glyph, still};
use crate::input::{bare, field_box, metrics};
use crate::popup::{menu_surface, option_row};
use crate::ui::lens;
use crate::{Theme, icons};

/// What someone typed into an [`Autocomplete`], a [`Combobox`] or a command palette, and whether its list is open.
#[derive(Clone, Debug, Default)]
pub struct SuggestState {
    pub edit: TextEdit,
    pub(crate) open: bool,
    pub(crate) active: Option<usize>,
    /// The item index the palette last reported to `on_highlight`.
    pub(crate) reported: Option<usize>,
    /// The list shows every option until someone types.
    all: bool,
    width: f32,
}

impl SuggestState {
    /// A closed list, with `text` in the field.
    pub fn new(text: &str) -> SuggestState {
        SuggestState { edit: TextEdit::new(text), ..SuggestState::default() }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens a palette with an empty field.
    pub fn open(&mut self) {
        *self = SuggestState { open: true, active: Some(0), width: self.width, ..SuggestState::default() };
    }

    /// Opens a palette and keeps what was typed.
    pub fn show(&mut self) {
        self.open = true;
        self.active = Some(0);
        self.reported = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.active = None;
        self.reported = None;
    }

    pub fn toggle(&mut self) {
        if self.open { self.close() } else { self.open() }
    }

    fn show_all(&mut self) {
        (self.open, self.all, self.active) = (true, true, None);
    }

    fn matches(&self, labels: &[String]) -> Vec<usize> {
        let query = if self.all { String::new() } else { self.edit.text.trim().to_lowercase() };
        (0..labels.len()).filter(|&i| labels[i].to_lowercase().contains(&query)).collect()
    }
}

type Choose = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;
/// Gets the id of the chosen option, or `None` when someone clears it.
type Change = Rc<dyn Fn(StateAccess<'_>, Option<&str>)>;

/// What the field, the rows and the keyboard share.
#[derive(Clone)]
struct Wiring {
    key: String,
    state: Lens<SuggestState>,
    labels: Rc<[String]>,
    choose: Choose,
    /// The label of a combobox's choice, which its field shows again when the list closes.
    chosen: Option<Rc<str>>,
}

impl Wiring {
    fn row_key(&self, option: usize) -> String {
        format!("{}-option-{option}", self.key)
    }

    fn list_key(&self) -> String {
        format!("{}-list", self.key)
    }

    fn close(&self, s: StateAccess<'_>) {
        let state = (self.state)(s);
        state.close();
        if let Some(label) = self.chosen.as_deref().filter(|label| *label != state.edit.text) {
            state.edit.replace_text(label);
        }
    }

    /// Moves the highlight for an arrow, Home or End.
    fn step(&self, s: StateAccess<'_>, key: &Key, tx: &mut Tx) -> bool {
        let state = (self.state)(s);
        let shown = state.matches(&self.labels);
        if shown.is_empty() {
            return false;
        }
        let last = shown.len() - 1;
        let next = match (key, state.active) {
            (Key::Down, Some(at)) if at < last => at + 1,
            (Key::Down, _) | (Key::Home, _) => 0,
            (Key::Up, Some(at)) if at > 0 => at - 1,
            (Key::Up, _) | (Key::End, _) => last,
            _ => return false,
        };
        state.active = Some(next);
        tx.scroll_into_view_in(self.list_key(), self.row_key(shown[next]));
        true
    }

    fn pick_active(&self, mut s: StateAccess<'_>, tx: &mut Tx) {
        let state = (self.state)(s.reborrow());
        let picked = state.active.and_then(|at| state.matches(&self.labels).get(at).copied());
        if let Some(option) = picked {
            (self.choose)(s, option, tx);
        }
    }

    /// Selects with the pointer: the highlight follows it, and the field keeps the keyboard.
    fn bind_row(&self, e: El, option: usize, at: usize, count: usize) -> El {
        let (hover, press) = (self.clone(), self.clone());
        e.key(self.row_key(option))
            .role("option")
            .label(self.labels[option].clone())
            .position_in_set(at + 1, count)
            .preserve_focus_on_press(true)
            .on_hover_handler(TxHandler::from_erased(move |s, _| (hover.state)(s).active = Some(at)))
            .on_press(TxHandler::from_erased(move |s, tx| (press.choose)(s, option, tx)))
    }

    fn bind_field(&self, e: El, state: &SuggestState, name: String) -> El {
        let edit = Rc::clone(&self.state);
        let e = e
            .role("combobox")
            .label(name)
            .has_popup(HasPopup::Listbox)
            .expanded(state.open)
            .on_edit_handler(EditLens::from_erased(move |s| &mut edit(s).edit));
        let active = state.active.and_then(|at| state.matches(&self.labels).get(at).copied());
        let e = if state.open { e.controls(self.list_key()) } else { e };
        match active {
            Some(option) if state.open => e.active_descendant(self.row_key(option)),
            _ => e,
        }
    }
}

/// A field with a list of matches under it: the shared part of an autocomplete and a combobox.
struct Suggest<'a> {
    state: &'a SuggestState,
    placeholder: String,
    name: String,
    size: Size,
    invalid: bool,
    disabled: bool,
    current: Option<usize>,
    /// Shows every option when the field is pressed or an arrow opens the list.
    browse: bool,
    /// Runs when someone empties the field.
    clear: Option<TxHandler>,
    /// No surface around the field: the toolbar draws it.
    bare: bool,
}

impl Suggest<'_> {
    fn build(self, wire: Wiring, trailing: Vec<El>, k: &Theme, layer: &mut Vec<El>) -> El {
        let (h, pad, _, radius, font) = metrics(self.size);
        let anchor = format!("{}-anchor", wire.key);
        let shown = self.state.matches(&wire.labels);
        if self.state.open && !self.disabled && !shown.is_empty() {
            let count = shown.len();
            let mut rows = col().w_full().py(6.0);
            for (at, &option) in shown.iter().enumerate() {
                let e = option_row(&wire.labels[option], self.current == Some(option), false, k.text_default);
                let e = if self.state.active == Some(at) { e.fill(k.tint) } else { e };
                rows = rows.child(wire.bind_row(e, option, at, count));
            }
            let leave = wire.clone();
            let view = col().w_full().shrink().radius(8.0).scroll(ScrollSpec::default()).child(rows);
            let list = menu_surface(k.control, k)
                .min_w(self.state.width.max(144.0))
                .key(wire.list_key())
                .role("listbox")
                .label(self.name.clone())
                .preserve_focus_on_press(true)
                .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, _| {
                    if !inside {
                        (leave.state)(s).active = None;
                    }
                }))
                .child(view);
            layer.push(FloatingPlacement::new(Placement::BottomStart).gap(4.0).apply(list, &anchor));
        }

        let (typed, blur, keys, measure) = (wire.clone(), wire.clone(), wire.clone(), wire.clone());
        let (browse, clear) = (self.browse, self.clear);
        let extra = if trailing.is_empty() { pad } else { 48.0 };
        let field = bare(&self.state.edit, font, k, &self.placeholder)
            .key(format!("{}-field", wire.key))
            .color(if self.disabled { k.text_inactive } else { k.text_default })
            .invalid(self.invalid)
            .disabled(self.disabled)
            .w_full()
            .h(h)
            .pt(((h - font.line_px()) / 2.0).ceil())
            .pl(pad)
            .pr(extra)
            .on_input_change_handler(TxHandler::from_erased(move |mut s, tx| {
                let state = (typed.state)(s.reborrow());
                (state.all, state.active) = (false, None);
                let empty = state.edit.text.is_empty();
                state.open = !empty && !state.matches(&typed.labels).is_empty();
                if let Some(clear) = clear.as_ref().filter(|_| empty) {
                    clear.call(s, tx);
                }
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                let state = (keys.state)(s.reborrow());
                match &ev.key {
                    Key::Escape if state.open => keys.close(s),
                    Key::Down | Key::Up if !state.open => {
                        (state.all, state.active) = (browse, None);
                        state.open = !state.matches(&keys.labels).is_empty();
                        keys.step(s, &ev.key, tx);
                    }
                    Key::Enter if state.open => keys.pick_active(s, tx),
                    key if state.open => return keys.step(s, key, tx),
                    _ => return false,
                }
                true
            }));
        let field = wire.bind_field(field, self.state, self.name);
        let field = if browse {
            let open = wire.clone();
            field.on_input_press_handler(InputPressHandler::from_erased(move |mut s, _, _| {
                let state = (open.state)(s.reborrow());
                if state.open {
                    open.close(s)
                } else {
                    state.show_all()
                }
                false
            }))
        } else {
            field
        };
        let boxed = if self.bare {
            still(row()).focus_within_ring(1.5, 0.0, k.focus_soft())
        } else {
            field_box(row(), k, radius, self.invalid)
        };
        let mut e = boxed
            .key(anchor)
            .on_layout_handler(LayoutHandler::from_erased(move |s, [_, _, w, _], _| (measure.state)(s).width = w))
            .child(field.shrink())
            .children(trailing);
        if !self.bare {
            e = e.w_full();
        }
        if self.disabled { e.layer_opacity(0.5) } else { e }
    }
}

/// A text field that suggests ways to finish what you type.
pub struct Autocomplete<'a> {
    key: String,
    access: Lens<SuggestState>,
    options: Vec<String>,
    choose: Option<StrHandler>,
    body: Suggest<'a>,
}

impl<'a> Autocomplete<'a> {
    /// `access` reaches the [`SuggestState`] in your state. Screen readers read `label`.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        label: impl Into<String>,
        state: &'a SuggestState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut SuggestState + 'static,
    ) -> Autocomplete<'a> {
        let body = Suggest {
            state,
            placeholder: String::new(),
            name: label.into(),
            size: Size::Base,
            invalid: false,
            disabled: false,
            current: None,
            browse: false,
            clear: None,
            bare: false,
        };
        Autocomplete { key: key.into(), access: lens(access), options: Vec::new(), choose: None, body }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.body.placeholder = text.into();
        self
    }

    pub fn options<T: Into<String>>(mut self, options: impl IntoIterator<Item = T>) -> Self {
        self.options.extend(options.into_iter().map(Into::into));
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.body.size = size;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.body.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.body.disabled = disabled;
        self
    }

    /// Runs with the text of the suggestion someone chooses.
    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, text, _| f(s.downcast::<S>(), text)));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let labels: Rc<[String]> = self.options.into();
        let (state, words, chosen) = (Rc::clone(&self.access), Rc::clone(&labels), self.choose);
        let choose: Choose = Rc::new(move |mut s, i, tx| {
            let field = state(s.reborrow());
            field.edit.replace_text(&words[i]);
            field.close();
            if let Some(f) = &chosen {
                f(s, &words[i], tx);
            }
        });
        self.body.build(
            Wiring { key: self.key, state: self.access, labels, choose, chosen: None },
            Vec::new(),
            k,
            layer,
        )
    }
}

/// One choice from a long list that you search by typing.
pub struct Combobox<'a> {
    key: String,
    access: Lens<SuggestState>,
    ids: Vec<String>,
    labels: Vec<String>,
    current: Option<String>,
    choose: Option<Change>,
    body: Suggest<'a>,
}

impl<'a> Combobox<'a> {
    /// `access` reaches the [`SuggestState`] in your state. Screen readers read `label`.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        label: impl Into<String>,
        state: &'a SuggestState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut SuggestState + 'static,
    ) -> Combobox<'a> {
        let field = Autocomplete::new(key, label, state, access);
        let body = Suggest { browse: true, ..field.body };
        let (ids, labels) = (Vec::new(), Vec::new());
        Combobox { key: field.key, access: field.access, ids, labels, current: None, choose: None, body }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.body.placeholder = text.into();
        self
    }

    pub fn option(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.ids.push(id.into());
        self.labels.push(label.into());
        self
    }

    /// The id of the chosen option.
    pub fn current(mut self, id: Option<&str>) -> Self {
        self.current = id.map(str::to_owned);
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.body.size = size;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.body.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.body.disabled = disabled;
        self
    }

    /// Renders the field as a quiet toolbar control: no surface, ring or shadow.
    pub fn in_toolbar(mut self) -> Self {
        self.body.bare = true;
        self
    }

    /// Runs with the id of the option someone chooses, or with `None` when they clear it.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, id| f(s.downcast::<S>(), id)));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let current = self.ids.iter().position(|id| Some(id) == self.current.as_ref());
        let labels: Rc<[String]> = self.labels.into();
        let (state, words, ids, chosen) = (Rc::clone(&self.access), Rc::clone(&labels), self.ids, self.choose.clone());
        let choose: Choose = Rc::new(move |mut s, i, _| {
            let field = state(s.reborrow());
            field.edit.replace_text(&words[i]);
            field.close();
            if let Some(f) = &chosen {
                f(s, Some(&ids[i]));
            }
        });
        let label = current.map_or("", |i| labels[i].as_str()).into();
        let wire =
            Wiring { key: self.key.clone(), state: Rc::clone(&self.access), labels, choose, chosen: Some(label) };
        let part = |name: &str, icon: IconSource, right: f32, color: Color| {
            still(row())
                .role("button")
                .label(name)
                .pin(None, Some((metrics(self.body.size).0 - 16.0) / 2.0), Some(right), None)
                .cursor(Cursor::Pointer)
                .preserve_focus_on_press(true)
                .child(glyph(icon, 16.0, color))
        };
        let field_key = format!("{}-field", self.key);
        let emptied = self.choose.clone().filter(|_| current.is_some());
        let clear = emptied.map(|f| TxHandler::from_erased(move |s, _| f(s, None)));
        let mut trailing = Vec::new();
        if current.is_some() && !self.body.disabled {
            let (state, chosen, focus) = (Rc::clone(&self.access), self.choose, field_key.clone());
            let clear = TxHandler::from_erased(move |mut s, tx| {
                let field = state(s.reborrow());
                field.edit.clear();
                field.close();
                tx.focus(focus.clone(), false);
                if let Some(f) = &chosen {
                    f(s, None);
                }
            });
            trailing.push(part("Clear selection", (&icons::X).into(), 32.0, k.text_default).on_press(clear));
        }
        let mut caret = part("Show options", (&icons::CARET_UP_DOWN).into(), 8.0, k.text_subtle);
        if !self.body.disabled {
            let wire = wire.clone();
            caret = caret.on_press(TxHandler::from_erased(move |mut s, tx| {
                let field = (wire.state)(s.reborrow());
                if field.open {
                    wire.close(s)
                } else {
                    field.show_all()
                }
                tx.focus(field_key.clone(), false);
            }));
        }
        trailing.push(caret);
        Suggest { current, clear, ..self.body }.build(wire, trailing, k, layer)
    }
}
