//! The FileTree component and the phone file sheet.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::f32::consts::FRAC_PI_2;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::{
    Anim, Autocapitalize, BoolHandler, Color, Current, Cursor, Curve, Drag, Easing, EditLens, El, EnterKeyHint,
    HasPopup, Icon, IntoPressHandler, Key, KeyEvent, KeyHandler, LayoutHandler, Phase, ScrollSpec, StateAccess,
    TextEdit, TextStyle, Transition, Tx, TxHandler, Vec2, col, el, row,
};
use rune_headless::{self as headless, Lens};

use super::labels::Labels;
use super::previews::options_file_icon;
use super::root::moved;
use super::shared::{
    ArtifactsFileLabel, ArtifactsMatches, ArtifactsSheetGroup, ArtifactsSkeletonText, DirectoryRows, MatchedText,
    ResourceStateOptions, SKELETON_WIDTHS, closed_dialog, resource_state,
};
use super::state::ArtifactsState;
use super::types::{
    ArtifactsData, ArtifactsError, ArtifactsOptions, Location, RepoLocation, Resource, Tab, TreeEntry, TreeEntryType,
};
use super::util::{
    base_name, derive_repo_state, find_paths, find_readme, join_path, linked, parent_path, ref_label, resolve_location,
};
use crate::base::{
    EASE, FAST, On, SHADOW_LG, SHADOW_XS, Size, fade, focus_line_ring, glyph, on, press_fill_feel, press_ink_feel,
    ringed, say, still,
};
use crate::dialog::LayerDialog;
use crate::type_::{BASE, SM, XS, weight};
use crate::ui::lens;
use crate::{Button, ButtonVariant, InputGroup, Theme, Ui, icons};

const OVERSCAN: usize = 6;
const INSET: f32 = 6.0;

/// A folder of the tree, with its entries. The root folder is `""`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileTreeIndex {
    folders: BTreeMap<String, Vec<TreeEntry>>,
}

impl FileTreeIndex {
    /// An empty folder map.
    pub fn new() -> FileTreeIndex {
        FileTreeIndex::default()
    }

    /// Sets the entries of `folder`, replacing what was there.
    pub fn set(&mut self, folder: impl Into<String>, entries: Vec<TreeEntry>) {
        self.folders.insert(folder.into(), entries);
    }

    /// The entries of `folder`, when that folder has been read.
    pub fn entries(&self, folder: &str) -> Option<&[TreeEntry]> {
        self.folders.get(folder).map(Vec::as_slice)
    }

    /// True when `folder` has been read.
    pub fn contains(&self, folder: &str) -> bool {
        self.folders.contains_key(folder)
    }

    /// How many folders the map holds.
    pub fn len(&self) -> usize {
        self.folders.len()
    }

