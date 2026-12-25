//! History list, one commit and author labels.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use rune::time::LocalTime;
use rune::{
    Beat, Color, Cursor, El, IntoPressHandler, JustifySelf, LoopSpec, MiddleTruncate, Pixels, Sequence, SurfaceFit,
    TextDecoration, TextStyle, Tx, TxHandler, col, el, row,
};
use rune_headless as headless;

use super::diff_view::{ArtifactsDiffBrowser, ArtifactsDiffToolbar, DiffViewState, initially_expanded};
use super::labels::Labels;
use super::repo_browser::{lens_of, release_branch_label};
use super::root::moved;
use super::shared::{
    ArtifactsEmpty, ArtifactsErrorState, ArtifactsFileLabel, ArtifactsListFooter, ArtifactsSkeleton,
    ArtifactsSkeletonRows, ArtifactsSkeletonShape, ArtifactsSkeletonText, ArtifactsStatus, FocusStop,
    ResourceStateOptions, SKELETON_WIDTHS, drop_last_divider, list_classes, on_row_key, resource_state, row_classes,
    stale_error, stale_list_error, status_of, status_of_list,
};
use super::state::ArtifactsState;
use super::types::{
    ArtifactsData, ArtifactsOptions, AuthorDirectory, ChangeStatus, ChangedFile, Commit, CommitDiff, DiffFile,
    DiffMode, Location, Person, RepoLocation, Resource, ShownAuthor, Tab, Timestamp,
};
use super::util::{ResolvedLocation, linked, message_body, resolve_location, short_hash, subject_or, to_millis};
use crate::base::{EASE, On, Size, glyph, ringed, say, say_pretty, still, whole_pixels};
use crate::display::{Badge, BadgeVariant, browser_outline};
use crate::type_::{BASE, SM, XS, weight};
use crate::{Button, ButtonVariant, Link, LinkVariant, Theme, Ui, icons};

/// Reaches the block's state in the app's state.
type Access<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut ArtifactsState>;

/// Reaches the diff view's state in the app's state.
type DiffAccess<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut DiffViewState>;

/// Returns the decoded photo for an author's `avatar_url`, when the app has one.
pub type AvatarPhotos = Rc<dyn Fn(&str) -> Option<Pixels>>;

/// Where the arrow keys move focus from one row of a list.
#[derive(Clone)]
struct RowNav {
    key: String,
    rows: Rc<Vec<String>>,
    index: usize,
}

// =============================================================================
// Author: avatar, name, inline role
// =============================================================================

/// An author's avatar, name (a link when the author has an `href`) and their agent role.
pub struct ArtifactsAuthorLabel<'a> {
    person: Person,
    author: ShownAuthor,
    size: f32,
    line_height: f32,
    labels: &'a Labels,
    photo: Option<Pixels>,
}

impl<'a> ArtifactsAuthorLabel<'a> {
    /// `authors` says how the block shows the person; `labels` supplies the agent word.
    pub fn new(person: &Person, authors: &AuthorDirectory, labels: &'a Labels) -> ArtifactsAuthorLabel<'a> {
        ArtifactsAuthorLabel {
            person: person.clone(),
            author: authors.shown(person),
            size: 18.0,
            line_height: 16.0,
            labels,
            photo: None,
        }
    }

    /// Avatar side length in points. Default 18.
    pub fn size(mut self, points: f32) -> Self {
        self.size = points;
        self
    }

    /// The decoded photo for the author, drawn over the initials.
    pub fn photo(mut self, pixels: Option<Pixels>) -> Self {
        self.photo = pixels;
        self
    }

    /// Builds the label.
    pub fn build(self, k: &Theme) -> El {
        let name_style = weight(XS, 500.0);
        let name_class = k.text_default;
        let mut line = row().h(self.line_height).min_w(0.0).items_center().gap(6.0).shrink().child(avatar_view(
            &self.person,
            &self.author,
            self.size,
            true,
            self.photo,
            k,
        ));
        if let Some(href) = &self.author.href {
            line = line.child(
                Link::new(self.author.name.clone(), href.clone())
                    .variant(LinkVariant::Current)
                    .font(name_style)
                    .color(name_class)
                    .build(k)
                    .help(self.person.email.clone()),
            );
        } else {
            line = line.child(
                say(self.author.name.clone(), name_style, name_class)
                    .truncate()
                    .min_w(0.0)
                    .shrink()
                    .help(self.person.email.clone()),
            );
        }
        if self.author.agent {
            line = line.child(
                row()
                    .shrink_by(0.0)
                    .items_center()
                    .gap(6.0)
                    .child(say("\u{b7}", XS, k.text_subtle).a11y_hidden())
                    .child(say(self.labels.agent.clone(), XS, k.text_subtle)),
            );
        }
        line
    }
}

// =============================================================================
// Commits: the history
// =============================================================================

/// The commit history at the current revision, newest first, with Load more.
pub struct ArtifactsCommits<'a, S: 'static> {
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    width: f32,
    arrived: bool,
    photos: Option<AvatarPhotos>,
    load_more: Option<TxHandler>,
}

impl<'a, S: 'static> ArtifactsCommits<'a, S> {
    /// `access` reaches the block's state in the app's state.
    pub fn new(
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> ArtifactsCommits<'a, S> {
        ArtifactsCommits {
            state,
            data,
            options,
            labels,
            access: Rc::new(access),
            key: "artifacts".into(),
            width: 1024.0,
            arrived: false,
            photos: None,
            load_more: None,
        }
    }

    /// Gives this view its own key prefix.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The width the block lays itself out in, for its narrow layout. Default 1024.
    pub fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    /// The last navigation asked this view to take focus when it loads.
    pub fn arrived(mut self, arrived: bool) -> Self {
        self.arrived = arrived;
        self
    }

    /// Supplies decoded author photos by `avatar_url`.
    pub fn photos(mut self, photos: Option<AvatarPhotos>) -> Self {
        self.photos = photos;
        self
    }

