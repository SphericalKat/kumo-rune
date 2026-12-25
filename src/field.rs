use rune::{El, col, row};

use crate::Theme;
use crate::base::say;
use crate::type_::{BASE, SM, weight};

/// The name of a control.
pub struct Label {
    text: String,
    note: Option<String>,
    trailing: Option<El>,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Label {
        Label { text: text.into(), note: None, trailing: None }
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

    pub fn build(self, k: &Theme) -> El {
        row()
            .items_center()
            .gap(4.0)
            .child(say(self.text, weight(BASE, 500.0), k.text_default))
            .children(self.note.map(|n| say(n, BASE, k.text_subtle)))
            .children(self.trailing)
    }
}

/// A label, a control, and a description or an error under it.
pub struct Field {
    label: Label,
    control: El,
    description: Option<String>,
    error: Option<String>,
    fit: bool,
}

impl Field {
    pub fn new(label: impl Into<String>, control: El) -> Field {
        Field::with_label(Label::new(label), control)
    }

    pub fn with_label(label: Label, control: El) -> Field {
        Field { label, control, description: None, error: None, fit: false }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Replaces the description. Also call `invalid(true)` on the control to colour its ring.
    pub fn error(mut self, text: Option<impl Into<String>>) -> Self {
        self.error = text.map(Into::into);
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
            (Some(error), _) => Some(say(error, small, k.text_danger).role("alert").wrap()),
            (None, Some(text)) => Some(say(text, small, k.text_subtle).wrap()),
            (None, None) => None,
        };
        let e = col().gap(8.0);
        let e = if self.fit { e } else { e.w_full() };
        e.child(self.label.build(k)).child(self.control).children(under)
    }
}
