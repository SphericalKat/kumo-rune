use std::rc::Rc;

use rune::{
    Color, Cursor, Curve, EditLens, El, HasPopup, IconSource, IntoPressHandler, Key, KeyEvent, KeyHandler, ScrollSpec,
    Span, TextStyle, Transition, TxHandler, col, el, row,
};
use rune_headless::{self as headless, Lens};

use crate::base::{EASE, FAST, On, POPUP, SHADOW_XS, fade, glyph, on, ringed, say};
use crate::input::bare;
use crate::loader::Loader;
use crate::suggest::SuggestState;
use crate::type_::{BASE, MD, SM, XS, weight};
use crate::ui::lens;
use crate::{Theme, icons};

/// A start and an end character index into a string, both included.
pub type HighlightRange = (usize, usize);

/// Text with the matching parts of a search drawn on a warning background.
pub struct HighlightedText {
    text: String,
    highlights: Vec<HighlightRange>,
    style: Option<TextStyle>,
    color: Option<Color>,
}

impl HighlightedText {
    pub fn new(text: impl Into<String>) -> HighlightedText {
        HighlightedText { text: text.into(), highlights: Vec::new(), style: None, color: None }
    }

    /// Matching ranges, with both ends included. Overlapping and touching ranges join.
    pub fn highlights(mut self, ranges: impl IntoIterator<Item = HighlightRange>) -> Self {
        self.highlights.extend(ranges);
        self
    }

    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let style = self.style.unwrap_or(BASE);
        let color = self.color.unwrap_or(k.text_default);
        let len = self.text.chars().count();
        let ranges: Vec<HighlightRange> = merge_highlights(self.highlights)
            .into_iter()
            .filter_map(|(start, end)| {
                let start = start.min(len);
                let end = end.saturating_add(1).min(len);
                (start < end).then_some((start, end))
            })
            .collect();
        if ranges.is_empty() {
            return say(self.text, style, color);
        }
        let spans: Vec<Span> = ranges
            .into_iter()
            .map(|(start, end)| {
                let start = char_to_byte(&self.text, start);
                let end = char_to_byte(&self.text, end);
                Span::new(start, end).bg(fade(k.warning, 0.5), 0.0)
            })
            .collect();
        say(self.text, style, color).spans(spans)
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

fn char_to_byte(text: &str, index: usize) -> usize {
    text.char_indices().nth(index).map_or(text.len(), |(byte, _)| byte)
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
    disabled: bool,
    press: Option<TxHandler>,
}

impl ResultItem {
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
            disabled: false,
            press: None,
        }
    }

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

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }
}

enum ItemBody {
    Simple { icon: Option<IconSource>, label: String },
    Result(ResultItem),
}

struct Entry {
    body: ItemBody,
    disabled: bool,
    press: Option<TxHandler>,
}

impl Entry {
    fn label(&self) -> &str {
        match &self.body {
            ItemBody::Simple { label, .. } => label,
            ItemBody::Result(item) => &item.title,
        }
    }
}

type Filter = Rc<dyn Fn(&str, &str) -> bool>;

fn shown_indices(entries: &[Entry], filter: Option<&Filter>, query: &str, loading: bool) -> Vec<usize> {
    if loading {
        return Vec::new();
    }
    (0..entries.len())
        .filter(|&i| filter.is_none_or(|filter| filter(entries[i].label(), query)))
        .collect()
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

fn row_key(key: &str, option: usize) -> String {
    format!("{key}-option-{option}")
}

fn item_motion() -> Curve {
    Curve::tween(FAST, EASE)
}

fn highlight_overlay(highlighted: bool, k: &Theme) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(8.0)
        .fill(k.fill)
        .animated_changes()
        .opacity(if highlighted { 1.0 } else { 0.0 })
        .opacity_motion(item_motion())
        .inert()
        .a11y_hidden()
}

struct RowContext {
    key: String,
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
            .key(row_key(&self.key, flat))
            .role("option")
            .label(label)
            .position_in_set(at + 1, count)
            .preserve_focus_on_press(true);
        if disabled {
            e = e.disabled(true);
        }
        if !disabled {
            let (state, entries, shown, highlight) = (
                Rc::clone(&self.state),
                Rc::clone(&self.entries),
                Rc::clone(&self.shown),
                self.on_highlight.clone(),
            );
            e = e.on_hover_handler(TxHandler::from_erased(move |mut s, tx| {
                let changed = {
                    let st = state(s.reborrow());
                    if active_position(st.active, &shown, &entries) == Some(at) {
                        false
                    } else {
                        st.active = Some(at);
                        true
                    }
                };
                if changed {
                    if let Some(cb) = &highlight {
                        cb(Some(flat)).call(s, tx);
                    }
                }
            }));
        }
        if let Some(press) = self.entries[flat].press.clone().filter(|_| !disabled) {
            e = e.on_press(TxHandler::from_erased(move |s, tx| press.call(s, tx)));
        }
        e
    }
}

