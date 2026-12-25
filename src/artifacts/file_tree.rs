//! The FileTree component and the phone file sheet.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use rune::{
    BoolHandler, Color, Current, Cursor, Curve, El, Icon, Key, KeyEvent, KeyHandler, LayoutHandler, ScrollSpec,
    StateAccess, TextStyle, Tx, TxHandler, col, el, row,
};
use rune_headless::{self as headless, Lens};

use super::types::{TreeEntry, TreeEntryType};
use crate::base::{EASE, FAST, On, glyph, on, say};
use crate::type_::{SM, XS, weight};
use crate::ui::lens;
use crate::{Theme, icons};

const OVERSCAN: usize = 6;
const INSET: f32 = 6.0;

/// A folder of the tree, with its entries. The root folder is `""`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileTreeIndex {
    folders: BTreeMap<String, Vec<TreeEntry>>,
}

impl FileTreeIndex {
    pub fn new() -> FileTreeIndex {
        FileTreeIndex::default()
    }

    /// Sets the entries of `folder`, replacing what was there.
    pub fn set(&mut self, folder: impl Into<String>, entries: Vec<TreeEntry>) {
        self.folders.insert(folder.into(), entries);
    }

    pub fn entries(&self, folder: &str) -> Option<&[TreeEntry]> {
        self.folders.get(folder).map(Vec::as_slice)
    }

    pub fn contains(&self, folder: &str) -> bool {
        self.folders.contains_key(folder)
    }

    pub fn len(&self) -> usize {
        self.folders.len()
    }

    pub fn is_empty(&self) -> bool {
        self.folders.is_empty()
    }
}

/// Builds the folder map of a tree. A trailing slash makes an empty folder.
///
/// Duplicate paths count once.
pub fn index_file_tree(paths: &[String]) -> FileTreeIndex {
    let mut folders: FileTreeIndex = FileTreeIndex::new();
    folders.set("", Vec::new());
    let mut seen = HashSet::new();
    for path in paths {
        if !seen.insert(path.as_str()) {
            continue;
        }
        let mut parts: Vec<&str> = path.split('/').collect();
        let name = parts.pop().unwrap_or("");
        let mut base = String::new();
        for part in parts {
            if part.is_empty() {
                continue;
            }
            let next = if base.is_empty() { part.to_owned() } else { format!("{base}/{part}") };
            if !folders.contains(&next) {
                folders.folders.entry(base.clone()).or_default().push(TreeEntry {
                    name: part.to_owned(),
                    kind: TreeEntryType::Tree,
                    ..TreeEntry::default()
                });
                folders.set(next.clone(), Vec::new());
            }
            base = next;
        }
        if !name.is_empty() {
            folders.folders.entry(base).or_default().push(TreeEntry {
                name: name.to_owned(),
                kind: TreeEntryType::Blob,
                ..TreeEntry::default()
            });
        }
    }
    folders
}

/// Every parent folder of `path`, outermost first.
pub fn parents(path: &str) -> Vec<String> {
    path.match_indices('/').map(|(at, _)| path[..at].to_owned()).collect()
}

/// One entry of a sorted folder: its name and whether it opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortedEntry {
    pub name: String,
    pub directory: bool,
}

/// Folders with their entries sorted: folders first, then numeric-aware name order.
#[derive(Clone, Debug, Default)]
pub struct SortedIndex {
    folders: BTreeMap<String, Vec<SortedEntry>>,
}

impl SortedIndex {
    pub fn entries(&self, folder: &str) -> Option<&[SortedEntry]> {
        self.folders.get(folder).map(Vec::as_slice)
    }

    /// Every folder path, including the root.
    pub fn keys(&self) -> Vec<String> {
        self.folders.keys().cloned().collect()
    }
}

/// Copies the folder arrays and sorts them. Gitlinks are hidden.
pub fn sort_directories(source: &FileTreeIndex) -> SortedIndex {
    let mut index = SortedIndex::default();
    for (path, entries) in &source.folders {
        let mut sorted: Vec<SortedEntry> = entries
            .iter()
            .filter(|entry| entry.kind != TreeEntryType::Gitlink)
            .map(|entry| SortedEntry { name: entry.name.clone(), directory: entry.kind == TreeEntryType::Tree })
            .collect();
        sorted.sort_by(|a, b| b.directory.cmp(&a.directory).then_with(|| compare_names(&a.name, &b.name)));
        index.folders.insert(path.clone(), sorted);
    }
    index
}

/// One row of the tree, as the view draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    /// Full slash-separated path, even for a compacted row.
    pub path: String,
    pub label: String,
    pub directory: bool,
    pub depth: usize,
    /// The row's parent row index, or `None` at the root.
    pub parent: Option<usize>,
    /// 1-based position among siblings.
    pub position: usize,
    pub siblings: usize,
    pub expanded: bool,
    /// The first row index outside this subtree.
    pub end: usize,
}

