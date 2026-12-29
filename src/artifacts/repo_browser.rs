//! Repository header, tabs, breadcrumbs, ref picker and path bar.

use std::collections::HashMap;
use std::rc::Rc;

use rune::text::advance;
use rune::{
    Anim, AnimExt, Autocapitalize, Blend, BoolHandler, Current, Cursor, Curve, Easing, EditLens, El, EnterKeyHint,
    Icon, Key, KeyEvent, KeyHandler, LayoutHandler, OverscrollBehavior, ScrollPos, ScrollSpec, StateAccess, TextEdit,
    TextStyle, Transition, Tx, TxHandler, Velocity, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Placement};

use super::actions::{
    ArtifactsCloneButton, ArtifactsDeleteButton, ArtifactsForkButton, ArtifactsRepoMenu, StateLens, state_lens,
};
use super::commits::{ArtifactsCommitView, ArtifactsCommits};
use super::compare::ArtifactsCompare;
use super::file_tree::{ArtifactsFileSheet, ArtifactsFileTree, FileSearch};
use super::files::{
    ArtifactsFileControls, ArtifactsFileView, ArtifactsFiles, ArtifactsFinder, displayed_file_path, finder_cell_key,
    finder_input_key_handler,
};
use super::labels::Labels;
use super::previews::options_file_icon;
use super::refs::{RefChoiceLabels, RefChoicesInput, build_ref_choices, ref_for_location};
use super::root::{Access, ArtifactsRepoParts, FileActionFn, moved, moved_lens};
use super::shared::{
    ArtifactsErrorState, ArtifactsFileLabel, ArtifactsSearchMorph, ArtifactsSheetGroup, ArtifactsSkeletonText,
    FocusStop, closed_dialog, closes_on_outside_press, on_row_key, sheet_body_classes, sheet_row_classes, tipped,
};
use super::state::BRANCH_LABEL_EASE;
use super::state::{ArtifactsState, TabStrip, ToolbarMode};
use super::tokens::ArtifactsTokens;
use super::types::{ArtifactsData, ArtifactsOptions, Location, Refs, Repo, RepoLocation, Tab};
use super::util::{
    base_name, derive_repo_state, find_readme, linked, ref_label, resolve_current_ref, resolve_default_branch,
    resolve_location,
};
use crate::base::popup_holder;
use crate::base::smooth_scroll_axis;
use crate::base::{
    EASE, SHADOW_LG, Size, focus_line_ring, focus_ring, glyph, press_fill_feel, press_ink_feel, press_surface, ringed,
    say, say_pretty, still,
};
use crate::dialog::LayerDialog;
use crate::input::bare;
use crate::nav::tab_scroll_target;
use crate::type_::{BASE, MD, SM, XS, weight};
use crate::ui::TabStops;
use crate::{
    Banner, BannerVariant, Button, ButtonVariant, Dropdown, DropdownItem, InputGroup, Popover, Theme, Tooltip, Ui,
    icons,
};

/// Where the tabs fade out when more of them lie beyond the edge.
const TAB_FADE: f32 = 48.0;
/// Kumo's own icon, a rectangle and a line of 0.75 points, as outlines.
const SIDEBAR_FRAME: Icon = Icon::svg(
    "sidebar_frame",
    r##"<svg viewBox="0 0 12 12" fill="currentColor"><path fill-rule="evenodd" d="M1.875 1.875h8.25a.75.75 0 0 1 .75.75v6.75a.75.75 0 0 1-.75.75h-8.25a.75.75 0 0 1-.75-.75v-6.75a.75.75 0 0 1 .75-.75zM1.875 2.625v6.75h8.25v-6.75z"/></svg>"##,
);
const SIDEBAR_DIVIDER: Icon = Icon::svg(
    "sidebar_divider",
    r##"<svg viewBox="0 0 12 12" fill="currentColor"><path d="M3.75 2.25h.75v7.5h-.75z"/></svg>"##,
);
const SWITCHER_LIMIT: usize = 50;
const XS_MONO: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0).mono();
const DRAWER_EASE: Easing = Easing::cubic(0.2, 0.0, 0.0, 1.0);
const DEFAULT_VIEWPORT_HEIGHT: f32 = 768.0;

pub(super) fn lens_of<S: 'static>(access: &Access<S>) -> StateLens {
    let access = Rc::clone(access);
    state_lens(move |s: &mut S| access(s))
}

fn is_compact(width: f32) -> bool {
    width < 640.0
}

fn sidebar_open(state: &ArtifactsState, mode: ToolbarMode) -> bool {
    if mode == ToolbarMode::Narrow { state.narrow_sidebar_open } else { state.sidebar_open }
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

impl<'a, S: 'static> ArtifactsRepoParts<'a, S> {
    /// The breadcrumbs, name, description and actions. `actions` replaces the menu and Clone.
    pub fn header(&self, actions: Option<El>, k: &Theme, layer: &mut Vec<El>) -> El {
        ArtifactsRepoHeader::new(self.ui, self.state, self.data, self.options, self.labels, Rc::clone(&self.access))
            .key(format!("{}-header", self.key))
            .width(self.width)
            .back(self.options.back)
            .actions(actions.unwrap_or_else(|| {
                let compact = is_compact(self.width);
                let mut slot =
                    row().shrink_by(0.0).items_center().gap(if compact { 4.0 } else { 8.0 }).child(self.menu(k, layer));
                if !compact {
                    slot = slot.child(self.clone_button(|button| button, k, layer));
                }
                slot
            }))
            .build(k, layer)
    }

    /// Files, Compare, Commits and Tokens.
    pub fn tabs(&self, k: &Theme) -> El {
        ArtifactsRepoTabs::new(
            self.state,
            self.data,
            self.options,
            self.labels,
            Rc::clone(&self.access),
            self.ui.tab_stops.clone(),
        )
        .key(format!("{}-tabs", self.key))
        .width(self.width)
        .build(k)
    }

    /// The branch picker, the path and the file finder.
    pub fn path_bar(&self, k: &Theme, layer: &mut Vec<El>) -> El {
        ArtifactsPathBar::new(self.ui, self.state, self.data, self.options, self.labels, Rc::clone(&self.access))
            .key(format!("{}-path-bar", self.key))
            .width(self.width)
            .viewport_width(self.viewport_width)
            .viewport_height(self.viewport_height)
            .on_download(self.download.clone())
            .on_keep_searching(self.keep_searching.clone())
            .build(k, layer)
    }

    /// What the open tab shows.
    pub fn content(&self, k: &Theme, layer: &mut Vec<El>) -> El {
        ArtifactsRepoContent { view: self }.build(k, layer)
    }

    /// The menu with Fork and Delete, and on narrow blocks also Clone, Tokens and the open file's actions.
    pub fn menu(&self, k: &Theme, layer: &mut Vec<El>) -> El {
        let mut menu = ArtifactsRepoMenu::new(self.ui, self.state, self.data, self.options, self.labels)
            .key(self.key.clone())
            .width(self.width)
            .viewport(self.viewport_width, self.viewport_height)
            .state_lens(lens_of(&self.access));
        if let Some(fork) = self.fork_repo.clone() {
            menu = menu.on_fork(move |s, name, target| fork(s, name, target));
        }
        if let Some(delete) = self.delete_repo.clone() {
            menu = menu.on_delete(move |s, name, target| delete(s, name, target));
        }
        if let Some(token) = self.create_token.clone() {
            menu = menu.on_create_token(move |s, scope, target| token(s, scope, target));
        }
        if let Some(download) = self.download.clone() {
            menu = menu.on_download(move |s, file, tx| download(s, file, tx));
        }
        menu.build(k, layer)
    }

    /// Clone. `style` sets its variant, size and label.
    pub fn clone_button(
        &self,
        style: impl FnOnce(ArtifactsCloneButton<'a>) -> ArtifactsCloneButton<'a>,
        k: &Theme,
        layer: &mut Vec<El>,
    ) -> El {
        let mut clone = ArtifactsCloneButton::new(self.ui, self.state, self.data, self.options, self.labels)
            .key(self.key.clone())
            .width(self.width)
            .viewport(self.viewport_width, self.viewport_height)
            .state_lens(lens_of(&self.access));
        if let Some(token) = self.create_token.clone() {
            clone = clone.on_create_token(move |s, scope, target| token(s, scope, target));
        }
        style(clone).build(k, layer)
    }

    /// Fork, outside the menu. `style` sets its variant, size and label.
    pub fn fork_button(
        &self,
        style: impl FnOnce(ArtifactsForkButton<'a>) -> ArtifactsForkButton<'a>,
        k: &Theme,
        layer: &mut Vec<El>,
    ) -> El {
        let mut button = ArtifactsForkButton::new(self.ui, self.state, self.options, self.labels)
            .key(self.key.clone())
            .viewport(self.viewport_width, self.viewport_height)
            .state_lens(lens_of(&self.access));
        if let Some(fork) = self.fork_repo.clone() {
            button = button.on_fork(move |s, name, target| fork(s, name, target));
        }
        style(button).build(k, layer)
    }

    /// Delete, outside the menu. `style` sets its variant, size and label.
    pub fn delete_button(
        &self,
        style: impl FnOnce(ArtifactsDeleteButton<'a>) -> ArtifactsDeleteButton<'a>,
        k: &Theme,
        layer: &mut Vec<El>,
    ) -> El {
        let mut button = ArtifactsDeleteButton::new(self.ui, self.state, self.options, self.labels)
            .key(self.key.clone())
            .viewport(self.viewport_width, self.viewport_height)
            .state_lens(lens_of(&self.access));
        if let Some(delete) = self.delete_repo.clone() {
            button = button.on_delete(move |s, name, target| delete(s, name, target));
        }
        style(button).build(k, layer)
    }
}

/// One repository: header, tabs, the path bar, then the content.
pub(crate) struct ArtifactsRepoBrowser<'a, S: 'static> {
    view: ArtifactsRepoParts<'a, S>,
    back: bool,
    viewport_height: f32,
}

impl<'a, S: 'static> ArtifactsRepoBrowser<'a, S> {
    pub(crate) fn new(view: ArtifactsRepoParts<'a, S>) -> ArtifactsRepoBrowser<'a, S> {
        let back = view.options.back;
        let viewport_height = view.viewport_height;
        ArtifactsRepoBrowser { view, back, viewport_height }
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
                let back = Button::new(labels.back_to_repositories.clone())
                    .variant(ButtonVariant::Secondary)
                    .size(Size::Sm)
                    .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                        moved(s, tx, &access, |state| state.navigate(None));
                    }))
                    .build(k);
                actions = actions.child(linked(back, self.view.options, None));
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
            let actions = before_push.then(|| self.view.menu(k, layer));
            body = body.child(self.view.header(actions, k, layer));
            if !before_push {
                body = body.child(self.view.tabs(k)).child(self.view.path_bar(k, layer));
            }
            body = body.child(self.view.content(k, layer));
        }

        let mut card = col().w_full().min_w(0.0);
        if has_split_pane && !error_only {
            let split_height = if has_file_sidebar(state, data) || !is_compact(width) {
                (self.viewport_height - 48.0).max(0.0)
            } else {
                (self.viewport_height - 24.0).max(0.0)
            };
            card = card.h(split_height).shrink_by(0.0);
        } else {
            card = card.grow(1.0).min_h(0.0);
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
    actions: El,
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
            actions: el(),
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

    pub(crate) fn actions(mut self, actions: El) -> Self {
        self.actions = actions;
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
        let title_font = if compact { weight(MD, 600.0) } else { weight(BASE, 600.0) };
        let heading = crate::display::browser_outline(
            row()
                .key(heading_key.clone())
                .role("heading")
                .level(2)
                .min_w(0.0)
                .items_center()
                .gap(8.0)
                .focusable(true)
                .tab_index(-1),
            k,
        )
        .child(say(name.clone(), title_font, k.text_default).truncate())
        .help(name.clone());

        let mut words = col().min_w(0.0).max_w(576.0).gap(2.0).child(heading);
        if info.is_none() && self.data.repo.error.is_none() {
            let mut skeleton = ArtifactsSkeletonText::new(100.0).size(Size::Sm).build(k);
            skeleton = el().w(288.0).max_w_full().hidden(compact && hide_mobile_description).child(skeleton);
            words = words.child(skeleton);
        }
        if let Some(description) = description {
            let expanded = self.state.description_expanded;
            let hidden = compact && hide_mobile_description;
            let description_id = format!("{}-description", self.key);
            let width_key = format!("{}-description-width", self.key);
            let probe_width = self
                .ui
                .artifacts
                .measured_width(&width_key)
                .filter(|seen| *seen > 0.01)
                .unwrap_or_else(|| (width - 32.0).clamp(1.0, 576.0));
            let cut = rune::text::measure_lines_with(
                description,
                SM,
                Some(probe_width),
                rune::text::RichLayoutOptions::new().wrap_anywhere(),
            )
            .len()
                > 2;
            let mut text =
                say_pretty(description, SM, k.text_subtle).wrap().wrap_anywhere().key(description_id.clone());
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
            let ui_lens = Rc::clone(&self.ui.lens);
            let width_for_handler = width_key.clone();
            text = text.on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
                let seen = rect[2];
                if seen > 0.01 {
                    let ui = ui_lens(s);
                    if ui.artifacts.measured_width(&width_for_handler).is_none_or(|known| (known - seen).abs() > 0.01) {
                        ui.artifacts.set_measured_width(&width_for_handler, seen);
                    } else {
                        tx.live_only();
                    }
                } else {
                    tx.live_only();
                }
            }));
            words = words.child(text);
            if cut {
                let acc = Rc::clone(&self.access);
                let mut button =
                    Button::new(if expanded { labels.show_less.clone() } else { labels.show_more.clone() })
                        .ghost()
                        .size(Size::Xs)
                        .on_press(TxHandler::new(move |s: &mut S, _tx: &mut Tx| {
                            let state = acc(s);
                            state.description_expanded = !expanded;
                        }))
                        .build(k)
                        .expanded(expanded)
                        .controls(description_id)
                        .ml(-6.0);
                if compact {
                    button = button.min_h(32.0);
                }
                if hidden {
                    button = button.hidden(true);
                }
                words = words.child(row().items_center().child(button));
            }
        }

        let actions = self.actions.shrink_by(0.0);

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
                    .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                        moved(s, tx, &acc, |state| state.navigate(None));
                    }))
                    .build(k);
                let back = linked(back, self.options, None);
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
                    let ring = state.arrival_ring;
                    state.arrival_ring = false;
                    tx.focus(heading_key.clone(), ring);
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
                .role("navigation")
                .label(labels.repository_crumbs.clone())
                .min_w(0.0)
                .grow(1.0)
                .items_center()
                .gap(2.0)
                .ml(-8.0)
                .child(
                    linked(
                        Button::new(labels.repositories.clone())
                            .ghost()
                            .size(Size::Sm)
                            .with(|e| e.shrink_by(0.0))
                            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                                moved(s, tx, &acc, |state| state.navigate(None));
                            }))
                            .build(k),
                        self.options,
                        None,
                    )
                    .help(labels.back_to_repositories.clone()),
                )
                .child(say("/", SM, k.text_subtle).unselectable());
            crumbs = crumbs.child(
                RepoSwitcher {
                    ui: self.ui,
                    state: self.state,
                    data: self.data,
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

        let mut leading = col().min_w(0.0).grow(1.0).gap(8.0);
        if self.back {
            leading = leading.child(nav);
        }
        leading = leading.child(words);
        let mut header = row()
            .w_full()
            .min_w(0.0)
            .shrink_by(0.0)
            .items_start()
            .gap(12.0)
            .pt(12.0)
            .pr(16.0)
            .pb(8.0)
            .pl(16.0)
            .child(leading)
            .child(actions);
        if arrived {
            let access = Rc::clone(&self.access);
            header = header.on_mount(move |s: &mut S, tx: &mut Tx| {
                let state = access(s);
                state.arrival = false;
                let ring = state.arrival_ring;
                state.arrival_ring = false;
                tx.focus(heading_key.clone(), ring);
            });
        }
        header
    }
}

