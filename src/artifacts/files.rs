//! Folder listing, file view, file controls and finder.

use std::borrow::Cow;
use std::collections::HashSet;
use std::rc::Rc;

use rune::text::advance;
use rune::{
    Anim, AnimExt, BoolHandler, Color, Current, Cursor, Curve, El, GridTrack, Icon, IconSource, JustifySelf, Key,
    KeyEvent, LayoutHandler, LinkHandler, ScrollSpec, Shadow, Transition, Tx, TxHandler, col, el, row,
};
use rune_headless as headless;

use super::actions::StateLens;
use super::code::{MAX_LINES, artifacts_code};
use super::file_tree::FileSearch;
use super::labels::Labels;
use super::markdown::ArtifactsMarkdown;
use super::previews::{
    ArtifactsPreview, MAX_PREVIEW_BYTES, PreviewSlot, file_byte_size, find_preview_for_file, find_preview_for_path,
    options_file_icon, preview_byte_limit,
};
use super::root::{FileActionFn, moved, moved_lens, moved_replace};
use super::shared::{
    ArtifactsEmpty, ArtifactsErrorState, ArtifactsFileLabel, ArtifactsFileListRetry, ArtifactsMatches,
    ArtifactsSkeleton, ArtifactsSkeletonRows, ArtifactsSkeletonShape, ArtifactsSkeletonText, ArtifactsStatus,
    DirectoryRows, MatchedText, ResourceStateOptions, SKELETON_WIDTHS, copy_text, footer_classes,
    interactive_row_classes, is_copied, list_classes, match_row_key, on_row_key, resource_state, row_classes,
    search_morph_input_key, search_morph_trigger_key, stale_error, status_of, tipped,
};
use super::state::{ArtifactsState, ToolbarMode};
use super::types::{
    ArtifactsData, ArtifactsOptions, FileData, Location, MarkdownHref, RepoLocation, Tab, TreeEntry, TreeEntryType,
};
use super::util::RepoState;
use super::util::ResolvedLocation;
use super::util::{
    base_name, count_lines, derive_repo_state, find_paths, find_readme, format_bytes, href_for, https_remote,
    join_path, linked, parent_path, resolve_location, split_lines,
};
use crate::base::{
    EASE, SHADOW_SM, SHADOW_XS, Size, fade, focus_ring, glyph, oklab_gradient, press_emphasis_wash, press_fill_feel,
    ringed, say, say_pretty, still, toward,
};
use crate::popup::Tips;
use crate::type_::{BASE, LG, SM, XS, weight};
use crate::ui::TabStops;
use crate::{Badge, BadgeVariant, Button, ButtonVariant, Dropdown, DropdownItem, Theme, Tooltip, Ui, icons};

type Access<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut ArtifactsState>;

type RevealFn<S> = Rc<dyn Fn(&mut S, &str)>;

const DOTS_THREE_BOLD: Icon = Icon::svg(
    "dots_three_bold",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M112,60a16,16,0,1,1,16,16A16,16,0,0,1,112,60Zm16,52a16,16,0,1,0,16,16A16,16,0,0,0,128,112Zm0,68a16,16,0,1,0,16,16A16,16,0,0,0,128,180Z"/></svg>"##,
);
const FOLDER_FILL: Icon = Icon::svg(
    "folder_fill",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M216,72H131.31L104,44.69A15.88,15.88,0,0,0,92.69,40H40A16,16,0,0,0,24,56V200.62A15.41,15.41,0,0,0,39.39,216h177.5A15.13,15.13,0,0,0,232,200.89V88A16,16,0,0,0,216,72ZM40,56H92.69l16,16H40Z"/></svg>"##,
);
const TREE_STRUCTURE: Icon = Icon::svg(
    "tree_structure",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M160,112h48a16,16,0,0,0,16-16V48a16,16,0,0,0-16-16H160a16,16,0,0,0-16,16V64H128a24,24,0,0,0-24,24v32H72v-8A16,16,0,0,0,56,96H24A16,16,0,0,0,8,112v32a16,16,0,0,0,16,16H56a16,16,0,0,0,16-16v-8h32v32a24,24,0,0,0,24,24h16v16a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V160a16,16,0,0,0-16-16H160a16,16,0,0,0-16,16v16H128a8,8,0,0,1-8-8V88a8,8,0,0,1,8-8h16V96A16,16,0,0,0,160,112ZM56,144H24V112H56v32Zm104,16h48v48H160Zm0-112h48V96H160Z"/></svg>"##,
);

/// Whether a file is text or binary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Text,
    Binary,
}

/// Which view of the open file is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileViewKind {
    Preview,
    Code,
}

/// The other view offered beside the open one.
#[derive(Clone)]
pub struct AlternateAction {
    pub icon: IconSource,
    pub label: String,
    pub next: FileViewKind,
}

/// A file can be downloaded from its raw URL, or as its text. Binary text is empty, so not then.
pub fn can_download(file: &FileData) -> bool {
    file.url.is_some() || !file.is_binary
}

/// The open file's lines and size, as the header and menu show them.
pub fn file_details(file: &FileData, labels: &Labels) -> String {
    let size = format_bytes(file_byte_size(file));
    if file.is_binary {
        return size;
    }
    let count = file.line_count.unwrap_or_else(|| count_lines(&file.file.contents));
    format!("{} · {size}", labels.lines(count))
}

/// The path the toolbar and phone sheet act on: the open file, or the folder's README.
pub fn displayed_file_path(state: &ArtifactsState, data: &ArtifactsData) -> Option<String> {
    let location = state.repo_location()?;
    if location.tab != Tab::Files {
        return None;
    }
    let resolved = resolve_location(location);
    let readme = data.tree.data.as_deref().and_then(find_readme);
    let repo_state = derive_repo_state(
        Some(&resolved),
        data.refs.data.as_ref(),
        data.repo.data.as_ref(),
        readme,
        data.file.data.as_ref(),
    );
    if let Some(file) = resolved.file.as_deref().filter(|file| !file.is_empty()) {
        return repo_state.open_file.as_ref().map(|_| file.to_owned());
    }
    repo_state.readme_path
}

/// Borrowed view of the open file, avoiding cloning large `FileData` when its path already matches.
pub(crate) struct FileViewRef<'a> {
    pub(crate) data: Option<Cow<'a, FileData>>,
    pub(crate) kind: Option<FileKind>,
    pub(crate) size: u64,
    pub(crate) large_text: bool,
    pub(crate) preview: Option<ArtifactsPreview>,
    pub(crate) view: Option<FileViewKind>,
    pub(crate) alternate: Option<AlternateAction>,
}

pub(crate) fn file_view_ref<'a>(
    state: &ArtifactsState,
    data: &'a ArtifactsData,
    options: &ArtifactsOptions,
    path: Option<&str>,
    labels: &Labels,
) -> FileViewRef<'a> {
    let loaded = data.file.data.as_ref();
    let file: Option<Cow<'a, FileData>> = match (path, loaded) {
        (Some(path), Some(loaded)) if loaded.path == path => Some(Cow::Borrowed(loaded)),
        (Some(path), Some(loaded)) => {
            let mut file = loaded.clone();
            file.path = path.to_owned();
            Some(Cow::Owned(file))
        }
        _ => None,
    };
    let size = loaded.map(file_byte_size).unwrap_or(0);
    let kind = file.as_deref().map(|file| if file.is_binary { FileKind::Binary } else { FileKind::Text });
    let large_text = kind == Some(FileKind::Text) && size > MAX_PREVIEW_BYTES;
    let preview = file.as_deref().and_then(|file| {
        let found = find_preview_for_file(&options.previews, file).cloned()?;
        if large_text && size > preview_byte_limit(Some(&found)) { None } else { Some(found) }
    });
    let resolved = state.repo_location().map(resolve_location);
    let plain = resolved.as_ref().is_some_and(|location| location.plain);
    let view = if preview.is_some() && !(kind == Some(FileKind::Text) && plain) {
        Some(FileViewKind::Preview)
    } else if kind == Some(FileKind::Text) {
        Some(FileViewKind::Code)
    } else {
        None
    };
    let alternate = match (&preview, kind) {
        (Some(preview), Some(FileKind::Text)) => Some(if view == Some(FileViewKind::Preview) {
            AlternateAction { icon: (&icons::CODE).into(), label: labels.show_code.clone(), next: FileViewKind::Code }
        } else {
            AlternateAction {
                icon: (&icons::EYE).into(),
                label: preview.label.clone().unwrap_or_else(|| labels.show_preview.clone()),
                next: FileViewKind::Preview,
            }
        }),
        _ => None,
    };
    FileViewRef { data: file, kind, size, large_text, preview, view, alternate }
}

/// The morph key the path bar uses for the finder.
///
/// Keep `prefix` stable while the finder opens and closes so the width animates.
/// Include the open file or folder in `prefix` when the trigger must reset after a file opens.
pub fn finder_morph_key(prefix: &str) -> String {
    format!("{prefix}-finder")
}

/// The part of the file controls the open finder fills, measured so its width can animate.
pub(super) fn finder_cell_key(controls_key: &str) -> String {
    format!("{controls_key}-cell")
}