    /// Requests the next page of commits.
    pub fn on_load_more<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.load_more = Some(handler.into_tx_handler());
        self
    }

    /// Builds the list.
    pub fn build(self, k: &Theme) -> El {
        let Some(location) = self.state.repo_location().map(resolve_location) else {
            return el();
        };
        let _ = location;
        let labels = self.labels;
        let commits = &self.data.commits;
        let status = status_of_list(Some(commits), |page| page.items.is_empty());
        let desktop = self.width >= 640.0;
        let items = commits.items();
        let list_key = format!("{}-commits", self.key);
        let row_keys: Rc<Vec<String>> =
            Rc::new((0..items.len()).map(|index| format!("{list_key}-row-{index}")).collect());
        let refresh = refresh_handler(&self.access);

        let mut body: Vec<El> = Vec::new();
        if let Some(error) = commits.error.as_ref().filter(|_| items.is_empty()) {
            body.push(
                ArtifactsErrorState::new()
                    .title(labels.load_commits_failed.clone())
                    .error(error)
                    .on_retry(refresh.clone())
                    .retrying(commits.fetching)
                    .labels(labels)
                    .build(k),
            );
        } else if commits.data.is_none() {
            let rows = ArtifactsSkeletonRows::new(8, |index| commit_row_skeleton(index, desktop, k)).build(k);
            body.push(ArtifactsSkeleton::new().labels(labels).child(rows).build(k));
        } else if items.is_empty() {
            body.push(
                ArtifactsEmpty::new(labels.no_commits.clone())
                    .icon(glyph(&icons::GIT_COMMIT, 32.0, k.text_default))
                    .description(labels.no_commits_hint.clone())
                    .build(k),
            );
        } else {
            if let Some(stale) =
                stale_list_error(Some(commits), &labels.load_commits_failed, Some(refresh.clone()), Some(labels), k)
            {
                body.push(stale);
            }
            let mut list = list_classes(col()).key(list_key.clone()).role("list");
            for (index, commit) in items.iter().enumerate() {
                let access = Rc::clone(&self.access);
                let mut row =
                    ArtifactsCommitRow::new(commit, self.state, self.data, self.options, labels, move |s: &mut S| {
                        access(s)
                    })
                    .width(self.width)
                    .nav(row_keys[index].clone(), Rc::clone(&row_keys), index);
                row = row.photos(self.photos.clone());
                list = list.child(
                    el().key(commit.hash.clone())
                        .role("listitem")
                        .position_in_set(index + 1, items.len())
                        .child(drop_last_divider(row.build(k), index, items.len())),
                );
            }
            body.push(list);
            let mut footer = ArtifactsListFooter::new(Some(commits), labels.load_more_commits_failed.clone())
                .retry_label(labels.retry_commits.clone())
                .retry_icon(&icons::ARROWS_CLOCKWISE)
                .labels(labels)
                .stop(FocusStop::new(self.state, lens_of(&self.access), format!("{list_key}-load-anchor")))
                .on_retry(refresh);
            if let Some(load_more) = self.load_more.clone() {
                footer = footer.on_load_more(load_more);
            }
            if let Some(footer) = footer.build(k) {
                body.push(footer);
            }
        }

        let ready = status != ArtifactsStatus::Loading;
        let root_key = format!("{list_key}-view-{}", status_name(status));
        let mut root = col()
            .key(root_key.clone())
            .w_full()
            .min_w(0.0)
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .children(body);
        if self.arrived && ready {
            let target = row_keys.first().cloned().unwrap_or(root_key);
            let access = Rc::clone(&self.access);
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

/// One commit in a list: subject, author, time, short hash and a Browse files link.
pub struct ArtifactsCommitRow<'a, S: 'static> {
    commit: &'a Commit,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    width: f32,
    photos: Option<AvatarPhotos>,
    nav: Option<RowNav>,
}

impl<'a, S: 'static> ArtifactsCommitRow<'a, S> {
    /// `access` reaches the block's state in the app's state.
    pub fn new(
        commit: &'a Commit,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> ArtifactsCommitRow<'a, S> {
        ArtifactsCommitRow {
            commit,
            state,
            data,
            options,
            labels,
            access: Rc::new(access),
            width: 1024.0,
            photos: None,
            nav: None,
        }
    }

    /// The width the row lays itself out in. Below 640 the hash and Browse files link hide.
    pub fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    /// Supplies decoded author photos by `avatar_url`.
    pub fn photos(mut self, photos: Option<AvatarPhotos>) -> Self {
        self.photos = photos;
        self
    }

    /// Gives the subject link `key` and moves focus between `rows` on the arrow keys.
    pub fn nav(mut self, key: impl Into<String>, rows: Rc<Vec<String>>, index: usize) -> Self {
        self.nav = Some(RowNav { key: key.into(), rows, index });
        self
    }

    /// Builds the row.
    pub fn build(self, k: &Theme) -> El {
        let Some(location) = self.state.repo_location().map(resolve_location) else {
            return el();
        };
        let labels = self.labels;
        let commit = self.commit;
        let desktop = self.width >= 640.0;
        let short = short_hash(&commit.hash);
        let subject_text = subject_or(&commit.message, &labels.no_message);
        let committed = to_millis(&commit.committed_at);

        let subject_target = location_with(&location, Some(commit.hash.clone()));
        let subject_press = navigate_handler(&self.access, subject_target.clone());
        let subject = subject_link(&subject_text, desktop, subject_press, self.nav.as_ref(), k);
        let subject = linked(subject, self.options, Some(&Location::Repo(subject_target)));

        let shown = self.data.authors.shown(&commit.author);
        let photo = self.photos.as_ref().zip(shown.avatar_url.as_deref()).and_then(|(photos, url)| photos(url));
        let mut author_line = row().w_full().min_w(0.0).items_center().gap(6.0);
        author_line = author_line.child(
            ArtifactsAuthorLabel::new(&commit.author, &self.data.authors, labels).size(16.0).photo(photo).build(k),
        );
        if desktop && let Some(ms) = committed {
            let ago = labels.time_ago(ms);
            author_line = author_line.child(
                row()
                    .shrink_by(0.0)
                    .items_center()
                    .gap(6.0)
                    .child(say("\u{b7}", XS, k.text_subtle).a11y_hidden())
                    .child(say(ago, XS, k.text_subtle).nowrap()),
            );
        }
        let first = col().min_w(0.0).grow(1.0).shrink().gap(2.0).child(subject).child(author_line);
        let mut row_el = row_classes(row(), k).child(first);
        if desktop {
            row_el = row_el.child(say(short.clone(), XS.mono(), k.text_subtle).nowrap().help(commit.hash.clone()));
            let browse_target = RepoLocation {
                namespace: location.namespace.clone(),
                repo: location.repo.clone(),
                git_ref: commit.hash.clone(),
                tab: Tab::Files,
                ..RepoLocation::default()
            };
            let aria = labels.browse_files_at(&short);
            let press = navigate_handler(&self.access, browse_target.clone());
            let browse = Button::icon_only(&icons::CODE, aria.clone())
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .on_press(press)
                .with(move |e| e.help(aria.clone()))
                .build(k);
            row_el = row_el.child(linked(browse, self.options, Some(&Location::Repo(browse_target))));
        }
        row_el
    }
}

// =============================================================================
// CommitView: one commit
// =============================================================================

/// One commit: its message, author, date and parent, then what it changed.
///
/// With a commit diff loader, the changes show as diffs with the diff toolbar and
/// the changed-files tree. Without one, `commit.files` shows as a list of paths.
pub struct ArtifactsCommitView<'a, S: 'static> {
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    diff: &'a DiffViewState,
    access: Access<S>,
    diff_access: DiffAccess<S>,
    key: String,
    width: f32,
    arrived: bool,
    ui: &'a Ui,
}

impl<'a, S: 'static> ArtifactsCommitView<'a, S> {
    /// `access` and `diff_access` reach the block's state and the diff view's state in the app's state.
    #[expect(clippy::too_many_arguments, reason = "the view reads the block's inputs and two state lenses")]
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        diff: &'a DiffViewState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
        diff_access: impl for<'b> Fn(&'b mut S) -> &'b mut DiffViewState + 'static,
    ) -> ArtifactsCommitView<'a, S> {
        ArtifactsCommitView {
            state,
            data,
            options,
            labels,
            diff,
            access: Rc::new(access),
            diff_access: Rc::new(diff_access),
            key: "artifacts".into(),
            width: 1024.0,
            arrived: false,
            ui,
        }
    }

    /// Gives this view its own key prefix.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The width the block lays itself out in, for the narrow layout. Default 1024.
    pub fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    /// The last navigation asked this view to take focus when it loads.
    pub fn arrived(mut self, arrived: bool) -> Self {
        self.arrived = arrived;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location().map(resolve_location) else {
            return el();
        };
        let Some(requested) = location.commit.clone().filter(|commit| !commit.is_empty()) else {
            return el();
        };
        let labels = self.labels;
        let has_diff = self.options.has_commit_diff;
        let paths = &self.data.commit;
        let diff = &self.data.commit_diff;
        let status = if has_diff { status_of(Some(diff), |_| false) } else { status_of(Some(paths), |_| false) };
        let ready = status != ArtifactsStatus::Loading;
        let refresh = refresh_handler(&self.access);

        let (detail_commit, parent, parent_missing): (Option<&Commit>, Option<String>, bool) = if has_diff {
            match diff.data.as_ref() {
                Some(data) => (
                    Some(&data.commit),
                    data.parent.clone().or_else(|| data.commit.parents.first().cloned()),
                    data.parent_missing,
                ),
                None => match paths.data.as_ref() {
                    Some(data) => (
                        Some(&data.commit),
                        data.parent.clone().or_else(|| data.commit.parents.first().cloned()),
                        data.parent_missing,
                    ),
                    None => (None, None, false),
                },
            }
        } else {
            match paths.data.as_ref() {
                Some(data) => (
                    Some(&data.commit),
                    data.parent.clone().or_else(|| data.commit.parents.first().cloned()),
                    data.parent_missing,
                ),
                None => (None, None, false),
            }
        };
        let hash = detail_commit.map(|commit| commit.hash.clone()).unwrap_or(requested);

        let back_target = RepoLocation {
            namespace: location.namespace.clone(),
            repo: location.repo.clone(),
            git_ref: location.git_ref.clone(),
            tab: Tab::Commits,
            ..RepoLocation::default()
        };
        let back = back_link(labels.all_commits.clone(), navigate_handler(&self.access, back_target.clone()), k);
        let back = linked(back, self.options, Some(&Location::Repo(back_target)));
        let browse_target = RepoLocation {
            namespace: location.namespace.clone(),
            repo: location.repo.clone(),
            git_ref: hash.clone(),
            tab: Tab::Files,
            ..RepoLocation::default()
        };
        let browse = Button::new(labels.browse_files.clone())
            .size(Size::Sm)
            .on_press(navigate_handler(&self.access, browse_target.clone()))
            .build(k);
        let browse = linked(browse, self.options, Some(&Location::Repo(browse_target)));
        let header = row()
            .w_full()
            .shrink()
            .flex_wrap()
            .items_center()
            .gap(8.0)
            .px(16.0)
            .pt(12.0)
            .child(back)
            .child(el().grow(1.0))
            .child(say(short_hash(&hash), XS.mono(), k.text_subtle).nowrap().help(hash.clone()))
            .child(browse);

        let subject_key = format!("{}-commit-subject", self.key);
        let changed_key = format!("{}-commit-changed", self.key);
        let mut body: Vec<El> = Vec::new();
        let mut focus_row: Option<String> = None;
        if let Some(commit) = detail_commit {
            body.push(commit_meta(
                commit,
                parent.clone(),
                parent_missing,
                &location,
                labels,
                self.options,
                &self.access,
                self.options.photos.as_ref(),
                &self.data.authors,
                &subject_key,
                self.width,
                k,
            ));
            if has_diff {
                if let Some(data) = diff.data.as_ref() {
                    let ctx = DiffCtx {
                        state: self.state,
                        labels,
                        options: self.options,
                        access: &self.access,
                        diff_state: self.diff,
                        diff_access: &self.diff_access,
                        key: &changed_key,
                        render_diff: self.options.render_diff.clone(),
                        render_file_icon: self.options.render_file_icon.clone(),
                        previews: self.options.previews.clone(),
                        width: self.width,
                        ui: self.ui,
                    };
                    body.push(commit_diff_files(&ctx, diff, data, &hash, parent.clone(), layer, k));
                } else {
                    let skeleton = commit_files_skeleton(k);
                    if let Some(state) = resource_state(
                        Some(diff),
                        ResourceStateOptions::new(labels.load_diff_failed.clone())
                            .skeleton(skeleton)
                            .on_retry(refresh)
                            .labels(labels),
                        k,
                    ) {
                        body.push(state);
                    }
                }
            } else if let Some(data) = paths.data.as_ref() {
                body.push(commit_path_files(
                    self.state,
                    labels,
                    self.options,
                    &self.access,
                    &changed_key,
                    &hash,
                    parent.clone(),
                    data.files.as_deref(),
                    data.truncated,
                    data.omitted_files,
                    k,
                ));
                focus_row = first_changed_row(&changed_key, data.files.as_deref(), parent.as_deref(), &hash);
            }
        } else {
            let skeleton = col().w_full().min_w(0.0).child(commit_meta_skeleton(k)).child(commit_files_skeleton(k));
            let title = if has_diff { labels.load_diff_failed.clone() } else { labels.load_commit_failed.clone() };
            let resource = if has_diff {
                resource_state(
                    Some(diff),
                    ResourceStateOptions::new(title).skeleton(skeleton).on_retry(refresh.clone()).labels(labels),
                    k,
                )
            } else {
                resource_state(
                    Some(paths),
                    ResourceStateOptions::new(title).skeleton(skeleton).on_retry(refresh.clone()).labels(labels),
                    k,
                )
            };
            if let Some(state) = resource {
                body.push(state);
            }
        }

        let root_key = format!("{}-commit-view-{}", self.key, status_name(status));
        let mut root = col()
            .key(root_key.clone())
            .w_full()
            .min_w(0.0)
            .min_h(0.0)
            .grow(1.0)
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .child(header)
            .children(body);
        if self.arrived && ready {
            // Kumo focuses the view before a diff has data, so Tab starts at its first link.
            let target = if detail_commit.is_some() && !has_diff {
                focus_row.unwrap_or_else(|| subject_key.clone())
            } else {
                root_key
            };
            let access = Rc::clone(&self.access);
            root = root.on_mount(move |s: &mut S, tx: &mut Tx| {
                access(s).arrival = false;
                tx.focus(target.clone(), false);
            });
        }
        root
    }
}

