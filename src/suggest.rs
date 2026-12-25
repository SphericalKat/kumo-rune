use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, EditLens, El, GridTrack, HasPopup, IconSource, InputPressHandler, Key, KeyEvent,
    KeyHandler, LayoutHandler, ScrollSpec, StateAccess, TextEdit, TextStyle, Transition, Tx, TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement, StrHandler};

use crate::base::{SHADOW_LG, SHADOW_XS, Size, fade, glyph, ringed, say, still};
use crate::input::{bare, field_box, metrics};
use crate::type_::{BASE, SM, XS, weight};
use crate::ui::lens;
use crate::{Field, Theme, icons};

/// What someone typed into an [`Autocomplete`], a [`Combobox`] or a [`CommandPalette`], and whether its list is open.
#[derive(Clone, Debug)]
pub struct SuggestState {
    pub edit: TextEdit,
    open: bool,
    active: Option<usize>,
    /// The list shows every option until someone types.
    all: bool,
    width: f32,
    search: TextEdit,
    visible: bool,
}

impl Default for SuggestState {
    fn default() -> SuggestState {
        SuggestState {
            edit: TextEdit::default(),
            open: false,
            active: None,
            all: false,
            width: 0.0,
            search: TextEdit::default(),
            visible: true,
        }
    }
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
        *self = SuggestState {
            open: true,
            active: Some(0),
            width: self.width,
            visible: self.visible,
            ..SuggestState::default()
        };
    }

    pub fn close(&mut self) {
        self.open = false;
        self.active = None;
        self.search.clear();
    }

    pub fn toggle(&mut self) {
        if self.open { self.close() } else { self.open() }
    }

    fn show_all(&mut self) {
        (self.open, self.all, self.active) = (true, true, None);
    }

    fn matches(&self, labels: &[String]) -> Vec<usize> {
        let query = if self.all { String::new() } else { folded(self.edit.text.trim()) };
        (0..labels.len()).filter(|&i| folded(&labels[i]).contains(&query)).collect()
    }

    fn query(&self, popup_search: bool) -> String {
        if self.all {
            return String::new();
        }
        let text = if popup_search { &self.search.text } else { &self.edit.text };
        folded(text.trim())
    }

    fn matches_items(&self, items: &[MenuItem], popup_search: bool) -> Vec<usize> {
        let query = self.query(popup_search);
        (0..items.len()).filter(|&i| folded(&items[i].label).contains(&query)).collect()
    }
}

/// A search key that ignores case, accents and punctuation, as Kumo's filter does.
fn folded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        if c.is_ascii() {
            if c.is_ascii_alphanumeric() || c.is_ascii_whitespace() {
                out.push(c);
            }
            continue;
        }
        if let Some(base) = accented(c) {
            out.push_str(base);
        } else if c.is_alphanumeric() || c.is_whitespace() {
            out.push(c);
        }
    }
    out
}

fn accented(c: char) -> Option<&'static str> {
    Some(match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'ạ' | 'ả' | 'ấ' | 'ầ' | 'ẩ' | 'ẫ' | 'ậ' | 'ắ' | 'ằ'
        | 'ẳ' | 'ẵ' | 'ặ' => "a",
        'æ' => "ae",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ď' | 'đ' | 'ð' => "d",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' | 'ẹ' | 'ẻ' | 'ẽ' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => {
            "e"
        }
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'ĥ' | 'ħ' => "h",
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' | 'ỉ' | 'ị' => "i",
        'ĵ' => "j",
        'ķ' | 'ĸ' => "k",
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'ọ' | 'ỏ' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ớ' | 'ờ'
        | 'ở' | 'ỡ' | 'ợ' => "o",
        'œ' => "oe",
        'ŕ' | 'ŗ' | 'ř' => "r",
        'ś' | 'ŝ' | 'ş' | 'š' | 'ſ' => "s",
        'ß' => "ss",
        'ţ' | 'ť' | 'ŧ' | 'þ' => "t",
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ụ' | 'ủ' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => {
            "u"
        }
        'ŵ' => "w",
        'ý' | 'ÿ' | 'ŷ' | 'ỳ' | 'ỵ' | 'ỷ' | 'ỹ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        _ => return None,
    })
}

