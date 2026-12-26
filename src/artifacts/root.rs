//! The root Artifacts block and its layout.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::LazyLock;

use rune::{El, IntoPressHandler, LayoutHandler, StateAccess, Tx, TxHandler, col, el};

use super::actions::{StateLens, state_lens};
use super::labels::Labels;
use super::repo_list::ArtifactsRepoList;
use super::shared::ARTIFACTS_ROOT_KEY;
use super::state::{
    ArtifactsState, LocationAccessHandler, LocationChangeHandler, LocationHook, TabStrip, settle_finished,
};
use super::types::{
    ArtifactsData, ArtifactsError, ArtifactsNavigateDetails, ArtifactsOptions, CreateRepoInput, FileData, Location,
    NewToken, Repo, RepoTarget, Tab, TokenScope,
};
use super::util::{derive_repo_state, find_readme, format_location, resolve_location};
use crate::{Theme, Ui};

static DEFAULT_LABELS: LazyLock<Labels> = LazyLock::new(Labels::default);

/// Reaches the block's state in the app's state.
pub(crate) type Access<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut ArtifactsState>;

/// A create or import action.
pub(crate) type CreateRepoFn<S> = Rc<dyn Fn(&mut S, &CreateRepoInput) -> Result<Option<Repo>, ArtifactsError>>;

/// A fork action.
pub(crate) type ForkRepoFn<S> = Rc<dyn Fn(&mut S, &str, &RepoTarget) -> Result<Option<Repo>, ArtifactsError>>;

/// A delete action.
pub(crate) type DeleteRepoFn<S> = Rc<dyn Fn(&mut S, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError>>;

/// A token mint action.
pub(crate) type CreateTokenFn<S> =
    Rc<dyn Fn(&mut S, TokenScope, &RepoTarget) -> Result<Option<NewToken>, ArtifactsError>>;

/// A token revoke action.
pub(crate) type RevokeTokenFn<S> = Rc<dyn Fn(&mut S, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError>>;

/// Saves or opens a file.
pub(crate) type FileActionFn<S> = Rc<dyn Fn(&mut S, &FileData, &mut Tx)>;

/// Draws a repository in place of the default layout.
type RepositoryLayout<'a, S> = Box<dyn FnOnce(&ArtifactsRepoParts<'a, S>, &Theme, &mut Vec<El>) -> El + 'a>;

type LocationFn<S> = Rc<dyn Fn(&mut S, Option<Location>, ArtifactsNavigateDetails, &mut Tx)>;

/// The parts of one repository, for a layout of your own with [`Artifacts::repository`].
///
/// Every part reads the same place, data and actions as the block.
#[derive(Clone)]
pub struct ArtifactsRepoParts<'a, S: 'static> {
    pub(crate) ui: &'a Ui,
    pub(crate) state: &'a ArtifactsState,
    pub(crate) data: &'a ArtifactsData,
    pub(crate) options: &'a ArtifactsOptions,
    pub(crate) labels: &'a Labels,
    pub(crate) access: Access<S>,
    pub(crate) key: String,
    pub(crate) width: f32,
    pub(crate) viewport_width: f32,
    pub(crate) viewport_height: f32,
    pub(crate) arrived: bool,
    pub(crate) fork_repo: Option<ForkRepoFn<S>>,
    pub(crate) delete_repo: Option<DeleteRepoFn<S>>,
    pub(crate) create_token: Option<CreateTokenFn<S>>,
    pub(crate) revoke_token: Option<RevokeTokenFn<S>>,
    pub(crate) load_more: Option<TxHandler>,
    pub(crate) keep_searching: Option<TxHandler>,
    pub(crate) download: Option<FileActionFn<S>>,
    pub(crate) view_raw: Option<FileActionFn<S>>,
}

/// The Artifacts block: a repository list, or one repository when the state has a repo location.
///
/// ```
/// # use kumo_rune::{ArtifactsData, ArtifactsOptions, ArtifactsState, Theme, Ui};
/// # use kumo_rune::artifacts::Artifacts;
/// # struct App { artifacts: ArtifactsState, ui: Ui }
/// # fn demo(s: &App, k: &Theme, layer: &mut Vec<rune::El>) -> rune::El {
/// let data = ArtifactsData::default();
/// let options = ArtifactsOptions::default();
/// Artifacts::new(&s.ui, &s.artifacts, &data, &options, |s: &mut App| &mut s.artifacts)
///     .build(k, layer)
/// # }
/// ```
pub struct Artifacts<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: Option<&'a Labels>,
    access: Access<S>,
    key: String,
    width: f32,
    viewport_width: f32,
    viewport_height: f32,
    repository: Option<RepositoryLayout<'a, S>>,
    create_repo: Option<CreateRepoFn<S>>,
    import_repo: Option<CreateRepoFn<S>>,
    fork_repo: Option<ForkRepoFn<S>>,
    delete_repo: Option<DeleteRepoFn<S>>,
    create_token: Option<CreateTokenFn<S>>,
    revoke_token: Option<RevokeTokenFn<S>>,
    load_more: Option<TxHandler>,
    keep_searching: Option<TxHandler>,
    download: Option<FileActionFn<S>>,
    view_raw: Option<FileActionFn<S>>,
    on_location_change: Option<LocationHook>,
    refresh_interval: Option<f32>,
}

