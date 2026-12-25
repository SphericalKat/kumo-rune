//! The repository tokens tab.
//!
//! Active tokens come first, then newest first within each group. Only active
//! tokens offer Revoke when the app provides an `on_revoke` callback.

use std::cmp::Ordering;
use std::rc::Rc;

use rune::time::LocalTime;
use rune::{Color, El, LiveRegion, StateAccess, TxHandler, col, el, row};

use super::actions::{SheetAction, StateLens};
use super::labels::Labels;
use super::shared::{
    ArtifactsEmpty, ArtifactsErrorBanner, ArtifactsErrorState, ArtifactsSkeleton, ArtifactsSkeletonRows,
    ArtifactsSkeletonShape, ArtifactsSkeletonText, SKELETON_WIDTHS, closed_dialog, list_classes, row_classes,
    stale_list_error,
};
use super::state::{ArtifactsState, Settle, answer};
use super::types::{
    ArtifactsData, ArtifactsError, ArtifactsOptions, ErrorCode, RepoTarget, Timestamp, Token, TokenState,
};
use super::util::now_millis;
use crate::base::{Size, glyph, say, say_pretty, still};
use crate::dialog::{LayerDialog, LayerDialogAction};
use crate::type_::{MONO, SM, XS, weight};
use crate::{Badge, BadgeVariant, Button, Theme, Ui, icons};

/// Deletes a token. The app updates its store.
pub type RevokeHandler = Rc<dyn for<'a> Fn(StateAccess<'a>, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError>>;

const TOKEN_FAIL_PREFIX: &str = "artifacts-token:";

/// The repository's tokens, with Revoke on active tokens and the token action
/// sheet on phones.
pub struct ArtifactsTokens<'a> {
    key: String,
    ui: &'a Ui,
    state: &'a ArtifactsState,
    data: &'a ArtifactsData,
    options: &'a ArtifactsOptions,
    labels: &'a Labels,
    width: f32,
    viewport: (f32, f32),
    lens: Option<StateLens>,
    revoke: Option<RevokeHandler>,
}

