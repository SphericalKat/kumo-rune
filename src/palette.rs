use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Curve, Easing, EditLens, El, HasPopup, IconSource, IntoPressHandler, Key, KeyEvent,
    KeyHandler, PointerHandler, ScrollSpec, StepPosition, TextHighlight, TextStyle, Transition, TxHandler, col, el,
    live::Property, row,
};
use rune_headless::Lens;

use crate::base::{
    EASE, FAST, On, POPUP, SHADOW_XS, browser_outline_for, fade, glyph, on, recolor, ringed, row_fill, row_fill_press,
    row_fill_steady, row_fill_steady_press, say, settled, still,
};
use crate::input::bare;
use crate::loader::Loader;
use crate::suggest::SuggestState;
use crate::type_::{BASE, MD, SM, XS, weight};
use crate::ui::lens;
use crate::{Theme, icons};

/// A start and an end index into a string, both included. Ranges count UTF-16 units, as JavaScript does.
pub type HighlightRange = (usize, usize);

/// Text with the matching parts of a search drawn on a warning background.
///
/// Your app keeps the search text and its matching ranges between frames.
///
/// ```
/// # use kumo_rune::{HighlightedText, Theme};
/// let k = Theme::light();
/// let _ = HighlightedText::new("api gateway").highlights([(0, 2)]).build(k);
/// ```
pub struct HighlightedText {
    text: String,
    highlights: Vec<HighlightRange>,
    font: TextStyle,
    color: Option<Color>,
}

impl HighlightedText {
    /// Starts text with no highlighted ranges.
    pub fn new(text: impl Into<String>) -> HighlightedText {
        HighlightedText { text: text.into(), highlights: Vec::new(), font: BASE, color: None }
    }

    /// Matching ranges, with both ends included. Overlapping and touching ranges join.
    pub fn highlights(mut self, ranges: impl IntoIterator<Item = HighlightRange>) -> Self {
        self.highlights.extend(ranges);
        self
    }

    /// The type of the text. The default is the size of body text.
    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = font;
        self
    }

    /// The colour of the text around the matches. The matches keep the default text colour.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let len = self.text.chars().map(char::len_utf16).sum::<usize>();
        let merged = merge_highlights(self.highlights);
        let mut marks: Vec<TextHighlight> = Vec::with_capacity(merged.len());
        let mut chars = self.text.char_indices().peekable();
        let mut seen = 0usize;
        let mut cur_byte = 0usize;
        let find_start = |unit: usize,
                          chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
                          seen: &mut usize,
                          cur_byte: &mut usize|
         -> usize {
            while let Some(&(byte, ch)) = chars.peek() {
                let w = ch.len_utf16();
                if unit <= *seen || unit < *seen + w {
                    return byte;
                }
                *seen += w;
                *cur_byte = byte + ch.len_utf8();
                chars.next();
            }
            self.text.len()
        };
        let find_end = |unit: usize,
                        chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
                        seen: &mut usize,
                        cur_byte: &mut usize|
         -> usize {
            if unit <= *seen {
                return *cur_byte;
            }
            while let Some(&(byte, ch)) = chars.peek() {
                if unit <= *seen {
                    return byte;
                }
                let next = *seen + ch.len_utf16();
                if unit <= next {
                    return byte + ch.len_utf8();
                }
                *seen = next;
                *cur_byte = byte + ch.len_utf8();
                chars.next();
            }
            self.text.len()
        };
        for (start, end) in merged {
            let start = start.min(len);
            let end = end.saturating_add(1).min(len);
            if start >= end {
                continue;
            }
            let byte_start = find_start(start, &mut chars, &mut seen, &mut cur_byte);
            let byte_end = find_end(end, &mut chars, &mut seen, &mut cur_byte);
            if byte_start < byte_end {
                let mark = TextHighlight::new(byte_start..byte_end, fade(k.warning, 0.5)).color(k.text_default);
                marks.push(mark.pad(0.0).vpad(0.0).radius(4.0));
            }
        }
        say(self.text, self.font, self.color.unwrap_or(k.text_default)).text_highlights(marks)
    }
}

fn merge_highlights(mut ranges: Vec<HighlightRange>) -> Vec<HighlightRange> {
    ranges.sort_by_key(|range| range.0);
    let mut merged: Vec<HighlightRange> = Vec::new();
    for (start, end) in ranges {
        if let Some(last) = merged.last_mut().filter(|last| start <= last.1.saturating_add(1)) {
            last.1 = last.1.max(end);
        } else {
            merged.push((start, end));
        }
    }
    merged
}

/// A rich row with breadcrumbs, highlighted matches, an icon and a description.
pub struct ResultItem {
    title: String,
    breadcrumbs: Vec<String>,
    title_highlights: Vec<HighlightRange>,
    breadcrumb_highlights: Vec<Vec<HighlightRange>>,
    description: Option<String>,
    icon: Option<IconSource>,
    show_arrow: bool,
    external: bool,
    non_interactive: bool,
    press: Option<TxHandler>,
}