fn simple_row(icon: Option<&IconSource>, label: &str, highlighted: bool, k: &Theme) -> El {
    let mut body = row().w_full().items_center().gap(12.0);
    if let Some(icon) = icon {
        body = body.child(glyph(icon.clone(), 16.0, k.text_subtle));
    }
    body = body.child(say(label.to_owned(), BASE, k.text_default).a11y_hidden());
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .px(8.0)
        .py(6.0)
        .radius(8.0)
        .cursor(Cursor::Pointer)
        .child(highlight_overlay(highlighted, k))
        .child(body)
}

fn result_row(item: &ResultItem, highlighted: bool, k: &Theme) -> El {
    let shown_highlight = highlighted && !item.non_interactive;
    let cursor = if item.non_interactive { Cursor::Default } else { Cursor::Pointer };
    let mut content = row().w_full().items_center().gap(12.0).px(8.0).py(6.0).radius(8.0).cursor(cursor);
    if !item.non_interactive {
        content = content.child(highlight_overlay(shown_highlight, k));
    }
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
    let title = HighlightedText::new(item.title.clone())
        .highlights(item.title_highlights.clone())
        .build(k)
        .a11y_hidden();
    line = line.child(title);
    if item.external {
        line = line.child(glyph(&icons::ARROW_SQUARE_OUT, 14.0, k.text_subtle));
    }
    if let Some(description) = &item.description {
        line = line
            .child(say("\u{2014}", MD, k.text_subtle).a11y_hidden())
            .child(say(description.clone(), SM, k.text_subtle).truncate().a11y_hidden());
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
    if item.disabled { content.layer_opacity(0.5) } else { content }
}

/// A command palette panel without the dialog around it, for swapping views in one dialog.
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
    groups: Vec<(String, usize)>,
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
            groups: Vec::new(),
            entries: Vec::new(),
            filter: None,
            on_new_tab: None,
            on_highlight: None,
            open: true,
        }
    }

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

    /// Starts a group. The items after it belong to it.
    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.groups.push((label.into(), self.entries.len()));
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

    /// Makes the item added last disabled.
    pub fn item_disabled(mut self) -> Self {
        if let Some(entry) = self.entries.last_mut() {
            entry.disabled = true;
        }
        self
    }

    /// Adds a rich row with breadcrumbs, highlights and an icon.
    pub fn result_item(mut self, item: ResultItem) -> Self {
        let (disabled, press) = (item.disabled, item.press.clone());
        self.entries.push(Entry { body: ItemBody::Result(item), disabled, press });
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

    /// The panel, with the dialog surface around it.
    pub fn build(self, k: &Theme) -> El {
        self.build_panel(k, true)
    }

    fn build_panel(self, k: &Theme, framed: bool) -> El {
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
            groups,
            entries,
            filter,
            on_new_tab,
            on_highlight,
            open,
        } = self;
        let entries: Rc<[Entry]> = entries.into();
        let query = state.edit.text.trim();
        let shown: Rc<[usize]> = shown_indices(&entries, filter.as_ref(), query, loading).into();
        let active_at = active_position(state.active, &shown, &entries);
        let list_key = format!("{key}-list");
        let listbox_key = format!("{key}-listbox");
        let field_key = format!("{key}-field");

        let edit = Rc::clone(&access);
        let typed = (Rc::clone(&access), Rc::clone(&entries), filter.clone(), loading, on_highlight.clone());
        let keys = (
            key.clone(),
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
                let (state, entries, filter, loading, highlight) = (
                    Rc::clone(&typed.0),
                    Rc::clone(&typed.1),
                    typed.2.clone(),
                    typed.3,
                    typed.4.clone(),
                );
                let flat = {
                    let st = state(s.reborrow());
                    st.active = Some(0);
                    let shown = shown_indices(&entries, filter.as_ref(), st.edit.text.trim(), loading);
                    active_position(st.active, &shown, &entries).map(|at| shown[at])
                };
                if let Some(cb) = &highlight {
                    cb(flat).call(s, tx);
                }
            }))
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                let (key, list_key, state, entries, filter, loading, open, new_tab, highlight) = (
                    keys.0.clone(),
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
                            if !entry.disabled {
                                if let Some(press) = &entry.press {
                                    press.call(s, tx);
                                }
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
                        if ev.mods.cmd || ev.mods.ctrl {
                            if let Some(new_tab) = &new_tab {
                                new_tab(flat).call(s, tx);
                                return true;
                            }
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
                        {
                            let st = state(s.reborrow());
                            st.active = Some(next);
                        }
                        let flat = shown[next];
                        if let Some(cb) = &highlight {
                            cb(Some(flat)).call(s.reborrow(), tx);
                        }
                        tx.scroll_into_view_in(list_key.clone(), row_key(&key, flat));
                        true
                    }
                    _ => false,
                }
            }));
        let field = match active_at {
            Some(at) if open => field.active_descendant(row_key(&key, shown[at])),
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

        let rows = RowContext {
            key: key.clone(),
            state: Rc::clone(&access),
            entries: Rc::clone(&entries),
            shown: Rc::clone(&shown),
            on_highlight,
        };
        let list: El = if loading {
            let content = loading_content.unwrap_or_else(|| Loader::new().build(k));
            row().w_full().items_center().justify_center().padding(32.0).child(content)
        } else {
            let mut children: Vec<El> = Vec::new();
            let starts: Vec<usize> = groups.iter().map(|group| group.1).chain([entries.len()]).collect();
            let ungrouped = (0usize, String::new(), starts.first().copied().unwrap_or(entries.len()));
            let labelled = groups
                .iter()
                .enumerate()
                .map(|(i, (label, start))| (*start, label.clone(), starts[i + 1]));
            for (start, label, end) in std::iter::once(ungrouped).chain(labelled) {
                let positions: Vec<usize> = (0..shown.len())
                    .filter(|&at| (start..end).contains(&shown[at]))
                    .collect();
                if positions.is_empty() {
                    continue;
                }
                if label.is_empty() {
                    for at in positions {
                        let flat = shown[at];
                        let entry = &entries[flat];
                        let highlighted = active_at == Some(at) && !entry.disabled;
                        let row = match &entry.body {
                            ItemBody::Simple { icon, label } => {
                                simple_row(icon.as_ref(), label, highlighted, k)
                            }
                            ItemBody::Result(item) => result_row(item, highlighted, k),
                        };
                        children.push(rows.bind(row, flat, at, shown.len()));
                    }
                } else {
                    let group_key = format!("{key}-group-{start}");
                    let mut items = col().w_full().gap(2.0);
                    for at in positions {
                        let flat = shown[at];
                        let entry = &entries[flat];
                        let highlighted = active_at == Some(at) && !entry.disabled;
                        let row = match &entry.body {
                            ItemBody::Simple { icon, label } => {
                                simple_row(icon.as_ref(), label, highlighted, k)
                            }
                            ItemBody::Result(item) => result_row(item, highlighted, k),
                        };
                        items = items.child(rows.bind(row, flat, at, shown.len()));
                    }
                    let heading = say(label.clone(), weight(XS, 600.0), k.text_subtle).px(8.0).pt(4.0).a11y_hidden();
                    let group = col()
                        .key(group_key)
                        .w_full()
                        .gap(8.0)
                        .role("group")
                        .label(label)
                        .child(heading)
                        .child(items);
                    children.push(group);
                }
            }
            let listbox = col()
                .key(listbox_key)
                .role("listbox")
                .label("Results")
                .w_full()
                .gap(12.0)
                .children(children);
            if shown.is_empty() {
                let content = empty_content.unwrap_or_else(|| say(empty_text, MD, k.text_subtle).a11y_hidden());
                let empty = col().w_full().padding(32.0).items_center().child(content);
                col().w_full().child(listbox).child(el().role("status").w_full().child(empty))
            } else {
                col().w_full().child(listbox)
            }
        };
        let list = col()
            .key(list_key)
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .px(8.0)
            .py(8.0)
            .fill(k.base)
            .corners([0.0, 0.0, 8.0, 8.0])
            .scroll(ScrollSpec::default())
            .scroll_margin(8.0)
            .child(list);
        let list = ringed(list, 1.0, k.hairline, &[]);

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
        let mut panel = col()
            .w_full()
            .max_h_frac(0.6)
            .radius(8.0)
            .clip_rounded(8.0)
            .fill(k.elevated)
            .child(header)
            .child(list)
            .children(footer);
        if framed {
            panel = ringed(panel.max_w(672.0), 1.0, k.line, SHADOW_XS);
        }
        panel
    }
}

