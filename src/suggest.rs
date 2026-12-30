use std::rc::Rc;

use rune::{
    Align, Anim, BoolHandler, Color, Cursor, EditLens, El, GridTrack, HasPopup, IconSource, InputPressHandler, Key,
    KeyEvent, KeyHandler, LayoutHandler, PointerHandler, ScrollSpec, Side, StateAccess, TextEdit, TextStyle,
    Transition, Tx, TxHandler, col, el, row,
};
use rune_headless::{Dismiss, Lens, StrHandler, scrim_key};

use crate::base::Anchor;
use crate::base::{
    On, SHADOW_LG, Size, browser_outline, close_on_outside_press, glyph, on, press_fill_feel, press_icon_feel,
    press_surface, ringed, row_fill, row_fill_press, say, selection_color, still,
};
use crate::field::FieldError;
use crate::input::{bare, field_box, metrics};
use crate::popup::inside;
use crate::select::ListPlace;
use crate::select::SelectOption;
use crate::type_::{BASE, SM, XS, weight};
use crate::ui::lens;
use crate::{Field, Theme, icons};

/// What someone typed into an [`Autocomplete`], a [`Combobox`] or a [`crate::CommandPalette`], and whether its
/// list is open.
#[derive(Clone, Debug)]
pub struct SuggestState {
    /// The text in the field.
    pub edit: TextEdit,
    pub(crate) open: bool,
    pub(crate) active: Option<usize>,
    /// The item index the palette last reported to `on_highlight`.
    pub(crate) reported: Option<usize>,
    /// Whether the last close came from a key. The unmount handler reads it to ring the focus it returns.
    pub(crate) returned_by_keys: bool,
    /// The list shows every option until someone types.
    all: bool,
    width: f32,
    /// The width of the anchor element by key, read from the layout.
    anchor_width: f32,
    /// The box of the anchor, so a press on it does not close a non-modal list.
    anchor_rect: Option<[f32; 4]>,
    /// The box of the open list, so a press in it does not close a non-modal list.
    list_rect: Option<[f32; 4]>,
    search: TextEdit,
    visible: bool,
    reveal: Option<String>,
    /// The text someone typed before an inline completion filled the field.
    typed: String,
    /// Whether the highlight came from the pointer, so leaving the list can clear it.
    pointer_active: bool,
    /// The value that the text of a single-value combobox last followed.
    followed: Option<ValueText>,
    /// Whether the value trigger has focus, from any input. Kumo draws its focus ring for pointer focus too.
    trigger_focused: bool,
}

impl Default for SuggestState {
    fn default() -> SuggestState {
        SuggestState {
            edit: TextEdit::default(),
            open: false,
            active: None,
            reported: None,
            returned_by_keys: false,
            all: false,
            width: 0.0,
            anchor_width: 0.0,
            anchor_rect: None,
            list_rect: None,
            search: TextEdit::default(),
            visible: true,
            reveal: None,
            typed: String::new(),
            pointer_active: false,
            followed: None,
            trigger_focused: false,
        }
    }
}