struct RepoSwitcher<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    location: RepoLocation,
}

impl<S: 'static> RepoSwitcher<'_, S> {
    fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let labels = self.labels;
        let open = self.state.switcher_open;
        let visual = press_fill_feel(
            still(row())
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
                .child(say(self.location.repo.clone(), weight(XS, 500.0), k.text_default).truncate().min_w(0.0))
                .child(glyph(&icons::CARET_UP_DOWN, 14.0, k.text_subtle).shrink_by(0.0)),
            k.interact,
        );
        let trigger =
            headless::Button::new(focus_ring(still(visual), k)).label(labels.switch_repository.clone()).build();
        let acc = Rc::clone(&self.access);
        let menu = Dropdown::new(self.ui, self.key.clone(), labels.switch_repository.clone(), open)
            .align(rune::Align::Start)
            .on_open_change(move |s: &mut S, open| acc(s).switcher_open = open);
        let menu = if open { self.items(menu, k) } else { menu };
        let trigger = menu.build(trigger, k, layer);
        Tooltip::new(self.ui, format!("{}-tip", self.key), labels.switch_repository.clone())
            .disabled(open)
            .build(trigger, k, layer)
    }

    fn items<'m>(&self, mut menu: Dropdown<'m>, k: &Theme) -> Dropdown<'m> {
        let labels = self.labels;
        let current = self.location.repo.as_str();
        let page = self.data.repos.data.as_ref();
        let error = self.data.repos.error.is_some();
        if page.is_none() && !error {
            return menu.item(DropdownItem::new(labels.loading.clone()).disabled(true));
        }
        let others: Vec<&Repo> = page
            .map_or(&[][..], |page| page.items.as_slice())
            .iter()
            .filter(|repo| {
                repo.name != current || (repo.namespace.is_some() && repo.namespace != self.location.namespace)
            })
            .collect();
        let shown = &others[..others.len().min(SWITCHER_LIMIT)];
        let mut counts: HashMap<&str, usize> = HashMap::with_capacity(shown.len());
        for repo in shown {
            *counts.entry(repo.name.as_str()).or_insert(0) += 1;
        }
        for repo in shown {
            // A name that shows twice needs its description to tell the two apart.
            let twice = repo.name == current || counts.get(repo.name.as_str()).copied().unwrap_or(0) > 1;
            let mut words =
                col().min_w(0.0).max_w(320.0).gap(2.0).child(say(repo.name.clone(), BASE, k.text_default).truncate());
            if let Some(text) = repo.description.as_deref().filter(|text| twice && !text.is_empty()) {
                words = words.child(say(text, XS, k.text_subtle).truncate());
            }
            let acc = Rc::clone(&self.access);
            let (namespace, name) = (repo.namespace.clone(), repo.name.clone());
            menu =
                menu.item(DropdownItem::new(repo.name.clone()).body(words).on_press(move |s: &mut S, tx: &mut Tx| {
                    moved(s, tx, &acc, |state| state.open_repo(namespace.clone(), name.clone()));
                }));
        }
        if error || others.len() > shown.len() || page.is_some_and(|page| page.has_more) || shown.is_empty() {
            if !shown.is_empty() {
                menu = menu.separator();
            }
            let acc = Rc::clone(&self.access);
            menu = menu.item(DropdownItem::new(labels.all_repositories.clone()).on_press(
                move |s: &mut S, tx: &mut Tx| {
                    moved(s, tx, &acc, |state| state.navigate(None));
                },
            ));
        }
        menu
    }
}

// =============================================================================
// RepoTabs: Files, Compare, Commits, Tokens
// =============================================================================

/// Files, Compare (when the root has `compare`), Commits and Tokens.
pub(crate) struct ArtifactsRepoTabs<'a, S: 'static> {
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    stops: TabStops,
    key: String,
    width: f32,
}

