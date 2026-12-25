//! Clone, fork, delete and repository menu controls.
//!
//! The app owns the data and the action callbacks. These parts read
//! [`ArtifactsState`] and [`ArtifactsData`], call the app's actions and show
//! pending and error state from `state.create_form`. The app applies each
//! change to its store and calls `state.refresh()`.

use std::rc::Rc;

use rune::{
    Cursor, Curve, Easing, Edge, El, Icon, IconSource, IntoPressHandler, LiveRegion, ScrollSpec, StateAccess,
    TextEdit, Transition, TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement};

use super::labels::Labels;
use super::shared::{
    ArtifactsEmpty, ArtifactsErrorState, ArtifactsFileLabel, clear_copied, copy_text, is_copied, sheet_row_classes,
};
use super::state::{ArtifactsState, RepoDialog};
use super::types::{
    ArtifactsData, ArtifactsError, ArtifactsOptions, CloneInput, FileData, Location, NewToken, Repo, RepoLocation,
    RepoTarget, Tab, TokenScope,
};
use super::util::{
    base_name, count_lines, default_clone_commands, find_readme, format_bytes, https_remote, join_path, now_millis,
    repo_path, resolve_location, valid_name, NAME_MAX_LENGTH,
};
use crate::base::{
    EASE, SHADOW_DIALOG, SHADOW_LG, SHADOW_MD, SHADOW_XS, Size, fade, focus_ring, glyph, popup_motion, ringed, say,
    still,
};
use crate::loader::Loader;
use crate::type_::{BASE, MD, MONO, SM, XS, weight};
use crate::{Banner, BannerVariant, Button, ButtonVariant, Field, Input, Theme, Ui, icons};

/// Reaches [`ArtifactsState`] inside your app state.
pub type StateLens = Lens<ArtifactsState>;

/// Creates a fork from a new name and its source. The app updates its store.
pub type ForkHandler = Rc<dyn for<'a> Fn(StateAccess<'a>, &str, &RepoTarget) -> Result<Repo, ArtifactsError>>;

/// Deletes a repository. The app updates its store.
pub type DeleteHandler = Rc<dyn for<'a> Fn(StateAccess<'a>, &str, &RepoTarget) -> Result<(), ArtifactsError>>;

/// Mints a clone token for a repository. The app updates its store.
pub type CreateTokenHandler =
    Rc<dyn for<'a> Fn(StateAccess<'a>, TokenScope, &RepoTarget) -> Result<NewToken, ArtifactsError>>;

/// Wraps a closure that reaches [`ArtifactsState`] in your state.
pub fn state_lens<S: 'static>(
    access: impl for<'a> Fn(&'a mut S) -> &'a mut ArtifactsState + 'static,
) -> StateLens {
    Rc::new(pin(move |s| access(s.downcast::<S>())))
}

fn pin<T>(f: impl for<'a> Fn(StateAccess<'a>) -> &'a mut T) -> impl for<'a> Fn(StateAccess<'a>) -> &'a mut T {
    f
}

fn fork_handler<S: 'static>(
    f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Repo, ArtifactsError> + 'static,
) -> ForkHandler {
    Rc::new(move |s, name, target| f(s.downcast::<S>(), name, target))
}

fn delete_handler<S: 'static>(
    f: impl Fn(&mut S, &str, &RepoTarget) -> Result<(), ArtifactsError> + 'static,
) -> DeleteHandler {
    Rc::new(move |s, name, target| f(s.downcast::<S>(), name, target))
}

fn create_token_handler<S: 'static>(
    f: impl Fn(&mut S, TokenScope, &RepoTarget) -> Result<NewToken, ArtifactsError> + 'static,
) -> CreateTokenHandler {
    Rc::new(move |s, scope, target| f(s.downcast::<S>(), scope, target))
}

const CLONE_COPIED_RESET_SECS: f64 = 2.5;
const CLONE_COPIED_PREFIX: &str = "artifacts-clone-copied:";

const MENU_OWNER: &str = "repo-menu";
const FORK_BUTTON_OWNER: &str = "fork-button";
const DELETE_BUTTON_OWNER: &str = "delete-button";
const CLONE_BUTTON_OWNER: &str = "clone-button";

const MENU_TRIGGER_KEY: &str = "artifacts-repo-menu-trigger";
const FORK_TRIGGER_KEY: &str = "artifacts-fork-trigger";
const DELETE_TRIGGER_KEY: &str = "artifacts-delete-trigger";
const CLONE_TRIGGER_KEY: &str = "artifacts-clone-trigger";

const FORK_DIALOG_KEY: &str = "artifacts-fork-dialog";
const DELETE_DIALOG_KEY: &str = "artifacts-delete-dialog";
const CLONE_SHEET_KEY: &str = "artifacts-clone-sheet";
const ACTIONS_SHEET_KEY: &str = "artifacts-repo-actions";
const CLONE_POPOVER_KEY: &str = "artifacts-clone-popover";

/// One row of a phone action sheet.
pub struct SheetAction {
    icon: IconSource,
    label: String,
    hint: Option<String>,
    danger: bool,
    disabled: bool,
    width: Option<f32>,
    press: Option<TxHandler>,
}

impl SheetAction {
    pub fn new(icon: impl Into<IconSource>, label: impl Into<String>) -> SheetAction {
        SheetAction {
            icon: icon.into(),
            label: label.into(),
            hint: None,
            danger: false,
            disabled: false,
            width: None,
            press: None,
        }
    }

    /// A second line under the label, cut in the middle when it does not fit.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Colours the row and its icon with the danger colour.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The row's full width in points, including the 16-point sides it bleeds past its parent.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }

    pub(super) fn press(mut self, press: TxHandler) -> Self {
        self.press = Some(press);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let ink = if self.danger { k.text_danger } else { k.text_default };
        let icon_ink = if self.danger { k.text_danger } else { k.text_subtle };
        let mut words = col()
            .min_w(0.0)
            .grow(1.0)
            .shrink()
            .child(say(self.label.clone(), BASE, ink).truncate());
        if let Some(hint) = self.hint {
            words = words.child(ArtifactsFileLabel::new(hint).style(SM).color(k.text_subtle).build(k));
        }
        let mut body = sheet_row_classes(row(), k);
        if let Some(width) = self.width {
            body = body.w(width);
        }
        let mut body = body.child(glyph(self.icon, 20.0, icon_ink)).child(words);
        if self.disabled {
            body = body.layer_opacity(0.5).cursor(Cursor::Default);
        }
        let button = headless::Button::new(body).label(self.label.clone()).disabled(self.disabled);
        let built = match (self.disabled, self.press) {
            (false, Some(press)) => button.on_press(press).build(),
            _ => button.build(),
        };
        el().role("listitem").child(built)
    }
}

/// Fork, as a button that opens a dialog asking for the new name.
///
/// Shown when the options allow forking and the block is in a repository.
pub struct ArtifactsForkButton<'a> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    viewport: (f32, f32),
    lens: Option<StateLens>,
    variant: Option<ButtonVariant>,
    size: Size,
    label: Option<String>,
    fork: Option<ForkHandler>,
}

impl<'a> ArtifactsForkButton<'a> {
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
    ) -> ArtifactsForkButton<'a> {
        ArtifactsForkButton {
            ui,
            state,
            data,
            options,
            labels,
            viewport: (1024.0, 768.0),
            lens: None,
            variant: None,
            size: Size::Sm,
            label: None,
            fork: None,
        }
    }

    /// The window size, for dialogs and sheets.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Replaces the button's text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Where the block's state lives in your app state.
    pub fn access<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> Self {
        self.lens = Some(state_lens(access));
        self
    }

    /// An erased lens to the block's state, when the app state is not known here.
    pub fn state_lens(mut self, lens: StateLens) -> Self {
        self.lens = Some(lens);
        self
    }

    /// Creates the fork. On success the block opens it; on error it shows the reason.
    pub fn on_fork<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Repo, ArtifactsError> + 'static,
    ) -> Self {
        self.fork = Some(fork_handler(f));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location() else {
            return el();
        };
        if !self.options.can_fork {
            return el();
        }
        let source = location.repo.clone();
        let open = self.state.repo_dialog == Some(RepoDialog::Fork)
            && self.state.create_form.description.text == FORK_BUTTON_OWNER;
        let lens = self.lens.clone();
        let mut button = Button::new(self.label.clone().unwrap_or_else(|| self.labels.fork.clone()))
            .icon(&icons::GIT_FORK)
            .size(self.size);
        if let Some(variant) = self.variant {
            button = button.variant(variant);
        }
        if self.size == Size::Sm || self.size == Size::Xs {
            button = button.with(|e| e.gap(6.0));
        }
        button = button.key(FORK_TRIGGER_KEY);
        if let Some(lens) = lens.clone() {
            let source = source.clone();
            button = button.on_press(TxHandler::from_erased(move |mut s, _tx| {
                let state = lens(s.reborrow());
                open_fork(state, FORK_BUTTON_OWNER, &source);
            }));
        }
        let trigger = button.build(k);
        if open {
            if let Some(lens) = lens {
                fork_dialog(
                    self.ui,
                    self.state,
                    self.options,
                    self.labels,
                    &lens,
                    self.fork.clone(),
                    &source,
                    Some(FORK_TRIGGER_KEY),
                    self.viewport,
                    k,
                    layer,
                );
            }
        }
        trigger
    }
}

