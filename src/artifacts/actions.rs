//! Clone, fork, delete and repository menu controls.
//!
//! The app owns the data and the action callbacks. These parts read
//! [`ArtifactsState`] and [`ArtifactsData`], call the app's actions and show
//! pending and error state from `state.create_form`. The app applies each
//! change to its store and calls `state.refresh()`.

use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, Curve, El, Icon, IconSource, Key, KeyEvent, KeyHandler, LiveRegion, ScrollSpec,
    StateAccess, TextEdit, Tx, TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement};

use super::files::{FileViewKind, can_download, file_view};
use super::labels::Labels;
use super::root::moved_lens;
use super::shared::{
    ArtifactsEmpty, ArtifactsErrorState, ArtifactsFileLabel, clear_copied, closed_dialog, closes_popup, copy_text,
    is_copied, popup_below, sheet_row_classes, tipped,
};
use super::state::{ActionResult, ArtifactsState, RepoDialog, Settle, answer};
use super::types::{
    ArtifactsData, ArtifactsError, ArtifactsOptions, CloneInput, FileData, Location, NewToken, Repo, RepoLocation,
    RepoTarget, Tab, TokenScope,
};
use super::util::{
    NAME_MAX_LENGTH, base_name, count_lines, default_clone_commands, find_readme, format_bytes, https_remote,
    join_path, now_millis, repo_path, resolve_location, valid_name,
};
use crate::base::{EASE, SHADOW_LG, SHADOW_MD, Size, fade, focus_ring, glyph, ringed, say, say_pretty, still};
use crate::dialog::{LayerDialog, LayerDialogAction, LayerDialogSize};
use crate::loader::Loader;
use crate::type_::{BASE, MONO, SM, XS, weight};
use crate::{Banner, BannerVariant, Button, ButtonVariant, Field, Input, Theme, Ui, icons};

/// Reaches [`ArtifactsState`] inside your app state.
pub type StateLens = Lens<ArtifactsState>;

/// Creates a fork from a new name and its source. The app updates its store.
pub type ForkHandler = Rc<dyn for<'a> Fn(StateAccess<'a>, &str, &RepoTarget) -> Result<Option<Repo>, ArtifactsError>>;

/// Deletes a repository. The app updates its store.
pub type DeleteHandler = Rc<dyn for<'a> Fn(StateAccess<'a>, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError>>;

/// Mints a clone token for a repository. The app updates its store.
pub type CreateTokenHandler =
    Rc<dyn for<'a> Fn(StateAccess<'a>, TokenScope, &RepoTarget) -> Result<Option<NewToken>, ArtifactsError>>;

/// Wraps a closure that reaches [`ArtifactsState`] in your state.
pub fn state_lens<S: 'static>(access: impl for<'a> Fn(&'a mut S) -> &'a mut ArtifactsState + 'static) -> StateLens {
    Rc::new(pin(move |s| access(s.downcast::<S>())))
}

fn pin<T>(f: impl for<'a> Fn(StateAccess<'a>) -> &'a mut T) -> impl for<'a> Fn(StateAccess<'a>) -> &'a mut T {
    f
}

fn fork_handler<S: 'static>(
    f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<Repo>, ArtifactsError> + 'static,
) -> ForkHandler {
    Rc::new(move |s, name, target| f(s.downcast::<S>(), name, target))
}

fn delete_handler<S: 'static>(
    f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError> + 'static,
) -> DeleteHandler {
    Rc::new(move |s, name, target| f(s.downcast::<S>(), name, target))
}

fn create_token_handler<S: 'static>(
    f: impl Fn(&mut S, TokenScope, &RepoTarget) -> Result<Option<NewToken>, ArtifactsError> + 'static,
) -> CreateTokenHandler {
    Rc::new(move |s, scope, target| f(s.downcast::<S>(), scope, target))
}

const CLONE_COPIED_RESET_SECS: f64 = 2.5;
const CLONE_COPIED_PREFIX: &str = "artifacts-clone-copied:";