type Choose = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;
/// Gets the id of the chosen option, or `None` when someone clears it.
type Change = Rc<dyn Fn(StateAccess<'_>, Option<&str>)>;
type ManyChange = Rc<dyn Fn(StateAccess<'_>, &[String])>;
type TextChange = Rc<dyn Fn(StateAccess<'_>, &str)>;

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Combobox,
    Autocomplete,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TriggerKind {
    Input,
    Value,
    Multiple,
    Custom,
}

#[derive(Clone)]
struct MenuItem {
    id: String,
    label: String,
    display: Option<String>,
    note: Option<String>,
    /// Shows the note inline in the small secondary style after a dash.
    hint: bool,
    disabled: bool,
    group: Option<String>,
    separator_before: bool,
}

struct Common<'a> {
    state: &'a SuggestState,
    placeholder: String,
    name: String,
    size: Size,
    invalid: bool,
    disabled: bool,
    browse: bool,
    width: Option<f32>,
    field_label: Option<String>,
    description: Option<String>,
    error: Option<String>,
}

#[derive(Clone)]
struct PopupWire {
    key: String,
    state: Lens<SuggestState>,
    items: Rc<[MenuItem]>,
    selected: Rc<[bool]>,
    choose: Choose,
    kind: Kind,
    name: String,
    empty: String,
    popup_search: bool,
    restore: Option<Rc<str>>,
}

impl PopupWire {
    fn list_key(&self) -> String {
        format!("{}-list", self.key)
    }

    fn row_key(&self, option: usize) -> String {
        format!("{}-option-{option}", self.key)
    }

    fn search_key(&self) -> String {
        format!("{}-search", self.key)
    }

    fn watch_visibility(&self, e: El) -> El {
        let state = Rc::clone(&self.state);
        e.on_visible_handler(BoolHandler::from_erased(move |s, on, _| (state)(s).visible = on))
    }

    fn selected_pos(&self, state: &SuggestState) -> Option<usize> {
        let shown = state.matches_items(&self.items, self.popup_search);
        shown.iter().position(|&idx| self.selected.get(idx).copied().unwrap_or(false) && !self.items[idx].disabled)
    }

    fn close(&self, s: StateAccess<'_>) {
        let state = (self.state)(s);
        state.close();
        if self.kind == Kind::Combobox {
            let label = self.restore.as_deref().unwrap_or("");
            if label != state.edit.text {
                state.edit.replace_text(label);
            }
        }
    }

    /// The row a combobox highlights when its list opens from the keyboard.
    fn open_highlight(&self, state: &SuggestState, key: &Key) -> Option<usize> {
        if let Some(pos) = self.selected_pos(state) {
            return Some(pos);
        }
        let shown = state.matches_items(&self.items, self.popup_search);
        let enabled: Vec<usize> = (0..shown.len()).filter(|&pos| !self.items[shown[pos]].disabled).collect();
        match key {
            Key::Up => enabled.last().copied(),
            _ => enabled.first().copied(),
        }
    }

    fn step(&self, mut s: StateAccess<'_>, key: &Key, tx: &mut Tx) -> bool {
        let state = (self.state)(s.reborrow());
        let shown = state.matches_items(&self.items, self.popup_search);
        if shown.is_empty() {
            return false;
        }
        let enabled: Vec<usize> = (0..shown.len()).filter(|&pos| !self.items[shown[pos]].disabled).collect();
        if enabled.is_empty() {
            return false;
        }
        let at = state.active.and_then(|a| enabled.iter().position(|&p| p == a));
        let last = enabled.len() - 1;
        let next = match (key, at) {
            (Key::Down, Some(k)) if k < last => Some(enabled[k + 1]),
            (Key::Down, Some(_)) => None,
            (Key::Down, None) => Some(enabled[0]),
            (Key::Up, Some(k)) if k > 0 => Some(enabled[k - 1]),
            (Key::Up, Some(_)) => None,
            (Key::Up, None) => Some(enabled[last]),
            _ => return false,
        };
        state.active = next;
        if let Some(next) = next {
            tx.scroll_into_view_in(self.list_key(), self.row_key(shown[next]));
        }
        true
    }

    fn pick_active(&self, mut s: StateAccess<'_>, tx: &mut Tx) {
        let state = (self.state)(s.reborrow());
        let shown = state.matches_items(&self.items, self.popup_search);
        let picked = state.active.and_then(|at| shown.get(at).copied());
        if let Some(idx) = picked.filter(|&i| !self.items[i].disabled) {
            (self.choose)(s, idx, tx);
        }
    }

    fn bind_row(&self, e: El, idx: usize, pos: usize, count: usize) -> El {
        let item = &self.items[idx];
        let (hover, press) = (self.clone(), self.clone());
        let e = e
            .key(self.row_key(idx))
            .role("option")
            .label(item.label.clone())
            .position_in_set(pos + 1, count)
            .preserve_focus_on_press(true)
            .on_hover_handler(TxHandler::from_erased(move |s, _| (hover.state)(s).active = Some(pos)));
        if item.disabled { e } else { e.on_press(TxHandler::from_erased(move |s, tx| (press.choose)(s, idx, tx))) }
    }

    fn bind_input(&self, e: El, state: &SuggestState) -> El {
        let edit = Rc::clone(&self.state);
        let e = e
            .role("combobox")
            .label(self.name.clone())
            .has_popup(HasPopup::Listbox)
            .expanded(state.open)
            .on_edit_handler(EditLens::from_erased(move |s| &mut edit(s).edit));
        let shown = state.matches_items(&self.items, self.popup_search);
        let active = state.active.and_then(|at| shown.get(at).copied());
        let e = if state.open { e.controls(self.list_key()) } else { e };
        match active {
            Some(idx) if state.open => e.active_descendant(self.row_key(idx)),
            _ => e,
        }
    }

    fn bind_trigger(&self, e: El, state: &SuggestState) -> El {
        let e = e.role("combobox").label(self.name.clone()).has_popup(HasPopup::Listbox).expanded(state.open);
        let shown = state.matches_items(&self.items, self.popup_search);
        let active = state.active.and_then(|at| shown.get(at).copied());
        let e = if state.open { e.controls(self.list_key()) } else { e };
        match active {
            Some(idx) if state.open => e.active_descendant(self.row_key(idx)),
            _ => e,
        }
    }

    fn row_el(&self, item: &MenuItem, selected: bool, highlighted: bool, k: &Theme) -> El {
        let disabled = item.disabled;
        let ink = if disabled { k.text_subtle } else { k.text_default };
        let style = if self.kind == Kind::Autocomplete && selected { weight(BASE, 500.0) } else { BASE };
        let content = if let Some(note) = &item.note {
            if item.hint {
                row()
                    .items_baseline()
                    .child(say(item.label.clone(), style, ink).a11y_hidden())
                    .child(say(format!(" — {note}"), XS, k.text_subtle).a11y_hidden())
            } else {
                row()
                    .gap(8.0)
                    .items_center()
                    .child(say(item.label.clone(), style, ink).a11y_hidden())
                    .child(say(note.clone(), BASE, k.text_subtle).a11y_hidden())
            }
        } else {
            say(item.label.clone(), style, ink).a11y_hidden()
        }
        .h(style.line_px());
        let mut e = el()
            .grid_columns(&[GridTrack::fr(1.0), GridTrack::fixed(16.0)])
            .gap(8.0)
            .mx(6.0)
            .px(8.0)
            .py(6.0)
            .radius(4.0)
            .unselectable()
            .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer });
        if highlighted && !disabled {
            e = e.fill(k.tint);
        }
        e = e.child(content);
        if selected {
            e = e.child(row().h(21.0).items_center().child(glyph(&icons::CHECK, 14.0, ink)));
        }
        if disabled { e.layer_opacity(0.6) } else { e }
    }

    fn render_rows(&self, shown: &[usize], active: Option<usize>, k: &Theme) -> El {
        let mut out: Vec<El> = Vec::new();
        let mut open: Option<(String, Vec<El>)> = None;
        let mut first_group = true;
        let mut any = false;
        for (pos, &idx) in shown.iter().enumerate() {
            let item = &self.items[idx];
            if item.separator_before && any {
                let sep = el().w_full().mx(0.0).my(4.0).h(1.0).fill(k.line).role("separator");
                match open.as_mut() {
                    Some((_, kids)) => kids.push(sep),
                    None => out.push(sep),
                }
            }
            let selected = self.selected.get(idx).copied().unwrap_or(false);
            let visual = self.row_el(item, selected, active == Some(pos), k);
            let row = self.bind_row(visual, idx, pos, shown.len());
            match &item.group {
                Some(name) => {
                    let fresh = match open.as_ref() {
                        Some((current, _)) => current != name,
                        None => true,
                    };
                    if fresh {
                        if let Some((old, kids)) = open.take() {
                            out.push(group_box(old, kids, first_group, self.kind, k));
                            first_group = false;
                        }
                        open = Some((name.clone(), Vec::new()));
                    }
                    if let Some((_, kids)) = open.as_mut() {
                        kids.push(row);
                    }
                }
                None => {
                    if let Some((old, kids)) = open.take() {
                        out.push(group_box(old, kids, first_group, self.kind, k));
                        first_group = false;
                    }
                    out.push(row);
                }
            }
            any = true;
        }
        if let Some((old, kids)) = open.take() {
            out.push(group_box(old, kids, first_group, self.kind, k));
        }
        col().w_full().children(out)
    }

    fn build_search(&self, state: &SuggestState, placeholder: &str, k: &Theme, trigger_key: &str) -> El {
        let (typed, keys, blur, edit) = (self.clone(), self.clone(), self.clone(), Rc::clone(&self.state));
        let trigger = trigger_key.to_owned();
        let field = bare(&state.search, BASE, k, placeholder)
            .key(self.search_key())
            .role("combobox")
            .label(placeholder)
            .color(k.text_default)
            .w_full()
            .h(36.0)
            .pt(8.0)
            .pl(12.0)
            .pr(12.0)
            .autofocus()
            .on_edit_handler(EditLens::from_erased(move |s| &mut edit(s).search))
            .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                let state = (typed.state)(s.reborrow());
                state.all = false;
                state.active = None;
                state.open = true;
            }))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                match &ev.key {
                    Key::Escape => {
                        keys.close(s);
                        tx.focus(trigger.clone(), true);
                    }
                    Key::Enter => keys.pick_active(s, tx),
                    Key::Tab => {
                        keys.close(s);
                        tx.focus(trigger.clone(), true);
                    }
                    key => return keys.step(s, key, tx),
                }
                true
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)));
        still(ringed(row().w_full().h(36.0).corners([8.0, 8.0, 0.0, 0.0]).fill(k.control), 1.0, k.line, &[]))
            .focus_within_flat()
            .focus_within_ring(1.5, 0.0, k.focus_soft())
            .mx(0.0)
            .mt(-6.0)
            .mb(8.0)
            .child(field.shrink())
    }

    #[allow(clippy::too_many_arguments)]
    fn build_popup(
        &self,
        state: &SuggestState,
        k: &Theme,
        layer: &mut Vec<El>,
        anchor: &str,
        width: f32,
        search_placeholder: Option<&str>,
        max_height: Option<f32>,
        trigger_key: &str,
    ) {
        if !state.open || !state.visible {
            return;
        }
        let shown = state.matches_items(&self.items, self.popup_search);
        if self.kind == Kind::Autocomplete && shown.is_empty() {
            return;
        }
        let fill = match self.kind {
            Kind::Combobox => k.base,
            Kind::Autocomplete => k.control,
        };
        let leave = Rc::clone(&self.state);
        let mut popup =
            col().py(6.0).radius(8.0).fill(fill).min_w(width).preserve_focus_on_press(true).on_hover_change_handler(
                BoolHandler::from_erased(move |s, inside, _| {
                    if !inside {
                        (leave)(s).active = None;
                    }
                }),
            );
        popup = match max_height {
            Some(h) => popup.max_h(h),
            None => popup.max_h(384.0),
        };
        if let Some(placeholder) = search_placeholder {
            popup = popup.child(self.build_search(state, placeholder, k, trigger_key));
        }
        if self.kind == Kind::Combobox && shown.is_empty() {
            let style = TextStyle { size: 14.8, ..BASE.lh(16.0) };
            popup = popup.child(row().mx(6.0).px(16.0).py(8.0).role("status").child(say(
                self.empty.clone(),
                style,
                k.text_subtle,
            )));
        }
        let rows = self.render_rows(&shown, state.active, k);
        let list = col()
            .key(self.list_key())
            .role("listbox")
            .label(self.name.clone())
            .w_full()
            .min_h(0.0)
            .shrink()
            .scroll(ScrollSpec::default())
            .preserve_focus_on_press(true)
            .child(rows);
        let popup = ringed(popup.child(list), 1.0, k.line, SHADOW_LG)
            .instant_changes()
            .instant_entrances()
            .transition(Transition::none());
        let place = FloatingPlacement::new(Placement::BottomStart).gap(4.0).margin(4.5);
        layer.push(place.apply(popup, anchor));
    }
}