/// The finder field's key, for Arrow Down and Arrow Up.
pub fn finder_input_key(prefix: &str) -> String {
    search_morph_input_key(&finder_morph_key(prefix))
}

/// The finder trigger's key, for Escape.
pub fn finder_trigger_key(prefix: &str) -> String {
    search_morph_trigger_key(&finder_morph_key(prefix))
}

/// Keys in the finder field: Enter opens the best match, Arrow Down focuses the first row.
pub fn finder_input_key_handler<S: 'static>(
    controls_key: String,
    access: impl for<'a> Fn(&'a mut S) -> &'a mut ArtifactsState + 'static,
    paths: Option<Vec<String>>,
    recent: Vec<String>,
) -> impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool {
    let access: Access<S> = Rc::new(access);
    move |s: &mut S, event: &KeyEvent, tx: &mut Tx| match event.key {
        Key::Enter => {
            let state = access(s);
            let query = state.finder_query.text.trim().to_owned();
            if query.is_empty() {
                return false;
            }
            let matches = find_paths(paths.as_deref().unwrap_or(&[]), &query, &recent);
            let Some(first) = matches.first() else {
                return false;
            };
            let ring = tx.by_keys();
            let refused = moved(s, tx, &access, |state| {
                state.open_file(first.clone());
                state.arrival = true;
                state.arrival_ring = ring;
            });
            if refused {
                let stop = finder_stop_key(&controls_key);
                access(s).focus_stop = Some(stop.clone());
                tx.focus(stop, false);
            }
            true
        }
        Key::Down => {
            tx.focus(match_row_key(&controls_key, 0), true);
            true
        }
        _ => false,
    }
}

struct Ctx<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    width: f32,
    arrived: bool,
    on_download: Option<FileActionFn<S>>,
    on_view_raw: Option<FileActionFn<S>>,
}

impl<'a, S: 'static> Ctx<'a, S> {
    fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> Ctx<'a, S> {
        Ctx {
            ui,
            state,
            data,
            options,
            labels,
            access: Rc::new(access),
            key: "artifacts".into(),
            width: 1024.0,
            arrived: false,
            on_download: None,
            on_view_raw: None,
        }
    }

    fn refresh(&self) -> TxHandler {
        let access = Rc::clone(&self.access);
        TxHandler::new(move |s: &mut S, _: &mut Tx| access(s).refresh())
    }

    fn link_targets(&self, location: &ResolvedLocation) -> (LinkHandler, Option<MarkdownHref>) {
        let tree: Rc<Option<Vec<TreeEntry>>> = Rc::new(self.data.tree.data.clone());
        let paths: Rc<Option<Vec<String>>> = Rc::new(self.data.paths.data.clone());
        let href = if self.options.get_href.is_some() {
            let options = self.options.clone();
            let namespace = location.namespace.clone();
            let repo = location.repo.clone();
            let git_ref = location.git_ref.clone();
            let folder = location.path.clone();
            let tree = Rc::clone(&tree);
            let paths = Rc::clone(&paths);
            Some(Rc::new(move |id: &str| {
                let target = id.trim_end_matches('/').to_owned();
                let known = if parent_path(&target) == folder {
                    tree.as_ref()
                        .as_ref()
                        .and_then(|entries| entries.iter().find(|entry| entry.name == base_name(&target)))
                        .map(|entry| entry.kind == TreeEntryType::Tree)
                } else {
                    None
                };
                let directory = id.ends_with('/')
                    || known.unwrap_or_else(|| {
                        paths
                            .as_ref()
                            .as_ref()
                            .is_some_and(|paths| paths.iter().any(|path| path.starts_with(&format!("{target}/"))))
                    });
                let next = if directory {
                    RepoLocation {
                        namespace: namespace.clone(),
                        repo: repo.clone(),
                        git_ref: git_ref.clone(),
                        tab: Tab::Files,
                        path: target,
                        ..RepoLocation::default()
                    }
                } else {
                    RepoLocation {
                        namespace: namespace.clone(),
                        repo: repo.clone(),
                        git_ref: git_ref.clone(),
                        tab: Tab::Files,
                        file: Some(target),
                        ..RepoLocation::default()
                    }
                };
                href_for(&options, Some(&Location::Repo(next)))
            }) as MarkdownHref)
        } else {
            None
        };
        let access = Rc::clone(&self.access);
        let namespace = location.namespace.clone();
        let repo = location.repo.clone();
        let git_ref = location.git_ref.clone();
        let folder = location.path.clone();
        let handler = LinkHandler::new(move |s: &mut S, id: &str, tx: &mut Tx| {
            if is_external(id) {
                let _ = tx.open_url(id);
                return;
            }
            let target = id.trim_end_matches('/').to_owned();
            let known = if parent_path(&target) == folder {
                tree.as_ref()
                    .as_ref()
                    .and_then(|entries| entries.iter().find(|entry| entry.name == base_name(&target)))
                    .map(|entry| entry.kind == TreeEntryType::Tree)
            } else {
                None
            };
            let directory = id.ends_with('/')
                || known.unwrap_or_else(|| {
                    paths
                        .as_ref()
                        .as_ref()
                        .is_some_and(|paths| paths.iter().any(|path| path.starts_with(&format!("{target}/"))))
                });
            let next = if directory {
                RepoLocation {
                    namespace: namespace.clone(),
                    repo: repo.clone(),
                    git_ref: git_ref.clone(),
                    tab: Tab::Files,
                    path: target,
                    ..RepoLocation::default()
                }
            } else {
                RepoLocation {
                    namespace: namespace.clone(),
                    repo: repo.clone(),
                    git_ref: git_ref.clone(),
                    tab: Tab::Files,
                    path: parent_path(&target),
                    file: Some(target),
                    ..RepoLocation::default()
                }
            };
            let ring = tx.by_keys();
            moved(s, tx, &access, |state| {
                state.navigate(Some(Location::Repo(next)));
                state.arrival_ring = ring;
            });
        });
        (handler, href)
    }
}

/// The entries in the open folder, followed by its README when present.
pub struct ArtifactsFiles<'a, S: 'static> {
    ctx: Ctx<'a, S>,
    empty_actions: Option<El>,
}

impl<'a, S: 'static> ArtifactsFiles<'a, S> {
    /// `access` reaches the block's state in your state.
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> ArtifactsFiles<'a, S> {
        ArtifactsFiles { ctx: Ctx::new(ui, state, data, options, labels, access), empty_actions: None }
    }

    /// Gives this view its own key prefix.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.ctx.key = key.into();
        self
    }

    /// The width the block lays itself out in.
    pub fn width(mut self, points: f32) -> Self {
        self.ctx.width = points;
        self
    }

    /// The last navigation asked this view to take focus.
    pub fn arrived(mut self, arrived: bool) -> Self {
        self.ctx.arrived = arrived;
        self
    }

    /// Actions shown under the empty repository's text.
    pub fn empty_actions(mut self, actions: El) -> Self {
        self.empty_actions = Some(actions);
        self
    }

    /// Saves a file when Download is pressed. Download is hidden without it.
    pub fn on_download(mut self, handler: Option<FileActionFn<S>>) -> Self {
        self.ctx.on_download = handler;
        self
    }

    /// Opens the raw file when View raw is pressed. View raw is hidden without it.
    pub fn on_view_raw(mut self, handler: Option<FileActionFn<S>>) -> Self {
        self.ctx.on_view_raw = handler;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let ctx = self.ctx;
        let Some(location) = ctx.state.repo_location().map(resolve_location) else {
            return el();
        };
        let readme = ctx.data.tree.data.as_deref().and_then(find_readme);
        let repo_state = derive_repo_state(
            Some(&location),
            ctx.data.refs.data.as_ref(),
            ctx.data.repo.data.as_ref(),
            readme,
            ctx.data.file.data.as_ref(),
        );
        let tree = &ctx.data.tree;
        let status = if repo_state.is_empty_repo {
            ArtifactsStatus::Empty
        } else {
            status_of(Some(tree), |entries| entries.is_empty())
        };
        let prefix = ctx.key.clone();
        let view_key = format!("{prefix}-files-{}-{}-{}", location.git_ref, location.path, status_name(status));
        let mut first_row = None;
        let body = if repo_state.is_empty_repo {
            let mut empty = ArtifactsEmpty::new(ctx.labels.empty_repository.clone()).icon(glyph(
                &icons::TERMINAL,
                32.0,
                k.text_default,
            ));
            let can_clone = ctx.options.can_clone
                && ctx.data.repo.data.as_ref().and_then(|repo| https_remote(repo.remote.as_deref())).is_some();
            if can_clone {
                let description = if ctx.options.allow_write_tokens {
                    ctx.labels.empty_repository_hint.clone()
                } else {
                    ctx.labels.clone_hint.clone()
                };
                empty = empty.description(description);
            }
            if let Some(actions) = self.empty_actions {
                empty = empty.contents(actions);
            }
            empty.build(k)
        } else {
            let path = location.path.clone();
            let title = if path.is_empty() {
                ctx.labels.list_files_failed.clone()
            } else {
                ctx.labels.open_folder_failed(&path)
            };
            let refresh = ctx.refresh();
            let skeleton = files_skeleton(k);
            if let Some(state) = resource_state(
                Some(tree),
                ResourceStateOptions::new(title.clone())
                    .skeleton(skeleton)
                    .on_retry(refresh.clone())
                    .labels(ctx.labels),
                k,
            ) {
                state
            } else {
                let entries = tree.data.as_deref().unwrap_or(&[]);
                let mut body = col().w_full().min_w(0.0);
                if let Some(banner) = stale_error(Some(tree), &title, Some(refresh.clone()), Some(ctx.labels), k) {
                    body = body.child(banner);
                }
                if entries.is_empty() {
                    body = body.child(
                        ArtifactsEmpty::new(ctx.labels.empty_folder.clone())
                            .icon(glyph(&icons::FOLDER, 32.0, k.text_default))
                            .build(k),
                    );
                } else {
                    let list_key = format!("{prefix}-files-{}-{}", location.git_ref, path);
                    first_row = Some(format!("{list_key}-row-0"));
                    let folder = path.clone();
                    let labels = ctx.labels;
                    let access = Rc::clone(&ctx.access);
                    let labels = labels.clone();
                    let options = ctx.options.clone();
                    let theme = *k;
                    let row_location = location.clone();
                    let entry_prefix = prefix.to_owned();
                    let rows = DirectoryRows::new(entries)
                        .render(move |entry| {
                            entry_row(entry, &entry_prefix, &folder, &row_location, &labels, &access, &options, &theme)
                        })
                        .key(list_key)
                        .build(k);
                    body = body.child(rows);
                }
                if let Some(section) = readme_section(&ctx, &location, &repo_state, k, layer) {
                    body = body.child(section);
                }
                body
            }
        };
        let ready = status != ArtifactsStatus::Loading;
        let mut root = col()
            .key(view_key)
            .w_full()
            .min_w(0.0)
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .no_scroll_anchor()
            .child(body);
        if ctx.arrived && ready {
            let access = Rc::clone(&ctx.access);
            let target = first_row.unwrap_or_else(|| format!("{prefix}-files-focus"));
            root = root.on_mount(move |s: &mut S, tx: &mut Tx| {
                let state = access(s);
                state.arrival = false;
                let ring = state.arrival_ring;
                state.arrival_ring = false;
                tx.focus(target.clone(), ring);
            });
        }
        root
    }
}