/// Delete, as a button that opens a dialog asking to confirm.
///
/// Shown when the options allow deleting and the block is in a repository.
pub struct ArtifactsDeleteButton<'a> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    viewport: (f32, f32),
    lens: Option<StateLens>,
    variant: Option<ButtonVariant>,
    size: Size,
    label: Option<String>,
    delete: Option<DeleteHandler>,
}

impl<'a> ArtifactsDeleteButton<'a> {
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
    ) -> ArtifactsDeleteButton<'a> {
        ArtifactsDeleteButton {
            ui,
            state,
            data,
            options,
            labels,
            viewport: (1024.0, 768.0),
            lens: None,
            variant: None,
            size: Size::Sm,
            label: None,
            delete: None,
        }
    }

    /// The window size, for dialogs and sheets.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Replaces the icon-only trigger with a labelled button.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Where the block's state lives in your app state.
    pub fn access<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> Self {
        self.lens = Some(state_lens(access));
        self
    }

    /// An erased lens to the block's state, when the app state is not known here.
    pub fn state_lens(mut self, lens: StateLens) -> Self {
        self.lens = Some(lens);
        self
    }

    /// Deletes the repository. On success the block goes back to the list.
    pub fn on_delete<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<(), ArtifactsError> + 'static,
    ) -> Self {
        self.delete = Some(delete_handler(f));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location() else {
            return el();
        };
        if !self.options.can_delete {
            return el();
        }
        let name = location.repo.clone();
        let open = self.state.repo_dialog == Some(RepoDialog::Delete)
            && self.state.create_form.description.text == DELETE_BUTTON_OWNER;
        let lens = self.lens.clone();
        let variant = self.variant.unwrap_or(ButtonVariant::SecondaryDestructive);
        let mut button = match &self.label {
            Some(label) => {
                let mut button = Button::new(label.clone()).icon(&icons::TRASH).variant(variant).size(self.size);
                if self.size == Size::Sm || self.size == Size::Xs {
                    button = button.with(|e| e.gap(6.0));
                }
                button
            }
            None => Button::icon_only(&icons::TRASH, self.labels.delete_label(&name))
                .variant(variant)
                .size(self.size),
        };
        button = button.key(DELETE_TRIGGER_KEY);
        if let Some(lens) = lens.clone() {
            button = button.on_press(TxHandler::from_erased(move |mut s, _tx| {
                let state = lens(s.reborrow());
                open_delete(state, DELETE_BUTTON_OWNER);
            }));
        }
        let trigger = button.build(k);
        if open {
            if let Some(lens) = lens {
                delete_dialog(
                    self.ui,
                    self.state,
                    self.options,
                    self.labels,
                    &lens,
                    self.delete.clone(),
                    &name,
                    Some(DELETE_TRIGGER_KEY),
                    self.viewport,
                    k,
                    layer,
                );
            }
        }
        trigger
    }
}

/// The repository's ⋮ menu: Fork and Delete (and Tokens on an empty repository),
/// or below 640 points the action sheet with Clone, Fork, Tokens, the open file's
/// actions and Delete.
pub struct ArtifactsRepoMenu<'a> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    width: f32,
    viewport: (f32, f32),
    lens: Option<StateLens>,
    fork: Option<ForkHandler>,
    delete: Option<DeleteHandler>,
    create_token: Option<CreateTokenHandler>,
}

impl<'a> ArtifactsRepoMenu<'a> {
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
    ) -> ArtifactsRepoMenu<'a> {
        ArtifactsRepoMenu {
            ui,
            state,
            data,
            options,
            labels,
            width: 1024.0,
            viewport: (1024.0, 768.0),
            lens: None,
            fork: None,
            delete: None,
            create_token: None,
        }
    }

    /// The width of the artifacts block, for the compact layout.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The window size, for dialogs and sheets.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
        self
    }

    /// Where the block's state lives in your app state.
    pub fn access<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> Self {
        self.lens = Some(state_lens(access));
        self
    }

    /// An erased lens to the block's state, when the app state is not known here.
    pub fn state_lens(mut self, lens: StateLens) -> Self {
        self.lens = Some(lens);
        self
    }

    /// Creates a fork from the dialog.
    pub fn on_fork<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Repo, ArtifactsError> + 'static,
    ) -> Self {
        self.fork = Some(fork_handler(f));
        self
    }

    /// Deletes the repository from the dialog.
    pub fn on_delete<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<(), ArtifactsError> + 'static,
    ) -> Self {
        self.delete = Some(delete_handler(f));
        self
    }

    /// Mints the clone token from the sheet.
    pub fn on_create_token<S: 'static>(
        mut self,
        f: impl Fn(&mut S, TokenScope, &RepoTarget) -> Result<NewToken, ArtifactsError> + 'static,
    ) -> Self {
        self.create_token = Some(create_token_handler(f));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location() else {
            return el();
        };
        let Some(lens) = self.lens.clone() else {
            return el();
        };
        let compact = self.width < 640.0;
        let empty_repo = is_empty_repo(self.state, self.data);
        let clone_allowed = can_clone(self.options, self.data);
        let has_clone = !empty_repo && clone_allowed;
        let has_desktop_actions =
            self.options.can_fork || self.options.can_delete || (empty_repo && self.options.has_tokens);
        let displayed = displayed_file(self.state, self.data);
        let has_open_file = displayed.is_some();
        let has_phone_actions =
            has_desktop_actions || has_clone || self.options.has_tokens || has_open_file;
        if !has_phone_actions || (!has_desktop_actions && !compact) {
            return el();
        }

        let repo = location.repo.clone();
        let git_ref = location.git_ref.clone();
        let namespace = with_namespace(self.options, location.namespace.as_deref());
        let menu_open = self.state.repo_dialog == Some(RepoDialog::Actions);

        let mut trigger_button =
            Button::icon_only(&icons::DOTS_THREE_VERTICAL_BOLD, self.labels.repository_actions.clone()).ghost();
        trigger_button = if compact {
            trigger_button.size(Size::Lg).icon_size(20.0).with(|e| e.radius(6.0))
        } else {
            trigger_button.size(Size::Sm)
        };
        trigger_button = trigger_button.key(MENU_TRIGGER_KEY);

        let trigger = if compact {
            {
                let lens = Rc::clone(&lens);
                trigger_button = trigger_button.on_press(TxHandler::from_erased(move |mut s, _tx| {
                    let state = lens(s.reborrow());
                    state.create_form.error = None;
                    state.create_form.pending = false;
                    state.repo_dialog = Some(RepoDialog::Actions);
                }));
            }
            let trigger = trigger_button.build(k);
            if menu_open {
                let close = close_dialog_handler(&lens, &self.ui.lens, RepoDialog::Actions, None, None);
                let body = repo_action_rows(
                    self.ui,
                    self.state,
                    self.data,
                    self.options,
                    self.labels,
                    &lens,
                    &repo,
                    git_ref.as_str(),
                    namespace.as_deref(),
                    displayed.as_ref(),
                    sheet_action_width(self.viewport.0),
                    k,
                );
                layer_dialog(
                    DialogSpec {
                        key: ACTIONS_SHEET_KEY,
                        title: self.labels.repository_actions.clone(),
                        description: None,
                        body,
                        primary: None,
                        dismiss: None,
                        close_label: self.labels.close.clone(),
                        alert: false,
                        dismiss_disabled: false,
                        width: DialogWidth::Base,
                        trigger: Some(MENU_TRIGGER_KEY.to_owned()),
                        on_close: Some(close),
                    },
                    self.viewport,
                    k,
                    layer,
                );
            }
            trigger
        } else {
            let close = close_dialog_handler(&lens, &self.ui.lens, RepoDialog::Actions, None, None);
            let mut items: Vec<(String, &'static Icon, bool, TxHandler)> = Vec::new();
            if empty_repo && self.options.has_tokens {
                let lens = Rc::clone(&lens);
                let location = location.clone();
                items.push((
                    self.labels.tokens.clone(),
                    &icons::LOCK_SIMPLE,
                    false,
                    TxHandler::from_erased(move |mut s, _tx| {
                        let state = lens(s.reborrow());
                        state.create_form.error = None;
                        state.create_form.pending = false;
                        let mut next = location.clone();
                        next.tab = Tab::Tokens;
                        state.navigate(Some(Location::Repo(next)));
                    }),
                ));
            }
            if self.options.can_fork {
                let lens = Rc::clone(&lens);
                let repo = repo.clone();
                items.push((
                    self.labels.fork.clone(),
                    &icons::GIT_FORK,
                    false,
                    TxHandler::from_erased(move |mut s, _tx| {
                        let state = lens(s.reborrow());
                        open_fork(state, MENU_OWNER, &repo);
                    }),
                ));
            }
            if self.options.can_delete {
                let lens = Rc::clone(&lens);
                items.push((
                    self.labels.delete.clone(),
                    &icons::TRASH,
                    true,
                    TxHandler::from_erased(move |mut s, _tx| {
                        let state = lens(s.reborrow());
                        open_delete(state, MENU_OWNER);
                    }),
                ));
            }
            {
                let lens = Rc::clone(&lens);
                trigger_button = trigger_button.on_press(TxHandler::from_erased(move |mut s, _tx| {
                    let state = lens(s.reborrow());
                    state.create_form.error = None;
                    state.create_form.pending = false;
                    state.repo_dialog = if state.repo_dialog == Some(RepoDialog::Actions) {
                        None
                    } else {
                        Some(RepoDialog::Actions)
                    };
                }));
            }
            let trigger = trigger_button.build(k).press_on_return();
            repo_menu(
                "artifacts-repo-menu",
                self.labels.repository_actions.clone(),
                menu_open,
                items,
                trigger,
                Some(close),
                k,
                layer,
            )
        };

        if has_clone {
            clone_sheet_if_open(
                self.ui,
                self.state,
                self.data,
                self.options,
                self.labels,
                &lens,
                self.create_token.as_ref(),
                MENU_OWNER,
                &repo,
                Some(MENU_TRIGGER_KEY),
                self.viewport,
                k,
                layer,
            );
        }
        if self.options.can_fork {
            fork_dialog_if_open(
                self.ui,
                self.state,
                self.options,
                self.labels,
                &lens,
                self.fork.as_ref(),
                MENU_OWNER,
                &repo,
                Some(MENU_TRIGGER_KEY),
                self.viewport,
                k,
                layer,
            );
        }
        if self.options.can_delete {
            delete_dialog_if_open(
                self.ui,
                self.state,
                self.options,
                self.labels,
                &lens,
                self.delete.as_ref(),
                MENU_OWNER,
                &repo,
                Some(MENU_TRIGGER_KEY),
                self.viewport,
                k,
                layer,
            );
        }
        trigger
    }
}

