use rune::{Color, El, IconSource, el, row};

use crate::Theme;
use crate::base::{glyph, ringed, say};
use crate::type_::{XS, weight};

/// The badge variant choices for the app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// Uses the primary style.
    #[default]
    Primary,
    /// Uses the secondary style.
    Secondary,
    /// Uses the inverted style.
    Inverted,
    /// Uses the outline style.
    Outline,
    /// Uses the beta style.
    Beta,
    /// Uses the info style.
    Info,
    /// Uses the success style.
    Success,
    /// Uses the warning style.
    Warning,
    /// Uses the error style.
    Error,
    /// Uses the neutral style.
    Neutral,
    /// Uses the red style.
    Red,
    /// Uses the orange style.
    Orange,
    /// Uses the green style.
    Green,
    /// Uses the teal style.
    Teal,
    /// Uses the teal subtle style.
    TealSubtle,
    /// Uses the blue style.
    Blue,
    /// Uses the purple style.
    Purple,
}

/// A small label for a state or a count.
///
/// ```
/// # use kumo_rune::{Badge, BadgeVariant, Theme};
/// let k = Theme::light();
/// let _ = Badge::new("New", BadgeVariant::Secondary).build(k);
/// ```
pub struct Badge {
    label: String,
    content: Option<El>,
    variant: BadgeVariant,
    icon: Option<IconSource>,
    dot: Option<StatusDot>,
}

impl Badge {
    /// A badge in `variant`.
    pub fn new(label: impl Into<String>, variant: BadgeVariant) -> Badge {
        Badge { label: label.into(), content: None, variant, icon: None, dot: None }
    }

    /// A badge in Kumo's default variant, primary.
    pub fn primary(label: impl Into<String>) -> Badge {
        Badge::new(label, BadgeVariant::Primary)
    }

    /// A bordered badge with a coloured dot.
    pub fn dot(label: impl Into<String>, dot: StatusDot) -> Badge {
        Badge { dot: Some(dot), ..Badge::new(label, BadgeVariant::Secondary) }
    }

    /// Replaces the label with content of your own.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// An icon before the label. Kumo's dot appearance shows no icon.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Builds the Badge element for the theme.
    pub fn build(self, k: &Theme) -> El {
        let is_dot = self.dot.is_some();
        let outlined = !is_dot && matches!(self.variant, BadgeVariant::Outline | BadgeVariant::Beta);
        let (fill, ink) = if is_dot {
            (Color::TRANSPARENT, k.text_default)
        } else {
            match self.variant {
                BadgeVariant::Primary | BadgeVariant::Inverted => (k.badge_inverted, k.badge_inverted_text),
                BadgeVariant::Secondary => (k.badge_secondary, k.badge_secondary_text),
                BadgeVariant::Outline => (k.base, k.text_default),
                BadgeVariant::Beta => (Color::TRANSPARENT, k.text_link),
                BadgeVariant::Info => (k.info_tint, k.text_info),
                BadgeVariant::Success => (k.success_tint, k.text_success),
                BadgeVariant::Warning => (k.warning_tint, k.text_warning),
                BadgeVariant::Error => (k.danger_tint, k.text_danger),
                BadgeVariant::Neutral => (k.badge_neutral, Color::WHITE),
                BadgeVariant::Red => (k.badge_red, Color::WHITE),
                BadgeVariant::Orange => (k.badge_orange, Color::BLACK),
                BadgeVariant::Green => (k.badge_green, Color::WHITE),
                BadgeVariant::Teal => (k.badge_teal, Color::WHITE),
                BadgeVariant::TealSubtle => (Color::TRANSPARENT, k.badge_teal_subtle),
                BadgeVariant::Blue => (k.badge_blue, Color::WHITE),
                BadgeVariant::Purple => (k.badge_purple, Color::WHITE),
            }
        };
        let has_icon = self.icon.is_some() && !is_dot;
        let radius = if outlined { 11.0 } else { 10.0 };
        let mut e = row()
            .w_fit()
            .items_center()
            .gap(if is_dot { 6.0 } else { 4.0 })
            .pl(if has_icon { 6.0 } else { 8.0 })
            .pr(8.0)
            .py(2.0)
            .fill(fill)
            .radius(radius);
        if outlined {
            e = match self.variant {
                BadgeVariant::Outline => e.border(1.0, k.fill),
                _ => e.border(1.0, k.brand).border_dash(3.0, 2.0),
            }
            .border_layout();
        }
        if is_dot {
            e = ringed(e, 1.0, k.hairline, &[]);
        }
        if let Some(d) = self.dot
            && d != StatusDot::Info
        {
            e = e.child(d.build(k));
        }
        if has_icon && let Some(i) = self.icon {
            e = e.child(glyph(i, 12.0, ink));
        }
        e = e.child(self.content.unwrap_or_else(|| say(self.label, weight(XS, 500.0), ink)));
        // Kumo rings the badge in its text colour while its link is hovered.
        let out = if outlined { 2.0 } else { 1.0 };
        e.child(
            el().pin(Some(-out), Some(-out), Some(-out), Some(-out))
                .corners([radius + 1.0; 4])
                .border(1.0, ink)
                .group_opacity(0.0, 1.0)
                .inert(),
        )
    }
}

/// A 7-point dot that shows a state. Kumo's `info` dot is empty.
///
/// The dot keeps nothing between frames.
///
/// ```
/// # use kumo_rune::{Badge, StatusDot, Theme};
/// let k = Theme::light();
/// let _ = Badge::dot("Live", StatusDot::Success).build(k);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusDot {
    /// Chooses the neutral option.
    #[default]
    Neutral,
    /// Chooses the info option.
    Info,
    /// Chooses the success option.
    Success,
    /// Chooses the warning option.
    Warning,
    /// Chooses the error option.
    Error,
}

impl StatusDot {
    /// Builds the StatusDot element for the theme.
    pub fn build(self, k: &Theme) -> El {
        let fill = match self {
            StatusDot::Neutral => k.badge_neutral,
            StatusDot::Info => return el().size(0.0, 0.0).a11y_hidden(),
            StatusDot::Success => k.success,
            StatusDot::Warning => k.badge_orange,
            StatusDot::Error => k.badge_red,
        };
        el().size(7.0, 7.0).radius(3.5).fill(fill).a11y_hidden()
    }
}
