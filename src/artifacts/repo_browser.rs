//! Repository header, tabs, breadcrumbs, ref picker and path bar.

use std::rc::Rc;

use rune::text::advance;
use rune::{
    Color, Cursor, Curve, Easing, EditLens, El, Key, KeyEvent, KeyHandler, ScrollSpec, Tx, TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Placement};

use super::actions::{
    ArtifactsCloneButton, ArtifactsRepoMenu, DialogSpec, DialogWidth, StateLens, layer_dialog, state_lens,
};
use super::commits::{ArtifactsCommitView, ArtifactsCommits};
use super::file_tree::{ArtifactsFileSheet, ArtifactsFileTree};
use super::files::{ArtifactsFileControls, ArtifactsFileView, ArtifactsFiles, ArtifactsFinder, displayed_file_path};
use super::labels::Labels;
use super::refs::{
    RefChoice, RefChoiceGroup, RefChoiceLabels, RefChoicesInput, RefChoicesModel, build_ref_choices, ref_for_location,
};
use super::root::{Access, RepoView};
use super::shared::{
    ArtifactsErrorState, ArtifactsFileLabel, ArtifactsSearchMorph, ArtifactsSheetGroup, ArtifactsSheetSearch,
    ArtifactsSkeletonText, sheet_body_classes, sheet_row_classes,
};
use super::state::{ArtifactsState, ToolbarMode};
use super::tokens::ArtifactsTokens;
use super::types::{
    ArtifactsData, ArtifactsError, ArtifactsOptions, Location, NewToken, Repo, RepoLocation, RepoTarget, Tab,
    TokenScope,
};
use super::util::{base_name, derive_repo_state, find_readme, ref_label, resolve_location};
use crate::base::{EASE, SHADOW_LG, SHADOW_SM, Size, fade, focus_ring, glyph, popup_motion, ringed, say, still};
use crate::type_::{BASE, MONO, SM, XS, weight};
use crate::{Banner, BannerVariant, Button, ButtonVariant, Theme, Ui, icons};

const SWITCHER_LIMIT: usize = 50;
const DRAWER_EASE: Easing = Easing::cubic(0.2, 0.0, 0.0, 1.0);
const SHEET_VIEWPORT_HEIGHT: f32 = 768.0;

type ForkFn<S> = Rc<dyn Fn(&mut S, &str, &RepoTarget) -> Result<Repo, ArtifactsError>>;
type DeleteFn<S> = Rc<dyn Fn(&mut S, &str, &RepoTarget) -> Result<(), ArtifactsError>>;
type TokenFn<S> = Rc<dyn Fn(&mut S, TokenScope, &RepoTarget) -> Result<NewToken, ArtifactsError>>;

fn lens_of<S: 'static>(access: &Access<S>) -> StateLens {
    let access = Rc::clone(access);
    state_lens(move |s: &mut S| access(s))
}

fn is_compact(width: f32) -> bool {
    width < 640.0
}

fn toolbar_mode(width: f32) -> ToolbarMode {
    if width < 640.0 {
        ToolbarMode::Mobile
    } else if width < 768.0 {
        ToolbarMode::Narrow
    } else {
        ToolbarMode::Wide
    }
}

// =============================================================================
// RepoBrowser: the default layout of one repository
// =============================================================================

/// One repository: header, tabs, the path bar, then the content.
pub(crate) struct ArtifactsRepoBrowser<'a, S: 'static> {
    view: RepoView<'a, S>,
    back: bool,
}