/// The visible rows and where each path sits among them.
#[derive(Clone, Debug, Default)]
pub struct VisibleRows {
    pub rows: Vec<TreeRow>,
    pub positions: HashMap<String, usize>,
}

/// Lays out the open folders, compacting single-directory chains when the label fits.
pub fn visible_rows(
    index: &SortedIndex,
    open: &HashSet<String>,
    compact: bool,
    width: f32,
    measure: &dyn Fn(&str) -> f32,
) -> VisibleRows {
    let mut out = VisibleRows::default();
    visit(&mut out, index, open, compact, width, measure, "", 0, None);
    out
}

fn visit(
    out: &mut VisibleRows,
    index: &SortedIndex,
    open: &HashSet<String>,
    compact: bool,
    width: f32,
    measure: &dyn Fn(&str) -> f32,
    base: &str,
    depth: usize,
    parent: Option<usize>,
) {
    let Some(children) = index.entries(base) else {
        return;
    };
    for (i, entry) in children.iter().enumerate() {
        let mut path = if base.is_empty() { entry.name.clone() } else { format!("{base}/{}", entry.name) };
        let mut label = entry.name.clone();
        let position = out.rows.len();
        out.positions.insert(path.clone(), position);
        // Only compact known single-directory chains. A width break gives the next segment its own row.
        if compact && entry.directory {
            let available = width - 68.0 - (depth as f32 * 12.0).min(84.0);
            loop {
                let Some(next) = index.entries(&path) else { break };
                if next.len() != 1 || !next[0].directory {
                    break;
                }
                let combined = format!("{label}/{}", next[0].name);
                if measure(&combined) > available {
                    break;
                }
                label = combined;
                path = format!("{path}/{}", next[0].name);
                out.positions.insert(path.clone(), position);
            }
        }
        let expanded = entry.directory && open.contains(&path);
        out.rows.push(TreeRow {
            path: path.clone(),
            label,
            directory: entry.directory,
            depth,
            parent,
            position: i + 1,
            siblings: children.len(),
            expanded,
            end: position + 1,
        });
        if expanded {
            visit(out, index, open, compact, width, measure, &path, depth + 1, Some(position));
        }
        out.rows[position].end = out.rows.len();
    }
}

/// A numeric-aware name order: letters compare without case first, then lowercase before uppercase.
fn compare_names(a: &str, b: &str) -> std::cmp::Ordering {
    let (a, b) = (a.chars().collect::<Vec<_>>(), b.chars().collect::<Vec<_>>());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        let (ca, cb) = (a[i], b[j]);
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let (mut ei, mut ej) = (i, j);
            while ei < a.len() && a[ei].is_ascii_digit() {
                ei += 1;
            }
            while ej < b.len() && b[ej].is_ascii_digit() {
                ej += 1;
            }
            let da = &a[i..ei];
            let db = &b[j..ej];
            let sa: String = da.iter().collect::<String>().trim_start_matches('0').to_owned();
            let sb: String = db.iter().collect::<String>().trim_start_matches('0').to_owned();
            match sa.len().cmp(&sb.len()).then_with(|| sa.cmp(&sb)) {
                std::cmp::Ordering::Equal => {
                    i = ei;
                    j = ej;
                    continue;
                }
                order => return order,
            }
        }
        let (la, lb) = (primary(ca), primary(cb));
        if la != lb {
            return la.cmp(&lb);
        }
        i += 1;
        j += 1;
    }
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Equal => {
            // Same letters: lowercase comes before uppercase.
            for (ca, cb) in a.iter().zip(&b) {
                if ca != cb {
                    return if ca.is_lowercase() { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
                }
            }
            std::cmp::Ordering::Equal
        }
        order => order,
    }
}

/// The order of one character when case is ignored.
fn primary(c: char) -> (u8, u32) {
    match c {
        '_' => (0, 0),
        '-' => (0, 1),
        '.' => (0, 2),
        ' ' => (0, 3),
        c if c.is_ascii_digit() => (1, c as u32),
        c if c.is_alphabetic() => (2, c.to_lowercase().next().unwrap_or(c) as u32),
        c => (0, 100 + c as u32),
    }
}

/// How tall a row is and which text style its label uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileTreeDensity {
    /// 24-point rows with 12-point text.
    Compact,
    /// 28-point rows with 13-point text.
    #[default]
    Default,
    /// 36-point rows with 13-point text.
    Relaxed,
}

/// The default density.
pub const KUMO_FILE_TREE_DEFAULT_VARIANTS: FileTreeDensity = FileTreeDensity::Default;

impl FileTreeDensity {
    /// The row height in points: 24, 28 or 36.
    pub const fn height(self) -> f32 {
        match self {
            FileTreeDensity::Compact => 24.0,
            FileTreeDensity::Default => 28.0,
            FileTreeDensity::Relaxed => 36.0,
        }
    }

