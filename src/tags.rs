use std::rc::Rc;

use rune::{ClipboardContent, El, Key, KeyEvent, TextEdit, Tx, col, row};

use crate::base::{Access, Size, fade, field_width, ringed, say};
use crate::field::FieldError;
use crate::input::bare;
use crate::type_::{BASE, SM};
use crate::{Button, Field, Theme, icons};

type Validate = Rc<dyn Fn(&str, &[String]) -> bool>;
type TextFn = Rc<dyn Fn(&str) -> String>;
type CountFn = Rc<dyn Fn(usize) -> String>;

/// The tags of a [`TagInput`] and the text being typed.
#[derive(Clone, Debug, Default)]
pub struct TagInputState {
    pub tags: Vec<String>,
    /// The text being typed, before it becomes a tag.
    pub edit: TextEdit,
    /// Validation feedback shown under the field.
    pub message: Option<String>,
}

impl TagInputState {
    /// A state with these starting tags.
    pub fn new<T: Into<String>>(tags: impl IntoIterator<Item = T>) -> TagInputState {
        TagInputState { tags: tags.into_iter().map(Into::into).collect(), edit: TextEdit::default(), message: None }
    }

    /// Turns the typed text into tags. A comma or a line break separates them.
    fn commit(&mut self, rules: &Rules) -> bool {
        let entries: Vec<String> =
            self.edit.text.split([',', '\n']).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()).collect();
        let mut next = self.tags.clone();
        for (index, entry) in entries.iter().enumerate() {
            if next.iter().any(|t| t == entry) {
                continue;
            }
            if let Some(max) = rules.max
                && next.len() >= max
            {
                let rest = entries[index..].join(", ");
                self.edit.replace_text(&rest);
                self.message = Some((rules.max_label)(max));
                self.tags = next;
                return false;
            }
            if let Some(validate) = &rules.validate
                && !validate(entry, &next)
            {
                let rest = entries[index..].join(", ");
                self.edit.replace_text(&rest);
                self.message = Some((rules.invalid_label)(entry));
                self.tags = next;
                return false;
            }
            next.push(entry.clone());
        }
        self.tags = next;
        self.edit.clear();
        self.message = None;
        true
    }
}

/// Runs one change to the field and asks for a redraw when what it shows differs.
fn redraw<R>(state: &mut TagInputState, tx: &mut Tx, change: impl FnOnce(&mut TagInputState) -> R) -> R {
    let (tags, message, text) = (state.tags.clone(), state.message.clone(), state.edit.text.clone());
    let out = change(state);
    if state.tags != tags || state.message != message || state.edit.text != text {
        tx.invalidate_memos_by_prefix("");
    }
    out
}

#[derive(Clone)]
struct Rules {
    max: Option<usize>,
    validate: Option<Validate>,
    invalid_label: TextFn,
    max_label: CountFn,
}

/// A field that turns what you type into tags. Return, Tab, a comma or leaving the field adds one; Backspace in
/// an empty field removes the last.
///
/// ```
/// # use kumo_rune::{TagInput, TagInputState, Theme};
/// struct App { tags: TagInputState }
/// let app = App { tags: TagInputState::new(Vec::<String>::new()) };
/// let k = Theme::light();
/// let _ = TagInput::new("tags", &app.tags, |s: &mut App| &mut s.tags).build(k);
/// ```
pub struct TagInput<'a, S> {
    key: String,
    state: &'a TagInputState,
    access: Access<S, TagInputState>,
    placeholder: String,
    label: Option<String>,
    description: Option<String>,
    error: Option<FieldError>,
    width: Option<f32>,
    max_values: Option<usize>,
    validate: Option<Validate>,
    disabled: bool,
    read_only: bool,
    input_label: Option<String>,
    remove_label: Option<TextFn>,
    invalid_label: Option<TextFn>,
    max_label: Option<CountFn>,
}