impl ResultItem {
    /// Starts a result with only a title. The arrow shows by default.
    pub fn new(title: impl Into<String>) -> ResultItem {
        ResultItem {
            title: title.into(),
            breadcrumbs: Vec::new(),
            title_highlights: Vec::new(),
            breadcrumb_highlights: Vec::new(),
            description: None,
            icon: None,
            show_arrow: true,
            external: false,
            non_interactive: false,
            press: None,
        }
    }

    /// Shows `icon` before the breadcrumbs and title.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A part of the path before the title, with a caret after it.
    pub fn breadcrumb(mut self, text: impl Into<String>) -> Self {
        self.breadcrumbs.push(text.into());
        self
    }

    /// Matching ranges in the breadcrumb at `index`.
    pub fn breadcrumb_highlights(mut self, index: usize, ranges: impl IntoIterator<Item = HighlightRange>) -> Self {
        if self.breadcrumb_highlights.len() <= index {
            self.breadcrumb_highlights.resize_with(index + 1, Vec::new);
        }
        self.breadcrumb_highlights[index] = ranges.into_iter().collect();
        self
    }

    /// Matching ranges in the title.
    pub fn title_highlights(mut self, ranges: impl IntoIterator<Item = HighlightRange>) -> Self {
        self.title_highlights = ranges.into_iter().collect();
        self
    }

    /// Quiet text after an em dash.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Shows the external-link icon instead of the arrow.
    pub fn external(mut self) -> Self {
        self.external = true;
        self
    }

    /// Shows the arrow when highlighted. It shows by default.
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Draws the row without a hover fill, arrow or click.
    pub fn non_interactive(mut self) -> Self {
        self.non_interactive = true;
        self
    }

    /// Runs when someone presses the row. It does not run if the row is non-interactive.
    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }
}

enum ItemBody {
    Simple { icon: Option<IconSource>, label: String },
    Result(ResultItem),
    Custom { label: String, content: El },
}

struct Entry {
    body: ItemBody,
    disabled: bool,
    press: Option<TxHandler>,
}

impl Entry {
    fn label(&self) -> &str {
        match &self.body {
            ItemBody::Simple { label, .. } | ItemBody::Custom { label, .. } => label,
            ItemBody::Result(item) => &item.title,
        }
    }
}

type Filter = Rc<dyn Fn(&str, &str) -> bool>;

fn shown_indices(entries: &[Entry], filter: Option<&Filter>, query: &str, loading: bool) -> Vec<usize> {
    if loading {
        return Vec::new();
    }
    if query.is_empty() {
        return (0..entries.len()).collect();
    }
    (0..entries.len()).filter(|&i| filter.is_none_or(|filter| filter(entries[i].label(), query))).collect()
}

fn active_position(active: Option<usize>, shown: &[usize], entries: &[Entry]) -> Option<usize> {
    let enabled = |at: usize| !entries[shown[at]].disabled;
    if let Some(at) = active.filter(|&at| at < shown.len()).filter(|&at| enabled(at)) {
        return Some(at);
    }
    (0..shown.len()).find(|&at| enabled(at))
}

fn step_position(current: Option<usize>, shown: &[usize], entries: &[Entry], down: bool) -> Option<usize> {
    let count = shown.len();
    if count == 0 {
        return None;
    }
    let mut at = current.unwrap_or(if down { count - 1 } else { 0 });
    let step = if down { 1 } else { count - 1 };
    for _ in 0..count {
        at = (at + step) % count;
        if !entries[shown[at]].disabled {
            return Some(at);
        }
    }
    None
}

fn report_highlight(state: &mut SuggestState, flat: Option<usize>) -> Option<Option<usize>> {
    if state.reported == flat {
        None
    } else {
        state.reported = flat;
        Some(flat)
    }
}

fn build_row_keys(key: &str, entries: &[Entry]) -> Rc<[String]> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    entries
        .iter()
        .map(|entry| {
            let label = entry.label();
            let nth = counts.entry(label).or_insert(0);
            let row_key = format!("{key}-row-{label}-{nth}");
            *nth += 1;
            row_key
        })
        .collect()
}

fn item_motion() -> Anim {
    Curve::tween_proportional(FAST, EASE)
}

struct RowContext {
    row_keys: Rc<[String]>,
    state: Lens<SuggestState>,
    entries: Rc<[Entry]>,
    shown: Rc<[usize]>,
    on_highlight: Option<On<Option<usize>>>,
}

