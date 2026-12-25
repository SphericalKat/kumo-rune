use std::rc::Rc;

use rune::{Beat, Color, Easing, El, IconSource, Sequence, TextStyle, TxHandler, col, row};

use crate::Theme;
use crate::base::{SHADOW_XS, Size, glyph, ringed, say};
use crate::type_::{BASE, LG, MONO, weight};
use crate::{Ui, icons};

/// What to show when there is nothing to list.
///
/// ```
/// # use kumo_rune::{Empty, Theme};
/// let k = Theme::light();
/// let _ = Empty::new("Nothing here yet").build(k);
/// ```
pub struct Empty<'a> {
    title: String,
    description: Option<String>,
    icon: Option<IconSource>,
    icon_size: f32,
    icon_color: Option<Color>,
    command: Option<String>,
    content: Option<El>,
    size: Size,
    ui: Option<&'a Ui>,
    key: String,
}

const BOUNCE: &[Beat] = &[
    Beat::new(0.0).scale(0.6).opacity(0.0),
    Beat::new(0.2).scale(1.2).opacity(1.0).easing(Easing::EASE_OUT),
    Beat::new(0.4).scale(1.0).opacity(1.0).easing(Easing::EASE_OUT),
];

impl<'a> Empty<'a> {
    /// Creates a new Empty.
    pub fn new(title: impl Into<String>) -> Empty<'a> {
        Empty {
            title: title.into(),
            description: None,
            icon: None,
            icon_size: 48.0,
            icon_color: None,
            command: None,
            content: None,
            size: Size::Base,
            ui: None,
            key: String::new(),
        }
    }

    /// Sets the description of the Empty.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Sets the icon of the Empty.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets the icon size of the Empty.
    pub fn icon_size(mut self, points: f32) -> Self {
        self.icon_size = points;
        self
    }

    /// Sets the icon color of the Empty.
    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// A shell command with a copy button.
    pub fn command(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }

    /// Remembers the copy button's state under `key` for one second.
    pub fn copies(mut self, ui: &'a Ui, key: impl Into<String>) -> Self {
        self.ui = Some(ui);
        self.key = key.into();
        self
    }

    /// Buttons or links at the bottom.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self
    }

    /// Sets the size of the Empty.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Builds the Empty element for the theme.
    pub fn build(self, k: &Theme) -> El {
        let (gap, px, py) = match self.size {
            Size::Xs | Size::Sm => (16.0, 24.0, 32.0),
            Size::Base => (24.0, 40.0, 64.0),
            Size::Lg => (32.0, 48.0, 80.0),
        };
        let words = col().items_center().gap(10.0);
        let words = match self.description {
            Some(d) => words
                .child(say(self.title, weight(LG, 600.0), k.text_default).role("heading").level(2))
                .child(say(d, BASE, k.text_subtle).wrap().align(rune::Align::Center).max_w(560.0)),
            None => words.child(say(self.title, BASE, k.text_subtle).role("heading").level(2)),
        };
        let icon = self.icon.map(|i| glyph(i, self.icon_size, self.icon_color.unwrap_or(k.text_default)));
        let done = self.ui.is_some_and(|ui| ui.is_copied(&self.key));
        let command = self.command.map(|c| {
            let handler = match self.ui {
                Some(ui) => {
                    let lens = Rc::clone(&ui.lens);
                    let (key, text) = (self.key.clone(), c.clone());
                    TxHandler::from_erased(move |s, tx| lens(s).copy_for(&key, &text, 1.0, tx))
                }
                None => {
                    let text = c.clone();
                    TxHandler::any(move |tx| tx.copy(text.clone()))
                }
            };
            let mut button = crate::Button::icon_only(if done { &icons::CHECK } else { &icons::COPY }, "Copy command")
                .ghost()
                .size(Size::Sm)
                .icon_size(16.0)
                .ink(if done { k.text_success } else { k.text_subtle })
                .on_press(handler);
            if done {
                button = button.icon_sequence(Sequence::new(BOUNCE));
            }
            let command_text =
                say(c, TextStyle { size: 14.0, ..MONO.lh(21.0) }, k.text_default).nowrap().selectable(true);
            let command_view = row().shrink().min_w(0.0).scroll_x().child(command_text);
            let inner = row()
                .items_baseline()
                .gap(8.0)
                .min_w(0.0)
                .shrink()
                .child(say("$", TextStyle { size: 16.0, ..MONO }.lh(19.0), k.text_subtle).unselectable().a11y_hidden())
                .child(command_view);
            let line = row()
                .w_fit()
                .max_w_frac(0.8)
                .h(40.0)
                .items_center()
                .gap(8.0)
                .pl(12.0)
                .pr(8.0)
                .radius(8.0)
                .fill(k.overlay)
                .border(1.0, Color::WHITE)
                .border_layout()
                .child(inner)
                .child(button.build(k));
            ringed(line, 1.0, k.line, SHADOW_XS)
        });
        col()
            .w_full()
            .items_center()
            .gap(gap)
            .px(px)
            .py(py)
            .radius(12.0)
            .border(1.0, k.fill)
            .border_layout()
            .fill(k.control)
            .children(icon)
            .child(words)
            .children(command)
            .children(self.content)
    }
}
