//! What the Artifacts block remembers between frames.
//!
//! Keep one in your state and pass it to [`crate::artifacts::Artifacts`]. The
//! app owns the data; this holds the place in the block and the open controls.

use std::cell::RefCell;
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
use super::util::format_location;

/// How wide the file toolbar lays itself out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarMode {
    #[default]
    Wide,
    Narrow,
    Mobile,
}

/// A dialog the repository menu can open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepoDialog {
    /// The phone action sheet.
    Actions,
    Clone,
    Fork,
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
    pub name: TextEdit,
    pub description: TextEdit,
    pub url: TextEdit,
    pub branch: TextEdit,
    pub pending: bool,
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

/// A location-change callback with the app state erased.
pub(crate) type LocationChangeHandler =
    Rc<dyn Fn(&mut dyn std::any::Any, Option<Location>, ArtifactsNavigateDetails, &mut Tx)>;

#[derive(Clone, Default)]
pub(crate) struct LocationHook(Option<LocationChangeHandler>);

impl fmt::Debug for LocationHook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("LocationHook").field(&self.0.is_some()).finish()
    }
}

/// The place in the block and the open controls.
#[derive(Clone, Debug)]
pub struct ArtifactsState {
    /// Where the block shows. `None` is the repository list.
    pub location: Option<Location>,
    /// Moves waiting for the root layout to deliver to the app's callback.
    pub(crate) pending_navigation: RefCell<Vec<(Option<Location>, ArtifactsNavigateDetails)>>,
    /// The location-change callback installed by the root builder.
    pub(crate) location_hook: RefCell<LocationHook>,
    /// The repository list's search text.
    pub filter: TextEdit,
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
    pub sidebar_open: bool,
    /// The sidebar is open in the narrow desktop layout. It starts closed there.
    pub narrow_sidebar_open: bool,
    /// The pointer is over the sidebar button, so its divider leans the way it will move.
    pub(crate) sidebar_hover: bool,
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
    /// The file tree remembers open folders, focus and scroll.
    pub tree: ArtifactsTreeState,
    /// The diff views remember the open options menu and changed-files browser.
    pub diff: DiffViewState,
    /// The file actions menu is open.
    pub file_menu_open: bool,
    /// The last navigation asked the next view to take focus.
    pub arrival: bool,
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
    pub compare_view: CompareView,
    pub create_form: CreateForm,
    /// Bump this to reload the current place from the app's data.
    pub generation: u64,
    pub(crate) waiting: Option<Waiting>,
    pub(crate) tab_strip: TabStrip,
    /// The tab before this one.
    pub(crate) tab_before: Option<Tab>,
    /// Whether the last press on a tab went back to the tab before.
    pub(crate) tab_returns: bool,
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
            pending_navigation: RefCell::new(Vec::new()),
            location_hook: RefCell::new(LocationHook(None)),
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
            ref_query: TextEdit::default(),
            branch_sheet_open: false,
            ref_highlight: 0,
            parents_open: false,
            description_expanded: false,
            tree: ArtifactsTreeState::new(),
            diff: DiffViewState::new(),
            file_menu_open: false,
            arrival: false,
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
            tab_before: None,
            tab_returns: false,
        }
    }
}

impl ArtifactsState {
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
    pub(crate) fn set_location_hook(&self, hook: Option<LocationChangeHandler>) {
        *self.location_hook.borrow_mut() = LocationHook(hook);
        if self.location_hook.borrow().0.is_none() {
            self.pending_navigation.borrow_mut().clear();
        }
    }

    pub(crate) fn location_change(&self) -> Option<LocationChangeHandler> {
        self.location_hook.borrow().0.clone()
    }

    pub(crate) fn has_pending_navigation(&self) -> bool {
        !self.pending_navigation.borrow().is_empty()
    }

    pub(crate) fn take_navigation(&self) -> Option<(Option<Location>, ArtifactsNavigateDetails)> {
        let mut pending = self.pending_navigation.borrow_mut();
        if pending.is_empty() { None } else { Some(pending.remove(0)) }
    }

