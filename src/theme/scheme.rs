//! Colour scheme inputs and derived syntax/chart sub-palettes for the theme engine.

use rune::Color;

use crate::theme::color_math::is_dark_color;
use crate::theme::{Theme, ThemeEngine};

/// Whether a colour scheme has a light or dark background.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Polarity {
    Light,
    Dark,
}

impl Polarity {
    /// Returns `true` for [`Polarity::Dark`].
    pub const fn is_dark(self) -> bool {
        matches!(self, Polarity::Dark)
    }

    /// Converts a `dark` boolean into a [`Polarity`].
    pub const fn from_dark(dark: bool) -> Self {
        if dark { Polarity::Dark } else { Polarity::Light }
    }
}

/// Target WCAG 2.1 contrast level enforced by [`ThemeEngine`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ContrastLevel {
    /// WCAG 2.1 AA: 4.5:1 normal text, 3.0:1 UI/large elements.
    #[default]
    Standard,
    /// WCAG 2.1 AAA: 7.0:1 normal text, 4.5:1 UI/large elements.
    High,
}

/// A developer-supplied colour scheme that [`ThemeEngine`] expands into a complete [`Theme`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorScheme {
    /// Human-readable name for the colour scheme.
    pub name: &'static str,
    /// Whether the scheme is light or dark.
    pub polarity: Polarity,
    /// Primary page background colour.
    pub background: Color,
    /// Primary foreground/text colour.
    pub foreground: Color,
    /// Primary brand/accent colour.
    pub accent: Color,
    /// Optional card/control surface override.
    pub surface: Option<Color>,
    /// Optional elevated surface override.
    pub elevated: Option<Color>,
    /// Optional recessed track/well surface override.
    pub recessed: Option<Color>,
    /// Optional overlay/popover/tooltip surface override.
    pub overlay: Option<Color>,
    /// Optional border/divider colour override.
    pub border: Option<Color>,
    /// Optional muted/secondary text colour override.
    pub muted_foreground: Option<Color>,
    /// Optional link colour override.
    pub link: Option<Color>,
    /// Optional informational accent override.
    pub info: Option<Color>,
    /// Optional success accent override.
    pub success: Option<Color>,
    /// Optional warning accent override.
    pub warning: Option<Color>,
    /// Optional danger/error accent override.
    pub danger: Option<Color>,
    /// Optional orange palette override.
    pub orange: Option<Color>,
    /// Optional teal palette override.
    pub teal: Option<Color>,
    /// Optional purple palette override.
    pub purple: Option<Color>,
    /// Optional pink palette override.
    pub pink: Option<Color>,
}

impl ColorScheme {
    /// Creates a custom scheme from three seed colours, auto-detecting polarity from `background` luminance.
    pub fn from_seed(background: Color, foreground: Color, accent: Color) -> Self {
        Self::new("Custom", Polarity::from_dark(is_dark_color(background)), background, foreground, accent)
    }

    /// Creates a named scheme with an explicit polarity and no optional overrides.
    pub const fn new(
        name: &'static str,
        polarity: Polarity,
        background: Color,
        foreground: Color,
        accent: Color,
    ) -> Self {
        Self {
            name,
            polarity,
            background,
            foreground,
            accent,
            surface: None,
            elevated: None,
            recessed: None,
            overlay: None,
            border: None,
            muted_foreground: None,
            link: None,
            info: None,
            success: None,
            warning: None,
            danger: None,
            orange: None,
            teal: None,
            purple: None,
            pink: None,
        }
    }

    pub const fn with_name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub const fn with_polarity(mut self, polarity: Polarity) -> Self {
        self.polarity = polarity;
        self
    }

    pub const fn with_accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self
    }

    pub const fn with_surface(mut self, color: Color) -> Self {
        self.surface = Some(color);
        self
    }

    pub const fn with_elevated(mut self, color: Color) -> Self {
        self.elevated = Some(color);
        self
    }

    pub const fn with_recessed(mut self, color: Color) -> Self {
        self.recessed = Some(color);
        self
    }

    pub const fn with_overlay(mut self, color: Color) -> Self {
        self.overlay = Some(color);
        self
    }

    pub const fn with_border(mut self, color: Color) -> Self {
        self.border = Some(color);
        self
    }

    pub const fn with_muted_foreground(mut self, color: Color) -> Self {
        self.muted_foreground = Some(color);
        self
    }

    pub const fn with_link(mut self, color: Color) -> Self {
        self.link = Some(color);
        self
    }

    pub const fn with_info(mut self, color: Color) -> Self {
        self.info = Some(color);
        self
    }

    pub const fn with_success(mut self, color: Color) -> Self {
        self.success = Some(color);
        self
    }

    pub const fn with_warning(mut self, color: Color) -> Self {
        self.warning = Some(color);
        self
    }

    pub const fn with_danger(mut self, color: Color) -> Self {
        self.danger = Some(color);
        self
    }

    pub const fn with_orange(mut self, color: Color) -> Self {
        self.orange = Some(color);
        self
    }

    pub const fn with_teal(mut self, color: Color) -> Self {
        self.teal = Some(color);
        self
    }

    pub const fn with_purple(mut self, color: Color) -> Self {
        self.purple = Some(color);
        self
    }

    pub const fn with_pink(mut self, color: Color) -> Self {
        self.pink = Some(color);
        self
    }
}

/// A paired light and dark [`ColorScheme`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorSchemePair {
    pub light: ColorScheme,
    pub dark: ColorScheme,
}

impl ColorSchemePair {
    /// Pairs a light and a dark scheme together.
    pub const fn new(light: ColorScheme, dark: ColorScheme) -> Self {
        Self { light, dark }
    }

    /// Builds a [`Theme`] for the requested polarity using default [`ThemeEngine`] settings.
    pub fn theme(&self, dark: bool) -> Theme {
        Theme::from_scheme(if dark { self.dark } else { self.light })
    }

    /// Returns a [`ThemeEngine`] configured for the requested polarity.
    pub fn engine(&self, dark: bool) -> ThemeEngine {
        ThemeEngine::new(if dark { self.dark } else { self.light })
    }
}

/// Syntax highlighting palette generated by [`ThemeEngine`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SyntaxTheme {
    pub text: Color,
    pub comment: Color,
    pub keyword: Color,
    pub operator: Color,
    pub function: Color,
    pub type_name: Color,
    pub string: Color,
    pub number: Color,
    pub constant: Color,
    pub variable: Color,
    pub parameter: Color,
    pub property: Color,
    pub tag: Color,
    pub attribute: Color,
    pub punctuation: Color,
    pub diff_plus: Color,
    pub diff_minus: Color,
}

/// Chart, pie, sankey, and map colour palette stored on [`Theme`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartTheme {
    pub series: [Color; 6],
    pub attention: Color,
    pub warning: Color,
    pub success: Color,
    pub neutral: Color,
    pub disabled: Color,
    pub skeleton: Color,
    pub sequential: [Color; 5],
    pub text_primary: Color,
    pub text_secondary: Color,
    pub axis_line: Color,
    pub grid_line: Color,
    pub marker_label_bg: Color,
    pub pie_halo: Color,
    pub pie_label: Color,
    pub sankey_link_gray: Color,
    pub sankey_tooltip_text: Color,
    pub sankey_tooltip_bg: Color,
    pub map_area: Color,
    pub map_scale: [Color; 5],
}
