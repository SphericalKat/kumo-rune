//! The repository list and create form.

use std::rc::Rc;

use rune::{Curve, El, Icon, Key, KeyEvent, ScrollSpec, Transition, Tx, TxHandler, col, el, row};
use rune_headless as headless;

use super::labels::Labels;
use super::root::{Access, CreateRepoFn};
use super::shared::{
    ArtifactsEmpty, ArtifactsErrorState, ArtifactsListFooter, ArtifactsSearchMorph, ArtifactsSkeleton,
    ArtifactsSkeletonRows, ArtifactsSkeletonShape, ArtifactsSkeletonText, ArtifactsStatus, SKELETON_WIDTHS,
    interactive_row_classes, list_classes, on_row_key, row_classes, row_last_classes, search_morph_trigger_key,
    stale_list_error, status_of_list, title_classes,
};
use super::state::ArtifactsState;
use super::types::{
    ArtifactsData, ArtifactsOptions, CreateLocation, CreateMode, CreateRepoInput, Location, Repo, RepoLocation,
    Timestamp,
};
use super::util::{DESCRIPTION_MAX_LENGTH, NAME_MAX_LENGTH, https_remote, valid_name};
use crate::base::{EASE, POPUP, SHADOW_DIALOG, Size, fade, glyph, ringed, say};
use crate::display::surface;
use crate::type_::{BASE, MD, SM, XS, weight};
use crate::{
    Badge, BadgeVariant, Banner, BannerVariant, Button, ButtonVariant, Dropdown, DropdownItem, Field, Input, Label,
    Theme, icons,
};

const FILE_PLUS: Icon = Icon::svg(
    "file_plus",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="currentColor"><path d="M213.66,82.34l-56-56A8,8,0,0,0,152,24H56A16,16,0,0,0,40,40V216a16,16,0,0,0,16,16H200a16,16,0,0,0,16-16V88A8,8,0,0,0,213.66,82.34ZM160,51.31,188.69,80H160ZM200,216H56V40h88V88a8,8,0,0,0,8,8h48V216Zm-40-64a8,8,0,0,1-8,8H136v16a8,8,0,0,1-16,0V160H104a8,8,0,0,1,0-16h16V128a8,8,0,0,1,16,0v16h16A8,8,0,0,1,160,152Z"/></svg>"##,
);

/// The repository list card and its create or import form.
pub(crate) struct ArtifactsRepoList<'a, S: 'static> {
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    access: Access<S>,
    key: String,
    width: f32,
    create_repo: Option<CreateRepoFn<S>>,
    import_repo: Option<CreateRepoFn<S>>,
    load_more: Option<TxHandler>,
}