impl<'a, S: 'static> Artifacts<'a, S> {
    /// `access` reaches the block's state in the app's state.
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> Artifacts<'a, S> {
        Artifacts {
            ui,
            state,
            data,
            options,
            labels: None,
            access: Rc::new(access),
            key: "artifacts".into(),
            width: 1024.0,
            viewport_width: 1024.0,
            viewport_height: 768.0,
            repository: None,
            create_repo: None,
            import_repo: None,
            fork_repo: None,
            delete_repo: None,
            create_token: None,
            revoke_token: None,
            load_more: None,
            keep_searching: None,
            download: None,
            view_raw: None,
            on_location_change: None,
            refresh_interval: None,
        }
    }

    /// Uses `labels` for the copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Gives this block its own key prefix, so several blocks can share a window.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The width the block lays itself out in, for its narrow layouts.
    pub fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    /// The window width in points, for sheets and dialogs. Default 1024.
    pub fn viewport_width(mut self, points: f32) -> Self {
        self.viewport_width = points;
        self
    }

    /// The window height in points, for sheets and dialogs. Default 768.
    pub fn viewport_height(mut self, points: f32) -> Self {
        self.viewport_height = points;
        self
    }

    /// Draws a repository your way, from the block's own parts. The list and create routes stay.
    pub fn repository(
        mut self,
        layout: impl FnOnce(&ArtifactsRepoParts<'a, S>, &Theme, &mut Vec<El>) -> El + 'a,
    ) -> Self {
        self.repository = Some(Box::new(layout));
        self
    }

    /// Creates a repository and returns the new one.
    ///
    /// To answer later, return `Ok(None)`. The button stays busy until you call [`ArtifactsState::finish`].
    /// The other actions work the same way.
    pub fn on_create_repo(
        mut self,
        action: impl Fn(&mut S, &CreateRepoInput) -> Result<Option<Repo>, ArtifactsError> + 'static,
    ) -> Self {
        self.create_repo = Some(Rc::new(action));
        self
    }

    /// Imports a repository and returns the new one.
    pub fn on_import_repo(
        mut self,
        action: impl Fn(&mut S, &CreateRepoInput) -> Result<Option<Repo>, ArtifactsError> + 'static,
    ) -> Self {
        self.import_repo = Some(Rc::new(action));
        self
    }

    /// Forks `repo` into `name`.
    pub fn on_fork_repo(
        mut self,
        action: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<Repo>, ArtifactsError> + 'static,
    ) -> Self {
        self.fork_repo = Some(Rc::new(action));
        self
    }

    /// Deletes `repo`.
    pub fn on_delete_repo(
        mut self,
        action: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError> + 'static,
    ) -> Self {
        self.delete_repo = Some(Rc::new(action));
        self
    }

    /// Mints a clone token.
    pub fn on_create_token(
        mut self,
        action: impl Fn(&mut S, TokenScope, &RepoTarget) -> Result<Option<NewToken>, ArtifactsError> + 'static,
    ) -> Self {
        self.create_token = Some(Rc::new(action));
        self
    }

    /// Revokes a token.
    pub fn on_revoke_token(
        mut self,
        action: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError> + 'static,
    ) -> Self {
        self.revoke_token = Some(Rc::new(action));
        self
    }

    /// Saves the open file. Download shows only with this action.
    pub fn on_download(mut self, action: impl Fn(&mut S, &FileData, &mut Tx) + 'static) -> Self {
        self.download = Some(Rc::new(action));
        self
    }

    /// Opens the raw file outside the block. View raw shows only with this action.
    pub fn on_view_raw(mut self, action: impl Fn(&mut S, &FileData, &mut Tx) + 'static) -> Self {
        self.view_raw = Some(Rc::new(action));
        self
    }

    /// Requests the next page of a list.
    pub fn on_load_more<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.load_more = Some(handler.into_tx_handler());
        self
    }

    /// Reads more folders when a file search has not seen every folder. See [`FolderWalk`](super::FolderWalk).
    pub fn on_keep_searching<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.keep_searching = Some(handler.into_tx_handler());
        self
    }

    /// Runs when the block moves to another place.
    ///
    /// `location` is where it moved; `details.replace` is true for a correction such as opening
    /// a folder named as a file. The app owns the place: setting `ArtifactsState::location` or
    /// calling `ArtifactsState::navigate` in the callback refuses or redirects the move; the
    /// callback does not run again for that app move. Moving the block through the public
    /// `ArtifactsState` methods outside the block does not run this callback.
    pub fn on_location_change(
        mut self,
        handler: impl Fn(&mut S, Option<Location>, ArtifactsNavigateDetails, &mut Tx) + 'static,
    ) -> Self {
        let handler: LocationFn<S> = Rc::new(handler);
        let typed_fn = Rc::clone(&handler);
        let typed: LocationChangeHandler = Rc::new(move |s: &mut dyn std::any::Any, location, details, tx| {
            if let Some(app) = s.downcast_mut::<S>() {
                typed_fn(app, location, details, tx);
            }
        });
        let access_fn = Rc::clone(&handler);
        let access: LocationAccessHandler = Rc::new(move |s: StateAccess<'_>, location, details, tx| {
            access_fn(s.downcast::<S>(), location, details, tx);
        });
        self.on_location_change = Some(LocationHook { typed: Some(typed), access: Some(access) });
        self
    }

    /// Reloads the current place every `seconds` while the window is visible. Unset by default.
    pub fn refresh_interval(mut self, seconds: f32) -> Self {
        self.refresh_interval = Some(seconds);
        self
    }

    /// Builds the block; dialogs go into `layer`.
    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let first_layer = layer.len();
        self.state.set_location_hook(self.on_location_change.clone().unwrap_or_default());
        self.ui.artifacts.refresh.register(&self.key, self.refresh_interval, self.ui.now);
        let refresh_due = self.ui.artifacts.refresh.due(&self.key);
        let refresh_ui = if refresh_due { Some(std::rc::Rc::clone(&self.ui.lens)) } else { None };
        let refresh_lens = if refresh_due {
            let access = std::rc::Rc::clone(&self.access);
            Some(state_lens(move |s: &mut S| access(s)))
        } else {
            None
        };
        let refresh_key = self.key.clone();
        let labels = self.labels.unwrap_or(&DEFAULT_LABELS);
        let arrived = self.state.arrival;
        let finish_access = Rc::clone(&self.access);
        let has_file_sidebar = has_file_sidebar(self.state, self.data);
        let mut root = col().key(ARTIFACTS_ROOT_KEY).w_full().min_w(0.0);
        if self.repository.is_none() && has_file_sidebar {
            root = root.h_full();
        }
        let dialog_access = Rc::clone(&self.access);
        let dialog_key = self.key.clone();
        let content = match &self.state.location {
            Some(Location::Repo(_)) => {
                let parts = ArtifactsRepoParts {
                    ui: self.ui,
                    state: self.state,
                    data: self.data,
                    options: self.options,
                    labels,
                    access: self.access,
                    key: self.key,
                    width: self.width,
                    viewport_width: self.viewport_width,
                    viewport_height: self.viewport_height,
                    arrived,
                    fork_repo: self.fork_repo,
                    delete_repo: self.delete_repo,
                    create_token: self.create_token,
                    revoke_token: self.revoke_token,
                    load_more: self.load_more,
                    keep_searching: self.keep_searching,
                    download: self.download,
                    view_raw: self.view_raw,
                };
                match self.repository {
                    Some(layout) => layout(&parts, k, layer),
                    None => super::repo_browser::ArtifactsRepoBrowser::new(parts).build(k, layer),
                }
            }
            _ => ArtifactsRepoList::new(self.ui, self.state, self.data, self.options, labels, self.access)
                .key(self.key)
                .width(self.width)
                .children(self.create_repo, self.import_repo)
                .load_more(self.load_more)
                .build(k, layer),
        };
        root = root.child(content);
        // After the content: in front of it, this element would shift the page and lose its scroll position and focus.
        if self.state.finished() {
            let access = finish_access;
            let lens = state_lens(move |s: &mut S| access(s));
            root = root.child(
                el().key("artifacts-finish").absolute(0.0, 0.0).size(1.0, 1.0).inert().a11y_hidden().on_layout_handler(
                    LayoutHandler::from_erased(move |s, _, tx| {
                        settle_finished(s, &lens, tx);
                        tx.animated();
                    }),
                ),
            );
        }
        if let (Some(ui_lens), Some(lens)) = (refresh_ui, refresh_lens) {
            root = root.child(
                el().key("artifacts-refresh")
                    .absolute(0.0, 0.0)
                    .size(1.0, 1.0)
                    .inert()
                    .a11y_hidden()
                    .on_layout_handler(LayoutHandler::from_erased(move |mut s, _, tx| {
                        let ui = ui_lens(s.reborrow());
                        ui.artifacts.refresh.clear_due(&refresh_key);
                        lens(s.reborrow()).refresh();
                        tx.animated();
                    })),
            );
        }
        let failure = &self.state.copy_failed;
        let (close, edit) = (Rc::clone(&dialog_access), Rc::clone(&dialog_access));
        let field = crate::Input::new(&failure.edit)
            .mono()
            .read_only(true)
            .label(labels.copy_failed.clone())
            .on_edit(move |s: &mut S| &mut edit(s).copy_failed.edit)
            .key(format!("{dialog_key}-copy-text"))
            .with(|e| e.select_all_on_focus(false))
            .build(k);
        let mut dialog = crate::LayerDialog::new(
            self.ui,
            format!("{dialog_key}-copy-failed"),
            labels.copy_failed.clone(),
            field,
            failure.open,
        )
        .size(crate::LayerDialogSize::Sm)
        .close_label(labels.close.clone())
        .initial_focus(format!("{dialog_key}-copy-text"))
        .on_close(move |s: &mut S| close(s).copy_failed.open = false);
        if let Some(owner) = &failure.owner {
            dialog = dialog.trigger_key(owner.clone());
        }
        dialog.build(k, layer);
        // An open dialog keeps presses from the page's own watcher. Popovers and menus use the handler themselves.
        for item in layer[first_layer..].iter_mut().filter(|item| item.handlers.on_any_press.is_none()) {
            let e = std::mem::replace(item, el());
            *item = crate::base::watch_presses(e);
        }
        self.ui.artifacts.media.finish_build();
        root
    }
}