/// What a diff view inside a commit or compare view reads.
struct DiffCtx<'a, S: 'static> {
    render_diff: Option<super::types::DiffRenderer>,
    render_file_icon: Option<super::types::FileIconRenderer>,
    previews: Vec<super::previews::ArtifactsPreview>,
    state: &'a ArtifactsState,
    labels: &'a Labels,
    options: &'a ArtifactsOptions,
    access: &'a Access<S>,
    diff_state: &'a DiffViewState,
    diff_access: &'a DiffAccess<S>,
    key: &'a str,
    width: f32,
    ui: &'a Ui,
}

// =============================================================================
// Helpers
// =============================================================================

fn refresh_handler<S: 'static>(access: &Access<S>) -> TxHandler {
    let access = Rc::clone(access);
    TxHandler::new(move |s: &mut S, _tx: &mut Tx| access(s).refresh())
}

fn status_name(status: ArtifactsStatus) -> &'static str {
    match status {
        ArtifactsStatus::Loading => "loading",
        ArtifactsStatus::Error => "error",
        ArtifactsStatus::Empty => "empty",
        ArtifactsStatus::Ready => "ready",
    }
}

fn navigate_handler<S: 'static>(access: &Access<S>, target: RepoLocation) -> TxHandler {
    let access = Rc::clone(access);
    let lens = lens_of(&access);
    TxHandler::new(move |s: &mut S, tx: &mut Tx| {
        let now = tx.clock();
        let ring = tx.by_keys();
        moved(s, tx, &access, |state| {
            let was_open = state.repo_location().is_some_and(|location| location.tab == Tab::Commits);
            state.navigate_ring(Some(Location::Repo(target.clone())), ring);
            state.note_branch_label(was_open, now);
        });
        release_branch_label(tx, &lens);
    })
}

