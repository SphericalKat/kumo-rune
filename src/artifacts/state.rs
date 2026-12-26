//! What the Artifacts block remembers between frames.
//!
//! Keep one in your state and pass it to [`crate::artifacts::Artifacts`]. The
//! app owns the data; this holds the place in the block and the open controls.

use std::collections::HashSet;
use std::fmt;
use std::rc::Rc;

use rune::{StateAccess, TextEdit, Tx};

use super::actions::StateLens;
use super::diff_view::DiffViewState;
use super::file_tree::ArtifactsTreeState;
use super::types::{
    ArtifactsError, ArtifactsNavigateDetails, CompareMode, CreateMode, DiffMode, Location, NewToken, Repo,
    RepoLocation, Tab,
};

/// How wide the file toolbar lays itself out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarMode {
    /// The full toolbar. Used from 768 points wide.
    #[default]
    Wide,
    /// The compact toolbar. Used from 640 to 768 points wide, with its own sidebar toggle.
    Narrow,
    /// The phone layout. Used below 640 points wide. The branch picker and file tree open as sheets in a 56 point bar.
    Mobile,
}

/// A dialog the repository menu can open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepoDialog {
    /// The phone action sheet.
    Actions,
    /// The clone dialog. It shows the Git URL and a button that creates a token and copies the clone command.
    Clone,
    /// The fork dialog. You name the new repository and the fork handler creates it.
    Fork,
    /// The delete dialog. You type the repository name to confirm the delete handler.
    Delete,
}

/// The open tab on the compare view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompareView {
    #[default]
    Files,
    Commits,
}

/// The fields of the create or import form.
#[derive(Clone, Debug, Default)]
pub struct CreateForm {
    /// The repository name in the create, import and fork forms. The delete form holds the typed confirmation here.
    pub name: TextEdit,
    /// The repository description in the create and import forms. The fork, delete and clone forms hold the
    /// repository owner here to mark which dialog is open.
    pub description: TextEdit,
    /// The source repository URL in the import form. Only the import form uses it.
    pub url: TextEdit,
    /// The source branch in the import form. Leave it empty for the repository's default branch. Only the
    /// import form uses it.
    pub branch: TextEdit,
    /// Whether an action started from a form still runs. The form disables its fields and shows its button as busy.
    pub pending: bool,
    /// The error banner the create, import, fork, delete, clone and new-token forms show. Clearing it hides the banner.
    pub error: Option<String>,
}

/// The result of an action your app finishes later, for [`ArtifactsState::finish`].
#[derive(Clone, Debug)]
pub enum ActionResult {
    /// The repository you created, imported or forked.
    Repo(Repo),
    /// The token you created.
    Token(NewToken),
    /// You deleted the repository or revoked the token.
    Done,
}

impl From<Repo> for ActionResult {
    fn from(repo: Repo) -> ActionResult {
        ActionResult::Repo(repo)
    }
}

impl From<NewToken> for ActionResult {
    fn from(token: NewToken) -> ActionResult {
        ActionResult::Token(token)
    }
}

impl From<()> for ActionResult {
    fn from((): ()) -> ActionResult {
        ActionResult::Done
    }
}

pub(crate) type Settle = Rc<dyn Fn(StateAccess<'_>, Result<ActionResult, ArtifactsError>, &mut Tx)>;

/// The action whose button is busy, and its result once the app has it.
#[derive(Clone)]
pub(crate) struct Waiting {
    settle: Settle,
    result: Option<Result<ActionResult, ArtifactsError>>,
}

impl fmt::Debug for Waiting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Waiting").field("result", &self.result).finish_non_exhaustive()
    }
}

/// Settles an action now, or keeps its button busy until the app calls [`ArtifactsState::finish`].
pub(crate) fn answer<T: Into<ActionResult>>(
    mut s: StateAccess<'_>,
    lens: &StateLens,
    reply: Result<Option<T>, ArtifactsError>,
    settle: Settle,
    tx: &mut Tx,
) {
    let result = match reply {
        Ok(Some(value)) => Ok(value.into()),
        Err(error) => Err(error),
        Ok(None) => {
            let state = lens(s);
            state.create_form.pending = true;
            state.waiting = Some(Waiting { settle, result: None });
            return;
        }
    };
    lens(s.reborrow()).create_form.pending = false;
    settle(s, result, tx);
}