/// The open file: its details, a Preview / Code switch, Copy path, Download, then the contents.
pub struct ArtifactsFileView<'a, S: 'static> {
    ctx: Ctx<'a, S>,
    toolbar: bool,
    readme: bool,
}

impl<'a, S: 'static> ArtifactsFileView<'a, S> {
    /// `access` reaches the block's state in your state.
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> ArtifactsFileView<'a, S> {
        ArtifactsFileView { ctx: Ctx::new(ui, state, data, options, labels, access), toolbar: true, readme: false }
    }

    /// Gives this view its own key prefix.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.ctx.key = key.into();
        self
    }

    /// The width the block lays itself out in.
    pub fn width(mut self, points: f32) -> Self {
        self.ctx.width = points;
        self
    }

    /// The last navigation asked this view to take focus.
    pub fn arrived(mut self, arrived: bool) -> Self {
        self.ctx.arrived = arrived;
        self
    }

    /// Keeps the inline header. Set to false when using the path bar.
    pub fn toolbar(mut self, toolbar: bool) -> Self {
        self.toolbar = toolbar;
        self
    }

    /// Shows the open folder's README instead of `location.file`.
    pub fn readme(mut self, readme: bool) -> Self {
        self.readme = readme;
        self
    }

    /// Saves a file when Download is pressed. Download is hidden without it.
    pub fn on_download(mut self, handler: Option<FileActionFn<S>>) -> Self {
        self.ctx.on_download = handler;
        self
    }

    /// Opens the raw file when View raw is pressed. View raw is hidden without it.
    pub fn on_view_raw(mut self, handler: Option<FileActionFn<S>>) -> Self {
        self.ctx.on_view_raw = handler;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let ctx = self.ctx;
        let Some(location) = ctx.state.repo_location().map(resolve_location) else {
            return el();
        };
        let readme_entry = ctx.data.tree.data.as_deref().and_then(find_readme);
        let repo_state = derive_repo_state(
            Some(&location),
            ctx.data.refs.data.as_ref(),
            ctx.data.repo.data.as_ref(),
            readme_entry,
            ctx.data.file.data.as_ref(),
        );
        let file = if self.readme {
            repo_state.readme_path.clone()
        } else {
            location.file.clone().filter(|file| !file.is_empty())
        };
        let Some(path) = file else {
            if self.readme && ctx.data.tree.data.is_none() && ctx.data.tree.error.is_none() {
                return file_view_skeleton(k, self.toolbar, true, ctx.width);
            }
            return el();
        };
        let name = base_name(&path);
        let view_state = file_view_ref(ctx.state, ctx.data, ctx.options, Some(&path), ctx.labels);
        let resource = &ctx.data.file;
        let status = status_of(Some(resource), |_| false);
        let data = view_state.data.as_deref();
        let lines = match (data, view_state.view) {
            (Some(data), Some(FileViewKind::Code)) if !view_state.large_text => split_lines(&data.file.contents),
            _ => Vec::new(),
        };
        let line_count = lines.len();
        let show_key = format!("{}\u{1f}{path}", location.git_ref);
        let show_all = ctx.state.show_all_lines.as_deref() == Some(show_key.as_str());
        let truncated = line_count > MAX_LINES && !show_all;
        let is_folder = !self.readme
            && data.is_none()
            && resource.error.as_ref().is_some_and(|error| {
                error.code == Some(super::types::ErrorCode::IsDirectory)
                    || ctx
                        .data
                        .paths
                        .data
                        .as_ref()
                        .is_some_and(|paths| paths.iter().any(|entry| entry.starts_with(&format!("{path}/"))))
            });
        let prefix = ctx.key.clone();
        let view_key = format!("{prefix}-file-{}-{}-{}", location.git_ref, path, status_name(status));
        let focus_self = view_key.clone();
        let section_key = format!("{prefix}-code-{}-{path}", location.git_ref);
        let ready = status != ArtifactsStatus::Loading;
        let is_code = view_state.view == Some(FileViewKind::Code) && !view_state.large_text;
        let mut parts: Vec<El> = Vec::new();
        if let Some(state) = resource_state(
            Some(resource),
            ResourceStateOptions::new(ctx.labels.open_file_failed(&name))
                .skeleton(file_view_skeleton(k, self.toolbar, self.readme, ctx.width))
                .on_retry(ctx.refresh())
                .labels(ctx.labels),
            k,
        ) {
            parts.push(state);
        } else if let Some(data) = data {
            let mut shared_file: Option<Rc<FileData>> = None;
            let mut share_file = || {
                Rc::clone(shared_file.get_or_insert_with(|| match &view_state.data {
                    Some(Cow::Owned(file)) => Rc::new(file.clone()),
                    _ => Rc::new(data.clone()),
                }))
            };
            if let Some(banner) = stale_error(
                Some(resource),
                &ctx.labels.open_file_failed(&name),
                Some(ctx.refresh()),
                Some(ctx.labels),
                k,
            ) {
                parts.push(banner);
            }
            if self.toolbar && !(self.readme && ctx.width <= 640.0) {
                let mut header = section_title(k, false);
                let mut left = row().min_w(0.0).grow(1.0).shrink().items_center().gap(8.0);
                if self.readme {
                    left = left.child(
                        row()
                            .min_w(0.0)
                            .items_center()
                            .gap(6.0)
                            .child(options_file_icon(&path, ctx.options, 14.0, k))
                            .child(
                                ArtifactsFileLabel::new(format!("{}-name", ctx.key), &name)
                                    .style(weight(XS, 600.0))
                                    .build(k),
                            ),
                    );
                }
                left = left.child(say(file_details(data, ctx.labels), XS, k.text_default).truncate().min_w(0.0));
                header = header.child(left);
                let mut right = row().shrink_by(0.0).items_center().gap(4.0);
                if let (Some(preview), Some(_)) = (&view_state.preview, &view_state.alternate) {
                    right = right.child(view_tabs(
                        &prefix,
                        &ctx.labels.view,
                        preview.label.as_deref().unwrap_or(&ctx.labels.preview),
                        &ctx.labels.code,
                        view_state.view,
                        location.plain,
                        false,
                        &path,
                        Rc::clone(&ctx.access),
                        ctx.ui.tab_stops.clone(),
                        k,
                    ));
                }
                if ctx.width > 640.0 {
                    right = right.child(copy_path_button(&ctx, &path, k, layer));
                    if can_download(data)
                        && let Some(download) = &ctx.on_download
                    {
                        let download = Rc::clone(download);
                        let file = share_file();
                        let button = Button::icon_only(&icons::DOWNLOAD_SIMPLE, ctx.labels.download.clone())
                            .variant(ButtonVariant::Ghost)
                            .size(Size::Sm)
                            .on_press(move |s: &mut S, tx: &mut Tx| download(s, &file, tx))
                            .build(k);
                        let key = format!("{}-download", ctx.key);
                        right = right.child(tipped(ctx.ui, &key, ctx.labels.download.clone(), button, k, layer));
                    }
                }
                header = header.child(right);
                parts.push(header);
            }
            match view_state.view {
                Some(FileViewKind::Preview) => {
                    if let Some(preview) = view_state.preview.as_ref() {
                        let (link, link_href) = ctx.link_targets(&location);
                        let download_cb = if can_download(data) {
                            ctx.on_download.as_ref().map(|download| {
                                let download = Rc::clone(download);
                                let file = share_file();
                                TxHandler::new(move |s: &mut S, tx: &mut Tx| download(s, &file, tx))
                            })
                        } else {
                            None
                        };
                        let mut slot = PreviewSlot::new(ctx.ui, Some(preview), data)
                            .size(view_state.size)
                            .labels(ctx.labels)
                            .on_link_handler(link)
                            .render_file_icon(ctx.options.render_file_icon.clone())
                            .render_diff(ctx.options.render_diff.clone())
                            .previews(ctx.options.previews.clone())
                            .on_download(download_cb);
                        if let Some(link_href) = link_href {
                            slot = slot.on_link_href(link_href);
                        }
                        if let Some(open) = &ctx.on_view_raw {
                            let open = Rc::clone(open);
                            let file = share_file();
                            slot = slot.on_open(move |s: &mut S, tx: &mut Tx| open(s, &file, tx));
                        }
                        if view_state.kind == Some(FileKind::Text) {
                            let access = Rc::clone(&ctx.access);
                            let target = path.clone();
                            slot = slot.on_show_code(move |s: &mut S, tx: &mut Tx| {
                                moved(s, tx, &access, |state| {
                                    show_view_in(state, &target, FileViewKind::Code);
                                });
                            });
                        }
                        parts.push(slot.width(ctx.width).build(k, layer));
                    }
                }
                Some(_) if view_state.large_text => {
                    parts.push(large_text_file(&ctx, data, view_state.size, k));
                }
                None => {
                    let description = if can_download(data) {
                        ctx.labels.binary_file_hint.clone()
                    } else {
                        ctx.labels.binary_no_download.clone()
                    };
                    parts.push(
                        ArtifactsEmpty::new(ctx.labels.binary_file.clone())
                            .icon(options_file_icon(&data.path, ctx.options, 32.0, k))
                            .description(description)
                            .build(k),
                    );
                }
                Some(FileViewKind::Code) => {
                    let shown: Vec<String> =
                        if truncated { lines.iter().take(MAX_LINES).cloned().collect() } else { lines };
                    let contents = if truncated { shown.join("\n") } else { data.file.contents.clone() };
                    let input = super::types::RenderCodeInput { path: path.clone(), contents, lines: shown, truncated };
                    let code = match &ctx.options.render_code {
                        Some(render) => render(&input, k),
                        None => artifacts_code(&input, k),
                    };
                    let section = el()
                        .key(section_key.clone())
                        .role("region")
                        .label(ctx.labels.contents_of(&name))
                        .focusable(true)
                        .tab_index(0)
                        .focus_ring(2.0, -2.0, k.brand)
                        .min_h(0.0)
                        .grow(1.0)
                        .shrink()
                        .w_full()
                        .scroll_xy()
                        .overscroll_behavior(rune::OverscrollBehavior::Contain)
                        .child(el().w_full().shrink_by(0.0).py(10.0).child(code));
                    if truncated {
                        // The section is a fragment child; the footer sits below it.
                        parts.push(section);
                        let mut footer = footer_classes(row(), k).flex_wrap().items_center().gaps(4.0, 8.0).child(say(
                            ctx.labels.showing_lines(MAX_LINES, line_count),
                            XS,
                            k.text_subtle,
                        ));
                        let mut actions = row().items_center().gap(8.0);
                        let access = Rc::clone(&ctx.access);
                        let key = show_key.clone();
                        let focus = section_key.clone();
                        actions = actions.child(
                            Button::new(ctx.labels.show_all_lines(line_count))
                                .size(Size::Sm)
                                .on_press(move |s: &mut S, tx: &mut Tx| {
                                    access(s).show_all_lines = Some(key.clone());
                                    tx.focus(focus.clone(), false);
                                })
                                .build(k),
                        );
                        if can_download(data)
                            && let Some(download) = &ctx.on_download
                        {
                            let download = Rc::clone(download);
                            let file = share_file();
                            actions = actions.child(
                                Button::new(ctx.labels.download.clone())
                                    .variant(ButtonVariant::Ghost)
                                    .size(Size::Sm)
                                    .icon(&icons::DOWNLOAD_SIMPLE)
                                    .on_press(move |s: &mut S, tx: &mut Tx| download(s, &file, tx))
                                    .build(k),
                            );
                        }
                        footer = footer.child(actions);
                        parts.push(footer);
                    } else {
                        parts.push(section);
                    }
                }
            }
        }
        let mut root =
            col().key(view_key).w_full().min_w(0.0).items_stretch().focusable(true).focus_ring(2.0, -2.0, k.brand);
        if view_state.view == Some(FileViewKind::Preview) {
            root = root.role("region").label(ctx.labels.contents_of(&name)).focusable(true).tab_index(0);
        } else {
            root = root.tab_index(-1);
        }
        if !is_code {
            root = root.scroll(ScrollSpec::default()).overscroll_behavior(rune::OverscrollBehavior::Contain);
        } else {
            root = root.min_h(0.0);
        }
        root = root.children(parts);
        if is_folder {
            let next = RepoLocation {
                namespace: location.namespace.clone(),
                repo: location.repo.clone(),
                git_ref: location.git_ref.clone(),
                tab: Tab::Files,
                path: path.clone(),
                ..RepoLocation::default()
            };
            let access = Rc::clone(&ctx.access);
            root = root.on_mount(move |s: &mut S, tx: &mut Tx| {
                moved_replace(s, tx, &access, |state| {
                    state.navigate_replacing(Some(Location::Repo(next.clone())));
                });
            });
        } else if ctx.arrived && ready {
            let access = Rc::clone(&ctx.access);
            let target = if is_code { section_key } else { focus_self };
            root = root.on_mount(move |s: &mut S, tx: &mut Tx| {
                let state = access(s);
                state.arrival = false;
                let ring = state.arrival_ring;
                state.arrival_ring = false;
                tx.focus(target.clone(), ring);
            });
        }
        root
    }
}