impl SuggestState {
    /// A closed list, with `text` in the field until a combobox's `current` value replaces it.
    pub fn new(text: &str) -> SuggestState {
        SuggestState { edit: TextEdit::new(text), typed: text.to_owned(), ..SuggestState::default() }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Shows the label of `value` when the value has changed. A text that the app set at the start stays until then.
    fn follow(&mut self, value: &ValueText) {
        if self.followed.as_ref() == Some(value) {
            return;
        }
        let own_text = self.followed.is_none() && !self.edit.text.is_empty();
        if !own_text && self.edit.text != value.label {
            self.edit.replace_text(&value.label);
        }
        self.followed = Some(value.clone());
    }

    /// Opens a palette with an empty field.
    pub fn open(&mut self) {
        *self = SuggestState {
            open: true,
            active: Some(0),
            width: self.width,
            anchor_width: self.anchor_width,
            anchor_rect: self.anchor_rect,
            visible: self.visible,
            ..SuggestState::default()
        };
    }

    /// Opens a palette and keeps what was typed.
    pub fn show(&mut self) {
        self.open = true;
        self.active = Some(0);
        self.reported = None;
    }

    /// Shuts the list and clears the popup search. The field text stays.
    pub fn close(&mut self) {
        self.open = false;
        self.active = None;
        self.search.clear();
        self.reported = None;
        self.reveal = None;
        self.typed.clear();
        self.pointer_active = false;
    }

    /// Closes the list when open; when closed, opens it with an empty field.
    pub fn toggle(&mut self) {
        if self.open { self.close() } else { self.open() }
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

impl From<&str> for SelectOption {
    fn from(label: &str) -> SelectOption {
        SelectOption::new(label, label)
    }
}

impl From<String> for SelectOption {
    fn from(label: String) -> SelectOption {
        SelectOption::new(label.clone(), label)
    }
}

impl From<&String> for SelectOption {
    fn from(label: &String) -> SelectOption {
        SelectOption::new(label.clone(), label.clone())
    }
}

/// The byte offset in `label` just after the letters covering `typed` at its start, ignoring case.
/// Walks whole letters so a lowercase expansion of another length cannot leave a byte inside a letter.
fn prefix_end(label: &str, typed: &str) -> Option<usize> {
    if typed.is_empty() {
        return None;
    }
    let folded_typed = typed.to_lowercase();
    if !label.to_lowercase().starts_with(&folded_typed) {
        return None;
    }
    let mut need = folded_typed.len();
    let mut bytes = 0;
    for letter in label.chars() {
        if need == 0 {
            break;
        }
        bytes += letter.len_utf8();
        need = need.saturating_sub(letter.to_lowercase().map(char::len_utf8).sum::<usize>());
    }
    (need == 0).then_some(bytes)
}

/// What moved the highlight, which decides how inline completion writes the field.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HighlightFrom {
    Typing,
    Keys,
    Pointer,
}

type Choose = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;
/// Gets the id of the chosen option, or `None` when someone clears it.
type Change = Rc<dyn Fn(StateAccess<'_>, Option<&str>)>;
type ManyChange = Rc<dyn Fn(StateAccess<'_>, &[String])>;
type TextChange = Rc<dyn Fn(StateAccess<'_>, &str)>;
type MatchFn = Rc<dyn Fn(&str, &str) -> bool>;
type HighlightCb = Rc<dyn Fn(StateAccess<'_>, Option<&str>)>;
type ChipContent = Rc<dyn Fn(&str, &str) -> El>;

/// When typing highlights the first matching option by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoHighlight {
    /// Only arrow keys move the highlight.
    #[default]
    Off,
    /// Highlights the first match after someone types.
    Typing,
    /// Always highlights the first option while the list is shown.
    Always,
}

impl From<bool> for AutoHighlight {
    fn from(on: bool) -> AutoHighlight {
        if on { AutoHighlight::Typing } else { AutoHighlight::Off }
    }
}

/// How an [`Autocomplete`] completes what someone types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SuggestMode {
    /// Shows only matching options; typing never fills the field.
    #[default]
    List,
    /// Filters the options and completes the highlighted label inside the field.
    Both,
    /// Shows every option and completes the highlighted label inside the field.
    Inline,
    /// Shows every option and never completes inside the field.
    None,
}

impl SuggestMode {
    fn completes(self) -> bool {
        matches!(self, SuggestMode::Both | SuggestMode::Inline)
    }

    fn static_items(self) -> bool {
        matches!(self, SuggestMode::Inline | SuggestMode::None)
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
    /// The app's own row content. The label stays the text for filtering and screen readers.
    content: Option<El>,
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
    read_only: bool,
    width: Option<f32>,
    field_label: Option<String>,
    description: Option<String>,
    error: Option<FieldError>,
    place: ListPlace,
    modal: bool,
    open_change_complete: Option<On<bool>>,
    initial_focus: Option<String>,
    final_focus: Option<String>,
    clear_label: String,
    show_options_label: String,
    remove_label: String,
    /// No surface around the field: the toolbar draws it.
    bare: bool,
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
    disabled: bool,
    read_only: bool,
    modal: bool,
    open_change_complete: Option<On<bool>>,
    initial_focus: Option<String>,
    final_focus: Option<String>,
    place: ListPlace,
    filter: Option<MatchFn>,
    prefiltered: bool,
    limit: Option<usize>,
    loop_focus: bool,
    auto_highlight: AutoHighlight,
    keep_highlight: bool,
    highlight_on_hover: bool,
    on_highlight: Option<HighlightCb>,
    mode: SuggestMode,
    empty: String,
    empty_content: Option<El>,
    popup_search: bool,
    restore: Option<Rc<str>>,
}

impl PopupWire {
    fn list_key(&self) -> String {
        format!("{}-list", self.key)
    }

    /// The key of the whole list surface, with its search field, which the placement measures.
    fn content_key(&self) -> String {
        format!("{}-surface", self.key)
    }

    fn row_key(&self, option: usize) -> String {
        format!("{}-option-{option}", self.key)
    }

    fn search_key(&self) -> String {
        format!("{}-search", self.key)
    }

    fn watch_visibility(&self, e: El) -> El {
        let state = Rc::clone(&self.state);
        e.on_visible_handler(BoolHandler::from_erased(move |s, on, tx| {
            let st = (state)(s);
            let changed = st.visible != on;
            st.visible = on;
            if !st.open || !changed {
                tx.live_only();
            }
        }))
    }

    /// The typed text to match against, trimmed. An option list opened without a query shows every option.
    fn query_text<'a>(&self, state: &'a SuggestState) -> &'a str {
        if state.all {
            return "";
        }
        if self.mode.completes() && !self.popup_search {
            return state.typed.trim();
        }
        if self.popup_search { state.search.text.trim() } else { state.edit.text.trim() }
    }

    /// The options shown, as indexes into `self.items`, after filtering.
    fn shown(&self, state: &SuggestState) -> Vec<usize> {
        if self.prefiltered {
            return (0..self.items.len()).collect();
        }
        let query = self.query_text(state);
        let all = 0..self.items.len();
        let mut shown: Vec<usize> = if self.mode.static_items() || query.is_empty() {
            all.collect()
        } else {
            match &self.filter {
                Some(matches) => all.filter(|&i| matches(&self.items[i].label, query)).collect(),
                None => {
                    let needle = folded(query);
                    all.filter(|&i| folded(&self.items[i].label).contains(&needle)).collect()
                }
            }
        };
        if let Some(limit) = self.limit {
            shown.truncate(limit);
        }
        shown
    }

    /// Points the highlight at `next` in the shown list and reports a change of option to `on_item_highlighted`.
    /// Returns whether `active` or `reported` changed.
    fn set_active_at(&self, mut s: StateAccess<'_>, next: Option<usize>, from: HighlightFrom) -> bool {
        let (state_changed, report_changed, abs) = {
            let state = (self.state)(s.reborrow());
            let abs = next.and_then(|at| self.shown(state).get(at).copied());
            let active_changed = state.active != next;
            state.active = next;
            state.pointer_active = next.is_some() && from == HighlightFrom::Pointer;
            let report_changed = state.reported != abs;
            if report_changed {
                state.reported = abs;
            }
            (active_changed || report_changed, report_changed, abs)
        };
        if report_changed && let Some(cb) = &self.on_highlight {
            let id = abs.map(|i| self.items[i].id.clone());
            cb(s.reborrow(), id.as_deref());
        }
        if self.mode.completes() {
            match from {
                HighlightFrom::Typing => self.apply_inline(s, next, true),
                HighlightFrom::Keys => self.apply_inline(s, next, false),
                HighlightFrom::Pointer => {}
            }
        }
        state_changed
    }

    /// Opens at `next` and asks for its row to be scrolled into view.
    fn open_at(&self, mut s: StateAccess<'_>, next: Option<usize>) {
        let reveal = next.and_then(|at| {
            let state = (self.state)(s.reborrow());
            self.shown(state).get(at).map(|&idx| self.row_key(idx))
        });
        self.set_active_at(s.reborrow(), next, HighlightFrom::Keys);
        if let Some(row) = reveal {
            let state = (self.state)(s.reborrow());
            state.reveal = Some(row);
        }
    }

    /// A trigger button press: closes when open, otherwise opens at the chosen option and returns `true`.
    fn toggle_trigger(&self, mut s: StateAccess<'_>) -> bool {
        if (self.state)(s.reborrow()).open {
            self.close(s);
            return false;
        }
        let pos = {
            let state = (self.state)(s.reborrow());
            state.all = true;
            state.open = true;
            self.selected_pos(state)
        };
        self.open_at(s.reborrow(), pos);
        true
    }

    /// Writes an inline completion into the field.
    ///
    /// With `typing` (a highlight set automatically after a keystroke), only a prefix label completes and its
    /// suffix is selected; any other label leaves the typed text. Without it (arrow keys and opening), any
    /// highlighted label fills the field and the caret goes to its end, as live Kumo does.
    fn apply_inline(&self, mut s: StateAccess<'_>, at: Option<usize>, typing: bool) {
        let (text, start, end) = {
            let state = (self.state)(s.reborrow());
            let typed = state.typed.clone();
            let label = at.and_then(|p| self.shown(state).get(p).copied()).map(|i| self.items[i].label.clone());
            let selected = match label {
                Some(label) if typing => prefix_end(&label, &typed).map(|start| (label.clone(), start, label.len())),
                Some(label) => Some((label.clone(), label.len(), label.len())),
                None => None,
            };
            selected.unwrap_or_else(|| {
                let end = typed.len();
                (typed, end, end)
            })
        };
        let state = (self.state)(s.reborrow());
        if state.edit.text != text {
            state.edit.replace_text(&text);
        }
        state.edit.set_selection(start, end);
    }

    /// After an edit: reset or move the highlight according to `auto_highlight`, then complete inline if needed.
    fn after_input(&self, mut s: StateAccess<'_>) {
        // Autocomplete closes its list when the field becomes empty, and live Kumo then clears the highlight
        // even with autoHighlight true or "always". Combobox keeps its list open (including the search field
        // inside its popup) and keeps the first row highlighted after the query is cleared.
        let list_open_with_items = {
            let state = (self.state)(s.reborrow());
            state.open && !self.shown(state).is_empty()
        };
        let next = match self.auto_highlight {
            AutoHighlight::Off => None,
            AutoHighlight::Typing | AutoHighlight::Always => list_open_with_items.then_some(0),
        };
        self.set_active_at(s, next, HighlightFrom::Typing);
    }

    fn selected_pos(&self, state: &SuggestState) -> Option<usize> {
        let shown = self.shown(state);
        shown.iter().position(|&idx| self.selected.get(idx).copied().unwrap_or(false) && !self.items[idx].disabled)
    }

    /// Closes from a handler that has `tx`, and records whether a key caused the close.
    fn close_from(&self, mut s: StateAccess<'_>, tx: &Tx) {
        (self.state)(s.reborrow()).returned_by_keys = tx.by_keys();
        self.close(s);
    }

    fn close(&self, mut s: StateAccess<'_>) {
        let (reported, typed) = {
            let state = (self.state)(s.reborrow());
            let typed = (self.kind == Kind::Autocomplete && self.mode.completes()).then(|| state.typed.clone());
            (state.reported.is_some(), typed)
        };
        {
            let state = (self.state)(s.reborrow());
            state.close();
            if let Some(typed) = typed {
                if state.edit.text != typed {
                    state.edit.replace_text(&typed);
                }
                let end = typed.len();
                state.edit.set_selection(end, end);
            } else if self.kind == Kind::Combobox {
                let label = self.restore.as_deref().unwrap_or("");
                if label != state.edit.text {
                    state.edit.replace_text(label);
                }
            }
        }
        if reported && let Some(cb) = &self.on_highlight {
            cb(s.reborrow(), None);
        }
    }

    /// The row a combobox highlights when its list opens from the keyboard.
    fn open_highlight(&self, state: &SuggestState, key: &Key) -> Option<usize> {
        let count = self.shown(state).len();
        if count == 0 {
            return None;
        }
        if self.auto_highlight == AutoHighlight::Always {
            return Some(0);
        }
        if let Some(pos) = self.selected_pos(state) {
            return Some(pos);
        }
        match key {
            Key::Up => Some(count - 1),
            _ => Some(0),
        }
    }

    fn step(&self, mut s: StateAccess<'_>, key: &Key, tx: &mut Tx) -> bool {
        let (shown, at) = {
            let state = (self.state)(s.reborrow());
            let shown = self.shown(state);
            (shown, state.active)
        };
        if shown.is_empty() {
            return false;
        }
        let at = at.filter(|&a| a < shown.len());
        let last = shown.len() - 1;
        let next = match (key, at) {
            (Key::Down, Some(a)) if a < last => Some(a + 1),
            (Key::Down, Some(_)) if self.loop_focus => None,
            (Key::Down, Some(a)) => Some(a),
            (Key::Down, None) => Some(0),
            (Key::Up, Some(a)) if a > 0 => Some(a - 1),
            (Key::Up, Some(_)) if self.loop_focus => None,
            (Key::Up, Some(_)) => Some(0),
            (Key::Up, None) => Some(last),
            _ => return false,
        };
        self.set_active_at(s.reborrow(), next, HighlightFrom::Keys);
        if let Some(next) = next {
            tx.scroll_into_view_in(self.list_key(), self.row_key(shown[next]));
        }
        true
    }

    fn pick_active(&self, mut s: StateAccess<'_>, tx: &mut Tx) {
        let state = (self.state)(s.reborrow());
        let shown = self.shown(state);
        let picked = state.active.and_then(|at| shown.get(at).copied());
        if let Some(idx) = picked.filter(|&i| !self.items[i].disabled) {
            (self.state)(s.reborrow()).returned_by_keys = tx.by_keys();
            (self.choose)(s, idx, tx);
        }
    }

    fn bind_row(&self, e: El, idx: usize, pos: usize, count: usize) -> El {
        let item = &self.items[idx];
        let press = self.clone();
        let mut e = e
            .key(self.row_key(idx))
            .role("option")
            .label(item.label.clone())
            .position_in_set(pos + 1, count)
            .preserve_focus_on_press(true);
        if self.highlight_on_hover {
            let (hover, moved) = (self.clone(), self.clone());
            e = e
                .on_hover_handler(TxHandler::from_erased(move |mut s, tx| {
                    if !hover.set_active_at(s.reborrow(), Some(pos), HighlightFrom::Pointer) {
                        tx.live_only();
                    }
                }))
                .on_pointer_move_local_handler(PointerHandler::from_erased(move |mut s, _, tx| {
                    if !moved.set_active_at(s.reborrow(), Some(pos), HighlightFrom::Pointer) {
                        tx.live_only();
                    }
                }));
        }
        if item.disabled { e } else { e.on_press(TxHandler::from_erased(move |s, tx| (press.choose)(s, idx, tx))) }
    }

    fn bind_input(&self, e: El, state: &SuggestState) -> El {
        let edit = Rc::clone(&self.state);
        let lens = EditLens::from_erased(move |s| &mut edit(s).edit);
        let mut e = e
            .role("combobox")
            .label(self.name.clone())
            .has_popup(HasPopup::Listbox)
            .expanded(state.open)
            .on_edit_handler(lens.clone())
            .chain_on_focus_within_change_handler(crate::base::tab_select(lens, !state.open));
        if self.disabled {
            e = e.aria_disabled(true);
        }
        let shown = self.shown(state);
        let active = state.active.and_then(|at| shown.get(at).copied());
        let e = if state.open { e.controls(self.list_key()) } else { e };
        match active {
            Some(idx) if state.open => e.active_descendant(self.row_key(idx)),
            _ => e,
        }
    }

    fn bind_trigger(&self, e: El, state: &SuggestState) -> El {
        let mut e = e.role("combobox").label(self.name.clone()).has_popup(HasPopup::Listbox).expanded(state.open);
        if self.disabled {
            e = e.aria_disabled(true);
        }
        let shown = self.shown(state);
        let active = state.active.and_then(|at| shown.get(at).copied());
        let e = if state.open { e.controls(self.list_key()) } else { e };
        match active {
            Some(idx) if state.open => e.active_descendant(self.row_key(idx)),
            _ => e,
        }
    }

    fn row_el(&self, item: &MenuItem, selected: bool, highlighted: bool, k: &Theme) -> El {
        // Kumo mutes only Combobox's disabled rows. Autocomplete keeps their normal colour and hover tint.
        let disabled = item.disabled;
        let muted = disabled && self.kind == Kind::Combobox;
        let ink = if muted { k.text_subtle } else { k.text_default };
        let style = if self.kind == Kind::Autocomplete && selected { weight(BASE, 500.0) } else { BASE };
        let content = if let Some(custom) = &item.content {
            custom.clone().a11y_hidden()
        } else if let Some(note) = &item.note {
            let body = if item.hint {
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
            };
            body.h(style.line_px())
        } else {
            say(item.label.clone(), style, ink).a11y_hidden().h(style.line_px())
        };
        let base = el()
            .grid_columns(&[GridTrack::fr(1.0), GridTrack::fixed(16.0)])
            .gap(8.0)
            .mx(6.0)
            .px(8.0)
            .py(6.0)
            .radius(4.0)
            .unselectable()
            .cursor(if muted { Cursor::NotAllowed } else { Cursor::Pointer });
        let mut e = if disabled {
            row_fill(base, highlighted && !muted, k.tint, Anim::INSTANT)
        } else {
            row_fill_press(base, highlighted && !muted, k.tint, k.interact, Anim::INSTANT)
        };
        e = e.child(content);
        if selected {
            e = e.child(row().h(21.0).items_center().child(glyph(&icons::CHECK, 14.0, ink)));
        }
        if muted { e.layer_opacity(0.6) } else { e }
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
        let lens = EditLens::from_erased(move |s| &mut edit(s).search);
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
            .selection_color(selection_color(k))
            .on_edit_handler(lens.clone())
            .chain_on_focus_within_change_handler(crate::base::tab_select(lens, true))
            .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                {
                    let state = (typed.state)(s.reborrow());
                    state.all = false;
                    state.open = true;
                }
                typed.after_input(s.reborrow());
            }))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                match &ev.key {
                    Key::Escape => {
                        keys.close_from(s, tx);
                        tx.focus(trigger.clone(), true);
                    }
                    Key::Enter => {
                        if (keys.state)(s.reborrow()).active.is_some() {
                            keys.pick_active(s, tx);
                        } else {
                            keys.close_from(s, tx);
                            tx.focus(trigger.clone(), true);
                        }
                    }
                    Key::Tab => {
                        keys.close_from(s, tx);
                        tx.focus(trigger.clone(), true);
                    }
                    key => return keys.step(s, key, tx),
                }
                true
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)));
        let field = if self.initial_focus.is_none() { field.autofocus() } else { field };
        still(ringed(row().w_full().h(36.0).corners([8.0, 8.0, 0.0, 0.0]).fill(k.control), 1.0, k.line, &[]))
            .focus_within_flat()
            .focus_within_ring(1.5, 0.0, k.focus_soft())
            .mx(0.0)
            .mt(-6.0)
            .mb(8.0)
            .child(field.shrink())
    }

    /// Whether a point is on the anchor or on the open list.
    fn covers(&self, mut s: StateAccess<'_>, at: [f32; 2]) -> bool {
        let mem = (self.state)(s.reborrow());
        [mem.anchor_rect, mem.list_rect].into_iter().flatten().any(|r| inside(at, r))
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
        if !state.open {
            return;
        }
        let shown = self.shown(state);
        if self.kind == Kind::Autocomplete && shown.is_empty() {
            return;
        }
        let fill = match self.kind {
            Kind::Combobox => k.base,
            Kind::Autocomplete => k.control,
        };
        let leave = self.clone();
        let mut popup =
            col().py(6.0).radius(8.0).fill(fill).min_w(width).preserve_focus_on_press(true).on_hover_change_handler(
                BoolHandler::from_erased(move |mut s, inside, tx| {
                    if !inside {
                        let clear = {
                            let state = (leave.state)(s.reborrow());
                            !leave.keep_highlight && state.pointer_active
                        };
                        if clear {
                            if !leave.set_active_at(s.reborrow(), None, HighlightFrom::Pointer) {
                                tx.live_only();
                            }
                            return;
                        }
                    }
                    tx.live_only();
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
            let body = match &self.empty_content {
                Some(content) => content.clone(),
                None => say(self.empty.clone(), style, k.text_subtle),
            };
            popup = popup.child(row().mx(6.0).px(16.0).py(8.0).role("status").child(body));
        }
        let rows = self.render_rows(&shown, state.active, k);
        let reveal_state = Rc::clone(&self.state);
        let list_key = self.list_key();
        let list = col()
            .key(list_key.clone())
            .role("listbox")
            .read_only(self.read_only)
            .label(self.name.clone())
            .w_full()
            .min_h(0.0)
            .shrink()
            .scroll(ScrollSpec::default())
            .scroll_margin(8.0)
            .preserve_focus_on_press(true)
            .on_layout_handler(LayoutHandler::from_erased(move |mut s, _, tx| {
                if let Some(row) = (reveal_state)(s.reborrow()).reveal.take() {
                    tx.scroll_into_view_in(list_key.clone(), row);
                }
            }))
            .child(rows);
        let popup = ringed(popup.child(list), 1.0, k.line, SHADOW_LG)
            .instant_changes()
            .instant_entrances()
            .transition(Transition::none());
        // The popup exists only while the list is open, so its mount and unmount are the open and close changes.
        let (mount_done, unmount_done) = (self.open_change_complete.clone(), self.open_change_complete.clone());
        let (first, last) = (self.initial_focus.clone(), self.final_focus.clone());
        let reset = self.state.clone();
        let popup = popup
            .on_mount_handler(TxHandler::from_erased(move |s, tx| {
                if let Some(key) = &first {
                    tx.focus(key.clone(), false);
                }
                if let Some(done) = &mount_done {
                    done(true).call(s, tx);
                }
            }))
            .on_unmount_handler(TxHandler::from_erased(move |mut s, tx| {
                let by_keys = std::mem::take(&mut (reset)(s.reborrow()).returned_by_keys);
                if let Some(key) = &last {
                    tx.return_focus(key.clone(), by_keys);
                }
                if let Some(done) = &unmount_done {
                    done(false).call(s, tx);
                }
            }));
        let list_rect = self.clone();
        let popup = popup.on_layout_handler(LayoutHandler::from_erased(move |mut s, rect, tx| {
            let mem = (list_rect.state)(s.reborrow());
            if mem.list_rect != Some(rect) {
                mem.list_rect = Some(rect);
            } else {
                tx.live_only();
            }
        }));
        // The list leaves the window together with its field.
        let popup = if self.modal {
            let wire = self.clone();
            let on_dismiss = TxHandler::from_erased(move |s, _| wire.close(s));
            Dismiss::modal_handler(scrim_key(anchor), on_dismiss).mount_anchored(popup, anchor, layer)
        } else {
            // A non-modal list closes on an outside press but does not stop it, so the page under it gets the press.
            let (covers, close) = (self.clone(), self.clone());
            let popup = close_on_outside_press(popup, move |s, at| !covers.covers(s, at), move |s, _| close.close(s));
            let wire = self.clone();
            let on_dismiss = TxHandler::from_erased(move |s, _| wire.close(s));
            Dismiss::escape_only_handler(on_dismiss).mount_anchored(popup, anchor, layer)
        };
        let place = ListPlace { margin: 4.5, ..self.place.clone() };
        let content = self.content_key();
        layer.push(place.apply(popup.key(content.clone()), anchor, &content, |p| p.fit(state.visible)));
    }
}

/// Leaves Escape to a dialog around the field. Without one Rune takes the focus from the field, so this asks for
/// it back.
fn pass_escape(tx: &mut Tx, field: &str) -> bool {
    tx.focus(field.to_owned(), true);
    false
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

/// Stops a choice from changing the value while the field is read-only. The list still opens and stays open.
fn guard_read_only(choose: Choose, read_only: bool) -> Choose {
    if read_only { Rc::new(|_, _, _| {}) } else { choose }
}

fn wrap_field(label: Option<&str>, description: Option<&str>, error: Option<FieldError>, control: El, k: &Theme) -> El {
    match label {
        Some(name) => {
            let mut field = Field::new(name, control);
            if let Some(text) = description {
                field = field.description(text);
            }
            if let Some(error) = error {
                field = field.error(error);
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
///
/// Your app keeps a `SuggestState` and the chosen text between frames.
///
/// ```
/// # use kumo_rune::{Autocomplete, SuggestState, Theme};
/// # use rune::El;
/// struct App { open: SuggestState, chosen: String }
/// let app = App { open: SuggestState::new(""), chosen: String::new() };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Autocomplete::new("fruit", "Fruit", &app.open, |s: &mut App| &mut s.open)
///     .placeholder("Search fruit")
///     .options(["Apple", "Apricot", "Banana"])
///     .on_change(|s: &mut App, value| s.chosen = value.to_string())
///     .build(k, &mut layer);
/// ```
pub struct Autocomplete<'a> {
    key: String,
    access: Lens<SuggestState>,
    items: Vec<MenuItem>,
    group: Option<String>,
    separator: bool,
    choose: Option<StrHandler>,
    change: Option<TextChange>,
    filter: Option<MatchFn>,
    prefiltered: bool,
    limit: Option<usize>,
    loop_focus: bool,
    open_on_input_click: bool,
    auto_highlight: AutoHighlight,
    keep_highlight: bool,
    highlight_on_hover: bool,
    on_highlight: Option<HighlightCb>,
    mode: SuggestMode,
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
            read_only: false,
            modal: false,
            place: ListPlace::default(),
            open_change_complete: None,
            initial_focus: None,
            final_focus: None,
            clear_label: "Clear selection".into(),
            show_options_label: "Show options".into(),
            remove_label: "Remove".into(),
            width: None,
            field_label: None,
            description: None,
            error: None,
            bare: false,
        };
        Autocomplete {
            key: key.into(),
            access: lens(access),
            items: Vec::new(),
            group: None,
            separator: false,
            choose: None,
            change: None,
            filter: None,
            prefiltered: false,
            limit: None,
            loop_focus: true,
            open_on_input_click: false,
            auto_highlight: AutoHighlight::Off,
            keep_highlight: false,
            highlight_on_hover: true,
            on_highlight: None,
            mode: SuggestMode::List,
            body,
        }
    }

    /// The hint shown while the field is empty.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.body.placeholder = text.into();
        self
    }

    /// Adds choices. A plain string or [`SelectOption`] with its own row content, disabled flag, group or divider.
    pub fn options<T: Into<SelectOption>>(mut self, options: impl IntoIterator<Item = T>) -> Self {
        for option in options {
            self.push_option(option.into());
        }
        self
    }

    fn push_option(&mut self, option: SelectOption) {
        let sep = option.separator_before || self.separator;
        self.separator = false;
        let group = option.group.or_else(|| self.group.clone());
        self.items.push(MenuItem {
            id: option.id,
            label: option.label,
            content: option.content,
            display: None,
            note: None,
            hint: false,
            disabled: option.disabled,
            group,
            separator_before: sep,
        });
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

    /// Lets people open the list and look through it, but not change the value. Choosing an option does
    /// nothing and the list stays open.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.body.read_only = read_only;
        self
    }

    /// Preferred side of the field for the list.
    pub fn side(mut self, side: Side) -> Self {
        self.body.place.side = side;
        self
    }

    /// Preferred alignment of the list along the field's edge.
    pub fn align(mut self, align: Align) -> Self {
        self.body.place.align = align;
        self
    }

    /// Gap between the field and the list, in points.
    pub fn side_offset(mut self, points: f32) -> Self {
        self.body.place.gap = points;
        self
    }

    /// Moves the list along the field's edge, in points. Positive values move it toward the end.
    pub fn align_offset(mut self, points: f32) -> Self {
        self.body.place.align_offset = points;
        self
    }

    /// Places the list against another element, given by its key, or against a rectangle in window points
    /// `[x, y, width, height]`. The field still opens and closes the list.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.body.place.anchor = Some(anchor.into());
        self
    }

    /// Keeps the rest of the page inert and blocks the pointer while the list is open. The default is `false`,
    /// as in Kumo.
    pub fn modal(mut self, modal: bool) -> Self {
        self.body.modal = modal;
        self
    }

    /// Runs with `true` after the list has opened and with `false` after it has closed. The list has no
    /// motion, so this runs once the change has been drawn.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.body.open_change_complete = Some(on(f));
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

    /// Shows an error under the field and turns its ring red. Pass text, an [`El`] for rich content, or an
    /// `Option` of either. An empty message shows nothing. Like Kumo, the message appears only with a label.
    pub fn error(mut self, error: impl Into<FieldError>) -> Self {
        self.body.error = error.into().present();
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

    /// Matches an option's label against the trimmed text typed. The default ignores case, accents and punctuation.
    pub fn filter(mut self, f: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(f));
        self
    }

    /// Shows every option as given and leaves filtering to the app, as Kumo's `filteredItems` does.
    pub fn prefiltered(mut self, ready: bool) -> Self {
        self.prefiltered = ready;
        self
    }

    /// Shows at most this many matching options.
    pub fn limit(mut self, count: usize) -> Self {
        self.limit = Some(count);
        self
    }

    /// Lets Down and Up wrap at the ends of the list. On by default.
    pub fn loop_focus(mut self, wrap: bool) -> Self {
        self.loop_focus = wrap;
        self
    }

    /// A click in the field opens the list when it is closed. Off by default.
    pub fn open_on_input_click(mut self, open: bool) -> Self {
        self.open_on_input_click = open;
        self
    }

    /// Highlights the first match by itself: after typing, or with [`AutoHighlight::Always`] whenever the list shows.
    pub fn auto_highlight(mut self, mode: impl Into<AutoHighlight>) -> Self {
        self.auto_highlight = mode.into();
        self
    }

    /// Keeps the highlighted option when the pointer leaves the list. Off by default.
    pub fn keep_highlight(mut self, keep: bool) -> Self {
        self.keep_highlight = keep;
        self
    }

    /// Lets the pointer moving over an option highlight it. On by default.
    pub fn highlight_item_on_hover(mut self, highlight: bool) -> Self {
        self.highlight_on_hover = highlight;
        self
    }

    /// Runs when the highlighted option changes, with its id or `None` when nothing is highlighted.
    pub fn on_item_highlighted<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.on_highlight = Some(Rc::new(move |s, id| f(s.downcast::<S>(), id)));
        self
    }

    /// How typing filters and completes: list only by default, or completion inside the field with the rest selected.
    pub fn mode(mut self, mode: SuggestMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn build(mut self, k: &Theme, layer: &mut Vec<El>) -> El {
        let state = self.body.state;
        let error = self.body.error.take();
        let invalid = self.body.invalid || error.is_some();
        let disabled = self.body.disabled;
        let items: Rc<[MenuItem]> = self.items.into();
        let selected: Rc<[bool]> = items.iter().map(|item| item.label == state.edit.text).collect();
        let (access, words, chosen, changed) = (Rc::clone(&self.access), Rc::clone(&items), self.choose, self.change);
        let change_c = changed.clone();
        let highlight_cb = self.on_highlight.clone();
        let choose: Choose = Rc::new(move |mut s, idx, tx| {
            let label = words[idx].label.clone();
            {
                let field = access(s.reborrow());
                field.edit.replace_text(&label);
                field.typed = label.clone();
                field.close();
            }
            if let Some(cb) = &highlight_cb {
                cb(s.reborrow(), None);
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
            choose: guard_read_only(choose, self.body.read_only),
            kind: Kind::Autocomplete,
            name: self.body.name.clone(),
            disabled,
            read_only: self.body.read_only,
            modal: self.body.modal,
            open_change_complete: self.body.open_change_complete.clone(),
            initial_focus: self.body.initial_focus.clone(),
            final_focus: self.body.final_focus.clone(),
            place: self.body.place.clone(),
            filter: self.filter.clone(),
            prefiltered: self.prefiltered,
            limit: self.limit,
            loop_focus: self.loop_focus,
            auto_highlight: self.auto_highlight,
            keep_highlight: self.keep_highlight,
            highlight_on_hover: self.highlight_on_hover,
            on_highlight: self.on_highlight.clone(),
            mode: self.mode,
            empty: String::new(),
            empty_content: None,
            popup_search: false,
            restore: None,
        };
        let (h, pad, _, radius, font) = metrics(self.body.size);
        let anchor = format!("{}-anchor", self.key);
        let field_key = format!("{}-field", self.key);
        let escape_focus = field_key.clone();
        let (typed, keys, blur, measure, change) =
            (wire.clone(), wire.clone(), wire.clone(), Rc::clone(&self.access), changed);
        let changed_on_key = change.clone();
        let input = bare(&state.edit, font, k, &self.body.placeholder)
            .key(field_key)
            .color(if disabled { k.text_inactive } else { k.text_default })
            .invalid(invalid)
            .disabled(disabled)
            .read_only(self.body.read_only)
            .w_full()
            .h(h)
            .selection_color(selection_color(k))
            .pt((h - font.line_px()) / 2.0)
            .pl(pad)
            .pr(pad)
            .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                {
                    let state = (typed.state)(s.reborrow());
                    state.all = false;
                    state.typed = state.edit.text.clone();
                    state.open = !state.edit.text.is_empty();
                }
                typed.after_input(s.reborrow());
                if let Some(f) = &change {
                    let now = (typed.state)(s.reborrow()).typed.clone();
                    f(s, &now);
                }
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                match &ev.key {
                    Key::Escape if (keys.state)(s.reborrow()).open => keys.close_from(s, tx),
                    // Kumo clears the text and lets Escape close the dialog around the field too.
                    Key::Escape => {
                        let cleared = {
                            let state = (keys.state)(s.reborrow());
                            if !state.edit.text.is_empty() {
                                state.edit.clear();
                                state.typed.clear();
                                true
                            } else {
                                false
                            }
                        };
                        if cleared && let Some(f) = &changed_on_key {
                            f(s, "");
                        }
                        return pass_escape(tx, &escape_focus);
                    }
                    Key::Down | Key::Up if !(keys.state)(s.reborrow()).open => {
                        let pos = {
                            let state = (keys.state)(s.reborrow());
                            state.all = false;
                            state.typed = state.edit.text.clone();
                            state.open = true;
                            keys.open_highlight(state, &ev.key)
                        };
                        keys.open_at(s, pos);
                    }
                    Key::Enter if (keys.state)(s.reborrow()).open => {
                        if (keys.state)(s.reborrow()).active.is_some() {
                            keys.pick_active(s, tx);
                        } else {
                            keys.close_from(s, tx);
                        }
                    }
                    Key::Tab if (keys.state)(s.reborrow()).open => {
                        keys.close_from(s, tx);
                        // Tab closes the list and still moves focus, as in Kumo.
                        return false;
                    }
                    Key::Down | Key::Up => return keys.step(s, &ev.key, tx),
                    _ => return false,
                }
                true
            }));
        let mut input = wire.bind_input(input, state);
        if self.open_on_input_click {
            let open = wire.clone();
            input = input.on_input_press_handler(InputPressHandler::from_erased(move |mut s, _, _| {
                if !(open.state)(s.reborrow()).open {
                    let pos = {
                        let state = (open.state)(s.reborrow());
                        state.all = false;
                        state.typed = state.edit.text.clone();
                        state.open = true;
                        (open.auto_highlight == AutoHighlight::Always)
                            .then_some(0)
                            .filter(|_| !open.shown(state).is_empty())
                    };
                    open.open_at(s.reborrow(), pos);
                }
                false
            }));
        }
        let is_open = state.open;
        let mut box_el = wire.watch_visibility(
            field_box(row(), k, radius, invalid)
                .key(anchor.clone())
                .on_layout_handler(measure_field(Rc::clone(&measure), self.body.place.anchor.clone(), is_open))
                .child(input.shrink()),
        );
        box_el = match self.body.width {
            Some(w) => box_el.w(w),
            None => box_el.w_full(),
        };
        let width = list_width(self.body.place.anchor.as_ref(), self.body.width, state);
        wire.build_popup(state, k, layer, &anchor, width, None, None, &anchor);
        let control = box_el;
        wrap_field(self.body.field_label.as_deref(), self.body.description.as_deref(), error, control, k)
    }
}