/// Runs what the block does after an action, once the app has finished it.
pub(crate) fn settle_finished(mut s: StateAccess<'_>, lens: &StateLens, tx: &mut Tx) {
    let state = lens(s.reborrow());
    if let Some(Waiting { settle, result: Some(result) }) = state.waiting.take_if(|waiting| waiting.result.is_some()) {
        state.create_form.pending = false;
        settle(s, result, tx);
    }
}

/// A location-change callback with the app state erased behind `Any`.
pub(crate) type LocationChangeHandler =
    Rc<dyn for<'a, 'b> Fn(&'a mut dyn std::any::Any, Option<Location>, ArtifactsNavigateDetails, &'b mut Tx)>;

/// A location-change callback that receives the erased app state access.
pub(crate) type LocationAccessHandler =
    Rc<dyn for<'a, 'b> Fn(StateAccess<'a>, Option<Location>, ArtifactsNavigateDetails, &'b mut Tx)>;

#[derive(Clone, Default)]
pub(crate) struct LocationHook {
    pub(crate) typed: Option<LocationChangeHandler>,
    pub(crate) access: Option<LocationAccessHandler>,
}

impl fmt::Debug for LocationHook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("LocationHook").field(&self.typed.is_some()).finish()
    }
}

/// The dialog that offers a text to copy by hand after the clipboard refused it.
#[derive(Clone, Debug, Default)]
pub(crate) struct CopyFailure {
    pub open: bool,
    pub edit: TextEdit,
    /// The control that asked for the copy.
    pub owner: Option<String>,
}