type DownloadHandler = Rc<dyn Fn(StateAccess<'_>, &FileData, &mut Tx)>;

const MENU_OWNER: &str = "repo-menu";
const FORK_BUTTON_OWNER: &str = "fork-button";
const DELETE_BUTTON_OWNER: &str = "delete-button";
const CLONE_BUTTON_OWNER: &str = "clone-button";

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

    /// Runs on press, when the row is enabled.
    pub fn on_press(mut self, press: TxHandler) -> Self {
        self.press = Some(press);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let ink = if self.danger { k.text_danger } else { k.text_default };
        let icon_ink = if self.danger { k.text_danger } else { k.text_subtle };
        let mut words = col().min_w(0.0).grow(1.0).shrink().child(say(self.label.clone(), BASE, ink).truncate());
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
    key: String,
    ui: &'a Ui,
    state: &'a ArtifactsState,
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
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
    ) -> ArtifactsForkButton<'a> {
        ArtifactsForkButton {
            key: "artifacts".into(),
            ui,
            state,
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

    /// The start of its keys. Give each block in a window its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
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
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<Repo>, ArtifactsError> + 'static,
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
        button = button.key(format!("{}-fork-trigger", self.key));
        if let Some(lens) = lens.clone() {
            let source = source.clone();
            button = button.on_press(TxHandler::from_erased(move |mut s, _tx| {
                let state = lens(s.reborrow());
                open_fork(state, FORK_BUTTON_OWNER, &source);
            }));
        }
        let trigger = row().shrink_by(0.0).child(button.build(k));
        if open && let Some(lens) = lens {
            fork_dialog(
                self.ui,
                self.state,
                self.options,
                self.labels,
                &lens,
                self.fork.clone(),
                &source,
                Some(&format!("{}-fork-trigger", self.key)),
                self.viewport,
                k,
                layer,
            );
        } else {
            let key = format!("{}-fork-trigger-fork-dialog", self.key);
            closed_dialog(self.ui, key, self.viewport, k, layer);
        }
        trigger
    }
}

/// Delete, as a button that opens a dialog asking to confirm.
///
/// Shown when the options allow deleting and the block is in a repository.
pub struct ArtifactsDeleteButton<'a> {
    key: String,
    ui: &'a Ui,
    state: &'a ArtifactsState,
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
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
    ) -> ArtifactsDeleteButton<'a> {
        ArtifactsDeleteButton {
            key: "artifacts".into(),
            ui,
            state,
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

    /// The start of its keys. Give each block in a window its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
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
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError> + 'static,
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
            Some(label) => Button::new(label.clone()).icon(&icons::TRASH).variant(variant).size(self.size),
            None => Button::icon_only(&icons::TRASH, self.labels.delete_label(&name)).variant(variant).size(self.size),
        };
        button = button.key(format!("{}-delete-trigger", self.key));
        if let Some(lens) = lens.clone() {
            button = button.on_press(TxHandler::from_erased(move |mut s, _tx| {
                let state = lens(s.reborrow());
                open_delete(state, DELETE_BUTTON_OWNER);
            }));
        }
        let trigger = button.build(k);
        if open && let Some(lens) = lens {
            delete_dialog(
                self.ui,
                self.state,
                self.options,
                self.labels,
                &lens,
                self.delete.clone(),
                &name,
                Some(&format!("{}-delete-trigger", self.key)),
                self.viewport,
                k,
                layer,
            );
        } else {
            let key = format!("{}-delete-trigger-delete-dialog", self.key);
            closed_dialog(self.ui, key, self.viewport, k, layer);
        }
        trigger
    }
}