fn group_box(name: String, kids: Vec<El>, first: bool, kind: Kind, k: &Theme) -> El {
    let mut g = col().w_full().role("group").label(name.clone());
    if !first {
        let border = if kind == Kind::Combobox { k.hairline } else { k.line };
        g = g.mt(8.0).pt(8.0).border_sides([1.0, 0.0, 0.0, 0.0], border).border_layout();
    }
    let ink = if kind == Kind::Combobox { k.text_subtle } else { k.text_strong };
    let label = row().mx(6.0).px(8.0).py(6.0).child(say(name, SM, ink).a11y_hidden());
    g.child(label).children(kids)
}

fn wrap_field(label: Option<&str>, description: Option<&str>, error: Option<&str>, control: El, k: &Theme) -> El {
    match label {
        Some(name) => {
            let mut field = Field::new(name, control);
            if let Some(text) = description {
                field = field.description(text);
            }
            if let Some(text) = error {
                field = field.error(Some(text));
            }
            field.build(k)
        }
        None => control,
    }
}

fn input_icons(size: Size) -> (f32, f32, f32, f32) {
    match size {
        Size::Xs => (28.0, 12.0, 20.0, 4.0),
        Size::Sm => (36.0, 14.0, 24.0, 6.0),
        Size::Base => (48.0, 16.0, 32.0, 8.0),
        Size::Lg => (56.0, 18.0, 36.0, 12.0),
    }
}

fn value_icons(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Xs => (20.0, 12.0, 4.0),
        Size::Sm => (24.0, 14.0, 6.0),
        Size::Base => (32.0, 16.0, 8.0),
        Size::Lg => (40.0, 18.0, 12.0),
    }
}

fn field_ring(k: &Theme, invalid: bool) -> (Color, Color) {
    if invalid { (k.danger, k.danger.alpha(k.danger.a * 0.5)) } else { (k.line, k.focus_soft()) }
}

/// A text field that suggests ways to finish what you type.
pub struct Autocomplete<'a> {
    key: String,
    access: Lens<SuggestState>,
    items: Vec<MenuItem>,
    group: Option<String>,
    separator: bool,
    choose: Option<StrHandler>,
    change: Option<TextChange>,
    body: Common<'a>,
}

