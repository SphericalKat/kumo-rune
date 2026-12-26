//! The compare tab.
//!
//! Base and head pickers are built by the repository browser and passed in, so
//! this view only lays them out above the comparison.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use rune::{BoolHandler, Cursor, El, OverscrollBehavior, ScrollSpec, StateAccess, Tx, TxHandler, col, el, row};
use rune_headless as headless;

use super::commits::ArtifactsCommitRow;
use super::diff_view::{ArtifactsDiffBrowser, ArtifactsDiffToolbar, DiffViewState, initially_expanded};
use super::labels::Labels;
use super::shared::{
    ArtifactsEmpty, ArtifactsSkeletonRows, ArtifactsSkeletonShape, ArtifactsSkeletonText, ArtifactsStatus,
    ResourceStateOptions, SKELETON_WIDTHS, list_classes, resource_state, row_classes, stale_error, status_of,
};
use super::state::{ArtifactsState, CompareView};
use super::types::{
    ArtifactsData, ArtifactsError, ArtifactsOptions, Commit, CompareDiff, DiffFile, DiffMode, ErrorCode, Resource, Tab,
};
use super::util::{ResolvedLocation, derive_repo_state, find_readme, resolve_location};
use crate::base::{On, Size, glyph, press_fill_feel, say, still};
use crate::display::{Badge, BadgeVariant};
use crate::type_::{XS, weight};
use crate::ui::TabStops;
use crate::{Theme, Ui, icons};

/// Reaches the block's state in the app's state.
type Access<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut ArtifactsState>;

/// Reaches the diff view's state in the app's state.
type DiffAccess<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut DiffViewState>;

/// The compare tab: the base and head pickers above the changes between two revisions.
///
/// When commits exist on the compare side, a Files changed / Commits switch
/// leads the diff toolbar. The pickers come from the repository browser.
pub struct ArtifactsCompare<'a, S: 'static> {
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    diff: &'a DiffViewState,
    access: Access<S>,
    diff_access: DiffAccess<S>,
    base_picker: Option<El>,
    head_picker: Option<El>,
    key: String,
    width: f32,
    arrived: bool,
    ui: &'a Ui,
}

