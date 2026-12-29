//! Shared rows, states, skeletons, search morph and scroll helpers.

use std::borrow::Cow;
use std::rc::Rc;
use std::sync::LazyLock;

use rune::{
    Anim, AnyPressHandler, Autocapitalize, Color, Cursor, Curve, Easing, EditLens, El, GrowthSpec, IconSource,
    IntoPressHandler, Key, KeyEvent, KeyHandler, LayoutHandler, MiddleTruncate, PointerButton, Span, Spring,
    StateAccess, StateRef, TextDecoration, TextEdit, TextStyle, Transition, Tx, TxHandler, col, el, row,
};
use rune_headless as headless;

use super::actions::StateLens;
use super::labels::Labels;
use super::types::{ArtifactsError, ErrorCode, ListResource, LoadFailure, Page, Resource, TreeEntry, TreeEntryType};
use super::util::{find_paths, match_positions};
use crate::base::{
    EASE, EASE_OUT, FAST, SHADOW_XS, Size, fade, focus_line_ring, focus_ring, glyph, on, press_fill_feel,
    press_surface, ringed, say, say_pretty, still, whole_pixels,
};
use crate::input::bare;
use crate::loader::{SkeletonLine, spinner};
use crate::type_::{BASE, LG, SM, XS, weight};
use crate::{Button, ButtonVariant, Loader, Theme, Ui, icons};
use rune::BoolHandler;

/// The root key of the Artifacts block, used to keep scrolling inside the block.
pub const ARTIFACTS_ROOT_KEY: &str = "artifacts-root";

type EntryRender = Rc<dyn Fn(&TreeEntry) -> El>;
type MatchRow = Rc<dyn Fn(usize, &str) -> El>;
type CloseHandler = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;

/// The widths, in percent, that repeat down a skeleton list.
pub const SKELETON_WIDTHS: [f32; 8] = [62.0, 45.0, 74.0, 52.0, 68.0, 38.0, 57.0, 70.0];

static DEFAULT_LABELS: LazyLock<Labels> = LazyLock::new(Labels::default);

/// The four states a view can show for a resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactsStatus {
    Loading,
    Error,
    Empty,
    Ready,
}

/// Reads the visible state of a resource.
pub fn status_of<T>(resource: Option<&Resource<T>>, is_empty: impl Fn(&T) -> bool) -> ArtifactsStatus {
    match resource {
        Some(resource) if resource.data.is_some() => {
            if is_empty(resource.data.as_ref().expect("data checked")) {
                ArtifactsStatus::Empty
            } else {
                ArtifactsStatus::Ready
            }
        }
        Some(resource) if resource.error.is_some() => ArtifactsStatus::Error,
        _ => ArtifactsStatus::Loading,
    }
}

/// Reads the visible state of a paginated list resource.
pub fn status_of_list<T>(list: Option<&ListResource<T>>, is_empty: impl Fn(&Page<T>) -> bool) -> ArtifactsStatus {
    match list {
        Some(list) if list.data.is_some() => {
            if is_empty(list.data.as_ref().expect("data checked")) {
                ArtifactsStatus::Empty
            } else {
                ArtifactsStatus::Ready
            }
        }
        Some(list) if list.error.is_some() => ArtifactsStatus::Error,
        _ => ArtifactsStatus::Loading,
    }
}

/// Applies the shared title row layout; style its text as 14-point semibold in `text_default`.
pub fn title_classes(e: El) -> El {
    e.min_w(0.0).items_center().gap(8.0)
}

/// Applies the shared footer layout: centred row, hairline top border and 10-point padding.
pub fn footer_classes(e: El, k: &Theme) -> El {
    e.justify_center().border_sides([1.0, 0.0, 0.0, 0.0], k.hairline).border_layout().padding(10.0)
}

/// Applies the shared list layout to a column of rows.
pub fn list_classes(e: El) -> El {
    e.w_full().min_w(0.0)
}

/// Applies the shared row layout: full width, 10-point gaps, 16/10 padding and a hairline divider.
pub fn row_classes(e: El, k: &Theme) -> El {
    row_frame(e, k, true)
}

/// One invisible stop that holds the place of a control that left while it had the focus.
#[derive(Clone)]
pub struct FocusStop {
    state: StopState,
    key: String,
    held: bool,
}

#[derive(Clone)]
enum StopState {
    Art(StateLens),
    Diff(headless::Lens<super::diff_view::DiffViewState>),
}

impl StopState {
    fn take(&self, mut s: StateAccess<'_>, key: &str) {
        let own = match self {
            Self::Art(lens) => &mut lens(s.reborrow()).focus_stop,
            Self::Diff(lens) => &mut lens(s.reborrow()).focus_stop,
        };
        if own.as_deref() == Some(key) {
            *own = None;
        }
    }
}

impl FocusStop {
    /// A stop for `key` in the artifacts state reached by `lens`.
    pub fn new(state: &super::state::ArtifactsState, lens: StateLens, key: impl Into<String>) -> Self {
        let key = key.into();
        let held = state.focus_stop.as_deref() == Some(key.as_str());
        Self { state: StopState::Art(lens), key, held }
    }

    /// A stop for `key` in a diff view state reached by `lens`; `held` is its held key now.
    pub fn for_diff(
        lens: headless::Lens<super::diff_view::DiffViewState>,
        held: Option<&str>,
        key: impl Into<String>,
    ) -> Self {
        let key = key.into();
        let held = held == Some(key.as_str());
        Self { state: StopState::Diff(lens), key, held }
    }

    /// Wraps `handler`: if the control holds the focus now, the stop takes it once the change shows.
    pub fn on_press(&self, handler: TxHandler) -> TxHandler {
        let (state, key, control) = (self.state.clone(), self.key.clone(), self.control_key());
        TxHandler::from_erased(move |mut s, tx| {
            if tx.focus_within(&control) {
                match &state {
                    StopState::Art(lens) => lens(s.reborrow()).focus_stop = Some(key.clone()),
                    StopState::Diff(lens) => lens(s.reborrow()).focus_stop = Some(key.clone()),
                }
                tx.focus(key.clone(), false);
            }
            handler.call(s.reborrow(), tx);
        })
    }

    /// Puts `control` into `place`, and the stop directly after it while held, so Shift+Tab reaches the control.
    ///
    /// `control` may hold several controls. Returns `None` when there is none and nothing is held, so no
    /// layout is added.
    pub fn around(&self, place: El, control: Option<El>) -> Option<El> {
        self.build(place, control, false)
    }

    /// Like [`Self::around`], with the stop directly before the control, for a control that Kumo builds anew:
    /// Tab reaches the new one.
    pub fn before(&self, place: El, control: Option<El>) -> Option<El> {
        self.build(place, control, true)
    }

    /// The invisible stop itself while held, or `None` when the control still stands.
    pub fn marker(&self) -> Option<El> {
        self.held.then(|| {
            let (state, own) = (self.state.clone(), self.key.clone());
            el().key(self.key.clone())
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
                .chain_on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
                    if !on {
                        state.take(s.reborrow(), &own);
                    } else {
                        tx.live_only();
                    }
                }))
        })
    }

    fn build(&self, place: El, control: Option<El>, before: bool) -> Option<El> {
        if control.is_none() && !self.held {
            return None;
        }
        let stop = self.marker();
        let control = control.map(|control| control.key(self.control_key()));
        let place = place.key(format!("{}-place", self.key));
        Some(if before {
            place.children(stop.into_iter().chain(control))
        } else {
            place.children(control.into_iter().chain(stop))
        })
    }

    fn control_key(&self) -> String {
        format!("{}-control", self.key)
    }
}

/// Drops the bottom divider of a built row when it is the last of its list.
pub(super) fn drop_last_divider(mut row: El, index: usize, count: usize) -> El {
    if index + 1 != count {
        return row;
    }
    if row.children.iter().any(|child| child.key_ref() == Some(ROW_DIVIDER_KEY)) {
        row.children.retain(|child| child.key_ref() != Some(ROW_DIVIDER_KEY));
        for child in &mut row.children {
            if child.key_ref() == Some(ROW_RING_KEY) {
                child.set_pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
            }
        }
        row.pb(10.0)
    } else {
        row.border_sides([0.0; 4], Color::TRANSPARENT)
    }
}