/// What a refused move must leave as it was: scroll and view memory that belongs to the place,
/// not to the navigation controls that close while the move is asked for.
struct MoveMemory {
    tab_strip: TabStrip,
    tab_fade: bool,
    tab_sig: String,
    description_expanded: bool,
    expanded_files: HashSet<String>,
    recent_files: Vec<String>,
    recent_key: String,
}

impl MoveMemory {
    fn of(state: &ArtifactsState) -> MoveMemory {
        MoveMemory {
            tab_strip: state.tab_strip,
            tab_fade: state.tab_fade,
            tab_sig: state.tab_sig.clone(),
            description_expanded: state.description_expanded,
            expanded_files: state.expanded_files.clone(),
            recent_files: state.recent_files.clone(),
            recent_key: state.recent_key.clone(),
        }
    }

    fn restore(self, state: &mut ArtifactsState) {
        state.tab_strip = self.tab_strip;
        state.tab_fade = self.tab_fade;
        state.tab_sig = self.tab_sig;
        state.description_expanded = self.description_expanded;
        state.expanded_files = self.expanded_files;
        state.recent_files = self.recent_files;
        state.recent_key = self.recent_key;
    }
}

/// Runs a block move and calls the app's location hook in the same handler.
///
/// Returns true when the app put the place back, refusing the move.
pub(crate) fn moved<S: 'static>(
    s: &mut S,
    tx: &mut Tx,
    access: &Access<S>,
    change: impl FnOnce(&mut ArtifactsState),
) -> bool {
    moved_details(s, tx, access, ArtifactsNavigateDetails::default(), change)
}