impl<'a, S: 'static> TagInput<'a, S> {
    /// A field bound to `state`, which `access` reaches in your app state.
    pub fn new(
        key: impl Into<String>,
        state: &'a TagInputState,
        access: impl Fn(&mut S) -> &mut TagInputState + 'static,
    ) -> TagInput<'a, S> {
        TagInput {
            key: key.into(),
            state,
            access: Rc::new(access),
            placeholder: String::new(),
            label: None,
            description: None,
            error: None,
            width: None,
            max_values: None,
            validate: None,
            disabled: false,
            read_only: false,
            input_label: None,
            remove_label: None,
            invalid_label: None,
            max_label: None,
        }
    }

    /// Text shown while the field is empty.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// The name screen readers read, and the label above the field.
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// Helper text below the field.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Shows `error` under the field and draws its ring red. Pass text, an `El` for rich content, or an
    /// `Option` of either. An empty message shows nothing.
    pub fn error(mut self, error: impl Into<FieldError>) -> Self {
        self.error = error.into().present();
        self
    }

    /// The most tags the field accepts.
    pub fn max_values(mut self, max: usize) -> Self {
        self.max_values = Some(max);
        self
    }

    /// Decides whether a value may become a tag.
    pub fn validate_value(mut self, f: impl Fn(&str, &[String]) -> bool + 'static) -> Self {
        self.validate = Some(Rc::new(f));
        self
    }

    /// Stops edits and tag removal.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the tags without letting anyone change them.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// The accessible name when no label is set. "Add tag" unless you set it.
    pub fn input_label(mut self, text: impl Into<String>) -> Self {
        self.input_label = Some(text.into());
        self
    }

    /// The accessible name of a tag's remove button. "Remove {value}" unless you set it.
    pub fn remove_label(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.remove_label = Some(Rc::new(f));
        self
    }

    /// The message shown when a value fails validation. "\"{value}\" is not valid." unless you set it.
    pub fn invalid_label(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.invalid_label = Some(Rc::new(f));
        self
    }

    /// The message shown when the limit is reached. "Limit of {max} tags reached." unless you set it.
    pub fn max_label(mut self, f: impl Fn(usize) -> String + 'static) -> Self {
        self.max_label = Some(Rc::new(f));
        self
    }

    /// The field's width. Without it the field fills a column or a grid cell, and fits its tags elsewhere.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    pub fn build(mut self, k: &Theme) -> El {
        let field_key = format!("{}-field", self.key);
        let rules = Rules {
            max: self.max_values,
            validate: self.validate.clone(),
            invalid_label: self.invalid_label.unwrap_or_else(|| Rc::new(|v| format!("\"{v}\" is not valid."))),
            max_label: self.max_label.unwrap_or_else(|| Rc::new(|n| format!("Limit of {n} tags reached."))),
        };
        let remove_label = self.remove_label.unwrap_or_else(|| Rc::new(|v| format!("Remove {v}")));
        let field_error =
            self.error.take().or_else(|| self.state.message.clone().filter(|m| !m.is_empty()).map(FieldError::Text));
        let invalid = field_error.is_some();
        let focus = if invalid { k.danger } else { k.focus_soft() };
        let mut e = ringed(
            row()
                .key(self.key.clone())
                .flex_wrap()
                .items_center()
                .gaps(6.0, 8.0)
                .px(8.0)
                .py(6.0)
                .min_h(36.0)
                .max_w_full()
                .shrink()
                .radius(8.0)
                .fill(k.control),
            1.0,
            if invalid { k.danger } else { k.line },
            &[],
        )
        .focus_within_flat()
        .focus_within_ring(1.5, 0.0, focus);
        e = if let Some(w) = self.width { e.w(w) } else { e };
        for (i, tag) in self.state.tags.iter().enumerate() {
            let access = Rc::clone(&self.access);
            let remove = Button::icon_only(&icons::X, (remove_label)(tag))
                .ghost()
                .size(Size::Xs)
                .icon_size(10.0)
                .disabled(self.disabled || self.read_only)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    redraw(access(s), tx, |state| {
                        if i < state.tags.len() {
                            state.tags.remove(i);
                        }
                    });
                });
            let remove = remove.with(|e| e.preserve_focus_on_press(true));
            let chip = row()
                .key(format!("tag-{i}-{tag}"))
                .items_center()
                .gap(10.0)
                .h(24.0)
                .pl(8.0)
                .pr(3.0)
                .radius(4.0)
                .fill(k.overlay)
                .shrink_by(0.0)
                .max_w_full()
                .child(say(tag, SM, k.text_default).truncate().shrink())
                .child(remove.build(k));
            e = e.child(ringed(chip, 1.0, k.hairline, &[]));
        }
        let accessible = self.label.clone().or(self.input_label).unwrap_or_else(|| "Add tag".into());
        let (edit, keys, paste, blur, clear) = (
            Rc::clone(&self.access),
            Rc::clone(&self.access),
            Rc::clone(&self.access),
            Rc::clone(&self.access),
            self.access,
        );
        let (read_only, disabled) = (self.read_only, self.disabled);
        let (rules_key, rules_paste, rules_blur) = (rules.clone(), rules.clone(), rules);
        let placeholder = self.placeholder.clone();
        let lens = rune::EditLens::new(move |s: &mut S| &mut edit(s).edit);
        let field = bare(&self.state.edit, BASE, k, &placeholder)
            .placeholder(placeholder.clone(), fade(k.text_default, 0.5))
            .key(field_key)
            .label(accessible)
            .invalid(invalid)
            .disabled(disabled)
            .read_only(read_only)
            .w(field_width(BASE).0 + 8.0)
            .min_w(128.0)
            .grow(1.0)
            .flex_basis(field_width(BASE).0 + 8.0)
            .shrink()
            .px(4.0)
            .py(2.0)
            .on_edit_handler(lens.clone())
            .chain_on_focus_within_change_handler(crate::base::tab_select(lens, true))
            .on_input_change(move |s: &mut S, tx| {
                if tx.input_cause() != Some(rune::InputCause::Paste) {
                    redraw(clear(s), tx, |state| state.message = None);
                }
            })
            .on_input_key(move |s: &mut S, ev: &KeyEvent, tx| {
                if read_only {
                    return false;
                }
                let state = keys(s);
                let empty = state.edit.text.is_empty();
                match &ev.key {
                    Key::Backspace if empty => redraw(state, tx, |state| {
                        state.tags.pop();
                        true
                    }),
                    Key::Enter | Key::Tab if !empty => {
                        let ok = redraw(state, tx, |state| state.commit(&rules_key));
                        ev.key != Key::Tab || ok
                    }
                    Key::Text(t) if t == "," && !empty => redraw(state, tx, |state| {
                        state.commit(&rules_key);
                        true
                    }),
                    _ => false,
                }
            })
            .on_input_paste(move |s: &mut S, content: &ClipboardContent, tx| {
                if read_only {
                    return false;
                }
                let text = content.text();
                let many = text.contains([',', '\n']);
                if many {
                    redraw(paste(s), tx, |state| {
                        state.edit.insert(text);
                        state.commit(&rules_paste);
                    });
                } else if !text.is_empty() {
                    redraw(paste(s), tx, |state| state.message = None);
                }
                many
            })
            .on_focus_lost(move |s: &mut S, tx| {
                if !read_only {
                    redraw(blur(s), tx, |state| state.commit(&rules_blur));
                }
            });
        e = e.child(field);
        let has_label = self.label.is_some();
        if has_label {
            let label = self.label.unwrap_or_default();
            let field = Field::new(label, e).error(field_error).fit();
            match self.description {
                Some(text) => field.description(text).build(k),
                None => field.build(k),
            }
        } else if field_error.is_some() || self.description.is_some() {
            let small = SM.lh(13.0 * 1.375);
            let under = match (field_error, self.description) {
                (Some(FieldError::Text(text)), _) => say(text, small, k.text_danger).role("alert").wrap(),
                (Some(FieldError::Content(content)), _) => content.role("alert"),
                (Some(FieldError::Empty) | None, Some(text)) => say(text, small, k.text_subtle).wrap(),
                (Some(FieldError::Empty) | None, None) => say("", small, k.text_subtle),
            };
            col().gap(8.0).child(e).child(under)
        } else {
            e
        }
    }
}