/// Adds hover tint, pointer cursor and the inset brand focus ring to a row.
pub fn interactive_row_classes(e: El, k: &Theme) -> El {
    let mut e = press_fill_feel(
        still(e)
            .cursor(Cursor::Pointer)
            .hover_fill(k.tint)
            .no_focus_ring()
            .border_sides([0.0; 4], Color::TRANSPARENT)
            .pb(11.0),
        k.interact,
    );
    let ring = el()
        .key(ROW_RING_KEY)
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(1.0))
        .focus_ring(2.0, -2.0, k.brand)
        .inert()
        .a11y_hidden();
    let divider = el()
        .key(ROW_DIVIDER_KEY)
        .pin(Some(0.0), None, Some(0.0), Some(0.0))
        .h(1.0)
        .fill(k.hairline)
        .inert()
        .a11y_hidden();
    e.children.insert(0, ring);
    e.children.insert(1, divider);
    e
}

/// Applies the phone-sheet row layout: 48-point minimum height, 12-point gap and hover tint.
pub fn sheet_row_classes(e: El, k: &Theme) -> El {
    still(e)
        .mx(-16.0)
        .min_h(48.0)
        .min_w(0.0)
        .cursor(Cursor::Pointer)
        .items_center()
        .gap(12.0)
        .px(16.0)
        .py(6.0)
        .hover_fill(k.tint)
        .focus_ring(2.0, -2.0, k.brand)
}

/// Sets the minimum height of a phone-sheet body: 85% of the viewport less 8.5rem for the sheet header.
pub fn sheet_body_classes(e: El, viewport_height: f32) -> El {
    e.min_h((viewport_height * 0.85 - 136.0).max(0.0))
}

/// Text with its query matches marked in the warning tint with a brand underline.
pub struct MatchedText {
    text: String,
    query: String,
    style: TextStyle,
    ink: Option<Color>,
}

impl MatchedText {
    /// `text` is the full text; `query` marks its matches.
    pub fn new(text: impl Into<String>, query: impl Into<String>) -> MatchedText {
        MatchedText { text: text.into(), query: query.into(), style: BASE, ink: None }
    }

    /// Sets the text style; the default is 14 on 21.
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the text colour; the default is `text_default`.
    pub fn color(mut self, ink: Color) -> Self {
        self.ink = Some(ink);
        self
    }

    /// Builds the text.
    pub fn build(self, k: &Theme) -> El {
        let ink = self.ink.unwrap_or(k.text_default);
        let visible = &self.text;
        if self.query.trim().is_empty() {
            return say(visible, self.style, ink);
        }
        let positions = match_positions(visible, &self.query, false);
        let chars: Vec<char> = visible.chars().collect();
        let visible_len = chars.len();
        let mut offsets = Vec::with_capacity(visible_len + 1);
        let mut at = 0usize;
        offsets.push(0);
        for ch in &chars {
            at += ch.len_utf8();
            offsets.push(at);
        }
        let marked_at = |i: usize| -> bool { i < visible_len && positions.contains(&i) };
        let mut spans = Vec::new();
        let mut decorations = Vec::new();
        let mut start = 0usize;
        let mut marked = false;
        for i in 0..=visible_len {
            let next = marked_at(i);
            if next != marked || i == visible_len {
                if marked && start < i {
                    let range = offsets[start]..offsets[i];
                    let size = self.style.size;
                    spans.push(Span::new(range.start, range.end).color(k.text_strong));
                    decorations.push(mark_bg(range.clone(), size, k));
                    decorations.push(
                        TextDecoration::underline(range)
                            .color(k.brand)
                            .thickness(whole_pixels(size * 0.0625))
                            .offset(2.0 - size * 348.0 / 2048.0),
                    );
                }
                start = i;
                marked = next;
            }
        }
        let mut e = say(visible, self.style, ink);
        if !spans.is_empty() {
            e = e.spans(spans).text_decorations(decorations).span_radius(2.0);
        }
        e
    }
}

/// A filename with one middle ellipsis that reserves its extension and compound suffix.
pub struct ArtifactsFileLabel {
    name: String,
    query: String,
    style: TextStyle,
    ink: Option<Color>,
    key: String,
}

impl ArtifactsFileLabel {
    /// `key` names the box that caps the label at its parent's width; `name` is the full filename.
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> ArtifactsFileLabel {
        ArtifactsFileLabel { key: key.into(), name: name.into(), query: String::new(), style: BASE, ink: None }
    }

    /// Marks matches of `query` in the visible filename.
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    /// Sets the text style; the default is 14 on 21.
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the text colour; the default is `text_default`.
    pub fn color(mut self, ink: Color) -> Self {
        self.ink = Some(ink);
        self
    }

    /// Builds the truncated label; give it a width or `grow` in its row to let it shrink.
    pub fn build(self, k: &Theme) -> El {
        let ink = self.ink.unwrap_or(k.text_default);
        let tail = file_label_tail(&self.key, &self.name, self.style);
        let mut e = say(self.name.clone(), self.style, ink).truncate_middle_with(MiddleTruncate::tail(tail));
        if !self.query.trim().is_empty() {
            let positions = match_positions(&self.name, &self.query, true);
            let spans = marked_spans(&self.name, &positions, ink, k, self.style.size);
            if !spans.spans.is_empty() {
                e = e.spans(spans.spans).text_decorations(spans.decorations).span_radius(2.0);
            }
        }
        let e = e.help_when_truncated(self.name.clone());
        // The box is the whole name, capped at the width of its parent. A shortened name fills
        // that cap, so the width read from the box does not depend on the shortened text.
        col().max_w_frac(1.0).key(self.key).child(e)
    }
}

/// The number of trailing graphemes that a filename keeps at the width of the element `key`.
/// Before the first layout, it is the count from `filename_tail`.
pub(crate) fn file_label_tail(key: &str, name: &str, style: TextStyle) -> usize {
    rune::memo::layout_with(key, |rect| rect[2])
        .map(|width| tail_graphemes(name, style, width))
        .unwrap_or_else(|| filename_tail(name))
}

/// Kumo's `shortenFilename` rule: how many trailing graphemes of `name` fit `width` after the
/// head, the ellipsis and a stem. The widths come from measuring text with `style`.
fn tail_graphemes(name: &str, style: TextStyle, width: f32) -> usize {
    let starts = grapheme_starts(name);
    let count = starts.len() - 1;
    if count <= 1 {
        return count;
    }
    let end = name.len();
    let measure = |text: &str| rune::text::measure(text, &[], style, None).0;
    let width_from = |from: usize| measure(&name[from..end]);
    let space = width - measure("…") - 1.0;
    if space <= 0.0 {
        return 0;
    }
    // Reserve the extension, or a compound ending such as .test.tsx, before splitting the space.
    let dot = (1..count).rev().find(|&at| &name[starts[at]..starts[at + 1]] == ".");
    let compound = dot.and_then(|dot| (0..dot).rev().find(|&at| &name[starts[at]..starts[at + 1]] == "."));
    let mut suffix = dot.unwrap_or(count);
    if let (Some(dot), Some(compound)) = (dot, compound)
        && compound > 0
        && dot - compound <= 8
        && width_from(starts[compound]) <= space
    {
        suffix = compound;
    }
    // A stem sign before the ending, when it fits with the first sign.
    if suffix >= 2 && width_from(starts[suffix - 1]) + measure(&name[starts[0]..starts[1]]) <= space {
        suffix -= 1;
    }
    let budget = space.min((space * 0.6).max(width_from(starts[suffix])).max(width_from(starts[count - 1])));
    let (mut left, mut right) = (0, count);
    while left < right {
        let mid = (left + right) / 2;
        if width_from(starts[mid]) <= budget {
            right = mid;
        } else {
            left = mid + 1;
        }
    }
    count - left
}

/// The start byte of each grapheme, then the end. A mark, a zero-width joiner, a variation
/// selector, a skin tone or a second regional indicator joins the grapheme before it.
fn grapheme_starts(name: &str) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut prev: Option<char> = None;
    let mut regional_open = false;
    for (at, ch) in name.char_indices() {
        let regional = is_regional(ch);
        let joins = match prev {
            None => false,
            Some(prev) => prev == '\u{200D}' || is_extender(ch) || (regional && regional_open && is_regional(prev)),
        };
        if !joins {
            starts.push(at);
        }
        regional_open = regional && !joins;
        prev = Some(ch);
    }
    starts.push(name.len());
    starts
}

fn is_extender(ch: char) -> bool {
    matches!(ch,
        '\u{0300}'..='\u{036F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}'
        | '\u{FE00}'..='\u{FE0F}' | '\u{FE20}'..='\u{FE2F}' | '\u{1F3FB}'..='\u{1F3FF}' | '\u{200D}')
}

fn is_regional(ch: char) -> bool {
    ('\u{1F1E6}'..='\u{1F1FF}').contains(&ch)
}