impl<'a, S: 'static> ArtifactsRepoTabs<'a, S> {
    pub(crate) fn new(
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: Access<S>,
        stops: TabStops,
    ) -> ArtifactsRepoTabs<'a, S> {
        ArtifactsRepoTabs { state, data, options, labels, access, stops, key: "artifacts-tabs".into(), width: 1024.0 }
    }

    pub(crate) fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub(crate) fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    pub(crate) fn build(self, k: &Theme) -> El {
        let _ = self.data;
        let Some(location) = self.state.repo_location().cloned() else {
            return el();
        };
        let labels = self.labels;
        let options = self.options;
        let compact = is_compact(self.width);
        let mut items: Vec<(Tab, String, &'static Icon)> = vec![(Tab::Files, labels.files.clone(), &icons::FOLDER)];
        if options.has_compare {
            items.push((Tab::Compare, labels.compare.clone(), &icons::GIT_DIFF));
        }
        items.push((Tab::Commits, labels.commits.clone(), &icons::GIT_COMMIT));
        if options.has_tokens {
            items.push((Tab::Tokens, labels.tokens.clone(), &icons::LOCK_SIMPLE));
        }
        // Kumo keeps the Tokens tab mounted and hides it by class, so only the options and
        // labels below count as child or text changes for its overflow observer.
        let tab_sig = format!(
            "{}|{}|{}|{}|{}|{}",
            options.has_compare, options.has_tokens, labels.files, labels.compare, labels.commits, labels.tokens
        );
        if compact {
            items.retain(|(tab, _, _)| *tab != Tab::Tokens || location.tab == Tab::Tokens);
        }
        let order: Vec<Tab> = items.iter().map(|(tab, _, _)| *tab).collect();
        let selected = order.iter().position(|tab| *tab == location.tab).unwrap_or(0);
        let tab_labels: Vec<&str> = items.iter().map(|(_, text, _)| text.as_str()).collect();
        let entry = self.stops.entry(&self.key, selected, &tab_labels);
        // Leaving Tokens on a phone is still a move inside the same tab row. The Tokens
        // slot appears by a class change, so the row only starts fresh when it appears.
        let tokens_slot = order.len() == 4;
        let keep_tokens_slot = tokens_slot || (compact && self.state.tab_before == Some(Tab::Tokens));
        let mark_place = format!(
            "{}-{}-{}",
            location.namespace.as_deref().unwrap_or(""),
            location.repo,
            if keep_tokens_slot { 4 } else { 3 }
        );
        let font = weight(BASE, 500.0);
        // Padding, a 14-point icon, a 6-point gap and the text; the tabs stand 16 points apart.
        let widths: Vec<f32> = items.iter().map(|(_, text, _)| advance(text, font) + 36.0).collect();
        let mark_x = widths.iter().take(selected).map(|width| width + 16.0).sum::<f32>();
        let mark_w = widths.get(selected).copied().unwrap_or(0.0);
        let (stops, tab_key) = (self.stops.clone(), self.key.clone());
        let tabs_el = items.into_iter().enumerate().map(|(index, (tab, text, icon))| {
            let visual = still(row())
                .h(24.0)
                .items_center()
                .gap(6.0)
                .px(8.0)
                .radius(4.0)
                .cursor(Cursor::Pointer)
                .unselectable()
                .child(glyph(icon, 14.0, k.text_default))
                .child(say(text.clone(), font, k.text_default).nowrap().a11y_hidden());
            let visual = press_fill_feel(focus_ring(visual, k).hover_fill(k.tint), k.interact);
            let (stops, tab_key) = (stops.clone(), tab_key.clone());
            let visual = visual.chain_on_focus_change_handler(BoolHandler::from_erased(move |_, on, tx| {
                stops.note_focus(&tab_key, index, on);
                tx.live_only();
            }));
            // Only the web gives a tab its address; a native window keeps the tab as it was.
            let visual = if cfg!(target_arch = "wasm32") {
                linked(visual.role("tab"), options, Some(&Location::Repo(tab_place(&location, tab))))
            } else {
                visual
            };
            headless::TabItem::new(tab.as_str().to_owned(), text).trigger(visual)
        });
        let lens = lens_of(&self.access);
        let mut tabs = headless::Tabs::new(self.key.clone())
            .label(labels.repository_tabs.clone())
            .selected(selected)
            .activation(headless::TabActivation::Manual)
            .tabs(tabs_el)
            .tablist(
                row()
                    .w_fit()
                    .h(37.0)
                    .px(12.0)
                    .pt(8.0)
                    .gap(16.0)
                    .items_start()
                    .focus_group_active(format!("{}-tab-{entry}", self.key)),
            );
        let view_key = format!("{}-strip", self.key);
        let list_key = view_key.clone();
        tabs = tabs.on_select_handler(Rc::new(move |mut s, index: usize, _, tx: &mut Tx| {
            let Some(tab) = order.get(index).copied() else {
                return;
            };
            let state = lens(s.reborrow());
            let strip = state.tab_strip;
            if let Some(target) = tab_scroll_target(strip.viewport, &widths, strip.offset, index, 12.0, 16.0) {
                smooth_scroll_axis(list_key.clone(), 0, target.clamp(0.0, strip.max), tx);
            }
            let current = location.clone();
            if tab == current.tab {
                return;
            }
            state.tab_returns = state.tab_before.replace(current.tab) == Some(tab);
            let next = tab_place(&current, tab);
            let was_open = current.tab == Tab::Commits;
            let now = tx.clock();
            moved_lens(s, tx, &lens, |state| {
                state.navigate(Some(Location::Repo(next)));
                state.arrival = false;
                state.note_branch_label(was_open, now);
            });
            release_branch_label(tx, &lens);
        }));
        let tablist = tabs.build_tablist();
        // CSS shortens a move only when it turns back to where it began.
        let slide = if self.state.tab_returns {
            Curve::tween_proportional(0.2, EASE)
        } else {
            Curve::tween(0.2, EASE).blend(Blend::Merge).velocity(Velocity::Zero)
        };
        // A new repository is a new tab bar in Kumo, and the Tokens tab appears and
        // disappears with a class; start the indicator fresh when either changes.
        let mark = el()
            .key(format!("{}-mark-{}", self.key, mark_place))
            .absolute(12.0, 35.0)
            .h(2.0)
            .w(mark_w)
            .animated_width(mark_w, slide)
            .offset(mark_x, 0.0)
            .offset_motion(slide)
            .animated_changes()
            .frame_motion(Anim::INSTANT)
            .fill(k.brand)
            .transition(Transition::none())
            .inert()
            .a11y_hidden();
        let strip = self.state.tab_strip;
        let overflow = self.state.tab_fade;
        let scroll_lens = lens_of(&self.access);
        let view = row()
            .key(view_key)
            .w_full()
            .h(38.0)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
            .border_layout()
            .scroll_x()
            .scroll_margin(TAB_FADE)
            .scroll_mouse_drag(true)
            .overscroll_behavior_x(OverscrollBehavior::Contain)
            .cursor(if overflow { Cursor::Grab } else { Cursor::Default })
            .on_scroll_offset_handler(move |mut s: StateAccess, pos: ScrollPos, tx: &mut Tx| {
                let state = scroll_lens(s.reborrow());
                let next = TabStrip { offset: pos.offset[0], max: pos.max[0], viewport: pos.viewport[0] };
                let prev = state.tab_strip;
                // Kumo measures overflow on mount, resize, scroll and tab or label changes,
                // not every frame; a tab shown by a class change keeps the old measurement.
                let children = state.tab_sig != tab_sig;
                if children {
                    state.tab_sig = tab_sig.clone();
                }
                if prev.viewport <= 0.0
                    || children
                    || (prev.viewport - next.viewport).abs() > 0.01
                    || (prev.offset - next.offset).abs() > 0.01
                {
                    state.tab_fade = next.max > 1.0;
                }
                if prev == next {
                    tx.live_only();
                } else {
                    state.tab_strip = next;
                }
            });
        let mut clip = row().key(format!("{}-clip", self.key)).w_full().h(38.0);
        if overflow {
            let end = (strip.max - strip.offset).clamp(0.0, TAB_FADE);
            clip = clip.clip_fade_x_linear(strip.offset.clamp(0.0, TAB_FADE), end);
        }
        col()
            .w_full()
            .min_w(0.0)
            .shrink_by(0.0)
            .h(38.0)
            .child(clip.child(view.child(el().w_fit().h(37.0).child(tablist).child(mark))))
    }
}

/// The place that opens `tab` from `current`, as the tab row links it.
fn tab_place(current: &RepoLocation, tab: Tab) -> RepoLocation {
    let mut next = RepoLocation::new(current.repo.clone());
    next.namespace = current.namespace.clone();
    next.git_ref = current.git_ref.clone();
    next.tab = tab;
    if tab == Tab::Compare {
        if current.tab == Tab::Compare {
            next.base = current.base.clone();
            next.head = current.head.clone();
            next.compare_mode = current.compare_mode;
        } else {
            next.head = current.git_ref.clone();
        }
    }
    next
}

// =============================================================================
// Breadcrumbs
// =============================================================================

/// The repository root and folder crumbs above the files.
pub(crate) struct ArtifactsBreadcrumbs<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
}

impl<'a, S: 'static> ArtifactsBreadcrumbs<'a, S> {
    pub(crate) fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: Access<S>,
    ) -> ArtifactsBreadcrumbs<'a, S> {
        ArtifactsBreadcrumbs { ui, state, options, labels, access, key: "artifacts-breadcrumbs".into() }
    }

    pub(crate) fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub(crate) fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location().cloned() else {
            return el();
        };
        let labels = self.labels;
        let raw_path = location.file.clone().filter(|file| !file.is_empty()).unwrap_or_else(|| location.path.clone());
        let is_file = location.file.as_deref().is_some_and(|file| !file.is_empty());
        let mut parts: Vec<&str> = raw_path.split('/').filter(|part| !part.is_empty()).collect();
        let depth = if is_file { parts.len().saturating_sub(1) } else { parts.len() };
        let current = parts.pop().map(str::to_owned);
        let folders: Vec<(String, String)> =
            parts.iter().enumerate().map(|(index, name)| ((*name).to_owned(), parts[..=index].join("/"))).collect();
        let mut crumbs = row()
            .role("navigation")
            .label(labels.path.clone())
            .h(40.0)
            .min_w(0.0)
            .grow(1.0)
            .shrink()
            .mr(16.0)
            .items_center()
            .gap(2.0);
        if let Some(current) = current {
            crumbs = crumbs
                .child(crumb_link(
                    location.repo.clone(),
                    String::new(),
                    0.25,
                    labels,
                    Rc::clone(&self.access),
                    self.options,
                    &location,
                    k,
                ))
                .child(glyph(&icons::CRUMB, 24.0, k.text_inactive));
            if depth > 2 {
                crumbs = crumbs.child(self.parent_folders(&folders, &location, k, layer)).child(glyph(
                    &icons::CRUMB,
                    24.0,
                    k.text_inactive,
                ));
            } else {
                for (name, path) in folders {
                    crumbs = crumbs
                        .child(crumb_link(
                            name,
                            path,
                            0.18,
                            labels,
                            Rc::clone(&self.access),
                            self.options,
                            &location,
                            k,
                        ))
                        .child(glyph(&icons::CRUMB, 24.0, k.text_inactive));
                }
            }
            let label = if is_file {
                ArtifactsFileLabel::new(format!("{}-current", self.key), current.clone())
                    .style(weight(SM, 500.0))
                    .build(k)
            } else {
                say(current.clone(), weight(SM, 500.0), k.text_default).truncate()
            };
            crumbs = crumbs.child(row().min_w(0.0).items_center().gap(4.0).current(Current::Page).child(label));
        } else {
            crumbs = crumbs.child(row().items_center().current(Current::Page).child(say(
                location.repo.clone(),
                weight(SM, 500.0),
                k.text_default,
            )));
        }
        crumbs
    }

    fn parent_folders(
        &self,
        folders: &[(String, String)],
        location: &RepoLocation,
        k: &Theme,
        layer: &mut Vec<El>,
    ) -> El {
        let open = self.state.parents_open;
        let trigger = Button::icon_only(&icons::DOTS_THREE_BOLD, self.labels.parent_folders.clone())
            .ghost()
            .size(Size::Sm)
            .icon_size(14.0)
            .key(format!("{}-trigger", self.key))
            .build(k);
        let access = Rc::clone(&self.access);
        let mut pop = Popover::new(self.ui, format!("{}-popover", self.key), open)
            .align(rune::Align::Start)
            .gap(6.0)
            .arrow(false)
            .pad(0.0)
            .width(208.0)
            .label(self.labels.parent_folders.clone())
            .on_open_change(move |s: &mut S, open| access(s).parents_open = open);
        if open {
            let mut list = col().w_full().padding(4.0);
            for (name, path) in folders {
                let visual = press_fill_feel(
                    still(row())
                        .w_full()
                        .h(26.0)
                        .items_center()
                        .gap(8.0)
                        .px(8.0)
                        .radius(6.0)
                        .cursor(Cursor::Pointer)
                        .hover_fill(k.tint)
                        .hover_group_pointer()
                        .child(glyph(&icons::FOLDER, 14.0, k.text_subtle).shrink_by(0.0))
                        .child(say(name.clone(), weight(XS, 500.0), k.text_default).truncate().min_w(0.0)),
                    k.interact,
                );
                let acc = Rc::clone(&self.access);
                let path = path.clone();
                let title = path.clone();
                let target = Location::Repo(RepoLocation {
                    namespace: location.namespace.clone(),
                    repo: location.repo.clone(),
                    git_ref: location.git_ref.clone(),
                    tab: Tab::Files,
                    path: path.clone(),
                    ..RepoLocation::default()
                });
                let item = headless::Button::new(focus_ring(still(visual), k))
                    .label(name.clone())
                    .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                        let ring = tx.by_keys();
                        moved(s, tx, &acc, |state| {
                            state.parents_open = false;
                            state.open_folder(path.clone());
                            state.arrival = true;
                            state.arrival_ring = ring;
                        });
                    }))
                    .build();
                list = list.child(linked(item, self.options, Some(&target)).help(title));
            }
            pop =
                pop.content(col().w_full().max_h(352.0).shrink().radius(8.0).scroll(ScrollSpec::default()).child(list));
        }
        let trigger = pop.build(trigger, k, layer);
        Tooltip::new(self.ui, format!("{}-tip", self.key), self.labels.parent_folders.clone())
            .disabled(open)
            .build(trigger, k, layer)
    }
}