    /// The label style: 12-point text for compact, 13-point text otherwise.
    pub const fn style(self) -> TextStyle {
        match self {
            FileTreeDensity::Compact => XS,
            FileTreeDensity::Default | FileTreeDensity::Relaxed => SM,
        }
    }
}

/// The label and icon callbacks read this for one row.
#[derive(Clone, Debug)]
pub struct FileTreeItem {
    /// Full slash-separated path, even for a compacted row.
    pub path: String,
    pub label: String,
    pub directory: bool,
    pub expanded: bool,
}

impl From<&TreeRow> for FileTreeItem {
    fn from(row: &TreeRow) -> FileTreeItem {
        FileTreeItem {
            path: row.path.clone(),
            label: row.label.clone(),
            directory: row.directory,
            expanded: row.expanded,
        }
    }
}

/// What the tree remembers between frames: open folders, focus, scroll and the last typed letters.
///
/// Keep one in your state and pass it to [`FileTree::new`]. [`FileTreeState::reveal`] is the tree's handle:
/// it opens the folder's ancestors, scrolls to the row and focuses it without selecting it.
#[derive(Clone, Debug)]
pub struct FileTreeState {
    open: HashSet<String>,
    selected: Option<String>,
    cursor: Option<String>,
    scroll: f32,
    width: f32,
    height: f32,
    request: Option<Reveal>,
    typed_text: String,
    typed_at: f64,
    last_target: String,
    initialized: bool,
    reported_expanded: Option<Vec<String>>,
}

#[derive(Clone, Debug)]
struct Reveal {
    path: String,
    focus: bool,
}

impl Default for FileTreeState {
    fn default() -> FileTreeState {
        FileTreeState {
            open: HashSet::new(),
            selected: None,
            cursor: None,
            scroll: 0.0,
            width: 256.0,
            height: 320.0,
            request: None,
            typed_text: String::new(),
            typed_at: 0.0,
            last_target: String::new(),
            initialized: false,
            reported_expanded: None,
        }
    }
}

impl FileTreeState {
    pub fn new() -> FileTreeState {
        FileTreeState::default()
    }

    /// Opens the folder's ancestors, scrolls to `path` and focuses its row without selecting it.
    pub fn reveal(&mut self, path: &str) {
        let path = path.trim_end_matches('/');
        for parent in parents(path) {
            self.open.insert(parent);
        }
        self.request = Some(Reveal { path: path.to_owned(), focus: true });
    }

    /// The folders open now, outermost first.
    pub fn expanded(&self) -> Vec<String> {
        let mut open: Vec<String> = self.open.iter().cloned().collect();
        open.sort();
        open
    }

    /// The path of the focused row, if any.
    pub fn cursor(&self) -> Option<&str> {
        self.cursor.as_deref()
    }

    /// The scroll offset in points.
    pub fn scroll(&self) -> f32 {
        self.scroll
    }
}

/// Paths to show: a list, or a shared folder map for lazy folders.
#[derive(Clone, Debug)]
pub enum FileTreePaths {
    List(Vec<String>),
    Index(FileTreeIndex),
}

impl From<Vec<String>> for FileTreePaths {
    fn from(paths: Vec<String>) -> FileTreePaths {
        FileTreePaths::List(paths)
    }
}

impl From<Vec<&str>> for FileTreePaths {
    fn from(paths: Vec<&str>) -> FileTreePaths {
        FileTreePaths::List(paths.into_iter().map(str::to_owned).collect())
    }
}

impl From<&[&str]> for FileTreePaths {
    fn from(paths: &[&str]) -> FileTreePaths {
        FileTreePaths::List(paths.iter().map(|path| (*path).to_owned()).collect())
    }
}

impl From<FileTreeIndex> for FileTreePaths {
    fn from(index: FileTreeIndex) -> FileTreePaths {
        FileTreePaths::Index(index)
    }
}

type Render = Rc<dyn Fn(&FileTreeItem) -> Option<El>>;

/// A virtualized, single-selection file browser. Constrain its height to make it scroll.
///
/// `access` reaches the [`FileTreeState`] in your state, as other components do:
///
/// ```
/// # use kumo_rune::{FileTree, FileTreeState, Theme};
/// # use rune::El;
/// # struct App { tree: FileTreeState }
/// # fn view(s: &App, k: &Theme) -> El {
/// FileTree::new("files", &s.tree, |s: &mut App| &mut s.tree)
///     .paths(["README.md", "src/app.ts"])
///     .compact_folders(true)
///     .sticky_folders(true)
///     .height(256.0)
///     .build(k)
/// # }
/// ```
pub struct FileTree<'a> {
    key: String,
    state: &'a FileTreeState,
    access: Lens<FileTreeState>,
    paths: FileTreePaths,
    selected: Option<Option<String>>,
    directory_path: Option<String>,
    select: Option<On<String>>,
    expanded_change: Option<On<Vec<String>>>,
    default_expand_all: bool,
    compact_folders: bool,
    sticky_folders: bool,
    density: FileTreeDensity,
    render_icon: Option<Render>,
    render_label: Option<Render>,
    render_trailing: Option<Render>,
    label: String,
    height: Option<f32>,
}