impl<'a, S: 'static> ArtifactsRepoList<'a, S> {
    pub(crate) fn new(
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
        access: Access<S>,
    ) -> ArtifactsRepoList<'a, S> {
        ArtifactsRepoList {
            state,
            data,
            options,
            labels,
            access,
            key: "artifacts".into(),
            width: 1024.0,
            create_repo: None,
            import_repo: None,
            load_more: None,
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

    pub(crate) fn children(
        mut self,
        create: Option<CreateRepoFn<S>>,
        import: Option<CreateRepoFn<S>>,
    ) -> Self {
        self.create_repo = create;
        self.import_repo = import;
        self
    }

    pub(crate) fn load_more(mut self, load_more: Option<TxHandler>) -> Self {
        self.load_more = load_more;
        self
    }

    pub(crate) fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let labels = self.labels;
        let options = self.options;
        let state = self.state;
        let data = self.data;
        let width = self.width;
        let prefix = self.key;
        let access = self.access;
        let compact = width < 640.0;
        let can_create = options.can_create;
        let can_import = options.can_import;
        let can_any = can_create || can_import;
        let import_only = !can_create && can_import;
        let query = state.filter.text.trim().to_owned();
        let filter_open = state.filtering || !state.filter.text.is_empty();

        let create_location: Option<&CreateLocation> = match &state.location {
            Some(Location::Create(location)) => Some(location),
            _ => None,
        };
        let creating = create_location.is_some();
        let start = create_location.map(|location| {
            location.mode.unwrap_or(if can_create { CreateMode::Empty } else { CreateMode::Import })
        });
        let submit_available = match start {
            Some(CreateMode::Empty) => can_create,
            Some(CreateMode::Import) => can_import,
            None => false,
        };
        let namespace = create_location
            .and_then(|location| location.namespace.clone())
            .or_else(|| options.namespaces.first().cloned())
            .unwrap_or_default();
        let keep_namespace =
            options.namespaces.len() > 1 || create_location.is_some_and(|location| location.namespace.is_some());

        let refresh: TxHandler = {
            let access = Rc::clone(&access);
            TxHandler::new(move |s: &mut S, _: &mut Tx| access(s).refresh())
        };

        if let Some(mode) = start {
            if !submit_available {
                let acc = Rc::clone(&access);
                let back = Button::new(labels.back_to_repositories.clone())
                    .variant(ButtonVariant::Secondary)
                    .size(Size::Sm)
                    .on_press(move |s: &mut S| {
                        acc(s).navigate(None);
                    })
                    .build(k);
                let card = ArtifactsEmpty::new(labels.action_unavailable.clone())
                    .icon(glyph(&icons::WARNING, 32.0, k.text_default))
                    .contents(back)
                    .build(k);
                let _ = mode;
                return surface(card, k);
            }
        }

        let repos = &data.repos;
        let page = repos.data.as_ref();
        let items: Option<&[Repo]> = page.map(|page| page.items.as_slice());
        let visible: &[Repo] = items.unwrap_or(&[]);
        let partial = page.is_some_and(|page| page.partial);
        let has_more = page.is_some_and(|page| page.has_more);
        let total_count = page.and_then(|page| page.total_count);
        let total = if partial {
            0
        } else {
            total_count.unwrap_or(if has_more { 0 } else { visible.len() })
        };
        let can_page = has_more
            && !visible.is_empty()
            && total_count.is_none_or(|total| visible.len() < total);
        let pending = !query.is_empty() && repos.data.is_none() && (repos.error.is_none() || repos.fetching);
        let empty = !partial
            && query.is_empty()
            && items.is_some_and(|items| items.is_empty())
            && repos.error.is_none()
            && !filter_open;
        let unavailable = repos.error.is_some() && visible.is_empty();
        let status = status_of_list(Some(repos), |_| visible.is_empty());

        let mut card = col().w_full();

        if !empty && (!unavailable || !query.is_empty()) {
            let gap = if width < 360.0 { 6.0 } else { 12.0 };
            let mut header = row()
                .items_center()
                .gap(gap)
                .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
                .border_layout()
                .px(16.0)
                .py(12.0);
            let hide_title = compact && filter_open;
            if !hide_title {
                let mut title = title_classes(row())
                    .role("heading")
                    .level(2)
                    .child(say(labels.repositories.clone(), weight(BASE, 600.0), k.text_default).truncate());
                if total > 0 {
                    title = title.child(
                        Badge::new(total.to_string(), BadgeVariant::Secondary).build(k).shrink_by(0.0),
                    );
                }
                header = header.child(title);
                header = header.child(el().grow(1.0));
            }
            if filter_open || items.is_none() || !visible.is_empty() {
                let acc_edit = Rc::clone(&access);
                let acc_open = Rc::clone(&access);
                let mut morph = ArtifactsSearchMorph::new(format!("{prefix}-search"), filter_open, &state.filter)
                    .label(labels.search_repositories.clone())
                    .placeholder(labels.search_repositories.clone())
                    .cancel_label(labels.cancel_search.clone())
                    .busy(pending)
                    .disabled(items.is_none() && !filter_open)
                    .on_edit(move |s: &mut S| &mut acc_edit(s).filter)
                    .on_open_change(move |s: &mut S, open| acc_open(s).filtering = open);
                morph = if compact { morph.open_fill() } else { morph.open_width(256.0) };
                let morph = morph.build(k);
                let base = el().shrink().radius(6.0);
                let mut ring = if filter_open {
                    base.focus_within_ring(1.0, 0.0, k.brand)
                } else {
                    base.focus_visible_within_ring(1.0, 0.0, k.brand)
                };
                if filter_open && compact {
                    ring = ring.grow(1.0).min_w(0.0);
                }
                if filter_open {
                    let acc_key = Rc::clone(&access);
                    let trigger_key = search_morph_trigger_key(&format!("{prefix}-search"));
                    ring = ring.on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
                        if event.key != Key::Escape {
                            return false;
                        }
                        let state = acc_key(s);
                        state.filter.replace_text("");
                        state.filtering = false;
                        tx.focus(trigger_key.clone(), true);
                        true
                    });
                }
                header = header.child(ring.child(morph));
            }
            if can_any {
                if can_create && can_import {
                    let menu_key = format!("{prefix}-new-menu");
                    let open = state.new_repo_menu_open;
                    let acc_menu = Rc::clone(&access);
                    let acc_create = Rc::clone(&access);
                    let acc_import = Rc::clone(&access);
                    let trigger = Button::new(labels.new_repository.clone())
                        .primary()
                        .size(Size::Sm)
                        .icon(&icons::PLUS)
                        .key(format!("{prefix}-new"));
                    let menu = Dropdown::new(menu_key.clone(), labels.new_repository.clone(), open)
                        .width(208.0)
                        .on_open_change(move |s: &mut S, open| acc_menu(s).new_repo_menu_open = open)
                        .item(
                            DropdownItem::new(labels.create_from_scratch.clone())
                                .icon(&FILE_PLUS)
                                .on_press(move |s: &mut S| {
                                    acc_create(s).start_create(CreateMode::Empty);
                                }),
                        )
                        .item(
                            DropdownItem::new(labels.import_from_existing.clone())
                                .icon(&icons::DOWNLOAD_SIMPLE)
                                .on_press(move |s: &mut S| {
                                    acc_import(s).start_create(CreateMode::Import);
                                }),
                        );
                    header = header.child(menu.build(trigger, k, layer));
                } else {
                    let label = if import_only { labels.import_repository.clone() } else { labels.new_repository.clone() };
                    let mode = if import_only { CreateMode::Import } else { CreateMode::Empty };
                    let acc = Rc::clone(&access);
                    let button = Button::new(label)
                        .primary()
                        .size(Size::Sm)
                        .icon(&icons::PLUS)
                        .key(format!("{prefix}-new"))
                        .on_press(move |s: &mut S| {
                            acc(s).start_create(mode);
                        })
                        .build(k);
                    header = header.child(button);
                }
            }
            card = card.child(header);
        }

        if let (Some(mode), true) = (start, submit_available) {
            let submit = match mode {
                CreateMode::Empty => self.create_repo.clone(),
                CreateMode::Import => self.import_repo.clone(),
            };
            create_dialog(
                k,
                layer,
                &prefix,
                labels,
                state,
                &access,
                mode,
                namespace,
                keep_namespace,
                submit,
            );
        }

        if partial && !visible.is_empty() && repos.error.is_none() {
            let retry = Button::new(labels.try_again.clone())
                .variant(ButtonVariant::Secondary)
                .size(Size::Sm)
                .loading(repos.fetching)
                .on_press(refresh.clone())
                .build(k);
            let banner = Banner::new(labels.partial_repositories.clone())
                .variant(BannerVariant::Alert)
                .action(retry)
                .build(k);
            card = card.child(col().w_full().padding(16.0).child(banner));
        }
        if let Some(banner) =
            stale_list_error(Some(repos), &labels.load_repositories_failed, Some(refresh.clone()), Some(labels), k)
        {
            card = card.child(banner);
        }

        let body: El = if unavailable {
            let error = repos.error.as_ref().expect("error checked");
            let title = if !query.is_empty() {
                labels.search_failed.clone()
            } else {
                labels.load_repositories_failed.clone()
            };
            ArtifactsErrorState::new()
                .title(title)
                .error(error)
                .retrying(repos.fetching)
                .labels(labels)
                .on_retry(refresh.clone())
                .build(k)
        } else if items.is_none() {
            ArtifactsSkeleton::new()
                .labels(labels)
                .child(ArtifactsSkeletonRows::new(6, |index| repo_row_skeleton(index, k, compact)).build(k))
                .build(k)
        } else if partial && visible.is_empty() {
            let title = if !query.is_empty() {
                labels.partial_search_title.clone()
            } else {
                labels.partial_list_title.clone()
            };
            let hint = if !query.is_empty() {
                labels.partial_search_hint.clone()
            } else {
                labels.partial_list_hint.clone()
            };
            let retry = Button::new(labels.try_again.clone())
                .variant(ButtonVariant::Secondary)
                .size(Size::Sm)
                .loading(repos.fetching)
                .on_press(refresh.clone())
                .build(k);
            col().role("status").child(
                ArtifactsEmpty::new(title)
                    .icon(glyph(&icons::WARNING, 40.0, k.text_warning))
                    .description(hint)
                    .contents(retry)
                    .build(k),
            )
        } else if visible.is_empty() && query.is_empty() {
            let description = if can_create && can_import {
                Some(labels.no_repositories_can_create.clone())
            } else if !can_any {
                Some(labels.no_repositories_hint.clone())
            } else {
                None
            };
            let mut empty_state = ArtifactsEmpty::new(labels.no_repositories.clone())
                .icon(glyph(&icons::BOOK_BOOKMARK, 32.0, k.text_default));
            if let Some(description) = description {
                empty_state = empty_state.description(description);
            }
            if can_any {
                let mut actions = row().flex_wrap().items_center().justify_center().gap(8.0);
                if can_import {
                    let acc = Rc::clone(&access);
                    let variant = if can_create { ButtonVariant::Secondary } else { ButtonVariant::Primary };
                    actions = actions.child(
                        Button::new(labels.import_existing.clone())
                            .variant(variant)
                            .size(Size::Sm)
                            .on_press(move |s: &mut S| {
                                acc(s).start_create(CreateMode::Import);
                            })
                            .build(k),
                    );
                }
                if can_create {
                    let acc = Rc::clone(&access);
                    actions = actions.child(
                        Button::new(labels.new_repository.clone())
                            .primary()
                            .size(Size::Sm)
                            .icon(&icons::PLUS)
                            .on_press(move |s: &mut S| {
                                acc(s).start_create(CreateMode::Empty);
                            })
                            .build(k),
                    );
                }
                empty_state = empty_state.contents(actions);
            }
            empty_state.build(k)
        } else if visible.is_empty() {
            ArtifactsEmpty::new(labels.no_repository_matches(&query))
                .icon(glyph(&icons::MAGNIFYING_GLASS, 32.0, k.text_default))
                .build(k)
        } else {
            let count = visible.len();
            let keys: Rc<Vec<String>> = Rc::new((0..count).map(|index| format!("{prefix}-row-{index}")).collect());
            let mut list = list_classes(col()).key(format!("{prefix}-rows")).role("list").busy(pending);
            for (index, repo) in visible.iter().enumerate() {
                let row_key = keys[index].clone();
                let base = if index + 1 == count {
                    row_last_classes(row(), k)
                } else {
                    row_classes(row(), k)
                };
                let mut visual = interactive_row_classes(base, k);
                let mut left = col().min_w(0.0).grow(1.0).gap(2.0).mr(if compact { 16.0 } else { 40.0 });
                left = left.child(
                    say(repo.name.clone(), weight(SM, 500.0), k.text_default).truncate().max_w(576.0),
                );
                if let Some(description) = repo.description.as_deref().filter(|description| !description.is_empty()) {
                    left = left.child(say(description, XS, k.text_subtle).truncate().max_w(576.0));
                }
                visual = visual.child(left);
                if !compact {
                    let pushed = match repo.last_push_at.as_deref().and_then(|iso| Timestamp::iso(iso).millis()) {
                        Some(ms) => labels.pushed(&labels.time_ago(ms)),
                        None => labels.no_pushes.clone(),
                    };
                    visual = visual.child(say(pushed, XS, k.text_subtle).nowrap().shrink_by(0.0));
                }
                visual = visual.child(glyph(&icons::CARET_RIGHT, 14.0, k.text_subtle).shrink_by(0.0));
                let acc = Rc::clone(&access);
                let namespace = repo.namespace.clone();
                let name = repo.name.clone();
                let pressed = TxHandler::new(move |s: &mut S, _: &mut Tx| {
                    acc(s).open_repo(namespace.clone(), name.clone());
                });
                let nav_keys = Rc::clone(&keys);
                let row_el = headless::Button::new(visual)
                    .on_press(pressed)
                    .build()
                    .key(row_key)
                    .on_key(move |_s: &mut S, event: &KeyEvent, tx: &mut Tx| {
                        on_row_key(event, nav_keys.as_slice(), index, tx)
                    });
                list = list.child(
                    el()
                        .key(format!("{}-{}", repo.namespace.as_deref().unwrap_or(""), repo.name))
                        .role("listitem")
                        .position_in_set(index + 1, count)
                        .child(row_el),
                );
            }
            list
        };
        card = card.child(body);

        if can_page {
            let mut footer =
                ArtifactsListFooter::new(Some(repos), labels.load_more_repositories_failed.clone()).labels(labels);
            footer = footer.on_retry(refresh.clone());
            if let Some(load_more) = self.load_more.clone() {
                footer = footer.on_load_more(load_more);
            }
            if let Some(footer) = footer.build(k) {
                card = card.child(footer);
            }
        }

        let phase = match (creating, start) {
            (true, Some(CreateMode::Import)) => "create-import",
            (true, _) => "create",
            (false, _) => "list",
        };
        let namespace_key = state.location.as_ref().and_then(Location::namespace).unwrap_or("");
        let status_key = match status {
            ArtifactsStatus::Loading => "loading",
            ArtifactsStatus::Error => "error",
            ArtifactsStatus::Empty => "empty",
            ArtifactsStatus::Ready => "ready",
        };
        let card_key = format!("{prefix}-view-{namespace_key}-{phase}-{status_key}");
        let focus_target = if !creating && status != ArtifactsStatus::Loading {
            if visible.is_empty() {
                Some(card_key.clone())
            } else {
                Some(format!("{prefix}-row-0"))
            }
        } else {
            None
        };
        let mut outer = surface(card, k).key(card_key).focusable(true).tab_index(-1);
        if state.arrival && status != ArtifactsStatus::Loading {
            let acc = Rc::clone(&access);
            outer = outer.on_mount(move |s: &mut S, tx: &mut Tx| {
                acc(s).arrival = false;
                if let Some(target) = &focus_target {
                    tx.focus(target.clone(), false);
                }
            });
        }
        outer
    }
}