impl<'a, S: 'static> ArtifactsCompare<'a, S> {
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
    ) -> ArtifactsCompare<'a, S> {
        ArtifactsCompare {
            state,
            data,
            options,
            labels,
            diff,
            access: Rc::new(access),
            diff_access: Rc::new(diff_access),
            base_picker: None,
            head_picker: None,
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

    /// The width the block lays itself out in. Default 1024.
    pub fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    /// The last navigation asked this view to take focus when it loads.
    pub fn arrived(mut self, arrived: bool) -> Self {
        self.arrived = arrived;
        self
    }

    /// The picker for the base side, labelled with `Labels::compare_base`.
    pub fn base_picker(mut self, picker: El) -> Self {
        self.base_picker = Some(picker);
        self
    }

    /// The picker for the compare side, labelled with `Labels::compare_head`.
    pub fn head_picker(mut self, picker: El) -> Self {
        self.head_picker = Some(picker);
        self
    }

    /// Builds the compare tab from the loaded data. Returns an empty element when the block is not on the compare tab.
    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location().map(resolve_location) else {
            return el();
        };
        if location.tab != Tab::Compare {
            return el();
        }
        let labels = self.labels;
        let base = location.base.clone().unwrap_or_default();
        let head = location.head.clone().unwrap_or_default();
        let readme = self.data.tree.data.as_deref().and_then(find_readme);
        let repo_state = derive_repo_state(
            Some(&location),
            self.data.refs.data.as_ref(),
            self.data.repo.data.as_ref(),
            readme,
            self.data.file.data.as_ref(),
        );
        let compare = &self.data.compare;
        // The same revision on both sides skips the request, as in the SDK hook.
        let active = self.options.has_compare && base != head;
        let status = status_of(Some(compare), |_| false);
        let ready = status != ArtifactsStatus::Loading || !active;
        let refresh: TxHandler = {
            let access = Rc::clone(&self.access);
            TxHandler::new(move |s: &mut S, _tx: &mut Tx| access(s).refresh())
        };

        let mut pickers = row().w_full().shrink().flex_wrap().items_center().gap(8.0).px(16.0).py(8.0);
        pickers = pickers
            .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
            .border_layout()
            .children(self.base_picker.clone())
            .child(glyph(&icons::ARROW_LEFT, 14.0, k.text_subtle))
            .children(self.head_picker.clone());

        let empty = |description: &str| {
            ArtifactsEmpty::new(labels.compare_empty.clone())
                .icon(glyph(&icons::GIT_DIFF, 32.0, k.text_default))
                .description(description.to_owned())
                .build(k)
        };

        let mut body: Vec<El> = Vec::new();
        let mut focus_row: Option<String> = None;
        if repo_state.is_empty_repo {
            body.push(empty(&labels.compare_nothing_hint));
        } else if !active {
            body.push(empty(&labels.compare_empty_hint));
        } else if compare.data.is_none() && compare.error.as_ref().is_some_and(is_nothing_to_compare) {
            body.push(empty(&labels.compare_nothing_hint));
        } else if let Some(data) = compare.data.as_ref() {
            let commits = data.commits.as_deref();
            if data.files.is_empty() && commits.is_none_or(<[Commit]>::is_empty) && !data.truncated {
                body.push(empty(&labels.compare_empty_hint));
            } else {
                focus_row = comparison(&self, &location, data, compare, commits, &refresh, layer, k, &mut body);
            }
        } else if let Some(state) = resource_state(
            Some(compare),
            ResourceStateOptions::new(labels.compare_failed.clone())
                .skeleton(compare_skeleton(k))
                .on_retry(refresh)
                .labels(labels),
            k,
        ) {
            body.push(state);
        }

        let status_text = if repo_state.is_empty_repo || !active { "empty" } else { status_name(status) };
        let root_key = format!("{}-compare-{}", self.key, status_text);
        let mut root = col()
            .key(root_key.clone())
            .w_full()
            .min_w(0.0)
            .min_h(0.0)
            .grow(1.0)
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .child(pickers)
            .children(body);
        if self.arrived && ready {
            let target = focus_row.unwrap_or_else(|| root_key.clone());
            let access = Rc::clone(&self.access);
            root = root.on_mount(move |s: &mut S, tx: &mut Tx| {
                access(s).arrival = false;
                tx.focus(target.clone(), false);
            });
        }
        root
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

/// Fills `body` with the toolbar and the files or commits area, and returns the row that takes arrival focus.
#[expect(clippy::too_many_arguments, reason = "one diff view owns its toolbar, browser and rows")]
fn comparison<S: 'static>(
    view: &ArtifactsCompare<'_, S>,
    location: &ResolvedLocation,
    data: &CompareDiff,
    resource: &Resource<CompareDiff>,
    commits: Option<&[Commit]>,
    refresh: &TxHandler,
    layer: &mut Vec<El>,
    k: &Theme,
    body: &mut Vec<El>,
) -> Option<String> {
    let _ = location;
    let labels = view.labels;
    let files = &data.files;
    let shown_commits = commits.is_some() && view.state.compare_view == CompareView::Commits;
    let mode = view.state.diff_mode;
    let expanded = &view.state.expanded_files;
    let any_expanded = !expanded.is_empty();
    let files_key: String = files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>().join("\n");
    let shown = if shown_commits { "commits" } else { "files" };
    let mount_key = format!("{}-compare-{}-{:x}", view.key, shown, string_hash(&files_key));
    let all_paths: Rc<Vec<String>> = Rc::new(files.iter().map(|file| file.path.clone()).collect());
    let on_mode = state_on(&view.access, |state, mode: DiffMode| state.diff_mode = mode);
    let expand_paths = Rc::clone(&all_paths);
    let on_expand = state_on(&view.access, move |state, ()| {
        for path in expand_paths.iter() {
            state.expanded_files.insert(path.clone());
        }
    });
    let on_collapse = state_on(&view.access, |state, ()| state.expanded_files.clear());
    let toggle_access = Rc::clone(&view.access);
    let on_toggle: On<String> = Rc::new(move |path: String| {
        let access = Rc::clone(&toggle_access);
        TxHandler::new(move |s: &mut S, _tx: &mut Tx| {
            access(s).toggle_file_expanded(path.clone());
        })
    });

    let tabs = commits.map(|commits| {
        let omitted = data.omitted_files.unwrap_or(0);
        let files_count = data.files.len() + omitted;
        let files_more = data.truncated && omitted == 0;
        compare_tabs(
            &view.key,
            labels,
            view.state.compare_view,
            &count_text(files_count),
            files_more,
            &count_text(commits.len()),
            &view.access,
            view.ui.tab_stops.clone(),
            k,
        )
    });

    if let Some(stale) = stale_error(Some(resource), &labels.compare_failed, Some(refresh.clone()), Some(labels), k) {
        body.push(stale);
    }
    let toolbar = ArtifactsDiffToolbar::new(view.ui, files, mode, labels, view.diff, {
        let diff_access = Rc::clone(&view.diff_access);
        move |s: &mut S| diff_access(s)
    })
    .menu_key(format!("{}-diff-options", view.key))
    .stats(data.stats)
    .truncated(data.truncated)
    .omitted_files(data.omitted_files)
    .on_mode_change_handler(Some(on_mode.clone()))
    .any_expanded(any_expanded)
    .on_expand_all_handler(Some(on_expand.clone()))
    .on_collapse_all_handler(Some(on_collapse.clone()))
    .leading(tabs)
    .hide_controls(shown_commits)
    .width(view.width)
    .build(k, layer);
    body.push(toolbar);

    if shown_commits && let Some(commits) = commits {
        let list_key = format!("{}-compare-commits-{:x}", view.key, string_hash(&mount_key));
        let row_keys: Rc<Vec<String>> =
            Rc::new((0..commits.len()).map(|index| format!("{list_key}-row-{index}")).collect());
        let mut list = list_classes(col()).key(list_key.clone()).role("list");
        for (index, commit) in commits.iter().enumerate() {
            let access = Rc::clone(&view.access);
            let row_builder =
                ArtifactsCommitRow::new(commit, view.state, view.data, view.options, labels, move |s: &mut S| {
                    access(s)
                })
                .width(view.width)
                .photos(view.options.photos.clone())
                .nav(row_keys[index].clone(), Rc::clone(&row_keys), index);
            list = list.child(
                el().key(commit.hash.clone())
                    .role("listitem")
                    .position_in_set(index + 1, commits.len())
                    .child(row_builder.build(k)),
            );
        }
        let seed_files: Rc<Vec<DiffFile>> = Rc::new(files.clone());
        let seed_access = Rc::clone(&view.access);
        let section = col()
            .key(mount_key)
            .w_full()
            .min_w(0.0)
            .min_h(0.0)
            .grow(1.0)
            .role("region")
            .label(labels.commits_ahead(commits.len()))
            .on_mount(move |s: &mut S, _tx: &mut Tx| {
                seed_access(s).expanded_files = initially_expanded(&seed_files);
            })
            .scroll(ScrollSpec::default())
            .overscroll_behavior(OverscrollBehavior::Contain)
            .child(list);
        body.push(section);
        return row_keys.first().cloned();
    }

    let browser = ArtifactsDiffBrowser::new(view.ui, files, mode, labels, view.diff, {
        let diff_access = Rc::clone(&view.diff_access);
        move |s: &mut S| diff_access(s)
    })
    .browser_key(format!("{}-diff", view.key))
    .stats(data.stats)
    .truncated(data.truncated)
    .omitted_files(data.omitted_files)
    .on_mode_change_handler(Some(on_mode))
    .expanded(Some(expanded))
    .on_toggle_handler(Some(on_toggle))
    .on_expand_all_handler(Some(on_expand))
    .on_collapse_all_handler(Some(on_collapse))
    .hide_toolbar(true)
    .render_diff(view.options.render_diff.clone())
    .render_file_icon(view.options.render_file_icon.clone())
    .previews(view.options.previews.clone())
    .width(view.width)
    .build(k, layer);
    let seed_files: Rc<Vec<DiffFile>> = Rc::new(files.clone());
    let seed_access = Rc::clone(&view.access);
    let section = col()
        .key(mount_key)
        .w_full()
        .min_w(0.0)
        .min_h(0.0)
        .grow(1.0)
        .role("region")
        .label(labels.changed_files.clone())
        .on_mount(move |s: &mut S, _tx: &mut Tx| {
            seed_access(s).expanded_files = initially_expanded(&seed_files);
        })
        .child(browser);
    body.push(section);
    None
}