impl<'a> ArtifactsTokens<'a> {
    pub fn new(
        ui: &'a Ui,
        state: &'a ArtifactsState,
        data: &'a ArtifactsData,
        options: &'a ArtifactsOptions,
        labels: &'a Labels,
    ) -> ArtifactsTokens<'a> {
        ArtifactsTokens {
            key: "artifacts".into(),
            ui,
            state,
            data,
            options,
            labels,
            width: 1024.0,
            viewport: (1024.0, 768.0),
            lens: None,
            revoke: None,
        }
    }

    /// The start of its keys. Give each block in a window its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The width of the artifacts block, for the compact layout.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The window size, for the revoke sheet.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
        self
    }

    /// An erased lens to the block's state, when the app state is not known here.
    pub fn state_lens(mut self, lens: StateLens) -> Self {
        self.lens = Some(lens);
        self
    }

    /// Revokes a token. On success the token sheet closes; on error the reason shows.
    pub fn on_revoke<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<Option<()>, ArtifactsError> + 'static,
    ) -> Self {
        self.revoke = Some(Rc::new(move |s, id, target| f(s.downcast::<S>(), id, target)));
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let Some(lens) = self.lens.clone() else {
            return el();
        };
        let desktop = self.width >= 640.0;
        let tokens = &self.data.tokens;
        let pending = self.state.create_form.pending;
        let failure = self
            .state
            .create_form
            .error
            .as_ref()
            .and_then(|error| error.strip_prefix(TOKEN_FAIL_PREFIX))
            .map(str::to_owned);
        let selected = self.revoke.as_ref().and_then(|_| {
            let sheet_id = self.state.token_sheet.as_deref()?;
            tokens.data.as_ref()?.items.iter().find(|token| token.id == sheet_id && token.state == TokenState::Active)
        });
        let confirmation = self.state.token_confirm.clone();

        let mut body: Vec<El> = Vec::new();
        if tokens.data.is_none() {
            if let Some(error) = &tokens.error {
                body.push(
                    ArtifactsErrorState::new()
                        .title(self.labels.load_tokens_failed.clone())
                        .error(error)
                        .on_retry(refresh_handler(&lens))
                        .retrying(tokens.fetching)
                        .labels(self.labels)
                        .build(k),
                );
            } else {
                let rows = ArtifactsSkeletonRows::new(3, |index| token_row_skeleton(index, desktop, k)).build(k);
                body.push(ArtifactsSkeleton::new().labels(self.labels).child(rows).build(k));
            }
        } else {
            if let Some(stale) = stale_list_error(
                Some(tokens),
                &self.labels.load_tokens_failed,
                Some(refresh_handler(&lens)),
                Some(self.labels),
                k,
            ) {
                body.push(stale.pb(0.0));
            }
            if let Some(quota) = &failure
                && selected.is_none()
            {
                body.push(revoke_banner(quota, self.labels, k));
            }
            let mut sorted: Vec<&Token> = tokens.items().iter().collect();
            sorted.sort_by(|a, b| {
                let a_active = a.state == TokenState::Active;
                let b_active = b.state == TokenState::Active;
                if a_active != b_active {
                    if a_active { Ordering::Less } else { Ordering::Greater }
                } else {
                    let a_time = a.created_at.millis().unwrap_or(0);
                    let b_time = b.created_at.millis().unwrap_or(0);
                    b_time.cmp(&a_time)
                }
            });
            if sorted.is_empty() {
                body.push(
                    ArtifactsEmpty::new(self.labels.no_tokens.clone())
                        .icon(glyph(&icons::LOCK_SIMPLE, 32.0, k.text_default))
                        .description(self.labels.no_tokens_hint.clone())
                        .build(k),
                );
            } else {
                let total = sorted.len();
                let target = target_for(self.state, self.data, self.options);
                let mut list = list_classes(col()).role("list");
                if self.state.focus_stop.as_deref() == Some("token-revoke-anchor") {
                    list = list.child(
                        el().key("token-revoke-anchor")
                            .pin(Some(0.0), Some(0.0), None, None)
                            .size(1.0, 1.0)
                            .fill(Color::TRANSPARENT)
                            .role("none")
                            .focusable(true)
                            .tab_index(-1)
                            .no_focus_ring()
                            .hover_passes_below()
                            .wheel_passes_below()
                            .a11y_hidden(),
                    );
                }
                for (index, token) in sorted.iter().enumerate() {
                    let row = token_row(
                        self.ui,
                        token,
                        index,
                        total,
                        desktop,
                        self.labels,
                        &lens,
                        self.revoke.as_ref(),
                        &target,
                        pending,
                        confirmation.as_deref(),
                        failure.as_deref(),
                        k,
                    );
                    list = list.child(el().role("listitem").position_in_set(index + 1, total).child(row));
                }
                body.push(list);
            }
        }

        if let Some(selected) = selected {
            let repo_name = self.state.repo_location().map(|location| location.repo.clone()).unwrap_or_default();
            let confirming = confirmation.as_deref() == Some(selected.id.as_str());
            let close = close_sheet_handler(&lens);
            let mut sheet_body = col().w_full().min_w(0.0);
            let mut details = col().w_full().gap(4.0);
            details = details.child(say(selected.id.clone(), MONO, k.text_default).wrap_anywhere());
            details = details.child(
                say(
                    format!(
                        "{} · {}",
                        self.labels.token_scope(selected.scope),
                        token_state_label(self.labels, selected.state)
                    ),
                    SM,
                    k.text_subtle,
                )
                .wrap(),
            );
            details = details.child(
                say_pretty(self.labels.created(&token_time_value(&selected.created_at)), SM, k.text_subtle).wrap(),
            );
            details = details.child(
                say_pretty(self.labels.expires(&token_time_value(&selected.expires_at)), SM, k.text_subtle).wrap(),
            );
            sheet_body = sheet_body.child(details);
            if confirming {
                sheet_body = sheet_body.child(
                    say_pretty(self.labels.revoke_token_hint.clone(), SM, k.text_default)
                        .wrap()
                        .mt(12.0)
                        .live_region(LiveRegion::Polite),
                );
            } else {
                sheet_body = sheet_body.child(LayerDialog::separator(k, self.viewport.0 >= 640.0));
                let lens_confirm = Rc::clone(&lens);
                let id = selected.id.clone();
                sheet_body = sheet_body.child(
                    col().role("list").w_full().child(
                        SheetAction::new(&icons::PROHIBIT, self.labels.revoke_token.clone())
                            .width(super::actions::sheet_action_width(self.viewport.0))
                            .danger()
                            .on_press(TxHandler::from_erased(move |mut s, _tx| {
                                let state = lens_confirm(s.reborrow());
                                clear_token_failure(state);
                                state.token_confirm = Some(id.clone());
                            }))
                            .build(k),
                    ),
                );
            }
            if let Some(quota) = &failure {
                sheet_body = sheet_body.child(revoke_banner(quota, self.labels, k));
            }
            let trigger = format!("token-dots-{}", selected.id);
            let title =
                if confirming { self.labels.revoke_token_title.clone() } else { self.labels.token_actions.clone() };
            let mut dialog = LayerDialog::new(self.ui, format!("{}-token-sheet", self.key), title, sheet_body, true)
                .description(repo_name)
                .close_label(self.labels.close.clone())
                .dismiss_disabled(pending)
                .viewport(self.viewport.0, self.viewport.1)
                .trigger_key(trigger)
                .on_close(close);
            if confirming {
                let revoke = revoke_handler(
                    &lens,
                    self.revoke.as_ref(),
                    target_for(self.state, self.data, self.options),
                    selected.id.clone(),
                );
                dialog = dialog.dismiss_label(self.labels.keep.clone()).action(
                    LayerDialogAction::new(self.labels.revoke_token.clone())
                        .accessible_label(self.labels.revoke_token_for(&selected.id))
                        .destructive()
                        .loading(pending)
                        .on_press(revoke),
                );
            }
            dialog.build(k, layer);
        } else {
            closed_dialog(self.ui, format!("{}-token-sheet", self.key), self.viewport, k, layer);
        }

        col().w_full().min_w(0.0).key("artifacts-tokens").children(body)
    }
}