fn mount_dialog(
    key: String,
    content: El,
    close: Option<TxHandler>,
    focus_return: Option<String>,
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let curve = Curve::tween(POPUP, EASE);
    let from = Transition::scale(0.9).combined(Transition::opacity());
    let scrim = el().fill(fade(k.overlay, 0.8)).transition(Transition::opacity()).transition_motion(curve, curve);
    let mut dialog = headless::Dialog::new(key).label("Command palette").open(true);
    if let Some(close) = close {
        dialog = dialog.on_close_handler(close);
    }
    if let Some(trigger) = focus_return {
        dialog = dialog.focus_return(trigger);
    }
    let content = content.transition(from).transition_motion(curve, curve);
    let place = col().items_center().child(el().w_full().h_frac(0.1)).child(content);
    dialog.scrim(scrim).layer_box(place).build(layer);
}

/// A modal dialog that can hold a command palette panel or any other view.
pub struct CommandPaletteDialog {
    key: String,
    open: bool,
    content: Option<El>,
    surface: bool,
    close: Option<TxHandler>,
    focus_return: Option<String>,
}

impl CommandPaletteDialog {
    pub fn new(key: impl Into<String>, open: bool) -> CommandPaletteDialog {
        CommandPaletteDialog {
            key: key.into(),
            open,
            content: None,
            surface: false,
            close: None,
            focus_return: None,
        }
    }