/// The place in the block and the open controls.
#[derive(Clone, Debug)]
pub struct ArtifactsState {
    /// Where the block shows. `None` is the repository list.
    pub location: Option<Location>,
    /// The location-change callback installed by the root builder.
    pub(crate) location_hook: std::cell::RefCell<LocationHook>,
    /// The repository list's search text.
    pub filter: TextEdit,
    /// Whether the repository list's search field is open. It stays open when the query is empty.
    pub filtering: bool,
    /// The file finder is open.
    pub finder_open: bool,
    /// What someone typed into the file finder.
    pub finder_query: TextEdit,
    /// Files opened lately, newest first, for the current repository and revision.
    pub recent_files: Vec<String>,
    /// The repository and revision the recent files belong to.
    pub recent_key: String,
    /// Open folders in the file tree.
    pub expanded: HashSet<String>,
    /// Whether the file tree sidebar is open. It starts open. The narrow desktop layout uses
    /// `narrow_sidebar_open` instead.
    pub sidebar_open: bool,
    /// The sidebar is open in the narrow desktop layout. It starts closed there.
    pub narrow_sidebar_open: bool,
    /// The pointer is over the sidebar button, so its divider leans the way it will move.
    pub(crate) sidebar_hover: bool,
    /// The toolbar layout for the current width. The block updates it as the width changes.
    pub toolbar_mode: ToolbarMode,
    /// The repository menu's open dialog.
    pub repo_dialog: Option<RepoDialog>,
    /// The clone popover or sheet is open.
    pub clone_open: bool,
    /// The clone popover has lost its body and leaves with the next frame.
    pub(crate) clone_emptied: bool,
    /// The repository list's New repository menu is open.
    pub new_repo_menu_open: bool,
    /// The repository switcher menu in the header is open.
    pub switcher_open: bool,
    /// The key of the branch and tag picker that is open.
    pub ref_picker_open: Option<String>,
    /// The branch picker was closed by a key, so its panel leaves at once. Cleared when the picker opens.
    pub ref_closed_at_once: bool,
    /// What you typed into the branch picker or the phone branch sheet.
    pub ref_query: TextEdit,
    /// The phone branch sheet is open.
    pub branch_sheet_open: bool,
    /// The highlighted row in the branch picker or sheet, counted across groups.
    pub ref_highlight: usize,
    /// The parent folders popover above the breadcrumbs is open.
    pub parents_open: bool,
    /// The repository description shows every line.
    pub description_expanded: bool,
    pub(crate) copy_failed: CopyFailure,
    /// The file tree remembers open folders, focus and scroll.
    pub tree: ArtifactsTreeState,
    /// The diff views remember the open options menu and changed-files browser.
    pub diff: DiffViewState,
    /// The file actions menu is open.
    pub file_menu_open: bool,
    /// The last navigation asked the next view to take focus.
    pub arrival: bool,
    /// The single invisible keyboard stop that holds the focus place after a control left.
    pub focus_stop: Option<String>,
    /// The last navigation came from the keyboard, so the arrival focus shows its ring.
    pub arrival_ring: bool,
    /// The file key whose code view shows every line.
    pub show_all_lines: Option<String>,
    /// The finder query the match limit belongs to.
    pub finder_limit_query: String,
    /// How many ranked matches the finder shows.
    pub finder_limit: usize,
    /// The token whose action sheet is open.
    pub token_sheet: Option<String>,
    /// The token whose revoke confirmation is open.
    pub token_confirm: Option<String>,
    /// The diff layout on the commit and compare views.
    pub diff_mode: DiffMode,
    /// Files opened in a diff list, by path.
    pub expanded_files: HashSet<String>,
    /// The open tab of the compare view: files or commits.
    pub compare_view: CompareView,
    /// The fields of the open create, import, fork, delete, clone or new-token form.
    pub create_form: CreateForm,
    /// Bump this to reload the current place from the app's data.
    pub generation: u64,
    pub(crate) waiting: Option<Waiting>,
    pub(crate) tab_strip: TabStrip,
    /// Whether the tabs show the edge fade: refreshed only on mount, resize and scroll, as Kumo's observer does.
    pub(crate) tab_fade: bool,
    /// The mounted tab set and labels the last overflow measurement saw.
    pub(crate) tab_sig: String,
    /// The tab before this one.
    pub(crate) tab_before: Option<Tab>,
    /// Whether the last press on a tab went back to the tab before.
    pub(crate) tab_returns: bool,
    /// The branch label's last target (Commits is open), when it last changed, and the reversing factor of that change.
    pub(crate) branch_label_open: Option<bool>,
    pub(crate) branch_label_since: f64,
    pub(crate) branch_label_factor: f32,
    /// The label turned open in this frame and keeps its opacity; the next frame starts the fade.
    pub(crate) branch_label_held: bool,
    /// Seconds left of the wait before the label fades in.
    pub(crate) branch_label_wait: f32,
}

/// How far the repository's tabs are scrolled, and how far they can go.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct TabStrip {
    pub offset: f32,
    pub max: f32,
    pub viewport: f32,
}

impl Default for ArtifactsState {
    fn default() -> ArtifactsState {
        ArtifactsState {
            location: None,
            location_hook: std::cell::RefCell::new(LocationHook::default()),
            filter: TextEdit::default(),
            filtering: false,
            finder_open: false,
            finder_query: TextEdit::default(),
            recent_files: Vec::new(),
            recent_key: String::new(),
            expanded: HashSet::new(),
            sidebar_open: true,
            narrow_sidebar_open: false,
            sidebar_hover: false,
            toolbar_mode: ToolbarMode::Wide,
            repo_dialog: None,
            clone_open: false,
            clone_emptied: false,
            new_repo_menu_open: false,
            switcher_open: false,
            ref_picker_open: None,
            ref_closed_at_once: false,
            ref_query: TextEdit::default(),
            branch_sheet_open: false,
            ref_highlight: 0,
            parents_open: false,
            description_expanded: false,
            copy_failed: CopyFailure::default(),
            tree: ArtifactsTreeState::new(),
            diff: DiffViewState::new(),
            file_menu_open: false,
            arrival: false,
            focus_stop: None,
            arrival_ring: false,
            show_all_lines: None,
            finder_limit_query: String::new(),
            finder_limit: 50,
            token_sheet: None,
            token_confirm: None,
            diff_mode: DiffMode::Split,
            expanded_files: HashSet::new(),
            compare_view: CompareView::Files,
            create_form: CreateForm::default(),
            generation: 0,
            waiting: None,
            tab_strip: TabStrip::default(),
            tab_fade: false,
            tab_sig: String::new(),
            tab_before: None,
            tab_returns: false,
            branch_label_open: None,
            branch_label_since: 0.0,
            branch_label_factor: 1.0,
            branch_label_held: false,
            branch_label_wait: 0.0,
        }
    }
}