/// Copies `text` and keeps the copied state for `seconds` under `key` once the clipboard took it.
/// A refused copy opens the manual-copy dialog with `text` instead.
pub fn copy_text(
    ui_lens: rune_headless::Lens<Ui>,
    state_lens: StateLens,
    key: &str,
    text: &str,
    seconds: f64,
    tx: &mut Tx,
) {
    let key = key.to_owned();
    let hand = text.to_owned();
    let hole = Rc::clone(&ui_lens);
    Ui::copy_then(text, tx, move |mut s, tx, worked| {
        if worked {
            let ui = hole(s.reborrow());
            let due = tx.clock() + seconds;
            ui.copied = Some((key.clone(), due));
            tx.wake_at(due);
        } else {
            clear_copied(hole(s.reborrow()), &key);
            // The control itself or the wrapper right around it carries the key.
            let owner = tx
                .focused_path()
                .and_then(|path| path.rsplit('/').take(2).find(|part| !part.starts_with('#')).map(str::to_owned));
            // All selected from the end, so that the field shows the start of a long text.
            let mut edit = rune::TextEdit::new(&hand);
            edit.set_selection(hand.len(), 0);
            state_lens(s.reborrow()).copy_failed = super::state::CopyFailure { open: true, edit, owner };
        }
    });
}

/// True while `key` is showing copied feedback.
pub fn is_copied(ui: &Ui, key: &str) -> bool {
    ui.is_copied(key)
}

/// Clears the copied feedback for `key`.
pub fn clear_copied(ui: &mut Ui, key: &str) {
    if ui.is_copied(key) {
        ui.copied = None;
    }
}

/// A spinner with a label under it, for a view that is loading.
pub struct ArtifactsLoading<'a> {
    label: Option<String>,
    labels: Option<&'a Labels>,
}

impl<'a> ArtifactsLoading<'a> {
    /// The default label is `Labels::loading`.
    pub fn new() -> ArtifactsLoading<'a> {
        ArtifactsLoading { label: None, labels: None }
    }

    /// Replaces the label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Uses `labels` for the default copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Builds the loading state.
    pub fn build(self, k: &Theme) -> El {
        let label = self.label.unwrap_or_else(|| labels_or(self.labels).loading.clone());
        col()
            .role("status")
            .items_center()
            .gap(8.0)
            .px(20.0)
            .py(36.0)
            .child(Loader::new().build(k))
            .child(say_pretty(label, SM, k.text_subtle).wrap().align(rune::Align::Center))
    }
}

impl Default for ArtifactsLoading<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// A skeleton bar with a fixed width and a 1.5-second shimmer.
pub struct ArtifactsSkeletonShape {
    width: f32,
    delay: f64,
    size: Option<(f32, f32)>,
    radius: Option<f32>,
}

impl ArtifactsSkeletonShape {
    /// A bar 100% of its box wide.
    pub fn new() -> ArtifactsSkeletonShape {
        ArtifactsSkeletonShape { width: 100.0, delay: 0.0, size: None, radius: None }
    }

    /// Width in percent of its box, rounded to a whole percent.
    pub fn width(mut self, percent: f32) -> Self {
        self.width = percent;
        self
    }

    /// Seconds before the shimmer starts.
    pub fn delay(mut self, seconds: f64) -> Self {
        self.delay = seconds;
        self
    }

    /// Fixed width and height in points, such as 16 by 16 for a dot.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Some((width, height));
        self
    }

    /// Corner radius in points.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Builds the bar.
    pub fn build(self, k: &Theme) -> El {
        let percent = self.width.round().clamp(0.0, 100.0);
        let mut e = SkeletonLine::new()
            .min_width(percent)
            .max_width(percent)
            .min_duration(1.5)
            .max_duration(1.5)
            .min_delay(self.delay)
            .max_delay(self.delay)
            .build(k);
        if let Some((width, height)) = self.size {
            e = e.w(width).h(height);
        }
        if let Some(radius) = self.radius {
            e = e.radius(radius).clip_rounded(radius);
        }
        e
    }
}

impl Default for ArtifactsSkeletonShape {
    fn default() -> Self {
        Self::new()
    }
}

/// One text line tall, holding a skeleton bar.
pub struct ArtifactsSkeletonText {
    width: f32,
    size: Size,
    delay: f64,
}

impl ArtifactsSkeletonText {
    /// `width` is in percent of the box; size the box with `grow` or a width.
    pub fn new(width: f32) -> ArtifactsSkeletonText {
        ArtifactsSkeletonText { width, size: Size::Sm, delay: 0.0 }
    }

    /// `Size::Xs` is 12 on 16, `Size::Sm` 13 on 18.57 and `Size::Base` 14 on 21.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Seconds before the shimmer starts.
    pub fn delay(mut self, seconds: f64) -> Self {
        self.delay = seconds;
        self
    }

    /// Builds the line.
    pub fn build(self, k: &Theme) -> El {
        let style = match self.size {
            Size::Xs => XS,
            Size::Sm => SM,
            Size::Base | Size::Lg => BASE,
        };
        row()
            .min_w(0.0)
            .h(style.line_px())
            .items_center()
            .child(ArtifactsSkeletonShape::new().width(self.width).delay(self.delay).build(k))
    }
}

/// Wraps a view's skeleton, with the loading label for screen readers.
pub struct ArtifactsSkeleton<'a> {
    label: Option<String>,
    labels: Option<&'a Labels>,
    children: Vec<El>,
}

impl<'a> ArtifactsSkeleton<'a> {
    /// The default label is `Labels::loading`.
    pub fn new() -> ArtifactsSkeleton<'a> {
        ArtifactsSkeleton { label: None, labels: None, children: Vec::new() }
    }

    /// Replaces the screen-reader label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Uses `labels` for the default copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Adds skeleton content, hidden from screen readers.
    pub fn child(mut self, e: El) -> Self {
        self.children.push(e);
        self
    }

    /// Builds the busy wrapper.
    pub fn build(self, _k: &Theme) -> El {
        let label = self.label.unwrap_or_else(|| labels_or(self.labels).loading.clone());
        col().role("status").label(label).busy(true).child(col().a11y_hidden().children(self.children))
    }
}

impl Default for ArtifactsSkeleton<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `count` skeleton rows from `row(index)` in a list.
pub struct ArtifactsSkeletonRows {
    rows: Vec<El>,
}

impl ArtifactsSkeletonRows {
    /// Builds `count` rows by calling `row(index)`.
    pub fn new(count: usize, row: impl Fn(usize) -> El) -> ArtifactsSkeletonRows {
        ArtifactsSkeletonRows { rows: (0..count).map(row).collect() }
    }

    /// Builds the list; the last row drops its bottom divider.
    pub fn build(self, _k: &Theme) -> El {
        let total = self.rows.len();
        let items = self.rows.into_iter().enumerate().map(|(index, row)| {
            let row = drop_last_divider(row, index, total);
            el().key(index.to_string()).role("listitem").position_in_set(index + 1, total).child(row)
        });
        list_classes(col()).role("list").children(items)
    }
}

/// A centred empty state drawn directly on the surrounding surface.
pub struct ArtifactsEmpty {
    icon: Option<El>,
    title: String,
    description: Option<String>,
    contents: Option<El>,
}

impl ArtifactsEmpty {
    /// `title` is the heading; add a description, icon and actions as needed.
    pub fn new(title: impl Into<String>) -> ArtifactsEmpty {
        ArtifactsEmpty { icon: None, title: title.into(), description: None, contents: None }
    }

    /// An element above the title, such as a 32-point icon.
    pub fn icon(mut self, icon: El) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The secondary text under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Buttons or a command under the text.
    pub fn contents(mut self, contents: El) -> Self {
        self.contents = Some(contents);
        self
    }

    /// Builds the empty state with 64-point vertical padding and no border or fill.
    pub fn build(self, k: &Theme) -> El {
        let heading = if self.description.is_some() {
            say_pretty(self.title, weight(LG, 600.0), k.text_default)
        } else {
            say_pretty(self.title, BASE, k.text_subtle)
        };
        let heading = heading.role("heading").level(2).align(rune::Align::Center).wrap().wrap_anywhere();
        let mut words = col().items_center().gap(10.0).child(heading);
        if let Some(description) = self.description {
            words = words
                .child(say_pretty(description, BASE, k.text_subtle).wrap().align(rune::Align::Center).max_w(560.0));
        }
        col()
            .w_full()
            .items_center()
            .gap(16.0)
            .px(24.0)
            .py(64.0)
            .children(self.icon)
            .child(words)
            .children(self.contents)
    }
}

/// The whole view failed; only recognized reasons are translated.
pub struct ArtifactsErrorState<'a> {
    title: Option<String>,
    error: Option<&'a ArtifactsError>,
    retry: Option<TxHandler>,
    retrying: bool,
    actions: Option<El>,
    labels: Option<&'a Labels>,
}