#[expect(clippy::too_many_arguments, reason = "a crumb carries its place and URL")]
fn crumb_link<S: 'static>(
    label: String,
    path: String,
    max_frac: f32,
    labels: &Labels,
    access: Access<S>,
    options: &ArtifactsOptions,
    location: &RepoLocation,
    k: &Theme,
) -> El {
    let visual = still(row())
        .min_w(0.0)
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .radius(2.0)
        .child(say(label.clone(), SM, k.text_subtle).truncate().min_w(0.0).group_color(k.text_default));
    let _ = labels;
    let title = if path.is_empty() { location.repo.clone() } else { path.clone() };
    let target = Location::Repo(RepoLocation {
        namespace: location.namespace.clone(),
        repo: location.repo.clone(),
        git_ref: location.git_ref.clone(),
        tab: Tab::Files,
        path: path.clone(),
        ..RepoLocation::default()
    });
    let button = press_ink_feel(
        headless::Button::new(focus_ring(visual, k))
            .label(label)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let path = path.clone();
                moved(s, tx, &access, |state| {
                    if path.is_empty() {
                        state.open_folder("");
                    } else {
                        state.open_folder(path);
                    }
                });
            }))
            .build(),
        k,
    );
    linked(button, options, Some(&target)).max_w_frac(max_frac).help(title)
}

// =============================================================================
// RefPicker: the branch and tag combobox
// =============================================================================

const SHEET_MONO: TextStyle = TextStyle::new(13.0, 400.0).lh(18.57).mono();

type PickHandler<S> = Rc<dyn Fn(&mut S, &str, &mut Tx)>;
type SheetKeyHandler<S> = Rc<dyn Fn(&mut S, &KeyEvent, &mut Tx) -> bool>;

/// Search branches and tags by name; an empty ref is the default branch.
pub(crate) struct ArtifactsRefPicker<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    compact: bool,
    label: Option<String>,
    value: Option<String>,
    on_value_change: Option<PickHandler<S>>,
    fit: bool,
    min_width: Option<f32>,
    max_width: Option<f32>,
}

impl<'a, S: 'static> ArtifactsRefPicker<'a, S> {
    pub(crate) fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        labels: &'a Labels,
        access: Access<S>,
    ) -> ArtifactsRefPicker<'a, S> {
        ArtifactsRefPicker {
            ui,
            state,
            data,
            labels,
            access,
            key: "artifacts-ref-picker".into(),
            compact: false,
            label: None,
            value: None,
            on_value_change: None,
            fit: false,
            min_width: None,
            max_width: None,
        }
    }

    pub(crate) fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Collapses to an icon button beside the file controls on narrow desktops.
    pub(crate) fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// The trigger's accessible name. Defaults to `labels.branch_or_tag`.
    pub(crate) fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The selected revision instead of the location's ref. `""` is the default branch.
    pub(crate) fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Called with the picked revision instead of opening it.
    pub(crate) fn on_value_change(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_value_change = Some(Rc::new(f));
        self
    }

    /// Fits the trigger to its content rather than the default 176 points.
    pub(crate) fn fit(mut self, fit: bool) -> Self {
        self.fit = fit;
        self
    }

    pub(crate) fn min_width(mut self, points: f32) -> Self {
        self.min_width = Some(points);
        self
    }

    pub(crate) fn max_width(mut self, points: f32) -> Self {
        self.max_width = Some(points);
        self
    }

    pub(crate) fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location().cloned() else {
            return el();
        };
        let labels = self.labels;
        let selected_ref = self.value.as_deref().unwrap_or(location.git_ref.as_str());
        let key = self.key.clone();
        let popup_key = format!("{key}-popup");
        let trigger_key = format!("{key}-trigger");
        let open = self.state.ref_picker_open.as_deref() == Some(key.as_str());
        let exit_at_once = !open && self.state.ref_closed_at_once;
        let model = open.then(|| {
            build_ref_choices(&RefChoicesInput {
                refs: self.data.refs.data.as_ref(),
                repo: self.data.repo.data.as_ref(),
                git_ref: selected_ref,
                query: self.state.ref_query.text.as_str(),
                labels: &RefChoiceLabels::from(labels),
            })
        });
        let current = match &model {
            Some(model) => model.current.clone(),
            None => resolve_current_ref(selected_ref, self.data.refs.data.as_ref(), self.data.repo.data.as_ref()),
        };
        let default_branch = match &model {
            Some(model) => model.default_branch.clone(),
            None => String::new(),
        };
        let pick = make_pick(&self.access, &key, default_branch, current.clone(), self.on_value_change.clone());
        let name = self.label.clone().unwrap_or_else(|| labels.branch_or_tag.clone());
        let shown_ref = ref_label(&current);
        let shown = if shown_ref.is_empty() { labels.branch_or_tag.clone() } else { shown_ref.clone() };
        let current_index = match &model {
            Some(model) => {
                model.groups.iter().flat_map(|group| group.items.iter()).position(|item| item.current).unwrap_or(0)
            }
            None => current_ref_index(self.data.refs.data.as_ref(), self.data.repo.data.as_ref(), &current),
        };
        let toggle = {
            let acc = Rc::clone(&self.access);
            let is_open = open;
            let key = key.clone();
            let input_key = format!("{key}-input");
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let state = acc(s);
                if is_open {
                    state.ref_picker_open = None;
                } else {
                    state.ref_picker_open = Some(key.clone());
                    state.ref_closed_at_once = false;
                    tx.focus(input_key.clone(), false);
                }
                state.ref_query = TextEdit::default();
                state.ref_highlight = if is_open { 0 } else { current_index };
            })
        };
        let close = {
            let acc = Rc::clone(&self.access);
            let key = key.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let state = acc(s);
                state.ref_closed_at_once = tx.by_keys();
                if state.ref_picker_open.as_deref() == Some(key.as_str()) {
                    state.ref_picker_open = None;
                }
                state.ref_query = TextEdit::default();
                state.ref_highlight = 0;
            })
        };

        let commits = location.tab == Tab::Commits;
        let trigger = if self.compact {
            let name = if shown_ref.is_empty() { labels.branch_or_tag.clone() } else { shown_ref.clone() };
            let mut face = row().h(26.0).w(if commits { 176.0 } else { 26.0 }).items_center().child(
                row().w(26.0).shrink_by(0.0).justify_center().child(glyph(&icons::GIT_BRANCH, 14.0, k.text_default)),
            );
            if commits {
                face = face.pr(8.0).gap(0.0).child(
                    row()
                        .min_w(0.0)
                        .grow(1.0)
                        .shrink()
                        .items_center()
                        .gap(8.0)
                        .child(
                            ArtifactsFileLabel::new(format!("{}-face-name", self.key), name.clone())
                                .style(weight(XS, 500.0).mono())
                                .build(k)
                                .grow(1.0)
                                .min_w(0.0),
                        )
                        .child(glyph(&icons::CARET_UP_DOWN, 14.0, k.text_subtle).shrink_by(0.0)),
                );
            }
            let face = ringed(
                press_fill_feel(face.radius(6.0).fill(k.base).hover_fill(k.tint), k.interact),
                1.0,
                k.line,
                &[crate::base::SHADOW_XS[0]],
            );
            let trigger = headless::Button::new(
                focus_ring(still(focus_line_ring(face, 6.0, k)), k).cursor(Cursor::Pointer).unselectable(),
            )
            .label(labels.ref_button(&name))
            .on_press(toggle)
            .build()
            .key(trigger_key.clone())
            .role("combobox")
            .press_on_return();
            tipped(self.ui, &format!("{key}-tip"), labels.ref_button(&name), trigger, k, layer)
        } else {
            let inner = ringed(
                press_fill_feel(
                    row()
                        .w_full()
                        .h(26.0)
                        .items_center()
                        .pl(8.0)
                        .pr(24.0)
                        .gap(6.0)
                        .radius(6.0)
                        .fill(k.control)
                        .hover_fill(k.tint),
                    k.interact,
                ),
                1.0,
                k.line,
                &[],
            )
            .child(
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .items_center()
                    .gap(6.0)
                    .child(glyph(&icons::GIT_BRANCH, 14.0, k.text_subtle).shrink_by(0.0))
                    .child(say(shown.clone(), XS_MONO, k.text_default).truncate().grow(1.0).shrink().min_w(0.0)),
            )
            .child(glyph(&icons::CARET_UP_DOWN, 14.0, k.text_subtle).pin(None, Some(6.0), Some(6.0), None));
            let mut visual = still(inner);
            visual = if self.fit {
                visual.min_w(self.min_width.unwrap_or(0.0)).max_w(self.max_width.unwrap_or(176.0))
            } else {
                visual.w_full()
            };
            let visual = visual
                .focus_within_flat()
                .focus_ring(1.5, 0.0, k.focus_soft())
                .focus_ring_always()
                .cursor(Cursor::Pointer);
            let title = if shown_ref.is_empty() { name.clone() } else { labels.ref_button(&shown_ref) };
            headless::Button::new(visual)
                .label(name.clone())
                .on_press(toggle)
                .build()
                .key(trigger_key.clone())
                .role("combobox")
                .press_on_return()
                .help(title)
        };
        let mut pop = headless::Popover::new(popup_key.clone())
            .open(open)
            .modal(false)
            .label(name)
            .trigger(trigger)
            .floating(FloatingPlacement::new(Placement::BottomStart).gap(4.0).fit(false))
            .dismiss(headless::Dismiss::escape_only_handler(close.clone()));
        if let Some(model) = model.as_ref() {
            let flat: Rc<Vec<(String, String, bool)>> = Rc::new(
                model
                    .groups
                    .iter()
                    .flat_map(|group| {
                        group
                            .items
                            .iter()
                            .map(|item| (item.key.clone(), item.git_ref.clone(), item.current))
                            .collect::<Vec<_>>()
                    })
                    .collect(),
            );
            let total = flat.len();
            let lens = lens_of(&self.access);
            let edit_lens = {
                let acc = Rc::clone(&self.access);
                EditLens::new(move |s: &mut S| &mut acc(s).ref_query)
            };
            let change_lens = lens.clone();
            let key_lens = lens.clone();
            let key_pick = Rc::clone(&pick);
            let key_refs = Rc::clone(&flat);
            let key_handler = KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx: &mut Tx| {
                let active = key_lens(s.reborrow()).ref_highlight;
                match ev.key {
                    Key::Down => {
                        let st = key_lens(s);
                        if total > 0 {
                            st.ref_highlight = (active + 1).min(total - 1);
                        }
                        true
                    }
                    Key::Up => {
                        let st = key_lens(s);
                        st.ref_highlight = active.saturating_sub(1);
                        true
                    }
                    Key::Home => {
                        key_lens(s).ref_highlight = 0;
                        true
                    }
                    Key::End => {
                        if total > 0 {
                            key_lens(s).ref_highlight = total - 1;
                        }
                        true
                    }
                    Key::Enter => {
                        if let Some((_, git_ref, _)) = key_refs.get(active.min(total.saturating_sub(1)))
                            && total > 0
                        {
                            let next = git_ref.clone();
                            key_pick(s.reborrow().downcast::<S>(), &next, tx);
                        }
                        true
                    }
                    Key::Escape => {
                        let ring = tx.by_keys();
                        {
                            let st = key_lens(s.reborrow());
                            st.ref_picker_open = None;
                            st.ref_query = TextEdit::default();
                            st.ref_highlight = 0;
                        }
                        tx.focus(trigger_key.clone(), ring);
                        true
                    }
                    Key::Tab => {
                        if ev.mods.shift {
                            tx.focus(trigger_key.clone(), true);
                            return true;
                        }
                        {
                            let st = key_lens(s.reborrow());
                            st.ref_picker_open = None;
                            st.ref_query = TextEdit::default();
                            st.ref_highlight = 0;
                            st.ref_closed_at_once = true;
                        }
                        tx.focus_next_in("kit-root", true);
                        true
                    }
                    _ => false,
                }
            });
            let field = bare(&self.state.ref_query, BASE, k, &labels.find_ref)
                .key(format!("{key}-input"))
                .label(labels.find_ref.clone())
                .placeholder(labels.find_ref.clone(), k.text_placeholder)
                .role("combobox")
                .spellcheck(false)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .autofocus()
                .on_edit_handler(edit_lens)
                .on_input_change_handler(TxHandler::from_erased(move |mut s, _| {
                    change_lens(s.reborrow()).ref_highlight = 0;
                }))
                .on_input_key_handler(key_handler);
            let search_shell = row()
                .w_full()
                .shrink()
                .h(36.0)
                .items_center()
                .px(12.0)
                .fill(k.control)
                .corners([8.0, 8.0, 0.0, 0.0])
                .focus_within_flat()
                .focus_within_ring(1.5, 0.0, k.focus_soft());
            let search = ringed(search_shell, 1.0, k.line, &[]).w_full().shrink_by(0.0).mt(-6.0).mb(8.0).child(field);
            let mut popup = col().w(288.0).max_h(384.0).shrink().py(6.0).radius(8.0).fill(k.base).child(search);
            let error = self.data.refs.error.as_ref();
            if let Some(error) = error {
                let refresh = Rc::clone(&self.access);
                let retry = TxHandler::new(move |s: &mut S, _: &mut Tx| refresh(s).refresh());
                if total == 0 {
                    popup = popup.child(
                        ArtifactsErrorState::new()
                            .title(labels.refs_failed.clone())
                            .error(error)
                            .labels(labels)
                            .retrying(self.data.refs.fetching)
                            .on_retry(retry)
                            .build(k),
                    );
                } else {
                    let text = error.quota_message().unwrap_or_else(|| labels.refs_failed.clone());
                    let action = Button::new(labels.try_again.clone())
                        .variant(ButtonVariant::Secondary)
                        .size(Size::Sm)
                        .on_press(retry)
                        .build(k);
                    let banner = Banner::text(text).variant(BannerVariant::Error).action(action).build(k);
                    popup = popup.child(el().px(6.0).pb(4.0).child(banner));
                }
            } else if total == 0 {
                popup = popup.child(row().mx(6.0).shrink_by(0.0).px(16.0).py(8.0).child(say(
                    labels.no_ref_matches.clone(),
                    TextStyle::new(14.8, 400.0).lh(16.0),
                    k.text_subtle,
                )));
            }
            let mut list =
                col().w_full().role("listbox").shrink().min_h(0.0).max_h(334.0).scroll(ScrollSpec::default());
            let highlight = self.state.ref_highlight;
            let mut flat_index = 0;
            for (group_index, group) in model.groups.iter().enumerate() {
                let mut section = col().w_full().role("group").label(group.value.clone());
                if group_index > 0 {
                    section = section.mt(8.0).pt(8.0).border_sides([1.0, 0.0, 0.0, 0.0], k.hairline).border_layout();
                }
                section = section.child(
                    row().mx(6.0).px(8.0).py(6.0).child(say(group.value.clone(), SM, k.text_subtle).a11y_hidden()),
                );
                for item in &group.items {
                    let selected = flat_index == highlight;
                    let mut visual = press_fill_feel(
                        still(row())
                            .mx(6.0)
                            .min_h(28.0)
                            .items_center()
                            .gap(8.0)
                            .px(8.0)
                            .py(6.0)
                            .radius(4.0)
                            .cursor(Cursor::Pointer)
                            .unselectable(),
                        k.interact,
                    );
                    if selected {
                        visual = visual.fill(k.tint);
                    }
                    let mut words = row().min_w(0.0).grow(1.0).items_baseline().gap(8.0).child(
                        row().min_w(0.0).grow(1.0).items_baseline().child(
                            ArtifactsFileLabel::new(format!("{}-item-{}", self.key, item.label), item.label.clone())
                                .style(XS_MONO)
                                .build(k),
                        ),
                    );
                    if let Some(hint) = &item.hint {
                        words = words.child(say(hint.clone(), XS, k.text_subtle).shrink_by(0.0));
                    }
                    visual = visual.child(words).child(
                        el().w(16.0)
                            .shrink_by(0.0)
                            .items_center()
                            .justify_center()
                            .children(item.current.then(|| glyph(&icons::CHECK, 14.0, k.text_default))),
                    );
                    let press = Rc::clone(&pick);
                    let next = item.git_ref.clone();
                    let option = headless::Button::new(visual)
                        .label(item.label.clone())
                        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| press(s, &next, tx)))
                        .build()
                        .role("option");
                    section = section.child(option);
                    flat_index += 1;
                }
                list = list.child(section);
            }
            popup = popup.child(list);
            let surface = ringed(popup, 1.0, k.line, SHADOW_LG).focus_group();
            let surface = closes_on_outside_press(
                surface.transition(Transition::none()),
                popup_key.clone(),
                format!("{key}-trigger"),
                close.clone(),
            );
            let owner = headless::trigger_key(&popup_key);
            let surface = surface.chain_on_escape_handler(TxHandler::from_erased(move |s, tx: &mut Tx| {
                tx.return_focus(owner.clone(), true);
                close.call(s, tx);
            }));
            pop = pop.content(surface);
        }
        let mut own = Vec::new();
        let popup_el = pop.build(&mut own);
        // Kumo gives this popup no exit, so a tab change that removes the open picker takes it away at once.
        layer.push(popup_holder(&popup_key, exit_at_once, None, own).transition(Transition::none()));
        if self.compact {
            el().w_fit().min_w(0.0).child(popup_el)
        } else if self.fit {
            let mut wrap = el().w_fit().min_w(0.0);
            if let Some(min) = self.min_width {
                wrap = wrap.min_w(min);
            }
            if let Some(max) = self.max_width {
                wrap = wrap.max_w(max);
            } else {
                wrap = wrap.max_w(176.0);
            }
            wrap.child(popup_el)
        } else {
            el().w(176.0).min_w(0.0).child(popup_el)
        }
    }
}