impl RowContext {
    fn bind(&self, e: El, flat: usize, at: usize, count: usize) -> El {
        let disabled = self.entries[flat].disabled;
        let label = self.entries[flat].label().to_owned();
        let mut e = e
            .key(self.row_keys[flat].clone())
            .role("option")
            .label(label)
            .position_in_set(at + 1, count)
            .preserve_focus_on_press(true);
        if disabled {
            e = e.disabled(true);
        }
        if !disabled {
            let (state, entries, shown, highlight) =
                (Rc::clone(&self.state), Rc::clone(&self.entries), Rc::clone(&self.shown), self.on_highlight.clone());
            e = e.on_pointer_move_local_handler(PointerHandler::from_erased(move |mut s, _event, tx| {
                let (changed, report) = {
                    let st = state(s.reborrow());
                    if active_position(st.active, &shown, &entries) == Some(at) {
                        (false, None)
                    } else {
                        st.active = Some(at);
                        (true, report_highlight(st, Some(flat)))
                    }
                };
                if !changed {
                    tx.live_only();
                    return;
                }
                if let Some(flat) = report
                    && let Some(cb) = &highlight
                {
                    cb(flat).call(s, tx);
                }
            }));
        }
        if let Some(press) = self.entries[flat].press.clone().filter(|_| !disabled) {
            e = e.on_press(TxHandler::from_erased(move |s, tx| press.call(s, tx)));
        }
        e
    }
}

fn entry_row(entry: &Entry, highlighted: bool, fade_on_mount: bool, k: &Theme) -> El {
    match &entry.body {
        ItemBody::Simple { icon, label } => {
            simple_row(icon.as_ref(), label, entry.disabled, highlighted, fade_on_mount, k)
        }
        ItemBody::Result(item) => result_row(item, entry.disabled, highlighted, fade_on_mount, k),
        ItemBody::Custom { content, .. } => item_row(content.clone(), entry.disabled, highlighted, fade_on_mount, k),
    }
}

fn simple_row(
    icon: Option<&IconSource>,
    label: &str,
    disabled: bool,
    highlighted: bool,
    fade_on_mount: bool,
    k: &Theme,
) -> El {
    let mut body = row().w_full().items_center().gap(12.0);
    if let Some(icon) = icon {
        body = body.child(glyph(icon.clone(), 16.0, k.text_subtle));
    }
    let label = say(label.to_owned(), BASE, k.text_default).a11y_hidden();
    body = body.child(recolor(label, Property::TextColor, k.text_default, item_motion()));
    item_row(body, disabled, highlighted, fade_on_mount, k)
}

fn item_row(content: El, disabled: bool, highlighted: bool, fade_on_mount: bool, k: &Theme) -> El {
    let shape = row().w_full().items_center().gap(12.0).px(8.0).py(6.0).radius(8.0).cursor(if disabled {
        Cursor::Default
    } else {
        Cursor::Pointer
    });
    let row = match (disabled, fade_on_mount) {
        (true, true) => row_fill(shape, false, k.fill, item_motion()),
        (true, false) => row_fill_steady(shape, false, k.fill, item_motion()),
        (false, true) => row_fill_press(shape, highlighted, k.fill, k.interact, item_motion()),
        (false, false) => row_fill_steady_press(shape, highlighted, k.fill, k.interact, item_motion()),
    }
    .child(content);
    if disabled { row.layer_opacity(0.5) } else { row }
}

fn result_row(item: &ResultItem, disabled: bool, highlighted: bool, fade_on_mount: bool, k: &Theme) -> El {
    let interactive = !disabled && !item.non_interactive;
    let shown_highlight = highlighted && interactive;
    let cursor = if !interactive { Cursor::Default } else { Cursor::Pointer };
    let shape = row().w_full().items_center().gap(12.0).px(8.0).py(6.0).radius(8.0).cursor(cursor);
    let mut content = match (interactive, fade_on_mount) {
        (false, true) => row_fill(shape, shown_highlight, k.fill, item_motion()),
        (false, false) => row_fill_steady(shape, shown_highlight, k.fill, item_motion()),
        (true, true) => row_fill_press(shape, shown_highlight, k.fill, k.interact, item_motion()),
        (true, false) => row_fill_steady_press(shape, shown_highlight, k.fill, k.interact, item_motion()),
    };
    if let Some(icon) = &item.icon {
        content = content.child(row().items_center().child(glyph(icon.clone(), 16.0, k.text_subtle)));
    }
    let mut line = row().items_center().gap(8.0).shrink().min_w(0.0).clip_x();
    for (index, crumb) in item.breadcrumbs.iter().enumerate() {
        let ranges = item.breadcrumb_highlights.get(index).cloned().unwrap_or_default();
        let text = HighlightedText::new(crumb.clone()).highlights(ranges).build(k).a11y_hidden();
        let caret = glyph(&icons::CARET_RIGHT_BOLD, 12.0, k.text_subtle);
        line = line.child(row().items_center().gap(8.0).child(text).child(caret));
    }
    let title =
        HighlightedText::new(item.title.clone()).highlights(item.title_highlights.clone()).build(k).a11y_hidden();
    line = line.child(title);
    if item.external {
        line = line.child(glyph(&icons::ARROW_SQUARE_OUT, 14.0, k.text_subtle));
    }
    if let Some(description) = item.description.as_deref().filter(|description| !description.is_empty()) {
        line = line
            .child(say("\u{2014}", MD, k.text_subtle).a11y_hidden())
            .child(say(description.to_owned(), SM, k.text_subtle).truncate().a11y_hidden());
    }
    let middle = col().grow(1.0).shrink().min_w(0.0).child(line);
    content = content.child(middle);
    if item.show_arrow && !item.external && !item.non_interactive {
        let arrow = glyph(&icons::ARROW_RIGHT, 16.0, k.text_subtle)
            .animated_changes()
            .opacity(if shown_highlight { 1.0 } else { 0.0 })
            .opacity_motion(item_motion());
        content = content.child(arrow);
    }
    content
}