/// The commits tab of the same repository and revision, or one commit in it.
fn location_with(location: &ResolvedLocation, commit: Option<String>) -> RepoLocation {
    RepoLocation {
        namespace: location.namespace.clone(),
        repo: location.repo.clone(),
        git_ref: location.git_ref.clone(),
        tab: Tab::Commits,
        commit,
        ..RepoLocation::default()
    }
}

fn state_on<S: 'static, T: Clone + 'static>(access: &Access<S>, f: impl Fn(&mut ArtifactsState, T) + 'static) -> On<T> {
    let access = Rc::clone(access);
    let f = Rc::new(f);
    Rc::new(move |value: T| {
        let access = Rc::clone(&access);
        let f = Rc::clone(&f);
        TxHandler::new(move |s: &mut S, _tx: &mut Tx| f(access(s), value.clone()))
    })
}

fn avatar_view(
    person: &Person,
    author: &ShownAuthor,
    size: f32,
    decorative: bool,
    photo: Option<Pixels>,
    k: &Theme,
) -> El {
    let (fill, ink) = initials_color(&person.email, k);
    let font_size = (size * 0.45).round().max(10.0);
    let font = TextStyle::new(font_size, 600.0).lh(font_size * 1.428_571_4);
    let initials = initials_of(&author.name, size);
    let mut e = still(row())
        .size(size, size)
        .shrink_by(0.0)
        .items_center()
        .justify_center()
        .radius(4.0)
        .fill(fill)
        .child(say(initials, font, ink));
    if let Some(pixels) = photo {
        e = e.child(
            el().absolute(0.0, 0.0)
                .size(size, size)
                .radius(4.0)
                .clip_rounded(4.0)
                .pixels_fit(&pixels, SurfaceFit::Fill)
                // A photo arrives with data, not with a press, and Rune plays entrances only after a press.
                .looping(LoopSpec::sequence(Sequence::new(PHOTO_FADE))),
        );
    }
    let e = ringed(e, 1.0, k.line, &[]);
    if decorative { e.a11y_hidden() } else { e.role("img").label(author.name.clone()) }
}