/// The file toolbar between the path content and the file actions menu.
pub struct ArtifactsFileControls<'a, S: 'static> {
    ctx: Ctx<'a, S>,
    children: Vec<El>,
    finder: Option<El>,
}

impl<'a, S: 'static> ArtifactsFileControls<'a, S> {
    /// `access` reaches the block's state in your state.
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> ArtifactsFileControls<'a, S> {
        ArtifactsFileControls {
            ctx: Ctx::new(ui, state, data, options, labels, access),
            children: Vec::new(),
            finder: None,
        }
    }

    /// Gives this toolbar its own key prefix.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.ctx.key = key.into();
        self
    }

    /// The width the block lays itself out in.
    pub fn width(mut self, points: f32) -> Self {
        self.ctx.width = points;
        self
    }

    /// Adds path content, such as breadcrumbs or the file name.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// The finder morph that expands over the path content.
    pub fn finder(mut self, finder: El) -> Self {
        self.finder = Some(finder);
        self
    }

    /// Saves a file when Download is pressed. Download is hidden without it.
    pub fn on_download(mut self, handler: Option<FileActionFn<S>>) -> Self {
        self.ctx.on_download = handler;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let ctx = self.ctx;
        if ctx.width <= 640.0 {
            return el();
        }
        let Some(location) = ctx.state.repo_location().map(resolve_location) else {
            return el();
        };
        let path = displayed_file_path(ctx.state, ctx.data);
        let view_state = file_view_ref(ctx.state, ctx.data, ctx.options, path.as_deref(), ctx.labels);
        let file = view_state.data.as_deref();
        let pending = if ctx.data.file.is_loading() {
            location.file.clone().or_else(|| path.clone()).filter(|file| !file.is_empty())
        } else {
            None
        };
        let finder_open = ctx.state.finder_open;
        let finder_present = self.finder.is_some();
        let prefix = ctx.key.clone();
        let mut fading = row()
            .key(format!("{prefix}-content"))
            .min_w(0.0)
            .transition(Transition::none())
            .animated_changes()
            .frame_motion(Anim::INSTANT)
            .opacity(if finder_open { 0.0 } else { 1.0 })
            .opacity_motion(if finder_open {
                Anim::INSTANT
            } else {
                Curve::tween_proportional(0.075, EASE).delay(0.15)
            });
        if finder_present {
            fading = fading.mr(34.0);
        }
        if finder_open {
            fading = fading.inert().a11y_hidden();
        }
        // Only the row fades; the parts in it change at once.
        let mut content = row()
            .min_w(0.0)
            .grow(1.0)
            .shrink()
            .items_center()
            .gap(8.0)
            .instant_changes()
            .transition(Transition::none());
        content = content.children(self.children);
        if ctx.state.toolbar_mode == ToolbarMode::Wide {
            let preview = if let Some(pending) = &pending {
                find_preview_for_path(&ctx.options.previews, pending).cloned()
            } else if view_state.alternate.is_some() {
                view_state.preview.clone()
            } else {
                None
            };
            if let Some(preview) = preview {
                let target = path.clone().unwrap_or_default();
                content = content.child(view_tabs(
                    &prefix,
                    &ctx.labels.view,
                    preview.label.as_deref().unwrap_or(&ctx.labels.preview),
                    &ctx.labels.code,
                    view_state.view,
                    location.plain,
                    pending.is_some(),
                    &target,
                    Rc::clone(&ctx.access),
                    ctx.ui.tab_stops.clone(),
                    k,
                ));
            }
        }
        let mut grid = el()
            .min_w(0.0)
            .grow(1.0)
            .shrink()
            .grid_columns(&[GridTrack::fr(1.0)])
            .items_center()
            .child(fading.child(content).grid_place(0, 1, 0, 1));
        if let Some(finder) = self.finder {
            let cell = finder_cell_key(&prefix);
            let (lens, finder_lens) = (Rc::clone(&ctx.ui.lens), Rc::clone(&ctx.ui.lens));
            let (access, finder_cell) = (Rc::clone(&ctx.access), cell.clone());
            let finder = finder.on_layout_handler(LayoutHandler::from_erased(move |mut s, _, tx| {
                let open = access(s.reborrow().downcast()).finder_open;
                finder_lens(s).artifacts.note_finder(&finder_cell, open, tx.clock());
                tx.live_only();
            }));
            grid = grid
                .key(cell.clone())
                .on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
                    let ui = lens(s);
                    if ui.artifacts.measured_width(&cell).is_some_and(|known| (known - rect[2]).abs() < 0.01) {
                        tx.live_only();
                    } else {
                        ui.artifacts.resize_finder_cell(&cell, rect[2], tx.clock());
                    }
                }))
                .child(finder.justify_self(JustifySelf::End).grid_place(0, 1, 0, 1));
        }
        let alternate = if ctx.state.toolbar_mode == ToolbarMode::Narrow { view_state.alternate.clone() } else { None };
        let mut outer = row().min_w(0.0).grow(1.0).shrink().items_center().gap(4.0).child(grid);
        if file.is_some() || pending.is_some() {
            outer = outer.child(file_actions(&ctx, file, alternate, k, layer));
        }
        outer
    }
}