/// A command palette panel without the dialog around it, for swapping views in one dialog.
///
/// The app keeps `SuggestState` between frames: it holds the query, the open flag and the highlighted row.
/// Put the panel inside [`CommandPaletteDialog`] when you need the modal shell.
///
/// ```
/// # use kumo_rune::{CommandPalettePanel, SuggestState, Theme, icons};
/// struct App { palette: SuggestState, picked: Option<String> }
/// let app = App { palette: SuggestState::new(""), picked: None };
/// let k = Theme::light();
/// let panel = CommandPalettePanel::new("search", &app.palette, |s: &mut App| &mut s.palette)
///     .group("Pages")
///     .item(Some((&icons::HOUSE).into()), "Home", |s: &mut App| s.picked = Some("Home".to_owned()));
/// # let _ = (panel.build(k), app.picked);
/// ```
pub struct CommandPalettePanel<'a> {
    key: String,
    state: &'a SuggestState,
    access: Lens<SuggestState>,
    placeholder: String,
    empty_text: String,
    empty_content: Option<El>,
    loading: bool,
    loading_content: Option<El>,
    leading: Option<El>,
    trailing: Option<El>,
    footer: Option<El>,
    list_content: Option<El>,
    groups: Vec<(String, Option<El>, usize)>,
    entries: Vec<Entry>,
    filter: Option<Filter>,
    on_new_tab: Option<On<usize>>,
    on_highlight: Option<On<Option<usize>>>,
    open: bool,
}