impl<'a> FileTree<'a> {
    /// `key` must be unique in the window. Screen readers read `label`; the default is "Files".
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &'a FileTreeState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut FileTreeState + 'static,
    ) -> FileTree<'a> {
        FileTree {
            key: key.into(),
            state,
            access: lens(access),
            paths: FileTreePaths::List(Vec::new()),
            selected: None,
            directory_path: None,
            select: None,
            expanded_change: None,
            default_expand_all: false,
            compact_folders: false,
            sticky_folders: false,
            density: KUMO_FILE_TREE_DEFAULT_VARIANTS,
            render_icon: None,
            render_label: None,
            render_trailing: None,
            label: "Files".into(),
            height: None,
        }
    }

    /// Repository-relative paths. Append a slash for an empty folder. A [`FileTreeIndex`] adds lazy folders.
    pub fn paths(mut self, paths: impl Into<FileTreePaths>) -> Self {
        self.paths = paths.into();
        self
    }

    /// The active file. Without this call the tree keeps its own selection.
    pub fn selected(mut self, path: impl Into<String>) -> Self {
        self.selected = Some(Some(path.into()));
        self
    }

    /// No active file, overriding any selection the tree kept itself.
    pub fn no_selection(mut self) -> Self {
        self.selected = Some(None);
        self
    }

    /// The folder to open when no file is selected.
    pub fn directory(mut self, path: impl Into<String>) -> Self {
        self.directory_path = Some(path.into());
        self
    }

    /// Runs on activation, never just for moving focus.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.select = Some(on(f));
        self
    }

    /// Runs with the visible expanded folders, including ancestors opened during reveal.
    pub fn on_expanded_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<String>) + 'static) -> Self {
        self.expanded_change = Some(on(f));
        self
    }

    /// Starts with every known folder open.
    pub fn default_expand_all(mut self, on: bool) -> Self {
        self.default_expand_all = on;
        self
    }

    /// Combines chains of folders as space allows.
    pub fn compact_folders(mut self, on: bool) -> Self {
        self.compact_folders = on;
        self
    }

    /// Keeps up to two ancestor folders visible as the user scrolls.
    pub fn sticky_folders(mut self, on: bool) -> Self {
        self.sticky_folders = on;
        self
    }

    pub fn density(mut self, density: FileTreeDensity) -> Self {
        self.density = density;
        self
    }

    /// Overrides the default file and folder icons. Return `None` for the default.
    pub fn render_icon(mut self, f: impl Fn(&FileTreeItem) -> Option<El> + 'static) -> Self {
        self.render_icon = Some(Rc::new(f));
        self
    }

    /// Overrides the label, for example to keep a long file name's extension.
    pub fn render_label(mut self, f: impl Fn(&FileTreeItem) -> Option<El> + 'static) -> Self {
        self.render_label = Some(Rc::new(f));
        self
    }

    /// Adds content at the right end of a row, such as diff stats.
    pub fn render_trailing(mut self, f: impl Fn(&FileTreeItem) -> Option<El> + 'static) -> Self {
        self.render_trailing = Some(Rc::new(f));
        self
    }

    /// The accessible tree name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Constrains the tree's height. Without this call it fills its parent.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let state = self.state;
        let source = match &self.paths {
            FileTreePaths::List(paths) => index_file_tree(paths),
            FileTreePaths::Index(index) => index.clone(),
        };
        let sorted = Rc::new(sort_directories(&source));
        let selected = match &self.selected {
            Some(fixed) => fixed.clone(),
            None => state.selected.clone(),
        };
        let target = match &selected {
            Some(path) if !path.is_empty() => path.clone(),
            _ => match &self.directory_path {
                Some(path) if !path.is_empty() => format!("{path}/"),
                _ => String::new(),
            },
        };
        let mut open = state.open.clone();
        if !state.initialized {
            if self.default_expand_all {
                open.extend(sorted.keys());
            } else {
                open.extend(parents(&target));
            }
        }
        let target_changed = target != state.last_target;
        if target_changed && !target.is_empty() {
            open.extend(parents(&target));
        }
        let request = state.request.clone().or_else(|| {
            (target_changed && !target.is_empty()).then(|| Reveal {
                path: target.trim_end_matches('/').to_owned(),
                focus: false,
            })
        });
        if let Some(reveal) = &request {
            open.extend(parents(&reveal.path));
        }
        let width = state.width;
        let height = state.height;
        let density = self.density;
        let size = density.height();
        let style = density.style();
        let measure = move |label: &str| measure_label(label, density);
        let visible = visible_rows(&sorted, &open, self.compact_folders, width, &measure);
        let rows = Rc::new(visible.rows);
        let positions = Rc::new(visible.positions);
        let total = rows.len() as f32 * size + INSET * 2.0;
        let top = state.scroll.min((total - height).max(0.0));
        let first = if rows.is_empty() { 0 } else { (((top - INSET) / size).floor().max(0.0) as usize).min(rows.len() - 1) };
        let start = first.saturating_sub(OVERSCAN);
        let stop = (first + (height / size).ceil() as usize + OVERSCAN + 1).min(rows.len());
        let mut shown: HashSet<usize> = (start..stop).collect();
        let active = state
            .cursor
            .as_ref()
            .and_then(|cursor| positions.get(cursor))
            .or_else(|| selected.as_ref().and_then(|path| positions.get(path)))
            .copied()
            .unwrap_or(0);
        if active < rows.len() {
            shown.insert(active);
        }
        let mut pinned: HashMap<usize, f32> = HashMap::new();
        if self.sticky_folders && height >= size * 3.0 && !rows.is_empty() {
            let mut stack: Vec<usize> = Vec::new();
            let mut parent = rows.get(first).and_then(|row| row.parent);
            while let Some(index) = parent {
                if stack.len() >= 2 {
                    break;
                }
                stack.insert(0, index);
                parent = rows[index].parent;
            }
            for (slot, &index) in stack.iter().enumerate() {
                let limit = INSET + (rows[index].end as f32 - 1.0) * size;
                let offset = (top + slot as f32 * size).min(limit);
                if offset > INSET + index as f32 * size {
                    pinned.insert(index, offset);
                    shown.insert(index);
                }
            }
        }
        if let Some(reveal) = &request {
            if let Some(&index) = positions.get(&reveal.path) {
                shown.insert(index);
            }
        }

        let wire = Rc::new(Wiring {
            key: self.key.clone(),
            access: Rc::clone(&self.access),
            sorted: Rc::clone(&sorted),
            rows: Rc::clone(&rows),
            positions: Rc::clone(&positions),
            total,
            size,
            width,
            sticky: self.sticky_folders,
            compact: self.compact_folders,
            density,
            target: target.clone(),
            selected: selected.clone(),
            own_selection: self.selected.is_none(),
            select: self.select,
            expanded_change: self.expanded_change,
        });

        let mut spacer = el().key(format!("{}-space", self.key)).w_full().h(total);

        if let Some(reveal) = request {
            let probe_wire = Rc::clone(&wire);
            let probe = el()
                .key(format!("{}-probe", self.key))
                .absolute(0.0, 0.0)
                .size(1.0, 1.0)
                .inert()
                .a11y_hidden()
                .on_layout_handler(LayoutHandler::from_erased(move |s, _, tx| probe_wire.land(s, tx, &reveal)));
            spacer = spacer.child(probe);
        }

        let mut order: Vec<usize> = shown.into_iter().collect();
        order.sort_unstable();
        for i in order {
            let Some(item) = rows.get(i) else { continue };
            let is_selected = !item.directory && selected.as_deref() == Some(item.path.as_str());
            let offset = pinned.get(&i).copied();
            let item_kind = FileTreeItem::from(item);
            let mut content = row().items_center().gap(6.0).w_full().h(size).min_w(0.0).child(if item.directory {
                glyph(&icons::CARET_RIGHT, 12.0, k.text_subtle)
                    .animated_changes()
                    .rotate(if item.expanded { FRAC_PI_2 } else { 0.0 })
                    .rotate_motion(Curve::tween(FAST, EASE))
                    .shrink()
            } else {
                el().size(12.0, 12.0).shrink()
            });
            let icon = self.render_icon.as_ref().and_then(|f| f(&item_kind)).or_else(|| {
                if item.directory {
                    Some(glyph(&FOLDER_FILL, 16.0, Color::srgb(0xf6821f)))
                } else {
                    None
                }
            });
            content = content.child(match icon {
                Some(icon) => icon,
                None => glyph(&icons::FILE, 16.0, k.text_subtle),
            });
            match self.render_label.as_ref().and_then(|f| f(&item_kind)) {
                Some(custom) => content = content.child(el().grow(1.0).min_w(0.0).child(custom)),
                None => {
                    let font = weight(style, if is_selected { 500.0 } else { 400.0 });
                    content = content.child(say(item.label.clone(), font, k.text_default).truncate().grow(1.0).shrink());
                }
            }
            if let Some(trailing) = self.render_trailing.as_ref().and_then(|f| f(&item_kind)) {
                content = content.child(row().shrink().items_center().gap(4.0).child(trailing));
            }

            let pin_offset = offset.unwrap_or(INSET + i as f32 * size);
            let pad = 8.0 + (item.depth as f32 * 12.0).min(84.0);
            let fill = if is_selected {
                k.tint
            } else if offset.is_some() {
                k.base
            } else {
                Color::TRANSPARENT
            };
            let mut e = row()
                .pin(Some(INSET), Some(pin_offset), Some(INSET), None)
                .h(size)
                .pl(pad)
                .pr(8.0)
                .radius(6.0)
                .fill(fill)
                .hover_fill(k.tint)
                .cursor(Cursor::Pointer)
                .unselectable()
                .child(content);
            if offset.is_some() {
                e = e.paint_order(1);
            }
            let key = row_key(&self.key, &item.path);
            let activate_wire = Rc::clone(&wire);
            let activate_pinned = offset.is_some();
            let press = TxHandler::from_erased(move |s, tx| activate_wire.activate(s, i, activate_pinned, tx));
            let focus_wire = Rc::clone(&wire);
            let focus_path = item.path.clone();
            let mut row_el = headless::Button::new(e)
                .label(item.label.clone())
                .press_on_return(true)
                .on_press(press)
                .build()
                .key(key)
                .role("treeitem")
                .tab_index(if i == active { 0 } else { -1 })
                .level(item.depth as u32 + 1)
                .position_in_set(item.position, item.siblings)
                .focus_ring(2.0, -2.0, k.brand)
                .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, _| {
                    if focused {
                        (focus_wire.access)(s).cursor = Some(focus_path.clone());
                    }
                }));
            if item.directory {
                row_el = row_el.expanded(item.expanded);
            } else {
                row_el = row_el.a11y_selected(is_selected);
                if is_selected {
                    row_el = row_el.current(Current::Page);
                }
            }
            spacer = spacer.child(row_el);
        }

        let key_handler = Rc::clone(&wire);
        let scroll_wire = Rc::clone(&wire);
        let mut root = col()
            .key(self.key.clone())
            .role("tree")
            .label(self.label.clone())
            .w_full()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .on_key_handler(KeyHandler::from_erased(move |s, ev, tx| key_handler.key_down(s, ev, tx)))
            .on_scroll_offset_handler(move |s, pos, tx| scroll_wire.scrolled(s, pos, tx))
            .child(spacer);
        if let Some(h) = self.height {
            root = root.h(h);
        } else {
            root = root.grow(1.0);
        }
        root
    }
}