fn current_ref_index(refs: Option<&Refs>, repo: Option<&Repo>, current: &str) -> usize {
    let branches = refs.map_or(&[][..], |r| r.branches.as_slice());
    let tags = refs.map_or(&[][..], |r| r.tags.as_slice());
    let mut index = 0usize;
    if !branches.is_empty() {
        for item in branches {
            if item.name == current || current.strip_prefix("refs/heads/") == Some(item.name.as_str()) {
                return index;
            }
            index += 1;
        }
    } else if !resolve_default_branch(refs, repo).is_empty() {
        return 0;
    }
    for item in tags {
        if item.name == current || current.strip_prefix("refs/tags/") == Some(item.name.as_str()) {
            return index;
        }
        index += 1;
    }
    0
}

fn make_pick<S: 'static>(
    access: &Access<S>,
    key: &str,
    default_branch: String,
    current: String,
    on_value_change: Option<PickHandler<S>>,
) -> PickHandler<S> {
    let acc = Rc::clone(access);
    let key = key.to_owned();
    Rc::new(move |s: &mut S, next: &str, tx: &mut Tx| {
        let ring = tx.by_keys();
        {
            let state = acc(s);
            if state.ref_picker_open.as_deref() == Some(key.as_str()) {
                state.ref_picker_open = None;
                state.ref_closed_at_once = ring;
            }
            state.ref_query = TextEdit::default();
            state.ref_highlight = 0;
        }
        tx.focus(format!("{key}-trigger"), ring);
        if next.is_empty() || next == current {
            return;
        }
        let mapped = ref_for_location(next, &default_branch);
        if let Some(handler) = &on_value_change {
            handler(s, &mapped, tx);
        } else {
            moved(s, tx, &acc, |state| {
                state.set_ref(mapped);
                state.arrival = false;
            });
        }
    })
}

// =============================================================================
// BranchSheet: the phone branch picker
// =============================================================================

/// Below 640 points, a branch button that opens a sheet of branches and tags.
pub(crate) struct ArtifactsBranchSheet<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    width: f32,
    viewport_width: f32,
    viewport_height: f32,
}

