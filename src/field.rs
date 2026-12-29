use rune::{Drag, DragHandler, El, ElementInfo, GridTrack, Phase, Tx, col, el, row, row_reverse};

use crate::Theme;
use crate::base::{Size, say};
use crate::button::Button;
use crate::icons;
use crate::popup::Tooltip;
use crate::popup::inside;
use crate::type_::{BASE, SM, weight};
use crate::ui::Ui;

/// The name of a control.
///
/// A press on the label focuses the control of its field. On `Select`, the press also opens or closes the list.
///
/// ```
/// # use kumo_rune::{Label, Theme};
/// let k = Theme::light();
/// let _ = Label::new("Name").build(k);
/// ```
pub struct Label<'a> {
    text: String,
    content: Option<El>,
    note: Option<String>,
    optional: bool,
    optional_label: Option<String>,
    trailing: Option<El>,
    tooltip: Option<(&'a Ui, &'a mut Vec<El>, String, String)>,
    tooltip_label: Option<String>,
}

impl<'a> Label<'a> {
    pub fn new(text: impl Into<String>) -> Label<'a> {
        Label {
            text: text.into(),
            content: None,
            note: None,
            optional: false,
            optional_label: None,
            trailing: None,
            tooltip: None,
            tooltip_label: None,
        }
    }

    /// Replaces the label text with an element of your own, such as bold text or a badge.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Adds the optional text, "(optional)" in English. The last call of `optional` or `note` wins.
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self.note = None;
        self
    }

    /// Replaces the text that `optional` adds, instead of `Words::label_optional`.
    pub fn optional_label(mut self, text: impl Into<String>) -> Self {
        self.optional_label = Some(text.into());
        self
    }

    /// Quiet text after the name.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.optional = false;
        self.note = Some(note.into());
        self
    }

    /// The accessible name of the information button, instead of `Words::label_tooltip`.
    pub fn tooltip_label(mut self, label: impl Into<String>) -> Self {
        self.tooltip_label = Some(label.into());
        self
    }

    /// An element after the name, such as an information button.
    pub fn trailing(mut self, e: El) -> Self {
        self.trailing = Some(e);
        self
    }

    /// Adds an information button that shows `text` in a tooltip. `key` must be unique in the window.
    pub fn tooltip(
        mut self,
        ui: &'a Ui,
        layer: &'a mut Vec<El>,
        key: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        let text = text.into();
        self.tooltip = (!text.is_empty()).then(|| (ui, layer, key.into(), text));
        self
    }

    fn is_blank(&self) -> bool {
        self.text.is_empty()
            && self.content.is_none()
            && self.note.is_none()
            && !self.optional
            && self.trailing.is_none()
            && self.tooltip.is_none()
    }

    pub fn build(self, k: &Theme) -> El {
        self.build_weight(k, 500.0)
    }

    pub(crate) fn build_weight(self, k: &Theme, weight_value: f32) -> El {
        let text = self.content.unwrap_or_else(|| say(self.text, weight(BASE, weight_value), k.text_default));
        let mut e = row().items_center().gap(4.0).child(text);
        let note = if self.optional {
            Some(self.optional_label.unwrap_or_else(|| k.words.label_optional.to_owned()))
        } else {
            self.note
        };
        if let Some(note) = note {
            e = e.child(say(note, BASE, k.text_subtle));
        }
        if let Some((ui, layer, key, tip)) = self.tooltip {
            let label = self.tooltip_label.unwrap_or_else(|| k.words.label_tooltip.to_owned());
            let button = Button::icon_only(&icons::INFO, label).ghost().size(Size::Xs).icon_size(14.0).build(k);
            e = e.child(Tooltip::new(ui, key, tip).build(button, k, layer));
        }
        if let Some(trailing) = self.trailing {
            e = e.child(trailing);
        }
        e
    }
}

/// The message under a field: text of your own, or an element for rich content.
pub enum FieldError {
    /// No error. `Field::error` shows the description instead, if there is one, and a field from `Input` or
    /// `InputArea` shows nothing.
    Empty,
    /// Plain text in the danger colour, marked for screen readers as an alert. Empty text counts as `Empty`.
    Text(String),
    /// Your own element, marked for screen readers as an alert.
    Content(El),
}

impl From<String> for FieldError {
    fn from(text: String) -> Self {
        FieldError::Text(text)
    }
}

impl From<&str> for FieldError {
    fn from(text: &str) -> Self {
        FieldError::Text(text.to_owned())
    }
}

impl From<El> for FieldError {
    fn from(content: El) -> Self {
        FieldError::Content(content)
    }
}

impl<T: Into<FieldError>> From<Option<T>> for FieldError {
    fn from(error: Option<T>) -> Self {
        error.map_or(FieldError::Empty, Into::into)
    }
}

impl FieldError {
    /// `None` for an empty message, so that no error is drawn.
    pub(crate) fn present(self) -> Option<FieldError> {
        match self {
            FieldError::Empty => None,
            FieldError::Text(text) if text.is_empty() => None,
            error => Some(error),
        }
    }
}

/// Draws `error` under a bare control, as a field without a label does.
pub(crate) fn under_error(control: El, error: FieldError, k: &Theme) -> El {
    Field::with_label(Label::new(""), control).error(error).build(k)
}

/// The key of the wrapper around a control. Unique inside its own field, which is all a key must be.
const CONTROL_KEY: &str = "field-control";

/// The key of the label of a field.
const LABEL_KEY: &str = "field-label";

/// Whether this gesture is a click on the element: the release is on it, and no drag or scroll took the press.
/// A web `label` acts the same way, on `click`.
pub(crate) fn is_click_release(d: &Drag) -> bool {
    d.phase == Phase::Up && !d.cancelled && !d.escaped && (0.0..=d.w).contains(&d.x) && (0.0..=d.h).contains(&d.y)
}