fn finder_stop_key(controls_key: &str) -> String {
    format!("{controls_key}-finder-stop")
}

/// Find a file by name: a search box over every path at the current ref.
pub struct ArtifactsFinder<'a, S: 'static> {
    ctx: Ctx<'a, S>,
    on_reveal: Option<RevealFn<S>>,
    controls_key: String,
    keep_searching: Option<TxHandler>,
}

impl<'a, S: 'static> ArtifactsFinder<'a, S> {
    /// `access` reaches the block's state in your state.
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> ArtifactsFinder<'a, S> {
        ArtifactsFinder {
            ctx: Ctx::new(ui, state, data, options, labels, access),
            on_reveal: None,
            controls_key: String::new(),
            keep_searching: None,
        }
    }

    /// Gives the finder its own key prefix.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.ctx.key = key.into();
        self
    }

    /// The width the block lays itself out in.
    pub fn width(mut self, points: f32) -> Self {
        self.ctx.width = points;
        self
    }

    /// Reveals a path in the file tree. The button is shown when the sidebar exists and this is set.
    pub fn on_reveal(mut self, handler: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_reveal = Some(Rc::new(handler));
        self
    }

    /// The key prefix of the toolbar whose search field this finder answers, for Arrow Up and Escape.
    pub fn controls_key(mut self, key: impl Into<String>) -> Self {
        self.controls_key = key.into();
        self
    }

    /// Runs when "Keep searching" is pressed.
    pub fn on_keep_searching(mut self, handler: Option<TxHandler>) -> Self {
        self.keep_searching = handler;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let ctx = self.ctx;
        let tips = Tips::new(ctx.ui, format!("{}-reveal-", ctx.key));
        if let Some(path) = tips.open() {
            Tooltip::new(ctx.ui, tips.key(path), ctx.labels.reveal_in_tree(path)).build_overlay(k, layer);
        }
        let Some(location) = ctx.state.repo_location().map(resolve_location) else {
            return el();
        };
        let readme = ctx.data.tree.data.as_deref().and_then(find_readme);
        let repo_state = derive_repo_state(
            Some(&location),
            ctx.data.refs.data.as_ref(),
            ctx.data.repo.data.as_ref(),
            readme,
            ctx.data.file.data.as_ref(),
        );
        let has_sidebar = location.tab == Tab::Files
            && (location.file.as_deref().is_some_and(|file| !file.is_empty()) || !repo_state.is_empty_repo);
        let query_raw = ctx.state.finder_query.text.clone();
        let query_trim = query_raw.trim().to_owned();
        let idle = query_trim.is_empty();
        let search = FileSearch::of(ctx.data);
        let paths = search.paths.as_deref();
        let count = paths.map_or(0, <[String]>::len);
        let complete = search.complete;
        let known: HashSet<&str> = paths.map(|paths| paths.iter().map(String::as_str).collect()).unwrap_or_default();
        let recent: Vec<String> = ctx
            .state
            .recent_files
            .iter()
            .filter(|path| {
                location.file.as_deref() != Some(path.as_str()) && (!complete || known.contains(path.as_str()))
            })
            .take(5)
            .cloned()
            .collect();
        let mut body: Option<El> = None;
        if ctx.data.paths.is_loading() && !idle {
            let skeleton =
                row().justify_center().px(16.0).py(24.0).child(ArtifactsSkeletonText::new(100.0).build(k).w(192.0));
            body = resource_state(
                Some(&ctx.data.paths),
                ResourceStateOptions::new(ctx.labels.read_file_list_failed.clone())
                    .loading_label(ctx.labels.reading_file_list.clone())
                    .skeleton(skeleton)
                    .on_retry(ctx.refresh())
                    .labels(ctx.labels),
                k,
            );
        }
        let body = body.unwrap_or_else(|| {
            let mut out = col().w_full().min_w(0.0);
            if query_trim.is_empty() {
                if !recent.is_empty() {
                    out = out.child(
                        say(ctx.labels.recent_files.clone(), weight(XS, 500.0), k.text_subtle)
                            .px(16.0)
                            .pt(12.0)
                            .pb(4.0),
                    );
                    let keys: Rc<Vec<String>> =
                        Rc::new((0..recent.len()).map(|i| match_row_key(&self.controls_key, i)).collect());
                    let mut list = list_classes(col()).role("list");
                    for (index, path) in recent.iter().enumerate() {
                        let item = finder_row(
                            path,
                            index,
                            &keys,
                            &query_raw,
                            ctx.labels,
                            &ctx.access,
                            &self.controls_key,
                            has_sidebar && self.on_reveal.is_some(),
                            index + 1 == recent.len(),
                            &self.on_reveal,
                            &tips,
                            &location,
                            ctx.options,
                            k,
                        );
                        list = list.child(
                            el().key(index.to_string())
                                .role("listitem")
                                .position_in_set(index + 1, recent.len())
                                .child(item),
                        );
                    }
                    out = out.child(list);
                }
                let text = if complete { ctx.labels.file_count(count) } else { ctx.labels.find_file_by_name.clone() };
                out = out.child(
                    col()
                        .w_full()
                        .px(16.0)
                        .py(24.0)
                        .child(say_pretty(text, SM, k.text_subtle).wrap().align(rune::Align::Center).w_full()),
                );
            } else {
                let all_matches = find_paths(paths.unwrap_or(&[]), &query_raw, &ctx.state.recent_files);
                let limit = if ctx.state.finder_limit_query == query_raw { ctx.state.finder_limit.max(1) } else { 50 };
                let visible = all_matches.len().min(limit);
                let keys: Rc<Vec<String>> =
                    Rc::new((0..visible).map(|i| match_row_key(&self.controls_key, i)).collect());
                let row_keys = Rc::clone(&keys);
                let row_total = visible;
                let row_query = query_raw.clone();
                let row_labels = ctx.labels.clone();
                let row_access = Rc::clone(&ctx.access);
                let row_prefix = self.controls_key.clone();
                let row_reveal = self.on_reveal.clone();
                let row_tips = tips.clone();
                let show_sidebar = has_sidebar && self.on_reveal.is_some();
                let theme = *k;
                let row_options = ctx.options.clone();
                let row_location = location.clone();
                let access = Rc::clone(&ctx.access);
                let query_for_limit = query_raw.clone();
                let matches = ArtifactsMatches::new(paths, &ctx.state.recent_files, query_raw.clone())
                    .precomputed_matches(all_matches)
                    .row_indexed(move |index, path| {
                        finder_row(
                            path,
                            index,
                            &row_keys,
                            &row_query,
                            &row_labels,
                            &row_access,
                            &row_prefix,
                            show_sidebar,
                            index + 1 == row_total,
                            &row_reveal,
                            &row_tips,
                            &row_location,
                            &row_options,
                            &theme,
                        )
                    })
                    .key(self.controls_key.clone())
                    .row_keys(false)
                    .limit(limit)
                    .complete(complete)
                    .folders_read(search.folders_read)
                    .walking(search.walking)
                    .labels(ctx.labels)
                    .on_show_more(move |s: &mut S, next: usize| {
                        let state = access(s);
                        state.finder_limit_query = query_for_limit.clone();
                        state.finder_limit = next;
                    });
                let matches = if let Some(keep) = self.keep_searching.clone().filter(|_| search.can_continue) {
                    matches.on_keep_searching(keep)
                } else {
                    matches
                };
                out = out.child(matches.build(k));
            }
            if search.inline_error {
                out = out.child(
                    ArtifactsFileListRetry::new()
                        .on_retry(ctx.refresh())
                        .retrying(search.retrying)
                        .labels(ctx.labels)
                        .build(k),
                );
            }
            out
        });
        col().w_full().min_w(0.0).child(body)
    }
}