impl<'a, S: 'static> ArtifactsBranchSheet<'a, S> {
    pub(crate) fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        labels: &'a Labels,
        access: Access<S>,
    ) -> ArtifactsBranchSheet<'a, S> {
        ArtifactsBranchSheet {
            ui,
            state,
            data,
            labels,
            access,
            key: "artifacts-branch-sheet".into(),
            width: 400.0,
            viewport_width: 400.0,
            viewport_height: DEFAULT_VIEWPORT_HEIGHT,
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

    pub(crate) fn viewport_width(mut self, points: f32) -> Self {
        self.viewport_width = points;
        self
    }

    pub(crate) fn viewport_height(mut self, points: f32) -> Self {
        self.viewport_height = points;
        self
    }

    pub(crate) fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location().cloned() else {
            return el();
        };
        let labels = self.labels;
        let viewport_width = self.viewport_width;
        let viewport_height = self.viewport_height;
        let model = build_ref_choices(&RefChoicesInput {
            refs: self.data.refs.data.as_ref(),
            repo: self.data.repo.data.as_ref(),
            git_ref: location.git_ref.as_str(),
            query: self.state.ref_query.text.as_str(),
            labels: &RefChoiceLabels::from(labels),
        });
        let current_ref = ref_label(&model.current);
        let name = if current_ref.is_empty() { labels.branch_or_tag.clone() } else { current_ref };
        let expanded = location.tab == Tab::Commits;
        let trigger_key = format!("{}-trigger", self.key);
        let full_width = self.width.max(40.0);
        let target_width = if expanded { full_width } else { 40.0 };

        let acc = Rc::clone(&self.access);
        let trigger_open = TxHandler::new(move |s: &mut S, _: &mut Tx| {
            let state = acc(s);
            state.branch_sheet_open = true;
            state.ref_query = TextEdit::default();
            state.ref_highlight = 0;
        });

        let icon_box =
            row().w(40.0).shrink_by(0.0).justify_center().child(glyph(&icons::GIT_BRANCH, 14.0, k.text_default));
        let stored = self.state.branch_label_open == Some(expanded);
        let factor = if stored { self.state.branch_label_factor.clamp(0.0, 1.0) } else { 1.0 };
        // A turn back to open keeps the opacity for one frame, which ends the old fade, and then waits and fades in.
        let held = expanded && stored && self.state.branch_label_held;
        let wait = if expanded && stored { self.state.branch_label_wait } else { 0.0 };
        let fade =
            Curve::tween(0.075 * factor, BRANCH_LABEL_EASE).delay(wait).blend(Blend::Merge).velocity(Velocity::Zero);
        let label_row = row()
            .min_w(0.0)
            .grow(1.0)
            .shrink()
            .items_center()
            .gap(8.0)
            .key(format!("{}-label", self.key))
            .animated_changes()
            .transition(Transition::none())
            .frame_motion(Anim::INSTANT)
            .opacity(if held {
                1.0 - factor
            } else if expanded {
                1.0
            } else {
                0.0
            })
            .opacity_motion(if held { Anim::INSTANT } else { fade });
        let label_row = label_row
            .child(
                ArtifactsFileLabel::new(format!("{}-title", self.key), name.clone())
                    .style(weight(BASE.lh(20.0), 500.0))
                    .build(k)
                    .grow(1.0)
                    .min_w(0.0),
            )
            .child(glyph(&icons::CARET_DOWN, 16.0, k.text_subtle).shrink_by(0.0));
        let face =
            el().w_full().h(40.0).clip_rounded(8.0).child(
                row().h(40.0).w(full_width).shrink_by(0.0).items_center().pr(12.0).child(icon_box).child(label_row),
            );
        let visual = ringed(
            press_fill_feel(
                el().h(40.0)
                    .w(target_width)
                    .shrink_by(0.0)
                    .radius(8.0)
                    .fill(k.base)
                    .hover_fill(k.tint)
                    .animated_changes()
                    .animated_width(target_width, Curve::tween_proportional(0.2, DRAWER_EASE)),
                k.interact,
            ),
            1.0,
            k.line,
            &[crate::base::SHADOW_XS[0]],
        );
        let visual = focus_ring(still(focus_line_ring(visual, 8.0, k)), k)
            .cursor(Cursor::Pointer)
            .unselectable()
            .child(face.instant_changes());
        let trigger = headless::Button::new(visual)
            .label(labels.ref_button(&name))
            .on_press(trigger_open)
            .build()
            .key(trigger_key.clone());
        let trigger = tipped(self.ui, &self.key, labels.ref_button(&name), trigger, k, layer);

        if self.state.branch_sheet_open {
            let close_acc = Rc::clone(&self.access);
            let close = TxHandler::new(move |s: &mut S, _: &mut Tx| {
                let state = close_acc(s);
                state.branch_sheet_open = false;
                state.ref_query = TextEdit::default();
                state.ref_highlight = 0;
            });
            let flat: Rc<Vec<(String, String, bool)>> = Rc::new(
                model
                    .groups
                    .iter()
                    .flat_map(|group| {
                        group
                            .items
                            .iter()
                            .map(|item| (item.key.clone(), item.git_ref.clone(), item.current))
                            .collect::<Vec<_>>()
                    })
                    .collect(),
            );
            let default_branch = model.default_branch.clone();
            let current = model.current.clone();
            let make_row_pick = |next: String| {
                let acc = Rc::clone(&self.access);
                let default_branch = default_branch.clone();
                let current = current.clone();
                TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    {
                        let state = acc(s);
                        state.branch_sheet_open = false;
                        state.ref_query = TextEdit::default();
                        state.ref_highlight = 0;
                    }
                    if next.is_empty() || next == current {
                        return;
                    }
                    let mapped = ref_for_location(&next, &default_branch);
                    moved(s, tx, &acc, |state| {
                        state.set_ref(mapped);
                        state.arrival = false;
                    });
                })
            };
            let enter_acc = Rc::clone(&self.access);
            let enter_refs = Rc::clone(&flat);
            let enter_default = default_branch.clone();
            let enter_current = current.clone();
            let on_key: SheetKeyHandler<S> = Rc::new(move |s, event, tx| {
                if event.key != Key::Enter {
                    return false;
                }
                let Some((_, next, _)) = enter_refs.first() else {
                    return true;
                };
                let next = next.clone();
                {
                    let state = enter_acc(s);
                    state.branch_sheet_open = false;
                    state.ref_query = TextEdit::default();
                    state.ref_highlight = 0;
                }
                if !next.is_empty() && next != enter_current {
                    let mapped = ref_for_location(&next, &enter_default);
                    moved(s, tx, &enter_acc, |state| {
                        state.set_ref(mapped);
                        state.arrival = false;
                    });
                }
                true
            });
            let content_width = (viewport_width - 44.0).max(0.0);
            let search = {
                let edit_acc = Rc::clone(&self.access);
                let edit_lens = EditLens::new(move |s: &mut S| &mut edit_acc(s).ref_query);
                let key_handler = KeyHandler::new(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| on_key(s, event, tx));
                let group = InputGroup::new(&self.state.ref_query)
                    .size(Size::Lg)
                    .start_icon(&icons::MAGNIFYING_GLASS, k)
                    .label(labels.find_ref.clone())
                    .placeholder(labels.find_ref.clone())
                    .edit_lens(edit_lens)
                    .with(move |mut e| {
                        e = e
                            .role("searchbox")
                            .spellcheck(false)
                            .autocapitalize(Autocapitalize::None)
                            .autocorrect(false)
                            .enter_key_hint(EnterKeyHint::Go);
                        e.on_input_key_handler(key_handler)
                    })
                    .build(k);
                col().w(content_width).shrink_by(0.0).sticky_top(0.0).paint_order(10).pb(8.0).fill(k.base).child(group)
            };
            let mut content = col().w(content_width).shrink_by(0.0).child(search);
            let error = self.data.refs.error.as_ref();
            if let Some(error) = error {
                let refresh = Rc::clone(&self.access);
                let retry = TxHandler::new(move |s: &mut S, _: &mut Tx| refresh(s).refresh());
                if flat.is_empty() {
                    content = content.child(
                        el().w(content_width).child(
                            ArtifactsErrorState::new()
                                .title(labels.refs_failed.clone())
                                .error(error)
                                .labels(labels)
                                .retrying(self.data.refs.fetching)
                                .on_retry(retry)
                                .build(k),
                        ),
                    );
                } else {
                    let text = error.quota_message().unwrap_or_else(|| labels.refs_failed.clone());
                    let action = Button::new(labels.try_again.clone())
                        .variant(ButtonVariant::Secondary)
                        .size(Size::Sm)
                        .on_press(retry)
                        .build(k);
                    let banner = Banner::text(text).variant(BannerVariant::Error).action(action).build(k);
                    content = content.child(el().w(content_width).pb(8.0).child(banner));
                }
            }
            let row_keys: Rc<Vec<String>> =
                Rc::new((0..flat.len()).map(|index| format!("{}-row-{index}", self.key)).collect());
            let mut rows = col().w(viewport_width - 12.0).shrink_by(0.0);
            let mut flat_index = 0;
            for group in &model.groups {
                let mut sheet_rows: Vec<El> = Vec::new();
                for item in &group.items {
                    let mut visual = press_fill_feel(sheet_row_classes(row(), k).w_full(), k.interact);
                    if item.current {
                        visual = visual.fill(k.tint);
                    }
                    let label_style = if item.current { weight(SHEET_MONO, 500.0) } else { SHEET_MONO };
                    let mut words = col().min_w(0.0).grow(1.0).shrink().child(
                        ArtifactsFileLabel::new(format!("{}-sheet-{}", self.key, item.label), item.label.clone())
                            .style(label_style)
                            .build(k),
                    );
                    if let Some(hint) = &item.hint {
                        words = words.child(say(hint.clone(), SM, k.text_subtle).truncate());
                    }
                    visual = visual.child(words);
                    if item.current {
                        visual = visual.child(glyph(&icons::CHECK, 20.0, k.text_default).shrink_by(0.0));
                    }
                    let nav_keys = Rc::clone(&row_keys);
                    let row_index = flat_index;
                    // A sideways touch on a row is a drag, not a choice. Rune fires a press on release even after the
                    // finger moved, unless the element has a drag handler (rune-runtime press.rs). This handler takes
                    // only the sideways drags, so a vertical drag still pans the list.
                    let row_el = headless::Button::new(visual)
                        .label(item.label.clone())
                        .on_press(make_row_pick(item.git_ref.clone()))
                        .build()
                        .key(format!("{}-row-{flat_index}", self.key))
                        .touch_drag_axis(true)
                        .on_drag_handler(rune::DragHandler::from_erased(|_, _: &mut rune::Drag, tx: &mut Tx| {
                            tx.live_only();
                        }))
                        .on_key_any(move |event, tx| on_row_key(event, nav_keys.as_slice(), row_index, tx));
                    sheet_rows.push(el().role("listitem").child(row_el));
                    flat_index += 1;
                }
                if let Some(group_el) = ArtifactsSheetGroup::new(group.value.clone()).children(sheet_rows).build(k) {
                    rows = rows.child(group_el);
                }
            }
            if error.is_none() && model.groups.is_empty() {
                rows = rows.child(
                    el().py(24.0)
                        .items_center()
                        .child(say(labels.no_ref_matches.clone(), SM, k.text_subtle).align(rune::Align::Center)),
                );
            }
            content = content.child(rows);
            let body = sheet_body_classes(col().w_full(), viewport_height).child(content);
            let dialog_key = format!("{}-dialog", self.key);
            LayerDialog::new(self.ui, dialog_key, labels.switch_branch.clone(), body, true)
                .close_label(labels.close.clone())
                .viewport(viewport_width, viewport_height)
                .trigger_key(trigger_key)
                .on_close(close)
                .build(k, layer);
        } else {
            let window = (self.viewport_width, self.viewport_height);
            closed_dialog(self.ui, format!("{}-dialog", self.key), window, k, layer);
        }
        trigger
    }
}