    /// Your own content. It gets the dialog's card surface.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self.surface = false;
        self
    }

    /// A panel built by [`CommandPalettePanel::build`], which already has its surface.
    pub fn panel(mut self, e: El) -> Self {
        self.content = Some(e);
        self.surface = true;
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

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) {
        if !self.open {
            return;
        }
        let raw = self.content.unwrap_or_else(col);
        let popup = if self.surface {
            raw
        } else {
            let card = col().w_full().max_w(672.0).radius(8.0).clip_rounded(8.0).fill(k.base).child(raw);
            ringed(card, 1.0, k.line, SHADOW_XS)
        };
        mount_dialog(self.key, popup, self.close, self.focus_return, k, layer);
    }
}

/// A window-wide search for commands and pages. Open it with [`SuggestState::open`].
pub struct CommandPalette<'a> {
    panel: CommandPalettePanel<'a>,
    close: Option<TxHandler>,
}

impl<'a> CommandPalette<'a> {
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
        CommandPalette { panel: CommandPalettePanel::with_access(key.into(), state, access), close: Some(close) }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.panel = self.panel.placeholder(text);
        self
    }

    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.panel = self.panel.empty(text);
        self
    }

    pub fn empty_content(mut self, e: El) -> Self {
        self.panel = self.panel.empty_content(e);
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.panel = self.panel.loading(loading);
        self
    }

    pub fn loading_content(mut self, e: El) -> Self {
        self.panel = self.panel.loading_content(e);
        self
    }

    pub fn leading(mut self, e: El) -> Self {
        self.panel = self.panel.leading(e);
        self
    }

    pub fn trailing(mut self, e: El) -> Self {
        self.panel = self.panel.trailing(e);
        self
    }

    pub fn footer(mut self, content: El) -> Self {
        self.panel = self.panel.footer(content);
        self
    }

    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.panel = self.panel.group(label);
        self
    }

    pub fn item<M>(mut self, icon: Option<IconSource>, label: impl Into<String>, press: impl IntoPressHandler<M>) -> Self {
        self.panel = self.panel.item(icon, label, press);
        self
    }

    pub fn item_disabled(mut self) -> Self {
        self.panel = self.panel.item_disabled();
        self
    }

    pub fn result_item(mut self, item: ResultItem) -> Self {
        self.panel = self.panel.result_item(item);
        self
    }

    pub fn filter(mut self, filter: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.panel = self.panel.filter(filter);
        self
    }

    pub fn on_new_tab<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.panel = self.panel.on_new_tab(f);
        self
    }

    pub fn on_highlight<S: 'static>(mut self, f: impl Fn(&mut S, Option<usize>) + 'static) -> Self {
        self.panel = self.panel.on_highlight(f);
        self
    }

    /// Runs on Escape and on a press outside. The palette closes its state by default.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) {
        if !self.panel.state.open {
            return;
        }
        let key = self.panel.key.clone();
        let panel = self.panel.build_panel(k, true);
        mount_dialog(key, panel, self.close, None, k, layer);
    }
}