impl<'a> CommandPalettePanel<'a> {
    /// `access` reaches the palette state in your app.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &'a SuggestState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut SuggestState + 'static,
    ) -> CommandPalettePanel<'a> {
        Self::with_access(key.into(), state, lens(access))
    }

    fn with_access(key: String, state: &'a SuggestState, access: Lens<SuggestState>) -> CommandPalettePanel<'a> {
        CommandPalettePanel {
            key,
            state,
            access,
            placeholder: "Type a command or search...".into(),
            empty_text: "No results found".into(),
            empty_content: None,
            loading: false,
            loading_content: None,
            leading: None,
            trailing: None,
            footer: None,
            list_content: None,
            groups: Vec::new(),
            entries: Vec::new(),
            filter: None,
            on_new_tab: None,
            on_highlight: None,
            open: true,
        }
    }

    /// The placeholder text in the search field. "Type a command or search..." by default.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// The text that shows when nothing matches.
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty_text = text.into();
        self.empty_content = None;
        self
    }

    /// Your own element in place of the empty message.
    pub fn empty_content(mut self, e: El) -> Self {
        self.empty_content = Some(e);
        self
    }

    /// Shows a spinner instead of the rows.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Your own element in place of the spinner.
    pub fn loading_content(mut self, e: El) -> Self {
        self.loading_content = Some(e);
        self
    }

    /// Replaces the search icon at the start of the field.
    pub fn leading(mut self, e: El) -> Self {
        self.leading = Some(e);
        self
    }

    /// An element after the field.
    pub fn trailing(mut self, e: El) -> Self {
        self.trailing = Some(e);
        self
    }

    /// The footer under the list.
    pub fn footer(mut self, content: El) -> Self {
        self.footer = Some(content);
        self
    }

    /// Your own element as the list's body. It replaces the rows built from items.
    pub fn list_content(mut self, content: El) -> Self {
        self.list_content = Some(content);
        self
    }

    /// Starts a group. The items after it belong to it.
    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.groups.push((label.into(), None, self.entries.len()));
        self
    }

    /// Starts a group with your own heading element. `label` names the group for assistive technology.
    pub fn group_content(mut self, label: impl Into<String>, content: El) -> Self {
        self.groups.push((label.into(), Some(content), self.entries.len()));
        self
    }

    /// `press` runs when someone chooses the item.
    pub fn item<M>(
        mut self,
        icon: Option<IconSource>,
        label: impl Into<String>,
        press: impl IntoPressHandler<M>,
    ) -> Self {
        self.entries.push(Entry {
            body: ItemBody::Simple { icon, label: label.into() },
            disabled: false,
            press: Some(press.into_tx_handler()),
        });
        self
    }

    /// Adds an item with your own content, such as a title over a description. `label` names it for the filter and for
    /// assistive technology.
    pub fn item_content<M>(mut self, label: impl Into<String>, content: El, press: impl IntoPressHandler<M>) -> Self {
        self.entries.push(Entry {
            body: ItemBody::Custom { label: label.into(), content },
            disabled: false,
            press: Some(press.into_tx_handler()),
        });
        self
    }

    /// Makes the item added last disabled.
    pub fn item_disabled(mut self) -> Self {
        if let Some(entry) = self.entries.last_mut() {
            entry.disabled = true;
        }
        self
    }

    /// Adds a rich row with breadcrumbs, highlights and an icon.
    pub fn result_item(mut self, item: ResultItem) -> Self {
        let press = item.press.clone().filter(|_| !item.non_interactive);
        self.entries.push(Entry { body: ItemBody::Result(item), disabled: false, press });
        self
    }

    /// Keeps only the items your function accepts for the trimmed query. Every item shows by default.
    pub fn filter(mut self, filter: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(filter));
        self
    }

    /// Runs on Cmd+Enter or Ctrl+Enter with the index of the highlighted item.
    pub fn on_new_tab<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_new_tab = Some(on(f));
        self
    }

    /// Runs when the highlighted item changes, or with `None` when nothing is highlighted.
    pub fn on_highlight<S: 'static>(mut self, f: impl Fn(&mut S, Option<usize>) + 'static) -> Self {
        self.on_highlight = Some(on(f));
        self
    }

    /// Whether the list takes keys and reports itself expanded.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The panel, without the dialog around it.
    pub fn build(self, k: &Theme) -> El {
        let CommandPalettePanel {
            key,
            state,
            access,
            placeholder,
            empty_text,
            empty_content,
            loading,
            loading_content,
            leading,
            trailing,
            footer,
            list_content,
            groups,
            entries,
            filter,
            on_new_tab,
            on_highlight,
            open,
        } = self;
        let entries: Rc<[Entry]> = entries.into();
        let row_keys = build_row_keys(&key, &entries);
        let query = state.edit.text.trim();
        let shown: Rc<[usize]> = shown_indices(&entries, filter.as_ref(), query, loading).into();
        let active_at = active_position(state.active, &shown, &entries);
        let list_key = format!("{key}-list");
        let listbox_key = format!("{key}-listbox");
        let field_key = format!("{key}-field");

        let edit = Rc::clone(&access);
        let typed = (Rc::clone(&access), Rc::clone(&entries), filter.clone(), loading, on_highlight.clone());
        let keys = (
            Rc::clone(&row_keys),
            list_key.clone(),
            Rc::clone(&access),
            Rc::clone(&entries),
            filter.clone(),
            loading,
            open,
            on_new_tab,
            on_highlight.clone(),
        );
        let field = bare(&state.edit, BASE, k, &placeholder)
            .key(field_key)
            .grow(1.0)
            .shrink()
            .autofocus()
            .role("combobox")
            .label(if placeholder.trim().is_empty() { "Search".to_owned() } else { placeholder.clone() })
            .has_popup(HasPopup::Listbox)
            .expanded(open)
            .controls(listbox_key.clone())
            .on_edit_handler(EditLens::from_erased(move |s| &mut edit(s).edit))
            .on_input_change_handler(TxHandler::from_erased(move |mut s, tx| {
                let (state, entries, filter, loading, highlight) =
                    (Rc::clone(&typed.0), Rc::clone(&typed.1), typed.2.clone(), typed.3, typed.4.clone());
                let report = {
                    let st = state(s.reborrow());
                    st.active = Some(0);
                    let shown = shown_indices(&entries, filter.as_ref(), st.edit.text.trim(), loading);
                    let flat = active_position(st.active, &shown, &entries).map(|at| shown[at]);
                    report_highlight(st, flat)
                };
                if let Some(flat) = report
                    && let Some(cb) = &highlight
                {
                    cb(flat).call(s, tx);
                }
            }))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                let (row_keys, list_key, state, entries, filter, loading, open, new_tab, highlight) = (
                    Rc::clone(&keys.0),
                    keys.1.clone(),
                    Rc::clone(&keys.2),
                    Rc::clone(&keys.3),
                    keys.4.clone(),
                    keys.5,
                    keys.6,
                    keys.7.clone(),
                    keys.8.clone(),
                );
                if !open {
                    return false;
                }
                let (shown, current, empty) = {
                    let st = state(s.reborrow());
                    let shown = shown_indices(&entries, filter.as_ref(), st.edit.text.trim(), loading);
                    let current = active_position(st.active, &shown, &entries);
                    (shown, current, st.edit.text.is_empty())
                };
                match &ev.key {
                    Key::Text(text) if text == " " && empty => {
                        if let Some(at) = current {
                            let flat = shown[at];
                            let entry = &entries[flat];
                            if !entry.disabled
                                && let Some(press) = &entry.press
                            {
                                press.call(s, tx);
                            }
                        }
                        true
                    }
                    Key::Enter => {
                        let Some(at) = current else { return false };
                        let flat = shown[at];
                        let entry = &entries[flat];
                        if entry.disabled {
                            return true;
                        }
                        if (ev.mods.cmd || ev.mods.ctrl)
                            && let Some(new_tab) = &new_tab
                        {
                            new_tab(flat).call(s, tx);
                            return true;
                        }
                        if let Some(press) = &entry.press {
                            press.call(s, tx);
                        }
                        true
                    }
                    Key::Down | Key::Up => {
                        let down = matches!(ev.key, Key::Down);
                        let Some(next) = step_position(current, &shown, &entries, down) else {
                            return false;
                        };
                        let flat = shown[next];
                        let report = {
                            let st = state(s.reborrow());
                            st.active = Some(next);
                            report_highlight(st, Some(flat))
                        };
                        if let Some(flat) = report
                            && let Some(cb) = &highlight
                        {
                            cb(flat).call(s.reborrow(), tx);
                        }
                        tx.scroll_into_view_in(list_key.clone(), row_keys[flat].clone());
                        true
                    }
                    _ => false,
                }
            }));
        let field = match active_at {
            Some(at) if open => field.active_descendant(row_keys[shown[at]].clone()),
            _ => field,
        };
        let leading = leading.unwrap_or_else(|| glyph(&icons::MAGNIFYING_GLASS_BOLD, 16.0, k.text_subtle));
        let header = row()
            .w_full()
            .items_center()
            .gap(12.0)
            .px(16.0)
            .py(12.0)
            .fill(k.base)
            .focus_within_ring(2.0, 0.0, k.brand)
            .child(leading)
            .child(field)
            .children(trailing);

        let fade_on_mount = state.reported.is_none();
        let rows = RowContext {
            row_keys,
            state: Rc::clone(&access),
            entries: Rc::clone(&entries),
            shown: Rc::clone(&shown),
            on_highlight,
        };
        let list: El = if loading {
            let content = loading_content.unwrap_or_else(|| Loader::new().build(k));
            row().w_full().items_center().justify_center().padding(32.0).child(content)
        } else if let Some(content) = list_content {
            col().w_full().child(content)
        } else {
            let mut children: Vec<El> = Vec::new();
            let starts: Vec<usize> = groups.iter().map(|group| group.2).chain([entries.len()]).collect();
            let ungrouped = (0usize, String::new(), None, starts.first().copied().unwrap_or(entries.len()));
            let labelled = groups
                .iter()
                .enumerate()
                .map(|(i, (label, heading, start))| (*start, label.clone(), heading.clone(), starts[i + 1]));
            let mut cursor = 0usize;
            for (start, label, heading, end) in std::iter::once(ungrouped).chain(labelled) {
                while cursor < shown.len() && shown[cursor] < start {
                    cursor += 1;
                }
                let begin = cursor;
                while cursor < shown.len() && shown[cursor] < end {
                    cursor += 1;
                }
                if begin == cursor {
                    continue;
                }
                if label.is_empty() {
                    for (at, &flat) in shown[begin..cursor].iter().enumerate() {
                        let at = begin + at;
                        let entry = &entries[flat];
                        let highlighted = active_at == Some(at) && !entry.disabled;
                        let row = entry_row(entry, highlighted, fade_on_mount, k);
                        children.push(rows.bind(row, flat, at, shown.len()));
                    }
                } else {
                    let group_key = format!("{key}-group-{start}");
                    let mut items = col().w_full().gap(2.0);
                    for (at, &flat) in shown[begin..cursor].iter().enumerate() {
                        let at = begin + at;
                        let entry = &entries[flat];
                        let highlighted = active_at == Some(at) && !entry.disabled;
                        let row = entry_row(entry, highlighted, fade_on_mount, k);
                        items = items.child(rows.bind(row, flat, at, shown.len()));
                    }
                    let heading =
                        heading.unwrap_or_else(|| say(label.clone(), weight(XS, 600.0), k.text_subtle).a11y_hidden());
                    let group =
                        col().key(group_key).w_full().gap(8.0).role("group").label(label).child(heading).child(items);
                    children.push(group);
                }
            }
            let listbox = col().key(listbox_key).role("listbox").label("Results").w_full().gap(12.0).children(children);
            if shown.is_empty() {
                let content = empty_content.unwrap_or_else(|| say(empty_text, MD, k.text_subtle).a11y_hidden());
                let empty = col().w_full().padding(32.0).items_center().child(content);
                col().w_full().child(listbox).child(el().role("status").w_full().child(empty))
            } else {
                col().w_full().child(listbox)
            }
        };
        let list = col()
            .key(list_key.clone())
            .w_full()
            .shrink()
            .min_h(0.0)
            .px(8.0)
            .py(8.0)
            .fill(k.base)
            .corners([0.0, 0.0, 8.0, 8.0])
            .scroll(ScrollSpec::default())
            .scroll_margin(8.0)
            .child(list);
        let list = ringed(list, 1.0, k.hairline, &[]).focusable(true).no_focus_ring();
        // The list lies over the footer, which would hide the lower side of its ring.
        let list = col()
            .key(format!("{list_key}-wrap"))
            .w_full()
            .shrink()
            .min_h(0.0)
            .paint_order(1)
            .child(list)
            .child(browser_outline_for(&list_key, [0.0, 0.0, 8.0, 8.0], false, k));

        let footer = footer.map(|content| {
            row()
                .w_full()
                .items_center()
                .justify_between()
                .px(16.0)
                .py(12.0)
                .fill(k.elevated)
                .corners([0.0, 0.0, 8.0, 8.0])
                .child(content)
        });
        col()
            .w_full()
            .shrink()
            .min_h(0.0)
            .radius(8.0)
            .clip_rounded(8.0)
            .fill(k.elevated)
            .child(still(header))
            .child(still(list))
            .children(footer.map(still))
    }
}