    /// True when the map holds no folders.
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
                folders
                    .folders
                    .entry(base.clone())
                    .or_default()
                    .push(TreeEntry { name: part.to_owned(), kind: TreeEntryType::Tree });
                folders.set(next.clone(), Vec::new());
            }
            base = next;
        }
        if !name.is_empty() {
            folders
                .folders
                .entry(base)
                .or_default()
                .push(TreeEntry { name: name.to_owned(), kind: TreeEntryType::Blob });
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

#[expect(clippy::too_many_arguments, reason = "a tree walk carries the row builder and layout inputs")]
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
            while let Some(next) = index.entries(&path)
                && next.len() == 1
                && next[0].directory
            {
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
    let (mut i, mut j) = (0usize, 0usize);
    let mut saw_zero_diff = false;
    while i < a.len() && j < b.len() {
        let ca = a[i..].chars().next().expect("i < a.len()");
        let cb = b[j..].chars().next().expect("j < b.len()");
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let mut ei = i;
            while ei < a.len() && a.as_bytes()[ei].is_ascii_digit() {
                ei += 1;
            }
            let mut ej = j;
            while ej < b.len() && b.as_bytes()[ej].is_ascii_digit() {
                ej += 1;
            }
            let da = &a[i..ei];
            let db = &b[j..ej];
            if da.len() != db.len() {
                saw_zero_diff = true;
            }
            let sa = da.trim_start_matches('0');
            let sb = db.trim_start_matches('0');
            match sa.len().cmp(&sb.len()).then_with(|| sa.cmp(sb)) {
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
        i += ca.len_utf8();
        j += cb.len_utf8();
    }
    let len_cmp =
        if saw_zero_diff { a.chars().count().cmp(&b.chars().count()) } else { (i < a.len()).cmp(&(j < b.len())) };
    match len_cmp {
        std::cmp::Ordering::Equal => {
            // Same letters: lowercase comes before uppercase.
            for (ca, cb) in a.chars().zip(b.chars()) {
                if ca != cb {
                    return if ca.is_lowercase() { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
                }
            }
            std::cmp::Ordering::Equal
        }
        order => order,
    }
}

const SORTED_TREE_CACHE_LIMIT: usize = 16;
const SORTED_TREE_CACHE_MAX_PATHS: usize = 200_000;

thread_local! {
    static SORTED_TREE_CACHE: RefCell<SortedTreeCache> = RefCell::new(SortedTreeCache::default());
}

#[derive(Default)]
struct SortedTreeCache {
    buckets: HashMap<u64, Vec<SortedTreeCacheEntry>>,
    order: VecDeque<(u64, u64)>,
    next_id: u64,
    count: usize,
}

struct SortedTreeCacheEntry {
    id: u64,
    paths: Vec<String>,
    sorted: Rc<SortedIndex>,
}

fn paths_hash(paths: &[String]) -> u64 {
    let mut hasher = DefaultHasher::new();
    paths.len().hash(&mut hasher);
    for path in paths {
        path.hash(&mut hasher);
    }
    hasher.finish()
}

fn cached_sorted_tree(paths: &[String]) -> Rc<SortedIndex> {
    if paths.len() > SORTED_TREE_CACHE_MAX_PATHS {
        return Rc::new(sort_directories(&index_file_tree(paths)));
    }
    let hash = paths_hash(paths);
    if let Some(hit) = SORTED_TREE_CACHE.with_borrow_mut(|cache| {
        let bucket = cache.buckets.get(&hash)?;
        let entry = bucket
            .iter()
            .find(|entry| entry.paths.len() == paths.len() && entry.paths.iter().zip(paths).all(|(a, b)| a == b))?;
        let id = entry.id;
        let sorted = Rc::clone(&entry.sorted);
        if cache.order.back() != Some(&(hash, id)) {
            if let Some(pos) = cache.order.iter().position(|&item| item == (hash, id)) {
                cache.order.remove(pos);
            }
            cache.order.push_back((hash, id));
        }
        Some(sorted)
    }) {
        return hit;
    }
    let sorted = Rc::new(sort_directories(&index_file_tree(paths)));
    SORTED_TREE_CACHE.with_borrow_mut(|cache| {
        while cache.count >= SORTED_TREE_CACHE_LIMIT {
            let Some((old_hash, old_id)) = cache.order.pop_front() else { break };
            if let Some(bucket) = cache.buckets.get_mut(&old_hash) {
                if let Some(pos) = bucket.iter().position(|entry| entry.id == old_id) {
                    bucket.swap_remove(pos);
                    cache.count -= 1;
                }
                if bucket.is_empty() {
                    cache.buckets.remove(&old_hash);
                }
            }
        }
        let id = cache.next_id;
        cache.next_id += 1;
        cache.count += 1;
        cache.order.push_back((hash, id));
        cache.buckets.entry(hash).or_default().push(SortedTreeCacheEntry {
            id,
            paths: paths.to_vec(),
            sorted: Rc::clone(&sorted),
        });
    });
    sorted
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
    /// The text the row shows. For a compacted folder chain it joins the names with `/`, while `path` stays complete.
    pub label: String,
    /// True for a folder row, false for a file.
    pub directory: bool,
    /// True when a folder row is open. Always false for files.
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
    open: RefCell<Open>,
    selected: Option<String>,
    cursor: Option<String>,
    scroll: f32,
    width: f32,
    height: f32,
    /// The part of the viewport height below whole points, added to the content so the scroll range matches.
    extra: f32,
    request: Option<Reveal>,
    typed_text: String,
    typed_at: f64,
    reported_expanded: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default)]
struct Open {
    folders: HashSet<String>,
    last_target: String,
    initialized: bool,
}

#[derive(Clone, Debug)]
struct Reveal {
    path: String,
    focus: bool,
}

impl Default for FileTreeState {
    fn default() -> FileTreeState {
        FileTreeState {
            open: RefCell::new(Open::default()),
            selected: None,
            cursor: None,
            scroll: 0.0,
            width: 256.0,
            height: 320.0,
            extra: 0.0,
            request: None,
            typed_text: String::new(),
            typed_at: 0.0,
            reported_expanded: None,
        }
    }
}

impl FileTreeState {
    /// An empty tree: nothing open, no selection and the default extent.
    pub fn new() -> FileTreeState {
        FileTreeState::default()
    }

    /// Opens the folder's ancestors, scrolls to `path` and focuses its row without selecting it.
    pub fn reveal(&mut self, path: &str) {
        let path = path.trim_end_matches('/');
        for parent in parents(path) {
            self.open.get_mut().folders.insert(parent);
        }
        self.request = Some(Reveal { path: path.to_owned(), focus: true });
    }

    /// The folders open now, outermost first.
    pub fn expanded(&self) -> Vec<String> {
        let mut open: Vec<String> = self.open.borrow().folders.iter().cloned().collect();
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
    /// A ready list of repository-relative paths. End an empty folder with `/`.
    List(Vec<String>),
    /// A folder map whose unread folders load on demand.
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
/// # use kumo_rune::artifacts::{FileTree, FileTreeState};
/// # use kumo_rune::Theme;
/// # use rune::El;
/// # struct App { tree: FileTreeState }
/// # fn view(s: &App, k: &Theme) -> El {
/// FileTree::new("files", &s.tree, |s: &mut App| &mut s.tree)
///     .paths(vec!["README.md", "src/app.ts"])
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

    pub(crate) fn on_select_handler(mut self, f: On<String>) -> Self {
        self.select = Some(f);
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

    /// Sets the row height and label size. Default [`FileTreeDensity::Default`].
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

    /// Builds the tree.
    pub fn build(self, k: &Theme) -> El {
        let state = self.state;
        let sorted = match &self.paths {
            FileTreePaths::List(paths) => cached_sorted_tree(paths),
            FileTreePaths::Index(index) => Rc::new(sort_directories(index)),
        };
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
        let (mut open, target_changed) = {
            let mut opened = state.open.borrow_mut();
            let target_changed = target != opened.last_target;
            if !opened.initialized {
                if self.default_expand_all {
                    opened.folders.extend(sorted.keys());
                } else {
                    opened.folders.extend(parents(&target));
                }
                opened.initialized = true;
                opened.last_target = target.clone();
            } else if target_changed {
                if !target.is_empty() {
                    opened.folders.extend(parents(&target));
                }
                opened.last_target = target.clone();
            }
            let mut open = opened.folders.clone();
            if let Some(reveal) = &state.request {
                open.extend(parents(&reveal.path));
            }
            (open, target_changed)
        };
        let request = state.request.clone().or_else(|| {
            (target_changed && !target.is_empty())
                .then(|| Reveal { path: target.trim_end_matches('/').to_owned(), focus: false })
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
        let first =
            if rows.is_empty() { 0 } else { (((top - INSET) / size).floor().max(0.0) as usize).min(rows.len() - 1) };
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
        if let Some(reveal) = &request
            && let Some(&index) = positions.get(&reveal.path)
        {
            shown.insert(index);
        }

        let wire = Rc::new(Wiring {
            key: self.key.clone(),
            access: Rc::clone(&self.access),
            sorted: Rc::clone(&sorted),
            rows: Rc::clone(&rows),
            positions: Rc::clone(&positions),
            total,
            size,
            sticky: self.sticky_folders,
            compact: self.compact_folders,
            density,
            target: target.clone(),
            selected: selected.clone(),
            own_selection: self.selected.is_none(),
            select: self.select,
            expanded_change: self.expanded_change,
        });

        let mut spacer = el().key(format!("{}-space", self.key)).w_full().h(total + state.extra);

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
                    .transition(Transition::none())
                    .animated_changes()
                    .rotate(if item.expanded { FRAC_PI_2 } else { 0.0 })
                    .rotate_motion(Curve::tween_proportional(FAST, EASE))
                    .shrink()
            } else {
                el().size(12.0, 12.0).shrink()
            });
            let icon =
                self.render_icon.as_ref().and_then(|f| f(&item_kind)).or_else(|| {
                    if item.directory { Some(glyph(&FOLDER_FILL, 16.0, Color::srgb(0xf6821f))) } else { None }
                });
            content = content.child(match icon {
                Some(icon) => icon,
                None => glyph(&icons::FILE, 16.0, k.text_subtle),
            });
            match self.render_label.as_ref().and_then(|f| f(&item_kind)) {
                Some(custom) => content = content.child(el().grow(1.0).min_w(0.0).child(custom)),
                None => {
                    let font = weight(style, if is_selected { 500.0 } else { 400.0 });
                    content =
                        content.child(say(item.label.clone(), font, k.text_default).truncate().grow(1.0).shrink());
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
            let mut e = press_fill_feel(
                row()
                    .pin(Some(INSET), Some(pin_offset), Some(INSET), None)
                    .h(size)
                    .pl(pad)
                    .pr(8.0)
                    .radius(6.0)
                    .fill(fill)
                    .hover_fill(k.tint)
                    .cursor(Cursor::Pointer)
                    .unselectable()
                    .child(content),
                k.interact,
            );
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
                .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, tx| {
                    if focused {
                        let state = (focus_wire.access)(s);
                        if state.cursor.as_deref() == Some(focus_path.as_str()) {
                            tx.live_only();
                        } else {
                            state.cursor = Some(focus_path.clone());
                        }
                    } else {
                        tx.live_only();
                    }
                }));
            row_el = row_el.help(item.path.clone());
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

    /// The open folders a change starts from, with the pending target and reveal applied.
    fn adopt(&self, state: &mut FileTreeState) -> HashSet<String> {
        let mut open = {
            let opened = state.open.get_mut();
            if !opened.initialized {
                opened.initialized = true;
                opened.last_target = self.target.clone();
            }
            if self.target != opened.last_target {
                if !self.target.is_empty() {
                    opened.folders.extend(parents(&self.target));
                }
                opened.last_target = self.target.clone();
            }
            opened.folders.clone()
        };
        if let Some(reveal) = &state.request {
            open.extend(parents(&reveal.path));
        }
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
            state.open.get_mut().folders = open;
        }
        self.report(s, tx);
    }

    fn report(&self, mut s: StateAccess<'_>, tx: &mut Tx) {
        let Some(callback) = &self.expanded_change else { return };
        let expanded = {
            let state = (self.access)(s.reborrow());
            let measure = |label: &str| measure_label(label, self.density);
            let folders = state.open.borrow().folders.clone();
            let visible = visible_rows(&self.sorted, &folders, self.compact, state.width, &measure);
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
                    let ring = tx.focus_visible();
                    tx.focus(self.row_key(&row.path), ring);
                }
            }
            state.request = None;
            state.open.get_mut().last_target = self.target.clone();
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
        let mut changed = false;
        {
            let state = (self.access)(s.reborrow());
            let scroll = pos.offset[1].max(0.0);
            let width = if pos.viewport[0] > 0.0 { pos.viewport[0].round() } else { state.width };
            let height = if pos.viewport[1] > 0.0 { pos.viewport[1].round() } else { state.height };
            let extra = if pos.viewport[1] > 0.0 { pos.viewport[1] - height } else { state.extra };
            if (state.scroll - scroll).abs() > 0.01 {
                state.scroll = scroll;
                changed = true;
            }
            if (state.width - width).abs() > 0.01 {
                state.width = width;
                changed = true;
            }
            if (state.height - height).abs() > 0.01 {
                state.height = height;
                changed = true;
            }
            if (state.extra - extra).abs() > 0.001 {
                state.extra = extra;
                changed = true;
            }
            if self.target.is_empty() && !state.open.borrow().last_target.is_empty() {
                state.open.get_mut().last_target.clear();
                changed = true;
            }
            if self.expanded_change.is_some() && state.reported_expanded.is_none() {
                let expanded: Vec<String> =
                    self.rows.iter().filter(|row| row.expanded).map(|row| row.path.clone()).collect();
                state.reported_expanded = Some(expanded.clone());
                expanded_to_report = Some(expanded);
                changed = true;
            }
        }
        if let (Some(callback), Some(expanded)) = (&self.expanded_change, expanded_to_report) {
            callback(expanded).call(s, tx);
        } else if !changed {
            tx.live_only();
        }
    }
}

fn row_key(key: &str, path: &str) -> String {
    format!("{key}-row-{}", path.replace('/', "\u{1f}"))
}

/// The width of `label` at the density's text style, as the tree measures it for compact rows.
fn measure_label(label: &str, density: FileTreeDensity) -> f32 {
    rune::text::measure(label, &[], density.style(), None).0
}

type PickPath<S> = Rc<dyn Fn(&mut S, &str, &mut Tx)>;
type GoPath<S> = Rc<dyn Fn(&mut S, &str, &mut Tx)>;

const FOLDER_FILL: Icon = Icon::svg(
    "folder-fill",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M216,72H131.31L104,44.69A15.88,15.88,0,0,0,92.69,40H40A16,16,0,0,0,24,56V200.62A15.41,15.41,0,0,0,39.39,216h177.5A15.13,15.13,0,0,0,232,200.89V88A16,16,0,0,0,216,72ZM40,56H92.69l16,16H40Z"/></svg>"##,
);

/// The open state of the phone file sheet.
#[derive(Clone, Debug, Default)]
struct SheetState {
    open: bool,
    rows_ready: bool,
    picked: bool,
    place: String,
    query: TextEdit,
    base: String,
}

impl SheetState {
    fn fresh(place: &str, base: &str) -> SheetState {
        SheetState { place: place.to_owned(), base: base.to_owned(), ..SheetState::default() }
    }
}

/// Per-window state for [`ArtifactsFileTree`] and [`ArtifactsFileSheet`].
#[derive(Clone, Debug, Default)]
pub struct ArtifactsTreeState {
    tree: FileTreeState,
    matches: FileTreeState,
    ref_key: String,
    query_key: String,
    sheet: SheetState,
    /// The folder failure whose toast shows, and the one the user dismissed.
    toast: Option<String>,
    toast_dismissed: Option<String>,
    toast_drag: f32,
    toast_exit: f32,
}

impl ArtifactsTreeState {
    pub fn new() -> ArtifactsTreeState {
        ArtifactsTreeState::default()
    }

    /// Opens the folder's ancestors, scrolls to `path` and focuses its row without selecting it.
    pub fn reveal(&mut self, path: impl AsRef<str>) {
        self.tree.reveal(path.as_ref());
    }

    /// The state of the desktop tree, for reading or resetting.
    pub fn tree(&self) -> &FileTreeState {
        &self.tree
    }

    /// Closes the folder toast until another folder fails. `side` is -1 or 1 when it was swiped away.
    fn dismiss_toast(&mut self, side: f32) {
        self.toast_exit = side;
        self.toast_dismissed = self.toast.take();
    }

    /// The phone file sheet is open.
    pub fn is_sheet_open(&self) -> bool {
        self.sheet.open
    }

    /// Starts the filtered tree fresh. The next build expands every match.
    pub fn reset_filter(&mut self) {
        self.matches = FileTreeState::new();
        self.query_key.clear();
    }
}

fn project_tree<S: 'static>(
    access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsTreeState>,
) -> impl for<'b> Fn(&'b mut S) -> &'b mut FileTreeState + 'static {
    move |s| &mut access(s).tree
}

fn project_matches<S: 'static>(
    access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsTreeState>,
) -> impl for<'b> Fn(&'b mut S) -> &'b mut FileTreeState + 'static {
    move |s| &mut access(s).matches
}