/// The repository's ⋮ menu: Fork and Delete (and Tokens on an empty repository),
/// or below 640 points the action sheet with Clone, Fork, Tokens, the open file's
/// actions and Delete.
pub struct ArtifactsRepoMenu<'a> {
    key: String,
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
    download: Option<DownloadHandler>,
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
            key: "artifacts".into(),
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
            download: None,
        }
    }

    /// The width of the artifacts block, for the compact layout.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The start of its keys. Give each block in a window its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The window size, for dialogs and sheets.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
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
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<Repo>, ArtifactsError> + 'static,
    ) -> Self {
        self.fork = Some(fork_handler(f));
        self
    }

    /// Deletes the repository from the dialog.
    pub fn on_delete<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError> + 'static,
    ) -> Self {
        self.delete = Some(delete_handler(f));
        self
    }

    /// Mints the clone token from the sheet.
    pub fn on_create_token<S: 'static>(
        mut self,
        f: impl Fn(&mut S, TokenScope, &RepoTarget) -> Result<Option<NewToken>, ArtifactsError> + 'static,
    ) -> Self {
        self.create_token = Some(create_token_handler(f));
        self
    }

    /// Saves the open file from the sheet.
    pub fn on_download<S: 'static>(mut self, f: impl Fn(&mut S, &FileData, &mut Tx) + 'static) -> Self {
        self.download = Some(Rc::new(move |s, file, tx| f(s.downcast::<S>(), file, tx)));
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
        let has_phone_actions = has_desktop_actions || has_clone || self.options.has_tokens || has_open_file;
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
        trigger_button = trigger_button.key(format!("{}-repo-menu-trigger", self.key));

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
            let trigger = tipped(
                self.ui,
                &format!("{}-repo-menu", self.key),
                self.labels.repository_actions.clone(),
                trigger_button.build(k),
                k,
                layer,
            );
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
                    self.download.as_ref(),
                    sheet_action_width(self.viewport.0),
                    k,
                );
                LayerDialog::new(
                    self.ui,
                    format!("{}-repo-actions", self.key),
                    self.labels.repository_actions.clone(),
                    body,
                    true,
                )
                .close_label(self.labels.close.clone())
                .viewport(self.viewport.0, self.viewport.1)
                .trigger_key(format!("{}-repo-menu-trigger", self.key))
                .on_close(close)
                .build(k, layer);
            } else {
                closed_dialog(self.ui, format!("{}-repo-actions", self.key), self.viewport, k, layer);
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
                    TxHandler::from_erased(move |s, tx| {
                        let mut next = location.clone();
                        next.tab = Tab::Tokens;
                        moved_lens(s, tx, &lens, |state| {
                            state.create_form.error = None;
                            state.create_form.pending = false;
                            state.navigate(Some(Location::Repo(next)));
                        });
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
                    state.repo_dialog =
                        if state.repo_dialog == Some(RepoDialog::Actions) { None } else { Some(RepoDialog::Actions) };
                }));
            }
            let trigger = trigger_button.build(k).press_on_return();
            let name = self.labels.repository_actions.clone();
            let trigger = tipped(self.ui, &format!("{}-repo-menu", self.key), name, trigger, k, layer);
            repo_menu(
                &format!("{}-repo-menu", self.key),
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
                Some(&format!("{}-repo-menu-trigger", self.key)),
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
                Some(&format!("{}-repo-menu-trigger", self.key)),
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
                Some(&format!("{}-repo-menu-trigger", self.key)),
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
    key: String,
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
            key: "artifacts".into(),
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

    /// The start of its keys. Give each block in a window its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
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
        f: impl Fn(&mut S, TokenScope, &RepoTarget) -> Result<Option<NewToken>, ArtifactsError> + 'static,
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
        if let Some(repo) = &self.data.repo.data
            && https_remote(repo.remote.as_deref()).is_none()
        {
            return el();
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
                .key(format!("{}-clone-trigger", self.key));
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
                Some(&format!("{}-clone-trigger", self.key)),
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
            Button::new(text.clone()).variant(self.variant).size(self.size).icon(&icons::TERMINAL)
        };
        button = button.disabled(disabled).key(format!("{}-clone-trigger", self.key));
        if !disabled {
            let lens = Rc::clone(&lens);
            button = button.on_press(TxHandler::from_erased(move |mut s, tx| {
                let state = lens(s.reborrow());
                state.create_form.error = None;
                state.create_form.pending = false;
                if compact {
                    open_clone_sheet(state, CLONE_BUTTON_OWNER);
                } else if state.clone_open && !state.clone_emptied {
                    close_clone_popover(state, &lens, tx);
                } else {
                    state.clone_open = true;
                    state.clone_emptied = false;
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
                Some(&format!("{}-clone-trigger", self.key)),
                self.viewport,
                k,
                layer,
            );
            return trigger;
        }

        let popover_open = self.state.clone_open;
        let close = {
            let lens = Rc::clone(&lens);
            TxHandler::from_erased(move |mut s, tx| {
                let state = lens(s.reborrow());
                close_clone_popover(state, &lens, tx);
                state.create_form.error = None;
                state.create_form.pending = false;
            })
        };
        let mut pop = headless::Popover::new(format!("{}-clone-popover", self.key))
            .open(popover_open)
            .label(self.labels.clone_title(&repo_name))
            .trigger(trigger)
            .floating(FloatingPlacement::new(Placement::BottomEnd).gap(6.0).fit(false))
            .on_close_handler(closes_popup(close));
        if popover_open {
            let panel_width = 352.0_f32.min((self.viewport.0 - 32.0).max(0.0));
            let title = self.labels.clone_title(&repo_name);
            let description = self.labels.clone_description(clone_scope(self.options.allow_write_tokens));
            let mut panel =
                col().key("clone-popover").w(panel_width).gap(12.0).padding(16.0).radius(8.0).fill(k.base).child(
                    col()
                        .key("clone-head")
                        .gap(2.0)
                        .child(say(title.clone(), weight(SM.lh(20.0), 600.0), k.text_default).key("clone-title"))
                        .child(say_pretty(description, XS, k.text_subtle).wrap().key("clone-desc")),
                );
            let emptied = self.state.clone_emptied;
            if !emptied {
                panel = panel.children(clone_body(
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
                ));
            }
            let panel = SHADOW_MD
                .iter()
                .fold(panel.shadow_outside(), |e, shadow| e.box_shadow(*shadow))
                .box_shadow(rune::Shadow { spread: 1.0, color: k.line, inset: k.dark, ..rune::Shadow::default() });
            pop = pop.content(popup_below(panel, true, 6.0, if emptied { 86.0 } else { 204.0 }, 0.9));
        }
        pop.build(layer)
    }
}

/// Closes the clone popover as Kumo does: the body goes at once, and what is left of the popover fades.
///
/// Rune fades the last frame that it drew, so the popover stays for one frame without its body.
fn close_clone_popover(state: &mut ArtifactsState, lens: &StateLens, tx: &mut Tx) {
    if tx.by_keys() {
        state.clone_open = false;
        return;
    }
    if !state.clone_open || state.clone_emptied {
        return;
    }
    state.clone_emptied = true;
    let lens = Rc::clone(lens);
    tx.after_presented_erased(move |mut s, _, tx| {
        let state = lens(s.reborrow());
        // A press may have opened it again.
        if state.clone_emptied {
            tx.animated();
            state.clone_open = false;
            state.clone_emptied = false;
        }
    });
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
        closed_dialog(ui, format!("{}-fork-dialog", trigger.unwrap_or("artifacts")), viewport, k, layer);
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
        let settle: Settle = {
            let lens = Rc::clone(&lens);
            Rc::new(move |s, result, tx| match result {
                Ok(ActionResult::Repo(repo)) => {
                    moved_lens(s, tx, &lens, |state| {
                        state.create_form.name = TextEdit::new(suggestion.clone());
                        state.create_form.error = None;
                        state.create_form.description = TextEdit::default();
                        let ring = state.arrival_ring;
                        state.navigate_ring(
                            Some(Location::Repo(RepoLocation {
                                namespace: new_namespace.clone(),
                                repo: repo.name,
                                ..RepoLocation::default()
                            })),
                            ring,
                        );
                    });
                }
                Ok(_) => {}
                Err(error) => {
                    lens(s).create_form.error =
                        Some(error.quota_message().unwrap_or_else(|| labels.something_went_wrong.clone()));
                }
            })
        };
        TxHandler::from_erased(move |mut s, tx| {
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
            lens(s.reborrow()).create_form.error = None;
            lens(s.reborrow()).arrival_ring = tx.by_keys();
            let reply = handler(s.reborrow(), &current, &target);
            answer(s, &lens, reply, Rc::clone(&settle), tx);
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
        body = body
            .child(Banner::new(labels.fork_failed.clone()).description(error).variant(BannerVariant::Error).build(k));
    }
    let action = LayerDialogAction::new(labels.fork_repository.clone())
        .loading(pending)
        .disabled(!valid || pending)
        .on_press(submit);
    let mut dialog = LayerDialog::new(
        ui,
        format!("{}-fork-dialog", trigger.unwrap_or("artifacts")),
        labels.fork_title(source),
        body,
        true,
    )
    .size(LayerDialogSize::Sm)
    .dismiss_label(labels.cancel.clone())
    .dismiss_disabled(pending)
    .action(action)
    .viewport(viewport.0, viewport.1)
    .on_close(close);
    if let Some(trigger) = trigger {
        dialog = dialog.trigger_key(trigger);
    }
    dialog.build(k, layer);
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
        closed_dialog(ui, format!("{}-delete-dialog", trigger.unwrap_or("artifacts")), viewport, k, layer);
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
        let settle: Settle = {
            let lens = Rc::clone(&lens);
            Rc::new(move |mut s, result, tx| match result {
                Ok(_) => {
                    clear_copied(ui_lens(s.reborrow()), &copy_key);
                    moved_lens(s, tx, &lens, |state| {
                        state.create_form.name = TextEdit::default();
                        state.create_form.error = None;
                        state.create_form.description = TextEdit::default();
                        let ring = state.arrival_ring;
                        state.navigate_ring(None, ring);
                    });
                }
                Err(error) => {
                    lens(s).create_form.error =
                        Some(error.quota_message().unwrap_or_else(|| labels.something_went_wrong.clone()));
                }
            })
        };
        TxHandler::from_erased(move |mut s, tx| {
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
            lens(s.reborrow()).create_form.error = None;
            lens(s.reborrow()).arrival_ring = tx.by_keys();
            let reply = handler(s.reborrow(), &name, &target);
            answer(s, &lens, reply, Rc::clone(&settle), tx);
        })
    };
    let mut copy_row = still(row())
        .w_full()
        .min_w(0.0)
        .h(16.0 + 13.0 * 20.0 / 14.0)
        .items_center()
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
        let button =
            headless::Button::new(focus_ring(copy_row, k)).label(labels.copy_to_clipboard(name)).disabled(pending);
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
    let action = LayerDialogAction::new(labels.delete_repository.clone())
        .destructive()
        .loading(pending)
        .disabled(!confirmed || pending)
        .on_press(submit);
    let mut dialog = LayerDialog::new(
        ui,
        format!("{}-delete-dialog", trigger.unwrap_or("artifacts")),
        labels.delete_repository.clone(),
        body,
        true,
    )
    .description(labels.delete_description.clone())
    .size(LayerDialogSize::Sm)
    .alert(true)
    .dismiss_label(labels.cancel.clone())
    .dismiss_disabled(pending)
    .action(action)
    .viewport(viewport.0, viewport.1)
    .on_close(close);
    if let Some(trigger) = trigger {
        dialog = dialog.trigger_key(trigger);
    }
    dialog.build(k, layer);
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
        closed_dialog(ui, format!("{}-clone-sheet", trigger.unwrap_or("artifacts")), viewport, k, layer);
        return;
    }
    let close = close_dialog_handler(lens, &ui.lens, RepoDialog::Clone, None, None);
    let body = col().w_full().gap(14.0).children(clone_body(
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
    let mut dialog = LayerDialog::new(
        ui,
        format!("{}-clone-sheet", trigger.unwrap_or("artifacts")),
        labels.clone_title(repo_name),
        body,
        true,
    )
    .description(labels.clone_description(clone_scope(options.allow_write_tokens)))
    .close_label(labels.close.clone())
    .viewport(viewport.0, viewport.1)
    .on_close(close);
    if let Some(trigger) = trigger {
        dialog = dialog.trigger_key(trigger);
    }
    dialog.build(k, layer);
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
            return vec![
                ArtifactsErrorState::new()
                    .title(labels.load_repositories_failed.clone())
                    .error(error)
                    .on_retry(retry)
                    .labels(labels)
                    .build(k),
            ];
        }
        return vec![Loader::new().build(k)];
    };
    let Some(remote) = https_remote(repo.remote.as_deref()) else {
        return vec![
            ArtifactsEmpty::new(labels.no_remote.clone())
                .icon(glyph(&icons::WARNING, 32.0, k.text_default))
                .description(labels.no_remote_description.clone())
                .build(k),
        ];
    };
    let token_error = state.create_form.error.clone();
    let pending = state.create_form.pending;
    let copied_time = ui.copied.as_ref().and_then(|(key, _)| key.strip_prefix(CLONE_COPIED_PREFIX).map(str::to_owned));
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
        let settle_target = target.clone();
        let settle: Settle = {
            let lens = Rc::clone(&lens);
            Rc::new(move |mut s, result, tx| {
                let target = &settle_target;
                let created = match result {
                    Ok(ActionResult::Token(token)) => token,
                    Ok(_) => return,
                    Err(error) => {
                        lens(s.reborrow()).create_form.error =
                            Some(error.quota_message().unwrap_or_else(|| labels.token_failed.clone()));
                        clear_clone_copied(ui_lens(s));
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
        TxHandler::from_erased(move |mut s, tx| {
            if lens(s.reborrow()).create_form.pending {
                return;
            }
            let Some(handler) = handler.as_ref() else {
                return;
            };
            lens(s.reborrow()).create_form.error = None;
            let reply = handler(s.reborrow(), scope, &target);
            answer(s, &lens, reply, Rc::clone(&settle), tx);
        })
    };
    let label = if token_error.is_some() { labels.try_again.clone() } else { labels.copy_clone_command.clone() };
    let icon: &Icon = if token_error.is_some() { &icons::ARROWS_CLOCKWISE } else { &icons::COPY };
    let opacity = if copied_time.is_some() { 0.0 } else { 1.0 };
    let curve = Curve::tween_proportional(0.15, EASE);
    let held = state.focus_stop.as_deref() == Some("clone-copy-anchor");
    let press = {
        let lens = Rc::clone(lens);
        TxHandler::from_erased(move |mut s, tx| {
            if tx.focus_within("clone-copy-anchor-control") {
                lens(s.reborrow()).focus_stop = Some("clone-copy-anchor".into());
                tx.focus("clone-copy-anchor", false);
            }
            copy.call(s.reborrow(), tx);
        })
    };
    let button = Button::new(label)
        .primary()
        .size(size)
        .loading(pending)
        .icon(icon)
        .key("clone-copy-anchor-control")
        .on_press(press)
        .with(move |e| e.w_full().opacity(opacity).opacity_motion(curve).animated_changes())
        .build(k);
    let mut wrapper = el().key("clone-copy-anchor-place").w_full().shrink().child(button);
    if held {
        let lens = Rc::clone(lens);
        wrapper = wrapper.child(
            el().key("clone-copy-anchor")
                .pin(Some(0.0), Some(0.0), None, None)
                .size(1.0, 1.0)
                .fill(Color::TRANSPARENT)
                .role("none")
                .focusable(true)
                .tab_index(-1)
                .no_focus_ring()
                .hover_passes_below()
                .wheel_passes_below()
                .a11y_hidden()
                .chain_on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, _tx| {
                    if !on {
                        let state = lens(s.reborrow());
                        if state.focus_stop.as_deref() == Some("clone-copy-anchor") {
                            state.focus_stop = None;
                        }
                    }
                }))
                .on_key_handler(KeyHandler::from_erased(move |_s, ev: &KeyEvent, tx: &mut Tx| {
                    if ev.key == Key::Tab && ev.mods.shift {
                        tx.focus("clone-copy-anchor-control", true);
                        true
                    } else {
                        false
                    }
                })),
        );
    }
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
            .child(clone_url_row(ui, url_key, remote, size, labels.copy_row(&labels.git_url), k)),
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
    download: Option<&DownloadHandler>,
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
                    .on_press(TxHandler::from_erased(move |mut s, _tx| {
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
                    .on_press(TxHandler::from_erased(move |mut s, _tx| {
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
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        moved_lens(s, tx, &lens, |state| {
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
                        });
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
                ArtifactsFileLabel::new(base_name(&file.path)).style(weight(XS, 500.0)).color(k.text_subtle).build(k),
            )
            .child(say(file_details(file, labels), XS, k.text_subtle));
        list = list.child(el().role("listitem").child(info));
        if let Some(alternate) = file_view(state, data, options, Some(&file.path), labels).alternate {
            let next_plain = alternate.next == FileViewKind::Code;
            let lens = Rc::clone(lens);
            let repo = repo.to_owned();
            let git_ref = git_ref.to_owned();
            let namespace = namespace.map(str::to_owned);
            let path = file.path.clone();
            list = list.child(
                SheetAction::new(alternate.icon, alternate.label)
                    .width(row_width)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        moved_lens(s, tx, &lens, |state| {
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
                        });
                    }))
                    .build(k),
            );
        }
        let copy_key = format!("artifacts-copy-path-{}/{}", namespace.unwrap_or_default(), repo);
        let copied = is_copied(ui, &copy_key);
        let (label, icon) =
            if copied { (labels.copied.clone(), &icons::CHECK) } else { (labels.copy_path.clone(), &icons::COPY) };
        let ui_lens = Rc::clone(&ui.lens);
        let path = file.path.clone();
        let key = copy_key.clone();
        list = list.child(
            SheetAction::new(icon, label)
                .width(row_width)
                .hint(file.path.clone())
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    let ui = ui_lens(s.reborrow());
                    copy_text(ui, &key, &path, tx);
                }))
                .build(k),
        );
        if can_download(file)
            && let Some(download) = download
        {
            let download = Rc::clone(download);
            let file = file.clone();
            list = list.child(
                SheetAction::new(&icons::DOWNLOAD_SIMPLE, labels.download.clone())
                    .width(row_width)
                    .on_press(TxHandler::from_erased(move |s, tx| download(s, &file, tx)))
                    .build(k),
            );
        }
        groups.push(list);
    }

    if options.can_delete {
        let lens = Rc::clone(lens);
        let list = col().role("list").w_full().child(
            SheetAction::new(&icons::TRASH, labels.delete_repository.clone())
                .width(row_width)
                .danger()
                .on_press(TxHandler::from_erased(move |mut s, _tx| {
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
            section = section.child(LayerDialog::separator(k, desktop));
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
        pop = pop.on_close_handler(closes_popup(close.clone()));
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
        let surface =
            ringed(col().min_w(144.0).radius(8.0).fill(k.control), 1.0, k.line, SHADOW_LG).focus_group().child(view);
        pop = pop.content(popup_below(surface, true, 8.0, 33.0 * count as f32 + 12.0, 0.95));
    }
    pop.build(layer)
}

fn clone_url_row(ui: &Ui, key: String, remote: String, size: Size, copy_label: String, k: &Theme) -> El {
    let (h, radius, font) = match size {
        Size::Xs | Size::Sm => (26.0, 6.0, XS.mono()),
        Size::Base => (36.0, 8.0, MONO),
        Size::Lg => (40.0, 8.0, MONO),
    };
    let icon_size = if h < 30.0 { 12.0 } else { 14.0 };
    let done = is_copied(ui, &key);
    let slide = Curve::tween_proportional(0.2, EASE);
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
            lens(s.reborrow()).copy_for(&id, &value, 1.5, tx);
        }))
        .child(face(&icons::CHECK, done, h))
        .child(face(&icons::COPY, !done, -h));
    let words = say(remote, font, k.text_default).key("clone-url-text").truncate().selectable(true).grow(1.0).shrink();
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
            col()
                .min_w(0.0)
                .grow(1.0)
                .shrink()
                .pt(1.0)
                .child(say_pretty(text, SM.lh(17.875), k.text_danger).wrap().key("clone-banner-text")),
        )
}

/// The full width of a sheet row inside a layer dialog of viewport width `viewport`.
pub(super) fn sheet_action_width(viewport: f32) -> f32 {
    if viewport >= 640.0 { 560.0 } else { (viewport - 12.0).max(0.0) }
}

fn clear_clone_copied(ui: &mut Ui) {
    if ui.copied.as_ref().is_some_and(|(key, _)| key.starts_with(CLONE_COPIED_PREFIX)) {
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
            state.create_form.name = name.clone().map(TextEdit::new).unwrap_or_default();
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
        && data.refs.data.as_ref().is_some_and(|refs| refs.default_branch.is_none())
}

fn can_clone(options: &ArtifactsOptions, data: &ArtifactsData) -> bool {
    options.can_clone && https_remote(data.repo.data.as_ref().and_then(|repo| repo.remote.as_deref())).is_some()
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