impl<'a, S: 'static> ArtifactsRepoBrowser<'a, S> {
    pub(crate) fn new(view: RepoView<'a, S>) -> ArtifactsRepoBrowser<'a, S> {
        let back = view.options.back;
        ArtifactsRepoBrowser { view, back }
    }

    /// Shows the back arrow to the repository list. Default from the options.
    pub(crate) fn back(mut self, back: bool) -> Self {
        self.back = back;
        self
    }

    pub(crate) fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let state = self.view.state;
        let data = self.view.data;
        let labels = self.view.labels;
        let prefix = self.view.key.clone();
        let width = self.view.width;
        let Some(location) = state.repo_location().cloned() else {
            return el();
        };
        let resolved = resolve_location(&location);
        let readme = data.tree.data.as_deref().and_then(find_readme);
        let repo_state = derive_repo_state(
            Some(&resolved),
            data.refs.data.as_ref(),
            data.repo.data.as_ref(),
            readme,
            data.file.data.as_ref(),
        );
        let error_only = data.repo.error.is_some() && data.repo.data.is_none();
        let before_push = repo_state.is_empty_repo && location.tab == Tab::Files;
        let has_split_pane = has_file_sidebar(state, data)
            || location.tab == Tab::Compare
            || (location.tab == Tab::Commits && location.commit.as_deref().is_some_and(|hash| !hash.is_empty()));

        let mut body = col().w_full().min_w(0.0).grow(1.0).min_h(0.0);
        if let Some(error) = data.repo.error.as_ref().filter(|_| error_only) {
            let access = Rc::clone(&self.view.access);
            let mut actions = row().flex_wrap().items_center().justify_center().gap(8.0);
            if self.back {
                actions = actions.child(
                    Button::new(labels.back_to_repositories.clone())
                        .variant(ButtonVariant::Secondary)
                        .size(Size::Sm)
                        .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| access(s).navigate(None)))
                        .build(k),
                );
            }
            let retry = Rc::clone(&self.view.access);
            let mut error_state = ArtifactsErrorState::new()
                .title(labels.open_failed(&location.repo))
                .error(error)
                .retrying(data.repo.fetching)
                .labels(labels)
                .on_retry(TxHandler::new(move |s: &mut S, _: &mut Tx| retry(s).refresh()));
            if self.back {
                error_state = error_state.actions(actions);
            }
            body = body.child(error_state.build(k));
        } else {
            let actions = before_push.then(|| {
                ArtifactsRepoMenu::new(self.view.ui, state, data, self.view.options, labels)
                    .width(width)
                    .viewport(width, SHEET_VIEWPORT_HEIGHT)
                    .state_lens(lens_of(&self.view.access))
                    .on_fork(wrap_fork(self.view.fork_repo.clone()))
                    .on_delete(wrap_delete(self.view.delete_repo.clone()))
                    .on_create_token(wrap_token(self.view.create_token.clone()))
                    .build(k, layer)
            });
            body = body.child(
                ArtifactsRepoHeader::new(
                    self.view.ui,
                    state,
                    data,
                    self.view.options,
                    labels,
                    Rc::clone(&self.view.access),
                )
                .key(format!("{prefix}-header"))
                .width(width)
                .back(self.back)
                .menu(self.view.fork_repo.clone(), self.view.delete_repo.clone(), self.view.create_token.clone())
                .a11y_actions(actions)
                .build(k, layer),
            );
            if !before_push {
                body = body.child(
                    ArtifactsRepoTabs::new(state, data, self.view.options, labels, Rc::clone(&self.view.access))
                        .key(format!("{prefix}-tabs"))
                        .width(width)
                        .build(k),
                );
                body = body.child(
                    ArtifactsPathBar::new(
                        self.view.ui,
                        state,
                        data,
                        self.view.options,
                        labels,
                        Rc::clone(&self.view.access),
                    )
                    .key(format!("{prefix}-path-bar"))
                    .width(width)
                    .button_size(Size::Sm)
                    .menu(self.view.create_token.clone())
                    .build(k, layer),
                );
            }
            body = body.child(
                ArtifactsRepoContent {
                    ui: self.view.ui,
                    state,
                    data,
                    options: self.view.options,
                    labels,
                    access: Rc::clone(&self.view.access),
                    key: prefix.clone(),
                    width,
                    arrived: self.view.arrived,
                    create_token: self.view.create_token.clone(),
                    load_more: self.view.load_more.clone(),
                }
                .build(k, layer),
            );
        }

        let mut card = col().w_full().min_w(0.0).grow(1.0).min_h(0.0);
        if has_split_pane && !error_only {
            card = card.h_full();
        }
        let inner =
            col().w_full().min_w(0.0).grow(1.0).min_h(0.0).radius(8.0).clip_rounded(8.0).fill(k.base).child(body);
        let mut card = card.child(inner);
        if has_split_pane && !error_only {
            card = card.scroll(ScrollSpec::default());
        }
        let outer =
            ringed(col().w_full().min_w(0.0).grow(1.0).min_h(0.0).radius(8.0), 1.0, k.line, crate::base::SHADOW_XS)
                .child(card);
        let mode = toolbar_mode(width);
        if state.toolbar_mode == mode {
            outer
        } else {
            let access = Rc::clone(&self.view.access);
            outer.child(
                el().key(format!("{prefix}-toolbar-mode"))
                    .absolute(0.0, 0.0)
                    .size(1.0, 1.0)
                    .inert()
                    .a11y_hidden()
                    .on_layout_tx(move |s: &mut S, _, _| {
                        access(s).toolbar_mode = mode;
                    }),
            )
        }
    }
}