/// Clone, in a popover without an arrow (a sheet in compact layouts): a primary
/// "Copy clone command" button that mints a token lazily on click, followed by
/// the Git URL row.
pub struct ArtifactsCloneButton<'a> {
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    width: f32,
    viewport: (f32, f32),
    lens: Option<StateLens>,
    variant: ButtonVariant,
    size: Size,
    label: Option<String>,
    compact_on_phone: bool,
    create_token: Option<CreateTokenHandler>,
}

impl<'a> ArtifactsCloneButton<'a> {
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
    ) -> ArtifactsCloneButton<'a> {
        ArtifactsCloneButton {
            ui,
            state,
            data,
            options,
            labels,
            width: 1024.0,
            viewport: (1024.0, 768.0),
            lens: None,
            variant: ButtonVariant::Primary,
            size: Size::Sm,
            label: None,
            compact_on_phone: false,
            create_token: None,
        }
    }

    /// The width of the artifacts block, for the compact layout.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The window size, for dialogs and sheets.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Below 640 points, shows an icon-only button with the label for screen readers.
    pub fn compact_on_phone(mut self) -> Self {
        self.compact_on_phone = true;
        self
    }

    /// Where the block's state lives in your app state.
    pub fn access<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut ArtifactsState + 'static,
    ) -> Self {
        self.lens = Some(state_lens(access));
        self
    }

    /// An erased lens to the block's state, when the app state is not known here.
    pub fn state_lens(mut self, lens: StateLens) -> Self {
        self.lens = Some(lens);
        self
    }

    /// Mints a token when someone copies the clone command.
    pub fn on_create_token<S: 'static>(
        mut self,
        f: impl Fn(&mut S, TokenScope, &RepoTarget) -> Result<NewToken, ArtifactsError> + 'static,
    ) -> Self {
        self.create_token = Some(create_token_handler(f));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(location) = self.state.repo_location() else {
            return el();
        };
        if !self.options.can_clone {
            return el();
        }
        if let Some(repo) = &self.data.repo.data {
            if https_remote(repo.remote.as_deref()).is_none() {
                return el();
            }
        }
        let Some(lens) = self.lens.clone() else {
            return el();
        };
        let compact = self.width < 640.0;
        let repo_name = location.repo.clone();
        let text = self.label.clone().unwrap_or_else(|| self.labels.clone.clone());
        let empty_repo = is_empty_repo(self.state, self.data);

        if empty_repo {
            let mut button = Button::new(text)
                .primary()
                .size(self.size)
                .icon(&icons::TERMINAL)
                .key(CLONE_TRIGGER_KEY);
            {
                let lens = Rc::clone(&lens);
                button = button.on_press(TxHandler::from_erased(move |mut s, _tx| {
                    let state = lens(s.reborrow());
                    open_clone_sheet(state, CLONE_BUTTON_OWNER);
                }));
            }
            let trigger = button.build(k);
            clone_sheet_if_open(
                self.ui,
                self.state,
                self.data,
                self.options,
                self.labels,
                &lens,
                self.create_token.as_ref(),
                CLONE_BUTTON_OWNER,
                &repo_name,
                Some(CLONE_TRIGGER_KEY),
                self.viewport,
                k,
                layer,
            );
            return trigger;
        }

        let icon_only = self.compact_on_phone && compact;
        let disabled = self.data.repo.data.is_none();
        let mut button = if icon_only {
            Button::icon_only(&icons::TERMINAL, text.clone())
                .variant(self.variant)
                .size(Size::Lg)
                .icon_size(20.0)
                .with(|e| e.radius(6.0))
        } else {
            let mut button = Button::new(text.clone())
                .variant(self.variant)
                .size(self.size)
                .icon(&icons::TERMINAL);
            if self.size == Size::Sm || self.size == Size::Xs {
                button = button.with(|e| e.gap(6.0));
            }
            button
        };
        button = button.disabled(disabled).key(CLONE_TRIGGER_KEY);
        if !disabled {
            let lens = Rc::clone(&lens);
            button = button.on_press(TxHandler::from_erased(move |mut s, _tx| {
                let state = lens(s.reborrow());
                state.create_form.error = None;
                state.create_form.pending = false;
                if compact {
                    open_clone_sheet(state, CLONE_BUTTON_OWNER);
                } else {
                    state.clone_open = !state.clone_open;
                }
            }));
        }
        let trigger = button.build(k);

        if compact {
            clone_sheet_if_open(
                self.ui,
                self.state,
                self.data,
                self.options,
                self.labels,
                &lens,
                self.create_token.as_ref(),
                CLONE_BUTTON_OWNER,
                &repo_name,
                Some(CLONE_TRIGGER_KEY),
                self.viewport,
                k,
                layer,
            );
            return trigger;
        }

        let popover_open = self.state.clone_open;
        let close = {
            let lens = Rc::clone(&lens);
            TxHandler::from_erased(move |mut s, _tx| {
                let state = lens(s.reborrow());
                state.clone_open = false;
                state.create_form.error = None;
                state.create_form.pending = false;
            })
        };
        let mut pop = headless::Popover::new(CLONE_POPOVER_KEY)
            .open(popover_open)
            .label(self.labels.clone_title(&repo_name))
            .trigger(trigger)
            .floating(FloatingPlacement::new(Placement::BottomEnd).gap(6.0).fit(false))
            .on_close_handler(close);
        if popover_open {
            let panel_width = 352.0_f32.min((self.viewport.0 - 32.0).max(0.0));
            let title = self.labels.clone_title(&repo_name);
            let description = self
                .labels
                .clone_description(clone_scope(self.options.allow_write_tokens));
            let mut panel = col()
                .key("clone-popover")
                .w(panel_width)
                .gap(12.0)
                .padding(16.0)
                .radius(8.0)
                .fill(k.base)
                .child(
                    col()
                        .key("clone-head")
                        .gap(2.0)
                        .child(say(title.clone(), weight(SM.lh(20.0), 600.0), k.text_default).key("clone-title"))
                        .child(say(description, XS, k.text_subtle).wrap().key("clone-desc")),
                );
            for child in clone_body(
                self.ui,
                self.state,
                self.data,
                self.options,
                self.labels,
                &lens,
                self.create_token.as_ref(),
                &repo_name,
                Size::Base,
                k,
            ) {
                panel = panel.child(child);
            }
            let panel = ringed(panel, 1.0, k.line, SHADOW_MD);
            let curve = Curve::tween(0.15, EASE);
            let panel = panel
                .transition(Transition::scale(0.9).combined(Transition::opacity()))
                .transition_motion(curve, curve);
            pop = pop.content(panel);
        }
        pop.build(layer)
    }
}