/// Kumo's `ease-out` class on the branch label: cubic-bezier(0, 0, 0.2, 1).
pub(crate) const BRANCH_LABEL_EASE: rune::Easing = rune::Easing::cubic(0.0, 0.0, 0.2, 1.0);

/// Seconds the branch label waits before it fades in.
const BRANCH_LABEL_WAIT: f64 = 0.125;

impl ArtifactsState {
    /// Records a tab press that may switch the branch label, with the time and factor CSS uses for the new transition.
    pub(crate) fn note_branch_label(&mut self, was_open: bool, now: f64) {
        let open = self.repo_location().is_some_and(|location| location.tab == Tab::Commits);
        if self.branch_label_open != Some(was_open) {
            self.branch_label_open = Some(was_open);
            self.branch_label_since = now - 10.0;
            self.branch_label_factor = 1.0;
        }
        if open == was_open {
            return;
        }
        let since = (now - self.branch_label_since).max(0.0);
        let old_factor = self.branch_label_factor.clamp(0.0, 1.0);
        let fade = 0.075 * f64::from(old_factor);
        let active = since - if was_open { BRANCH_LABEL_WAIT } else { 0.0 };
        let p = if active <= 0.0 {
            0.0
        } else if fade <= 1e-9 {
            1.0
        } else {
            f64::from(BRANCH_LABEL_EASE.eval((active / fade).min(1.0) as f32))
        };
        let f_new = (p * f64::from(old_factor) + (1.0 - f64::from(old_factor))).abs().clamp(0.0, 1.0);
        self.branch_label_open = Some(open);
        self.branch_label_since = now;
        self.branch_label_factor = f_new as f32;
        self.branch_label_held = open;
    }

    /// Starts the fade of a held branch label with what is left of its wait.
    pub(crate) fn release_branch_label(&mut self, now: f64) {
        if self.branch_label_held {
            self.branch_label_held = false;
            self.branch_label_wait = (BRANCH_LABEL_WAIT - (now - self.branch_label_since)).max(0.0) as f32;
        }
    }

    /// The repository list, with the sidebar open and the split diff layout.
    pub fn new() -> ArtifactsState {
        ArtifactsState::default()
    }

    /// Starts at `location`, or at the repository list for `None`.
    pub fn at(location: impl Into<Option<Location>>) -> ArtifactsState {
        let mut state = ArtifactsState { location: location.into(), ..ArtifactsState::default() };
        state.sync_recent();
        state
    }

    /// Installs the erased location callback for this build.
    pub(crate) fn set_location_hook(&self, hook: LocationHook) {
        *self.location_hook.borrow_mut() = hook;
    }

    pub(crate) fn location_change(&self) -> LocationHook {
        self.location_hook.borrow().clone()
    }

    /// The open repository and where in it, if the block is in one.
    pub fn repo_location(&self) -> Option<&RepoLocation> {
        self.location.as_ref().and_then(Location::repo)
    }

    /// Goes somewhere. Closes transient controls and clears the finder when it leaves the files view.
    ///
    /// This is the app moving the block, so `Artifacts::on_location_change` does not run.
    pub fn navigate(&mut self, location: Option<Location>) {
        self.navigate_inner(location, false);
    }

