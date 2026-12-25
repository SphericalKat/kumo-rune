//! The repository tokens tab.
//!
//! Active tokens come first, then newest first within each group. Only active
//! tokens offer Revoke when the app provides an `on_revoke` callback.

use std::cmp::Ordering;
use std::rc::Rc;

use rune::{El, LiveRegion, StateAccess, TxHandler, col, el, row};

use super::actions::{
    DialogSpec, DialogWidth, SheetAction, StateLens, dialog_separator, layer_dialog, state_lens,
};
use super::labels::Labels;
use super::shared::{
    ArtifactsEmpty, ArtifactsErrorBanner, ArtifactsErrorState, ArtifactsSkeleton, ArtifactsSkeletonRows,
    ArtifactsSkeletonShape, ArtifactsSkeletonText, SKELETON_WIDTHS, list_classes, row_classes, stale_list_error,
};
use super::state::ArtifactsState;
use super::types::{
    ArtifactsData, ArtifactsError, ArtifactsOptions, ErrorCode, RepoTarget, Timestamp, Token, TokenState,
};
use super::util::now_millis;
use crate::base::{Size, glyph, say, still};
use crate::type_::{MONO, SM, XS, weight};
use crate::{Badge, BadgeVariant, Button, Theme, Ui, icons};

/// Deletes a token. The app updates its store.
pub type RevokeHandler = Rc<dyn for<'a> Fn(StateAccess<'a>, &str, &RepoTarget) -> Result<(), ArtifactsError>>;

const TOKEN_FAIL_PREFIX: &str = "artifacts-token:";
const TOKEN_SHEET_KEY: &str = "artifacts-token-sheet";