const PHOTO_FADE: &[Beat] = &[Beat::new(0.0).opacity(0.0).easing(EASE), Beat::new(0.15).opacity(1.0).easing(EASE)];

/// Two letters fit from 24 points; smaller avatars show one, and the colour tells people apart.
fn initials_of(name: &str, size: f32) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = words.first().and_then(|word| word.chars().next()).map(String::from).unwrap_or_default();
    let last = if words.len() > 1 && size >= 24.0 {
        words.last().and_then(|word| word.chars().next()).map(String::from).unwrap_or_default()
    } else {
        String::new()
    };
    let joined = format!("{first}{last}").to_uppercase();
    if joined.is_empty() { "?".into() } else { joined }
}

/// Badge colour pairs, without red: the same email always gets the same pair.
fn initials_color(email: &str, k: &Theme) -> (Color, Color) {
    let mut hash: i32 = 0;
    let mut buf = [0u16; 2];
    for ch in email.trim().to_lowercase().chars() {
        let code = ch.encode_utf16(&mut buf)[0] as i32;
        hash = hash.wrapping_mul(31).wrapping_add(code);
    }
    match (i64::from(hash).abs() % 5) as usize {
        0 => (k.badge_blue, Color::WHITE),
        1 => (k.badge_green, Color::WHITE),
        2 => (k.badge_purple, Color::WHITE),
        3 => (k.badge_teal, Color::WHITE),
        _ => (k.badge_orange, Color::BLACK),
    }
}

/// The browser's own underline, one point below the baseline.
///
/// Rune measures from Inter's underline position, 348/2048 em below the baseline, and rounds to a device pixel.
fn hover_line(len: usize, em: f32, ink: Color) -> TextDecoration {
    TextDecoration::underline(0..len)
        .color(ink)
        .thickness(whole_pixels(em * 0.0625))
        .offset(1.0 - em * (348.0 / 2048.0) + 0.15)
}

/// Text that underlines while an enclosing link is hovered or has keyboard focus.
fn hover_underline(label: String, style: TextStyle, ink: Color) -> El {
    let len = label.len();
    let line = hover_line(len, style.size, ink);
    let words = say(label.clone(), style, ink).a11y_hidden();
    let solid = say(label, style, Color::TRANSPARENT)
        .text_decoration(line)
        .a11y_hidden()
        .absolute(0.0, 0.0)
        .w_full()
        .group_opacity(0.0, 1.0)
        .inert();
    el().child(words).child(solid)
}

fn back_link(label: String, press: TxHandler, k: &Theme) -> El {
    let ink = k.text_link;
    let content = row()
        .w_fit()
        .min_h(28.0)
        .items_center()
        .gap(6.0)
        .hover_group_pointer()
        .cursor(Cursor::Pointer)
        .unselectable()
        .child(glyph(&icons::ARROW_LEFT, 14.0, ink))
        .child(hover_underline(label.clone(), SM, ink));
    headless::Button::new(browser_outline(content, k)).label(label).on_press(press).build()
}

fn simple_link(label: String, style: TextStyle, press: TxHandler, k: &Theme) -> El {
    let ink = k.text_link;
    let content = row()
        .w_fit()
        .min_w(0.0)
        .shrink()
        .max_w_frac(1.0)
        .items_center()
        .hover_group_pointer()
        .cursor(Cursor::Pointer)
        .unselectable()
        .child(hover_underline(label.clone(), style, ink));
    headless::Button::new(browser_outline(content, k)).label(label).on_press(press).build()
}

/// The subject of a commit as a pressable link: one truncated line, or two wrapped lines on phones.
fn subject_link(label: &str, desktop: bool, press: TxHandler, nav: Option<&RowNav>, k: &Theme) -> El {
    let style = weight(SM, 500.0);
    let ink = k.text_default;
    let len = label.len();
    let line = hover_line(len, style.size, ink);
    let mut words = say_pretty(label.to_owned(), style, ink).a11y_hidden();
    let mut overlay = say_pretty(label.to_owned(), style, Color::TRANSPARENT)
        .text_decoration(line)
        .a11y_hidden()
        .absolute(0.0, 0.0)
        .w_full()
        .group_opacity(0.0, 1.0)
        .inert();
    if desktop {
        words = words.truncate();
        overlay = overlay.truncate();
    } else {
        words = words.wrap().max_lines(2).min_w(0.0).max_w_frac(1.0).shrink();
        overlay = overlay.wrap().max_lines(2);
    }
    let mut content = el()
        .w_fit()
        .max_w_frac(1.0)
        .justify_self(JustifySelf::Start)
        .hover_group()
        .cursor(Cursor::Pointer)
        .unselectable()
        .child(words)
        .child(overlay);
    if let Some(nav) = nav {
        content = content.key(nav.key.clone()).on_key_any({
            let rows = Rc::clone(&nav.rows);
            let index = nav.index;
            move |event, tx| on_row_key(event, rows.as_slice(), index, tx)
        });
    }
    headless::Button::new(content).label(label.to_owned()).on_press(press).build().no_focus_ring()
}

/// CommitRow's loading look: subject, author and time, hash and Browse files.
fn commit_row_skeleton(index: usize, desktop: bool, k: &Theme) -> El {
    let width = SKELETON_WIDTHS[index % SKELETON_WIDTHS.len()];
    let delay = index as f64 * 0.08;
    let mut line = row_classes(row(), k).child(
        col()
            .min_w(0.0)
            .grow(1.0)
            .shrink()
            .gap(2.0)
            .child(ArtifactsSkeletonText::new(width).delay(delay).build(k))
            .child(
                row()
                    .min_w(0.0)
                    .items_center()
                    .gap(6.0)
                    .child(ArtifactsSkeletonShape::new().delay(delay).size(16.0, 16.0).radius(4.0).build(k))
                    .child(
                        ArtifactsSkeletonText::new(100.0).size(Size::Xs).delay(delay).build(k).w(160.0).max_w_frac(1.0),
                    ),
            ),
    );
    if desktop {
        line = line
            .child(ArtifactsSkeletonText::new(100.0).size(Size::Xs).delay(delay).build(k).w(56.0).shrink_by(0.0))
            .child(ArtifactsSkeletonShape::new().delay(delay).size(26.0, 26.0).radius(6.0).build(k));
    }
    line
}