impl<'a> Autocomplete<'a> {
    /// `access` reaches the [`SuggestState`] in your state. Screen readers read `label`.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        label: impl Into<String>,
        state: &'a SuggestState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut SuggestState + 'static,
    ) -> Autocomplete<'a> {
        let body = Common {
            state,
            placeholder: String::new(),
            name: label.into(),
            size: Size::Base,
            invalid: false,
            disabled: false,
            browse: false,
            width: None,
            field_label: None,
            description: None,
            error: None,
        };
        Autocomplete {
            key: key.into(),
            access: lens(access),
            items: Vec::new(),
            group: None,
            separator: false,
            choose: None,
            change: None,
            body,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.body.placeholder = text.into();
        self
    }

    pub fn options<T: Into<String>>(mut self, options: impl IntoIterator<Item = T>) -> Self {
        for label in options {
            let sep = self.separator;
            self.separator = false;
            let label = label.into();
            self.items.push(MenuItem {
                id: label.clone(),
                label,
                display: None,
                note: None,
                hint: false,
                disabled: false,
                group: self.group.clone(),
                separator_before: sep,
            });
        }
        self
    }

    /// Starts a group. The options after it belong to it.
    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.group = Some(label.into());
        self
    }

    /// Puts a divider before the next option.
    pub fn separator(mut self) -> Self {
        self.separator = true;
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

    /// A visible label above the field, with an optional description or error under it.
    pub fn field_label(mut self, text: impl Into<String>) -> Self {
        self.body.field_label = Some(text.into());
        self
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.body.description = Some(text.into());
        self
    }

    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.body.error = Some(text.into());
        self
    }

    pub fn width(mut self, points: f32) -> Self {
        self.body.width = Some(points);
        self
    }

    /// Runs with the text of the suggestion someone chooses.
    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, text, _| f(s.downcast::<S>(), text)));
        self
    }

    /// Runs after each edit with the text in the field.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.change = Some(Rc::new(move |s, text| f(s.downcast::<S>(), text)));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let state = self.body.state;
        let invalid = self.body.invalid || self.body.error.is_some();
        let disabled = self.body.disabled;
        let items: Rc<[MenuItem]> = self.items.into();
        let selected: Rc<[bool]> = items.iter().map(|item| item.label == state.edit.text).collect();
        let (access, words, chosen, changed) = (Rc::clone(&self.access), Rc::clone(&items), self.choose, self.change);
        let change_c = changed.clone();
        let choose: Choose = Rc::new(move |mut s, idx, tx| {
            let label = words[idx].label.clone();
            {
                let field = access(s.reborrow());
                field.edit.replace_text(&label);
                field.close();
            }
            if let Some(f) = &change_c {
                f(s.reborrow(), &label);
            }
            if let Some(f) = &chosen {
                f(s, &label, tx);
            }
        });
        let wire = PopupWire {
            key: self.key.clone(),
            state: Rc::clone(&self.access),
            items: Rc::clone(&items),
            selected,
            choose,
            kind: Kind::Autocomplete,
            name: self.body.name.clone(),
            empty: String::new(),
            popup_search: false,
            restore: None,
        };
        let (h, pad, _, radius, font) = metrics(self.body.size);
        let anchor = format!("{}-anchor", self.key);
        let field_key = format!("{}-field", self.key);
        let (typed, keys, blur, measure, change) =
            (wire.clone(), wire.clone(), wire.clone(), Rc::clone(&self.access), changed);
        let changed_on_key = change.clone();
        let input = bare(&state.edit, font, k, &self.body.placeholder)
            .key(field_key)
            .color(if disabled { k.text_inactive } else { k.text_default })
            .invalid(invalid)
            .disabled(disabled)
            .w_full()
            .h(h)
            .select_all_on_focus(true)
            .pt(((h - font.line_px()) / 2.0).ceil())
            .pl(pad)
            .pr(pad)
            .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                let text = {
                    let state = (typed.state)(s.reborrow());
                    state.all = false;
                    state.active = None;
                    let text = state.edit.text.clone();
                    state.open = !text.is_empty();
                    text
                };
                if let Some(f) = &change {
                    f(s, &text);
                }
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                let state = (keys.state)(s.reborrow());
                match &ev.key {
                    Key::Escape => {
                        if state.open {
                            keys.close(s);
                        } else if !state.edit.text.is_empty() {
                            state.edit.clear();
                            drop(state);
                            if let Some(f) = &changed_on_key {
                                f(s, "");
                            }
                        }
                    }
                    Key::Down | Key::Up if !state.open => {
                        state.all = false;
                        state.active = None;
                        state.open = true;
                    }
                    Key::Enter if state.open => {
                        if state.active.is_some() {
                            keys.pick_active(s, tx);
                        } else {
                            keys.close(s);
                        }
                    }
                    Key::Tab if state.open => keys.close(s),
                    Key::Down | Key::Up => return keys.step(s, &ev.key, tx),
                    _ => return false,
                }
                true
            }));
        let input = wire.bind_input(input, state);
        let mut box_el = wire.watch_visibility(
            field_box(row(), k, radius, invalid)
                .key(anchor.clone())
                .on_layout_handler(LayoutHandler::from_erased(move |s, [_, _, w, _], _| (measure)(s).width = w))
                .child(input.shrink()),
        );
        box_el = match self.body.width {
            Some(w) => box_el.w(w),
            None => box_el.w_full(),
        };
        let width = self.body.width.unwrap_or(state.width);
        wire.build_popup(state, k, layer, &anchor, width, None, None, &anchor);
        let control = box_el;
        wrap_field(
            self.body.field_label.as_deref(),
            self.body.description.as_deref(),
            self.body.error.as_deref(),
            control,
            k,
        )
    }
}

/// One choice from a long list that you search by typing.
pub struct Combobox<'a> {
    key: String,
    access: Lens<SuggestState>,
    items: Vec<MenuItem>,
    group: Option<String>,
    separator: bool,
    current: Option<String>,
    selected_many: Vec<String>,
    multiple: bool,
    trigger: TriggerKind,
    input_side_top: bool,
    search_placeholder: Option<String>,
    empty: String,
    max_height: Option<f32>,
    choose: Option<Change>,
    choose_many: Option<ManyChange>,
    body: Common<'a>,
}