/// One choice from a long list that you search by typing.
///
/// Your app keeps a `SuggestState` and the chosen option id between frames.
///
/// ```
/// # use kumo_rune::{Combobox, SuggestState, Theme};
/// # use rune::El;
/// struct App { open: SuggestState, chosen: Option<String> }
/// let app = App { open: SuggestState::new(""), chosen: None };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Combobox::new("fruit", "Fruit", &app.open, |s: &mut App| &mut s.open)
///     .placeholder("Search fruit")
///     .option("apple", "Apple")
///     .option("apricot", "Apricot")
///     .selected(["apple"])
///     .on_change(|s: &mut App, id| s.chosen = id.map(str::to_string))
///     .build(k, &mut layer);
/// ```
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
    empty_content: Option<El>,
    value_content: Option<El>,
    placeholder_content: Option<El>,
    trigger_content: Option<El>,
    chip_content: Option<ChipContent>,
    max_height: Option<f32>,
    choose: Option<Change>,
    choose_many: Option<ManyChange>,
    filter: Option<MatchFn>,
    prefiltered: bool,
    limit: Option<usize>,
    loop_focus: bool,
    open_on_input_click: bool,
    auto_highlight: AutoHighlight,
    highlight_on_hover: bool,
    on_highlight: Option<HighlightCb>,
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
            read_only: false,
            modal: false,
            place: ListPlace::default(),
            open_change_complete: None,
            initial_focus: None,
            final_focus: None,
            clear_label: "Clear selection".into(),
            show_options_label: "Show options".into(),
            remove_label: "Remove".into(),
            width: None,
            field_label: None,
            description: None,
            error: None,
            bare: false,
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
            empty_content: None,
            value_content: None,
            placeholder_content: None,
            trigger_content: None,
            chip_content: None,
            max_height: None,
            choose: None,
            choose_many: None,
            filter: None,
            prefiltered: false,
            limit: None,
            loop_focus: true,
            open_on_input_click: true,
            auto_highlight: AutoHighlight::Off,
            highlight_on_hover: true,
            on_highlight: None,
            body,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.body.placeholder = text.into();
        self
    }

    /// Your own content shown as the chosen value in [`trigger_value`](Self::trigger_value) or
    /// [`trigger_custom`](Self::trigger_custom). It takes the place of the label and is shown even when
    /// nothing is chosen, as Kumo's `Combobox.Value` children are.
    pub fn value_content(mut self, content: El) -> Self {
        self.value_content = Some(content);
        self
    }

    /// Your own content shown in place of the placeholder text in [`trigger_value`](Self::trigger_value) or
    /// [`trigger_custom`](Self::trigger_custom) while no option is chosen.
    pub fn placeholder_content(mut self, content: El) -> Self {
        self.placeholder_content = Some(content);
        self
    }

    /// Replaces the whole content of a [`trigger_value`](Self::trigger_value) or
    /// [`trigger_custom`](Self::trigger_custom) button with your own element, including its caret.
    pub fn trigger_content(mut self, content: El) -> Self {
        self.trigger_content = Some(content);
        self
    }

    /// Your own content for each chosen chip in a multiple combobox. It runs with the option's id and label.
    pub fn chip_content(mut self, f: impl Fn(&str, &str) -> El + 'static) -> Self {
        self.chip_content = Some(Rc::new(f));
        self
    }

    pub fn option(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.push_option(id.into(), label.into(), None, false, false, None, None, false);
        self
    }

    /// Adds choices. A plain string or [`SelectOption`] with its own row content, disabled flag, group or divider.
    pub fn options<T: Into<SelectOption>>(mut self, options: impl IntoIterator<Item = T>) -> Self {
        for option in options {
            self.push_select(option.into());
        }
        self
    }

    fn push_select(&mut self, option: SelectOption) {
        self.push_option(
            option.id,
            option.label,
            None,
            false,
            option.disabled,
            option.content,
            option.group,
            option.separator_before,
        );
    }

    /// An option whose trigger shows `shown` instead of the row label.
    pub fn option_shown(mut self, id: impl Into<String>, label: impl Into<String>, shown: impl Into<String>) -> Self {
        self.push_option(id.into(), label.into(), None, false, false, None, None, false);
        if let Some(last) = self.items.last_mut() {
            last.display = Some(shown.into());
        }
        self
    }

    /// An option with a secondary detail beside its label.
    pub fn option_detail(mut self, id: impl Into<String>, label: impl Into<String>, detail: impl Into<String>) -> Self {
        self.push_option(id.into(), label.into(), Some(detail.into()), false, false, None, None, false);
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
        self.push_option(id.into(), label.into(), Some(hint.into()), true, disabled, None, None, false);
        self
    }

    /// Starts a group. The options after it belong to it.
    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.group = Some(label.into());
        self
    }

    /// The id of the chosen option, whose label the field shows when the list is closed.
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

    /// Lets people open the list and look through it, but not change the value. Choosing an option does
    /// nothing and the list stays open.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.body.read_only = read_only;
        self
    }

    /// Preferred side of the field for the list.
    pub fn side(mut self, side: Side) -> Self {
        self.body.place.side = side;
        self
    }

    /// Preferred alignment of the list along the field's edge.
    pub fn align(mut self, align: Align) -> Self {
        self.body.place.align = align;
        self
    }

    /// Gap between the field and the list, in points.
    pub fn side_offset(mut self, points: f32) -> Self {
        self.body.place.gap = points;
        self
    }

    /// Moves the list along the field's edge, in points. Positive values move it toward the end.
    pub fn align_offset(mut self, points: f32) -> Self {
        self.body.place.align_offset = points;
        self
    }

    /// Places the list against another element, given by its key, or against a rectangle in window points
    /// `[x, y, width, height]`. The field still opens and closes the list.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.body.place.anchor = Some(anchor.into());
        self
    }

    /// Keeps the rest of the page inert and blocks the pointer while the list is open. The default is `false`,
    /// as in Kumo.
    pub fn modal(mut self, modal: bool) -> Self {
        self.body.modal = modal;
        self
    }

    /// Runs with `true` after the list has opened and with `false` after it has closed. The list has no
    /// motion, so this runs once the change has been drawn.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.body.open_change_complete = Some(on(f));
        self
    }

    /// The element that takes focus when the list opens, by its key. Without it, the search field takes focus.
    /// Tab from this element does not close the list. Escape and an outside press still do.
    pub fn initial_focus(mut self, key: impl Into<String>) -> Self {
        self.body.initial_focus = Some(key.into());
        self
    }

    /// The element that takes focus when the list closes, by its key. A button trigger takes focus by default.
    /// Without a button trigger, focus stays in the field.
    pub fn final_focus(mut self, key: impl Into<String>) -> Self {
        self.body.final_focus = Some(key.into());
        self
    }

    /// The accessible name of the clear button. Pass a translated string for another language.
    pub fn clear_label(mut self, label: impl Into<String>) -> Self {
        self.body.clear_label = label.into();
        self
    }

    /// The accessible name of the button that opens the list. Pass a translated string for another language.
    pub fn show_options_label(mut self, label: impl Into<String>) -> Self {
        self.body.show_options_label = label.into();
        self
    }

    /// The accessible name of each chip's remove button. Pass a translated string for another language.
    pub fn remove_label(mut self, label: impl Into<String>) -> Self {
        self.body.remove_label = label.into();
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

    /// Shows an error under the field and turns its ring red. Pass text, an [`El`] for rich content, or an
    /// `Option` of either. An empty message shows nothing. Like Kumo, the message appears only with a label.
    pub fn error(mut self, error: impl Into<FieldError>) -> Self {
        self.body.error = error.into().present();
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
        self.empty_content = None;
        self
    }

    /// Your own content shown when no option matches, in place of [`empty`](Self::empty) text.
    pub fn empty_content(mut self, content: El) -> Self {
        self.empty_content = Some(content);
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

    /// Runs with every chosen id in a multiple combobox.
    pub fn on_change_many<S: 'static>(mut self, f: impl Fn(&mut S, &[String]) + 'static) -> Self {
        self.choose_many = Some(Rc::new(move |s, ids| f(s.downcast::<S>(), ids)));
        self
    }

    /// Matches an option's label against the trimmed text typed. The default ignores case, accents and punctuation.
    pub fn filter(mut self, f: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(f));
        self
    }

    /// Shows every option as given and leaves filtering to the app, as Kumo's `filteredItems` does.
    pub fn prefiltered(mut self, ready: bool) -> Self {
        self.prefiltered = ready;
        self
    }

    /// Shows at most this many matching options.
    pub fn limit(mut self, count: usize) -> Self {
        self.limit = Some(count);
        self
    }

    /// Lets Down and Up wrap at the ends of the list. On by default.
    pub fn loop_focus(mut self, wrap: bool) -> Self {
        self.loop_focus = wrap;
        self
    }

    /// A click in the field opens the list when it is closed. On by default.
    pub fn open_on_input_click(mut self, open: bool) -> Self {
        self.open_on_input_click = open;
        self
    }

    /// Highlights the first match after someone types. Off by default.
    pub fn auto_highlight(mut self, on: bool) -> Self {
        self.auto_highlight = AutoHighlight::from(on);
        self
    }

    /// Lets the pointer moving over an option highlight it. On by default.
    pub fn highlight_item_on_hover(mut self, highlight: bool) -> Self {
        self.highlight_on_hover = highlight;
        self
    }

    /// Runs when the highlighted option changes, with its id or `None` when nothing is highlighted.
    pub fn on_item_highlighted<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.on_highlight = Some(Rc::new(move |s, id| f(s.downcast::<S>(), id)));
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn push_option(
        &mut self,
        id: String,
        label: String,
        note: Option<String>,
        hint: bool,
        disabled: bool,
        content: Option<El>,
        group: Option<String>,
        separator: bool,
    ) {
        let separator_before = separator || self.separator;
        self.separator = false;
        self.items.push(MenuItem {
            id,
            label,
            content,
            display: None,
            note,
            hint,
            disabled,
            group: group.or_else(|| self.group.clone()),
            separator_before,
        });
    }

    pub fn build(mut self, k: &Theme, layer: &mut Vec<El>) -> El {
        let state = self.body.state;
        let error = self.body.error.take();
        let invalid = self.body.invalid || error.is_some();
        let items_vec = std::mem::take(&mut self.items);
        let items: Rc<[MenuItem]> = items_vec.into();
        let current_idx = self.current.as_deref().and_then(|id| items.iter().position(|item| item.id == id));
        let selected: Rc<[bool]> = if self.multiple {
            items.iter().map(|item| self.selected_many.contains(&item.id)).collect()
        } else {
            items.iter().enumerate().map(|(i, _)| Some(i) == current_idx).collect()
        };
        let restore: Option<Rc<str>> = current_idx.map(|i| Rc::from(items[i].label.as_str()));
        let mut following = None;
        if matches!(self.trigger, TriggerKind::Input)
            && !self.multiple
            && let Some(value) = ValueText::of(self.current.as_deref(), &items)
        {
            following.insert(state.clone()).follow(&value);
            let (access, last) = (Rc::clone(&self.access), state.followed.clone());
            self.access = Rc::new(move |s| {
                let state = access(s);
                // A closing list still runs the handlers of an older view, which knows only the value before.
                if state.followed == last {
                    state.follow(&value);
                }
                state
            });
        }
        let state = following.as_ref().unwrap_or(state);
        let anchor = format!("{}-anchor", self.key);
        let button_trigger = matches!(self.trigger, TriggerKind::Value | TriggerKind::Custom);
        let restore_focus = (self.search_placeholder.is_some()
            && matches!(self.trigger, TriggerKind::Value | TriggerKind::Custom))
        .then(|| anchor.clone());
        let (access, words, change, change_many) =
            (Rc::clone(&self.access), Rc::clone(&items), self.choose.clone(), self.choose_many.clone());
        let cb_choose = self.on_highlight.clone();
        let choose: Choose = if self.multiple {
            let chosen_now = self.selected_many.clone();
            let cb_many = cb_choose.clone();
            Rc::new(move |mut s, idx, _| {
                let id = words[idx].id.clone();
                let mut next = chosen_now.clone();
                match next.iter().position(|x| *x == id) {
                    Some(at) => {
                        next.remove(at);
                    }
                    None => next.push(id),
                }
                let closed = {
                    let field = access(s.reborrow());
                    let typed = !field.edit.text.is_empty();
                    field.edit.clear();
                    if typed {
                        field.close();
                    }
                    typed
                };
                if closed && let Some(cb) = &cb_many {
                    cb(s.reborrow(), None);
                }
                if let Some(f) = &change_many {
                    f(s, &next);
                }
            })
        } else {
            let cb_single = cb_choose;
            Rc::new(move |mut s, idx, tx| {
                let (label, id) = (words[idx].label.clone(), words[idx].id.clone());
                {
                    let field = access(s.reborrow());
                    field.edit.replace_text(&label);
                    field.close();
                }
                if let Some(cb) = &cb_single {
                    cb(s.reborrow(), None);
                }
                if let Some(key) = &restore_focus {
                    tx.focus(key.clone(), tx.by_keys() || tx.focus_visible());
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
            choose: guard_read_only(choose, self.body.read_only),
            kind: Kind::Combobox,
            name: self.body.name.clone(),
            disabled: self.body.disabled,
            read_only: self.body.read_only,
            modal: self.body.modal,
            open_change_complete: self.body.open_change_complete.clone(),
            initial_focus: self.body.initial_focus.clone(),
            final_focus: self.body.final_focus.clone().or_else(|| button_trigger.then(|| anchor.clone())),
            place: self.body.place.clone(),
            filter: self.filter.clone(),
            prefiltered: self.prefiltered,
            limit: self.limit,
            loop_focus: self.loop_focus,
            auto_highlight: self.auto_highlight,
            keep_highlight: false,
            highlight_on_hover: self.highlight_on_hover,
            on_highlight: self.on_highlight.clone(),
            mode: SuggestMode::List,
            empty: self.empty.clone(),
            empty_content: self.empty_content.clone(),
            popup_search: self.search_placeholder.is_some(),
            restore,
        };
        let field_key = format!("{}-field", self.key);
        let access = Rc::clone(&self.access);
        let anchor_place = self.body.place.anchor.clone();
        let is_open = state.open;
        let measure =
            move |e: El| e.on_layout_handler(measure_field(Rc::clone(&access), anchor_place.clone(), is_open));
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
        let width = list_width(self.body.place.anchor.as_ref(), self.body.width, state);
        wire.build_popup(state, k, layer, &anchor, width, self.search_placeholder.as_deref(), self.max_height, &anchor);
        wrap_field(self.body.field_label.as_deref(), self.body.description.as_deref(), error, trigger, k)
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
        let escape_focus = field_key.to_owned();
        let (typed, keys, blur) = (wire.clone(), wire.clone(), wire.clone());
        let read_only = self.body.read_only;
        let clear_change = self.choose.clone().filter(|_| has_value && !read_only);
        let clear_change_input = clear_change.clone();
        let clear_change_escape = clear_change.clone();
        let input = bare(&state.edit, font, k, &self.body.placeholder)
            .key(field_key)
            .color(if disabled { k.text_inactive } else { k.text_default })
            .invalid(invalid)
            .disabled(disabled)
            .read_only(self.body.read_only)
            .w_full()
            .h(h)
            .selection_color(selection_color(k))
            .pt((h - font.line_px()) / 2.0)
            .pl(pad)
            .pr(pr)
            .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                {
                    let state = (typed.state)(s.reborrow());
                    state.all = false;
                    state.open = true;
                }
                typed.after_input(s.reborrow());
                let empty = (typed.state)(s.reborrow()).edit.text.is_empty();
                if empty && let Some(f) = &clear_change_input {
                    f(s, None);
                }
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                match &ev.key {
                    Key::Escape if (keys.state)(s.reborrow()).open => keys.close_from(s, tx),
                    // A read-only field keeps its text, so Escape only goes on to the dialog around the field.
                    Key::Escape if read_only => return pass_escape(tx, &escape_focus),
                    Key::Escape => {
                        {
                            let state = (keys.state)(s.reborrow());
                            state.edit.clear();
                            state.all = true;
                        }
                        keys.set_active_at(s.reborrow(), None, HighlightFrom::Keys);
                        // With nothing to clear, Escape goes on to the dialog around the field.
                        let Some(f) = &clear_change_escape else { return pass_escape(tx, &escape_focus) };
                        f(s, None);
                    }
                    Key::Down | Key::Up if !(keys.state)(s.reborrow()).open => {
                        let pos = {
                            let state = (keys.state)(s.reborrow());
                            state.all = true;
                            state.open = true;
                            keys.open_highlight(state, &ev.key)
                        };
                        keys.open_at(s, pos);
                    }
                    Key::Enter if (keys.state)(s.reborrow()).open => {
                        if (keys.state)(s.reborrow()).active.is_some() {
                            keys.pick_active(s, tx);
                        } else {
                            keys.close_from(s, tx);
                        }
                    }
                    Key::Tab if (keys.state)(s.reborrow()).open => {
                        keys.close_from(s, tx);
                        // Tab closes the list and still moves focus, as in Kumo.
                        return false;
                    }
                    Key::Down | Key::Up => return keys.step(s, &ev.key, tx),
                    _ => return false,
                }
                true
            }));
        let input = wire.bind_input(input, state);
        let input = if self.open_on_input_click {
            let open = wire.clone();
            input.on_input_press_handler(InputPressHandler::from_erased(move |mut s, _, _| {
                let pos = {
                    let state = (open.state)(s.reborrow());
                    if state.open {
                        None
                    } else {
                        state.all = true;
                        state.open = true;
                        Some(open.selected_pos(state))
                    }
                };
                if let Some(pos) = pos {
                    open.open_at(s.reborrow(), pos);
                }
                false
            }))
        } else {
            input
        };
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
            let clear_wire = wire.clone();
            let clear = part(&self.body.clear_label, (&icons::X).into(), icon, clear_right, k.text_default);
            // Read-only keeps the button in view, as Kumo does, but a press does nothing.
            let clear = if disabled {
                clear.layer_opacity(0.0).aria_disabled(true)
            } else if read_only {
                clear
            } else {
                press_icon_feel(clear, k).on_press(TxHandler::from_erased(move |mut s, tx| {
                    let state = (clear_state)(s.reborrow());
                    state.edit.clear();
                    state.all = true;
                    clear_wire.set_active_at(s.reborrow(), None, HighlightFrom::Keys);
                    tx.focus(clear_focus.clone(), false);
                    if let Some(f) = &clear_change {
                        f(s, None);
                    }
                }))
            };
            trailing.push(clear);
        }
        let caret =
            part(&self.body.show_options_label, (&icons::CARET_UP_DOWN).into(), icon, caret_right, k.text_subtle);
        let caret = if disabled {
            caret.aria_disabled(true)
        } else {
            let toggle = wire.clone();
            press_icon_feel(caret, k).press_on_down().on_press(TxHandler::from_erased(move |mut s, tx| {
                toggle.toggle_trigger(s.reborrow());
                tx.focus(focus.clone(), false);
            }))
        };
        trailing.push(caret);
        let mut box_el = if self.body.bare {
            still(row()).key(anchor).focus_within_ring(1.5, 0.0, k.focus_soft())
        } else {
            field_box(row(), k, radius, invalid).key(anchor)
        }
        .child(input.shrink())
        .children(trailing);
        box_el = measure(box_el);
        box_el = match self.body.width {
            Some(w) => box_el.w(w),
            None if self.body.bare => box_el,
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
        let text = placeholder.then(|| self.body.placeholder.clone());
        let ink = if disabled {
            k.text_inactive
        } else if placeholder {
            k.text_placeholder
        } else {
            k.text_default
        };
        let mut btn = still(row())
            .key(anchor)
            .items_center()
            .h(h)
            .pl(pad)
            .pr(pr)
            .radius(radius)
            .fill(k.control)
            .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer })
            .unselectable();
        if let Some(custom) = &self.trigger_content {
            btn = btn.child(custom.clone().a11y_hidden().shrink());
        } else {
            let body = if let Some(custom) = &self.value_content {
                custom.clone().a11y_hidden().shrink()
            } else if let (true, Some(custom)) = (placeholder, &self.placeholder_content) {
                custom.clone().a11y_hidden().shrink()
            } else {
                say(text.unwrap_or_else(|| value.unwrap_or_default()), font, ink).a11y_hidden().shrink()
            };
            btn = btn.child(body).child(glyph(&icons::CARET_UP_DOWN, icon, k.text_subtle).pin(
                None,
                Some((h - icon) / 2.0),
                Some(icon_right),
                None,
            ));
        }
        let (rest, focused) = field_ring(k, invalid);
        let focus_lens = wire.state.clone();
        btn = btn.on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, _| {
            (focus_lens)(s.reborrow()).trigger_focused = on;
        }));
        btn = ringed(btn, 1.0, rest, &[]).focus_ring(1.5, 0.0, focused);
        if state.trigger_focused {
            btn = btn.focus_ring_always();
        }
        btn = measure(btn);
        btn = match self.body.width {
            Some(w) => btn.w(w),
            None => btn.w_fit(),
        };
        btn = wire.bind_trigger(btn, state);
        if disabled {
            return btn.layer_opacity(0.5);
        }
        btn = press_fill_feel(btn, k.interact).focusable(true).press_on_return();
        let toggle = wire.clone();
        let search_focus =
            self.search_placeholder.as_ref().filter(|_| self.body.initial_focus.is_none()).map(|_| wire.search_key());
        let search_focus_press = search_focus.clone();
        btn = btn.press_on_down().on_press(TxHandler::from_erased(move |mut s, tx| {
            let opened = toggle.toggle_trigger(s.reborrow());
            if opened && let Some(key) = &search_focus_press {
                tx.focus(key.clone(), false);
            }
        }));
        let keys = wire.clone();
        let search_focus = search_focus.clone();
        btn.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
            match &ev.key {
                Key::Escape if (keys.state)(s.reborrow()).open => keys.close_from(s, tx),
                Key::Down | Key::Up if !(keys.state)(s.reborrow()).open => {
                    let pos = {
                        let state = (keys.state)(s.reborrow());
                        state.all = true;
                        state.open = true;
                        keys.open_highlight(state, &ev.key)
                    };
                    keys.open_at(s.reborrow(), pos);
                    if let Some(key) = &search_focus {
                        tx.focus(key.clone(), true);
                    }
                }
                Key::Enter if (keys.state)(s.reborrow()).open => keys.pick_active(s, tx),
                Key::Text(t) if t == " " && (keys.state)(s.reborrow()).open => keys.pick_active(s, tx),
                Key::Down | Key::Up => return keys.step(s, &ev.key, tx),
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
        let disabled = self.body.disabled;
        let value = current_idx.map(|i| items[i].label.clone());
        let mut btn = still(row())
            .key(anchor)
            .items_center()
            .gap(4.0)
            .h(26.0)
            .pl(8.0)
            .pr(8.0)
            .radius(6.0)
            .fill(Color::TRANSPARENT)
            .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer })
            .unselectable();
        if !disabled {
            btn = btn.hover_fill(k.tint);
        }
        if let Some(custom) = &self.trigger_content {
            btn = btn.child(custom.clone().a11y_hidden().shrink());
        } else {
            let body = if let Some(custom) = &self.value_content {
                custom.clone().a11y_hidden().shrink()
            } else if let (None, Some(custom)) = (&value, &self.placeholder_content) {
                custom.clone().a11y_hidden().shrink()
            } else {
                say(value.unwrap_or_else(|| self.body.placeholder.clone()), weight(XS, 500.0), k.text_default)
                    .a11y_hidden()
                    .truncate()
                    .shrink()
            };
            btn = btn.child(body).child(glyph(&icons::CARET_UP_DOWN, 14.0, k.text_subtle));
        }
        btn = crate::base::focus_ring(btn, k);
        btn = measure(btn);
        btn = match self.body.width {
            Some(w) => btn.w(w),
            None => btn.w_fit(),
        };
        btn = wire.bind_trigger(btn, state);
        if disabled {
            return btn.layer_opacity(0.5);
        }
        btn = press_fill_feel(btn, k.interact).focusable(true).press_on_return();
        let toggle = wire.clone();
        let search_focus =
            self.search_placeholder.as_ref().filter(|_| self.body.initial_focus.is_none()).map(|_| wire.search_key());
        let search_focus_press = search_focus.clone();
        btn = btn.press_on_down().on_press(TxHandler::from_erased(move |mut s, tx| {
            let opened = toggle.toggle_trigger(s.reborrow());
            if opened && let Some(key) = &search_focus_press {
                tx.focus(key.clone(), false);
            }
        }));
        let keys = wire.clone();
        let search_focus = search_focus.clone();
        btn.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
            match &ev.key {
                Key::Escape if (keys.state)(s.reborrow()).open => keys.close_from(s, tx),
                Key::Down | Key::Up if !(keys.state)(s.reborrow()).open => {
                    let pos = {
                        let state = (keys.state)(s.reborrow());
                        state.all = true;
                        state.open = true;
                        keys.open_highlight(state, &ev.key)
                    };
                    keys.open_at(s.reborrow(), pos);
                    if let Some(key) = &search_focus {
                        tx.focus(key.clone(), true);
                    }
                }
                Key::Enter if (keys.state)(s.reborrow()).open => keys.pick_active(s, tx),
                Key::Text(t) if t == " " && (keys.state)(s.reborrow()).open => keys.pick_active(s, tx),
                Key::Down | Key::Up => return keys.step(s, &ev.key, tx),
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
        let read_only = self.body.read_only;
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
        let chips: Vec<(MenuItem, String)> = self
            .selected_many
            .iter()
            .filter_map(|id| wire.items.iter().find(|item| item.id == *id).map(|item| (item.clone(), id.clone())))
            .collect();
        let chip_keys: Vec<String> = chips.iter().map(|(_, id)| format!("{}-chip-{id}", self.key)).collect();
        let last_chip = chip_keys.last().cloned();
        let escape_focus = field_key.to_owned();
        let (typed, keys, blur) = (wire.clone(), wire.clone(), wire.clone());
        let change_many = self.choose_many.clone();
        let chosen_now = self.selected_many.clone();
        let mut input = bare(&state.edit, font, k, &self.body.placeholder)
            .key(field_key)
            .color(if disabled { k.text_inactive } else { k.text_default })
            .invalid(invalid)
            .disabled(disabled)
            .read_only(self.body.read_only)
            .h(font.line_px() + 8.0)
            .selection_color(selection_color(k))
            .pt(4.0)
            .pl(8.0)
            .pr(8.0)
            .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                {
                    let state = (typed.state)(s.reborrow());
                    state.all = false;
                    state.open = true;
                }
                typed.after_input(s.reborrow());
            }))
            .on_focus_lost_handler(TxHandler::from_erased(move |s, _| blur.close(s)))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                match &ev.key {
                    Key::Escape if (keys.state)(s.reborrow()).open => keys.close_from(s, tx),
                    Key::Escape => {
                        {
                            let state = (keys.state)(s.reborrow());
                            state.edit.clear();
                            state.all = true;
                        }
                        keys.set_active_at(s.reborrow(), None, HighlightFrom::Keys);
                        if chosen_now.is_empty() {
                            return pass_escape(tx, &escape_focus);
                        }
                        if let Some(f) = &change_many {
                            f(s, &[]);
                        }
                    }
                    Key::Left
                        if {
                            let state = (keys.state)(s.reborrow());
                            state.edit.focus.min(state.edit.anchor) == 0
                        } =>
                    {
                        let Some(key) = &last_chip else { return false };
                        tx.focus(key.clone(), true);
                    }
                    Key::Down | Key::Up if !(keys.state)(s.reborrow()).open => {
                        let pos = {
                            let state = (keys.state)(s.reborrow());
                            state.all = true;
                            state.open = true;
                            keys.open_highlight(state, &ev.key)
                        };
                        keys.open_at(s, pos);
                    }
                    Key::Enter if (keys.state)(s.reborrow()).open => {
                        if (keys.state)(s.reborrow()).active.is_some() {
                            keys.pick_active(s, tx);
                        } else {
                            keys.close_from(s, tx);
                        }
                    }
                    Key::Tab if (keys.state)(s.reborrow()).open => {
                        keys.close_from(s, tx);
                        // Tab closes the list and still moves focus, as in Kumo.
                        return false;
                    }
                    Key::Backspace
                        if !read_only && {
                            let state = (keys.state)(s.reborrow());
                            state.edit.text.is_empty() && !chosen_now.is_empty()
                        } =>
                    {
                        let next = chosen_now[..chosen_now.len() - 1].to_vec();
                        keys.set_active_at(s.reborrow(), None, HighlightFrom::Keys);
                        if let Some(f) = &change_many {
                            f(s, &next);
                        }
                        return true;
                    }
                    Key::Down | Key::Up => return keys.step(s, &ev.key, tx),
                    _ => return false,
                }
                true
            }));
        input = wire.bind_input(input, state);
        let mut input = if self.open_on_input_click {
            let open = wire.clone();
            input.on_input_press_handler(InputPressHandler::from_erased(move |mut s, _, _| {
                let pos = {
                    let state = (open.state)(s.reborrow());
                    if state.open {
                        None
                    } else {
                        state.all = true;
                        state.open = true;
                        Some(open.selected_pos(state))
                    }
                };
                if let Some(pos) = pos {
                    open.open_at(s.reborrow(), pos);
                }
                false
            }))
        } else {
            input
        };
        input = if self.input_side_top { input.w_full() } else { input.grow(1.0).min_w(100.0).shrink() };
        let mut chips_row = row().w_full().flex_wrap().items_center().gap(6.0);
        for (i, (item, id)) in chips.into_iter().enumerate() {
            let remove_change = self.choose_many.clone();
            let current = self.selected_many.clone();
            let focus = field_key.to_owned();
            let mut remove = still(row())
                .role("button")
                .label(self.body.remove_label.clone())
                .cursor(Cursor::Pointer)
                .preserve_focus_on_press(true)
                .fill(Color::TRANSPARENT)
                .hover_fill(k.fill_hover)
                .radius(6.0)
                .px(4.0)
                .py(4.0)
                .child(glyph(&icons::X, 10.0, k.text_default));
            if !disabled && !read_only {
                let remove_id = id.clone();
                remove = press_surface(remove, k.interact, true).on_press(TxHandler::from_erased(move |s, tx| {
                    let next: Vec<String> = current.iter().filter(|x| **x != remove_id).cloned().collect();
                    tx.focus(focus.clone(), false);
                    if let Some(f) = &remove_change {
                        f(s, &next);
                    }
                }));
            } else {
                remove = remove.aria_disabled(true);
            }
            let body = match &self.chip_content {
                Some(f) => f(&item.id, &item.label),
                None => say(item.label.clone(), SM, k.text_default),
            };
            let mut chip = ringed(
                row()
                    .items_center()
                    .gap(10.0)
                    .h(24.0)
                    .pl(8.0)
                    .pr(3.0)
                    .radius(4.0)
                    .fill(k.overlay)
                    .unselectable()
                    .child(body)
                    .child(remove),
                1.0,
                k.hairline,
                &[],
            )
            .key(chip_keys[i].clone())
            .focusable(!disabled)
            .tab_index(-1)
            .no_focus_ring();
            if !disabled && !read_only {
                let nav_keys = chip_keys.clone();
                let remove_change = self.choose_many.clone();
                let current = self.selected_many.clone();
                let field = field_key.to_owned();
                let chip_id = id.clone();
                let chip_wire = wire.clone();
                chip = chip.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                    match &ev.key {
                        Key::Left => {
                            let to = if i > 0 { nav_keys[i - 1].clone() } else { field.clone() };
                            tx.focus(to, true);
                        }
                        Key::Right => {
                            let to = if i + 1 < nav_keys.len() { nav_keys[i + 1].clone() } else { field.clone() };
                            tx.focus(to, true);
                        }
                        Key::Backspace | Key::Delete => {
                            let next: Vec<String> = current.iter().filter(|x| **x != chip_id).cloned().collect();
                            let after = nav_keys.get(i + 1);
                            let to = after.or_else(|| nav_keys.get(i.checked_sub(1)?)).unwrap_or(&field).clone();
                            if let Some(f) = &remove_change {
                                f(s, &next);
                            }
                            tx.focus(to, true);
                        }
                        // Any other key that does something goes back to the field, and a letter is typed there.
                        Key::Enter => tx.focus(field.clone(), true),
                        Key::Down | Key::Up => {
                            let pos = {
                                let state = (chip_wire.state)(s.reborrow());
                                state.all = true;
                                state.open = true;
                                chip_wire.open_highlight(state, &ev.key)
                            };
                            chip_wire.open_at(s, pos);
                            tx.focus(field.clone(), true);
                        }
                        Key::Text(text) if !(ev.mods.cmd || ev.mods.ctrl || ev.mods.alt) => {
                            tx.focus(field.clone(), true);
                            if text != " " {
                                {
                                    let state = (chip_wire.state)(s.reborrow());
                                    state.edit.replace_text(text);
                                    state.all = false;
                                    state.open = true;
                                }
                                chip_wire.after_input(s.reborrow());
                            }
                        }
                        _ => return false,
                    }
                    true
                }));
            }
            chips_row = chips_row.child(browser_outline(chip, 4.0, false, k));
        }
        if self.input_side_top {
            outer = outer.child(col().w_full().gap(4.0).child(input).child(chips_row));
        } else {
            outer = outer.child(chips_row.child(input));
        }
        if disabled { outer.layer_opacity(0.5) } else { outer }
    }
}

