use rune::{Color, Cursor, El, IconSource, IntoPressHandler, Shadow, TxHandler, el, row};
use rune_headless as headless;

use crate::base::{SHADOW_XS, Size, Wire, fade, focus_ring, glyph, oklab_gradient, ringed, say, still, toward, wired};
use crate::loader::spinner;
use crate::type_::{BASE, XS, weight};
use crate::{Theme, icons};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Destructive,
    SecondaryDestructive,
    Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Base,
    Square,
    Circle,
}

/// A button with a label, an icon, or both.
///
/// ```
/// # use kumo_rune::{Button, Theme, icons};
/// # struct App { saved: bool }
/// let save = Button::new("Save").primary().icon(&icons::CHECK).on_press(|s: &mut App| s.saved = true);
/// # let _ = save.build(Theme::light());
/// ```
pub struct Button {
    label: String,
    icon: Option<IconSource>,
    icon_size: Option<f32>,
    variant: ButtonVariant,
    size: Size,
    shape: Shape,
    loading: bool,
    disabled: bool,
    press: Option<TxHandler>,
    wire: Vec<Wire>,
    joined: Option<(bool, bool)>,
    ringless: bool,
    ink: Option<Color>,
    tone: Option<Color>,
    accent: Option<(Color, Color)>,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Button {
        Button {
            label: label.into(),
            icon: None,
            icon_size: None,
            variant: ButtonVariant::default(),
            size: Size::default(),
            shape: Shape::Base,
            loading: false,
            disabled: false,
            press: None,
            wire: Vec::new(),
            joined: None,
            ringless: false,
            ink: None,
            tone: None,
            accent: None,
        }
    }

    /// A square button that shows only an icon. Screen readers read `label`.
    pub fn icon_only(icon: impl Into<IconSource>, label: impl Into<String>) -> Button {
        Button { icon: Some(icon.into()), shape: Shape::Square, ..Button::new(label) }
    }

    /// A button with the refresh icon, which turns while `loading`.
    pub fn refresh(label: impl Into<String>) -> Button {
        Button::icon_only(&icons::ARROWS_CLOCKWISE, label)
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The icon's size, when it isn't the text size.
    pub fn icon_size(mut self, points: f32) -> Self {
        self.icon_size = Some(points);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }

    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }

    pub fn destructive(self) -> Self {
        self.variant(ButtonVariant::Destructive)
    }

    pub fn outline(self) -> Self {
        self.variant(ButtonVariant::Outline)
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Makes an icon-only button round.
    pub fn circle(mut self) -> Self {
        self.shape = Shape::Circle;
        self
    }

    /// Shows a spinner in place of the icon and stops presses.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.press = Some(handler.into_tx_handler());
        self
    }

    /// Opens `url` when pressed, and reads as a link.
    pub fn href(self, url: impl Into<String>) -> Self {
        let url = url.into();
        self.with(move |e| e.href(url))
    }

    pub fn key(self, key: impl Into<String>) -> Self {
        let key = key.into();
        self.with(move |e| e.key(key))
    }

    /// Changes the finished element: a width, a margin, a handler the builder doesn't offer.
    pub fn with(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
        self.wire.push(Box::new(f));
        self
    }

    /// Square corners on the joined sides, as `(left, right)`, and no drop shadow.
    pub(crate) fn joined(mut self, left: bool, right: bool) -> Self {
        self.joined = Some((left, right));
        self
    }

    /// No ring or shadow: the container draws them.
    pub(crate) fn ringless(mut self) -> Self {
        self.ringless = true;
        self
    }

    /// A toast's close button: 20 points, tinted with the toast's own colour.
    pub(crate) fn toast_close(self, ink: Color) -> Self {
        let hovered = fade(ink, 0.15);
        self.ghost()
            .size(Size::Sm)
            .icon_size(12.0)
            .ink(ink)
            .with(move |e| e.size(20.0, 20.0).radius(4.0).hover_fill(hovered))
    }

    pub(crate) fn ink(mut self, ink: Color) -> Self {
        self.ink = Some(ink);
        self
    }

    /// The colour a primary button's fill and ring are mixed from.
    pub(crate) fn tone(mut self, tone: Color) -> Self {
        self.tone = Some(tone);
        self
    }