fn project_query<S: 'static>(
    access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsTreeState>,
) -> impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static {
    move |s| &mut access(s).sheet.query
}

/// The desktop repository sidebar: a virtualized file tree with lazy folder fallback.
pub struct ArtifactsFileTree<'a, S: 'static> {
    key: String,
    state: &'a ArtifactsState,
    tree_state: &'a ArtifactsTreeState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    current: Option<String>,
    retry: Option<TxHandler>,
    access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState>,
    tree_access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsTreeState>,
}

impl<'a, S: 'static> ArtifactsFileTree<'a, S> {
    /// `access` and `tree_access` reach the block state and [`ArtifactsTreeState`] in your state.
    #[expect(clippy::too_many_arguments, reason = "the tree reads every resource and writes through two accessors")]
    pub fn new(
        _ui: &'a Ui,
        state: &'a ArtifactsState,
        tree_state: &'a ArtifactsTreeState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
        tree_access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsTreeState + 'static,
    ) -> ArtifactsFileTree<'a, S> {
        let access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState> = Rc::new(access);
        let tree_access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsTreeState> = Rc::new(tree_access);
        ArtifactsFileTree {
            key: "artifacts".into(),
            state,
            tree_state,
            data,
            options,
            labels,
            current: None,
            retry: None,
            access,
            tree_access,
        }
    }

    /// The start of its keys. Give each block in a window its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The file to mark as showing. The default is `location.file`; a layout showing a folder README passes it here.
    pub fn current(mut self, path: impl Into<String>) -> Self {
        self.current = Some(path.into());
        self
    }

    /// Runs when the toast's "Try again" is pressed.
    pub fn on_retry<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.retry = Some(handler.into_tx_handler());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let Some(location) = self.state.repo_location().cloned() else {
            return el().key(format!("{}-file-tree", self.key)).size(0.0, 0.0).a11y_hidden();
        };
        let labels = self.labels;
        let git_ref = location.git_ref.clone();
        let query = self.state.finder_query.text.trim().to_owned();
        let place = format!("{}\n{}", location.git_ref, location.file.clone().unwrap_or_else(|| location.path.clone()));
        let start = match &location.file {
            Some(file) => parent_path(file),
            None => location.path.clone(),
        };

        let full_index = self.data.paths.data.as_deref().map(index_file_tree);
        let fallback = full_index.is_none() && self.data.paths.error.is_some();
        let mut lazy = self.data.walk.folders.clone();
        if fallback
            && !lazy.contains("")
            && let Some(entries) = &self.data.tree.data
        {
            lazy.set("", entries.clone());
        }
        let ready = full_index.is_some() || (fallback && lazy.contains(""));
        let busy = self.data.paths.data.is_none() && self.data.paths.error.is_none();
        let filter = self.options.filter_tree_on_search && full_index.is_some() && !query.is_empty();
        let matches_index = if filter {
            let paths = self.data.paths.data.as_deref().unwrap_or(&[]);
            Some(index_file_tree(&find_paths(paths, &query, &[])))
        } else {
            None
        };

        let sync_needed = self.tree_state.ref_key != git_ref
            || self.tree_state.query_key != query
            || self.tree_state.sheet.place != place;
        let failure = self
            .data
            .walk
            .folder_error
            .as_ref()
            .map(|(path, error)| format!("{path}|{:?}|{:?}|{}", error.code, error.status, error.message));

        let current = self.current.clone().or_else(|| location.file.clone());

        let mut nav = col()
            .key(format!("{}-file-tree", self.key))
            .role("navigation")
            .label(labels.files.clone())
            .w_full()
            .h_full()
            .min_h(0.0)
            .clip_y()
            .busy(busy);

        if sync_needed {
            let (git_ref, query, place, start) = (git_ref.clone(), query.clone(), place.clone(), start.clone());
            let sync_access = Rc::clone(&self.tree_access);
            nav = nav.child(
                el().key("artifacts-tree-sync").absolute(0.0, 0.0).size(1.0, 1.0).inert().a11y_hidden().on_layout_tx(
                    move |s: &mut S, _, _| {
                        let st = (sync_access)(s);
                        if st.ref_key != git_ref {
                            st.tree = FileTreeState::new();
                            st.matches = FileTreeState::new();
                            st.ref_key = git_ref.clone();
                            st.query_key.clear();
                        }
                        if st.query_key != query {
                            st.matches = FileTreeState::new();
                            st.query_key = query.clone();
                        }
                        if st.sheet.place != place {
                            st.sheet = SheetState::fresh(&place, &start);
                        }
                    },
                ),
            );
        }
        let wanted = failure.clone().filter(|failure| self.tree_state.toast_dismissed.as_ref() != Some(failure));
        if self.tree_state.toast != wanted || (failure.is_none() && self.tree_state.toast_dismissed.is_some()) {
            let sync = Rc::clone(&self.tree_access);
            let forget = failure.is_none();
            nav = nav.child(
                el().key(format!("{}-tree-toast-sync", self.key))
                    .absolute(0.0, 0.0)
                    .size(1.0, 1.0)
                    .inert()
                    .a11y_hidden()
                    .on_layout_tx(move |s: &mut S, _, tx| {
                        let st = (sync)(s);
                        st.toast = wanted.clone();
                        st.toast_drag = 0.0;
                        st.toast_exit = 0.0;
                        if forget {
                            st.toast_dismissed = None;
                        }
                        // The failure arrives with data, not with a press, and still slides in.
                        tx.animated();
                    }),
            );
        }

        if let Some(matches) = matches_index {
            let main = build_artifacts_tree(
                &format!("{}-tree", self.key),
                &self.tree_state.tree,
                project_tree::<S>(Rc::clone(&self.tree_access)),
                full_index.unwrap_or_default(),
                false,
                fallback,
                current.clone(),
                location.path.clone(),
                labels,
                Rc::clone(&self.access),
                self.options,
                k,
            );
            let matched = build_artifacts_tree(
                &format!("{}-tree-matches", self.key),
                &self.tree_state.matches,
                project_matches::<S>(Rc::clone(&self.tree_access)),
                matches,
                true,
                false,
                current,
                location.path.clone(),
                labels,
                Rc::clone(&self.access),
                self.options,
                k,
            );
            nav = nav.child(col().w_full().grow(1.0).min_h(0.0).hidden(true).child(main)).child(matched);
        } else if ready {
            let paths = if let Some(index) = full_index { index } else { lazy };
            let main = build_artifacts_tree(
                &format!("{}-tree", self.key),
                &self.tree_state.tree,
                project_tree::<S>(Rc::clone(&self.tree_access)),
                paths,
                false,
                fallback,
                current,
                location.path.clone(),
                labels,
                Rc::clone(&self.access),
                self.options,
                k,
            );
            nav = nav.child(main);
        } else if !fallback || self.state.sidebar_open {
            let rows = SKELETON_WIDTHS
                .iter()
                .take(8)
                .enumerate()
                .map(|(i, width)| ArtifactsSkeletonText::new(*width).delay(i as f64 * 0.08).build(k));
            nav = nav.child(col().w_full().a11y_hidden().gap(8.0).padding(12.0).children(rows));
        }
        if self.tree_state.toast.is_some()
            && let Some((path, error)) = &self.data.walk.folder_error
        {
            nav = nav.child(self.toast(path, error, k));
        }
        nav
    }

    /// A folder that could not be opened: a toast below the rows, inside the tree.
    fn toast(&self, path: &str, error: &ArtifactsError, k: &Theme) -> El {
        let labels = self.labels;
        let title = if path.is_empty() { labels.list_files_failed.clone() } else { labels.open_folder_failed(path) };
        let retrying = self.data.walk.folder_retrying;
        let close_access = Rc::clone(&self.tree_access);
        let mut buttons = row().shrink_by(0.0).items_center().justify_end().gap(6.0).child(
            Button::new(labels.dismiss.clone())
                .variant(ButtonVariant::Ghost)
                .ink(k.text_subtle)
                .size(Size::Sm)
                .on_press(move |s: &mut S| close_access(s).dismiss_toast(0.0))
                .build(k),
        );
        if !error.is_size_limit() {
            let mut retry = Button::new(if retrying { labels.retrying.clone() } else { labels.try_again.clone() })
                .outline()
                .size(Size::Sm)
                .accent(k.danger, k.text_danger)
                .disabled(retrying || self.retry.is_none())
                .with(|e| e.min_w(74.0).justify_center());
            if let Some(handler) = &self.retry {
                retry = retry.on_press(handler.clone());
            }
            buttons = buttons.child(retry.build(k));
        }
        const PAD: f32 = 10.0;
        let drag = self.tree_state.toast_drag;
        let drag_access = Rc::clone(&self.tree_access);
        let slide = Curve::tween_proportional(0.23, Easing::cubic(0.22, 1.0, 0.36, 1.0));
        let fade_curve = Curve::tween_proportional(0.17, Easing::cubic(0.0, 0.0, 0.58, 1.0));
        let mut presence = Transition::offset(0.0, 12.0).combined(Transition::opacity());
        if self.tree_state.toast_exit != 0.0 {
            // 105% of the card, which is narrower than the region by its padding.
            presence.removal.offset = Vec2::new(self.tree_state.toast_exit * -1.05 * 2.0 * PAD, 0.0);
            presence.removal.offset_fraction = Vec2::new(self.tree_state.toast_exit * 1.05, 0.0);
        }
        let card = col()
            .key(format!("{}-tree-toast", self.key))
            .role("alertdialog")
            .label(title.clone())
            .w_full()
            .gap(10.0)
            .padding(12.0)
            .radius(12.0)
            .fill(k.base)
            .unselectable()
            .offset(drag, 0.0)
            .offset_motion(if drag == 0.0 { slide } else { Anim::INSTANT })
            .animated_changes()
            .on_drag(move |s: &mut S, d: &mut Drag, _: &mut Tx| {
                let st = drag_access(s);
                match d.phase {
                    Phase::Down => st.toast_drag = 0.0,
                    Phase::Move => st.toast_drag = d.dx,
                    Phase::Up if d.dx.abs() >= 40.0 => st.dismiss_toast(d.dx.signum()),
                    _ => st.toast_drag = 0.0,
                }
            })
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(12.0).fill(fade(k.danger_tint, 0.5)).inert())
            .child(
                say(title, weight(BASE.lh(19.0), 520.0).tracking(-0.012 * 14.0), k.text_danger).wrap().wrap_anywhere(),
            )
            .child(buttons);
        // The region carries the motion: a card alone would leave with it at once.
        el().key(format!("{}-tree-toasts", self.key))
            .role("region")
            .label(labels.file_notifications.clone())
            .w_full()
            .shrink_by(0.0)
            .px(PAD)
            .pt(8.0)
            .pb(10.0)
            .animated_changes()
            .transition(presence)
            .transition_motion(slide, slide)
            .transition_opacity_motion(fade_curve, fade_curve)
            .child(ringed(card, 0.3, k.danger, SHADOW_LG))
    }
}