    fn note_navigation(&self, before: &str, details: ArtifactsNavigateDetails) {
        let after = format_location(self.location.as_ref());
        if after != before && self.location_hook.borrow().0.is_some() {
            self.pending_navigation.borrow_mut().push((self.location.clone(), details));
        }
    }

    /// The open repository and where in it, if the block is in one.
    pub fn repo_location(&self) -> Option<&RepoLocation> {
        self.location.as_ref().and_then(Location::repo)
    }

    /// Goes somewhere. Closes transient controls and clears the finder when it leaves the files view.
    pub fn navigate(&mut self, location: Option<Location>) {
        self.navigate_with_details(location, ArtifactsNavigateDetails::default());
    }

    /// Goes somewhere, replacing the history entry after a folder correction.
    pub(crate) fn navigate_replacing(&mut self, location: Option<Location>) {
        self.navigate_with_details(location, ArtifactsNavigateDetails { replace: true });
    }

    fn navigate_with_details(&mut self, location: Option<Location>, details: ArtifactsNavigateDetails) {
        let before = format_location(self.location.as_ref());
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
        self.location = location;

        self.new_repo_menu_open = false;
        self.arrival = true;
        self.arrival_ring = false;
        self.switcher_open = false;
        self.ref_picker_open = None;
        self.ref_query = TextEdit::default();
        self.ref_highlight = 0;
        self.branch_sheet_open = false;
        self.parents_open = false;
        if !same_place {
            self.description_expanded = false;
        }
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
        self.note_navigation(&before, details);
    }

    /// Opens a repository at its root on the files tab.
    pub fn open_repo(&mut self, namespace: Option<String>, repo: impl Into<String>) {
        let mut location = RepoLocation::new(repo);
        location.namespace = namespace;
        self.navigate(Some(location.into()));
    }

    /// Opens a file at the current repository and revision.
    pub fn open_file(&mut self, path: impl Into<String>) {
        let before = format_location(self.location.as_ref());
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
        self.note_navigation(&before, ArtifactsNavigateDetails::default());
    }

    /// Opens a folder at the current repository and revision.
    pub fn open_folder(&mut self, path: impl Into<String>) {
        let before = format_location(self.location.as_ref());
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
        self.note_navigation(&before, ArtifactsNavigateDetails::default());
    }

    /// Switches the open tab, keeping the repository and revision.
    pub fn set_tab(&mut self, tab: Tab) {
        let before = format_location(self.location.as_ref());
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
        self.note_navigation(&before, ArtifactsNavigateDetails::default());
    }

    /// Switches branch, tag or commit, going back to the repository root.
    pub fn set_ref(&mut self, git_ref: impl Into<String>) {
        let before = format_location(self.location.as_ref());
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
        self.note_navigation(&before, ArtifactsNavigateDetails::default());
    }

    /// Opens one commit on the commits tab.
    pub fn open_commit(&mut self, hash: impl Into<String>) {
        let before = format_location(self.location.as_ref());
        let Some(location) = self.location.as_mut().and_then(Location::repo_mut) else {
            return;
        };
        location.tab = Tab::Commits;
        location.commit = Some(hash.into());
        self.note_navigation(&before, ArtifactsNavigateDetails::default());
    }

    /// Leaves the commit view for the history list.
    pub fn back_to_commits(&mut self) {
        let before = format_location(self.location.as_ref());
        if let Some(location) = self.location.as_mut().and_then(Location::repo_mut) {
            location.commit = None;
        }
        self.note_navigation(&before, ArtifactsNavigateDetails::default());
    }

    /// Goes back to the repository list.
    pub fn back_to_list(&mut self) {
        self.navigate(None);
    }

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
        let before = format_location(self.location.as_ref());
        let namespace = self.location.as_ref().and_then(Location::namespace).map(str::to_owned);
        self.create_form = CreateForm::default();
        self.location = Some(Location::Create(super::types::CreateLocation { mode: Some(mode), namespace }));
        self.arrival = true;
        self.new_repo_menu_open = false;
        self.note_navigation(&before, ArtifactsNavigateDetails::default());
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
