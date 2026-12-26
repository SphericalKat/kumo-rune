use rune::{Color, El};

use crate::Theme;
use crate::base::{Size, say, say_pretty};
use crate::type_::{BASE, LG, MD, MONO, MONO_LG, SM, XL, XS, XXL, tabular, weight};

/// Text in Kumo's sizes and colours. Wraps by default; one line with [`Text::truncate`].
///
/// ```
/// # use kumo_rune::{Text, Theme};
/// let k = Theme::light();
/// let _ = Text::new("Hello").build(k);
/// ```
pub struct Text {
    words: String,
    content: Option<El>,
    ink: Ink,
    size: Size,
    mono: bool,
    heading: Heading,
    weight: f32,
    tabular: bool,
    truncate: bool,
    pretty: bool,
    level: Option<u8>,
    line: Option<f32>,
}

enum Heading {
    None,
    Default,
    H1,
    H2,
}

enum Ink {
    Default,
    Subtle,
    Success,
    Error,
    Custom(Color),
}

impl Text {
    /// Plain body text at 14 on 21.
    pub fn new(words: impl Into<String>) -> Text {
        Text {
            words: words.into(),
            content: None,
            ink: Ink::Default,
            size: Size::Base,
            mono: false,
            heading: Heading::None,
            weight: 400.0,
            tabular: false,
            truncate: false,
            pretty: false,
            level: None,
            line: None,
        }
    }

    /// Replaces the words with an element of your own. The element brings its own font and colour.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// A heading at 16 on 24, weight 600. Pass [`Text::level`] for a semantic heading.
    pub fn heading(mut self) -> Self {
        self.heading = Heading::Default;
        self
    }

    /// Kumo's deprecated page-title heading: 30 on 36, weight 600.
    pub fn heading1(mut self) -> Self {
        self.heading = Heading::H1;
        self
    }

    /// Kumo's deprecated section heading: 24 on 32, weight 600.
    pub fn heading2(mut self) -> Self {
        self.heading = Heading::H2;
        self
    }

    /// Makes this a semantic heading at `level` (1 to 6).
    pub fn level(mut self, level: u8) -> Self {
        self.level = Some(level);
        self
    }

    /// 12, 13, 14 or 16 points. Headings grow only at `Lg`; mono grows to 14 on 21 at `Lg`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Tabular digits, so numbers keep their width as they change.
    pub fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }

    /// Kumo's `bold` prop: weight 500.
    pub fn bold(mut self) -> Self {
        self.weight = 500.0;
        self
    }

    /// Weight 600.
    pub fn semibold(mut self) -> Self {
        self.weight = 600.0;
        self
    }

    /// Weight 700, the weight of an HTML `strong` element.
    pub fn strong(mut self) -> Self {
        self.weight = 700.0;
        self
    }

    /// The line height in points.
    pub fn leading(mut self, px: f32) -> Self {
        self.line = Some(px);
        self
    }

    /// Quieter text.
    pub fn secondary(mut self) -> Self {
        self.ink = Ink::Subtle;
        self
    }

    /// Link-coloured text for a success message.
    pub fn success(mut self) -> Self {
        self.ink = Ink::Success;
        self
    }

    /// Danger-coloured text for an error message.
    pub fn error(mut self) -> Self {
        self.ink = Ink::Error;
        self
    }

    /// Monospaced text. At `Lg` it is 14 on 21; otherwise 13 on 18.57.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Any colour you choose.
    pub fn color(mut self, color: Color) -> Self {
        self.ink = Ink::Custom(color);
        self
    }

    /// Cuts the text with an ellipsis when it overflows its container.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }

    /// Keeps a paragraph from ending on one short word. Kumo does this for all text in a dialog.
    pub fn pretty(mut self) -> Self {
        self.pretty = true;
        self
    }

    /// Builds the text.
    pub fn build(self, k: &Theme) -> El {
        let ink = match self.ink {
            Ink::Default => k.text_default,
            Ink::Subtle => k.text_subtle,
            Ink::Success => k.text_link,
            Ink::Error => k.text_danger,
            Ink::Custom(color) => color,
        };
        let style = match self.heading {
            Heading::H1 => weight(XXL, 600.0),
            Heading::H2 => weight(XL, 600.0),
            Heading::Default => weight(if self.size == Size::Lg { LG } else { MD }, 600.0),
            Heading::None if self.mono => {
                if self.size == Size::Lg {
                    MONO_LG
                } else {
                    MONO
                }
            }
            Heading::None => {
                let style = match self.size {
                    Size::Xs => XS,
                    Size::Sm => SM,
                    Size::Base => BASE,
                    Size::Lg => MD,
                };
                weight(style, self.weight)
            }
        };
        let style = if self.tabular { tabular(style) } else { style };
        let style = if let Some(px) = self.line { style.lh(px) } else { style };
        let e = match self.content {
            Some(e) if self.truncate => e.truncate().min_w(0.0),
            Some(e) => e,
            None => {
                let paragraph = matches!(self.heading, Heading::None) && !self.mono;
                let e = if self.pretty { say_pretty(self.words, style, ink) } else { say(self.words, style, ink) };
                let e = if self.truncate { e.truncate().min_w(0.0) } else { e.wrap() };
                if paragraph { e.copy_breaks(2, 2) } else { e }
            }
        };
        match self.level {
            Some(level) => e.role("heading").level(level.into()),
            None => e,
        }
    }
}