/// The Files changed / Commits switch that leads the diff toolbar.
#[expect(clippy::too_many_arguments, reason = "two tab labels and their counts")]
fn compare_tabs<S: 'static>(
    key: &str,
    labels: &Labels,
    selected: CompareView,
    files_count: &str,
    files_more: bool,
    commits_count: &str,
    access: &Access<S>,
    stops: TabStops,
    k: &Theme,
) -> El {
    let selected_index = if selected == CompareView::Commits { 1 } else { 0 };
    let tabs_key = format!("{key}-compare-views");
    let entry =
        stops.entry(&tabs_key, selected_index, &[labels.compare_files.as_str(), labels.compare_commits.as_str()]);
    let tab_entry = format!("{tabs_key}-tab-{entry}");
    let focus = |index: usize| {
        let (stops, key) = (stops.clone(), tabs_key.clone());
        BoolHandler::from_erased(move |_, on, _| stops.note_focus(&key, index, on))
    };
    let tab = |mark: bool, text: &str, count: &str, more: bool| {
        let badge = Badge::new(format!("{count}{}", if more { "+" } else { "" }), BadgeVariant::Secondary).build(k);
        let mut button = press_fill_feel(
            still(row())
                .h(24.0)
                .items_center()
                .px(6.0)
                .radius(4.0)
                .unselectable()
                .cursor(Cursor::Pointer)
                .hover_fill(k.tint)
                .focus_ring(2.0, 0.0, k.brand)
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .a11y_hidden()
                        .child(say(text.to_owned(), weight(XS, 500.0), k.text_default))
                        .child(badge),
                ),
            k.interact,
        );
        if mark {
            button = button.child(el().absolute(0.0, 30.0).w_full().h(2.0).fill(k.brand).inert());
        }
        button
    };
    let items = vec![
        headless::TabItem::new("files", labels.compare_files.clone()).trigger(
            tab(selected_index == 0, &labels.compare_files, files_count, files_more)
                .chain_on_focus_change_handler(focus(0)),
        ),
        headless::TabItem::new("commits", labels.compare_commits.clone()).trigger(
            tab(selected_index == 1, &labels.compare_commits, commits_count, false)
                .chain_on_focus_change_handler(focus(1)),
        ),
    ];
    let access = Rc::clone(access);
    let tabs = headless::Tabs::new(tabs_key)
        .label(labels.compare_views.clone())
        .selected(selected_index)
        .activation(headless::TabActivation::Manual)
        .tabs(items)
        .on_select_handler(Rc::new(move |state: StateAccess<'_>, index, _, _| {
            let state = access(state.downcast::<S>());
            state.compare_view = if index == 1 { CompareView::Commits } else { CompareView::Files };
        }))
        .tablist(row().h(40.0).pt(8.0).pb(8.0).items_center().gap(16.0).focus_group_active(tab_entry));
    el().w_fit().h(40.0).child(tabs.build_tablist())
}

/// The compare tab's loading look.
fn compare_skeleton(k: &Theme) -> El {
    let rows = ArtifactsSkeletonRows::new(4, |index| {
        let delay = index as f64 * 0.08;
        row_classes(row(), k)
            .child(ArtifactsSkeletonShape::new().delay(delay).size(16.0, 16.0).radius(4.0).build(k))
            .child(
                ArtifactsSkeletonText::new(SKELETON_WIDTHS[index % SKELETON_WIDTHS.len()])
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
        .padding(16.0)
        .child(ArtifactsSkeletonText::new(100.0).size(Size::Sm).build(k).w(192.0).mb(12.0))
        .child(rows)
}

/// What the SDK rejects with when there is nothing to compare, such as an empty repository.
fn is_nothing_to_compare(error: &ArtifactsError) -> bool {
    matches!(error.code, Some(ErrorCode::NotFound))
        || error.code.as_ref().is_some_and(|code| code.as_str() == "404")
        || error.message.to_lowercase().contains("nothing to compare")
}

/// Counts with commas, as `toLocaleString("en-US")` does.
fn count_text(count: usize) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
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

pub(super) fn string_hash(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}