impl<'a> ArtifactsErrorState<'a> {
    /// Starts with the default error copy.
    pub fn new() -> ArtifactsErrorState<'a> {
        ArtifactsErrorState { title: None, error: None, retry: None, retrying: false, actions: None, labels: None }
    }

    /// What failed, as the user would say it.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The error to explain.
    pub fn error(mut self, error: &'a ArtifactsError) -> Self {
        self.error = Some(error);
        self
    }

    /// Shows "Try again" unless the error is denied, a size limit or a search limit.
    pub fn on_retry<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.retry = Some(handler.into_tx_handler());
        self
    }

    /// Shows the retry button loading.
    pub fn retrying(mut self, retrying: bool) -> Self {
        self.retrying = retrying;
        self
    }

    /// Extra actions beside "Try again".
    pub fn actions(mut self, actions: El) -> Self {
        self.actions = Some(actions);
        self
    }

    /// Uses `labels` for the copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Builds the alert state.
    pub fn build(self, k: &Theme) -> El {
        let labels = labels_or(self.labels);
        let code = self.error.and_then(|error| error.code.as_ref()).map(ErrorCode::as_str);
        let denied = self.error.is_some_and(|error| error.is_access_denied());
        let quota = self.error.and_then(|error| error.quota_message());
        let search_limit = code.as_deref() == Some("SEARCH_LIMIT");
        let missing = matches!(code.as_deref(), Some("NOT_FOUND") | Some("404"));
        let description = if denied {
            labels.access_denied.clone()
        } else if let Some(quota) = quota {
            quota
        } else if search_limit {
            labels.search_too_large.clone()
        } else if missing {
            labels.missing_resource.clone()
        } else {
            labels.temporarily_unavailable.clone()
        };
        let size_limit = self.error.is_some_and(|error| error.is_size_limit());
        let retry = if !denied && !size_limit && !search_limit { self.retry } else { None };
        let title = if denied {
            labels.permission_denied.clone()
        } else if search_limit {
            labels.search_unavailable.clone()
        } else {
            self.title.unwrap_or_else(|| labels.something_went_wrong.clone())
        };
        let contents = if self.actions.is_some() || retry.is_some() {
            let mut actions = row().flex_wrap().items_center().justify_center().gap(8.0);
            if let Some(extra) = self.actions {
                actions = actions.child(extra);
            }
            if let Some(retry) = retry {
                actions = actions.child(
                    Button::new(labels.try_again.clone())
                        .variant(ButtonVariant::Secondary)
                        .size(Size::Sm)
                        .loading(self.retrying)
                        .on_press(retry)
                        .build(k),
                );
            }
            Some(actions)
        } else {
            None
        };
        let mut empty =
            ArtifactsEmpty::new(title).icon(glyph(&icons::WARNING, 32.0, k.text_default)).description(description);
        if let Some(contents) = contents {
            empty = empty.contents(contents);
        }
        col().w_full().min_w(0.0).role("alert").child(empty.build(k))
    }
}

impl Default for ArtifactsErrorState<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// An error banner shown beside data that is still on screen.
pub struct ArtifactsErrorBanner<'a> {
    title: Option<String>,
    error: Option<&'a ArtifactsError>,
    retry: Option<TxHandler>,
    retrying: bool,
    labels: Option<&'a Labels>,
}

impl<'a> ArtifactsErrorBanner<'a> {
    /// Starts with the default banner copy.
    pub fn new() -> ArtifactsErrorBanner<'a> {
        ArtifactsErrorBanner { title: None, error: None, retry: None, retrying: false, labels: None }
    }

    /// What failed, as the user would say it.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The error to explain.
    pub fn error(mut self, error: &'a ArtifactsError) -> Self {
        self.error = Some(error);
        self
    }

    /// Shows "Try again" and uses the refresh-failed title.
    pub fn on_retry<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.retry = Some(handler.into_tx_handler());
        self
    }

    /// Shows the retry button loading.
    pub fn retrying(mut self, retrying: bool) -> Self {
        self.retrying = retrying;
        self
    }

    /// Uses `labels` for the copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Builds the compact error banner in a 16-point padded wrapper.
    pub fn build(self, k: &Theme) -> El {
        let labels = labels_or(self.labels);
        let quota = self.error.and_then(|error| error.quota_message());
        let title = if self.retry.is_some() {
            labels.refresh_failed.clone()
        } else {
            self.title.unwrap_or_else(|| labels.something_went_wrong.clone())
        };
        let text_style = SM.lh(17.875);
        let mut words = row().min_w(0.0).flex_wrap().items_baseline().gaps(0.0, 6.0).child(say(
            title,
            weight(text_style, 500.0),
            k.text_danger,
        ));
        if let Some(quota) = quota {
            words = words.child(say(quota, text_style, k.text_danger));
        }
        let mut inner = row().min_w(0.0).grow(1.0).shrink().items_center().justify_between().gap(8.0).child(words);
        if let Some(retry) = self.retry {
            inner = inner.child(banner_action(&labels.try_again, self.retrying, retry, k, k.danger, k.text_danger));
        }
        let banner = still(row())
            .role("alert")
            .w_full()
            .items_center()
            .gap(8.0)
            .radius(6.0)
            .px(12.0)
            .py(8.0)
            .fill(k.danger_tint)
            .child(row().shrink().items_center().h(16.25).child(glyph(
                &icons::WARNING_CIRCLE_FILL,
                13.0,
                k.text_danger,
            )))
            .child(inner);
        col().w_full().padding(16.0).child(banner)
    }
}

impl Default for ArtifactsErrorBanner<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Options for [`resource_state`].
pub struct ResourceStateOptions<'a> {
    title: String,
    loading_label: Option<String>,
    skeleton: Option<El>,
    retry: Option<TxHandler>,
    labels: Option<&'a Labels>,
}

impl<'a> ResourceStateOptions<'a> {
    /// `title` names the failed resource.
    pub fn new(title: impl Into<String>) -> ResourceStateOptions<'a> {
        ResourceStateOptions { title: title.into(), loading_label: None, skeleton: None, retry: None, labels: None }
    }

    /// Replaces the loading label.
    pub fn loading_label(mut self, label: impl Into<String>) -> Self {
        self.loading_label = Some(label.into());
        self
    }

    /// The view's skeleton, shown while loading instead of a spinner.
    pub fn skeleton(mut self, skeleton: El) -> Self {
        self.skeleton = Some(skeleton);
        self
    }

    /// The retry action for the error state.
    pub fn on_retry<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.retry = Some(handler.into_tx_handler());
        self
    }

    /// Uses `labels` for the copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }
}

/// Shows a resource's loading or error state, or `None` once it has data.
pub fn resource_state<T>(resource: Option<&Resource<T>>, options: ResourceStateOptions<'_>, k: &Theme) -> Option<El> {
    if let Some(resource) = resource {
        if resource.data.is_some() {
            return None;
        }
        if let Some(error) = &resource.error {
            let mut state = ArtifactsErrorState::new().title(options.title).error(error).retrying(resource.fetching);
            if let Some(labels) = options.labels {
                state = state.labels(labels);
            }
            if let Some(retry) = options.retry {
                state = state.on_retry(retry);
            }
            return Some(state.build(k));
        }
    }
    if let Some(skeleton) = options.skeleton {
        let mut state = ArtifactsSkeleton::new().child(skeleton);
        if let Some(label) = options.loading_label {
            state = state.label(label);
        }
        if let Some(labels) = options.labels {
            state = state.labels(labels);
        }
        return Some(state.build(k));
    }
    let mut state = ArtifactsLoading::new();
    if let Some(label) = options.loading_label {
        state = state.label(label);
    }
    if let Some(labels) = options.labels {
        state = state.labels(labels);
    }
    Some(state.build(k))
}

/// A failed reload while old data stays on screen.
pub fn stale_error<T>(
    resource: Option<&Resource<T>>,
    title: &str,
    retry: Option<TxHandler>,
    labels: Option<&Labels>,
    k: &Theme,
) -> Option<El> {
    let resource = resource.filter(|resource| resource.data.is_some())?;
    let error = resource.error.as_ref()?;
    let mut banner = ArtifactsErrorBanner::new().title(title).error(error).retrying(resource.fetching);
    if let Some(labels) = labels {
        banner = banner.labels(labels);
    }
    if let Some(retry) = retry {
        banner = banner.on_retry(retry);
    }
    Some(banner.build(k).pb(0.0))
}