fn status_name(status: ArtifactsStatus) -> &'static str {
    match status {
        ArtifactsStatus::Loading => "loading",
        ArtifactsStatus::Error => "error",
        ArtifactsStatus::Empty => "empty",
        ArtifactsStatus::Ready => "ready",
    }
}

fn is_external(href: &str) -> bool {
    let lower = href.to_ascii_lowercase();
    lower.starts_with("http:") || lower.starts_with("https:") || lower.starts_with("mailto:")
}

fn show_view_in(state: &mut ArtifactsState, path: &str, view: FileViewKind) {
    let Some(location) = state.repo_location() else {
        return;
    };
    let next = RepoLocation {
        namespace: location.namespace.clone(),
        repo: location.repo.clone(),
        git_ref: location.git_ref.clone(),
        tab: Tab::Files,
        path: parent_path(path),
        file: Some(path.to_owned()),
        plain: view == FileViewKind::Code,
        ..RepoLocation::default()
    };
    state.navigate(Some(Location::Repo(next)));
    state.arrival = false;
}

fn section_title(k: &Theme, top: bool) -> El {
    row()
        .w_full()
        .min_w(0.0)
        .min_h(40.0)
        .items_center()
        .gap(8.0)
        .px(16.0)
        .py(6.0)
        .fill(k.elevated)
        .border_sides([if top { 1.0 } else { 0.0 }, 0.0, 1.0, 0.0], k.hairline)
        .border_layout()
}

fn files_skeleton(k: &Theme) -> El {
    ArtifactsSkeletonRows::new(6, |index| {
        let delay = index as f64 * 0.08;
        let width = SKELETON_WIDTHS[index % SKELETON_WIDTHS.len()] / 2.5;
        row_classes(row(), k)
            .child(ArtifactsSkeletonShape::new().size(16.0, 16.0).radius(4.0).delay(delay).build(k))
            .child(ArtifactsSkeletonText::new(width).delay(delay).build(k).grow(1.0).shrink().min_w(0.0))
    })
    .build(k)
}

fn file_view_skeleton(k: &Theme, toolbar: bool, readme: bool, width: f32) -> El {
    let mut out = col().w_full().min_w(0.0);
    if toolbar && !(readme && width <= 640.0) {
        let mut header = section_title(k, false);
        header = header.child(
            row()
                .min_w(0.0)
                .grow(1.0)
                .shrink()
                .items_center()
                .gap(8.0)
                .child(ArtifactsSkeletonText::new(100.0).size(Size::Xs).build(k).w(96.0)),
        );
        if width > 640.0 {
            header = header.child(
                row()
                    .shrink_by(0.0)
                    .items_center()
                    .gap(4.0)
                    .child(ArtifactsSkeletonShape::new().size(26.0, 26.0).radius(6.0).build(k))
                    .child(ArtifactsSkeletonShape::new().size(26.0, 26.0).radius(6.0).build(k)),
            );
        }
        out = out.child(header);
    }
    let mut rows = col().w_full().py(10.0);
    for index in 0..12 {
        let delay = index as f64 * 0.05;
        let mut line = row()
            .h(20.0)
            .items_center()
            .gap(16.0)
            .px(16.0)
            .child(ArtifactsSkeletonShape::new().size(12.0, 8.0).delay(delay).build(k));
        if index % 4 != 3 {
            let width = SKELETON_WIDTHS[index % SKELETON_WIDTHS.len()] * 0.8;
            line = line.child(
                el().grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .child(ArtifactsSkeletonShape::new().width(width).delay(delay).build(k).h(8.0)),
            );
        }
        rows = rows.child(line);
    }
    out.child(rows)
}

fn readme_title(name: &str, path: &str, key: &str, options: &ArtifactsOptions, k: &Theme) -> El {
    section_title(k, true)
        .child(options_file_icon(path, options, 14.0, k))
        .child(ArtifactsFileLabel::new(format!("{key}-readme-title-{path}"), name).style(weight(XS, 600.0)).build(k))
}

fn readme_section<S: 'static>(
    ctx: &Ctx<'_, S>,
    location: &ResolvedLocation,
    repo_state: &RepoState,
    k: &Theme,
    layer: &mut Vec<El>,
) -> Option<El> {
    let entry = repo_state.readme.as_ref()?;
    let readme_path = repo_state.readme_path.as_ref()?;
    let resource = &ctx.data.file;
    let state = file_view_ref(ctx.state, ctx.data, ctx.options, Some(readme_path), ctx.labels);
    if let Some(error) = resource.error.as_ref().filter(|_| state.data.is_none()) {
        return Some(
            ArtifactsErrorState::new()
                .title(ctx.labels.readme_failed(&entry.name))
                .error(error)
                .retrying(resource.fetching)
                .labels(ctx.labels)
                .on_retry(ctx.refresh())
                .build(k),
        );
    }
    let Some(file) = state.data.as_deref() else {
        let mut body = col()
            .w_full()
            .gap(8.0)
            .px(24.0)
            .py(20.0)
            .child(ArtifactsSkeletonText::new(40.0).size(Size::Base).build(k).w_full());
        for (index, base) in SKELETON_WIDTHS.iter().take(4).enumerate() {
            let width = base + 25.0;
            body = body.child(ArtifactsSkeletonText::new(width).delay(index as f64 * 0.08).build(k).w_full());
        }
        return Some(
            ArtifactsSkeleton::new()
                .labels(ctx.labels)
                .child(readme_title(&entry.name, readme_path, &ctx.key, ctx.options, k))
                .child(body)
                .build(k),
        );
    };
    let body = if state.large_text && state.preview.is_none() {
        large_text_file(ctx, file, state.size, k)
    } else {
        let (link, link_href) = ctx.link_targets(location);
        let fallback = ArtifactsMarkdown::new(file.file.contents.clone(), file.path.clone())
            .plain(true)
            .labels(ctx.labels)
            .build(k);
        let mut shared_file: Option<Rc<FileData>> = None;
        let mut share_file = || Rc::clone(shared_file.get_or_insert_with(|| Rc::new(file.clone())));
        let download_cb = if can_download(file) {
            ctx.on_download.as_ref().map(|download| {
                let download = Rc::clone(download);
                let file = share_file();
                TxHandler::new(move |s: &mut S, tx: &mut Tx| download(s, &file, tx))
            })
        } else {
            None
        };
        let mut slot = PreviewSlot::new(ctx.ui, state.preview.as_ref(), file)
            .size(state.size)
            .labels(ctx.labels)
            .on_link_handler(link)
            .render_file_icon(ctx.options.render_file_icon.clone())
            .render_diff(ctx.options.render_diff.clone())
            .previews(ctx.options.previews.clone())
            .on_download(download_cb)
            .fallback(fallback);
        if let Some(link_href) = link_href {
            slot = slot.on_link_href(link_href);
        }
        if let Some(open) = &ctx.on_view_raw {
            let open = Rc::clone(open);
            let file = share_file();
            slot = slot.on_open(move |s: &mut S, tx: &mut Tx| open(s, &file, tx));
        }
        slot.width(ctx.width).build(k, layer)
    };
    Some(
        col()
            .role("region")
            .label(entry.name.clone())
            .w_full()
            .min_w(0.0)
            .child(readme_title(&entry.name, readme_path, &ctx.key, ctx.options, k))
            .child(body),
    )
}

#[expect(clippy::too_many_arguments, reason = "the row reads the block's inputs")]
fn entry_row<S: 'static>(
    entry: &TreeEntry,
    key: &str,
    folder: &str,
    location: &ResolvedLocation,
    labels: &Labels,
    access: &Access<S>,
    options: &ArtifactsOptions,
    k: &Theme,
) -> El {
    let is_folder = entry.kind == TreeEntryType::Tree;
    let path = join_path(folder, &entry.name);
    let mut inner = row().grow(1.0).shrink().min_w(0.0).items_center().gap(10.0);
    if is_folder {
        inner = inner
            .child(glyph(&FOLDER_FILL, 16.0, k.brand).shrink_by(0.0))
            .child(say(entry.name.clone(), SM, k.text_default).truncate().min_w(0.0).grow(1.0).shrink());
    } else {
        inner = inner.child(options_file_icon(&path, options, 16.0, k)).child(
            ArtifactsFileLabel::new(format!("{key}-files-entry-{}", entry.name), &entry.name)
                .style(SM)
                .build(k)
                .min_w(0.0)
                .grow(1.0)
                .shrink(),
        );
    }
    if entry.kind == TreeEntryType::Gitlink {
        inner = inner.child(Badge::new(labels.submodule.clone(), BadgeVariant::Outline).build(k));
    } else if entry.kind == TreeEntryType::Symlink {
        inner = inner.child(Badge::new(labels.symlink.clone(), BadgeVariant::Outline).build(k));
    }
    if entry.kind == TreeEntryType::Gitlink {
        return row_classes(row(), k).child(inner);
    }
    let base = interactive_row_classes(row_classes(row(), k), k);
    let access = Rc::clone(access);
    let target = path.clone();
    let press = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
        let ring = tx.by_keys();
        moved(s, tx, &access, |state| {
            if is_folder {
                state.open_folder(target.clone());
            } else {
                state.open_file(target.clone());
            }
            state.arrival = true;
            state.arrival_ring = ring;
        });
    });
    let target = if is_folder {
        Location::Repo(RepoLocation {
            namespace: location.namespace.clone(),
            repo: location.repo.clone(),
            git_ref: location.git_ref.clone(),
            tab: Tab::Files,
            path: path.clone(),
            ..RepoLocation::default()
        })
    } else {
        Location::Repo(RepoLocation {
            namespace: location.namespace.clone(),
            repo: location.repo.clone(),
            git_ref: location.git_ref.clone(),
            tab: Tab::Files,
            file: Some(path.clone()),
            ..RepoLocation::default()
        })
    };
    let row_el = headless::Button::new(base.child(inner)).on_press(press).build();
    linked(row_el, options, Some(&target))
}