/// CommitView's loading look for the message: subject and author line.
fn commit_meta_skeleton(k: &Theme) -> El {
    col()
        .w_full()
        .shrink()
        .gap(6.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
        .border_layout()
        .px(16.0)
        .pt(6.0)
        .pb(14.0)
        .child(ArtifactsSkeletonText::new(100.0).size(Size::Base).build(k).w(320.0).max_w_frac(1.0))
        .child(
            row()
                .h(16.0)
                .items_center()
                .gap(4.0)
                .child(ArtifactsSkeletonShape::new().size(18.0, 18.0).radius(4.0).build(k))
                .child(ArtifactsSkeletonText::new(100.0).size(Size::Xs).build(k).w(224.0).max_w_frac(1.0)),
        )
}

/// CommitView's loading look for the files: a count, then three rows.
fn commit_files_skeleton(k: &Theme) -> El {
    let list = ArtifactsSkeletonRows::new(3, |index| {
        let delay = index as f64 * 0.08;
        row_classes(row(), k)
            .child(ArtifactsSkeletonShape::new().delay(delay).size(64.0, 20.0).radius(10.0).build(k))
            .child(
                ArtifactsSkeletonText::new(SKELETON_WIDTHS[index % SKELETON_WIDTHS.len()] / 2.0)
                    .delay(delay)
                    .build(k)
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0),
            )
    })
    .build(k);
    col()
        .w_full()
        .min_w(0.0)
        .child(
            row()
                .w_full()
                .min_h(40.0)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
                .border_layout()
                .fill(k.elevated)
                .px(16.0)
                .child(ArtifactsSkeletonText::new(100.0).size(Size::Xs).build(k).w(96.0)),
        )
        .child(list)
}

/// `12/22/2026, 10:23:40 AM`, as `Date.toLocaleString` writes it in en-US.
fn locale_time(ms: i64) -> String {
    let at = LocalTime::at(ms);
    let hour = if at.hour.is_multiple_of(12) { 12 } else { at.hour % 12 };
    format!(
        "{}/{}/{}, {hour}:{:02}:{:02} {}",
        at.month,
        at.day,
        at.year,
        at.minute,
        at.second,
        if at.hour < 12 { "AM" } else { "PM" }
    )
}

#[expect(clippy::too_many_arguments, reason = "the commit's meta line reads the row's peers")]
fn commit_meta<S: 'static>(
    commit: &Commit,
    parent: Option<String>,
    parent_missing: bool,
    location: &ResolvedLocation,
    labels: &Labels,
    options: &ArtifactsOptions,
    access: &Access<S>,
    photos: Option<&AvatarPhotos>,
    authors: &AuthorDirectory,
    subject_key: &str,
    width: f32,
    k: &Theme,
) -> El {
    let narrow = width < 640.0;
    let body = message_body(&commit.message);
    let summary = subject_or(&commit.message, &labels.no_message);
    let mut parts: Vec<El> = Vec::new();
    parts.push(
        say(summary, weight(BASE, 600.0), k.text_default)
            .wrap_anywhere()
            .role("heading")
            .level(3)
            .key(subject_key.to_owned())
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring(),
    );
    if !body.is_empty() {
        parts.push(say(body, SM, k.text_subtle).wrap_anywhere());
    }
    let author = authors.shown(&commit.author);
    let photo = photos.zip(author.avatar_url.as_deref()).and_then(|(photos, url)| photos(url));
    let author_label = ArtifactsAuthorLabel::new(&commit.author, authors, labels).size(18.0).photo(photo).build(k);

    let committed = to_millis(&commit.committed_at);
    let mut when = row().flex_wrap().items_center().gap(4.0);
    match committed {
        Some(ms) => {
            let ago = labels.time_ago(ms);
            when = when.child(say(labels.committed(&ago), XS, k.text_subtle).nowrap().help(locale_time(ms)));
        }
        None => {
            let raw = match &commit.committed_at {
                Timestamp::Iso(value) => value.clone(),
                Timestamp::UnixSeconds(seconds) => seconds.to_string(),
            };
            when = when.child(say(raw, XS, k.text_subtle).nowrap());
        }
    }
    when = when.child(say("\u{b7}", XS, k.text_subtle).a11y_hidden());
    if parent_missing {
        when = when.child(say(labels.parent_missing.clone(), XS, k.text_subtle).nowrap());
    } else if let Some(parent) = parent {
        let short = short_hash(&parent);
        let mut row_parts = row().items_center().child(say(format!("{} ", labels.parent), XS, k.text_subtle));
        let target = location_with(location, Some(parent.clone()));
        let press = navigate_handler(access, target.clone());
        row_parts =
            row_parts.child(linked(simple_link(short, XS.mono(), press, k), options, Some(&Location::Repo(target))));
        let extra = commit.parents.len().saturating_sub(1);
        if extra > 0 {
            row_parts = row_parts.child(say(format!(" +{extra}"), XS, k.text_subtle));
        }
        when = when.child(row_parts);
    } else {
        when = when.child(say(labels.first_commit.clone(), XS, k.text_subtle).nowrap());
    }
    let meta_line = if narrow {
        col().w_full().gap(6.0).items_start().child(author_label).child(when)
    } else {
        row().flex_wrap().items_center().gaps(6.0, 4.0).child(author_label).child(when)
    };
    parts.push(meta_line);

    col()
        .w_full()
        .shrink()
        .gap(6.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
        .border_layout()
        .px(16.0)
        .pt(6.0)
        .pb(14.0)
        .children(parts)
}

/// Says the list is too long to show, and offers the files at the commit instead.
fn too_many_files<S: 'static>(
    hash: &str,
    location: &ResolvedLocation,
    labels: &Labels,
    options: &ArtifactsOptions,
    access: &Access<S>,
    k: &Theme,
) -> El {
    let target = RepoLocation {
        namespace: location.namespace.clone(),
        repo: location.repo.clone(),
        git_ref: hash.to_owned(),
        tab: Tab::Files,
        ..RepoLocation::default()
    };
    let button = Button::new(labels.browse_files_at(&short_hash(hash)))
        .variant(ButtonVariant::Secondary)
        .size(Size::Sm)
        .on_press(navigate_handler(access, target.clone()))
        .build(k);
    let button = linked(button, options, Some(&Location::Repo(target)));
    el().role("region").label(labels.too_many_files_changed.clone()).child(
        ArtifactsEmpty::new(labels.too_many_files_changed.clone())
            .icon(glyph(&icons::GIT_COMMIT, 32.0, k.text_default))
            .contents(button)
            .build(k),
    )
}