/// A failed page-one reload while the list stays on screen.
pub fn stale_list_error<T>(
    list: Option<&ListResource<T>>,
    title: &str,
    retry: Option<TxHandler>,
    labels: Option<&Labels>,
    k: &Theme,
) -> Option<El> {
    let list = list?;
    let error = list.error.as_ref()?;
    if list.data.as_ref().is_none_or(|page| page.items.is_empty()) {
        return None;
    }
    if list.failed == Some(LoadFailure::More) {
        return None;
    }
    let mut banner = ArtifactsErrorBanner::new().title(title).error(error).retrying(list.fetching);
    if let Some(labels) = labels {
        banner = banner.labels(labels);
    }
    if let Some(retry) = retry {
        banner = banner.on_retry(retry);
    }
    Some(banner.build(k))
}

/// The footer of a paginated list: Load more, Loading or retry the next page.
pub struct ArtifactsListFooter<'a, T> {
    list: Option<&'a ListResource<T>>,
    title: String,
    disabled: bool,
    retry_label: Option<String>,
    retry_icon: Option<IconSource>,
    retry: Option<TxHandler>,
    load_more: Option<TxHandler>,
    stop: Option<FocusStop>,
    labels: Option<&'a Labels>,
}

impl<'a, T> ArtifactsListFooter<'a, T> {
    /// `title` names a failed continuation for screen readers.
    pub fn new(list: Option<&'a ListResource<T>>, title: impl Into<String>) -> ArtifactsListFooter<'a, T> {
        ArtifactsListFooter {
            list,
            title: title.into(),
            disabled: false,
            retry_label: None,
            retry_icon: None,
            retry: None,
            load_more: None,
            stop: None,
            labels: None,
        }
    }

    /// Disables the button, such as while a search is pending.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Replaces the retry label.
    pub fn retry_label(mut self, label: impl Into<String>) -> Self {
        self.retry_label = Some(label.into());
        self
    }

    /// Shows an icon on the retry button.
    pub fn retry_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.retry_icon = Some(icon.into());
        self
    }

    /// Runs when a failed continuation is retried.
    pub fn on_retry<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.retry = Some(handler.into_tx_handler());
        self
    }

    /// Runs when the next page is requested.
    pub fn on_load_more<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.load_more = Some(handler.into_tx_handler());
        self
    }

    /// Uses `labels` for the copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Keeps the place of the button for the keyboard with a held stop.
    pub fn stop(mut self, stop: FocusStop) -> Self {
        self.stop = Some(stop);
        self
    }

    /// Builds the footer, or `None` when the list has no more pages.
    pub fn build(self, k: &Theme) -> Option<El> {
        let list = self.list?;
        let page = list.data.as_ref()?;
        if !page.has_more {
            return self.stop.as_ref().and_then(|stop| stop.around(col().w_full(), None));
        }
        let labels = labels_or(self.labels);
        let failed_more = list.failed == Some(LoadFailure::More) && list.error.is_some();
        let fetching = list.fetching;
        let mut footer = footer_classes(row(), k);
        if failed_more && !fetching {
            footer = footer.child(el().role("alert").label(self.title.clone()));
        }
        let label = if fetching {
            labels.loading.clone()
        } else if failed_more {
            self.retry_label.clone().unwrap_or_else(|| labels.retry_page.clone())
        } else {
            labels.load_more.clone()
        };
        let mut button = Button::new(label)
            .variant(ButtonVariant::Secondary)
            .size(Size::Sm)
            .disabled(self.disabled)
            .loading(fetching);
        if failed_more
            && !fetching
            && let Some(icon) = self.retry_icon
        {
            button = button.icon(icon);
        }
        let handler = if failed_more { self.retry } else { self.load_more };
        if let Some(handler) = handler {
            button = match &self.stop {
                Some(stop) => button.on_press(stop.on_press(handler)),
                None => button.on_press(handler),
            };
        }
        let footer = footer.child(button.build(k));
        match &self.stop {
            Some(stop) => stop.around(col().w_full(), Some(footer)),
            None => Some(footer),
        }
    }
}

/// Moves focus between list rows on Arrow Up, Arrow Down, Home and End.
///
/// `rows` are the row keys in order and `current` is the focused row's index.
pub fn on_row_key<K: AsRef<str>>(event: &KeyEvent, rows: &[K], current: usize, tx: &mut Tx) -> bool {
    if rows.is_empty() || current >= rows.len() {
        return false;
    }
    let next = match event.key {
        Key::Home => 0,
        Key::End => rows.len() - 1,
        Key::Down => (current + 1).min(rows.len() - 1),
        Key::Up => current.saturating_sub(1),
        _ => return false,
    };
    let key = rows[next].as_ref().to_owned();
    tx.focus(key.clone(), true);
    if event.key == Key::End {
        tx.scroll_to_bottom_instant(key);
    } else {
        tx.scroll_into_view(key);
    }
    true
}

/// A folder's entries as rows, windowed above 25 entries and navigable with the arrow keys.
pub struct DirectoryRows<'a> {
    entries: &'a [TreeEntry],
    render: Option<EntryRender>,
    current: Option<String>,
    key: Option<String>,
    row_height: f32,
}

impl<'a> DirectoryRows<'a> {
    /// `entries` are the folder's entries, in order.
    pub fn new(entries: &'a [TreeEntry]) -> DirectoryRows<'a> {
        DirectoryRows { entries, render: None, current: None, key: None, row_height: 40.0 }
    }

    /// Builds one row for an entry; give it a width or `grow` in its row to fill the line.
    pub fn render<F: Fn(&TreeEntry) -> El + 'static>(mut self, render: F) -> Self {
        self.render = Some(Rc::new(render));
        self
    }

    /// The entry name to reveal once when the list opens.
    pub fn current(mut self, name: impl Into<String>) -> Self {
        self.current = Some(name.into());
        self
    }

    /// A unique key for this list; change it to reset scrolling when the folder changes.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Builds the list; rows receive keys `"{key}-row-{index}"`.
    pub fn build(self, _k: &Theme) -> El {
        let render = self.render.unwrap_or_else(|| Rc::new(|_| el()));
        let list_key = self.key.unwrap_or_else(|| "directory-rows".to_owned());
        let entries: Rc<Vec<TreeEntry>> = Rc::new(self.entries.to_vec());
        let count = entries.len();
        let windowed = count > 25;
        let current = self.current.clone();
        let mut list = if windowed {
            let keys = Rc::clone(&entries);
            let rows = Rc::clone(&entries);
            let nav = Rc::clone(&entries);
            let render = Rc::clone(&render);
            let prefix = list_key.clone();
            list_classes(col()).key(list_key.clone()).role("list").growth(GrowthSpec::default()).virtual_rows_erased(
                count,
                self.row_height,
                move |_: StateRef<'_>, index| Cow::Owned(keys[index].name.clone()),
                move |_: StateRef<'_>, index| {
                    directory_row(&rows[index], index, count, &prefix, Rc::clone(&nav), &render, true)
                },
            )
        } else {
            let mut list = list_classes(col()).key(list_key.clone()).role("list");
            for (index, entry) in entries.iter().enumerate() {
                list = list.child(directory_row(entry, index, count, &list_key, Rc::clone(&entries), &render, false));
            }
            list
        };
        if windowed
            && let Some(current) = current
            && let Some(index) = entries.iter().position(|entry| entry.name == current)
        {
            let scope = list_key.clone();
            let row_key = entries[index].name.clone();
            list = list.on_mount_any(move |tx| tx.scroll_into_view_in(scope.clone(), row_key.clone()));
        }
        list
    }
}

/// A titled group of rows in a phone sheet; renders nothing when empty.
pub struct ArtifactsSheetGroup {
    title: String,
    children: Vec<El>,
}

impl ArtifactsSheetGroup {
    /// `title` is the quiet group heading.
    pub fn new(title: impl Into<String>) -> ArtifactsSheetGroup {
        ArtifactsSheetGroup { title: title.into(), children: Vec::new() }
    }

    /// Adds rows.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the group, or `None` when it has no rows.
    pub fn build(self, k: &Theme) -> Option<El> {
        if self.children.is_empty() {
            return None;
        }
        Some(
            col()
                .child(say(self.title, weight(XS, 500.0), k.text_subtle).pt(12.0).pb(4.0))
                .child(col().children(self.children)),
        )
    }
}

/// The trigger key of an [`ArtifactsSearchMorph`].
pub fn search_morph_trigger_key(key: &str) -> String {
    format!("{key}-trigger")
}

/// The input key of an [`ArtifactsSearchMorph`].
pub fn search_morph_input_key(key: &str) -> String {
    format!("{key}-input")
}

enum OpenWidth {
    Points(f32),
    Fill,
}

