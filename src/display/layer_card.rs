use rune::{El, col, row};

use crate::Theme;
use crate::base::{SHADOW_XS, ringed, say};
use crate::type_::{BASE, weight};

/// A card with a quiet header and a raised body.
///
/// ```
/// # use kumo_rune::{LayerCard, Text, Theme};
/// let k = Theme::light();
/// let body = Text::new("Last hour").build(k);
/// let _ = LayerCard::new("Recent requests", body, k).build(k);
/// ```
pub struct LayerCard {
    secondary: El,
    primary: El,
    width: Option<f32>,
    max_width: Option<f32>,
}

impl LayerCard {
    /// Creates a new LayerCard.
    pub fn new(title: impl Into<String>, body: El, k: &Theme) -> LayerCard {
        LayerCard::with_header(say(title, weight(BASE, 500.0), k.text_subtle), body)
    }

    /// Sets the header and returns the updated LayerCard.
    pub fn with_header(header: El, body: El) -> LayerCard {
        LayerCard { secondary: header, primary: body, width: None, max_width: None }
    }

    /// A single-surface card without a header or raised body.
    pub fn surface(content: El, k: &Theme) -> El {
        surface(content, k)
    }

    /// Sets the width of the LayerCard.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// Sets the maximum width of the LayerCard.
    pub fn max_width(mut self, points: f32) -> Self {
        self.max_width = Some(points);
        self
    }

    /// Builds the LayerCard element for the theme.
    pub fn build(self, k: &Theme) -> El {
        let head = row().w_full().items_center().gap(8.0).px(16.0).py(8.0).child(self.secondary);
        let body =
            col().w_full().gap(8.0).pt(16.0).pr(12.0).pb(16.0).pl(16.0).radius(8.0).fill(k.base).child(self.primary);
        let card = col().w_full().radius(8.0).clip_rounded(8.0).fill(k.elevated).child(head);
        let card = card.child(ringed(body, 1.0, k.fill, &[]));
        let root = ringed(col().w_full().radius(8.0), 1.0, k.hairline, &[]).child(card);
        match (self.width, self.max_width) {
            (Some(width), _) => root.w(width),
            (None, Some(max)) => root.max_w(max),
            (None, None) => root,
        }
    }
}

/// A plain surface with a ring and a small shadow. It clips `content` to its corners.
pub fn surface(content: El, k: &Theme) -> El {
    let inner = col().w_full().radius(8.0).clip_rounded(8.0).fill(k.base).child(content);
    ringed(col().w_full().radius(8.0), 1.0, k.line, SHADOW_XS).child(inner)
}