impl<'a> Combobox<'a> {
    /// `access` reaches the [`SuggestState`] in your state. Screen readers read `label`.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        label: impl Into<String>,
        state: &'a SuggestState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut SuggestState + 'static,
    ) -> Combobox<'a> {
        let body = Common {
            state,
            placeholder: String::new(),
            name: label.into(),
            size: Size::Base,
            invalid: false,
            disabled: false,
            browse: true,
            width: None,
            field_label: None,
            description: None,
            error: None,
        };
        Combobox {
            key: key.into(),
            access: lens(access),
            items: Vec::new(),
            group: None,
            separator: false,
            current: None,
            selected_many: Vec::new(),
            multiple: false,
            trigger: TriggerKind::Input,
            input_side_top: false,
            search_placeholder: None,
            empty: "No labels found.".into(),
            max_height: None,
            choose: None,
            choose_many: None,
            body,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.body.placeholder = text.into();
        self
    }

    pub fn option(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.push_option(id.into(), label.into(), None, false, false);
        self
    }

    /// An option whose trigger shows `shown` instead of the row label.
    pub fn option_shown(mut self, id: impl Into<String>, label: impl Into<String>, shown: impl Into<String>) -> Self {
        self.push_option(id.into(), label.into(), None, false, false);
        if let Some(last) = self.items.last_mut() {
            last.display = Some(shown.into());
        }
        self
    }

    /// An option with a secondary detail beside its label.
    pub fn option_detail(mut self, id: impl Into<String>, label: impl Into<String>, detail: impl Into<String>) -> Self {
        self.push_option(id.into(), label.into(), Some(detail.into()), false, false);
        self
    }

    /// An option with a small hint after its label, which can be disabled.
    pub fn option_hint(
        mut self,
        id: impl Into<String>,
        label: impl Into<String>,
        hint: impl Into<String>,
        disabled: bool,
    ) -> Self {
        self.push_option(id.into(), label.into(), Some(hint.into()), true, disabled);
        self
    }

    /// Starts a group. The options after it belong to it.
    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.group = Some(label.into());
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

    /// The width of the trigger. Without it, the trigger fills its parent.
    pub fn width(mut self, points: f32) -> Self {
        self.body.width = Some(points);
        self
    }

    /// A visible label above the trigger, with an optional description or error under it.
    pub fn field_label(mut self, text: impl Into<String>) -> Self {
        self.body.field_label = Some(text.into());
        self
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.body.description = Some(text.into());
        self
    }

    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.body.error = Some(text.into());
        self
    }

    /// A button trigger that shows the chosen label.
    pub fn trigger_value(mut self) -> Self {
        self.trigger = TriggerKind::Value;
        self
    }

    /// A quiet button trigger with the chosen label and a caret.
    pub fn trigger_custom(mut self) -> Self {
        self.trigger = TriggerKind::Custom;
        self
    }

    /// A search field inside the popup, above the list.
    pub fn search(mut self, placeholder: impl Into<String>) -> Self {
        self.search_placeholder = Some(placeholder.into());
        self
    }

    /// The text shown when no option matches.
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty = text.into();
        self
    }

    /// The most the popup may be tall.
    pub fn max_height(mut self, points: f32) -> Self {
        self.max_height = Some(points);
        self
    }

    /// Lets someone choose several options, shown as chips in the field.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        if multiple {
            self.trigger = TriggerKind::Multiple;
        }
        self
    }

    /// Puts the search field above the chips in a multiple combobox.
    pub fn input_side_top(mut self) -> Self {
        self.input_side_top = true;
        self
    }

    /// The chosen ids in a multiple combobox.
    pub fn selected(mut self, ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.selected_many = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Runs with the id of the option someone chooses, or with `None` when they clear it.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, id| f(s.downcast::<S>(), id)));
        self
    }

    /// Runs with every chosen id in a multiple combobox.
    pub fn on_change_many<S: 'static>(mut self, f: impl Fn(&mut S, &[String]) + 'static) -> Self {
        self.choose_many = Some(Rc::new(move |s, ids| f(s.downcast::<S>(), ids)));
        self
    }

    fn push_option(&mut self, id: String, label: String, note: Option<String>, hint: bool, disabled: bool) {
        let separator_before = self.separator;
        self.separator = false;
        self.items.push(MenuItem {
            id,
            label,
            display: None,
            note,
            hint,
            disabled,
            group: self.group.clone(),
            separator_before,
        });
    }

    pub fn build(mut self, k: &Theme, layer: &mut Vec<El>) -> El {
        let state = self.body.state;
        let invalid = self.body.invalid || self.body.error.is_some();
        let items_vec = std::mem::take(&mut self.items);
        let items: Rc<[MenuItem]> = items_vec.into();
        let current_idx = self.current.as_deref().and_then(|id| items.iter().position(|item| item.id == id));
        let selected: Rc<[bool]> = if self.multiple {
            items.iter().map(|item| self.selected_many.contains(&item.id)).collect()
        } else {
            items.iter().enumerate().map(|(i, _)| Some(i) == current_idx).collect()
        };
        let restore: Option<Rc<str>> = current_idx.map(|i| Rc::from(items[i].label.as_str()));
        let anchor = format!("{}-anchor", self.key);
        let restore_focus = (self.search_placeholder.is_some()
            && matches!(self.trigger, TriggerKind::Value | TriggerKind::Custom))
        .then(|| anchor.clone());
        let (access, words, change, change_many) =
            (Rc::clone(&self.access), Rc::clone(&items), self.choose.clone(), self.choose_many.clone());
        let choose: Choose = if self.multiple {
            let chosen_now = self.selected_many.clone();
            Rc::new(move |mut s, idx, _| {
                let id = words[idx].id.clone();
                let mut next = chosen_now.clone();
                match next.iter().position(|x| *x == id) {
                    Some(at) => {
                        next.remove(at);
                    }
                    None => next.push(id),
                }
                {
                    let field = access(s.reborrow());
                    let typed = !field.edit.text.is_empty();
                    field.edit.clear();
                    if typed {
                        field.close();
                    }
                }
                if let Some(f) = &change_many {
                    f(s, &next);
                }
            })
        } else {
            Rc::new(move |mut s, idx, tx| {
                let (label, id) = (words[idx].label.clone(), words[idx].id.clone());
                {
                    let field = access(s.reborrow());
                    field.edit.replace_text(&label);
                    field.close();
                }
                if let Some(key) = &restore_focus {
                    tx.focus(key.clone(), false);
                }
                if let Some(f) = &change {
                    f(s, Some(&id));
                }
            })
        };
        let wire = PopupWire {
            key: self.key.clone(),
            state: Rc::clone(&self.access),
            items: Rc::clone(&items),
            selected,
            choose,
            kind: Kind::Combobox,
            name: self.body.name.clone(),
            empty: self.empty.clone(),
            popup_search: self.search_placeholder.is_some(),
            restore,
        };
        let field_key = format!("{}-field", self.key);
        let measure = Rc::clone(&self.access);
        let measure = move |e: El| {
            let measure = Rc::clone(&measure);
            e.on_layout_handler(LayoutHandler::from_erased(move |s, [_, _, w, _], _| (measure)(s).width = w))
        };
        let trigger = match self.trigger {
            TriggerKind::Input => {
                self.build_input_trigger(&wire, state, k, &anchor, &field_key, current_idx.is_some(), invalid, &measure)
            }
            TriggerKind::Value => {
                self.build_value_trigger(&wire, state, k, &anchor, current_idx, &items, invalid, &measure)
            }
            TriggerKind::Custom => self.build_custom_trigger(&wire, state, k, &anchor, current_idx, &items, &measure),
            TriggerKind::Multiple => {
                self.build_multiple_trigger(&wire, state, k, &anchor, &field_key, invalid, &measure)
            }
        };
        let trigger = wire.watch_visibility(trigger);
        let width = self.body.width.unwrap_or(state.width);
        wire.build_popup(state, k, layer, &anchor, width, self.search_placeholder.as_deref(), self.max_height, &anchor);
        wrap_field(
            self.body.field_label.as_deref(),
            self.body.description.as_deref(),
            self.body.error.as_deref(),
            trigger,
            k,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn build_input_trigger(
        &self,
        wire: &PopupWire,
        state: &SuggestState,
        k: &Theme,
        anchor: &str,
        field_key: &str,
        has_value: bool,
        invalid: bool,
        measure: &dyn Fn(El) -> El,
    ) -> El {
        let disabled = self.body.disabled;
        let (h, pad, _, radius, font) = metrics(self.body.size);
        let (pr, icon, clear_right, caret_right) = input_icons(self.body.size);
        let (typed, keys, blur) = (wire.clone(), wire.clone(), wire.clone());
        let clear_change = self.choose.clone().filter(|_| has_value);
        let clear_change_input = clear_change.clone();
        let input = bare(&state.edit, font, k, &self.body.placeholder)
            .key(field_key)
            .color(if disabled { k.text_inactive } else { k.text_default })
            .invalid(invalid)
            .disabled(disabled)
            .w_full()
            .h(h)
            .select_all_on_focus(true)
            .pt(((h - font.line_px()) / 2.0).ceil())
            .pl(pad)
            .pr(pr)
            .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                let state = (typed.state)(s.reborrow());
                state.all = false;
                state.active = None;
                let empty = state.edit.text.is_empty();
                state.open = true;
                if empty {
                    if let Some(f) = &clear_change_input {
                        f(s, None);
                    }
                }
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                let state = (keys.state)(s.reborrow());
                match &ev.key {
                    Key::Escape if state.open => keys.close(s),
                    Key::Down | Key::Up if !state.open => {
                        state.all = true;
                        state.open = true;
                        state.active = keys.open_highlight(state, &ev.key);
                    }
                    Key::Enter if state.open => keys.pick_active(s, tx),
                    Key::Tab if state.open => keys.close(s),
                    Key::Down | Key::Up if state.open => return keys.step(s, &ev.key, tx),
                    _ => return false,
                }
                true
            }));
        let input = wire.bind_input(input, state);
        let open = wire.clone();
        let input = input.on_input_press_handler(InputPressHandler::from_erased(move |mut s, _, _| {
            let state = (open.state)(s.reborrow());
            if !state.open {
                state.all = true;
                state.open = true;
                state.active = open.selected_pos(state);
            }
            false
        }));
        let focus = field_key.to_owned();
        let clear_focus = focus.clone();
        let part = |name: &str, icon: IconSource, size: f32, right: f32, color: Color| {
            still(row())
                .role("button")
                .label(name)
                .pin(None, Some((h - size) / 2.0), Some(right), None)
                .cursor(Cursor::Pointer)
                .preserve_focus_on_press(true)
                .child(glyph(icon, size, color))
        };
        let mut trailing = Vec::new();
        if has_value {
            let clear_state = Rc::clone(&self.access);
            let clear = part("Clear selection", (&icons::X).into(), icon, clear_right, k.text_default);
            let clear = if disabled {
                clear.layer_opacity(0.0)
            } else {
                clear.on_press(TxHandler::from_erased(move |mut s, tx| {
                    let state = (clear_state)(s.reborrow());
                    state.edit.clear();
                    state.all = true;
                    state.active = None;
                    drop(state);
                    tx.focus(clear_focus.clone(), false);
                    if let Some(f) = &clear_change {
                        f(s, None);
                    }
                }))
            };
            trailing.push(clear);
        }
        let caret = part("Show options", (&icons::CARET_UP_DOWN).into(), icon, caret_right, k.text_subtle);
        let caret = if disabled {
            caret
        } else {
            let toggle = wire.clone();
            caret.on_press(TxHandler::from_erased(move |mut s, tx| {
                let state = (toggle.state)(s.reborrow());
                if state.open {
                    toggle.close(s);
                } else {
                    state.all = true;
                    state.open = true;
                    state.active = toggle.selected_pos(state);
                }
                tx.focus(focus.clone(), false);
            }))
        };
        trailing.push(caret);
        let mut box_el =
            field_box(row(), k, radius, invalid).key(anchor.clone()).child(input.shrink()).children(trailing);
        box_el = measure(box_el);
        box_el = match self.body.width {
            Some(w) => box_el.w(w),
            None => box_el.w_full(),
        };
        if disabled { box_el.layer_opacity(0.5) } else { box_el }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_value_trigger(
        &self,
        wire: &PopupWire,
        state: &SuggestState,
        k: &Theme,
        anchor: &str,
        current_idx: Option<usize>,
        items: &[MenuItem],
        invalid: bool,
        measure: &dyn Fn(El) -> El,
    ) -> El {
        let disabled = self.body.disabled;
        let (h, pad, _, radius, font) = metrics(self.body.size);
        let (pr, icon, icon_right) = value_icons(self.body.size);
        let value = current_idx.map(|i| items[i].display.clone().unwrap_or_else(|| items[i].label.clone()));
        let placeholder = value.is_none();
        let text = value.unwrap_or_else(|| self.body.placeholder.clone());
        let ink = if disabled {
            k.text_inactive
        } else if placeholder {
            k.text_placeholder
        } else {
            k.text_default
        };
        let mut btn = still(row())
            .key(anchor)
            .focusable(true)
            .press_on_return()
            .items_center()
            .h(h)
            .pl(pad)
            .pr(pr)
            .radius(radius)
            .fill(k.control)
            .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer })
            .unselectable()
            .child(say(text, font, ink).a11y_hidden().shrink())
            .child(glyph(&icons::CARET_UP_DOWN, icon, k.text_subtle).pin(
                None,
                Some((h - icon) / 2.0),
                Some(icon_right),
                None,
            ));
        let (rest, focused) = field_ring(k, invalid);
        btn = ringed(btn, 1.0, rest, &[]).focus_ring(1.5, 0.0, focused);
        btn = measure(btn);
        btn = match self.body.width {
            Some(w) => btn.w(w),
            None => btn.w_fit(),
        };
        btn = wire.bind_trigger(btn, state);
        if disabled {
            return btn.layer_opacity(0.5);
        }
        let toggle = wire.clone();
        let search_focus = self.search_placeholder.as_ref().map(|_| wire.search_key());
        let search_focus_press = search_focus.clone();
        btn = btn.on_press(TxHandler::from_erased(move |mut s, tx| {
            let opened = {
                let state = (toggle.state)(s.reborrow());
                if state.open {
                    toggle.close(s);
                    false
                } else {
                    state.all = true;
                    state.open = true;
                    state.active = toggle.selected_pos(state);
                    true
                }
            };
            if opened {
                if let Some(key) = &search_focus_press {
                    tx.focus(key.clone(), false);
                }
            }
        }));
        let keys = wire.clone();
        let search_focus = search_focus.clone();
        btn.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
            let state = (keys.state)(s.reborrow());
            match &ev.key {
                Key::Escape if state.open => keys.close(s),
                Key::Down | Key::Up if !state.open => {
                    state.all = true;
                    state.open = true;
                    state.active = keys.open_highlight(state, &ev.key);
                    if let Some(key) = &search_focus {
                        tx.focus(key.clone(), true);
                    }
                }
                Key::Enter if state.open => keys.pick_active(s, tx),
                Key::Text(t) if t == " " && state.open => keys.pick_active(s, tx),
                Key::Down | Key::Up if state.open => return keys.step(s, &ev.key, tx),
                _ => return false,
            }
            true
        }))
    }

    #[allow(clippy::too_many_arguments)]
    fn build_custom_trigger(
        &self,
        wire: &PopupWire,
        state: &SuggestState,
        k: &Theme,
        anchor: &str,
        current_idx: Option<usize>,
        items: &[MenuItem],
        measure: &dyn Fn(El) -> El,
    ) -> El {
        let value = current_idx.map(|i| items[i].label.clone());
        let text = value.unwrap_or_else(|| self.body.placeholder.clone());
        let mut btn = still(row())
            .key(anchor)
            .focusable(true)
            .press_on_return()
            .items_center()
            .gap(4.0)
            .h(26.0)
            .pl(8.0)
            .pr(8.0)
            .radius(6.0)
            .fill(Color::TRANSPARENT)
            .hover_fill(k.tint)
            .cursor(Cursor::Pointer)
            .unselectable()
            .child(say(text, weight(XS, 500.0), k.text_default).a11y_hidden().truncate().shrink())
            .child(glyph(&icons::CARET_UP_DOWN, 14.0, k.text_subtle));
        btn = crate::base::focus_ring(btn, k);
        btn = measure(btn);
        btn = match self.body.width {
            Some(w) => btn.w(w),
            None => btn.w_fit(),
        };
        btn = wire.bind_trigger(btn, state);
        let toggle = wire.clone();
        let search_focus = self.search_placeholder.as_ref().map(|_| wire.search_key());
        let search_focus_press = search_focus.clone();
        btn = btn.on_press(TxHandler::from_erased(move |mut s, tx| {
            let opened = {
                let state = (toggle.state)(s.reborrow());
                if state.open {
                    toggle.close(s);
                    false
                } else {
                    state.all = true;
                    state.open = true;
                    state.active = toggle.selected_pos(state);
                    true
                }
            };
            if opened {
                if let Some(key) = &search_focus_press {
                    tx.focus(key.clone(), false);
                }
            }
        }));
        let keys = wire.clone();
        let search_focus = search_focus.clone();
        btn.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
            let state = (keys.state)(s.reborrow());
            match &ev.key {
                Key::Escape if state.open => keys.close(s),
                Key::Down | Key::Up if !state.open => {
                    state.all = true;
                    state.open = true;
                    state.active = keys.open_highlight(state, &ev.key);
                    if let Some(key) = &search_focus {
                        tx.focus(key.clone(), true);
                    }
                }
                Key::Enter if state.open => keys.pick_active(s, tx),
                Key::Text(t) if t == " " && state.open => keys.pick_active(s, tx),
                Key::Down | Key::Up if state.open => return keys.step(s, &ev.key, tx),
                _ => return false,
            }
            true
        }))
    }

    #[allow(clippy::too_many_arguments)]
    fn build_multiple_trigger(
        &self,
        wire: &PopupWire,
        state: &SuggestState,
        k: &Theme,
        anchor: &str,
        field_key: &str,
        invalid: bool,
        measure: &dyn Fn(El) -> El,
    ) -> El {
        let disabled = self.body.disabled;
        let (h_min, _, _, radius, font) = metrics(self.body.size);
        let (rest, focused) = field_ring(k, invalid);
        let mut outer = col()
            .key(anchor)
            .role("group")
            .radius(radius)
            .fill(k.control)
            .px(6.0)
            .py(4.0)
            .min_h(h_min)
            .cursor(Cursor::Text);
        outer = ringed(outer, 1.0, rest, &[]).focus_within_flat().focus_within_ring(1.5, 0.0, focused);
        outer = measure(outer);
        outer = match self.body.width {
            Some(w) => outer.w(w),
            None => outer.w_full(),
        };
        let (typed, keys, blur) = (wire.clone(), wire.clone(), wire.clone());
        let change_many = self.choose_many.clone();
        let chosen_now = self.selected_many.clone();
        let mut input = bare(&state.edit, font, k, &self.body.placeholder)
            .key(field_key)
            .color(if disabled { k.text_inactive } else { k.text_default })
            .invalid(invalid)
            .disabled(disabled)
            .h(font.line_px() + 8.0)
            .select_all_on_focus(true)
            .pt(4.0)
            .pl(8.0)
            .pr(8.0)
            .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                let state = (typed.state)(s.reborrow());
                state.all = false;
                state.active = None;
                state.open = true;
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                let state = (keys.state)(s.reborrow());
                match &ev.key {
                    Key::Escape if state.open => keys.close(s),
                    Key::Down | Key::Up if !state.open => {
                        state.all = true;
                        state.open = true;
                        state.active = keys.open_highlight(state, &ev.key);
                    }
                    Key::Enter if state.open => keys.pick_active(s, tx),
                    Key::Tab if state.open => keys.close(s),
                    Key::Backspace if state.edit.text.is_empty() && !chosen_now.is_empty() => {
                        let next = chosen_now[..chosen_now.len() - 1].to_vec();
                        state.active = None;
                        drop(state);
                        if let Some(f) = &change_many {
                            f(s, &next);
                        }
                        return true;
                    }
                    Key::Down | Key::Up if state.open => return keys.step(s, &ev.key, tx),
                    _ => return false,
                }
                true
            }));
        input = wire.bind_input(input, state);
        let open = wire.clone();
        let mut input = input.on_input_press_handler(InputPressHandler::from_erased(move |mut s, _, _| {
            let state = (open.state)(s.reborrow());
            if !state.open {
                state.all = true;
                state.open = true;
                state.active = None;
            }
            false
        }));
        input = if self.input_side_top { input.w_full() } else { input.grow(1.0).min_w(100.0).shrink() };
        let mut chips_row = row().w_full().flex_wrap().items_center().gap(6.0);
        for id in &self.selected_many {
            let Some(item) = wire.items.iter().find(|item| item.id == *id) else { continue };
            let id = id.clone();
            let remove_change = self.choose_many.clone();
            let current = self.selected_many.clone();
            let focus = field_key.to_owned();
            let mut remove = still(row())
                .role("button")
                .label("Remove")
                .cursor(Cursor::Pointer)
                .preserve_focus_on_press(true)
                .fill(Color::TRANSPARENT)
                .hover_fill(k.fill_hover)
                .radius(6.0)
                .px(4.0)
                .py(4.0)
                .child(glyph(&icons::X, 10.0, k.text_default));
            if !disabled {
                remove = remove.on_press(TxHandler::from_erased(move |mut s, tx| {
                    let next: Vec<String> = current.iter().filter(|x| **x != id).cloned().collect();
                    tx.focus(focus.clone(), false);
                    if let Some(f) = &remove_change {
                        f(s, &next);
                    }
                }));
            }
            let chip = ringed(
                row()
                    .items_center()
                    .gap(10.0)
                    .h(24.0)
                    .pl(8.0)
                    .pr(3.0)
                    .radius(4.0)
                    .fill(k.overlay)
                    .unselectable()
                    .child(say(item.label.clone(), SM, k.text_default))
                    .child(remove),
                1.0,
                k.hairline,
                &[],
            );
            chips_row = chips_row.child(chip);
        }
        if self.input_side_top {
            outer = outer.child(col().w_full().gap(4.0).child(input).child(chips_row));
        } else {
            outer = outer.child(chips_row.child(input));
        }
        if disabled { outer.layer_opacity(0.5) } else { outer }
    }
}