fn wrap_fork<S: 'static>(
    handler: Option<ForkFn<S>>,
) -> impl Fn(&mut S, &str, &RepoTarget) -> Result<Repo, ArtifactsError> + 'static {
    move |s, name, target| match &handler {
        Some(handler) => handler(s, name, target),
        None => Err(ArtifactsError::new("Fork is not available")),
    }
}

fn wrap_delete<S: 'static>(
    handler: Option<DeleteFn<S>>,
) -> impl Fn(&mut S, &str, &RepoTarget) -> Result<(), ArtifactsError> + 'static {
    move |s, name, target| match &handler {
        Some(handler) => handler(s, name, target),
        None => Err(ArtifactsError::new("Delete is not available")),
    }
}

fn wrap_token<S: 'static>(
    handler: Option<TokenFn<S>>,
) -> impl Fn(&mut S, TokenScope, &RepoTarget) -> Result<NewToken, ArtifactsError> + 'static {
    move |s, scope, target| match &handler {
        Some(handler) => handler(s, scope, target),
        None => Err(ArtifactsError::new("Tokens are not available")),
    }
}

fn has_file_sidebar(state: &ArtifactsState, data: &ArtifactsData) -> bool {
    let Some(location) = state.repo_location() else {
        return false;
    };
    if location.tab != Tab::Files {
        return false;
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
    location.file.as_deref().is_some_and(|file| !file.is_empty()) || !repo_state.is_empty_repo
}

// =============================================================================
// RepoHeader
// =============================================================================

/// The repository header: crumbs, switcher, name, description and actions.
pub(crate) struct ArtifactsRepoHeader<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    width: f32,
    back: bool,
    action_slot: Option<El>,
    fork: Option<ForkFn<S>>,
    delete: Option<DeleteFn<S>>,
    create_token: Option<TokenFn<S>>,
}