    /// Goes somewhere and shows the arrival focus ring when `ring` is true.
    pub(crate) fn navigate_ring(&mut self, location: Option<Location>, ring: bool) {
        self.navigate_inner(location, ring);
    }

    /// Goes somewhere after a folder correction. The caller supplies `replace`.
    pub(crate) fn navigate_replacing(&mut self, location: Option<Location>) {
        self.navigate_inner(location, false);
    }

    fn navigate_inner(&mut self, location: Option<Location>, ring: bool) {
        let same_repo = match (&self.location, &location) {
            (Some(Location::Repo(before)), Some(Location::Repo(after))) => {
                before.repo == after.repo && before.namespace == after.namespace && before.git_ref == after.git_ref
            }
            _ => false,
        };
        let same_place = match (&self.location, &location) {
            (Some(Location::Repo(before)), Some(Location::Repo(after))) => {
                before.repo == after.repo && before.namespace == after.namespace
            }
            _ => false,
        };
        let leaving_create = matches!(&self.location, Some(Location::Create(_)));
        let same_tabs = matches!(
            (&self.location, &location),
            (Some(Location::Repo(before)), Some(Location::Repo(after)))
                if before.repo == after.repo && before.namespace == after.namespace
        );
        if !same_tabs {
            // A new repository mounts a fresh tab list, which measures its overflow again.
            self.tab_strip = TabStrip::default();
            self.tab_fade = false;
            self.tab_sig.clear();
        }
        self.location = location;

        self.new_repo_menu_open = false;
        self.arrival = true;
        self.arrival_ring = ring;
        self.switcher_open = false;
        self.ref_picker_open = None;
        self.ref_query = TextEdit::default();
        self.ref_highlight = 0;
        self.branch_sheet_open = false;
        self.parents_open = false;
        if !same_place {
            self.description_expanded = false;
        }
        self.copy_failed.open = false;
        self.file_menu_open = false;
        self.repo_dialog = None;
        self.clone_open = false;
        self.clone_emptied = false;
        self.token_sheet = None;
        self.token_confirm = None;
        if leaving_create {
            self.create_form = CreateForm::default();
        }
        if !self.on_files() {
            self.finder_open = false;
            self.finder_query.replace_text("");
        }
        if !same_repo {
            self.expanded_files.clear();
        }
        self.sync_recent();
    }

    /// Opens a repository at its root on the files tab.
    pub fn open_repo(&mut self, namespace: Option<String>, repo: impl Into<String>) {
        let mut location = RepoLocation::new(repo);
        location.namespace = namespace;
        self.navigate(Some(location.into()));
    }

    /// Opens a file at the current repository and revision.
    pub fn open_file(&mut self, path: impl Into<String>) {
        let Some(location) = self.location.as_mut().and_then(Location::repo_mut) else {
            return;
        };
        let path = path.into();
        location.tab = Tab::Files;
        location.path = path.rsplit_once('/').map_or("", |(folder, _)| folder).to_owned();
        location.file = Some(path.clone());
        location.plain = false;
        self.file_menu_open = false;
        self.finder_open = false;
        self.finder_query.replace_text("");
        self.sync_recent();
    }

    /// Opens a folder at the current repository and revision.
    pub fn open_folder(&mut self, path: impl Into<String>) {
        let Some(location) = self.location.as_mut().and_then(Location::repo_mut) else {
            return;
        };
        location.tab = Tab::Files;
        location.path = path.into();
        location.file = None;
        location.plain = false;
        self.file_menu_open = false;
        self.finder_open = false;
        self.finder_query.replace_text("");
        self.sync_recent();
    }

    /// Switches the open tab, keeping the repository and revision.
    pub fn set_tab(&mut self, tab: Tab) {
        let Some(location) = self.location.as_mut().and_then(Location::repo_mut) else {
            return;
        };
        location.tab = tab;
        if tab != Tab::Compare {
            location.base.clear();
            location.head.clear();
        }
        if tab != Tab::Commits {
            location.commit = None;
        }
        self.finder_open = false;
    }