/// How wide a layer dialog is on desktop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DialogWidth {
    Sm,
    Base,
}

/// A layer dialog's parts. Shared by the actions and the token sheet.
pub(super) struct DialogSpec<'a> {
    pub key: &'a str,
    pub title: String,
    pub description: Option<String>,
    pub body: El,
    pub primary: Option<El>,
    pub dismiss: Option<String>,
    pub close_label: String,
    pub alert: bool,
    pub dismiss_disabled: bool,
    pub width: DialogWidth,
    pub trigger: Option<String>,
    pub on_close: Option<TxHandler>,
}

/// A full-width divider between sections of a dialog body.
pub(super) fn dialog_separator(k: &Theme, desktop: bool) -> El {
    el().h(1.0)
        .my(16.0)
        .mx(if desktop { -18.0 } else { -16.0 })
        .fill(k.hairline)
        .role("separator")
}

/// A raised page in a tinted frame, centred on desktop and a bottom sheet on phones.
pub(super) fn layer_dialog(spec: DialogSpec<'_>, viewport: (f32, f32), k: &Theme, layer: &mut Vec<El>) {
    let (vw, vh) = viewport;
    let desktop = vw >= 640.0;
    let px = if desktop { 18.0 } else { 16.0 };
    let close = spec.on_close;
    let mut words = col().key(format!("{}-title", spec.key)).grow(1.0).shrink().child(
        say(spec.title.clone(), weight(MD, 500.0), k.text_default)
            .wrap()
            .wrap_anywhere()
            .role("heading")
            .level(2),
    );
    if let Some(desc) = &spec.description {
        words = words.child(col().w_full().pt(4.0).child(say(desc.clone(), BASE, k.text_subtle).wrap()));
    }
    let mut head = row()
        .w_full()
        .shrink()
        .items_start()
        .justify_between()
        .gap(16.0)
        .px(px)
        .py(16.0)
        .corners([8.0, 8.0, 0.0, 0.0])
        .fill(k.base)
        .child(words);
    if spec.primary.is_none() {
        let mut b = Button::icon_only(&icons::X, spec.close_label.clone())
            .ghost()
            .icon_size(if desktop { 15.0 } else { 18.0 })
            .disabled(spec.dismiss_disabled);
        if let Some(close) = &close {
            b = b.on_press(close.clone());
        }
        b = if desktop {
            b.size(Size::Sm).with(|e| e.radius(8.0).mt(-6.0).mr(-6.0))
        } else {
            b.size(Size::Lg).with(|e| e.mt(-8.0).mb(-8.0).mr(-8.0))
        };
        head = head.child(b.build(k));
    }
    let content = col()
        .key(format!("{}-body", spec.key))
        .w_full()
        .pt(2.0)
        .px(px)
        .pb(if desktop { 18.0 } else { 16.0 })
        .child(spec.body);
    let scroller = col()
        .w_full()
        .shrink()
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(content);
    let mut page = ringed(
        col()
            .w_full()
            .shrink()
            .min_h(0.0)
            .radius(8.0)
            .clip_rounded(8.0)
            .fill(k.base)
            .child(head)
            .child(scroller),
        1.0,
        k.fill,
        &[],
    );
    let mut card_actions = None;
    if let Some(primary) = spec.primary {
        let dismiss_label = spec
            .dismiss
            .clone()
            .unwrap_or_else(|| if spec.alert { "Cancel".into() } else { "Close".into() });
        let mut dismiss = Button::new(dismiss_label).disabled(spec.dismiss_disabled);
        if let Some(close) = &close {
            dismiss = dismiss.on_press(close.clone());
        }
        let hover = fade(k.fill, 0.5);
        dismiss = if desktop { dismiss.ghost().with(move |e| e.hover_fill(hover)) } else { dismiss };
        let actions = row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .child(dismiss.build(k))
            .child(primary);
        if desktop {
            card_actions = Some(actions.shrink().pt(7.0));
        } else {
            let footer = actions
                .shrink()
                .px(16.0)
                .py(16.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], k.hairline)
                .border_layout();
            page = page.child(footer);
        }
    }
    let cap_h = if desktop { (vh - 48.0).max(0.0) } else { vh * 0.85 };
    let max_w = match spec.width {
        DialogWidth::Sm => 448.0,
        DialogWidth::Base => 576.0,
    };
    let mut card = col()
        .key(format!("{}-card", spec.key))
        .w_full()
        .max_w(if desktop { max_w } else { vw })
        .shrink()
        .min_h(0.0)
        .max_h(cap_h)
        .padding(6.0)
        .fill(k.elevated);
    if desktop {
        card = ringed(card.radius(12.0), 1.0, k.line, SHADOW_DIALOG);
    } else {
        card = card
            .radius(0.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], k.hairline)
            .border_layout()
            .box_shadow(SHADOW_XS[0]);
    }
    if !desktop && !spec.alert {
        let handle = row()
            .w_full()
            .shrink()
            .justify_center()
            .pt(6.0)
            .pb(12.0)
            .child(el().size(40.0, 4.0).radius(2.0).fill(k.fill).a11y_hidden());
        card = card.child(handle);
    }
    card = card.child(page);
    if let Some(actions) = card_actions {
        card = card.child(actions);
    }
    let mut dialog = headless::Dialog::new(spec.key.to_owned())
        .label(spec.title.clone())
        .open(true);
    if spec.alert {
        dialog = dialog.role("alertdialog").click_outside(false);
    }
    if spec.dismiss_disabled {
        dialog = dialog.close_disabled(true);
    }
    if let Some(desc) = spec.description {
        dialog = dialog.description(desc);
    }
    if let Some(trigger) = spec.trigger {
        dialog = dialog.focus_return(trigger);
    }
    if let Some(close) = close {
        dialog = dialog.on_close_handler(close);
    }
    let place = if desktop {
        col().w_full().h_full().items_center().px(16.0).justify_center().py(24.0)
    } else {
        col().w_full().h_full().items_center().justify_end()
    };
    let drawer = Easing::cubic(0.32, 0.72, 0.0, 1.0);
    let enter = Curve::tween(if desktop { 0.2 } else { 0.45 }, drawer);
    let exit = Curve::tween(if desktop { 0.2 } else { 0.4 }, drawer);
    let from = if desktop {
        Transition::offset(0.0, 8.0).combined(Transition::opacity())
    } else {
        Transition::move_edge(Edge::Bottom).fade_last(0.001)
    };
    let scrim = el()
        .fill(k.recessed.alpha(0.8))
        .animated_changes()
        .transition(Transition::opacity())
        .transition_motion(enter, exit)
        .enter_in_instant();
    dialog
        .content(
            card.animated_changes()
                .transition(from)
                .transition_motion(enter, exit)
                .enter_in_instant(),
        )
        .scrim(scrim)
        .layer_box(place)
        .build(layer);
}