/// The files a commit touched, by path.
#[expect(clippy::too_many_arguments, reason = "one section of a commit's changed files")]
fn commit_path_files<S: 'static>(
    state: &ArtifactsState,
    labels: &Labels,
    options: &ArtifactsOptions,
    access: &Access<S>,
    prefix: &str,
    hash: &str,
    parent: Option<String>,
    files: Option<&[ChangedFile]>,
    truncated: bool,
    omitted_files: Option<usize>,
    k: &Theme,
) -> El {
    let Some(location) = state.repo_location().map(resolve_location) else {
        return el();
    };
    let Some(files) = files.filter(|files| !(truncated && files.is_empty())) else {
        return too_many_files(hash, &location, labels, options, access, k);
    };
    let file_count = if !truncated {
        labels.files_changed(files.len())
    } else if let Some(omitted) = omitted_files.filter(|&n| n != 0) {
        labels.files_changed(files.len() + omitted)
    } else {
        labels.files_changed_at_least(files.len())
    };
    let linked: Vec<usize> = files
        .iter()
        .enumerate()
        .filter(|(_, file)| at_commit(file, hash, parent.as_deref()).is_some())
        .map(|(index, _)| index)
        .collect();
    let row_keys: Rc<Vec<String>> = Rc::new(linked.iter().map(|&index| format!("{prefix}-changed-{index}")).collect());
    let mut section = el().role("region").label(file_count.clone()).child(
        row()
            .w_full()
            .min_h(40.0)
            .items_center()
            .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
            .border_layout()
            .fill(k.elevated)
            .px(16.0)
            .child(say(file_count, weight(XS, 600.0), k.text_default)),
    );
    if truncated {
        section = section.child(
            el().w_full()
                .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
                .border_layout()
                .px(16.0)
                .py(8.0)
                .child(say_pretty(labels.diff_truncated(files.len(), omitted_files), XS, k.text_subtle).wrap()),
        );
    }
    if files.is_empty() {
        section = section.child(
            say_pretty(labels.no_files_changed.clone(), SM, k.text_subtle)
                .w_full()
                .align(rune::Align::Center)
                .px(16.0)
                .py(24.0)
                .wrap(),
        );
    } else {
        let mut list = list_classes(col()).key(format!("{prefix}-changed-list")).role("list");
        for (index, file) in files.iter().enumerate() {
            let nav_index = linked.iter().position(|&at| at == index);
            let nav = nav_index.map(|position| RowNav {
                key: row_keys[position].clone(),
                rows: Rc::clone(&row_keys),
                index: position,
            });
            let row = changed_file_row(file, hash, parent.as_deref(), &location, labels, options, access, nav, k);
            let row = drop_last_divider(row, index, files.len());
            list = list
                .child(el().key(file.path.clone()).role("listitem").position_in_set(index + 1, files.len()).child(row));
        }
        section = section.child(list);
    }
    section
}

fn at_commit(file: &ChangedFile, hash: &str, parent: Option<&str>) -> Option<String> {
    if file.status == ChangeStatus::Deleted { parent.map(str::to_owned) } else { Some(hash.to_owned()) }
}

#[expect(clippy::too_many_arguments, reason = "one changed file row with its link target")]
fn changed_file_row<S: 'static>(
    file: &ChangedFile,
    hash: &str,
    parent: Option<&str>,
    location: &ResolvedLocation,
    labels: &Labels,
    options: &ArtifactsOptions,
    access: &Access<S>,
    nav: Option<RowNav>,
    k: &Theme,
) -> El {
    let (variant, status_label) = match file.status {
        ChangeStatus::Added => (BadgeVariant::Success, labels.file_status.added.clone()),
        ChangeStatus::Modified => (BadgeVariant::Warning, labels.file_status.modified.clone()),
        ChangeStatus::Deleted => (BadgeVariant::Error, labels.file_status.deleted.clone()),
        ChangeStatus::Renamed => (BadgeVariant::Info, labels.file_status.renamed.clone()),
    };
    let name = match &file.old_path {
        Some(old) if !old.is_empty() => format!("{old} \u{2192} {}", file.path),
        _ => file.path.clone(),
    };
    let mut row_el = row_classes(row(), k).child(Badge::new(status_label, variant).build(k));
    match at_commit(file, hash, parent) {
        Some(at) => {
            let target = RepoLocation {
                namespace: location.namespace.clone(),
                repo: location.repo.clone(),
                git_ref: at,
                file: Some(if file.status == ChangeStatus::Deleted {
                    file.old_path.clone().unwrap_or_else(|| file.path.clone())
                } else {
                    file.path.clone()
                }),
                ..RepoLocation::default()
            };
            let press = navigate_handler(access, target.clone());
            let link = file_link(name, press, nav, k);
            row_el = row_el.child(linked(link, options, Some(&Location::Repo(target))));
        }
        None => {
            row_el = row_el
                .child(ArtifactsFileLabel::new(name).style(XS.mono()).build(k).min_w(0.0).shrink().max_w_frac(1.0));
        }
    }
    row_el
}