#[expect(clippy::too_many_arguments, reason = "the tree takes the block's state and its callbacks")]
fn build_artifacts_tree<'a, S: 'static>(
    key: &str,
    state: &'a FileTreeState,
    access: impl for<'b> Fn(&'b mut S) -> &'b mut FileTreeState + 'static,
    paths: FileTreeIndex,
    matches: bool,
    fallback: bool,
    current: Option<String>,
    directory: String,
    labels: &'a Labels,
    block: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState>,
    options: &ArtifactsOptions,
    k: &Theme,
) -> El {
    let theme = *k;
    let icon_options = options.clone();
    let select_access = Rc::clone(&block);
    let expanded_access = Rc::clone(&block);
    let selected_label = current.clone();
    let label_key = format!("{key}-name");
    let mut tree = FileTree::new(key, state, access)
        .paths(paths)
        .compact_folders(!fallback)
        .sticky_folders(true)
        .default_expand_all(matches)
        .label(labels.files.clone())
        .directory(directory)
        .on_select_handler(Rc::new(move |path: String| {
            let access = Rc::clone(&select_access);
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                moved(s, tx, &access, |state| state.open_file(path.clone()));
            })
        }))
        .render_icon(move |item| (!item.directory).then(|| options_file_icon(&item.path, &icon_options, 16.0, &theme)))
        .render_label(move |item| {
            (!item.directory).then(|| {
                let selected = selected_label.as_deref() == Some(item.path.as_str());
                let style = weight(SM, if selected { 500.0 } else { 400.0 });
                row().min_w(0.0).grow(1.0).shrink().child(
                    ArtifactsFileLabel::new(format!("{label_key}-{}", item.path), item.label.clone())
                        .style(style)
                        .build(&theme),
                )
            })
        });
    if fallback && !matches {
        tree = tree.on_expanded_change(move |s: &mut S, paths: Vec<String>| {
            (expanded_access)(s).expanded = paths.into_iter().collect();
        });
    }
    if let Some(current) = current {
        tree = tree.selected(current);
    } else {
        tree = tree.no_selection();
    }
    tree.build(k)
}