#[expect(clippy::too_many_arguments, reason = "the dialog reads the block's inputs")]
fn fork_dialog_if_open(
    ui: &Ui,
    state: &ArtifactsState,
    options: &ArtifactsOptions,
    labels: &Labels,
    lens: &StateLens,
    fork: Option<&ForkHandler>,
    owner: &str,
    source: &str,
    trigger: Option<&str>,
    viewport: (f32, f32),
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let open = state.repo_dialog == Some(RepoDialog::Fork) && state.create_form.description.text == owner;
    if !open {
        return;
    }
    fork_dialog(ui, state, options, labels, lens, fork.cloned(), source, trigger, viewport, k, layer);
}

#[expect(clippy::too_many_arguments, reason = "the dialog reads the block's inputs")]
fn fork_dialog(
    ui: &Ui,
    state: &ArtifactsState,
    options: &ArtifactsOptions,
    labels: &Labels,
    lens: &StateLens,
    fork: Option<ForkHandler>,
    source: &str,
    trigger: Option<&str>,
    viewport: (f32, f32),
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let suggestion = fork_suggestion(source);
    let name = state.create_form.name.text.clone();
    let trimmed = name.trim().to_owned();
    let valid = valid_name(&trimmed);
    let pending = state.create_form.pending;
    let name_error = (!trimmed.is_empty() && !valid).then(|| labels.name_rule.clone());
    let error = state.create_form.error.clone();
    let target = target_for(state, source, Some(options));
    let new_namespace = if options.namespaces.len() == 1 {
        None
    } else {
        state
            .repo_location()
            .and_then(|location| location.namespace.clone())
            .or_else(|| options.namespaces.first().cloned())
    };

    let close = close_dialog_handler(lens, &ui.lens, RepoDialog::Fork, Some(suggestion.clone()), None);
    let edit = rune::EditLens::from_erased({
        let lens = Rc::clone(lens);
        move |s| &mut lens(s).create_form.name
    });
    let submit = {
        let lens = Rc::clone(lens);
        let labels = labels.clone();
        let suggestion = suggestion.clone();
        let target = target.clone();
        let new_namespace = new_namespace.clone();
        let handler = fork.clone();
        TxHandler::from_erased(move |mut s, _tx| {
            let (current, pending) = {
                let st = lens(s.reborrow());
                (st.create_form.name.text.trim().to_owned(), st.create_form.pending)
            };
            if !valid_name(&current) || pending {
                return;
            }
            let Some(handler) = handler.as_ref() else {
                return;
            };
            match handler(s.reborrow(), &current, &target) {
                Ok(repo) => {
                    let state = lens(s.reborrow());
                    state.create_form.name = TextEdit::new(suggestion.clone());
                    state.create_form.error = None;
                    state.create_form.pending = false;
                    state.create_form.description = TextEdit::default();
                    state.navigate(Some(Location::Repo(RepoLocation {
                        namespace: new_namespace.clone(),
                        repo: repo.name,
                        ..RepoLocation::default()
                    })));
                }
                Err(error) => {
                    let state = lens(s.reborrow());
                    state.create_form.error = Some(
                        error
                            .quota_message()
                            .unwrap_or_else(|| labels.something_went_wrong.clone()),
                    );
                    state.create_form.pending = false;
                }
            }
        })
    };
    let edit_for_input = edit.clone();
    let submit_for_input = submit.clone();
    let input = Input::new(&state.create_form.name)
        .label(labels.fork_name.clone())
        .disabled(pending)
        .invalid(name_error.is_some())
        .with(move |e| e.on_edit_handler(edit_for_input).on_submit_handler(submit_for_input))
        .build(k);
    let field = Field::new(labels.fork_name.clone(), input).error(name_error).build(k);
    let mut body = col().w_full().gap(16.0).child(field);
    if let Some(error) = error {
        body = body.child(
            Banner::new(labels.fork_failed.clone())
                .description(error)
                .variant(BannerVariant::Error)
                .build(k),
        );
    }
    let primary = Button::new(labels.fork_repository.clone())
        .primary()
        .loading(pending)
        .disabled(!valid || pending)
        .on_press(submit)
        .build(k);
    layer_dialog(
        DialogSpec {
            key: FORK_DIALOG_KEY,
            title: labels.fork_title(source),
            description: None,
            body,
            primary: Some(primary),
            dismiss: Some(labels.cancel.clone()),
            close_label: labels.close.clone(),
            alert: false,
            dismiss_disabled: pending,
            width: DialogWidth::Sm,
            trigger: trigger.map(str::to_owned),
            on_close: Some(close),
        },
        viewport,
        k,
        layer,
    );
}

#[expect(clippy::too_many_arguments, reason = "the dialog reads the block's inputs")]
fn delete_dialog_if_open(
    ui: &Ui,
    state: &ArtifactsState,
    options: &ArtifactsOptions,
    labels: &Labels,
    lens: &StateLens,
    delete: Option<&DeleteHandler>,
    owner: &str,
    name: &str,
    trigger: Option<&str>,
    viewport: (f32, f32),
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let open = state.repo_dialog == Some(RepoDialog::Delete) && state.create_form.description.text == owner;
    if !open {
        return;
    }
    delete_dialog(ui, state, options, labels, lens, delete.cloned(), name, trigger, viewport, k, layer);
}

#[expect(clippy::too_many_arguments, reason = "the dialog reads the block's inputs")]
fn delete_dialog(
    ui: &Ui,
    state: &ArtifactsState,
    options: &ArtifactsOptions,
    labels: &Labels,
    lens: &StateLens,
    delete: Option<DeleteHandler>,
    name: &str,
    trigger: Option<&str>,
    viewport: (f32, f32),
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let confirmation = state.create_form.name.text.clone();
    let pending = state.create_form.pending;
    let confirmed = confirmation == name && !name.is_empty();
    let error = state.create_form.error.clone();
    let target = target_for(state, name, Some(options));
    let copy_key = format!("artifacts-delete-copy-{name}");
    let copied = is_copied(ui, &copy_key);

    let close = close_dialog_handler(lens, &ui.lens, RepoDialog::Delete, None, Some(copy_key.clone()));
    let edit = rune::EditLens::from_erased({
        let lens = Rc::clone(lens);
        move |s| &mut lens(s).create_form.name
    });
    let copy = {
        let ui_lens = Rc::clone(&ui.lens);
        let text = name.to_owned();
        let key = copy_key.clone();
        TxHandler::from_erased(move |mut s, tx| {
            let ui = ui_lens(s.reborrow());
            copy_text(ui, &key, &text, tx);
        })
    };
    let submit = {
        let lens = Rc::clone(lens);
        let ui_lens = Rc::clone(&ui.lens);
        let labels = labels.clone();
        let name = name.to_owned();
        let target = target.clone();
        let handler = delete.clone();
        let copy_key = copy_key.clone();
        TxHandler::from_erased(move |mut s, _tx| {
            let (typed, pending) = {
                let st = lens(s.reborrow());
                (st.create_form.name.text.clone(), st.create_form.pending)
            };
            if typed != name || name.is_empty() || pending {
                return;
            }
            let Some(handler) = handler.as_ref() else {
                return;
            };
            match handler(s.reborrow(), &name, &target) {
                Ok(()) => {
                    {
                        let state = lens(s.reborrow());
                        state.create_form.name = TextEdit::default();
                        state.create_form.error = None;
                        state.create_form.pending = false;
                        state.create_form.description = TextEdit::default();
                        state.navigate(None);
                    }
                    clear_copied(ui_lens(s.reborrow()), &copy_key);
                }
                Err(error) => {
                    let state = lens(s.reborrow());
                    state.create_form.error = Some(
                        error
                            .quota_message()
                            .unwrap_or_else(|| labels.something_went_wrong.clone()),
                    );
                    state.create_form.pending = false;
                }
            }
        })
    };
    let mut copy_row = still(row())
        .w_full()
        .min_w(0.0)
        .items_start()
        .gap(8.0)
        .radius(6.0)
        .fill(k.tint)
        .hover_fill(k.fill)
        .px(8.0)
        .py(8.0)
        .child(say(name.to_owned(), MONO, k.text_default).wrap_anywhere().grow(1.0).shrink());
    if copied {
        copy_row = copy_row.child(glyph(&icons::CHECK_BOLD, 16.0, k.text_default).mt(2.0).shrink());
    } else {
        copy_row = copy_row.child(glyph(&icons::COPY, 16.0, k.text_subtle).mt(2.0).shrink());
    }
    let copy_button = {
        let button = headless::Button::new(focus_ring(copy_row, k))
            .label(labels.copy_to_clipboard(name))
            .disabled(pending);
        if pending { button.build() } else { button.on_press(copy).build() }
    };
    let edit_for_input = edit.clone();
    let submit_for_input = submit.clone();
    let input = Input::new(&state.create_form.name)
        .label(labels.delete_confirm_label.clone())
        .disabled(pending)
        .with(move |e| e.on_edit_handler(edit_for_input).on_submit_handler(submit_for_input))
        .build(k);
    let field = Field::new(labels.delete_confirm_label.clone(), input).build(k);
    let mut body = col().w_full().min_w(0.0).gap(12.0);
    if let Some(error) = error {
        body = body.child(
            Banner::new(labels.delete_failed.clone())
                .description(error)
                .variant(BannerVariant::Error)
                .icon(&icons::WARNING_CIRCLE)
                .build(k),
        );
    }
    body = body.child(copy_button).child(field);
    let primary = Button::new(labels.delete_repository.clone())
        .destructive()
        .disabled(!confirmed || pending)
        .loading(pending)
        .on_press(submit)
        .build(k);
    layer_dialog(
        DialogSpec {
            key: DELETE_DIALOG_KEY,
            title: labels.delete_repository.clone(),
            description: Some(labels.delete_description.clone()),
            body,
            primary: Some(primary),
            dismiss: Some(labels.cancel.clone()),
            close_label: labels.close.clone(),
            alert: true,
            dismiss_disabled: pending,
            width: DialogWidth::Sm,
            trigger: trigger.map(str::to_owned),
            on_close: Some(close),
        },
        viewport,
        k,
        layer,
    );
}