/// The branch picker, breadcrumbs and file finder under the tabs.
pub(crate) struct ArtifactsPathBar<'a, S: 'static> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    width: f32,
    viewport_width: f32,
    viewport_height: f32,
    download: Option<FileActionFn<S>>,
    keep_searching: Option<TxHandler>,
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
            ui,
            state,
            data,
            options,
            labels,
            access,
            key: "artifacts-path-bar".into(),
            width: 1024.0,
            viewport_width: 1024.0,
            viewport_height: DEFAULT_VIEWPORT_HEIGHT,
            download: None,
            keep_searching: None,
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

    pub(crate) fn viewport_width(mut self, points: f32) -> Self {
        self.viewport_width = points;
        self
    }

    pub(crate) fn viewport_height(mut self, points: f32) -> Self {
        self.viewport_height = points;
        self
    }

    pub(crate) fn on_download(mut self, download: Option<FileActionFn<S>>) -> Self {
        self.download = download;
        self
    }

    pub(crate) fn on_keep_searching(mut self, handler: Option<TxHandler>) -> Self {
        self.keep_searching = handler;
        self
    }

    pub(crate) fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location().cloned() else {
            return el();
        };
        let labels = self.labels;
        let width = self.width;
        let compact = is_compact(width);
        let mode = toolbar_mode(width);
        let files = location.tab == Tab::Files;
        let resolved = resolve_location(&location);
        let readme = self.data.tree.data.as_deref().and_then(find_readme);
        let repo_state = derive_repo_state(
            Some(&resolved),
            self.data.refs.data.as_ref(),
            self.data.repo.data.as_ref(),
            readme,
            self.data.file.data.as_ref(),
        );
        let has_bar = location.tab == Tab::Commits || (files && !repo_state.is_empty_repo);
        if !has_bar {
            return el();
        }
        let has_sidebar = has_file_sidebar(self.state, self.data);
        let sidebar_open = sidebar_open(self.state, mode);

        let mut bar = row()
            .w_full()
            .min_w(0.0)
            .shrink_by(0.0)
            .h(if compact { 56.0 } else { 44.0 })
            .items_center()
            .gap(8.0)
            .px(16.0)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
            .border_layout();

        let inner_width = self.ui.artifacts.measured_width(&self.key).unwrap_or(width) - 32.0;
        if compact {
            let lens = Rc::clone(&self.ui.lens);
            let key = self.key.clone();
            bar = bar.on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
                let ui = lens(s);
                if ui.artifacts.measured_width(&key).is_some_and(|known| (known - rect[2]).abs() < 0.01) {
                    tx.live_only();
                } else {
                    ui.artifacts.set_measured_width(&key, rect[2]);
                }
            }));
        }
        if !compact {
            let mut left = row().shrink_by(0.0).h(26.0).items_center();
            let mut toggle_slot =
                el().key(format!("{}-sidebar", self.key)).absolute(0.0, 0.0).size(26.0, 26.0).instant_entrances();
            if mode != ToolbarMode::Narrow {
                toggle_slot = returning(toggle_slot, files);
            }
            if has_sidebar {
                let acc = Rc::clone(&self.access);
                let hover_acc = Rc::clone(&self.access);
                let toggle_open = sidebar_open;
                let narrow = mode == ToolbarMode::Narrow;
                let label = if sidebar_open {
                    labels.collapse_file_sidebar.clone()
                } else {
                    labels.expand_file_sidebar.clone()
                };
                let icon =
                    sidebar_icon(format!("{}-sidebar-divider", self.key), sidebar_open, self.state.sidebar_hover, k);
                let visual = ringed(
                    press_surface(
                        row()
                            .size(26.0, 26.0)
                            .items_center()
                            .justify_center()
                            .radius(6.0)
                            .fill(k.base)
                            .hover_fill(k.tint)
                            .hover_group_pointer()
                            .cursor(Cursor::Pointer),
                        k.interact,
                        false,
                    ),
                    1.0,
                    k.line,
                    &[crate::base::SHADOW_XS[0]],
                )
                .child(icon);
                let visual = focus_line_ring(visual, 6.0, k);
                let toggle = headless::Button::new(focus_ring(still(visual), k))
                    .label(label.clone())
                    .expanded(sidebar_open)
                    .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                        let state = acc(s);
                        if narrow {
                            state.narrow_sidebar_open = !toggle_open;
                        } else {
                            state.sidebar_open = !toggle_open;
                        }
                    }))
                    .build()
                    .on_hover_change(move |s: &mut S, on: bool, tx| {
                        let state = hover_acc(s);
                        if state.sidebar_hover != on {
                            state.sidebar_hover = on;
                        } else {
                            tx.live_only();
                        }
                    });
                let toggle = toggle.instant_changes();
                toggle_slot =
                    toggle_slot.child(tipped(self.ui, &format!("{}-sidebar", self.key), label, toggle, k, layer));
            }
            left = left.child(toggle_slot);
            let picker = ArtifactsRefPicker::new(self.ui, self.state, self.data, labels, Rc::clone(&self.access))
                .key(format!("{}-ref", self.key))
                .compact(mode == ToolbarMode::Narrow)
                .fit(true)
                .max_width(176.0)
                .build(k, layer);
            let inset = if has_sidebar { 34.0 } else { 0.0 };
            let slide =
                if mode == ToolbarMode::Narrow { Anim::INSTANT } else { Curve::tween_proportional(0.2, DRAWER_EASE) };
            left = left
                .child(
                    el().key(format!("{}-ref-inset", self.key))
                        .w(inset)
                        .animated_width(inset, slide)
                        .animated_changes(),
                )
                .child(el().key(format!("{}-ref-slot", self.key)).frame_motion(Anim::INSTANT).child(picker));
            bar = bar.child(left);
        }

        if files && !compact {
            let control_access = Rc::clone(&self.access);
            let controls_key = format!("{}-controls", self.key);
            let mut controls =
                ArtifactsFileControls::new(self.ui, self.state, self.data, self.options, labels, move |s: &mut S| {
                    control_access(s)
                })
                .key(controls_key.clone())
                .on_download(self.download.clone())
                .width(width);
            if has_sidebar {
                let edit_acc = Rc::clone(&self.access);
                let open_acc = Rc::clone(&self.access);
                let key_acc = Rc::clone(&self.access);
                let paths = FileSearch::of(self.data).paths;
                let recent = self.state.recent_files.clone();
                let key_handler =
                    finder_input_key_handler(self.key.clone(), move |s: &mut S| key_acc(s), paths, recent);
                let finder_key = format!("{}-finder", self.key);
                let cell = finder_cell_key(&controls_key);
                let morph = ArtifactsSearchMorph::new(finder_key, self.state.finder_open, &self.state.finder_query)
                    .label(labels.find_file_by_name.clone())
                    .placeholder(labels.find_file_by_name.clone())
                    .cancel_label(labels.cancel_search.clone())
                    .open_width(self.ui.artifacts.measured_width(&cell).unwrap_or(256.0))
                    .follows_cell(self.ui.artifacts.finder_follows(&cell))
                    .on_edit(move |s: &mut S| &mut edit_acc(s).finder_query)
                    .on_open_change(move |s: &mut S, open| {
                        let state = open_acc(s);
                        state.finder_open = open;
                        if !open {
                            state.finder_query = TextEdit::default();
                        }
                    })
                    .on_key(key_handler)
                    .build(k);
                controls = controls.finder(morph);
            }
            let file = location.file.clone().filter(|file| !file.is_empty());
            let deep = file.is_some() || !location.path.is_empty();
            if deep {
                controls = controls.child(
                    ArtifactsBreadcrumbs::new(self.ui, self.state, self.options, labels, Rc::clone(&self.access))
                        .key(format!("{}-crumbs", self.key))
                        .build(k, layer),
                );
            } else if let Some(path) = displayed_file_path(self.state, self.data) {
                controls = controls.child(
                    row()
                        .min_w(0.0)
                        .grow(1.0)
                        .shrink()
                        .items_center()
                        .gap(6.0)
                        .child(options_file_icon(&path, self.options, 14.0, k))
                        .child(
                            ArtifactsFileLabel::new(format!("{}-crumb-{}", self.key, path), base_name(&path))
                                .style(weight(SM, 500.0))
                                .build(k),
                        ),
                );
            }
            bar = bar.child(controls.build(k, layer));
        }

        if compact {
            let mut group = row().min_w(0.0).grow(1.0).shrink().items_center();
            group = group.child(
                ArtifactsBranchSheet::new(self.ui, self.state, self.data, labels, Rc::clone(&self.access))
                    .key(format!("{}-branch-sheet", self.key))
                    .width(inner_width)
                    .viewport_width(self.viewport_width)
                    .viewport_height(self.viewport_height)
                    .build(k, layer),
            );
            let mut sheet_slot = returning(
                el().key(format!("{}-sheet-slot", self.key))
                    .absolute(48.0, 0.0)
                    .w((inner_width - 48.0).max(0.0))
                    .instant_entrances(),
                files,
            );
            if has_sidebar {
                let sheet_access = Rc::clone(&self.access);
                let tree_access = Rc::clone(&self.access);
                let sheet = ArtifactsFileSheet::new(
                    self.ui,
                    self.state,
                    &self.state.tree,
                    self.data,
                    self.options,
                    labels,
                    move |s: &mut S| sheet_access(s),
                    move |s: &mut S| &mut tree_access(s).tree,
                )
                .viewport(self.viewport_width, self.viewport_height)
                .key(self.key.clone())
                .on_retry(refresh_handler(&self.access))
                .on_keep_searching(self.keep_searching.clone())
                .build(k, layer)
                .w_full();
                sheet_slot = sheet_slot.child(sheet.instant_changes());
            }
            group = group.child(sheet_slot);
            bar = bar.child(group);
        }

        if compact && self.state.finder_open && files && has_sidebar {
            let acc = Rc::clone(&self.access);
            bar = bar.child(
                el().key(format!("{}-close-finder", self.key))
                    .absolute(0.0, 0.0)
                    .size(1.0, 1.0)
                    .inert()
                    .a11y_hidden()
                    .on_layout_tx(move |s: &mut S, _, _| {
                        let state = acc(s);
                        state.finder_open = false;
                        state.finder_query = TextEdit::default();
                    }),
            );
        }
        bar
    }
}

/// Lets a branch label that turned open fade in from the next frame on.
pub(super) fn release_branch_label(tx: &mut Tx, lens: &StateLens) {
    let lens = Rc::clone(lens);
    tx.after_presented_erased(move |mut s, _, tx| {
        tx.animated();
        lens(s.reborrow()).release_branch_label(tx.clock());
    });
}

/// The split-panel icon: the divider slides one point toward where a press takes it.
fn sidebar_icon(key: String, open: bool, hovered: bool, k: &Theme) -> El {
    let ink = k.text_default;
    let lean = match (hovered, open) {
        (false, _) => 0.0,
        (true, true) => -1.0,
        (true, false) => 1.0,
    };
    el().size(12.0, 12.0).child(glyph(&SIDEBAR_FRAME, 12.0, ink).absolute(0.0, 0.0)).child(
        el().key(key)
            .absolute(0.0, 0.0)
            .size(12.0, 12.0)
            .offset(lean, 0.0)
            .offset_motion(Curve::tween_proportional(0.2, EASE))
            .transition(Transition::none())
            .animated_changes()
            .child(glyph(&SIDEBAR_DIVIDER, 12.0, ink).transition(Transition::none())),
    )
}