/// The width of a list: at least its anchor, else the width set on the field, else the width of the field.
fn list_width(anchor: Option<&Anchor>, width: Option<f32>, state: &SuggestState) -> f32 {
    match anchor {
        Some(Anchor::Rect(rect)) => rect[2],
        Some(Anchor::Key(_)) if width.is_none() => state.anchor_width,
        _ => width.unwrap_or(state.width),
    }
}

/// The value a single-value combobox shows: its id and the label of its option. `None` while the option has not arrived.
#[derive(Clone, Debug, PartialEq)]
struct ValueText {
    id: Option<String>,
    label: String,
}

impl ValueText {
    fn of(current: Option<&str>, items: &[MenuItem]) -> Option<ValueText> {
        match current {
            None => Some(ValueText { id: None, label: String::new() }),
            Some(id) => items
                .iter()
                .find(|item| item.id == id)
                .map(|item| ValueText { id: Some(id.to_owned()), label: item.label.clone() }),
        }
    }
}

/// The layout handler of a field. It records the field's box and width. For an element anchor, it also reads that element's width.
fn measure_field(measure: Lens<SuggestState>, anchor: Option<Anchor>, open: bool) -> LayoutHandler {
    let element = match anchor {
        Some(Anchor::Key(key)) => Some(key),
        _ => None,
    };
    LayoutHandler::from_erased(move |mut s, rect, tx| {
        let changed = {
            let mem = (measure)(s.reborrow());
            let width_changed = (mem.width - rect[2]).abs() > 0.01;
            let rect_changed = mem.anchor_rect != Some(rect);
            mem.width = rect[2];
            mem.anchor_rect = Some(rect);
            width_changed || rect_changed
        };
        if !open || !changed {
            tx.live_only();
        }
        if let Some(element) = &element {
            let measure = Rc::clone(&measure);
            tx.read_layout_erased(element.clone(), move |mut s, rect, tx| {
                let mut w_changed = false;
                if let Some([_, _, w, _]) = rect {
                    let mem = (measure)(s.reborrow());
                    if (mem.anchor_width - w).abs() > 0.01 {
                        mem.anchor_width = w;
                        w_changed = true;
                    }
                }
                if !open || !w_changed {
                    tx.live_only();
                }
            });
        }
    })
}