    /// Switches branch, tag or commit, going back to the repository root.
    pub fn set_ref(&mut self, git_ref: impl Into<String>) {
        let Some(location) = self.location.as_mut().and_then(Location::repo_mut) else {
            return;
        };
        location.git_ref = git_ref.into();
        location.path.clear();
        location.file = None;
        location.commit = None;
        self.expanded.clear();
        self.sync_recent();
        self.branch_sheet_open = false;
        self.ref_picker_open = None;
        self.ref_query = TextEdit::default();
        self.ref_highlight = 0;
        self.parents_open = false;
    }

    /// Opens one commit on the commits tab.
    pub fn open_commit(&mut self, hash: impl Into<String>) {
        let Some(location) = self.location.as_mut().and_then(Location::repo_mut) else {
            return;
        };
        location.tab = Tab::Commits;
        location.commit = Some(hash.into());
    }

    /// Leaves the commit view for the history list.
    pub fn back_to_commits(&mut self) {
        if let Some(location) = self.location.as_mut().and_then(Location::repo_mut) {
            location.commit = None;
        }
    }

    /// Goes back to the repository list.
    pub fn back_to_list(&mut self) {
        self.navigate(None);
    }

    /// Flips `sidebar_open`. It does not change `narrow_sidebar_open`.
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_open = !self.sidebar_open;
    }

    /// Opens or closes a folder in the tree.
    pub fn toggle_folder(&mut self, path: impl Into<String>) {
        let path = path.into();
        if !self.expanded.remove(&path) {
            self.expanded.insert(path);
        }
    }

    /// Opens or closes one file in a diff list.
    pub fn toggle_file_expanded(&mut self, path: impl Into<String>) {
        let path = path.into();
        if !self.expanded_files.remove(&path) {
            self.expanded_files.insert(path);
        }
    }

    /// Closes the file finder and clears its text.
    pub fn close_finder(&mut self) {
        self.finder_open = false;
        self.finder_query.replace_text("");
    }

    /// Starts the create form in `mode`.
    pub fn start_create(&mut self, mode: CreateMode) {
        let namespace = self.location.as_ref().and_then(Location::namespace).map(str::to_owned);
        self.create_form = CreateForm::default();
        self.location = Some(Location::Create(super::types::CreateLocation { mode: Some(mode), namespace }));
        self.arrival = true;
        self.new_repo_menu_open = false;
    }

    /// Asks for a reload of the current place.
    pub fn refresh(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }

    /// Finishes an action whose callback returned `Ok(None)`. The busy button settles on the next frame.
    pub fn finish(&mut self, result: Result<ActionResult, ArtifactsError>) {
        if let Some(waiting) = &mut self.waiting {
            waiting.result = Some(result);
        }
    }

    /// True once the app has the result of the action that was running.
    pub(crate) fn finished(&self) -> bool {
        self.waiting.as_ref().is_some_and(|waiting| waiting.result.is_some())
    }

    /// Switches the compare view between files and commits.
    pub fn set_compare_mode(&mut self, mode: CompareMode) {
        if let Some(location) = self.location.as_mut().and_then(Location::repo_mut) {
            location.compare_mode = mode;
        }
    }

    fn on_files(&self) -> bool {
        self.location.as_ref().and_then(Location::repo).is_some_and(|location| location.tab == Tab::Files)
    }

    fn sync_recent(&mut self) {
        let target = self.location.as_ref().and_then(Location::repo).map(|location| {
            (
                format!("{}\n{}\n{}", location.namespace.as_deref().unwrap_or(""), location.repo, location.git_ref),
                location.file.clone().filter(|file| !file.is_empty()),
            )
        });
        let (key, file) = match target {
            Some((key, file)) => (key, file),
            None => (String::new(), None),
        };
        let same = key == self.recent_key;
        if !same {
            self.recent_key = key;
            self.recent_files.clear();
        }
        if let Some(file) = file
            && (!same || self.recent_files.first() != Some(&file))
        {
            self.recent_files.retain(|recent| recent != &file);
            self.recent_files.insert(0, file);
            self.recent_files.truncate(5);
        }
    }
}