#[expect(clippy::too_many_arguments, reason = "the sheet reads the block's inputs")]
fn clone_sheet_if_open(
    ui: &Ui,
    state: &ArtifactsState,
    data: &ArtifactsData,
    options: &ArtifactsOptions,
    labels: &Labels,
    lens: &StateLens,
    create_token: Option<&CreateTokenHandler>,
    owner: &str,
    repo_name: &str,
    trigger: Option<&str>,
    viewport: (f32, f32),
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let open = state.repo_dialog == Some(RepoDialog::Clone) && state.create_form.description.text == owner;
    if !open {
        return;
    }
    let close = close_dialog_handler(lens, &ui.lens, RepoDialog::Clone, None, None);
    let body = col()
        .w_full()
        .gap(14.0)
        .children(clone_body(
            ui,
            state,
            data,
            options,
            labels,
            lens,
            create_token,
            repo_name,
            Size::Lg,
            k,
        ));
    layer_dialog(
        DialogSpec {
            key: CLONE_SHEET_KEY,
            title: labels.clone_title(repo_name),
            description: Some(labels.clone_description(clone_scope(options.allow_write_tokens))),
            body,
            primary: None,
            dismiss: None,
            close_label: labels.close.clone(),
            alert: false,
            dismiss_disabled: false,
            width: DialogWidth::Base,
            trigger: trigger.map(str::to_owned),
            on_close: Some(close),
        },
        viewport,
        k,
        layer,
    );
}

#[expect(clippy::too_many_arguments, reason = "the panel reads the block's inputs")]
fn clone_body(
    ui: &Ui,
    state: &ArtifactsState,
    data: &ArtifactsData,
    options: &ArtifactsOptions,
    labels: &Labels,
    lens: &StateLens,
    create_token: Option<&CreateTokenHandler>,
    repo_name: &str,
    size: Size,
    k: &Theme,
) -> Vec<El> {
    let Some(repo) = data.repo.data.as_ref() else {
        if let Some(error) = &data.repo.error {
            let retry = {
                let lens = Rc::clone(lens);
                TxHandler::from_erased(move |mut s, _tx| {
                    lens(s.reborrow()).refresh();
                })
            };
            return vec![ArtifactsErrorState::new()
                .title(labels.load_repositories_failed.clone())
                .error(error)
                .on_retry(retry)
                .labels(labels)
                .build(k)];
        }
        return vec![Loader::new().build(k)];
    };
    let Some(remote) = https_remote(repo.remote.as_deref()) else {
        return vec![ArtifactsEmpty::new(labels.no_remote.clone())
            .icon(glyph(&icons::WARNING, 32.0, k.text_default))
            .description(labels.no_remote_description.clone())
            .build(k)];
    };
    let token_error = state.create_form.error.clone();
    let pending = state.create_form.pending;
    let copied_time = ui
        .copied
        .as_ref()
        .and_then(|(key, _)| key.strip_prefix(CLONE_COPIED_PREFIX).map(str::to_owned));
    let scope = clone_scope(options.allow_write_tokens);
    let target = target_for(state, repo_name, Some(options));

    let copy = {
        let lens = Rc::clone(lens);
        let ui_lens = Rc::clone(&ui.lens);
        let labels = labels.clone();
        let repo = repo.clone();
        let remote = remote.clone();
        let target = target.clone();
        let handler = create_token.cloned();
        TxHandler::from_erased(move |mut s, tx| {
            if lens(s.reborrow()).create_form.pending {
                return;
            }
            let Some(handler) = handler.as_ref() else {
                return;
            };
            lens(s.reborrow()).create_form.error = None;
            let created = match handler(s.reborrow(), scope, &target) {
                Ok(token) => token,
                Err(error) => {
                    lens(s.reborrow()).create_form.error = Some(
                        error
                            .quota_message()
                            .unwrap_or_else(|| labels.token_failed.clone()),
                    );
                    clear_clone_copied(ui_lens(s.reborrow()));
                    return;
                }
            };
            let now = now_millis();
            let expires = created.expires_at.millis();
            if created.scope != scope || expires.is_none_or(|ms| ms <= now) {
                lens(s.reborrow()).create_form.error = Some(labels.token_failed.clone());
                clear_clone_copied(ui_lens(s.reborrow()));
                return;
            }
            let input = CloneInput {
                repo: repo.clone(),
                remote: remote.clone(),
                namespace: (!target.namespace.is_empty()).then(|| target.namespace.clone()),
                token: Some(created.clone()),
            };
            let Some(commands) = default_clone_commands(&input) else {
                lens(s.reborrow()).create_form.error = Some(labels.token_failed.clone());
                clear_clone_copied(ui_lens(s.reborrow()));
                return;
            };
            tx.copy(&commands.git);
            let time = super::tokens::short_time(expires.unwrap_or(now));
            let due = tx.clock() + CLONE_COPIED_RESET_SECS;
            {
                let ui = ui_lens(s.reborrow());
                ui.copied = Some((format!("{CLONE_COPIED_PREFIX}{time}"), due));
            }
            tx.wake_at(due);
        })
    };
    let label = if token_error.is_some() {
        labels.try_again.clone()
    } else {
        labels.copy_clone_command.clone()
    };
    let icon: &Icon = if token_error.is_some() {
        &icons::ARROWS_CLOCKWISE
    } else {
        &icons::COPY
    };
    let opacity = if copied_time.is_some() { 0.0 } else { 1.0 };
    let curve = Curve::tween(0.15, EASE);
    let button = Button::new(label)
        .primary()
        .size(size)
        .loading(pending)
        .icon(icon)
        .key("clone-copy-button")
        .on_press(copy)
        .with(move |e| e.w_full().opacity(opacity).opacity_motion(curve).animated_changes())
        .build(k);
    let mut wrapper = el().key("clone-button-wrap").w_full().shrink().child(button);
    if let Some(time) = copied_time {
        let text = labels.copied_until(&time);
        wrapper = wrapper.child(
            row()
                .key("clone-copied")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .items_center()
                .justify_center()
                .gap(6.0)
                .radius(8.0)
                .border(1.0, fade(k.success, 0.3))
                .border_layout()
                .fill(k.success_tint)
                .px(12.0)
                .inert()
                .live_region(LiveRegion::Polite)
                .child(glyph(&icons::CHECK, 16.0, k.text_success))
                .child(say(text, weight(SM, 500.0), k.text_success)),
        );
    }
    let mut out = vec![wrapper];
    if let Some(error) = token_error {
        out.push(small_error_banner(error, k));
    }
    let url_key = format!("artifacts-clone-url-{}/{}", target.namespace, repo.name);
    out.push(
        col()
            .key("clone-url-block")
            .w_full()
            .gap(6.0)
            .child(say(labels.git_url.clone(), weight(XS, 500.0), k.text_subtle).key("clone-url-label"))
            .child(clone_url_row(
                ui,
                url_key,
                remote,
                size,
                labels.copy_row(&labels.git_url),
                k,
            )),
    );
    out
}