impl<'a, S: 'static> ArtifactsRepoHeader<'a, S> {
    pub(crate) fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: Access<S>,
    ) -> ArtifactsRepoHeader<'a, S> {
        ArtifactsRepoHeader {
            ui,
            state,
            data,
            options,
            labels,
            access,
            key: "artifacts".into(),
            width: 1024.0,
            back: true,
            action_slot: None,
            fork: None,
            delete: None,
            create_token: None,
        }
    }

    pub(crate) fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub(crate) fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    pub(crate) fn back(mut self, back: bool) -> Self {
        self.back = back;
        self
    }

    pub(crate) fn menu(
        mut self,
        fork: Option<ForkFn<S>>,
        delete: Option<DeleteFn<S>>,
        create_token: Option<TokenFn<S>>,
    ) -> Self {
        self.fork = fork;
        self.delete = delete;
        self.create_token = create_token;
        self
    }

    /// Replaces the repository menu and Clone.
    pub(crate) fn a11y_actions(mut self, actions: Option<El>) -> Self {
        self.action_slot = actions;
        self
    }

    pub(crate) fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location().cloned() else {
            return el();
        };
        let labels = self.labels;
        let info = self.data.repo.data.as_ref();
        let name = location.repo.clone();
        let width = self.width;
        let compact = is_compact(width);
        let hide_mobile_description =
            location.file.as_deref().is_some_and(|file| !file.is_empty()) || location.tab == Tab::Tokens;
        let description = info.and_then(|repo| repo.description.as_deref()).filter(|text| !text.is_empty());
        let mobile_words = description.is_some() && !hide_mobile_description;

        let heading_key = format!("{}-title", self.key);
        let title_font = if compact { weight(BASE.lh(24.0), 600.0) } else { weight(BASE, 600.0) };
        let heading = row()
            .key(heading_key.clone())
            .role("heading")
            .level(2)
            .min_w(0.0)
            .items_center()
            .gap(8.0)
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .child(say(name.clone(), title_font, k.text_default).truncate());

        let mut words = col().min_w(0.0).max_w(576.0).gap(2.0).child(heading);
        if info.is_none() && self.data.repo.error.is_none() {
            let mut skeleton = ArtifactsSkeletonText::new(100.0).size(Size::Sm).build(k);
            skeleton = el().w(288.0).max_w_full().hidden(compact && hide_mobile_description).child(skeleton);
            words = words.child(skeleton);
        }
        if let Some(description) = description {
            let expanded = self.state.description_expanded;
            let hidden = compact && hide_mobile_description;
            let mut text = say(description, SM, k.text_subtle).wrap().wrap_anywhere();
            if expanded {
                text = text.max_h(144.0).scroll(ScrollSpec::default());
            } else {
                text = text.max_lines(2);
            }
            if hidden {
                text = text.hidden(true);
            }
            if expanded {
                text = text.focus_ring(2.0, 0.0, k.brand).focusable(true);
            }
            words = words.child(text);
        }

        let mut actions = self.action_slot.unwrap_or_else(|| {
            let mut slot = row().shrink_by(0.0).items_center().gap(if compact { 4.0 } else { 8.0 });
            let lens = lens_of(&self.access);
            let mut menu = ArtifactsRepoMenu::new(self.ui, self.state, self.data, self.options, labels)
                .width(width)
                .viewport(width, SHEET_VIEWPORT_HEIGHT)
                .state_lens(lens.clone());
            if let Some(fork) = self.fork.clone() {
                menu = menu.on_fork(move |s, name, target| fork(s, name, target));
            }
            if let Some(delete) = self.delete.clone() {
                menu = menu.on_delete(move |s, name, target| delete(s, name, target));
            }
            if let Some(token) = self.create_token.clone() {
                menu = menu.on_create_token(move |s, scope, target| token(s, scope, target));
            }
            slot = slot.child(menu.build(k, layer));
            if !compact {
                let mut clone = ArtifactsCloneButton::new(self.ui, self.state, self.data, self.options, labels)
                    .width(width)
                    .viewport(width, SHEET_VIEWPORT_HEIGHT)
                    .state_lens(lens);
                if let Some(token) = self.create_token.clone() {
                    clone = clone.on_create_token(move |s, scope, target| token(s, scope, target));
                }
                slot = slot.child(clone.build(k, layer));
            }
            slot
        });
        actions = actions.shrink_by(0.0);

        let access = Rc::clone(&self.access);
        let header_key = self.key.clone();
        let arrived = self.state.arrival
            && location.tab == Tab::Files
            && location.path.is_empty()
            && location.file.as_deref().is_none_or(str::is_empty);

        if compact {
            let mut line =
                row().key(format!("{}-row", self.key)).w_full().min_w(0.0).pt(12.0).pr(8.0).pb(8.0).pl(4.0).gap(4.0);
            line = if mobile_words { line.items_start() } else { line.items_center() };
            if self.back {
                let acc = Rc::clone(&self.access);
                let back = Button::icon_only(&icons::CARET_LEFT, labels.back_to_repositories.clone())
                    .ghost()
                    .size(Size::Lg)
                    .icon_size(20.0)
                    .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                        acc(s).navigate(None);
                    }))
                    .build(k);
                line = line.child(back.shrink_by(0.0));
                words = words.grow(1.0).min_w(0.0);
            } else {
                words = words.grow(1.0).min_w(0.0).pl(12.0);
            }
            line = line.child(words);
            line = line.child(actions);
            let mut header = col().w_full().min_w(0.0).shrink_by(0.0).child(line);
            if arrived {
                header = header.on_mount(move |s: &mut S, tx: &mut Tx| {
                    let state = access(s);
                    state.arrival = false;
                    tx.focus(heading_key.clone(), false);
                });
            }
            if mobile_words {
                header = header.items_start();
            }
            let _ = header_key;
            return header;
        }

        let nav = if self.back {
            let acc = Rc::clone(&self.access);
            let mut crumbs = row()
                .min_w(0.0)
                .grow(1.0)
                .items_center()
                .gap(2.0)
                .ml(-8.0)
                .child(
                    Button::new(labels.repositories.clone())
                        .ghost()
                        .size(Size::Sm)
                        .with(|e| e.shrink_by(0.0))
                        .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                            acc(s).navigate(None);
                        }))
                        .build(k),
                )
                .child(say("/", SM, k.text_subtle).unselectable());
            crumbs = crumbs.child(
                RepoSwitcher {
                    ui: self.ui,
                    state: self.state,
                    data: self.data,
                    options: self.options,
                    labels,
                    access: Rc::clone(&self.access),
                    key: format!("{}-switcher", self.key),
                    location: location.clone(),
                }
                .build(k, layer),
            );
            crumbs
        } else {
            row().grow(1.0)
        };

        let mut top = row().w_full().min_w(0.0).items_center().gap(12.0).child(nav).child(actions);
        let mut header = col().w_full().min_w(0.0).shrink_by(0.0).pt(12.0).pr(16.0).pb(8.0).pl(16.0).gap(8.0);
        header = header.child(top).child(words);
        if arrived {
            let access = Rc::clone(&self.access);
            header = header.on_mount(move |s: &mut S, tx: &mut Tx| {
                let state = access(s);
                state.arrival = false;
                tx.focus(heading_key.clone(), false);
            });
        }
        let _ = top;
        header
    }
}