/// The repository's tokens, with Revoke on active tokens and the token action
/// sheet on phones.
pub struct ArtifactsTokens<'a> {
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

    /// Revokes a token. On success the token sheet closes; on error the reason shows.
    pub fn on_revoke<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &RepoTarget) -> Result<(), ArtifactsError> + 'static,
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
            tokens
                .data
                .as_ref()?
                .items
                .iter()
                .find(|token| token.id == sheet_id && token.state == TokenState::Active)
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
                body.push(stale);
            }
            if let Some(quota) = &failure {
                if selected.is_none() {
                    body.push(revoke_banner(quota, self.labels, k));
                }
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
                    list = list.child(
                        el().role("listitem")
                            .position_in_set(index + 1, total)
                            .child(row),
                    );
                }
                body.push(list);
            }
        }

        if let Some(selected) = selected {
            let repo_name = self
                .state
                .repo_location()
                .map(|location| location.repo.clone())
                .unwrap_or_default();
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
                say(
                    self.labels.created(&token_time_value(&selected.created_at)),
                    SM,
                    k.text_subtle,
                )
                .wrap(),
            );
            details = details.child(
                say(
                    self.labels.expires(&token_time_value(&selected.expires_at)),
                    SM,
                    k.text_subtle,
                )
                .wrap(),
            );
            sheet_body = sheet_body.child(details);
            if confirming {
                sheet_body = sheet_body.child(
                    say(self.labels.revoke_token_hint.clone(), SM, k.text_default)
                        .wrap()
                        .mt(12.0)
                        .live_region(LiveRegion::Polite),
                );
            } else {
                sheet_body = sheet_body.child(dialog_separator(k, self.viewport.0 >= 640.0));
                let lens_confirm = Rc::clone(&lens);
                let id = selected.id.clone();
                sheet_body = sheet_body.child(
                    col().role("list").w_full().child(
                        SheetAction::new(&icons::PROHIBIT, self.labels.revoke_token.clone())
                            .width(super::actions::sheet_action_width(self.viewport.0))
                            .danger()
                            .press(TxHandler::from_erased(move |mut s, _tx| {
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
            let (primary, dismiss) = if confirming {
                let id = selected.id.clone();
                let aria = self.labels.revoke_token_for(&selected.id);
                let revoke = revoke_handler(
                    &lens,
                    self.revoke.as_ref(),
                    target_for(self.state, self.data, self.options),
                    selected.id.clone(),
                    self.labels.clone(),
                );
                let button = Button::new(self.labels.revoke_token.clone())
                    .destructive()
                    .loading(pending)
                    .on_press(revoke)
                    .with(move |e| e.label(aria.clone()))
                    .build(k);
                let _ = id;
                (Some(button), Some(self.labels.keep.clone()))
            } else {
                (None, None)
            };
            let trigger = format!("token-dots-{}", selected.id);
            layer_dialog(
                DialogSpec {
                    key: TOKEN_SHEET_KEY,
                    title: if confirming {
                        self.labels.revoke_token_title.clone()
                    } else {
                        self.labels.token_actions.clone()
                    },
                    description: Some(repo_name),
                    body: sheet_body,
                    primary,
                    dismiss,
                    close_label: self.labels.close.clone(),
                    alert: false,
                    dismiss_disabled: pending,
                    width: DialogWidth::Base,
                    trigger: Some(trigger),
                    on_close: Some(close),
                },
                self.viewport,
                k,
                layer,
            );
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
        TokenState::Expired => Some(labels.expired(
            &labels.time_ago(token.expires_at.millis().unwrap_or_else(now_millis)),
        )),
        TokenState::Active => Some(labels.expires(&token_time_value(&token.expires_at))),
    };
    let (badge_variant, badge_label) = match token.state {
        TokenState::Active => (BadgeVariant::Success, labels.token_state.active.clone()),
        TokenState::Expired => (BadgeVariant::Warning, labels.token_state.expired.clone()),
        TokenState::Revoked => (BadgeVariant::Error, labels.token_state.revoked.clone()),
    };
    let badge = Badge::new(badge_label, badge_variant).build(k);
    let summary = if desktop {
        let metadata = format!(
            "{created} · {}",
            expiry.unwrap_or_else(|| labels.token_state.revoked.clone())
        );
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
                            .child(say(scope, weight(SM, 500.0), k.text_default).key(format!("token-scope-{}", token.id)))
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
                        say(token.id.clone(), weight(MONO, 500.0), k.text_default)
                            .min_w(0.0)
                            .shrink()
                            .wrap_anywhere(),
                    )
                    .child(row().shrink().items_center().gap(8.0).child(badge)),
            )
            .child(say(metadata, XS, k.text_subtle).wrap())
    };
    let mut out = frame.child(summary);
    if token.state == TokenState::Active {
        if let Some(handler) = revoke {
            let confirming = confirmation == Some(token.id.as_str());
            if desktop {
                let id = token.id.clone();
                let lens_toggle = Rc::clone(lens);
                let toggle = TxHandler::from_erased(move |mut s, _tx| {
                    let state = lens_toggle(s.reborrow());
                    clear_token_failure(state);
                    let next = if state.token_confirm.as_deref() == Some(id.as_str()) {
                        None
                    } else {
                        Some(id.clone())
                    };
                    state.token_confirm = next;
                });
                let aria = if confirming {
                    labels.keep.clone()
                } else {
                    labels.revoke_token_for(&token.id)
                };
                let text = if confirming { labels.keep.clone() } else { labels.revoke.clone() };
                let mut button = Button::new(text)
                    .size(Size::Sm)
                    .disabled(pending)
                    .on_press(toggle)
                    .with(move |e| e.label(aria.clone()));
                let mut actions = row()
                    .shrink()
                    .items_center()
                    .gap(6.0)
                    .key(format!("token-actions-{}", token.id))
                    .child(button.key(format!("token-revoke-{}", token.id)).build(k));
                if confirming {
                    let aria = labels.revoke_token_for(&token.id);
                    let press = revoke_handler(
                        lens,
                        Some(handler),
                        target.clone(),
                        token.id.clone(),
                        labels.clone(),
                    );
                    actions = actions.child(
                        Button::new(labels.revoke_token.clone())
                            .destructive()
                            .size(Size::Sm)
                            .loading(pending)
                            .on_press(press)
                            .with(move |e| e.label(aria.clone()))
                            .build(k),
                    );
                }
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
    }
    out
}

fn revoke_handler(
    lens: &StateLens,
    revoke: Option<&RevokeHandler>,
    target: RepoTarget,
    id: String,
    labels: Labels,
) -> TxHandler {
    let lens = Rc::clone(lens);
    let handler = revoke.cloned();
    TxHandler::from_erased(move |mut s, _tx| {
        if lens(s.reborrow()).create_form.pending {
            return;
        }
        let Some(handler) = handler.as_ref() else {
            return;
        };
        clear_token_failure(lens(s.reborrow()));
        match handler(s.reborrow(), &id, &target) {
            Ok(()) => {
                let state = lens(s.reborrow());
                state.token_sheet = None;
                state.token_confirm = None;
                state.create_form.pending = false;
                clear_token_failure(state);
            }
            Err(error) => {
                let state = lens(s.reborrow());
                state.create_form.error = Some(format!(
                    "{TOKEN_FAIL_PREFIX}{}",
                    error.quota_message().unwrap_or_default()
                ));
                state.create_form.pending = false;
            }
        }
        let _ = &labels;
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
    if state
        .create_form
        .error
        .as_ref()
        .is_some_and(|error| error.starts_with(TOKEN_FAIL_PREFIX))
    {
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
    ArtifactsErrorBanner::new()
        .title(labels.revoke_failed.clone())
        .error(&error)
        .labels(labels)
        .build(k)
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
                .child(
                    ArtifactsSkeletonShape::new()
                        .size(48.0, 20.0)
                        .radius(10.0)
                        .delay(delay)
                        .build(k),
                ),
        )
        .child(ArtifactsSkeletonText::new(width).size(Size::Xs).delay(delay).build(k));
    let mut out = frame.child(summary);
    if desktop {
        out = out.child(
            ArtifactsSkeletonText::new(100.0)
                .size(Size::Xs)
                .delay(delay)
                .build(k)
                .w(112.0)
                .shrink(),
        );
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

/// `Dec 25, 2026, 3:58 PM`, the en-US medium date and short time in UTC.
pub(super) fn token_time(ms: i64) -> String {
    let (year, month, day, hour, minute) = utc_parts(ms);
    let (h12, suffix) = twelve_hour(hour);
    let name = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .get((month - 1).max(0) as usize)
    .copied()
    .unwrap_or("Jan");
    format!("{name} {day}, {year}, {h12}:{minute:02} {suffix}")
}

/// `3:58 PM`, the en-US short time in UTC.
pub(super) fn short_time(ms: i64) -> String {
    let (_, _, _, hour, minute) = utc_parts(ms);
    let (h12, suffix) = twelve_hour(hour);
    format!("{h12}:{minute:02} {suffix}")
}

fn twelve_hour(hour: i64) -> (i64, &'static str) {
    let hour = hour.rem_euclid(24);
    if hour == 0 {
        (12, "AM")
    } else if hour < 12 {
        (hour, "AM")
    } else if hour == 12 {
        (12, "PM")
    } else {
        (hour - 12, "PM")
    }
}

fn utc_parts(ms: i64) -> (i64, i64, i64, i64, i64) {
    let seconds = ms.div_euclid(1000);
    let days = seconds.div_euclid(86_400);
    let time = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    (year, i64::from(month), i64::from(day), time / 3600, (time % 3600) / 60)
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { year + 1 } else { year }, month as u32, day as u32)
}