/// Runs a block move that replaces the history entry. Returns true when refused.
pub(crate) fn moved_replace<S: 'static>(
    s: &mut S,
    tx: &mut Tx,
    access: &Access<S>,
    change: impl FnOnce(&mut ArtifactsState),
) -> bool {
    moved_details(s, tx, access, ArtifactsNavigateDetails { replace: true }, change)
}

fn moved_details<S: 'static>(
    s: &mut S,
    tx: &mut Tx,
    access: &Access<S>,
    details: ArtifactsNavigateDetails,
    change: impl FnOnce(&mut ArtifactsState),
) -> bool {
    let (before, before_location, before_expanded, before_memory) = {
        let state = access(s);
        (
            format_location(state.location.as_ref()),
            state.location.clone(),
            state.expanded.clone(),
            MoveMemory::of(state),
        )
    };
    change(access(s));
    let (after, location, hook) = {
        let state = access(s);
        (format_location(state.location.as_ref()), state.location.clone(), state.location_change().typed)
    };
    if after != before {
        if let Some(hook) = hook {
            hook(s, location, details, tx);
        }
        let state = access(s);
        if state.location == before_location {
            state.expanded = before_expanded;
            before_memory.restore(state);
            state.arrival = false;
            return true;
        }
    }
    false
}