/// The phone file sheet: a button naming the open file or folder and the sheet it opens.
pub struct ArtifactsFileSheet<'a, S: 'static> {
    key: String,
    ui: &'a Ui,
    state: &'a ArtifactsState,
    tree_state: &'a ArtifactsTreeState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    viewport_width: f32,
    viewport_height: f32,
    retry: Option<TxHandler>,
    keep_searching: Option<TxHandler>,
    access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState>,
    tree_access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ArtifactsTreeState>,
}

impl<'a, S: 'static> ArtifactsFileSheet<'a, S> {
    /// `access` and `tree_access` reach the block state and [`ArtifactsTreeState`] in your state.
    #[expect(clippy::too_many_arguments, reason = "the sheet reads every resource and writes through two accessors")]
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        tree_state: &'a ArtifactsTreeState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
        tree_access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsTreeState + 'static,
    ) -> ArtifactsFileSheet<'a, S> {
        ArtifactsFileSheet {
            key: "artifacts".into(),
            ui,
            state,
            tree_state,
            data,
            labels,
            viewport_width: 390.0,
            viewport_height: 800.0,
            retry: None,
            keep_searching: None,
            options,
            access: Rc::new(access),
            tree_access: Rc::new(tree_access),
        }
    }

    /// The start of its keys. Give each block in a window its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The window size, for the sheet's height and its layout above 640 points. The default is 390 by 800.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport_width = width;
        self.viewport_height = height;
        self
    }

    /// Runs when a failed folder or file list shows "Try again".
    pub fn on_retry<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.retry = Some(handler.into_tx_handler());
        self
    }

    /// Runs when an incomplete folder search asks to keep searching.
    pub fn on_keep_searching(mut self, handler: Option<TxHandler>) -> Self {
        self.keep_searching = handler;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location().cloned() else {
            return el().key(format!("{}-file-sheet", self.key)).size(0.0, 0.0).a11y_hidden();
        };
        let labels = self.labels;
        let resolved = resolve_location(&location);
        let readme = self.data.tree.data.as_deref().and_then(find_readme);
        let repo_state = derive_repo_state(
            Some(&resolved),
            self.data.refs.data.as_ref(),
            self.data.repo.data.as_ref(),
            readme,
            self.data.file.data.as_ref(),
        );
        let file = location.file.clone().or(repo_state.readme_path.clone());
        let path = file.clone().unwrap_or_else(|| location.path.clone());
        let name = {
            let base = base_name(&path);
            if base.is_empty() { location.repo.clone() } else { base }
        };
        let place = format!("{}\n{}", location.git_ref, location.file.clone().unwrap_or_else(|| location.path.clone()));
        let start = match &location.file {
            Some(file) => parent_path(file),
            None => location.path.clone(),
        };
        let synced = self.tree_state.sheet.place == place;
        let open = synced && self.tree_state.sheet.open;
        let rows_ready = synced && self.tree_state.sheet.rows_ready;
        let query_edit = if synced { self.tree_state.sheet.query.clone() } else { TextEdit::default() };
        let query = query_edit.text.trim().to_owned();
        let searching = !query.is_empty();
        let base = if synced { self.tree_state.sheet.base.clone() } else { start.clone() };
        let count = self.data.paths.data.as_ref().map(Vec::len);
        let reference = if repo_state.current_ref.is_empty() {
            ref_label(&location.git_ref)
        } else {
            ref_label(&repo_state.current_ref)
        };
        let description = match count {
            Some(count) => labels.file_sheet_description(&reference, count),
            None => reference,
        };

        let trigger_key = format!("{}-file-sheet-trigger", self.key);
        let trigger_aria = labels.files_button(if path.is_empty() { &location.repo } else { &path });
        let trigger_icon = match &file {
            Some(file) => options_file_icon(file, self.options, 20.0, k),
            None => glyph(&icons::FOLDER, 20.0, k.text_default),
        };
        let label_el = artifacts_label_build(format!("{}-file-sheet-trigger-name", self.key), &name, k);
        let trigger_content = press_fill_feel(
            still(row())
                .h(40.0)
                .min_w(0.0)
                .pl(12.0)
                .pr(12.0)
                .gap(8.0)
                .items_center()
                .radius(8.0)
                .fill(k.base)
                .hover_fill(k.tint)
                .focus_ring(2.0, 0.0, k.brand)
                .cursor(Cursor::Pointer)
                .unselectable()
                .child(trigger_icon)
                .child(label_el)
                .child(glyph(&icons::CARET_DOWN, 16.0, k.text_subtle)),
            k.interact,
        );
        let trigger_content = focus_line_ring(ringed(trigger_content, 1.0, k.line, SHADOW_XS), 8.0, k);
        let (ta_open, place_open, start_open) = (Rc::clone(&self.tree_access), place.clone(), start.clone());
        let open_access = Rc::clone(&self.access);
        let open_press = TxHandler::new(move |s: &mut S, _tx| {
            if !start_open.is_empty() {
                (open_access)(s).expanded.insert(start_open.clone());
            }
            let st = (ta_open)(s);
            let sheet = &mut st.sheet;
            sheet.picked = false;
            sheet.open = true;
            sheet.rows_ready = true;
            sheet.place = place_open.clone();
            sheet.query = TextEdit::default();
            sheet.base = start_open.clone();
        });
        let trigger = headless::Button::new(trigger_content)
            .label(trigger_aria)
            .has_popup(HasPopup::Dialog)
            .on_press(open_press)
            .build()
            .key(trigger_key.clone());

        if !open {
            let window = (self.viewport_width, self.viewport_height);
            closed_dialog(self.ui, format!("{}-file-sheet", self.key), window, k, layer);
            return trigger;
        }

        let current = file.clone();
        let full = self.data.paths.data.as_deref().map(index_file_tree);
        let entries = folder_lookup(self.data, full.as_ref(), &base, &location.path);
        let found = FileSearch::of(self.data);
        let (known_paths, complete) = (found.paths, found.complete);
        let recent: Vec<String> = self
            .state
            .recent_files
            .iter()
            .filter(|recent| Some(*recent) != current.as_ref())
            .filter(|recent| {
                !complete || known_paths.as_ref().is_none_or(|known| known.iter().any(|path| path == *recent))
            })
            .take(3)
            .cloned()
            .collect();

        let pick_access = Rc::clone(&self.access);
        let pick_tree = Rc::clone(&self.tree_access);
        let pick: PickPath<S> = Rc::new(move |s: &mut S, path: &str, tx: &mut Tx| {
            {
                let st = (pick_tree)(s);
                st.sheet.picked = true;
                st.sheet.open = false;
                st.sheet.rows_ready = false;
            }
            let ring = tx.by_keys();
            moved(s, tx, &pick_access, |state| {
                state.open_file(path);
                state.arrival = true;
                state.arrival_ring = ring;
            });
        });
        let go_access = Rc::clone(&self.tree_access);
        let go_block = Rc::clone(&self.access);
        let go: GoPath<S> = Rc::new(move |s: &mut S, next: &str, tx: &mut Tx| {
            if !next.is_empty() {
                (go_block)(s).expanded.insert(next.to_owned());
            }
            {
                let st = (go_access)(s);
                st.sheet.base = next.to_owned();
                st.sheet.rows_ready = true;
                st.sheet.query = TextEdit::default();
            }
            let ring = tx.focus_visible();
            tx.focus_when_shown(format!("sheet-{next}-row-0"), ring);
        });

        let name_key = self.key.clone();
        let file_row = {
            let pick = Rc::clone(&pick);
            let name_key = name_key.clone();
            let current = current.clone();
            let query = query.clone();
            let theme = *k;
            let icon_options = self.options.clone();
            let row_namespace = location.namespace.clone();
            let row_repo = location.repo.clone();
            let row_git_ref = location.git_ref.clone();
            move |row_path: &str, folder_path: Option<String>, full_label: bool| -> El {
                let pressed = Rc::clone(&pick);
                let row_path_owned = row_path.to_owned();
                let icon = options_file_icon(row_path, &icon_options, 20.0, &theme);
                let mut label_col = col().min_w(0.0).grow(1.0).shrink().child(
                    ArtifactsFileLabel::new(format!("{name_key}-{row_path}"), base_name(row_path))
                        .query(query.clone())
                        .build(&theme),
                );
                if let Some(folder) = folder_path.filter(|folder| !folder.is_empty()) {
                    label_col = label_col.child(
                        MatchedText::new(folder, query.clone())
                            .style(SM)
                            .color(theme.text_subtle)
                            .build(&theme)
                            .truncate(),
                    );
                }
                let is_current = Some(row_path_owned.as_str()) == current.as_deref();
                let content = sheet_row(&theme).child(icon).child(label_col);
                let content = if is_current { content.fill(theme.tint) } else { content };
                let name = if full_label { row_path_owned.clone() } else { base_name(row_path) };
                let mut row = headless::Button::new(content)
                    .label(name)
                    .on_press(TxHandler::new(move |s: &mut S, tx| {
                        pressed(s, &row_path_owned, tx);
                    }))
                    .build();
                if is_current {
                    row = row.current(Current::Page);
                }
                let target = Location::Repo(RepoLocation {
                    namespace: row_namespace.clone(),
                    repo: row_repo.clone(),
                    git_ref: row_git_ref.clone(),
                    tab: Tab::Files,
                    file: Some(row_path.to_owned()),
                    ..RepoLocation::default()
                });
                linked(row, &icon_options, Some(&target))
            }
        };

        let mut body = col().mx(-16.0).min_h(0.0).h((self.viewport_height * 0.85 - 136.0).max(0.0));
        let enter_pick = Rc::clone(&pick);
        let enter_paths = known_paths.clone();
        let enter_recent = self.state.recent_files.clone();
        let enter_query = query.clone();
        let edit_lens = EditLens::new(project_query::<S>(Rc::clone(&self.tree_access)));
        let search = InputGroup::new(&query_edit)
            .size(Size::Lg)
            .start(glyph(&icons::MAGNIFYING_GLASS, 20.0, k.text_subtle))
            .label(labels.find_file_by_name.clone())
            .placeholder(labels.find_file.clone())
            .edit_lens(edit_lens)
            .with(move |mut e| {
                e = e
                    .role("searchbox")
                    .spellcheck(false)
                    .autocapitalize(Autocapitalize::None)
                    .autocorrect(false)
                    .enter_key_hint(EnterKeyHint::Go);
                e.on_input_key_handler(KeyHandler::new(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                    if ev.key != Key::Enter || enter_query.trim().is_empty() {
                        return false;
                    }
                    let found = enter_paths
                        .as_deref()
                        .and_then(|paths| find_paths(paths, &enter_query, &enter_recent).into_iter().next());
                    if let Some(path) = found {
                        enter_pick(s, &path, tx);
                        return true;
                    }
                    false
                }))
            })
            .build(k);
        body = body
            .child(col().w_full().shrink().sticky_top(0.0).paint_order(10).fill(k.base).px(16.0).pb(8.0).child(search));

        let mut rows_area = col()
            .w_full()
            .min_h(0.0)
            .grow(1.0)
            .scroll(ScrollSpec::default())
            .child_exit_motion(Anim::INSTANT)
            .child_exit_opacity_motion(Anim::INSTANT);
        let sheet_skeleton = || {
            let rows = SKELETON_WIDTHS
                .iter()
                .take(6)
                .enumerate()
                .map(|(i, width)| ArtifactsSkeletonText::new(*width / 2.0).delay(i as f64 * 0.08).build(k));
            col().w_full().gap(16.0).py(12.0).px(16.0).children(rows)
        };
        if rows_ready {
            if searching && known_paths.is_none() {
                let pending = resource_state(
                    None::<&Resource<Vec<String>>>,
                    ResourceStateOptions::new(labels.read_file_list_failed.clone())
                        .loading_label(labels.reading_file_list.clone())
                        .skeleton(sheet_skeleton())
                        .labels(labels),
                    k,
                );
                rows_area = rows_area.children(pending);
            } else if searching {
                let row_builder = move |path: &str| -> El { file_row(path, Some(parent_path(path)), true) };
                let mut matches =
                    ArtifactsMatches::new(known_paths.as_deref(), &self.state.recent_files, query.clone())
                        .row(row_builder)
                        .complete(complete)
                        .folders_read(found.folders_read)
                        .walking(found.walking)
                        .footer_inset(16.0)
                        .labels(labels);
                if let Some(keep) = self.keep_searching.as_ref().filter(|_| found.can_continue) {
                    matches = matches.on_keep_searching(keep.clone());
                }
                rows_area = rows_area.child(matches.build(k));
            } else {
                if let Some(group) = ArtifactsSheetGroup::new(labels.recent_files.clone())
                    .children(recent.iter().map(|path| file_row(path, Some(parent_path(path)), false)))
                    .build(k)
                {
                    rows_area = rows_area.child(el().w_full().px(16.0).child(group));
                }
                rows_area = rows_area.child(el().w_full().px(16.0).child(sheet_path(
                    &base,
                    &location.repo,
                    labels,
                    k,
                    Rc::clone(&go),
                )));
                if let Some(entries) = entries {
                    if entries.is_empty() {
                        rows_area = rows_area.child(
                            el().w_full().px(16.0).child(
                                say(labels.empty_folder.clone(), SM, k.text_subtle)
                                    .py(24.0)
                                    .w_full()
                                    .align(rune::Align::Center),
                            ),
                        );
                    }
                    let current_name = current
                        .as_ref()
                        .filter(|current| parent_path(current) == base)
                        .map(|current| base_name(current));
                    let list_key = format!("sheet-{base}");
                    let row_base = base.clone();
                    let row_go = Rc::clone(&go);
                    let row_pick = Rc::clone(&pick);
                    let row_current = current_name.clone();
                    let row_theme = *k;
                    let row_options = self.options.clone();
                    let list = DirectoryRows::new(&entries)
                        .key(list_key)
                        .current(current_name.clone().unwrap_or_default())
                        .render(move |entry| {
                            if entry.kind == TreeEntryType::Tree {
                                let next = join_path(&row_base, &entry.name);
                                let go = Rc::clone(&row_go);
                                let content = sheet_row(&row_theme)
                                    .child(glyph(&FOLDER_FILL, 20.0, Color::srgb(0xf6821f)))
                                    .child(
                                        say(entry.name.clone(), BASE, row_theme.text_default)
                                            .truncate()
                                            .grow(1.0)
                                            .shrink(),
                                    )
                                    .child(glyph(&icons::CARET_RIGHT, 16.0, row_theme.text_subtle));
                                headless::Button::new(content)
                                    .label(entry.name.clone())
                                    .on_press(TxHandler::new(move |s: &mut S, tx| {
                                        go(s, &next, tx);
                                    }))
                                    .build()
                            } else {
                                let path = join_path(&row_base, &entry.name);
                                let pressed = Rc::clone(&row_pick);
                                let icon = options_file_icon(&path, &row_options, 20.0, &row_theme);
                                let shown = row_current.as_deref() == Some(entry.name.as_str());
                                let mut content = sheet_row(&row_theme).child(icon).child(
                                    ArtifactsFileLabel::new(
                                        format!("{name_key}-entry-{}", entry.name),
                                        entry.name.clone(),
                                    )
                                    .style(weight(BASE, if shown { 500.0 } else { 400.0 }))
                                    .build(&row_theme)
                                    .truncate()
                                    .grow(1.0)
                                    .shrink(),
                                );
                                if shown {
                                    content = content.fill(row_theme.tint);
                                }
                                headless::Button::new(content)
                                    .label(entry.name.clone())
                                    .on_press(TxHandler::new(move |s: &mut S, tx| {
                                        pressed(s, &path, tx);
                                    }))
                                    .build()
                            }
                        })
                        .build(k);
                    rows_area = rows_area.child(
                        el().w_full()
                            .child_exit_motion(Anim::INSTANT)
                            .child_exit_opacity_motion(Anim::INSTANT)
                            .child(list),
                    );
                } else {
                    let pending = resource_state(
                        None::<&Resource<Vec<String>>>,
                        ResourceStateOptions::new(if base.is_empty() {
                            labels.list_files_failed.clone()
                        } else {
                            labels.open_folder_failed(&base)
                        })
                        .loading_label(labels.reading_file_list.clone())
                        .skeleton(sheet_skeleton())
                        .labels(labels),
                        k,
                    );
                    rows_area = rows_area.children(pending);
                }
            }
        }
        body = body.child(rows_area);

        let close_tree = Rc::clone(&self.tree_access);
        let close_key = trigger_key.clone();
        let close = TxHandler::new(move |s: &mut S, tx| {
            let picked = {
                let st = (close_tree)(s);
                let picked = st.sheet.picked;
                st.sheet.open = false;
                st.sheet.rows_ready = false;
                picked
            };
            if !picked {
                let ring = tx.focus_visible();
                tx.focus(close_key.clone(), ring);
            }
        });
        LayerDialog::new(self.ui, format!("{}-file-sheet", self.key), labels.files.clone(), body, true)
            .description(description)
            .close_label(labels.close.clone())
            .viewport(self.viewport_width, self.viewport_height)
            .on_close(close)
            .build(k, layer);
        trigger
    }
}