fn mount_dialog(
    key: String,
    content: Option<El>,
    close: Option<TxHandler>,
    focus_return: Option<String>,
    complete: Option<On<bool>>,
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let curve = Curve::tween_proportional(POPUP, EASE);
    let mut host = col().key(format!("{key}-layer")).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).items_center();
    if let Some(done) = settled(&key, content.is_some(), curve, curve, complete.as_ref()) {
        host = host.child(done);
    }
    let open = content.is_some();
    let away = Curve::tween_proportional(0.18, Easing::Steps(1, StepPosition::End));
    let cover = el()
        .key(format!("{key}-cover"))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .role("none")
        .modal_exempt(true)
        .preserve_focus_on_press(true)
        .animated_changes()
        .offset(if open { 0.0 } else { -100_000.0 }, 0.0)
        .offset_motion(if open { Anim::INSTANT } else { away });
    // While open, the press goes to the panel's outside-press handler, so the cover takes no press.
    let cover = if open { cover } else { cover.on_press(TxHandler::any(|tx| tx.live_only())) };
    host = host.child(cover);
    if let Some(content) = content {
        let scrim = recolor(
            el().key(format!("{key}-scrim"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(k.overlay)
                .opacity(0.8)
                .a11y_hidden()
                .animated_changes()
                .transition(Transition::opacity())
                .transition_motion(curve, curve),
            Property::Fill,
            k.overlay,
            Curve::tween_proportional(0.15, EASE),
        );
        let mut panel = content
            .animated_changes()
            .frame_motion(Anim::INSTANT)
            .key(format!("{key}-dialog"))
            .role("dialog")
            .label("Command palette")
            .transition(Transition::scale(0.9))
            .transition_motion(curve, curve);
        panel = match close {
            Some(close) => panel.modal_handler(true, close),
            None => panel.modal_trap(),
        };
        if let Some(trigger) = focus_return {
            panel = panel.focus_return(trigger);
        }
        host = host.child(scrim);
        host = host.child(el().w_full().h_frac(0.1));
        host = host.child(panel);
    } else {
        host = host.child(el().w_full().h_frac(0.1));
    }
    layer.push(host);
}

/// A modal dialog that can hold a command palette panel or any other view.
///
/// ```
/// # use kumo_rune::{CommandPaletteDialog, Theme};
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = CommandPaletteDialog::new("search", false).build(k, &mut layer);
/// ```
pub struct CommandPaletteDialog {
    key: String,
    open: bool,
    content: Option<El>,
    close: Option<TxHandler>,
    focus_return: Option<String>,
    on_open_change_complete: Option<On<bool>>,
}

impl CommandPaletteDialog {
    /// Starts a dialog for `key` that is open when `open` is true and has no content.
    pub fn new(key: impl Into<String>, open: bool) -> CommandPaletteDialog {
        CommandPaletteDialog {
            key: key.into(),
            open,
            content: None,
            close: None,
            focus_return: None,
            on_open_change_complete: None,
        }
    }

    /// The content inside the dialog's card surface, such as a panel or another view.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self
    }

    /// Runs on Escape and on a press outside.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    /// Returns focus to this keyed element when the dialog closes.
    pub fn final_focus(mut self, key: impl Into<String>) -> Self {
        self.focus_return = Some(key.into());
        self
    }

    /// Runs with `true` when the opening motion ends, and with `false` when the closing motion ends.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change_complete = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) {
        let popup = self.open.then(|| {
            let content = still(self.content.unwrap_or_else(col));
            // The clip would cut off the ring, so the ring is on an element around it.
            let clip = col().w_full().shrink().min_h(0.0).radius(8.0).clip_rounded(8.0).fill(k.base).child(content);
            let card = col().w_full().max_w(672.0).max_h_frac(0.6).shrink().radius(8.0).child(clip);
            ringed(card, 1.0, k.line, SHADOW_XS)
        });
        mount_dialog(self.key, popup, self.close, self.focus_return, self.on_open_change_complete, k, layer);
    }
}