struct RepoSwitcher<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    location: RepoLocation,
}

impl<S: 'static> RepoSwitcher<'_, S> {
    fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let labels = self.labels;
        let repo_name = self.location.repo.clone();
        let open = self.state.switcher_open;
        let visual = still(row())
            .h(26.0)
            .items_center()
            .gap(4.0)
            .px(8.0)
            .radius(6.0)
            .max_w(256.0)
            .min_w(0.0)
            .shrink()
            .hover_fill(k.tint)
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .unselectable()
            .child(say(repo_name.clone(), weight(XS, 500.0), k.text_default).truncate().min_w(0.0))
            .child(glyph(&icons::CARET_UP_DOWN, 14.0, k.text_subtle).shrink_by(0.0));
        let acc = Rc::clone(&self.access);
        let toggle_open = open;
        let trigger = headless::Button::new(focus_ring(still(visual), k))
            .label(labels.switch_repository.clone())
            .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                acc(s).switcher_open = !toggle_open;
            }))
            .build();
        let close_acc = Rc::clone(&self.access);
        let close = TxHandler::new(move |s: &mut S, _: &mut Tx| {
            close_acc(s).switcher_open = false;
        });
        let mut pop = headless::Popover::new(self.key.clone())
            .open(open)
            .role("menu")
            .label(labels.switch_repository.clone())
            .has_popup(Some(rune::HasPopup::Menu))
            .trigger(trigger)
            .floating(FloatingPlacement::new(Placement::BottomStart).gap(8.0))
            .on_close_handler(close.clone());
        if open {
            let items = self.data.repos.data.as_ref();
            let error = self.data.repos.error.is_some();
            let rows = if items.is_none() && !error {
                row().px(8.0).py(6.0).child(say(labels.loading.clone(), BASE, k.text_subtle))
            } else {
                let current_namespace = self.location.namespace.as_deref();
                let others: Vec<&Repo> = items
                    .map(|page| page.items.as_slice())
                    .unwrap_or(&[])
                    .iter()
                    .filter(|repo| {
                        repo.name != repo_name
                            || (repo.namespace.is_some() && repo.namespace.as_deref() != current_namespace)
                    })
                    .collect();
                let shown: Vec<&Repo> = others.iter().take(SWITCHER_LIMIT).copied().collect();
                let mut names: std::collections::HashSet<&str> = std::collections::HashSet::new();
                names.insert(repo_name.as_str());
                let mut duplicates: std::collections::HashSet<&str> = std::collections::HashSet::new();
                for repo in &shown {
                    if names.contains(repo.name.as_str()) {
                        duplicates.insert(repo.name.as_str());
                    }
                    names.insert(repo.name.as_str());
                }
                let has_more = self.data.repos.data.as_ref().is_some_and(|page| page.has_more);
                let more = error || others.len() > shown.len() || has_more;
                let mut list = col().w_full().padding(6.0);
                let mut at = 0;
                for repo in &shown {
                    let mut words = col().min_w(0.0).max_w(320.0).gap(2.0);
                    words = words.child(say(repo.name.clone(), BASE, k.text_default).truncate());
                    if duplicates.contains(repo.name.as_str()) {
                        if let Some(description) =
                            repo.description.as_deref().filter(|description| !description.is_empty())
                        {
                            words = words.child(say(description, XS, k.text_subtle).truncate());
                        }
                    }
                    let visual = still(row())
                        .w_full()
                        .items_center()
                        .px(8.0)
                        .py(6.0)
                        .radius(6.0)
                        .unselectable()
                        .focus_highlight(k.tint)
                        .no_focus_ring()
                        .child(words.a11y_hidden());
                    let acc = Rc::clone(&self.access);
                    let close = close.clone();
                    let namespace = repo.namespace.clone();
                    let name = repo.name.clone();
                    let item = headless::MenuItem::new(at.to_string(), name.clone())
                        .visual(visual)
                        .build_menu_item(format!("{}-item-{at}", self.key), at == 0)
                        .position_in_set(at + 1, shown.len().max(1))
                        .press_on_return()
                        .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                            acc(s).open_repo(namespace.clone(), name.clone());
                        }));
                    list = list.child(item);
                    at += 1;
                }
                if more || shown.is_empty() {
                    if !shown.is_empty() {
                        list = list.child(el().h(1.0).my(4.0).mx(-4.0).fill(k.hairline).role("separator"));
                    }
                    let acc = Rc::clone(&self.access);
                    let close = close.clone();
                    let visual = still(row())
                        .w_full()
                        .items_center()
                        .px(8.0)
                        .py(6.0)
                        .radius(6.0)
                        .unselectable()
                        .focus_highlight(k.tint)
                        .no_focus_ring()
                        .child(say(labels.all_repositories.clone(), BASE, k.text_default).a11y_hidden());
                    let item = headless::MenuItem::new(at.to_string(), labels.all_repositories.clone())
                        .visual(visual)
                        .build_menu_item(format!("{}-item-{at}", self.key), shown.is_empty())
                        .position_in_set(at + 1, at + 1)
                        .press_on_return()
                        .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                            acc(s).navigate(None);
                        }));
                    list = list.child(item);
                }
                list
            };
            let view = col().w_full().shrink().radius(8.0).scroll(ScrollSpec::default()).child(rows);
            let surface = ringed(col().min_w(144.0).max_w(360.0).radius(8.0).fill(k.control), 1.0, k.line, SHADOW_LG)
                .focus_group()
                .child(view);
            pop = pop.content(popup_motion(surface, 0.95));
        }
        pop.build(layer)
    }
}