struct Command {
    icon: Option<IconSource>,
    label: String,
    press: TxHandler,
}

/// A window-wide search for commands and pages. Open it with [`SuggestState::open`].
pub struct CommandPalette<'a> {
    key: String,
    state: &'a SuggestState,
    access: Lens<SuggestState>,
    placeholder: String,
    empty: String,
    groups: Vec<(String, usize)>,
    commands: Vec<Command>,
}

impl<'a> CommandPalette<'a> {
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &'a SuggestState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut SuggestState + 'static,
    ) -> CommandPalette<'a> {
        CommandPalette {
            key: key.into(),
            state,
            access: lens(access),
            placeholder: "Type a command or search...".into(),
            empty: "No results found".into(),
            groups: Vec::new(),
            commands: Vec::new(),
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// The text that shows when nothing matches.
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty = text.into();
        self
    }

    /// Starts a group. The items after it belong to it.
    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.groups.push((label.into(), self.commands.len()));
        self
    }

    /// `press` runs after the palette closes.
    pub fn item<M>(
        mut self,
        icon: Option<IconSource>,
        label: impl Into<String>,
        press: impl rune::IntoPressHandler<M>,
    ) -> Self {
        self.commands.push(Command { icon, label: label.into(), press: press.into_tx_handler() });
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) {
        if !self.state.open {
            return;
        }
        let labels: Rc<[String]> = self.commands.iter().map(|c| c.label.clone()).collect();
        let presses: Vec<TxHandler> = self.commands.iter().map(|c| c.press.clone()).collect();
        let state = Rc::clone(&self.access);
        let choose: Choose = Rc::new(move |mut s, i, tx| {
            state(s.reborrow()).close();
            presses[i].call(s, tx);
        });
        let wire = Wiring { key: self.key, state: self.access, labels, choose, chosen: None };
        let shown = self.state.matches(&wire.labels);

        let (typed, keys) = (wire.clone(), wire.clone());
        let field = bare(&self.state.edit, BASE, k, &self.placeholder)
            .key(format!("{}-field", wire.key))
            .grow(1.0)
            .shrink()
            .autofocus()
            .on_input_change_handler(TxHandler::from_erased(move |s, _| (typed.state)(s).active = Some(0)))
            .on_input_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                if ev.key == Key::Enter {
                    keys.pick_active(s, tx);
                    return true;
                }
                keys.step(s, &ev.key, tx)
            }));
        let field = wire.bind_field(field, self.state, self.placeholder);
        let search = row()
            .w_full()
            .items_center()
            .gap(12.0)
            .px(16.0)
            .py(12.0)
            .fill(k.base)
            .corners([8.0, 8.0, 0.0, 0.0])
            .focus_within_ring(2.0, 0.0, k.brand)
            .child(glyph(&icons::MAGNIFYING_GLASS_BOLD, 16.0, k.text_subtle))
            .child(field);

        let mut list = col().w_full().padding(8.0);
        let starts: Vec<usize> = self.groups.iter().map(|g| g.1).chain([self.commands.len()]).collect();
        let ungrouped = (0, String::new(), starts[0]);
        let groups = self.groups.into_iter().enumerate().map(|(i, (label, start))| (start, label, starts[i + 1]));
        let mut first = true;
        for (start, label, end) in std::iter::once(ungrouped).chain(groups) {
            let rows: Vec<(usize, usize)> =
                shown.iter().copied().enumerate().filter(|(_, i)| (start..end).contains(i)).collect();
            if rows.is_empty() {
                continue;
            }
            let mut group = col().w_full().role("group").label(label.clone()).mt(if first { 0.0 } else { 12.0 });
            if !label.is_empty() {
                let words = say(label, weight(XS, 600.0), k.text_subtle).a11y_hidden();
                group = group.child(row().px(8.0).pt(4.0).mb(8.0).child(words));
            }
            let mut commands = col().w_full().gap(2.0);
            for (at, option) in rows {
                let command = &self.commands[option];
                let e = still(row())
                    .w_full()
                    .items_center()
                    .gap(12.0)
                    .px(8.0)
                    .py(6.0)
                    .radius(8.0)
                    .cursor(Cursor::Pointer)
                    .children(command.icon.clone().map(|i| glyph(i, 16.0, k.text_subtle)))
                    .child(say(command.label.clone(), BASE, k.text_default).a11y_hidden());
                let e = if self.state.active == Some(at) { e.fill(k.fill) } else { e };
                commands = commands.child(wire.bind_row(e, option, at, shown.len()));
            }
            list = list.child(group.child(commands));
            first = false;
        }
        if shown.is_empty() {
            list =
                list.child(row().w_full().justify_center().padding(32.0).child(say(self.empty, BASE, k.text_subtle)));
        }
        let results = col()
            .key(wire.list_key())
            .role("listbox")
            .label("Results")
            .w_full()
            .shrink()
            .corners([0.0, 0.0, 8.0, 8.0])
            .fill(k.base)
            .scroll(ScrollSpec::default())
            .child(list);

        let hint = |keys: &str, text: &str| {
            let cap = row().px(6.0).py(2.0).radius(4.0).fill(k.base).border(1.0, k.hairline).border_layout();
            let cap = cap.child(say(keys, rune::TextStyle { size: 10.0, ..XS.mono().lh(40.0 / 3.0) }, k.text_subtle));
            row().items_center().gap(8.0).child(cap).child(say(text, XS, k.text_subtle))
        };
        let footer = row()
            .w_full()
            .items_center()
            .justify_between()
            .px(16.0)
            .py(12.0)
            .a11y_hidden()
            .child(hint("↑↓", "Navigate"))
            .child(hint("↵", "Select"));

        let page = col()
            .w_full()
            .shrink()
            .radius(8.0)
            .clip_rounded(8.0)
            .fill(k.elevated)
            .child(search)
            .child(ringed(results, 1.0, k.hairline, &[]))
            .child(footer);
        let panel = ringed(col().w_full().max_w(672.0).max_h_frac(0.6).radius(8.0), 1.0, k.line, SHADOW_XS).child(page);
        let close = Rc::clone(&wire.state);
        headless::Dialog::new(wire.key)
            .label("Command palette")
            .open(true)
            .content(panel)
            .scrim(el().fill(fade(k.overlay, 0.8)))
            .layer_box(col().items_center().child(el().h_frac(0.1)))
            .on_close_handler(TxHandler::from_erased(move |s, _| close(s).close()))
            .build(layer);
    }
}