/// A search button that grows into a field over 200 ms on the emphasized curve.
pub struct ArtifactsSearchMorph<'a> {
    key: String,
    open: bool,
    busy: bool,
    disabled: bool,
    edit: &'a TextEdit,
    lens: Option<EditLens>,
    label: String,
    placeholder: Option<String>,
    cancel_label: String,
    open_width: OpenWidth,
    follows_cell: bool,
    open_change: Option<crate::base::On<bool>>,
    key_handler: Option<KeyHandler>,
}

impl<'a> ArtifactsSearchMorph<'a> {
    /// `key` names the trigger, input and cancel button; `edit` holds the search text.
    pub fn new(key: impl Into<String>, open: bool, edit: &'a TextEdit) -> ArtifactsSearchMorph<'a> {
        ArtifactsSearchMorph {
            key: key.into(),
            open,
            busy: false,
            disabled: false,
            edit,
            lens: None,
            label: String::new(),
            placeholder: None,
            cancel_label: String::new(),
            open_width: OpenWidth::Points(256.0),
            follows_cell: false,
            open_change: None,
            key_handler: None,
        }
    }

    /// Names the button and the field.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The placeholder in the open field.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Names the close button.
    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// The field's width in points when open; 256 by default.
    pub fn open_width(mut self, points: f32) -> Self {
        self.open_width = OpenWidth::Points(points);
        self
    }

    /// Whether an open field follows a change of its cell's width at once, rather than animating it.
    pub fn follows_cell(mut self, follows: bool) -> Self {
        self.follows_cell = follows;
        self
    }

    /// Fills the free space in its row when open.
    pub fn open_fill(mut self) -> Self {
        self.open_width = OpenWidth::Fill;
        self
    }

    /// Shows a spinner instead of the magnifying glass.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Disables the control and dims it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Where the search text lives in your state.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.lens = Some(EditLens::new(f));
        self
    }

    /// Runs with the new open state.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.open_change = Some(on(f));
        self
    }

    /// Keys in the field other than Escape; returning `true` consumes the key.
    pub fn on_key<S: 'static>(mut self, f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static) -> Self {
        self.key_handler = Some(KeyHandler::new(f));
        self
    }

    /// Builds the morph.
    pub fn build(self, k: &Theme) -> El {
        let key = self.key;
        let trigger_key = search_morph_trigger_key(&key);
        let input_key = search_morph_input_key(&key);
        let face_key = key.clone();
        let ring_field = input_key.clone();
        let curve = morph_curve();
        let quick = Curve::tween_proportional(0.15, EASE_OUT);
        let input_curve = Curve::tween_proportional(0.15, EASE);
        let open = self.open;
        let disabled = self.disabled;
        let open_change_trigger = self.open_change.clone();
        let input_key_trigger = input_key.clone();
        let press_trigger = TxHandler::from_erased(move |mut s, tx| {
            if !open && let Some(f) = &open_change_trigger {
                f(true).call(s.reborrow(), tx);
            }
            tx.focus(input_key_trigger.clone(), false);
        });
        let open_change_close = self.open_change;
        let lens_close = self.lens.clone();
        let trigger_key_close = trigger_key.clone();
        let close: CloseHandler = Rc::new(move |mut s, tx| {
            if let Some(lens) = &lens_close {
                lens.call(s.reborrow()).replace_text("");
            }
            if let Some(f) = &open_change_close {
                f(false).call(s.reborrow(), tx);
            }
            let ring = tx.by_keys();
            tx.focus(trigger_key_close.clone(), ring);
        });
        let cancel_press = {
            let close = Rc::clone(&close);
            TxHandler::from_erased(move |s, tx| close(s, tx))
        };
        let on_key = self.key_handler;
        let input_key_handler = {
            let close = Rc::clone(&close);
            KeyHandler::from_erased(move |s, event: &KeyEvent, tx| {
                if event.key == Key::Escape {
                    close(s, tx);
                    true
                } else if let Some(handler) = &on_key {
                    handler.call(s, event, tx)
                } else {
                    false
                }
            })
        };
        let ink = if open { k.text_subtle } else { k.text_default };
        let icon = if self.busy {
            spinner(14.0, ink).role("status").label("Loading").busy(true)
        } else {
            glyph(&icons::MAGNIFYING_GLASS, 14.0, ink)
        };
        let size = if open { 16.0 } else { 26.0 };
        let mut trigger_body = still(row())
            .key(trigger_key.clone())
            .preserve_focus_on_press(true)
            .size(size, size)
            .items_center()
            .justify_center()
            .shrink()
            .motion(Spring::NONE)
            .frame_motion(Anim::INSTANT)
            .transition(Transition::none())
            .cursor(if open { Cursor::Default } else { Cursor::Pointer })
            .no_focus_ring()
            .child(icon);
        if !disabled && !open {
            trigger_body = press_surface(trigger_body.radius(6.0), k.interact, false);
        }
        let mut trigger =
            headless::Button::new(trigger_body).label(self.label.clone()).expanded(open).disabled(disabled);
        if !disabled {
            trigger = trigger.on_press(press_trigger);
        }
        let mut trigger = trigger.build().help(self.label.clone());
        if open {
            trigger = trigger.focusable(false);
        }

        let placeholder = self.placeholder.unwrap_or_default();
        let input_key_for_layout = input_key.clone();
        let mut input = bare(self.edit, XS, k, &placeholder)
            .key(input_key)
            .label(self.label.clone())
            .placeholder(placeholder, k.text_subtle)
            .role("searchbox")
            .spellcheck(false)
            .autocapitalize(Autocapitalize::None)
            .autocorrect(false)
            .busy(self.busy)
            .ml(if open { 6.0 } else { 0.0 })
            .opacity(if open { 1.0 } else { 0.0 })
            .opacity_motion(input_curve)
            .frame_motion(Anim::INSTANT)
            .on_input_key_handler(input_key_handler);
        if open {
            let focus_key = input_key_for_layout;
            let focus_lens = self.lens.clone();
            input = input.on_layout_handler(LayoutHandler::from_erased(move |mut s, _, tx| {
                let focused = focus_lens.as_ref().is_some_and(|lens| lens.call(s.reborrow()).focused);
                if !focused {
                    tx.focus(focus_key.clone(), false);
                } else {
                    tx.live_only();
                }
            }));
        }
        if let Some(lens) = self.lens {
            input = input.on_edit_handler(lens);
        }
        if open {
            input = input.grow(1.0).shrink().min_w(0.0);
        } else {
            input = input.w(0.0).grow(0.0).a11y_hidden();
        }

        let mut cancel_body = row()
            .key(format!("{key}-cancel"))
            .preserve_focus_on_press(true)
            .motion(Spring::NONE)
            .frame_motion(Anim::INSTANT)
            .h(if open { 20.0 } else { 12.0 })
            .w(if open { 20.0 } else { 0.0 })
            .animated_width(if open { 20.0 } else { 0.0 }, quick)
            .ml(if open { 2.0 } else { 0.0 })
            .items_center()
            .justify_center()
            .radius(4.0)
            .scale(if open { 1.0 } else { 0.75 })
            .scale_motion(Anim::INSTANT)
            .opacity(if open { 1.0 } else { 0.0 })
            .opacity_motion(quick)
            .hover_fill(if open { k.tint } else { Color::TRANSPARENT })
            .hover_group_pointer()
            .child(glyph(&icons::X, 12.0, k.text_subtle).group_color(k.text_default));
        if open && !disabled {
            cancel_body = press_surface(cancel_body, k.interact, false);
        }
        let mut cancel = headless::Button::new(focus_ring(cancel_body, k))
            .label(self.cancel_label.clone())
            .disabled(!open || disabled);
        if open && !disabled {
            cancel = cancel.on_press(cancel_press);
        }
        let mut cancel = cancel.build().help(self.cancel_label.clone());
        if !open {
            cancel = cancel.a11y_hidden().inert();
        }

        let mut container = row()
            .key(key)
            .h(26.0)
            .shrink()
            .radius(6.0)
            .fill(Color::TRANSPARENT)
            .hover_fill(k.tint)
            .hover_motion(curve, curve)
            .transition(Transition::none())
            .animated_changes();
        container = match self.open_width {
            OpenWidth::Points(points) if open => {
                let width = if self.follows_cell { Anim::INSTANT } else { curve };
                container.frame_motion(Anim::INSTANT).w(points).animated_width(points, width)
            }
            // Kumo's `flex-1` has no width to animate to, so it lands at once.
            OpenWidth::Fill if open => container.grow(1.0).shrink().min_w(0.0).frame_motion(Anim::INSTANT),
            _ => container.w(26.0).frame_motion(Anim::INSTANT).animated_width(26.0, curve),
        };
        container = if open {
            container.focus_within_ring(1.0, 0.0, k.brand).focus_within_ring_except(ring_field)
        } else {
            container.focus_visible_within_ring(1.0, 0.0, k.brand)
        };
        if disabled {
            container = container.layer_opacity(0.5).inert();
        }
        let mut inside = row()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .h_full()
            .items_center()
            .transition(Transition::none())
            .clip_rounded(6.0)
            .pl(if open { 8.0 } else { 0.0 })
            .pr(if open { 2.0 } else { 0.0 })
            .frame_motion(Anim::INSTANT);
        if !open {
            inside = inside.justify_center();
        }
        // Rune can only spring a fill or a ring, so the open field's faces fade over the closed button.
        let focused = self.edit.focused;
        let face = |name: &str, shown: bool, ring: Color| {
            let face = el()
                .key(format!("{face_key}-{name}"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(6.0)
                .fill(k.base)
                .animated_changes()
                .frame_motion(Anim::INSTANT)
                .opacity(if shown { 1.0 } else { 0.0 })
                .opacity_motion(curve)
                .inert()
                .a11y_hidden();
            ringed(face, 1.0, ring, &[])
        };
        container
            .child(face("face", open, k.line))
            .child(face("face-focus", open && focused, k.brand))
            .child(inside.child(trigger).child(input).child(cancel))
    }
}

/// A compact inline retry for transient file-list failures.
pub struct ArtifactsFileListRetry<'a> {
    retry: Option<TxHandler>,
    retrying: bool,
    labels: Option<&'a Labels>,
}