struct Wiring {
    key: String,
    access: Lens<FileTreeState>,
    sorted: Rc<SortedIndex>,
    rows: Rc<Vec<TreeRow>>,
    positions: Rc<HashMap<String, usize>>,
    total: f32,
    size: f32,
    width: f32,
    sticky: bool,
    compact: bool,
    density: FileTreeDensity,
    target: String,
    selected: Option<String>,
    own_selection: bool,
    select: Option<On<String>>,
    expanded_change: Option<On<Vec<String>>>,
}

impl Wiring {
    fn row_key(&self, path: &str) -> String {
        row_key(&self.key, path)
    }

    /// The open folders a change starts from, adopting the initial expansion and pending target.
    fn adopt(&self, state: &mut FileTreeState) -> HashSet<String> {
        let mut open = state.open.clone();
        if !state.initialized {
            // Initial expansion matches what the last build drew.
            for row in self.rows.iter().filter(|row| row.expanded) {
                open.insert(row.path.clone());
            }
        }
        if self.target != state.last_target && !self.target.is_empty() {
            open.extend(parents(&self.target));
        }
        if let Some(reveal) = &state.request {
            open.extend(parents(&reveal.path));
        }
        state.initialized = true;
        state.last_target = self.target.clone();
        open
    }

    fn toggle(&self, mut s: StateAccess<'_>, path: &str, tx: &mut Tx) {
        let mut open = {
            let state = (self.access)(s.reborrow());
            self.adopt(state)
        };
        if open.contains(path) {
            open.remove(path);
        } else {
            open.extend(parents(path));
            open.insert(path.to_owned());
        }
        {
            let state = (self.access)(s.reborrow());
            state.open = open;
        }
        self.report(s, tx);
    }