/// A changed file's path as a link that underlines its name while hovered or focused.
fn file_link(name: String, press: TxHandler, nav: Option<RowNav>, k: &Theme) -> El {
    let style = XS.mono();
    let ink = k.text_default;
    let len = name.len();
    let line = hover_line(len, style.size, ink);
    let tail = file_tail(&name);
    let base = ArtifactsFileLabel::new(name.clone()).style(style).build(k).a11y_hidden();
    let overlay = say(name.clone(), style, Color::TRANSPARENT)
        .text_decoration(line)
        .truncate_middle_with(MiddleTruncate::tail(tail))
        .a11y_hidden()
        .absolute(0.0, 0.0)
        .w_full()
        .group_opacity(0.0, 1.0)
        .inert();
    let mut content = el()
        .min_w(0.0)
        .shrink()
        .max_w_frac(1.0)
        .hover_group()
        .cursor(Cursor::Pointer)
        .unselectable()
        .child(base)
        .child(overlay);
    if let Some(nav) = nav {
        let RowNav { key, rows, index } = nav;
        content = content.key(key).on_key_any(move |event, tx| on_row_key(event, rows.as_slice(), index, tx));
    }
    headless::Button::new(content).label(name).on_press(press).build()
}

/// How many trailing characters a filename keeps, the same share `ArtifactsFileLabel` reserves.
fn file_tail(name: &str) -> usize {
    let chars: Vec<char> = name.chars().collect();
    let end = chars.len();
    if end <= 1 {
        return 0;
    }
    let dot = chars.iter().rposition(|&ch| ch == '.').filter(|&dot| dot > 0);
    let compound =
        dot.and_then(|dot| dot.checked_sub(1).and_then(|before| chars[..before].iter().rposition(|&ch| ch == '.')));
    let Some(dot) = dot else {
        let tail = ((end as f32) * 0.6).round().max(1.0).min((end - 1) as f32) as usize;
        return tail.clamp(1, end - 1);
    };
    let mut suffix = dot;
    if let Some(compound) = compound
        && compound > 0
        && dot - compound <= 8
    {
        suffix = compound;
    }
    if suffix > 1 {
        suffix -= 1;
    }
    (end - suffix).clamp(1, end - 1)
}

fn first_changed_row(prefix: &str, files: Option<&[ChangedFile]>, parent: Option<&str>, hash: &str) -> Option<String> {
    let files = files?;
    files
        .iter()
        .enumerate()
        .find(|(_, file)| at_commit(file, hash, parent).is_some())
        .map(|(index, _)| format!("{prefix}-changed-{index}"))
}

/// The commit's diffs from the diff loader.
fn commit_diff_files<S: 'static>(
    ctx: &DiffCtx<'_, S>,
    resource: &Resource<CommitDiff>,
    data: &CommitDiff,
    hash: &str,
    parent: Option<String>,
    layer: &mut Vec<El>,
    k: &Theme,
) -> El {
    let labels = ctx.labels;
    if data.files.is_empty() {
        return commit_path_files(
            ctx.state,
            labels,
            ctx.options,
            ctx.access,
            ctx.key,
            hash,
            parent,
            Some(&[]),
            data.truncated,
            data.omitted_files,
            k,
        );
    }
    let files = &data.files;
    let mode = ctx.state.diff_mode;
    let expanded = &ctx.state.expanded_files;
    let files_key: String = files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>().join("\n");
    let mount_key = format!("{}-diff-{:x}", ctx.key, string_hash(&files_key));
    let refresh = refresh_handler(ctx.access);
    let any_expanded = !expanded.is_empty();
    let all_paths: Rc<Vec<String>> = Rc::new(files.iter().map(|file| file.path.clone()).collect());
    let expand_paths = Rc::clone(&all_paths);
    let on_mode = state_on(ctx.access, |state, mode: DiffMode| state.diff_mode = mode);
    let on_expand = state_on(ctx.access, move |state, ()| {
        for path in expand_paths.iter() {
            state.expanded_files.insert(path.clone());
        }
    });
    let on_collapse = state_on(ctx.access, |state, ()| state.expanded_files.clear());
    let toggle_access = Rc::clone(ctx.access);
    let on_toggle: On<String> = Rc::new(move |path: String| {
        let access = Rc::clone(&toggle_access);
        TxHandler::new(move |s: &mut S, _tx: &mut Tx| {
            access(s).toggle_file_expanded(path.clone());
        })
    });

    let toolbar = ArtifactsDiffToolbar::new(ctx.ui, files, mode, labels, ctx.diff_state, {
        let diff_access = Rc::clone(ctx.diff_access);
        move |s: &mut S| diff_access(s)
    })
    .menu_key(format!("{}-diff-options", ctx.key))
    .stats(data.stats)
    .truncated(data.truncated)
    .omitted_files(data.omitted_files)
    .on_mode_change_handler(Some(on_mode.clone()))
    .any_expanded(any_expanded)
    .on_expand_all_handler(Some(on_expand.clone()))
    .on_collapse_all_handler(Some(on_collapse.clone()))
    .width(ctx.width)
    .build(k, layer);
    let browser = ArtifactsDiffBrowser::new(ctx.ui, files, mode, labels, ctx.diff_state, {
        let diff_access = Rc::clone(ctx.diff_access);
        move |s: &mut S| diff_access(s)
    })
    .browser_key(format!("{}-diff", ctx.key))
    .stats(data.stats)
    .truncated(data.truncated)
    .omitted_files(data.omitted_files)
    .on_mode_change_handler(Some(on_mode))
    .expanded(Some(expanded))
    .on_toggle_handler(Some(on_toggle))
    .on_expand_all_handler(Some(on_expand))
    .on_collapse_all_handler(Some(on_collapse))
    .hide_toolbar(true)
    .render_diff(ctx.render_diff.clone())
    .render_file_icon(ctx.render_file_icon.clone())
    .previews(ctx.previews.clone())
    .width(ctx.width)
    .build(k, layer);

    let seed_files: Rc<Vec<DiffFile>> = Rc::new(files.to_vec());
    let seed_access = Rc::clone(ctx.access);
    let mut section = col()
        .key(mount_key)
        .w_full()
        .min_w(0.0)
        .min_h(0.0)
        .grow(1.0)
        .role("region")
        .label(labels.changed_files.clone())
        .on_mount(move |s: &mut S, _tx: &mut Tx| {
            seed_access(s).expanded_files = initially_expanded(&seed_files);
        });
    if let Some(stale) = stale_error(Some(resource), &labels.load_diff_failed, Some(refresh), Some(labels), k) {
        section = section.child(stale);
    }
    section.child(toolbar).child(browser)
}

fn string_hash(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}