/// A window-wide search for commands and pages. Open it with [`SuggestState::open`].
///
/// The app keeps `SuggestState` between frames: it holds the query, the open flag and the highlighted row.
///
/// ```
/// # use kumo_rune::{CommandPalette, SuggestState, Theme, icons};
/// struct App { palette: SuggestState, picked: Option<String> }
/// let app = App { palette: SuggestState::new(""), picked: None };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let palette = CommandPalette::new("search", &app.palette, |s: &mut App| &mut s.palette)
///     .placeholder("Type a command or search...")
///     .group("Pages")
///     .item(Some((&icons::HOUSE).into()), "Home", |s: &mut App| s.picked = Some("Home".to_owned()));
/// palette.build(k, &mut layer);
/// # let _ = app.picked;
/// ```
pub struct CommandPalette<'a> {
    panel: CommandPalettePanel<'a>,
    close: Option<TxHandler>,
    on_open_change_complete: Option<On<bool>>,
}

impl<'a> CommandPalette<'a> {
    /// Starts a palette that closes its state on Escape or a press outside. It draws only while `state` is open.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &'a SuggestState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut SuggestState + 'static,
    ) -> CommandPalette<'a> {
        let access = lens(access);
        let close = {
            let access = Rc::clone(&access);
            TxHandler::from_erased(move |mut s, _| access(s.reborrow()).close())
        };
        CommandPalette {
            panel: CommandPalettePanel::with_access(key.into(), state, access),
            close: Some(close),
            on_open_change_complete: None,
        }
    }

    /// The placeholder text in the search field. "Type a command or search..." by default.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.panel = self.panel.placeholder(text);
        self
    }

    /// The text that shows when nothing matches. "No results found" by default.
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.panel = self.panel.empty(text);
        self
    }

    /// Your own element in place of the empty message.
    pub fn empty_content(mut self, e: El) -> Self {
        self.panel = self.panel.empty_content(e);
        self
    }

    /// Shows a spinner instead of the rows.
    pub fn loading(mut self, loading: bool) -> Self {
        self.panel = self.panel.loading(loading);
        self
    }

    /// Your own element in place of the spinner.
    pub fn loading_content(mut self, e: El) -> Self {
        self.panel = self.panel.loading_content(e);
        self
    }

    /// Replaces the search icon at the start of the field.
    pub fn leading(mut self, e: El) -> Self {
        self.panel = self.panel.leading(e);
        self
    }

    /// An element after the field.
    pub fn trailing(mut self, e: El) -> Self {
        self.panel = self.panel.trailing(e);
        self
    }

    /// The footer under the list.
    pub fn footer(mut self, content: El) -> Self {
        self.panel = self.panel.footer(content);
        self
    }

    /// Your own element as the list's body. See [`CommandPalettePanel::list_content`].
    pub fn list_content(mut self, content: El) -> Self {
        self.panel = self.panel.list_content(content);
        self
    }

    /// Starts a group. The items after it belong to it.
    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.panel = self.panel.group(label);
        self
    }

    /// Starts a group with your own heading element. See [`CommandPalettePanel::group_content`].
    pub fn group_content(mut self, label: impl Into<String>, content: El) -> Self {
        self.panel = self.panel.group_content(label, content);
        self
    }

    /// Adds an item that runs `press` when someone chooses it.
    pub fn item<M>(
        mut self,
        icon: Option<IconSource>,
        label: impl Into<String>,
        press: impl IntoPressHandler<M>,
    ) -> Self {
        self.panel = self.panel.item(icon, label, press);
        self
    }

    /// Adds an item with your own content. See [`CommandPalettePanel::item_content`].
    pub fn item_content<M>(mut self, label: impl Into<String>, content: El, press: impl IntoPressHandler<M>) -> Self {
        self.panel = self.panel.item_content(label, content, press);
        self
    }

    /// Makes the item added last disabled.
    pub fn item_disabled(mut self) -> Self {
        self.panel = self.panel.item_disabled();
        self
    }

    /// Adds a rich row with breadcrumbs, highlights and an icon.
    pub fn result_item(mut self, item: ResultItem) -> Self {
        self.panel = self.panel.result_item(item);
        self
    }

    /// Keeps only the items your function accepts for the trimmed query. Every item shows by default.
    pub fn filter(mut self, filter: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.panel = self.panel.filter(filter);
        self
    }

    /// Runs on Cmd+Enter or Ctrl+Enter with the index of the highlighted item.
    pub fn on_new_tab<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.panel = self.panel.on_new_tab(f);
        self
    }

    /// Runs when the highlighted item changes, or with `None` when nothing is highlighted.
    pub fn on_highlight<S: 'static>(mut self, f: impl Fn(&mut S, Option<usize>) + 'static) -> Self {
        self.panel = self.panel.on_highlight(f);
        self
    }

    /// Runs on Escape and on a press outside. The palette closes its state by default.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    /// Runs with `true` when the opening motion ends, and with `false` when the closing motion ends.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change_complete = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) {
        let key = self.panel.key.clone();
        let open = self.panel.state.open;
        // The clip of the panel would cut off the ring, so the ring is on an element around it.
        let panel = open.then(|| {
            let card = col().w_full().max_w(672.0).max_h_frac(0.6).shrink().radius(8.0).child(self.panel.build(k));
            ringed(card, 1.0, k.line, SHADOW_XS)
        });
        mount_dialog(key, panel, self.close, None, self.on_open_change_complete, k, layer);
    }
}