fn artifacts_label_build(key: String, name: &str, k: &Theme) -> El {
    ArtifactsFileLabel::new(key, name).style(weight(BASE, 500.0)).build(k).grow(1.0).min_w(0.0).shrink()
}

fn folder_lookup(
    data: &ArtifactsData,
    full: Option<&FileTreeIndex>,
    path: &str,
    current_folder: &str,
) -> Option<Vec<TreeEntry>> {
    if let Some(entries) = data.walk.folders.entries(path) {
        return Some(folder_entries(entries));
    }
    if let Some(index) = full {
        return Some(folder_entries(index.entries(path).unwrap_or(&[])));
    }
    if path == current_folder {
        return data.tree.data.clone();
    }
    None
}

/// A folder's entries with folders first, then numeric-aware name order. Gitlinks are hidden.
fn folder_entries(entries: &[TreeEntry]) -> Vec<TreeEntry> {
    let mut sorted: Vec<TreeEntry> =
        entries.iter().filter(|entry| entry.kind != TreeEntryType::Gitlink).cloned().collect();
    sorted.sort_by(|a, b| {
        let (da, db) = (a.kind == TreeEntryType::Tree, b.kind == TreeEntryType::Tree);
        db.cmp(&da).then_with(|| compare_names(&a.name, &b.name))
    });
    sorted
}