/// Makes a click on a label focus the control of its field, as a web `label` focuses its control.
/// The label drags only along the horizontal axis, so a finger that pans the page scrolls it and the label gets a
/// cancelled release, which is no click.
fn focus_from_label(label: El) -> El {
    label.key(LABEL_KEY).role("label").w_fit().touch_drag_axis(true).on_drag_handler(DragHandler::from_erased(
        move |_, d: &mut Drag, tx| {
            if is_click_release(d) {
                let at = d.window;
                tx.read_elements_erased(move |_s, elements, tx| focus_control_at(elements, at, tx));
            } else {
                tx.live_only();
            }
        },
    ))
}

/// Focuses the control of the last label under `at`. The label and the control share a parent, so the scope is the
/// parent's path plus the control key. Does nothing when the focus is already inside that control.
fn focus_control_at(elements: &[ElementInfo], at: [f32; 2], tx: &mut Tx) {
    let Some(label) = elements
        .iter()
        .rev()
        .find(|e| e.key.as_deref() == Some(LABEL_KEY) && !e.inert && !e.exiting && inside(at, e.rect))
    else {
        return;
    };
    let Some((parent, _)) = label.path.rsplit_once('/') else { return };
    let scope = format!("{parent}/{CONTROL_KEY}");
    let within = |path: &str| path == scope || path.strip_prefix(&scope).is_some_and(|rest| rest.starts_with('/'));
    if elements.iter().any(|e| e.focused && within(&e.path)) {
        return;
    }
    // A control with chips, such as TagInput, has a Tab stop before its text field. A label focuses the text field, as
    // a browser does, when the field has a key. Otherwise the first Tab stop of the control takes the focus.
    match elements.iter().find(|e| within(&e.path) && e.focusable && !e.disabled && e.role == "textbox") {
        Some(ElementInfo { key: Some(key), .. }) => tx.focus_in_path(parent, key.as_str(), false),
        _ => tx.focus_in_path(parent, CONTROL_KEY, false),
    }
}

/// A label, a control, and a description or an error under it.
///
/// ```
/// # use kumo_rune::{Field, Text, Theme};
/// let k = Theme::light();
/// let _ = Field::new("Name", Text::new("Worker").build(k)).build(k);
/// ```
pub struct Field<'a> {
    label: Label<'a>,
    control: El,
    description: Option<String>,
    error: Option<FieldError>,
    control_first: bool,
    horizontal: bool,
    hide_label: bool,
    fit: bool,
}

impl<'a> Field<'a> {
    /// A field with a text label above `control`.
    pub fn new(label: impl Into<String>, control: El) -> Field<'a> {
        Field::with_label(Label::new(label), control)
    }

    /// A field with a built [`Label`] above `control`.
    pub fn with_label(label: Label<'a>, control: El) -> Field<'a> {
        Field {
            label,
            control,
            description: None,
            error: None,
            control_first: false,
            horizontal: false,
            hide_label: false,
            fit: false,
        }
    }

    /// A hint under the control. An empty string clears it.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.description = (!text.is_empty()).then_some(text);
        self
    }

    /// Replaces the description with an error message. Pass text, an `El` for rich content, or an
    /// `Option` of either. Also call `invalid(true)` on the control to colour its ring.
    pub fn error(mut self, error: impl Into<FieldError>) -> Self {
        self.error = error.into().present();
        self
    }

    /// Shows "(optional)" after the label when `required` is false.
    pub fn required(mut self, required: bool) -> Self {
        if !required {
            self.label = self.label.optional();
        }
        self
    }

    /// Adds an information button after the label. `key` must be unique in the window.
    pub fn label_tooltip(
        mut self,
        ui: &'a Ui,
        layer: &'a mut Vec<El>,
        key: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        self.label = self.label.tooltip(ui, layer, key, text);
        self
    }

    /// Places a checkbox or switch beside its label instead of above it.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// Places the control before the label. Implies a horizontal layout.
    pub fn control_first(mut self, control_first: bool) -> Self {
        self.control_first = control_first;
        if control_first {
            self.horizontal = true;
        }
        self
    }

    /// Draws the label's place in the layout without the label text.
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    /// Fits the content instead of filling the parent's width.
    pub(crate) fn fit(mut self) -> Self {
        self.fit = true;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let small = SM.lh(13.0 * 1.375);
        let under = match (self.error, self.description) {
            (Some(FieldError::Text(text)), _) => Some(say(text, small, k.text_danger).role("alert").wrap()),
            (Some(FieldError::Content(content)), _) => Some(content.role("alert")),
            (Some(FieldError::Empty) | None, Some(text)) => Some(say(text, small, k.text_subtle).wrap()),
            (Some(FieldError::Empty) | None, None) => None,
        };
        let control = col().key(CONTROL_KEY).child(self.control);
        let label =
            (!self.hide_label && !self.label.is_blank()).then(|| focus_from_label(self.label.build(k).unselectable()));
        if !self.horizontal {
            let e = col().gap(8.0);
            let e = if self.fit { e } else { e.w_full() };
            return e.children(label).child(control).children(under);
        }
        if self.control_first {
            let label = label.map(|l| l.grow(1.0));
            return row_reverse()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gaps(8.0, 8.0)
                .children(label)
                .child(control)
                .children(under.map(|u| u.flex_basis_frac(1.0)));
        }
        let under = under.map(|u| u.grid_place(0, 2, 1, 1));
        el().grid_columns(&[GridTrack::auto(), GridTrack::fr(1.0)])
            .items_center()
            .gaps(8.0, 8.0)
            .children(label)
            .child(control)
            .children(under)
    }
}