    fn report(&self, mut s: StateAccess<'_>, tx: &mut Tx) {
        let Some(callback) = &self.expanded_change else { return };
        let expanded = {
            let state = (self.access)(s.reborrow());
            let measure = |label: &str| measure_label(label, self.density);
            let visible = visible_rows(&self.sorted, &state.open, self.compact, state.width, &measure);
            let expanded: Vec<String> =
                visible.rows.iter().filter(|row| row.expanded).map(|row| row.path.clone()).collect();
            if state.reported_expanded.as_deref() == Some(expanded.as_slice()) {
                return;
            }
            state.reported_expanded = Some(expanded.clone());
            expanded
        };
        callback(expanded).call(s, tx);
    }

    fn move_to(&self, mut s: StateAccess<'_>, index: Option<usize>, tx: &mut Tx) {
        let Some(row) = index.and_then(|i| self.rows.get(i)) else { return };
        {
            let state = (self.access)(s.reborrow());
            let top = state.scroll.min((self.total - state.height).max(0.0));
            let y = INSET + index.unwrap_or(0) as f32 * self.size;
            let pad = if self.sticky { row.depth.min(2) as f32 * self.size } else { 0.0 };
            if y < top + pad || y + self.size > top + state.height {
                let scroll = (y - pad.max(state.height / 3.0)).clamp(0.0, (self.total - state.height).max(0.0));
                state.scroll = scroll;
                tx.scroll_to_instant(self.key.clone(), 0.0, scroll);
            }
            state.cursor = Some(row.path.clone());
        }
        tx.focus(self.row_key(&row.path), true);
    }