/// What file search looks through: the full list, or the folders read so far when the list failed.
pub(super) struct FileSearch {
    /// `None` while the list loads.
    pub paths: Option<Vec<String>>,
    /// Every path is known.
    pub complete: bool,
    pub folders_read: usize,
    pub walking: bool,
    /// More folders can be read.
    pub can_continue: bool,
    /// A failure that "Try again" can fix.
    pub inline_error: bool,
    pub retrying: bool,
}

impl FileSearch {
    pub fn of(data: &ArtifactsData) -> FileSearch {
        let (paths, walk) = (&data.paths, &data.walk);
        if paths.data.is_some() || paths.error.is_none() {
            return FileSearch {
                paths: paths.data.clone(),
                complete: paths.data.is_some(),
                folders_read: 0,
                walking: false,
                can_continue: false,
                inline_error: false,
                retrying: false,
            };
        }
        let transient = |error: &Option<ArtifactsError>| error.as_ref().is_some_and(|error| !error.is_size_limit());
        let walk_failed = transient(&walk.error);
        FileSearch {
            paths: Some(collect_paths(&walk.folders)),
            complete: walk.complete,
            folders_read: walk.folders.len(),
            walking: walk.walking,
            can_continue: !walk.complete && !walk_failed,
            inline_error: walk_failed || (!walk.complete && transient(&paths.error)),
            retrying: paths.fetching || (walk_failed && walk.walking),
        }
    }
}