/// Runs a block move from an erased handler and calls the app's location hook. Returns true when refused.
pub(crate) fn moved_lens(
    s: StateAccess<'_>,
    tx: &mut Tx,
    lens: &StateLens,
    change: impl FnOnce(&mut ArtifactsState),
) -> bool {
    moved_lens_details(s, tx, lens, ArtifactsNavigateDetails::default(), change)
}

fn moved_lens_details(
    mut s: StateAccess<'_>,
    tx: &mut Tx,
    lens: &StateLens,
    details: ArtifactsNavigateDetails,
    change: impl FnOnce(&mut ArtifactsState),
) -> bool {
    let (before, before_location, before_expanded, before_memory) = {
        let state = lens(s.reborrow());
        (
            format_location(state.location.as_ref()),
            state.location.clone(),
            state.expanded.clone(),
            MoveMemory::of(state),
        )
    };
    change(lens(s.reborrow()));
    let (after, location, hook) = {
        let state = lens(s.reborrow());
        (format_location(state.location.as_ref()), state.location.clone(), state.location_change().access)
    };
    if after != before {
        if let Some(hook) = hook {
            hook(s.reborrow(), location, details, tx);
        }
        let state = lens(s.reborrow());
        if state.location == before_location {
            state.expanded = before_expanded;
            before_memory.restore(state);
            state.arrival = false;
            return true;
        }
    }
    false
}

/// True when the files view has a sidebar, so the root fills its parent's height.
fn has_file_sidebar(state: &ArtifactsState, data: &ArtifactsData) -> bool {
    let Some(location) = state.repo_location() else {
        return false;
    };
    if location.tab != Tab::Files {
        return false;
    }
    let resolved = resolve_location(location);
    let readme = data.tree.data.as_ref().and_then(|entries| find_readme(entries));
    let repo_state = derive_repo_state(
        Some(&resolved),
        data.refs.data.as_ref(),
        data.repo.data.as_ref(),
        readme,
        data.file.data.as_ref(),
    );
    location.file.as_deref().is_some_and(|file| !file.is_empty()) || !repo_state.is_empty_repo
}