    fn activate(&self, mut s: StateAccess<'_>, index: usize, pinned: bool, tx: &mut Tx) {
        let Some(row) = self.rows.get(index) else { return };
        if row.directory {
            self.toggle(s.reborrow(), &row.path, tx);
            if pinned {
                self.move_to(s.reborrow(), Some(index), tx);
            }
        } else {
            if self.own_selection {
                (self.access)(s.reborrow()).selected = Some(row.path.clone());
            }
            if let Some(select) = &self.select {
                select(row.path.clone()).call(s, tx);
            }
        }
    }

    fn key_down(&self, mut s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || ev.mods.logo || self.rows.is_empty() {
            return false;
        }
        let i = {
            let state = (self.access)(s.reborrow());
            state
                .cursor
                .as_ref()
                .and_then(|cursor| self.positions.get(cursor))
                .or_else(|| self.selected.as_ref().and_then(|path| self.positions.get(path)))
                .copied()
                .unwrap_or(0)
        };
        let row = &self.rows[i];
        match &ev.key {
            Key::Down => self.move_to(s.reborrow(), Some(i + 1), tx),
            Key::Up => self.move_to(s.reborrow(), i.checked_sub(1), tx),
            Key::Home => self.move_to(s.reborrow(), Some(0), tx),
            Key::End => self.move_to(s.reborrow(), Some(self.rows.len() - 1), tx),
            Key::Right => {
                if row.directory && !row.expanded {
                    self.toggle(s.reborrow(), &row.path, tx);
                } else if self.rows.get(i + 1).and_then(|next| next.parent) == Some(i) {
                    self.move_to(s.reborrow(), Some(i + 1), tx);
                }
            }
            Key::Left => {
                if row.expanded {
                    self.toggle(s.reborrow(), &row.path, tx);
                } else if let Some(parent) = row.parent {
                    self.move_to(s.reborrow(), Some(parent), tx);
                }
            }
            Key::Text(text) if text.as_str() == " " => self.activate(s.reborrow(), i, false, tx),
            Key::Text(text) if text.chars().count() == 1 && text.as_str() != "/" => {
                let now = tx.clock();
                let letter = text.to_lowercase();
                let typed = {
                    let state = (self.access)(s.reborrow());
                    let typed = if now - state.typed_at < 0.7 && state.typed_text != letter {
                        format!("{}{letter}", state.typed_text)
                    } else {
                        letter.clone()
                    };
                    state.typed_text = typed.clone();
                    state.typed_at = now;
                    typed
                };
                let from = if typed.chars().count() > 1 { 0 } else { 1 };
                for n in from..=self.rows.len() {
                    let next = (i + n) % self.rows.len();
                    let label = self.rows[next].label.to_lowercase();
                    if label.split('/').any(|part| part.starts_with(&typed)) {
                        self.move_to(s.reborrow(), Some(next), tx);
                        break;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    fn land(&self, mut s: StateAccess<'_>, tx: &mut Tx, reveal: &Reveal) {
        let mut expanded_to_report = None;
        {
            let state = (self.access)(s.reborrow());
            if let Some(&i) = self.positions.get(&reveal.path) {
                let row = &self.rows[i];
                let top = state.scroll.min((self.total - state.height).max(0.0));
                let y = INSET + i as f32 * self.size;
                let pad = if self.sticky { row.depth.min(2) as f32 * self.size } else { 0.0 };
                if y < top + pad || y + self.size > top + state.height {
                    let scroll = (y - pad.max(state.height / 3.0)).clamp(0.0, (self.total - state.height).max(0.0));
                    state.scroll = scroll;
                    tx.scroll_to_instant(self.key.clone(), 0.0, scroll);
                }
                let inside = tx.focus_within(&self.key);
                if reveal.focus || !inside {
                    state.cursor = Some(row.path.clone());
                }
                if reveal.focus {
                    tx.focus(self.row_key(&row.path), true);
                }
            }
            state.request = None;
            state.last_target = self.target.clone();
            if self.expanded_change.is_some() {
                let expanded: Vec<String> =
                    self.rows.iter().filter(|row| row.expanded).map(|row| row.path.clone()).collect();
                if state.reported_expanded.as_deref() != Some(expanded.as_slice()) {
                    state.reported_expanded = Some(expanded.clone());
                    expanded_to_report = Some(expanded);
                }
            }
        }
        if let (Some(callback), Some(expanded)) = (&self.expanded_change, expanded_to_report) {
            callback(expanded).call(s, tx);
        }
    }

    fn scrolled(&self, mut s: StateAccess<'_>, pos: rune::ScrollPos, tx: &mut Tx) {
        let mut expanded_to_report = None;
        {
            let state = (self.access)(s.reborrow());
            let scroll = pos.offset[1].max(0.0);
            let width = if pos.viewport[0] > 0.0 { pos.viewport[0] } else { state.width };
            let height = if pos.viewport[1] > 0.0 { pos.viewport[1] } else { state.height };
            if (state.scroll - scroll).abs() > 0.01 {
                state.scroll = scroll;
            }
            if (state.width - width).abs() > 0.01 {
                state.width = width;
            }
            if (state.height - height).abs() > 0.01 {
                state.height = height;
            }
            if self.target.is_empty() && !state.last_target.is_empty() {
                state.last_target.clear();
            }
            if self.expanded_change.is_some() && state.reported_expanded.is_none() {
                let expanded: Vec<String> =
                    self.rows.iter().filter(|row| row.expanded).map(|row| row.path.clone()).collect();
                state.reported_expanded = Some(expanded.clone());
                expanded_to_report = Some(expanded);
            }
        }
        if let (Some(callback), Some(expanded)) = (&self.expanded_change, expanded_to_report) {
            callback(expanded).call(s, tx);
        }
    }
}

fn row_key(key: &str, path: &str) -> String {
    format!("{key}-row-{}", path.replace('/', "\u{1f}"))
}

/// The width of `label` at the density's text style, as the tree measures it for compact rows.
fn measure_label(label: &str, density: FileTreeDensity) -> f32 {
    let em: f32 = label.chars().map(advance).sum();
    em * density.style().size
}

/// The width of one character in Inter Regular, as a fraction of the font size.
fn advance(c: char) -> f32 {
    match c {
        'a' => 0.565,
        'b' => 0.605,
        'c' => 0.545,
        'd' => 0.605,
        'e' => 0.565,
        'f' => 0.355,
        'g' => 0.605,
        'h' => 0.59,
        'i' | 'l' => 0.255,
        'j' => 0.255,
        'k' => 0.555,
        'm' => 0.88,
        'n' => 0.59,
        'o' => 0.6,
        'p' | 'q' => 0.605,
        'r' => 0.38,
        's' => 0.515,
        't' => 0.365,
        'u' => 0.59,
        'v' => 0.54,
        'w' => 0.805,
        'x' => 0.53,
        'y' => 0.54,
        'z' => 0.505,
        'A' => 0.635,
        'B' => 0.625,
        'C' => 0.66,
        'D' => 0.665,
        'E' => 0.565,
        'F' => 0.54,
        'G' => 0.685,
        'H' => 0.675,
        'I' => 0.26,
        'J' => 0.5,
        'K' => 0.605,
        'L' => 0.52,
        'M' => 0.795,
        'N' => 0.665,
        'O' | 'Q' => 0.69,
        'P' => 0.605,
        'R' => 0.615,
        'S' => 0.585,
        'T' => 0.565,
        'U' => 0.665,
        'V' => 0.615,
        'W' => 0.895,
        'X' => 0.595,
        'Y' => 0.585,
        'Z' => 0.565,
        '0'..='9' => 0.615,
        ' ' => 0.26,
        '.' | ',' | ':' | ';' | '!' => 0.29,
        '\'' => 0.2,
        '"' => 0.3,
        '/' | '-' | '\\' => 0.36,
        '_' => 0.52,
        '(' | ')' | '[' | ']' => 0.35,
        '@' => 0.85,
        '%' => 0.85,
        '#' | '+' | '=' | '<' | '>' | '~' | '^' => 0.6,
        '&' => 0.68,
        '$' => 0.6,
        '*' => 0.45,
        '|' => 0.3,
        '`' => 0.3,
        _ => 0.58,
    }
}

const FOLDER_FILL: Icon = Icon::svg(
    "folder-fill",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M216,72H131.31L104,44.69A15.88,15.88,0,0,0,92.69,40H40A16,16,0,0,0,24,56V200.62A15.41,15.41,0,0,0,39.39,216h177.5A15.13,15.13,0,0,0,232,200.89V88A16,16,0,0,0,216,72ZM40,56H92.69l16,16H40Z"/></svg>"##,
);
