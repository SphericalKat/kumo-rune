use rune::live::Property;
use rune::{Color, Cursor, Curve, El, IntoPressHandler, TextStyle, el, row};

use crate::Theme;
use crate::base::{EASE, FAST, Wire, fade, glyph, hover_ink, one_pixel, recolor, say, whole_pixels, wired};
use crate::icons;
use crate::type_::BASE;

use super::fading_outline;

/// The link variant choices for the app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkVariant {
    /// Uses the default style.
    #[default]
    Default,
    /// The colour of the text around it: pass it to [`Link::color`].
    Current,
    /// No underline.
    Plain,
}

/// A text link.
///
/// ```
/// # use kumo_rune::{Link, Theme};
/// let k = Theme::light();
/// let _ = Link::new("Docs", "https://example.com").build(k);
/// ```
pub struct Link {
    pub(super) label: String,
    variant: LinkVariant,
    style: TextStyle,
    color: Option<Color>,
    external: bool,
    content: Option<El>,
    pill: bool,
    pub(super) url: Option<String>,
    wire: Vec<Wire>,
}

impl Link {
    /// Pressing the link opens `url`.
    pub fn new(label: impl Into<String>, url: impl Into<String>) -> Link {
        let url = url.into();
        let target = url.clone();
        let wire: Vec<Wire> = vec![Box::new(move |e| e.href(target))];
        Link {
            label: label.into(),
            variant: LinkVariant::Default,
            style: BASE,
            color: None,
            external: false,
            content: None,
            pill: false,
            url: Some(url),
            wire,
        }
    }

    /// Runs `press` instead of opening an address.
    pub fn action<M>(label: impl Into<String>, press: impl IntoPressHandler<M>) -> Link {
        let press = press.into_tx_handler();
        let wire: Vec<Wire> = vec![Box::new(move |e| e.on_press(press).press_on_return())];
        Link {
            label: label.into(),
            variant: LinkVariant::Default,
            style: BASE,
            color: None,
            external: false,
            content: None,
            pill: false,
            url: None,
            wire,
        }
    }

    /// Sets the variant of the Link.
    pub fn variant(mut self, variant: LinkVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the color of the Link.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the font of the Link.
    pub fn font(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    /// The external-link arrow after the words. Its stroke is thicker in dark mode.
    pub fn external(mut self) -> Self {
        self.external = true;
        self
    }

    /// Shows `content` instead of the words, such as a [`crate::Badge`].
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Round corners, as a link that wraps a badge has.
    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    /// A stable name for this link, for tracing and tests.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        self.wire.push(Box::new(move |e| e.key(key)));
        self
    }

    /// Builds the Link element for the theme.
    pub fn build(self, k: &Theme) -> El {
        let ink = match (self.color, self.variant) {
            (Some(color), _) => color,
            (None, LinkVariant::Current) => k.text_default,
            _ => k.text_link,
        };
        let motion = Curve::tween_proportional(FAST, EASE);
        let em = self.style.size;
        let plain = self.variant == LinkVariant::Plain;
        let hover_color = fade(ink, 0.7);
        let body = self.content.or_else(|| {
            let words = say(self.label.clone(), self.style, ink).a11y_hidden();
            Some(if plain {
                hover_ink(words, ink, hover_color, motion)
            } else {
                let baseline = rune::text::measure_line_metrics(&self.label, self.style, None)
                    .first()
                    .map_or(em * 0.8, |line| line.baseline);
                let thickness = whole_pixels(em * 0.0625);
                let y = baseline + em * 0.15 - one_pixel();
                let rule = |color: Color| {
                    recolor(
                        el().pin(Some(0.0), Some(y), Some(0.0), None).h(thickness).fill(color),
                        Property::Fill,
                        color,
                        motion,
                    )
                };
                let rest = rule(fade(ink, k.link_line));
                let lit = rule(ink).group_opacity(0.0, 1.0).group_motion(motion, motion);
                el().child(recolor(words, Property::TextColor, ink, motion)).child(rest).child(lit)
            })
        });
        let radius = if self.pill { 999.0 } else { 3.0 };
        let mut e = row()
            .w_fit()
            .items_center()
            .gap(em * 0.1875)
            .radius(radius)
            .role("link")
            .label(self.label)
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .hover_group_pointer();
        if let Some(body) = body {
            e = e.child(body);
        }
        if self.external {
            let i = if k.dark { &icons::EXTERNAL_DARK } else { &icons::EXTERNAL };
            let g = glyph(i, em, ink);
            e = e.child(if plain {
                hover_ink(g, ink, hover_color, motion)
            } else {
                recolor(g, Property::TextColor, ink, motion)
            });
        }
        wired(fading_outline(e, radius, ink, k), self.wire)
    }
}