impl<'a> ArtifactsFileListRetry<'a> {
    /// Starts without a retry action.
    pub fn new() -> ArtifactsFileListRetry<'a> {
        ArtifactsFileListRetry { retry: None, retrying: false, labels: None }
    }

    /// Runs when "Try again" is pressed.
    pub fn on_retry<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.retry = Some(handler.into_tx_handler());
        self
    }

    /// Shows the retry button loading.
    pub fn retrying(mut self, retrying: bool) -> Self {
        self.retrying = retrying;
        self
    }

    /// Uses `labels` for the copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Builds the inline status row.
    pub fn build(self, k: &Theme) -> El {
        let labels = labels_or(self.labels);
        let mut bar = still(row())
            .role("status")
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap(8.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], k.hairline)
            .border_layout()
            .px(16.0)
            .py(8.0)
            .child(say(labels.file_list_inline_error.clone(), XS, k.text_subtle));
        if let Some(retry) = self.retry {
            bar = bar.child(
                Button::new(labels.try_again.clone())
                    .variant(ButtonVariant::Ghost)
                    .size(Size::Sm)
                    .loading(self.retrying)
                    .on_press(retry)
                    .build(k),
            );
        }
        bar
    }
}

impl Default for ArtifactsFileListRetry<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Ranked file matches in pages of 50, with a match count and Show more.
pub struct ArtifactsMatches<'a> {
    key: String,
    paths: Option<&'a [String]>,
    recent: &'a [String],
    query: String,
    precomputed: Option<Vec<String>>,
    row: Option<MatchRow>,
    limit: usize,
    show_more: Option<crate::base::On<usize>>,
    complete: bool,
    folders_read: usize,
    walking: bool,
    keep_searching: Option<TxHandler>,
    footer_inset: f32,
    labels: Option<&'a Labels>,
    row_keys: bool,
}

impl<'a> ArtifactsMatches<'a> {
    /// `paths` are every known path, `recent` breaks ties and `query` is the search text.
    pub fn new(paths: Option<&'a [String]>, recent: &'a [String], query: impl Into<String>) -> ArtifactsMatches<'a> {
        ArtifactsMatches {
            key: "artifacts".into(),
            paths,
            recent,
            query: query.into(),
            precomputed: None,
            row: None,
            limit: 50,
            show_more: None,
            complete: true,
            folders_read: 0,
            walking: false,
            keep_searching: None,
            footer_inset: 0.0,
            labels: None,
            row_keys: true,
        }
    }

    /// The start of its keys. Give each block in a window its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Whether rows without their own arrow-key handler navigate the list (default true).
    pub fn row_keys(mut self, on: bool) -> Self {
        self.row_keys = on;
        self
    }

    /// Builds a row for a matching path.
    pub fn row<F: Fn(&str) -> El + 'static>(mut self, row: F) -> Self {
        self.row = Some(Rc::new(move |_, path| row(path)));
        self
    }

    /// Builds a row for a matching path, also passing its visible row index.
    pub(crate) fn row_indexed<F: Fn(usize, &str) -> El + 'static>(mut self, row: F) -> Self {
        self.row = Some(Rc::new(row));
        self
    }

    /// Reuses matches already computed for `paths` and `query`.
    pub(crate) fn precomputed_matches(mut self, matches: Vec<String>) -> Self {
        self.precomputed = Some(matches);
        self
    }

    /// How many matches are visible; start at 50 and add 50 for Show more.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// Runs with the next limit when "Show more" is pressed.
    pub fn on_show_more<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.show_more = Some(on(f));
        self
    }

    /// False while folder search is still walking.
    pub fn complete(mut self, complete: bool) -> Self {
        self.complete = complete;
        self
    }

    /// Folders read so far, for the incomplete-search message.
    pub fn folders_read(mut self, folders_read: usize) -> Self {
        self.folders_read = folders_read;
        self
    }

    /// Shows the "Keep searching" button loading.
    pub fn walking(mut self, walking: bool) -> Self {
        self.walking = walking;
        self
    }

    /// Runs when "Keep searching" is pressed.
    pub fn on_keep_searching<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.keep_searching = Some(handler.into_tx_handler());
        self
    }

    /// Insets the footer rule from a full-bleed phone-sheet body.
    pub(crate) fn footer_inset(mut self, points: f32) -> Self {
        self.footer_inset = points;
        self
    }

    /// Uses `labels` for the copy.
    pub fn labels(mut self, labels: &'a Labels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Builds the matches, their empty state or the incomplete-folder message.
    pub fn build(self, k: &Theme) -> El {
        let labels = labels_or(self.labels);
        let matches =
            self.precomputed.unwrap_or_else(|| find_paths(self.paths.unwrap_or(&[]), &self.query, self.recent));
        if matches.is_empty() {
            let title = if self.complete {
                labels.no_file_matches(self.query.trim())
            } else {
                labels.no_match_in_folders(self.folders_read)
            };
            let mut empty = ArtifactsEmpty::new(title).icon(glyph(&icons::MAGNIFYING_GLASS, 32.0, k.text_default));
            if !self.complete
                && let Some(keep) = self.keep_searching
            {
                empty = empty.contents(
                    Button::new(labels.keep_searching.clone())
                        .variant(ButtonVariant::Secondary)
                        .size(Size::Sm)
                        .loading(self.walking)
                        .on_press(keep)
                        .build(k),
                );
            }
            return empty.build(k);
        }
        let limit = self.limit.max(1);
        let visible: Vec<&String> = matches.iter().take(limit).collect();
        let render = self.row.unwrap_or_else(|| Rc::new(|_, _| el()));
        let count = visible.len();
        let mut list = list_classes(col()).role("list");
        for (index, path) in visible.iter().enumerate() {
            let row_key = match_row_key(&self.key, index);
            let keys = self.key.clone();
            let row = render(index, path.as_str()).key(row_key.clone());
            let mut item = el().key(index.to_string()).role("listitem").position_in_set(index + 1, count);
            if self.row_keys {
                item = item.on_key_any(move |event, tx| {
                    let next = match event.key {
                        Key::Home => 0,
                        Key::End => count - 1,
                        Key::Down => (index + 1).min(count - 1),
                        Key::Up => index.saturating_sub(1),
                        _ => return false,
                    };
                    let key = match_row_key(&keys, next);
                    tx.focus(key.clone(), true);
                    if event.key == Key::End {
                        tx.scroll_to_bottom_instant(key);
                    } else {
                        tx.scroll_into_view(key);
                    }
                    true
                });
            }
            list = list.child(item.child(row));
        }
        let mut footer = footer_classes(row(), k).flex_wrap().items_center().gap(12.0);
        if self.footer_inset > 0.0 {
            footer = footer.mx(self.footer_inset);
        }
        footer = footer.child(el().role("status").child(say(
            labels.match_count(visible.len(), matches.len()),
            XS,
            k.text_subtle,
        )));
        if visible.len() < matches.len()
            && let Some(show_more) = self.show_more
        {
            let next = limit + 50;
            footer = footer.child(
                Button::new(labels.show_more.clone())
                    .variant(ButtonVariant::Secondary)
                    .size(Size::Sm)
                    .on_press(show_more(next))
                    .build(k),
            );
        }
        if !self.complete
            && let Some(keep) = self.keep_searching
        {
            footer = footer.child(
                Button::new(labels.keep_searching.clone())
                    .variant(ButtonVariant::Secondary)
                    .size(Size::Sm)
                    .loading(self.walking)
                    .on_press(keep)
                    .build(k),
            );
        }
        col().w_full().child(list).child(footer)
    }
}