fn copy_path_button<S: 'static>(ctx: &Ctx<'_, S>, path: &str, k: &Theme, layer: &mut Vec<El>) -> El {
    let key = format!("{}-copy-{path}", ctx.key);
    let copied = is_copied(ctx.ui, &key);
    let label = if copied { ctx.labels.copied.clone() } else { ctx.labels.copy_path.clone() };
    let icon: IconSource = if copied { (&icons::CHECK).into() } else { (&icons::COPY).into() };
    let ui_lens = Rc::clone(&ctx.ui.lens);
    let state_for_copy: StateLens = super::actions::state_lens({
        let access = Rc::clone(&ctx.access);
        move |s| access(s)
    });
    let text = path.to_owned();
    let copy_key = key.clone();
    let press = TxHandler::from_erased(move |_s, tx| {
        copy_text(Rc::clone(&ui_lens), Rc::clone(&state_for_copy), &copy_key, &text, 1.6, tx);
    });
    let button =
        Button::icon_only(icon, label.clone()).variant(ButtonVariant::Ghost).size(Size::Sm).on_press(press).build(k);
    tipped(ctx.ui, &key, label, button, k, layer)
}

fn large_text_file<S: 'static>(ctx: &Ctx<'_, S>, file: &FileData, size: u64, k: &Theme) -> El {
    let count = if file.is_binary { 0 } else { file.line_count.unwrap_or_else(|| count_lines(&file.file.contents)) };
    let action_h = if ctx.width >= 640.0 { 32.0 } else { 40.0 };
    let mut buttons = row().flex_wrap().justify_center().gap(8.0);
    let mut has_buttons = false;
    if let Some(view_raw) = &ctx.on_view_raw {
        let view_raw = Rc::clone(view_raw);
        let data = file.clone();
        buttons = buttons.child(primary_trailing_button(
            ctx.labels.view_raw.clone(),
            &icons::ARROW_SQUARE_OUT,
            action_h,
            TxHandler::new(move |s: &mut S, tx: &mut Tx| view_raw(s, &data, tx)),
            k,
        ));
        has_buttons = true;
    }
    if let Some(download) = &ctx.on_download {
        let download = Rc::clone(download);
        let data = file.clone();
        buttons = buttons.child(
            Button::new(ctx.labels.download.clone())
                .variant(ButtonVariant::Secondary)
                .icon(&icons::DOWNLOAD_SIMPLE)
                .on_press(move |s: &mut S, tx: &mut Tx| download(s, &data, tx))
                .with(move |e| e.min_h(action_h))
                .build(k),
        );
        has_buttons = true;
    }
    let words = col()
        .items_center()
        .gap(10.0)
        .child(
            say_pretty(ctx.labels.open_as_plain_text.clone(), weight(LG, 600.0), k.text_default)
                .role("heading")
                .level(2)
                .align(rune::Align::Center)
                .wrap()
                .wrap_anywhere(),
        )
        .child(
            say_pretty(format!("{} · {}", format_bytes(size), ctx.labels.lines(count)), BASE, k.text_subtle)
                .wrap()
                .align(rune::Align::Center)
                .max_w(560.0),
        );
    let mut outer = col()
        .w_full()
        .min_w(0.0)
        .items_center()
        .gap(20.0)
        .px(16.0)
        .py(if ctx.width >= 640.0 { 80.0 } else { 48.0 })
        .child(options_file_icon(&file.path, ctx.options, 36.0, k))
        .child(words)
        .child(
            say_pretty(ctx.labels.large_file_hint.clone(), SM, k.text_subtle)
                .wrap()
                .align(rune::Align::Center)
                .max_w(288.0)
                .mt(-8.0),
        );
    if has_buttons {
        outer = outer.child(buttons);
    }
    outer
}

fn primary_trailing_button(label: String, icon: &'static Icon, height: f32, press: TxHandler, k: &Theme) -> El {
    let tone = k.brand;
    let (top, start) = (toward(tone, 1.0, 0.3), toward(tone, 1.0, 0.15));
    let lit = Shadow { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: top, inset: true };
    let hovered = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners([6.0; 4]);
    let hovered = oklab_gradient(hovered.fill(tone), top, tone);
    let body = row()
        .items_center()
        .justify_center()
        .gap(6.0)
        .h(height)
        .px(8.0)
        .radius(6.0)
        .unselectable()
        .cursor(Cursor::Pointer);
    let e = oklab_gradient(body.fill(tone), start, tone);
    let e = ringed(e, 1.0, toward(tone, 0.0, 0.1), SHADOW_XS)
        .box_shadow(lit)
        .hover_group_pointer()
        .press_group()
        .child(hovered.group_opacity(0.0, 1.0).inert())
        .child(press_emphasis_wash(tone, [6.0; 4]))
        .child(say(label.clone(), weight(XS, 500.0), k.text_on_brand))
        .child(glyph(icon, 12.0, k.text_on_brand));
    headless::Button::new(focus_ring(still(e), k)).label(label).on_press(press).build()
}

#[allow(clippy::too_many_arguments)]
fn view_tabs<S: 'static>(
    prefix: &str,
    view_label: &str,
    preview_label: &str,
    code_label: &str,
    current: Option<FileViewKind>,
    plain: bool,
    inert: bool,
    path: &str,
    access: Access<S>,
    stops: TabStops,
    k: &Theme,
) -> El {
    let selected = match current {
        Some(FileViewKind::Preview) => 0,
        Some(FileViewKind::Code) => 1,
        None if plain => 1,
        None => 0,
    };
    let font = weight(XS, 500.0);
    let labels_text = [preview_label.to_owned(), code_label.to_owned()];
    let widths: Vec<f32> = labels_text.iter().map(|text| advance(text, font) + 16.0).collect();
    let total: f32 = widths.iter().sum();
    let indicator_x: f32 = widths.iter().take(selected).sum();
    let indicator_w = widths.get(selected).copied().unwrap_or(0.0);
    let indicator = el()
        .key(format!("{prefix}-view-indicator"))
        .absolute(0.0, 0.0)
        .offset(indicator_x, 0.0)
        .offset_motion(Curve::tween_proportional(0.2, EASE))
        .w(indicator_w)
        .animated_width(indicator_w, Curve::tween_proportional(0.2, EASE))
        .h(26.0)
        .radius(6.0)
        .fill(k.base)
        .paint_order(1)
        .transition(Transition::none())
        .animated_changes()
        .frame_motion(Anim::INSTANT)
        .inert()
        .a11y_hidden();
    let indicator = ringed(indicator, 1.0, k.line, SHADOW_SM);
    let track = el().absolute(0.0, 0.0).w(total).h(26.0).radius(6.0).fill(k.recessed).inert().a11y_hidden();
    let lens = super::actions::state_lens({
        let access = Rc::clone(&access);
        move |s: &mut S| access(s)
    });
    let path = path.to_owned();
    let tabs_key = format!("{prefix}-view-tabs");
    let tab_labels: Vec<&str> = labels_text.iter().map(String::as_str).collect();
    let entry = stops.entry(&tabs_key, selected, &tab_labels);
    let tab_entry = format!("{tabs_key}-tab-{entry}");
    let item_key = tabs_key.clone();
    let items = labels_text.into_iter().enumerate().map(|(index, label)| {
        let trigger = row()
            .h(26.0)
            .items_center()
            .px(8.0)
            .radius(6.0)
            .cursor(Cursor::Pointer)
            .focus_ring(2.0, -2.0, k.brand)
            .child(say(label.clone(), font, k.text_default).nowrap());
        let (stops, item_key) = (stops.clone(), item_key.clone());
        let trigger = trigger.chain_on_focus_change_handler(BoolHandler::from_erased(move |_, on, _| {
            stops.note_focus(&item_key, index, on);
        }));
        headless::TabItem::new(index.to_string(), label).trigger(trigger)
    });
    let tabs = headless::Tabs::new(tabs_key)
        .label(view_label)
        .selected(selected)
        .activation(headless::TabActivation::Manual)
        .tabs(items)
        .tablist(
            row()
                .h(34.0)
                .items_center()
                .gap(0.0)
                .px(2.0)
                .py(4.0)
                .ml(-2.0)
                .mt(-4.0)
                .paint_order(2)
                .w_fit()
                .focus_group_active(tab_entry),
        );
    let mut tabs = tabs;
    tabs = tabs.on_select_handler(Rc::new(move |s, index, _, tx| {
        let next = if index == 1 { FileViewKind::Code } else { FileViewKind::Preview };
        moved_lens(s, tx, &lens, |state| show_view_in(state, &path, next));
    }));
    let mut outer = el()
        .h(26.0)
        .w(total)
        .shrink_by(0.0)
        .mr(4.0)
        .radius(6.0)
        .child(track)
        .child(indicator)
        .child(tabs.build_tablist());
    outer = outer.transition(Transition::none());
    if inert {
        outer = outer.inert().a11y_hidden();
    }
    ringed(outer, 1.0, fade(k.hairline, 0.7), &[])
}