#[expect(clippy::too_many_arguments, reason = "one row with its actions and state")]
fn token_row(
    ui: &Ui,
    token: &Token,
    index: usize,
    total: usize,
    desktop: bool,
    labels: &Labels,
    lens: &StateLens,
    revoke: Option<&RevokeHandler>,
    target: &RepoTarget,
    pending: bool,
    confirmation: Option<&str>,
    failure: Option<&str>,
    k: &Theme,
) -> El {
    let _ = (ui, failure);
    let last = index + 1 == total;
    let mut frame = row_classes(row(), k).key(format!("token-row-{}", token.id));
    if last {
        frame = frame.border_sides([0.0; 4], rune::Color::TRANSPARENT);
    }
    let scope = labels.token_scope(token.scope);
    let created = labels.created(&labels.time_ago(token.created_at.millis().unwrap_or_else(now_millis)));
    let expiry = match token.state {
        TokenState::Revoked => None,
        TokenState::Expired => {
            Some(labels.expired(&labels.time_ago(token.expires_at.millis().unwrap_or_else(now_millis))))
        }
        TokenState::Active => Some(labels.expires(&token_time_value(&token.expires_at))),
    };
    let (badge_variant, badge_label) = match token.state {
        TokenState::Active => (BadgeVariant::Success, labels.token_state.active.clone()),
        TokenState::Expired => (BadgeVariant::Warning, labels.token_state.expired.clone()),
        TokenState::Revoked => (BadgeVariant::Error, labels.token_state.revoked.clone()),
    };
    let badge = Badge::new(badge_label, badge_variant).build(k);
    let summary = if desktop {
        let metadata = format!("{created} · {}", expiry.unwrap_or_else(|| labels.token_state.revoked.clone()));
        row()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .items_center()
            .gap(8.0)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .gap(2.0)
                    .child(
                        row()
                            .items_center()
                            .gap(8.0)
                            .child(
                                say(scope, weight(SM, 500.0), k.text_default).key(format!("token-scope-{}", token.id)),
                            )
                            .child(badge.key(format!("token-badge-{}", token.id))),
                    )
                    .child(say(metadata, XS, k.text_subtle).truncate().key(format!("token-meta-{}", token.id))),
            )
            .child(
                say(token.id.clone(), XS.mono(), k.text_subtle)
                    .max_w(160.0)
                    .wrap_anywhere()
                    .shrink()
                    .key(format!("token-id-{}", token.id)),
            )
    } else {
        let metadata = format!("{scope} · {}", expiry.unwrap_or(created));
        col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .gap(2.0)
            .child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(
                        say(token.id.clone(), weight(MONO, 500.0), k.text_default).min_w(0.0).shrink().wrap_anywhere(),
                    )
                    .child(row().shrink().items_center().gap(8.0).child(badge)),
            )
            .child(say_pretty(metadata, XS, k.text_subtle).wrap())
    };
    let mut out = frame.child(summary);
    if token.state == TokenState::Active
        && let Some(handler) = revoke
    {
        let confirming = confirmation == Some(token.id.as_str());
        if desktop {
            let actions_key = format!("token-actions-{}", token.id);
            let row_actions_key = actions_key.clone();
            let lens_toggle = Rc::clone(lens);
            let toggle_id = token.id.clone();
            let toggle = TxHandler::from_erased(move |mut s, tx| {
                let ring = tx.by_keys();
                let state = lens_toggle(s.reborrow());
                clear_token_failure(state);
                let next = if state.token_confirm.as_deref() == Some(toggle_id.as_str()) {
                    None
                } else {
                    Some(toggle_id.clone())
                };
                let confirming_next = next.is_some();
                state.token_confirm = next;
                let target = if confirming_next {
                    format!("token-keep-{}", toggle_id)
                } else {
                    format!("token-revoke-{}", toggle_id)
                };
                tx.focus(target, ring);
            });
            let aria = if confirming { labels.keep.clone() } else { labels.revoke_token_for(&token.id) };
            let text = if confirming { labels.keep.clone() } else { labels.revoke.clone() };
            let button = Button::new(text)
                .size(Size::Sm)
                .disabled(pending)
                .on_press(toggle)
                .with(move |e| e.label(aria.clone()));
            let button_key =
                if confirming { format!("token-keep-{}", token.id) } else { format!("token-revoke-{}", token.id) };
            let aria = labels.revoke_token_for(&token.id);
            let press = revoke_handler(lens, Some(handler), target.clone(), token.id.clone());
            let danger_key = format!("token-danger-{}", token.id);
            let press = {
                let lens = Rc::clone(lens);
                let danger_key = danger_key.clone();
                TxHandler::from_erased(move |mut s, tx| {
                    if tx.focus_within(&danger_key) {
                        lens(s.reborrow()).focus_stop = Some("token-revoke-anchor".into());
                        tx.focus("token-revoke-anchor", false);
                    }
                    press.call(s.reborrow(), tx);
                })
            };
            let danger = Button::new(labels.revoke_token.clone())
                .destructive()
                .size(Size::Sm)
                .loading(pending)
                .on_press(press)
                .with(move |e| e.label(aria.clone()).hidden(!confirming))
                .key(danger_key)
                .build(k);
            let actions = row()
                .shrink()
                .items_center()
                .gap(6.0)
                .key(row_actions_key)
                .child(button.key(button_key).build(k))
                .child(danger);
            out = out.child(actions);
        } else {
            let id = token.id.clone();
            let lens_dots = Rc::clone(lens);
            let press = TxHandler::from_erased(move |mut s, _tx| {
                let state = lens_dots(s.reborrow());
                clear_token_failure(state);
                state.token_confirm = None;
                state.token_sheet = Some(id.clone());
            });
            out = out.child(
                Button::icon_only(&icons::DOTS_THREE_VERTICAL_BOLD, labels.token_actions_for(&token.id))
                    .ghost()
                    .size(Size::Lg)
                    .icon_size(20.0)
                    .disabled(pending)
                    .key(format!("token-dots-{}", token.id))
                    .on_press(press)
                    .build(k),
            );
        }
    }
    out
}