#[expect(clippy::too_many_arguments, reason = "the sheet reads the block's inputs")]
fn repo_action_rows(
    ui: &Ui,
    state: &ArtifactsState,
    data: &ArtifactsData,
    options: &ArtifactsOptions,
    labels: &Labels,
    lens: &StateLens,
    repo: &str,
    git_ref: &str,
    namespace: Option<&str>,
    displayed: Option<&FileData>,
    row_width: f32,
    k: &Theme,
) -> El {
    let desktop = false;
    let empty_repo = is_empty_repo(state, data);
    let can_clone = !empty_repo && can_clone(options, data);
    let mut groups: Vec<El> = Vec::new();

    if can_clone || options.can_fork || options.has_tokens {
        let mut list = col().role("list").w_full();
        if can_clone {
            let lens = Rc::clone(lens);
            list = list.child(
                SheetAction::new(&icons::TERMINAL, labels.clone.clone())
                    .width(row_width)
                    .disabled(data.repo.data.is_none())
                    .press(TxHandler::from_erased(move |mut s, _tx| {
                        let state = lens(s.reborrow());
                        open_clone_sheet(state, MENU_OWNER);
                    }))
                    .build(k),
            );
        }
        if options.can_fork {
            let lens = Rc::clone(lens);
            let repo = repo.to_owned();
            list = list.child(
                SheetAction::new(&icons::GIT_FORK, labels.fork.clone())
                    .width(row_width)
                    .press(TxHandler::from_erased(move |mut s, _tx| {
                        let state = lens(s.reborrow());
                        open_fork(state, MENU_OWNER, &repo);
                    }))
                    .build(k),
            );
        }
        if options.has_tokens {
            let lens = Rc::clone(lens);
            let repo = repo.to_owned();
            let git_ref = git_ref.to_owned();
            let namespace = namespace.map(str::to_owned);
            list = list.child(
                SheetAction::new(&icons::LOCK_SIMPLE, labels.tokens.clone())
                    .width(row_width)
                    .press(TxHandler::from_erased(move |mut s, _tx| {
                        let state = lens(s.reborrow());
                        state.create_form.error = None;
                        state.create_form.pending = false;
                        state.repo_dialog = None;
                        state.navigate(Some(Location::Repo(RepoLocation {
                            namespace: namespace.clone(),
                            repo: repo.clone(),
                            git_ref: git_ref.clone(),
                            tab: Tab::Tokens,
                            ..RepoLocation::default()
                        })));
                    }))
                    .build(k),
            );
        }
        groups.push(list);
    }

    if let Some(file) = displayed {
        let mut list = col().role("list").w_full().min_w(0.0);
        let info = col()
            .min_w(0.0)
            .gap(2.0)
            .py(4.0)
            .child(
                ArtifactsFileLabel::new(base_name(&file.path))
                    .style(weight(XS, 500.0))
                    .color(k.text_subtle)
                    .build(k),
            )
            .child(say(file_details(file, labels), XS, k.text_subtle));
        list = list.child(el().role("listitem").child(info));
        if !file.is_binary {
            let plain = state.repo_location().is_some_and(|location| location.plain);
            let (label, icon, next_plain) = if plain {
                (labels.show_preview.clone(), &icons::EYE, false)
            } else {
                (labels.show_code.clone(), &icons::CODE, true)
            };
            let lens = Rc::clone(lens);
            let repo = repo.to_owned();
            let git_ref = git_ref.to_owned();
            let namespace = namespace.map(str::to_owned);
            let path = file.path.clone();
            list = list.child(
                SheetAction::new(icon, label)
                    .width(row_width)
                    .press(TxHandler::from_erased(move |mut s, _tx| {
                        let state = lens(s.reborrow());
                        state.create_form.error = None;
                        state.create_form.pending = false;
                        state.repo_dialog = None;
                        state.navigate(Some(Location::Repo(RepoLocation {
                            namespace: namespace.clone(),
                            repo: repo.clone(),
                            git_ref: git_ref.clone(),
                            file: Some(path.clone()),
                            plain: next_plain,
                            ..RepoLocation::default()
                        })));
                    }))
                    .build(k),
            );
        }
        let copy_key = format!("artifacts-copy-path-{}/{}", namespace.unwrap_or_default(), repo);
        let copied = is_copied(ui, &copy_key);
        let (label, icon) = if copied {
            (labels.copied.clone(), &icons::CHECK)
        } else {
            (labels.copy_path.clone(), &icons::COPY)
        };
        let ui_lens = Rc::clone(&ui.lens);
        let path = file.path.clone();
        let key = copy_key.clone();
        list = list.child(
            SheetAction::new(icon, label)
                    .width(row_width)
                .hint(file.path.clone())
                .press(TxHandler::from_erased(move |mut s, tx| {
                    let ui = ui_lens(s.reborrow());
                    copy_text(ui, &key, &path, tx);
                }))
                .build(k),
        );
        groups.push(list);
    }

    if options.can_delete {
        let lens = Rc::clone(lens);
        let list = col().role("list").w_full().child(
            SheetAction::new(&icons::TRASH, labels.delete_repository.clone())
                .width(row_width)
                .danger()
                .press(TxHandler::from_erased(move |mut s, _tx| {
                    let state = lens(s.reborrow());
                    open_delete(state, MENU_OWNER);
                }))
                .build(k),
        );
        groups.push(list);
    }

    let mut body = col().w_full();
    for (index, group) in groups.into_iter().enumerate() {
        let mut section = col().w_full();
        if index > 0 {
            section = section.child(dialog_separator(k, desktop));
        }
        body = body.child(section.child(group));
    }
    body
}