    /// An outline button in a toast's accent: its ring and text take the accent, and hover fills with a tenth of it.
    pub(crate) fn accent(mut self, accent: Color, ink: Color) -> Self {
        self.accent = Some((accent, ink));
        self.ink = Some(ink);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let (h, pad, pad_icon, gap, radius, font) = match self.size {
            Size::Xs => (20.0, 6.0, 4.0, 4.0, 4.0, weight(XS, 500.0)),
            Size::Sm => (26.0, 8.0, 6.0, 4.0, 6.0, weight(XS, 500.0)),
            Size::Base => (36.0, 12.0, 10.0, 6.0, 8.0, weight(BASE, 500.0).lh(20.0)),
            Size::Lg => (40.0, 16.0, 14.0, 8.0, 8.0, weight(BASE, 500.0).lh(20.0)),
        };
        let off = self.disabled || self.loading;
        let text_off = fade(k.text_default, 0.7);
        let ink = match self.variant {
            _ if self.ink.is_some() => self.ink.unwrap_or(k.text_default),
            ButtonVariant::Primary | ButtonVariant::Destructive => Color::WHITE,
            ButtonVariant::SecondaryDestructive if off => fade(k.text_danger, 0.7),
            ButtonVariant::SecondaryDestructive => k.text_danger,
            ButtonVariant::Ghost | ButtonVariant::Outline if off => k.text_subtle,
            ButtonVariant::Secondary if off => text_off,
            _ => k.text_default,
        };

        let mut e = row().items_center().justify_center().gap(gap).h(h);
        e = match (self.shape, self.size) {
            (Shape::Base, _) => e.pl(if self.icon.is_some() || self.loading { pad_icon } else { pad }).pr(pad),
            (_, Size::Xs) => e.size(14.0, 14.0),
            _ => e.w(h),
        };
        let corners = match self.joined {
            _ if self.shape == Shape::Circle => [h / 2.0; 4],
            Some((left, right)) => {
                let (l, r) = (if left { 0.0 } else { radius }, if right { 0.0 } else { radius });
                [l, r, r, l]
            }
            None => [radius; 4],
        };
        e = e.corners(corners);

        let drop: &[Shadow] = if self.joined.is_some() { &[] } else { SHADOW_XS };
        let ring = |e: El, color: Color| if self.ringless { e } else { ringed(e, 1.0, color, drop) };
        e = match self.variant {
            ButtonVariant::Primary | ButtonVariant::Destructive => {
                let tone = self.tone.unwrap_or(if self.variant == ButtonVariant::Primary { k.brand } else { k.danger });
                let (top, start) = (toward(tone, 1.0, 0.3), toward(tone, 1.0, 0.15));
                let lit = Shadow { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: top, inset: true };
                e = ring(oklab_gradient(e.fill(tone), start, tone), toward(tone, 0.0, 0.1));
                if off {
                    e.box_shadow(lit)
                } else {
                    let hovered = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners(corners);
                    let hovered = oklab_gradient(hovered.fill(tone), top, tone);
                    e.box_shadow(lit).hover_group_pointer().child(hovered.group_opacity(0.0, 1.0).inert())
                }
            }
            ButtonVariant::Secondary if off => ring(e.fill(fade(k.base, 0.5)), k.line),
            ButtonVariant::Secondary => ring(e.fill(k.base).hover_fill(k.tint), k.line),
            ButtonVariant::SecondaryDestructive if off => ring(e.fill(fade(k.base, 0.5)), k.line),
            ButtonVariant::SecondaryDestructive => {
                hover_ring(ringed(e.fill(k.base), 0.0, Color::TRANSPARENT, drop), k.line, fade(k.danger, 0.3), corners)
            }
            ButtonVariant::Ghost if off => e,
            ButtonVariant::Ghost => e.fill(Color::TRANSPARENT).hover_fill(k.tint),
            ButtonVariant::Outline if off => ring(e, k.line),
            ButtonVariant::Outline => {
                if let Some((accent, _)) = self.accent {
                    let line = fade(accent, 0.5);
                    e = hover_ring(
                        ringed(e.fill(Color::TRANSPARENT), 0.0, Color::TRANSPARENT, drop),
                        line,
                        line,
                        corners,
                    );
                    e.hover_fill(fade(accent, 0.1))
                } else {
                    hover_ring(ringed(e, 0.0, Color::TRANSPARENT, drop), k.line, fade(k.focus, 0.25), corners)
                }
            }
        };

        let icon_size = self.icon_size.unwrap_or(font.size);
        if self.loading {
            e = e.child(spinner(if self.size == Size::Base || self.size == Size::Lg { 14.0 } else { 12.0 }, ink));
        } else if let Some(i) = self.icon {
            e = e.child(glyph(i, icon_size, ink));
        }
        if self.shape == Shape::Base {
            let words = say(self.label.clone(), font, ink).a11y_hidden();
            let words = if self.variant == ButtonVariant::Outline && !off && self.accent.is_none() {
                words.group_color(k.text_strong)
            } else {
                words
            };
            e = e.child(words);
        }
        e = e.unselectable().cursor(if off { Cursor::NotAllowed } else { Cursor::Pointer });
        let mut button = headless::Button::new(focus_ring(still(e), k)).label(self.label).disabled(off);
        if let Some(press) = self.press {
            button = button.on_press(press);
        }
        let mut e = button.build().busy(self.loading);
        if self.disabled && !self.loading
            || off && matches!(self.variant, ButtonVariant::Primary | ButtonVariant::Destructive)
        {
            e = e.layer_opacity(0.5);
        }
        wired(e, self.wire)
    }
}

/// A ring that changes colour under the pointer, which a shadow can't do.
fn hover_ring(e: El, rest: Color, hovered: Color, corners: [f32; 4]) -> El {
    let edge = el()
        .pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
        .corners(corners.map(|r| if r > 0.0 { r + 1.0 } else { 0.0 }))
        .border(1.0, rest)
        .group_border(hovered)
        .inert();
    e.hover_group_pointer().child(edge)
}

/// Buttons joined into one control.
pub struct ButtonGroup {
    label: String,
    buttons: Vec<Button>,
}

impl ButtonGroup {
    /// Screen readers read `label` as the group's name.
    pub fn new(label: impl Into<String>) -> ButtonGroup {
        ButtonGroup { label: label.into(), buttons: Vec::new() }
    }

    pub fn child(mut self, button: Button) -> Self {
        self.buttons.push(button);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let last = self.buttons.len().saturating_sub(1);
        row()
            .role("group")
            .label(self.label)
            .w_fit()
            .children(self.buttons.into_iter().enumerate().map(|(i, b)| b.joined(i > 0, i < last).build(k)))
    }
}