fn repo_row_skeleton(index: usize, k: &Theme, compact: bool) -> El {
    let width = SKELETON_WIDTHS[index % SKELETON_WIDTHS.len()];
    let delay = index as f64 * 0.08;
    let mut left = col()
        .min_w(0.0)
        .grow(1.0)
        .gap(2.0)
        .mr(if compact { 16.0 } else { 40.0 })
        .child(ArtifactsSkeletonText::new(width / 2.0).delay(delay).build(k))
        .child(ArtifactsSkeletonText::new(width).size(Size::Xs).delay(delay).build(k));
    if compact {
        left = left.min_w(0.0);
    }
    let mut row = row_classes(row(), k).child(left);
    if !compact {
        row = row.child(
            ArtifactsSkeletonText::new(100.0).size(Size::Xs).delay(delay).build(k).w(80.0).shrink_by(0.0),
        );
    }
    row.child(
        ArtifactsSkeletonShape::new()
            .size(14.0, 14.0)
            .radius(4.0)
            .delay(delay)
            .build(k),
    )
}

#[expect(clippy::too_many_arguments, reason = "the create form reads the block's state and actions")]
fn create_dialog<S: 'static>(
    k: &Theme,
    layer: &mut Vec<El>,
    prefix: &str,
    labels: &Labels,
    state: &ArtifactsState,
    access: &Access<S>,
    mode: CreateMode,
    namespace: String,
    keep_namespace: bool,
    submit: Option<CreateRepoFn<S>>,
) {
    let form = &state.create_form;
    let name = form.name.text.trim().to_owned();
    let url = form.url.text.trim().to_owned();
    let pending = form.pending;
    let error = form.error.clone();
    let name_error = (!name.is_empty() && !valid_name(&name)).then(|| labels.name_rule.clone());
    let remote = https_remote(Some(&url));
    let url_error = (!url.is_empty() && remote.is_none()).then(|| labels.source_url_rule.clone());
    let can_submit = submit.is_some()
        && !pending
        && valid_name(&name)
        && (mode == CreateMode::Empty || remote.is_some());
    let title = if mode == CreateMode::Import {
        labels.import_repository.clone()
    } else {
        labels.create_repository.clone()
    };

    let close: TxHandler = {
        let access = Rc::clone(access);
        TxHandler::new(move |s: &mut S, _: &mut Tx| {
            let state = access(s);
            if !state.create_form.pending {
                state.navigate(None);
            }
        })
    };

    let submit_handler: TxHandler = {
        let access = Rc::clone(access);
        let submit_cb = submit.clone();
        let labels = labels.clone();
        let namespace = namespace.clone();
        TxHandler::new(move |s: &mut S, _: &mut Tx| {
            let (name, description, url, branch) = {
                let state = access(s);
                let form = &state.create_form;
                (
                    form.name.text.trim().to_owned(),
                    form.description.text.trim().to_owned(),
                    form.url.text.trim().to_owned(),
                    form.branch.text.trim().to_owned(),
                )
            };
            let remote = https_remote(Some(&url));
            if access(s).create_form.pending
                || !valid_name(&name)
                || (mode == CreateMode::Import && remote.is_none())
            {
                return;
            }
            {
                let state = access(s);
                state.create_form.pending = true;
                state.create_form.error = None;
            }
            let Some(callback) = &submit_cb else {
                return;
            };
            let input = CreateRepoInput {
                mode,
                namespace: namespace.clone(),
                name,
                description: (!description.is_empty()).then_some(description),
                url: if mode == CreateMode::Import { Some(url) } else { None },
                branch: if mode == CreateMode::Import && !branch.is_empty() { Some(branch) } else { None },
            };
            match callback(s, &input) {
                Ok(created) => {
                    let state = access(s);
                    let mut location = RepoLocation::new(created.name);
                    location.namespace = keep_namespace.then(|| namespace.clone());
                    state.navigate(Some(location.into()));
                }
                Err(cause) => {
                    let state = access(s);
                    state.create_form.pending = false;
                    state.create_form.error = Some(
                        cause
                            .quota_message()
                            .unwrap_or_else(|| labels.something_went_wrong.clone()),
                    );
                }
            }
        })
    };

    let mut fields = col().w_full().gap(16.0);
    if mode == CreateMode::Import {
        let acc_edit = Rc::clone(access);
        let submit_el = submit_handler.clone();
        let url_input = Input::new(&form.url)
            .key(format!("{prefix}-create-url"))
            .label(labels.source_url.clone())
            .placeholder("https://github.com/owner/repo")
            .disabled(pending)
            .invalid(url_error.is_some())
            .on_edit(move |s: &mut S| &mut acc_edit(s).create_form.url)
            .with(move |e| e.required(true).on_submit_handler(submit_el))
            .build(k);
        fields = fields.child(
            Field::new(labels.source_url.clone(), url_input)
                .error(url_error.clone())
                .build(k),
        );
        let acc_edit = Rc::clone(access);
        let submit_el = submit_handler.clone();
        let branch_input = Input::new(&form.branch)
            .key(format!("{prefix}-create-branch"))
            .label(labels.branch.clone())
            .placeholder(labels.branch_placeholder.clone())
            .disabled(pending)
            .on_edit(move |s: &mut S| &mut acc_edit(s).create_form.branch)
            .with(move |e| e.on_submit_handler(submit_el))
            .build(k);
        fields = fields.child(
            Field::with_label(Label::new(labels.branch.clone()).optional(), branch_input).build(k),
        );
    }
    {
        let acc_edit = Rc::clone(access);
        let submit_el = submit_handler.clone();
        let name_input = Input::new(&form.name)
            .key(format!("{prefix}-create-name"))
            .label(labels.name.clone())
            .placeholder("my-repo")
            .disabled(pending)
            .invalid(name_error.is_some())
            .on_edit(move |s: &mut S| &mut acc_edit(s).create_form.name)
            .with(move |e| {
                e.max_len(NAME_MAX_LENGTH)
                    .spellcheck(false)
                    .required(true)
                    .on_submit_handler(submit_el)
            })
            .build(k);
        fields = fields.child(
            Field::new(labels.name.clone(), name_input)
                .error(name_error.clone())
                .build(k),
        );
    }
    {
        let acc_edit = Rc::clone(access);
        let submit_el = submit_handler.clone();
        let description_input = Input::new(&form.description)
            .key(format!("{prefix}-create-description"))
            .label(labels.description.clone())
            .disabled(pending)
            .on_edit(move |s: &mut S| &mut acc_edit(s).create_form.description)
            .with(move |e| e.max_len(DESCRIPTION_MAX_LENGTH).on_submit_handler(submit_el))
            .build(k);
        fields = fields.child(
            Field::with_label(Label::new(labels.description.clone()).optional(), description_input).build(k),
        );
    }
    if let Some(error) = error {
        let title = if mode == CreateMode::Import {
            labels.import_failed.clone()
        } else {
            labels.create_failed.clone()
        };
        fields = fields.child(Banner::new(title).description(error).variant(BannerVariant::Error).build(k));
    }
    let form_el = fields.key(format!("{prefix}-create-form"));

    let cancel_hover = fade(k.fill, 0.5);
    let cancel = Button::new(labels.cancel.clone())
        .ghost()
        .disabled(pending)
        .on_press(close.clone())
        .with(move |e| e.hover_fill(cancel_hover))
        .build(k);
    let primary = Button::new(title.clone())
        .primary()
        .loading(pending)
        .disabled(!can_submit)
        .on_press(submit_handler)
        .build(k);
    let actions = row()
        .w_full()
        .shrink_by(0.0)
        .items_center()
        .justify_between()
        .gap(8.0)
        .pt(7.0)
        .child(cancel)
        .child(primary);

    let words = col()
        .shrink()
        .child(say(title.clone(), weight(MD, 500.0), k.text_default).wrap().role("heading").level(2));
    let head = row()
        .w_full()
        .items_start()
        .justify_between()
        .gap(16.0)
        .px(18.0)
        .py(16.0)
        .child(words);
    let body = col()
        .w_full()
        .shrink()
        .pt(2.0)
        .px(18.0)
        .pb(18.0)
        .scroll(ScrollSpec::default())
        .child(form_el);
    let page = col()
        .w_full()
        .shrink()
        .radius(8.0)
        .fill(k.base)
        .child(head)
        .child(body);
    let panel = col()
        .w_full()
        .max_w(448.0)
        .shrink()
        .padding(6.0)
        .radius(12.0)
        .fill(k.elevated)
        .child(el().absolute(0.0, 0.0).size(1.0, 1.0).focusable(true).tab_index(-1).autofocus())
        .child(ringed(page, 1.0, k.fill, &[]))
        .child(actions);
    let panel = ringed(panel, 1.0, k.line, SHADOW_DIALOG);
    let place = col().center().px(16.0).py(48.0);
    let from = Transition::offset(0.0, 8.0).combined(Transition::opacity());
    let curve = Curve::tween(POPUP, EASE);
    let scrim = el()
        .fill(k.recessed.alpha(0.8))
        .transition(Transition::opacity())
        .transition_motion(curve, curve);
    let dialog_key = format!("{prefix}-create-dialog");
    let dialog = headless::Dialog::new(dialog_key)
        .label(title)
        .open(true)
        .close_disabled(pending)
        .on_close_handler(close)
        .content(panel.transition(from).transition_motion(curve, curve))
        .scrim(scrim)
        .layer_box(place);
    dialog.build(layer);
}