fn file_actions<S: 'static>(
    ctx: &Ctx<'_, S>,
    file: Option<&FileData>,
    alternate: Option<AlternateAction>,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let labels = ctx.labels;
    let prefix = &ctx.key;
    let menu_key = format!("{prefix}-file-menu");
    let open = file.is_some() && ctx.state.file_menu_open;
    let copy_key = file.map(|file| format!("{prefix}-file-menu-copy-{}", file.path));
    let copied = copy_key.as_deref().is_some_and(|key| is_copied(ctx.ui, key));
    let icon: IconSource = if copied { (&icons::CHECK).into() } else { (&DOTS_THREE_BOLD).into() };
    let mut trigger = Button::icon_only(icon, labels.file_actions.clone())
        .variant(ButtonVariant::Ghost)
        .size(Size::Sm)
        .icon_size(14.0);
    if file.is_some() {
        if open {
            let tint = k.tint;
            trigger = trigger.with(move |e| e.fill(tint));
        }
    } else {
        trigger = trigger.disabled(true).ink(k.text_default).with(|e| e.layer_opacity(1.0).busy(true));
    }
    let trigger = trigger.build(k);
    let tip = Tooltip::new(ctx.ui, format!("{menu_key}-tip"), labels.file_actions.clone()).disabled(open);
    let Some(file) = file else {
        return tip.build(trigger, k, layer);
    };
    let access = Rc::clone(&ctx.access);
    let mut menu = Dropdown::new(ctx.ui, menu_key.clone(), labels.file_actions.clone(), open)
        .side_offset(6.0)
        .width(256.0)
        .on_open_change(move |s: &mut S, open| access(s).file_menu_open = open);
    let header = col()
        .key(format!("{menu_key}-label"))
        .gap(4.0)
        .pl(32.0)
        .pr(8.0)
        .py(8.0)
        .child(options_file_icon(&file.path, ctx.options, 14.0, k).absolute(8.0, 11.0))
        .child(say_pretty(base_name(&file.path), weight(SM.lh(20.0), 500.0), k.text_default).wrap().wrap_anywhere())
        .child(say(file_details(file, labels), XS, k.text_subtle));
    menu = menu.header(header, 56.0).separator();
    let item = |icon: IconSource, label: &str| {
        DropdownItem::new(label).leading(glyph(icon, 14.0, k.text_default).shrink_by(0.0))
    };
    if let Some(alternate) = alternate {
        let access = Rc::clone(&ctx.access);
        let (path, next) = (file.path.clone(), alternate.next);
        menu = menu.item(item(alternate.icon, &alternate.label).on_press(move |s: &mut S, tx: &mut Tx| {
            moved(s, tx, &access, |state| show_view_in(state, &path, next));
        }));
    }
    if let Some(key) = copy_key {
        let ui_lens = Rc::clone(&ctx.ui.lens);
        let state_lens: StateLens = super::actions::state_lens({
            let access = Rc::clone(&ctx.access);
            move |s| access(s)
        });
        let path = file.path.clone();
        menu =
            menu.item(item((&icons::COPY).into(), &labels.copy_path).on_press(TxHandler::from_erased(move |_, tx| {
                copy_text(Rc::clone(&ui_lens), Rc::clone(&state_lens), &key, &path, 1.6, tx)
            })));
    }
    if can_download(file)
        && let Some(download) = &ctx.on_download
    {
        let (download, data) = (Rc::clone(download), file.clone());
        menu = menu.item(
            item((&icons::DOWNLOAD_SIMPLE).into(), &labels.download)
                .on_press(move |s: &mut S, tx: &mut Tx| download(s, &data, tx)),
        );
    }
    let trigger = menu.build(trigger, k, layer);
    tip.build(trigger, k, layer)
}

#[allow(clippy::too_many_arguments)]
fn finder_row<S: 'static>(
    path: &str,
    index: usize,
    keys: &Rc<Vec<String>>,
    query: &str,
    labels: &Labels,
    access: &Access<S>,
    prefix: &str,
    reveal: bool,
    last: bool,
    on_reveal: &Option<RevealFn<S>>,
    tips: &Tips,
    location: &ResolvedLocation,
    options: &ArtifactsOptions,
    k: &Theme,
) -> El {
    let folder = parent_path(path);
    let name = base_name(path);
    let mut visual = row().min_w(0.0).grow(1.0).shrink().items_center().gap(10.0).pl(16.0).pr(4.0).py(10.0);
    visual = press_fill_feel(
        visual
            .cursor(Cursor::Pointer)
            .hover_fill(k.tint)
            .focus_ring(2.0, -2.0, k.brand)
            .child(options_file_icon(path, options, 16.0, k)),
        k.interact,
    );
    let mut text = row().min_w(0.0).grow(1.0).shrink().items_center();
    if !folder.is_empty() {
        text = text.child(
            row()
                .min_w(0.0)
                .shrink()
                .items_center()
                .child(
                    MatchedText::new(folder.clone(), query)
                        .style(SM)
                        .color(k.text_subtle)
                        .build(k)
                        .truncate()
                        .min_w(0.0),
                )
                .child(say("/", SM, k.text_subtle).shrink_by(0.0)),
        );
    }
    text = text.child(
        ArtifactsFileLabel::new(format!("{prefix}-finder-name-{path}"), name)
            .query(query)
            .style(SM)
            .build(k)
            .min_w(0.0)
            .grow(1.0)
            .shrink(),
    );
    visual = visual.child(text);
    let acc = Rc::clone(access);
    let stop_acc = Rc::clone(access);
    let stop_key = finder_stop_key(prefix);
    let target = path.to_owned();
    let press = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
        let ring = tx.by_keys();
        let refused = moved(s, tx, &acc, |state| {
            state.open_file(target.clone());
            state.arrival = true;
            state.arrival_ring = ring;
        });
        if refused {
            stop_acc(s).focus_stop = Some(stop_key.clone());
            tx.focus(stop_key.clone(), false);
        }
    });
    let trigger_key = finder_trigger_key(prefix);
    let input_key = finder_input_key(prefix);
    let nav_keys = Rc::clone(keys);
    let key_access = Rc::clone(access);
    let row_button = headless::Button::new(visual)
        .label(path.to_owned())
        .on_press(press)
        .build()
        .key(match_row_key(prefix, index))
        .on_key(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
            if event.key == Key::Escape {
                let state = key_access(s);
                state.close_finder();
                tx.focus(trigger_key.clone(), true);
                return true;
            }
            if event.key == Key::Up && index == 0 {
                tx.focus(input_key.clone(), true);
                tx.scroll_into_view(input_key.clone());
                return true;
            }
            on_row_key(event, nav_keys.as_slice(), index, tx)
        });
    let target = Location::Repo(RepoLocation {
        namespace: location.namespace.clone(),
        repo: location.repo.clone(),
        git_ref: location.git_ref.clone(),
        tab: Tab::Files,
        file: Some(path.to_owned()),
        ..RepoLocation::default()
    });
    let mut row_button = linked(row_button, options, Some(&target));
    if location.file.as_deref() == Some(path) {
        row_button = row_button.current(Current::Page);
    }
    let mut item = row().w_full().min_w(0.0).items_center().gap(4.0).pr(8.0).hover_group().hover_fill(k.tint);
    let mut anchor = row().grow(1.0).min_w(0.0).shrink().items_center();
    if !last {
        anchor = anchor.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout();
    }
    item = item
        .child(el().absolute(0.0, 0.0).w_full().h_full().fill(Color::TRANSPARENT).group_fill(k.tint).inert())
        .child(anchor.child(row_button));
    if reveal && let Some(reveal) = on_reveal {
        let reveal = Rc::clone(reveal);
        let target = path.to_owned();
        let button = Button::icon_only(&TREE_STRUCTURE, labels.reveal_in_tree(path))
            .variant(ButtonVariant::Ghost)
            .size(Size::Sm)
            .on_press(move |s: &mut S| reveal(s, &target))
            .with(|e| e.group_opacity(0.0, 1.0).shrink_by(0.0))
            .build(k);
        item = item.child(tips.trigger(path, button).shrink_by(0.0));
    }
    item
}