fn revoke_handler(lens: &StateLens, revoke: Option<&RevokeHandler>, target: RepoTarget, id: String) -> TxHandler {
    let lens = Rc::clone(lens);
    let handler = revoke.cloned();
    let settle: Settle = {
        let lens = Rc::clone(&lens);
        Rc::new(move |s, result, _tx| {
            let state = lens(s);
            match result {
                Ok(_) => {
                    state.token_sheet = None;
                    state.token_confirm = None;
                    clear_token_failure(state);
                }
                Err(error) => {
                    state.create_form.error =
                        Some(format!("{TOKEN_FAIL_PREFIX}{}", error.quota_message().unwrap_or_default()));
                }
            }
        })
    };
    TxHandler::from_erased(move |mut s, tx| {
        if lens(s.reborrow()).create_form.pending {
            return;
        }
        let Some(handler) = handler.as_ref() else {
            return;
        };
        clear_token_failure(lens(s.reborrow()));
        let reply = handler(s.reborrow(), &id, &target);
        answer(s, &lens, reply, Rc::clone(&settle), tx);
    })
}

fn close_sheet_handler(lens: &StateLens) -> TxHandler {
    let lens = Rc::clone(lens);
    TxHandler::from_erased(move |mut s, _tx| {
        let state = lens(s.reborrow());
        state.token_sheet = None;
        state.token_confirm = None;
        state.create_form.pending = false;
        clear_token_failure(state);
    })
}