// Placeholders; later parts replace them.
pub(crate) struct ArtifactsRepoTabs<'a, S: 'static> {
    _state: &'a ArtifactsState,
    _data: &'a ArtifactsData,
    _options: &'a ArtifactsOptions,
    _labels: &'a Labels,
    _access: Access<S>,
    _key: String,
    _width: f32,
}

impl<'a, S: 'static> ArtifactsRepoTabs<'a, S> {
    pub(crate) fn new(
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: Access<S>,
    ) -> ArtifactsRepoTabs<'a, S> {
        ArtifactsRepoTabs {
            _state: state,
            _data: data,
            _options: options,
            _labels: labels,
            _access: access,
            _key: String::new(),
            _width: 0.0,
        }
    }

    pub(crate) fn key(mut self, key: impl Into<String>) -> Self {
        self._key = key.into();
        self
    }

    pub(crate) fn width(mut self, width: f32) -> Self {
        self._width = width;
        self
    }

    pub(crate) fn build(self, _k: &Theme) -> El {
        el()
    }
}

pub(crate) struct ArtifactsPathBar<'a, S: 'static> {
    _ui: &'a Ui,
    _state: &'a ArtifactsState,
    _data: &'a ArtifactsData,
    _options: &'a ArtifactsOptions,
    _labels: &'a Labels,
    _access: Access<S>,
    _key: String,
    _width: f32,
    _menu: Option<TokenFn<S>>,
}

impl<'a, S: 'static> ArtifactsPathBar<'a, S> {
    pub(crate) fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: Access<S>,
    ) -> ArtifactsPathBar<'a, S> {
        ArtifactsPathBar {
            _ui: ui,
            _state: state,
            _data: data,
            _options: options,
            _labels: labels,
            _access: access,
            _key: String::new(),
            _width: 0.0,
            _menu: None,
        }
    }

    pub(crate) fn key(mut self, key: impl Into<String>) -> Self {
        self._key = key.into();
        self
    }

    pub(crate) fn width(mut self, width: f32) -> Self {
        self._width = width;
        self
    }

    pub(crate) fn button_size(self, _size: Size) -> Self {
        self
    }

    pub(crate) fn menu(mut self, create_token: Option<TokenFn<S>>) -> Self {
        self._menu = create_token;
        self
    }

    pub(crate) fn build(self, _k: &Theme, _layer: &mut Vec<El>) -> El {
        el()
    }
}

struct ArtifactsRepoContent<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    width: f32,
    arrived: bool,
    create_token: Option<TokenFn<S>>,
    load_more: Option<TxHandler>,
}

impl<S: 'static> ArtifactsRepoContent<'_, S> {
    fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let _ = (self.state, self.data, self.options, self.labels, k, layer);
        el()
    }
}