#[expect(clippy::too_many_arguments, reason = "one menu with its items")]
fn repo_menu(
    key: &str,
    label: String,
    open: bool,
    items: Vec<(String, &'static Icon, bool, TxHandler)>,
    trigger: El,
    close: Option<TxHandler>,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let mut pop = headless::Popover::new(key.to_owned())
        .open(open)
        .role("menu")
        .label(label)
        .has_popup(Some(rune::HasPopup::Menu))
        .trigger(trigger)
        .floating(FloatingPlacement::new(Placement::BottomEnd).gap(8.0));
    if let Some(close) = &close {
        pop = pop.on_close_handler(close.clone());
    }
    if open {
        let count = items.len();
        let mut rows = col().w_full().padding(6.0);
        for (at, (text, icon, danger, press)) in items.into_iter().enumerate() {
            let ink = if danger { k.text_danger } else { k.text_default };
            let visual = still(row())
                .items_center()
                .gap(8.0)
                .px(8.0)
                .py(6.0)
                .pl(32.0)
                .unselectable()
                .w_full()
                .radius(6.0)
                .focus_highlight(k.tint)
                .no_focus_ring()
                .child(glyph(icon, 16.0, ink).absolute(8.0, 8.5))
                .child(say(text.clone(), BASE, ink).a11y_hidden().grow(1.0).shrink());
            let item = headless::MenuItem::new(at.to_string(), text)
                .visual(visual)
                .build_menu_item(format!("{key}-item-{at}"), at == 0)
                .position_in_set(at + 1, count)
                .press_on_return();
            let close = close.clone();
            let item = item.on_press(TxHandler::from_erased(move |mut s, tx| {
                if let Some(close) = &close {
                    close.call(s.reborrow(), tx);
                }
                press.call(s, tx);
            }));
            rows = rows.child(item);
        }
        let view = col().w_full().shrink().radius(8.0).scroll(ScrollSpec::default()).child(rows);
        let surface = ringed(col().min_w(144.0).radius(8.0).fill(k.control), 1.0, k.line, SHADOW_LG)
            .focus_group()
            .child(view);
        pop = pop.content(popup_motion(surface, 0.95));
    }
    pop.build(layer)
}

fn clone_url_row(
    ui: &Ui,
    key: String,
    remote: String,
    size: Size,
    copy_label: String,
    k: &Theme,
) -> El {
    let (h, radius, font) = match size {
        Size::Xs | Size::Sm => (26.0, 6.0, XS.mono()),
        Size::Base => (36.0, 8.0, MONO),
        Size::Lg => (40.0, 8.0, MONO),
    };
    let icon_size = if h < 30.0 { 12.0 } else { 14.0 };
    let done = is_copied(ui, &key);
    let slide = Curve::tween(0.2, EASE);
    let face = |icon, shown: bool, away: f32| {
        row()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .offset(0.0, if shown { 0.0 } else { away })
            .offset_motion(slide)
            .animated_changes()
            .opacity(if shown { 1.0 } else { 0.0 })
            .inert()
            .child(glyph(icon, icon_size, k.text_default))
    };
    let (lens, id) = (Rc::clone(&ui.lens), key.clone());
    let value = remote.clone();
    let copy = still(row())
        .key(format!("{key}-copy"))
        .role("button")
        .label(copy_label)
        .live_region(LiveRegion::Polite)
        .focusable(true)
        .press_on_return()
        .w(icon_size + 25.0)
        .h(h)
        .corners([0.0, radius, radius, 0.0])
        .clip_corners([0.0, radius, radius, 0.0])
        .border_sides([0.0, 0.0, 0.0, 1.0], k.line)
        .border_layout()
        .hover_fill(k.tint)
        .focus_ring(2.0, -2.0, k.brand)
        .cursor(Cursor::Pointer)
        .on_press(TxHandler::from_erased(move |mut s, tx| {
            lens(s.reborrow()).copy(&id, &value, tx);
        }))
        .child(face(&icons::CHECK, done, h))
        .child(face(&icons::COPY, !done, -h));
    let words = say(remote, font, k.text_default)
        .key("clone-url-text")
        .truncate()
        .selectable(true)
        .grow(1.0)
        .shrink();
    let e = row().key("clone-url-row").h(h).items_center().radius(radius).fill(k.base);
    ringed(e, 1.0, k.line, &[]).child(words.pl(16.0).pr(8.0)).child(copy).w_full()
}

fn small_error_banner(text: String, k: &Theme) -> El {
    row()
        .key("clone-banner")
        .role("alert")
        .w_full()
        .items_center()
        .gap(8.0)
        .radius(6.0)
        .px(12.0)
        .py(8.0)
        .fill(k.danger_tint)
        .child(row().shrink().items_center().h(17.5).child(glyph(&icons::WARNING_CIRCLE, 16.0, k.text_danger)))
        .child(
            row()
                .min_w(0.0)
                .grow(1.0)
                .shrink()
                .items_center()
                .pt(1.0)
                .child(say(text, SM.lh(17.875), k.text_danger).wrap().key("clone-banner-text")),
        )
}

/// The full width of a sheet row inside a layer dialog of viewport width `viewport`.
pub(super) fn sheet_action_width(viewport: f32) -> f32 {
    if viewport >= 640.0 { 560.0 } else { (viewport - 12.0).max(0.0) }
}

fn clear_clone_copied(ui: &mut Ui) {
    if ui
        .copied
        .as_ref()
        .is_some_and(|(key, _)| key.starts_with(CLONE_COPIED_PREFIX))
    {
        ui.copied = None;
    }
}

fn close_dialog_handler(
    lens: &StateLens,
    ui_lens: &Lens<Ui>,
    dialog: RepoDialog,
    name: Option<String>,
    copy_key: Option<String>,
) -> TxHandler {
    let lens = Rc::clone(lens);
    let ui_lens = Rc::clone(ui_lens);
    TxHandler::from_erased(move |mut s, _tx| {
        {
            let state = lens(s.reborrow());
            state.create_form.name = name.clone().map(|text| TextEdit::new(text)).unwrap_or_default();
            state.create_form.error = None;
            state.create_form.pending = false;
            state.create_form.description = TextEdit::default();
            if state.repo_dialog == Some(dialog) {
                state.repo_dialog = None;
            }
        }
        if let Some(key) = &copy_key {
            clear_copied(ui_lens(s.reborrow()), key);
        }
    })
}

fn open_fork(state: &mut ArtifactsState, owner: &str, source: &str) {
    state.create_form.name = TextEdit::new(fork_suggestion(source));
    state.create_form.error = None;
    state.create_form.pending = false;
    state.create_form.description = TextEdit::new(owner);
    state.repo_dialog = Some(RepoDialog::Fork);
}

fn open_delete(state: &mut ArtifactsState, owner: &str) {
    state.create_form.name = TextEdit::default();
    state.create_form.error = None;
    state.create_form.pending = false;
    state.create_form.description = TextEdit::new(owner);
    state.repo_dialog = Some(RepoDialog::Delete);
}

fn open_clone_sheet(state: &mut ArtifactsState, owner: &str) {
    state.create_form.error = None;
    state.create_form.pending = false;
    state.create_form.description = TextEdit::new(owner);
    state.repo_dialog = Some(RepoDialog::Clone);
}

fn fork_suggestion(source: &str) -> String {
    let keep = NAME_MAX_LENGTH.saturating_sub("-fork".len());
    let stem: String = source.chars().take(keep).collect();
    format!("{stem}-fork")
}

fn is_empty_repo(state: &ArtifactsState, data: &ArtifactsData) -> bool {
    let Some(location) = state.repo_location() else {
        return false;
    };
    let resolved = resolve_location(location);
    resolved.git_ref.is_empty()
        && resolved.path.is_empty()
        && resolved.file.as_deref().is_none_or(str::is_empty)
        && data
            .refs
            .data
            .as_ref()
            .is_some_and(|refs| refs.default_branch.is_none())
}

fn can_clone(options: &ArtifactsOptions, data: &ArtifactsData) -> bool {
    options.can_clone
        && https_remote(data.repo.data.as_ref().and_then(|repo| repo.remote.as_deref())).is_some()
}

fn clone_scope(allow_write_tokens: bool) -> TokenScope {
    if allow_write_tokens { TokenScope::Write } else { TokenScope::Read }
}

fn with_namespace(options: &ArtifactsOptions, namespace: Option<&str>) -> Option<String> {
    if options.namespaces.len() == 1 {
        None
    } else {
        namespace.map(str::to_owned).or_else(|| options.namespaces.first().cloned())
    }
}

fn target_for(state: &ArtifactsState, repo_name: &str, options: Option<&ArtifactsOptions>) -> RepoTarget {
    let namespace = state
        .repo_location()
        .and_then(|location| location.namespace.clone())
        .or_else(|| options.and_then(|options| options.namespaces.first().cloned()))
        .unwrap_or_default();
    RepoTarget { namespace, repo: repo_name.to_owned() }
}

fn displayed_file(state: &ArtifactsState, data: &ArtifactsData) -> Option<FileData> {
    let location = state.repo_location()?;
    if location.tab != Tab::Files {
        return None;
    }
    let resolved = resolve_location(location);
    let path = match resolved.file.as_deref().filter(|file| !file.is_empty()) {
        Some(file) => {
            let open = data.file.data.as_ref()?;
            if repo_path(&open.path) == file {
                file.to_owned()
            } else {
                return None;
            }
        }
        None => {
            let entries = data.tree.data.as_ref()?;
            let readme = find_readme(entries)?;
            join_path(&resolved.path, &readme.name)
        }
    };
    let loaded = data.file.data.as_ref()?;
    let mut file = loaded.clone();
    file.path = path;
    Some(file)
}

fn file_details(file: &FileData, labels: &Labels) -> String {
    let size = file.size.unwrap_or(file.file.contents.len() as u64);
    if file.is_binary {
        format_bytes(size)
    } else {
        let count = file.line_count.unwrap_or_else(|| count_lines(&file.file.contents));
        format!("{} · {}", labels.lines(count), format_bytes(size))
    }
}