fn clear_token_failure(state: &mut ArtifactsState) {
    if state.create_form.error.as_ref().is_some_and(|error| error.starts_with(TOKEN_FAIL_PREFIX)) {
        state.create_form.error = None;
    }
}

fn refresh_handler(lens: &StateLens) -> TxHandler {
    let lens = Rc::clone(lens);
    TxHandler::from_erased(move |mut s, _tx| {
        lens(s.reborrow()).refresh();
    })
}

fn revoke_banner(quota: &str, labels: &Labels, k: &Theme) -> El {
    let error = if quota.is_empty() {
        ArtifactsError::new("")
    } else {
        ArtifactsError::new(quota).code(ErrorCode::Quota(10307))
    };
    ArtifactsErrorBanner::new().title(labels.revoke_failed.clone()).error(&error).labels(labels).build(k)
}

fn token_row_skeleton(index: usize, desktop: bool, k: &Theme) -> El {
    let delay = index as f64 * 0.08;
    let width = SKELETON_WIDTHS[index % SKELETON_WIDTHS.len()];
    let frame = still(row())
        .w_full()
        .min_w(0.0)
        .items_center()
        .gap(10.0)
        .px(16.0)
        .py(10.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
        .border_layout();
    let summary = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(2.0)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(
                    ArtifactsSkeletonText::new(100.0)
                        .delay(delay)
                        .build(k)
                        .w(if desktop { 96.0 } else { 128.0 })
                        .shrink(),
                )
                .child(ArtifactsSkeletonShape::new().size(48.0, 20.0).radius(10.0).delay(delay).build(k)),
        )
        .child(ArtifactsSkeletonText::new(width).size(Size::Xs).delay(delay).build(k));
    let mut out = frame.child(summary);
    if desktop {
        out = out.child(ArtifactsSkeletonText::new(100.0).size(Size::Xs).delay(delay).build(k).w(112.0).shrink());
    }
    out.child(
        ArtifactsSkeletonShape::new()
            .size(if desktop { 64.0 } else { 40.0 }, if desktop { 26.0 } else { 40.0 })
            .radius(6.0)
            .delay(delay)
            .build(k),
    )
}

fn target_for(state: &ArtifactsState, data: &ArtifactsData, options: &ArtifactsOptions) -> RepoTarget {
    let namespace = state
        .repo_location()
        .and_then(|location| location.namespace.clone())
        .or_else(|| options.namespaces.first().cloned())
        .unwrap_or_default();
    let repo = state
        .repo_location()
        .map(|location| location.repo.clone())
        .or_else(|| data.repo.data.as_ref().map(|repo| repo.name.clone()))
        .unwrap_or_default();
    RepoTarget { namespace, repo }
}

fn token_state_label(labels: &Labels, state: TokenState) -> String {
    match state {
        TokenState::Active => labels.token_state.active.clone(),
        TokenState::Expired => labels.token_state.expired.clone(),
        TokenState::Revoked => labels.token_state.revoked.clone(),
    }
}

fn token_time_value(time: &Timestamp) -> String {
    token_time(time.millis().unwrap_or(0))
}

/// `Dec 25, 2026, 3:58 PM`, the en-US medium date and short time in the viewer's time zone.
pub(super) fn token_time(ms: i64) -> String {
    let at = LocalTime::at(ms);
    let name = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
        .get(at.month.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("Jan");
    format!("{name} {}, {}, {}", at.day, at.year, short_time(ms))
}

/// `3:58 PM`, the en-US short time in the viewer's time zone.
pub(super) fn short_time(ms: i64) -> String {
    let at = LocalTime::at(ms);
    let hour = if at.hour.is_multiple_of(12) { 12 } else { at.hour % 12 };
    format!("{hour}:{:02} {}", at.minute, if at.hour < 12 { "AM" } else { "PM" })
}