fn collect_paths(index: &FileTreeIndex) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![String::new()];
    let mut seen = HashSet::new();
    while let Some(folder) = stack.pop() {
        if !seen.insert(folder.clone()) {
            continue;
        }
        if let Some(entries) = index.entries(&folder) {
            for entry in entries {
                if entry.kind == TreeEntryType::Gitlink {
                    continue;
                }
                let path = join_path(&folder, &entry.name);
                if entry.kind == TreeEntryType::Tree {
                    stack.push(path);
                } else {
                    out.push(path);
                }
            }
        }
    }
    out
}

fn sheet_row(k: &Theme) -> El {
    press_fill_feel(
        still(row())
            .w_full()
            .min_h(48.0)
            .min_w(0.0)
            .cursor(Cursor::Pointer)
            .items_center()
            .gap(12.0)
            .px(16.0)
            .py(6.0)
            .hover_fill(k.tint)
            .focus_ring(2.0, -2.0, k.brand),
        k.interact,
    )
}

fn sheet_path<S: 'static>(base: &str, repo: &str, labels: &Labels, k: &Theme, go: GoPath<S>) -> El {
    let crumbs: Vec<&str> = if base.is_empty() { Vec::new() } else { base.split('/').collect() };
    let mut nav = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(4.0)
        .pt(12.0)
        .pb(4.0)
        .role("navigation")
        .label(labels.path.clone());
    let parts: Vec<String> =
        std::iter::once(repo.to_owned()).chain(crumbs.iter().map(|part| (*part).to_owned())).collect();
    for (index, part) in parts.iter().enumerate() {
        let target = crumbs.iter().take(index).copied().collect::<Vec<_>>().join("/");
        let last = index == crumbs.len();
        if index > 0 {
            nav = nav.child(say("/", weight(XS, 500.0), k.text_subtle).a11y_hidden());
        }
        if last {
            nav = nav.child(say(part.clone(), weight(XS, 500.0), k.text_default).current(Current::Location));
        } else {
            let go = Rc::clone(&go);
            let target_owned = target.clone();
            let button = press_ink_feel(
                headless::Button::new(say(part.clone(), weight(XS, 500.0), k.text_link).focus_ring(2.0, -2.0, k.brand))
                    .label(part.clone())
                    .on_press(TxHandler::new(move |s: &mut S, tx| {
                        go(s, &target_owned, tx);
                    }))
                    .build(),
                k,
            );
            nav = nav.child(button);
        }
    }
    nav
}
