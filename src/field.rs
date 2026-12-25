use rune::{El, GridTrack, col, el, row, row_reverse};

use crate::Theme;
use crate::base::{Size, say};
use crate::button::Button;
use crate::icons;
use crate::popup::Tooltip;
use crate::type_::{BASE, SM, weight};
use crate::ui::Ui;

/// The name of a control.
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
    trailing: Option<El>,
    tooltip: Option<(&'a Ui, &'a mut Vec<El>, String, String)>,
}

impl<'a> Label<'a> {
    /// Creates a new Label.
    pub fn new(text: impl Into<String>) -> Label<'a> {
        Label { text: text.into(), content: None, note: None, trailing: None, tooltip: None }
    }

    /// Replaces the label text with an element of your own, such as bold text or a badge.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Adds "(optional)".
    pub fn optional(self) -> Self {
        self.note("(optional)")
    }

    /// Quiet text after the name.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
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
            && self.trailing.is_none()
            && self.tooltip.is_none()
    }

    /// Builds the Label element for the theme.
    pub fn build(self, k: &Theme) -> El {
        self.build_weight(k, 500.0)
    }

    pub(crate) fn build_weight(self, k: &Theme, weight_value: f32) -> El {
        let text = self.content.unwrap_or_else(|| say(self.text, weight(BASE, weight_value), k.text_default));
        let mut e = row().items_center().gap(4.0).child(text);
        if let Some(note) = self.note {
            e = e.child(say(note, BASE, k.text_subtle));
        }
        if let Some((ui, layer, key, tip)) = self.tooltip {
            let button =
                Button::icon_only(&icons::INFO, "More information").ghost().size(Size::Xs).icon_size(14.0).build(k);
            e = e.child(Tooltip::new(ui, key, tip).build(button, k, layer));
        }
        if let Some(trailing) = self.trailing {
            e = e.child(trailing);
        }
        e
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
    error: Option<String>,
    control_first: bool,
    horizontal: bool,
    hide_label: bool,
    fit: bool,
}

impl<'a> Field<'a> {
    /// Creates a new Field.
    pub fn new(label: impl Into<String>, control: El) -> Field<'a> {
        Field::with_label(Label::new(label), control)
    }

    /// Sets the label and returns the updated Field.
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

    /// Sets the description of the Field.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.description = (!text.is_empty()).then_some(text);
        self
    }

    /// Replaces the description. Also call `invalid(true)` on the control to colour its ring.
    pub fn error(mut self, text: Option<impl Into<String>>) -> Self {
        self.error = text.map(Into::into).filter(|text| !text.is_empty());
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

    /// Builds the Field element for the theme.
    pub fn build(self, k: &Theme) -> El {
        let small = SM.lh(13.0 * 1.375);
        let under = match (self.error, self.description) {
            (Some(error), _) => Some(say(error, small, k.text_danger).role("alert").wrap()),
            (None, Some(text)) => Some(say(text, small, k.text_subtle).wrap()),
            (None, None) => None,
        };
        let label = (!self.hide_label && !self.label.is_blank()).then(|| self.label.build(k).unselectable());
        if !self.horizontal {
            let e = col().gap(8.0);
            let e = if self.fit { e } else { e.w_full() };
            return e.children(label).child(self.control).children(under);
        }
        if self.control_first {
            let label = label.map(|l| l.grow(1.0));
            return row_reverse()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gaps(8.0, 8.0)
                .children(label)
                .child(self.control)
                .children(under.map(|u| u.flex_basis_frac(1.0)));
        }
        let under = under.map(|u| u.grid_place(0, 2, 1, 1));
        el().grid_columns(&[GridTrack::auto(), GridTrack::fr(1.0)])
            .items_center()
            .gaps(8.0, 8.0)
            .children(label)
            .child(self.control)
            .children(under)
    }
}