/// Controls the Commits tab hides at once, and the Files tab brings back after the branch picker has moved.
///
/// Kumo gives these slots `transition-[opacity,visibility] delay-150 duration-75` while Files is
/// active and `invisible opacity-0` with no transition on Commits. The first mount shows whole.
fn returning(e: El, files: bool) -> El {
    let back = Curve::tween_proportional(0.075, EASE).delay(0.15);
    e.mount_whole()
        .animated_changes()
        .frame_motion(Anim::INSTANT)
        .opacity(if files { 1.0 } else { 0.0 })
        .opacity_motion(if files { back } else { Anim::INSTANT })
}

struct ArtifactsRepoContent<'v, 'a, S: 'static> {
    view: &'v ArtifactsRepoParts<'a, S>,
}

impl<S: 'static> ArtifactsRepoContent<'_, '_, S> {
    fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let view = self.view;
        let Some(location) = view.state.repo_location().cloned() else {
            return el();
        };
        let labels = view.labels;
        let width = view.width;
        let prefix = &view.key;
        let access = Rc::clone(&view.access);
        let lens = lens_of(&access);

        match location.tab {
            Tab::Tokens => {
                let mut tokens = ArtifactsTokens::new(view.ui, view.state, view.data, view.options, labels)
                    .key(view.key.clone())
                    .width(width)
                    .viewport(view.viewport_width, view.viewport_height)
                    .state_lens(lens);
                if let Some(revoke) = view.revoke_token.clone() {
                    tokens = tokens.on_revoke(move |s, id, target| revoke(s, id, target));
                }
                tokens.build(k, layer)
            }
            Tab::Compare => {
                let base_location = location.clone();
                let acc_base = Rc::clone(&access);
                let base_picker = ArtifactsRefPicker::new(view.ui, view.state, view.data, labels, Rc::clone(&access))
                    .key(format!("{prefix}-compare-base"))
                    .label(labels.compare_base.clone())
                    .value(location.base.clone())
                    .fit(true)
                    .min_width(128.0)
                    .max_width(256.0)
                    .on_value_change(move |s: &mut S, next: &str, tx: &mut Tx| {
                        let mut next_location = base_location.clone();
                        next_location.base = next.to_owned();
                        moved(s, tx, &acc_base, |state| {
                            state.navigate(Some(Location::Repo(next_location)));
                            state.arrival = false;
                        });
                    })
                    .build(k, layer);
                let head_location = location.clone();
                let acc_head = Rc::clone(&access);
                let head_picker = ArtifactsRefPicker::new(view.ui, view.state, view.data, labels, Rc::clone(&access))
                    .key(format!("{prefix}-compare-head"))
                    .label(labels.compare_head.clone())
                    .value(location.head.clone())
                    .fit(true)
                    .min_width(128.0)
                    .max_width(256.0)
                    .on_value_change(move |s: &mut S, next: &str, tx: &mut Tx| {
                        let mut next_location = head_location.clone();
                        next_location.head = next.to_owned();
                        moved(s, tx, &acc_head, |state| {
                            state.navigate(Some(Location::Repo(next_location)));
                            state.arrival = false;
                        });
                    })
                    .build(k, layer);
                let view_access = Rc::clone(&access);
                let diff_access = Rc::clone(&access);
                ArtifactsCompare::new(
                    view.ui,
                    view.state,
                    view.data,
                    view.options,
                    labels,
                    &view.state.diff,
                    move |s: &mut S| view_access(s),
                    move |s: &mut S| &mut diff_access(s).diff,
                )
                .key(format!("{prefix}-compare"))
                .width(width)
                .arrived(view.arrived)
                .base_picker(base_picker)
                .head_picker(head_picker)
                .build(k, layer)
            }
            Tab::Commits => {
                let commit = location.commit.clone().filter(|hash| !hash.is_empty());
                if let Some(_hash) = commit {
                    let view_access = Rc::clone(&access);
                    let diff_access = Rc::clone(&access);
                    ArtifactsCommitView::new(
                        view.ui,
                        view.state,
                        view.data,
                        view.options,
                        labels,
                        &view.state.diff,
                        move |s: &mut S| view_access(s),
                        move |s: &mut S| &mut diff_access(s).diff,
                    )
                    .key(format!("{prefix}-commit"))
                    .width(width)
                    .arrived(view.arrived)
                    .build(k, layer)
                } else {
                    let view_access = Rc::clone(&access);
                    let mut commits =
                        ArtifactsCommits::new(view.state, view.data, view.options, labels, move |s: &mut S| {
                            view_access(s)
                        })
                        .key(format!("{prefix}-commits"))
                        .width(width)
                        .photos(view.options.photos.clone())
                        .arrived(view.arrived);
                    if let Some(load_more) = view.load_more.clone() {
                        commits = commits.on_load_more(load_more);
                    }
                    commits.build(k)
                }
            }
            Tab::Files => {
                let resolved = resolve_location(&location);
                let readme = view.data.tree.data.as_deref().and_then(find_readme);
                let repo_state = derive_repo_state(
                    Some(&resolved),
                    view.data.refs.data.as_ref(),
                    view.data.repo.data.as_ref(),
                    readme,
                    view.data.file.data.as_ref(),
                );
                let file = location.file.clone().filter(|file| !file.is_empty());
                let has_sidebar = file.is_some() || !repo_state.is_empty_repo;
                let finder_open = view.state.finder_open;

                if !has_sidebar {
                    if !repo_state.is_empty_repo && finder_open {
                        let view_access = Rc::clone(&access);
                        return ArtifactsFinder::new(
                            view.ui,
                            view.state,
                            view.data,
                            view.options,
                            labels,
                            move |s: &mut S| view_access(s),
                        )
                        .key(format!("{prefix}-finder-page"))
                        .controls_key(format!("{prefix}-path-bar"))
                        .width(width)
                        .on_keep_searching(view.keep_searching.clone())
                        .build(k, layer);
                    }
                    if file.is_some() {
                        let view_access = Rc::clone(&access);
                        return ArtifactsFileView::new(
                            view.ui,
                            view.state,
                            view.data,
                            view.options,
                            labels,
                            move |s: &mut S| view_access(s),
                        )
                        .key(format!("{prefix}-file-view"))
                        .width(width)
                        .arrived(view.arrived)
                        .toolbar(false)
                        .on_download(view.download.clone())
                        .on_view_raw(view.view_raw.clone())
                        .build(k, layer);
                    }
                    let view_access = Rc::clone(&access);
                    let mut files =
                        ArtifactsFiles::new(view.ui, view.state, view.data, view.options, labels, move |s: &mut S| {
                            view_access(s)
                        })
                        .key(format!("{prefix}-files"))
                        .width(width)
                        .arrived(view.arrived);
                    if repo_state.is_empty_repo {
                        let clone = view.clone_button(|button| button.size(Size::Base), k, layer);
                        files = files.empty_actions(clone);
                    }
                    return files.on_download(view.download.clone()).on_view_raw(view.view_raw.clone()).build(k, layer);
                }

                let compact = is_compact(width);
                let readme_current = if file.is_none() { repo_state.readme_path.clone() } else { None };
                let as_readme = file.is_none()
                    && (readme_current.is_some() || (view.data.tree.data.is_none() && view.data.tree.error.is_none()));

                let main = {
                    let mut column = col().h_full().min_h(0.0).min_w(0.0).grow(1.0).shrink();
                    if finder_open {
                        let view_access = Rc::clone(&access);
                        let reveal_access = Rc::clone(&access);
                        let finder = ArtifactsFinder::new(
                            view.ui,
                            view.state,
                            view.data,
                            view.options,
                            labels,
                            move |s: &mut S| view_access(s),
                        )
                        .key(format!("{prefix}-finder-page"))
                        .controls_key(format!("{prefix}-path-bar"))
                        .width(width)
                        .on_keep_searching(view.keep_searching.clone())
                        .on_reveal(move |s: &mut S, path: &str| {
                            let state = reveal_access(s);
                            state.sidebar_open = true;
                            state.tree.reveal(path);
                        })
                        .build(k, layer)
                        .h_full()
                        .scroll(ScrollSpec::default());
                        column = column.child(finder);
                    }
                    let pane: El = if file.is_some() || as_readme {
                        let view_access = Rc::clone(&access);
                        ArtifactsFileView::new(
                            view.ui,
                            view.state,
                            view.data,
                            view.options,
                            labels,
                            move |s: &mut S| view_access(s),
                        )
                        .key(format!("{prefix}-file-view"))
                        .width(width)
                        .arrived(view.arrived)
                        .readme(file.is_none())
                        .toolbar(false)
                        .on_download(view.download.clone())
                        .on_view_raw(view.view_raw.clone())
                        .build(k, layer)
                        .h_full()
                    } else {
                        let view_access = Rc::clone(&access);
                        ArtifactsFiles::new(view.ui, view.state, view.data, view.options, labels, move |s: &mut S| {
                            view_access(s)
                        })
                        .key(format!("{prefix}-files"))
                        .width(width)
                        .arrived(view.arrived)
                        .on_download(view.download.clone())
                        .on_view_raw(view.view_raw.clone())
                        .build(k, layer)
                        .h_full()
                        .scroll(ScrollSpec::default())
                    };
                    // `El::hidden` would lose the scroll position, which a browser keeps.
                    let mut under =
                        el().key(format!("{prefix}-under-finder")).opacity_motion(Anim::INSTANT).child(pane);
                    under = if finder_open {
                        under.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).opacity(0.0).inert().a11y_hidden()
                    } else {
                        under.h_full().min_h(0.0)
                    };
                    let stop = FocusStop::new(view.state, lens_of(&access), format!("{prefix}-path-bar-finder-stop"));
                    if let Some(marker) = stop.marker() {
                        column = column.child(marker);
                    }
                    column.child(under)
                };

                if compact {
                    return col().w_full().min_w(0.0).grow(1.0).min_h(0.0).child(main);
                }
                let mut grid = row().w_full().min_w(0.0).grow(1.0).min_h(0.0);
                if sidebar_open(view.state, toolbar_mode(width)) {
                    let tree_access = Rc::clone(&access);
                    let block_access = Rc::clone(&access);
                    let mut tree = ArtifactsFileTree::new(
                        view.ui,
                        view.state,
                        &view.state.tree,
                        view.data,
                        view.options,
                        labels,
                        move |s: &mut S| block_access(s),
                        move |s: &mut S| &mut tree_access(s).tree,
                    )
                    .key(view.key.clone())
                    .on_retry(refresh_handler(&access));
                    if let Some(current) = readme_current {
                        tree = tree.current(current);
                    }
                    let column = col()
                        .w(256.0)
                        .h_full()
                        .min_h(0.0)
                        .shrink_by(0.0)
                        .border_sides([0.0, 1.0, 0.0, 0.0], k.hairline)
                        .border_layout()
                        .child(tree.build(k));
                    grid = grid.child(column);
                }
                grid.child(main)
            }
        }
    }
}

fn refresh_handler<S: 'static>(access: &Access<S>) -> TxHandler {
    let access = Rc::clone(access);
    TxHandler::new(move |s: &mut S, _: &mut Tx| access(s).refresh())
}