fn labels_or(labels: Option<&Labels>) -> &Labels {
    labels.unwrap_or(&DEFAULT_LABELS)
}

fn morph_curve() -> Anim {
    Curve::tween_proportional(0.2, Easing::cubic(0.2, 0.0, 0.0, 1.0))
}

const ROW_DIVIDER_KEY: &str = "row-divider";
const ROW_RING_KEY: &str = "row-ring";

fn row_frame(e: El, k: &Theme, divider: bool) -> El {
    let e = still(e).w_full().min_w(0.0).items_center().gap(10.0).px(16.0).py(10.0);
    if divider { e.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout() } else { e }
}

pub(super) fn banner_action(label: &str, loading: bool, press: TxHandler, k: &Theme, accent: Color, ink: Color) -> El {
    let edge = fade(accent, 0.5);
    let hover = fade(accent, 0.1);
    let motion = Curve::tween_proportional(FAST, EASE);
    let mut body = still(row())
        .h(20.0)
        .items_center()
        .justify_center()
        .gap(4.0)
        .px(6.0)
        .radius(4.0)
        .fill(Color::TRANSPARENT)
        .hover_fill(if loading { Color::TRANSPARENT } else { hover })
        .hover_motion(motion, motion);
    if loading {
        body = body.child(spinner(12.0, ink));
    } else {
        body = press_fill_feel(body, fade(accent, 0.18));
    }
    body = body.child(say(label.to_owned(), weight(XS, 500.0), ink).a11y_hidden()).cursor(if loading {
        Cursor::NotAllowed
    } else {
        Cursor::Pointer
    });
    let edge_el = el().pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0)).corners([5.0; 4]).border(1.0, edge).inert();
    let body = focus_line_ring(ringed(body, 0.0, Color::TRANSPARENT, SHADOW_XS).child(edge_el), 5.0, k);
    let mut button = headless::Button::new(focus_ring(body, k)).label(label).disabled(loading);
    if !loading {
        button = button.on_press(press);
    }
    button.build()
}

fn filename_tail(name: &str) -> usize {
    let chars: Vec<char> = name.chars().collect();
    let end = chars.len();
    if end <= 1 {
        return 0;
    }
    let dot = chars.iter().rposition(|&ch| ch == '.').filter(|&dot| dot > 0);
    let compound =
        dot.and_then(|dot| dot.checked_sub(1).and_then(|before| chars[..before].iter().rposition(|&ch| ch == '.')));
    if dot.is_none() {
        let tail = ((end as f32) * 0.6).round().max(1.0).min((end - 1) as f32) as usize;
        return tail.clamp(1, end - 1);
    }
    let mut suffix = dot.unwrap_or(end);
    if let (Some(dot), Some(compound)) = (dot, compound)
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

struct MarkedSpans {
    spans: Vec<Span>,
    decorations: Vec<TextDecoration>,
}

/// The warning background behind matched letters: Inter's ascent 1984 + descent 494 of 2048 at `size`.
fn mark_bg(range: std::ops::Range<usize>, size: f32, k: &Theme) -> TextDecoration {
    let ascent = size * 1984.0 / 2048.0;
    let descent = size * 494.0 / 2048.0;
    TextDecoration::underline(range)
        .color(k.warning_tint)
        .thickness(ascent + descent)
        .offset(-(ascent + size * 348.0 / 2048.0))
}

fn marked_spans(
    text: &str,
    positions: &std::collections::HashSet<usize>,
    ink: Color,
    k: &Theme,
    size: f32,
) -> MarkedSpans {
    let chars: Vec<char> = text.chars().collect();
    let mut offsets = Vec::with_capacity(chars.len() + 1);
    let mut at = 0usize;
    offsets.push(0);
    for ch in &chars {
        at += ch.len_utf8();
        offsets.push(at);
    }
    let mut spans = Vec::new();
    let mut decorations = Vec::new();
    let mut start = 0usize;
    let mut marked = false;
    for i in 0..=chars.len() {
        let next = i < chars.len() && positions.contains(&i);
        if next != marked || i == chars.len() {
            if start < i {
                let range = offsets[start]..offsets[i];
                if marked {
                    spans.push(Span::new(range.start, range.end).color(k.text_strong));
                    decorations.push(mark_bg(range.clone(), size, k));
                    decorations.push(
                        TextDecoration::underline(range)
                            .color(k.brand)
                            .thickness(whole_pixels(size * 0.0625))
                            .offset(2.0 - size * 348.0 / 2048.0),
                    );
                } else {
                    spans.push(Span::new(range.start, range.end).color(ink));
                }
            }
            start = i;
            marked = next;
        }
    }
    MarkedSpans { spans, decorations }
}

fn directory_row(
    entry: &TreeEntry,
    index: usize,
    count: usize,
    list_key: &str,
    entries: Rc<Vec<TreeEntry>>,
    render: &Rc<dyn Fn(&TreeEntry) -> El>,
    windowed: bool,
) -> El {
    let row = drop_last_divider(render(entry), index, count).key(format!("{list_key}-row-{index}"));
    let scope = list_key.to_owned();
    let wrapper = el()
        .key(entry.name.clone())
        .role("listitem")
        .position_in_set(index + 1, count)
        .on_key_any(move |event, tx| directory_key(event, &entries, index, count, &scope, windowed, tx));
    wrapper.child(row)
}

fn directory_key(
    event: &KeyEvent,
    entries: &[TreeEntry],
    index: usize,
    count: usize,
    list_key: &str,
    windowed: bool,
    tx: &mut Tx,
) -> bool {
    if !matches!(event.key, Key::Down | Key::Up | Key::Home | Key::End) {
        return false;
    }
    let step: isize = if matches!(event.key, Key::Up | Key::End) { -1 } else { 1 };
    let mut dest: isize = match event.key {
        Key::Home => 0,
        Key::End => count as isize - 1,
        _ => index as isize + step,
    };
    while dest >= 0 && (dest as usize) < count && entries[dest as usize].kind == TreeEntryType::Gitlink {
        dest += step;
    }
    if dest < 0 || dest as usize >= count || dest as usize == index {
        return false;
    }
    if windowed {
        tx.scroll_into_view_in(list_key.to_owned(), entries[dest as usize].name.clone());
    }
    tx.focus(format!("{list_key}-row-{dest}"), true);
    true
}

/// Keeps the place of the closed dialog `key`, so that its panel can move in and out of it.
///
/// Call this in every build in which the dialog is closed. Without it Rune fades the whole dialog.
pub(crate) fn closed_dialog(ui: &Ui, key: String, (width, height): (f32, f32), k: &Theme, layer: &mut Vec<El>) {
    crate::LayerDialog::new(ui, key, "", el(), false).viewport(width, height).build(k, layer);
}

/// A trigger with the tooltip Kumo gives every button that has a `title`.
pub(crate) fn tipped(ui: &Ui, key: &str, text: impl Into<String>, trigger: El, k: &Theme, layer: &mut Vec<El>) -> El {
    crate::Tooltip::new(ui, format!("{key}-tip"), text).build(trigger, k, layer)
}

/// Closes a popup on a primary press outside its panel and its trigger, as `src/popup.rs` does.
///
/// Unlike a headless popover's outside-press scrim, it lets the press reach the control under it. It leaves the
/// motion alone: `Tx::instant` would also stop what that control moves, such as the tabs' underline.
pub(super) fn closes_on_outside_press(surface: El, popup_key: String, trigger_key: String, close: TxHandler) -> El {
    surface.on_any_press_handler(AnyPressHandler::from_erased(move |_s, button, p, tx| {
        if button != PointerButton::Primary {
            return;
        }
        let at = [p.window_x, p.window_y];
        let (popup_key, trigger_key, close) = (popup_key.clone(), trigger_key.clone(), close.clone());
        tx.read_elements_erased(move |s, elements, tx| {
            let in_popup = elements
                .iter()
                .any(|e| e.path.split('/').any(|seg| seg.starts_with(&popup_key)) && crate::popup::inside(at, e.rect));
            let on_trigger = elements
                .iter()
                .any(|e| e.key.as_deref() == Some(trigger_key.as_str()) && crate::popup::inside(at, e.rect));
            if !in_popup && !on_trigger {
                close.call(s, tx);
            }
        });
    }))
}

/// The key of a file search result, shared by the list and the search field's arrow keys.
pub(super) fn match_row_key(prefix: &str, index: usize) -> String {
    format!("{prefix}-match-row-{index}")
}
