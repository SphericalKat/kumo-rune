//! Built-in color scheme palettes, theme presets, and paired theme families.

use std::sync::LazyLock;

use rune::Color;

use super::Theme;
use super::engine::ThemeEngine;
use super::scheme::{ColorScheme, ContrastLevel, Polarity};

struct PaletteSpec {
    name: &'static str,
    polarity: Polarity,
    bg: u32,
    fg: u32,
    accent: u32,
    surface: u32,
    elevated: u32,
    recessed: u32,
    overlay: u32,
    border: u32,
    muted: u32,
    info: u32,
    success: u32,
    warning: u32,
    danger: u32,
    orange: u32,
    teal: u32,
    purple: u32,
    pink: u32,
}

fn scheme_from_spec(p: PaletteSpec) -> ColorScheme {
    ColorScheme::new(p.name, p.polarity, Color::srgb(p.bg), Color::srgb(p.fg), Color::srgb(p.accent))
        .with_surface(Color::srgb(p.surface))
        .with_elevated(Color::srgb(p.elevated))
        .with_recessed(Color::srgb(p.recessed))
        .with_overlay(Color::srgb(p.overlay))
        .with_border(Color::srgb(p.border))
        .with_muted_foreground(Color::srgb(p.muted))
        .with_info(Color::srgb(p.info))
        .with_success(Color::srgb(p.success))
        .with_warning(Color::srgb(p.warning))
        .with_danger(Color::srgb(p.danger))
        .with_orange(Color::srgb(p.orange))
        .with_teal(Color::srgb(p.teal))
        .with_purple(Color::srgb(p.purple))
        .with_pink(Color::srgb(p.pink))
}

impl ColorScheme {
    /// Catppuccin Latte (light).
    pub fn catppuccin_latte() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Catppuccin Latte",
            polarity: Polarity::Light,
            bg: 0xeff1f5,
            fg: 0x4c4f69,
            accent: 0x1e66f5,
            surface: 0xe6e9ef,
            elevated: 0xdce0e8,
            recessed: 0xccd0da,
            overlay: 0xe6e9ef,
            border: 0xbcc0cc,
            muted: 0x6c6f85,
            info: 0x209fb5,
            success: 0x40a02b,
            warning: 0xdf8e1d,
            danger: 0xd20f39,
            orange: 0xfe640b,
            teal: 0x179299,
            purple: 0x8839ef,
            pink: 0xea76cb,
        })
    }

    /// Catppuccin Frappé (dark).
    pub fn catppuccin_frappe() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Catppuccin Frappé",
            polarity: Polarity::Dark,
            bg: 0x303446,
            fg: 0xc6d0f5,
            accent: 0x8caaee,
            surface: 0x292c3c,
            elevated: 0x414559,
            recessed: 0x232634,
            overlay: 0x414559,
            border: 0x51576d,
            muted: 0xa5adce,
            info: 0x85c1dc,
            success: 0xa6d189,
            warning: 0xe5c890,
            danger: 0xe78284,
            orange: 0xef9f76,
            teal: 0x81c8be,
            purple: 0xca9ee6,
            pink: 0xf4b8e4,
        })
    }

    /// Catppuccin Macchiato (dark).
    pub fn catppuccin_macchiato() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Catppuccin Macchiato",
            polarity: Polarity::Dark,
            bg: 0x24273a,
            fg: 0xcad3f5,
            accent: 0x8aadf4,
            surface: 0x1e2030,
            elevated: 0x363a4f,
            recessed: 0x181926,
            overlay: 0x363a4f,
            border: 0x494d64,
            muted: 0xa5adcb,
            info: 0x7dc4e4,
            success: 0xa6da95,
            warning: 0xeed49f,
            danger: 0xed8796,
            orange: 0xf5a97f,
            teal: 0x8bd5ca,
            purple: 0xc6a0f6,
            pink: 0xf5bde6,
        })
    }

    /// Catppuccin Mocha (dark).
    pub fn catppuccin_mocha() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Catppuccin Mocha",
            polarity: Polarity::Dark,
            bg: 0x1e1e2e,
            fg: 0xcdd6f4,
            accent: 0x89b4fa,
            surface: 0x181825,
            elevated: 0x313244,
            recessed: 0x11111b,
            overlay: 0x313244,
            border: 0x45475a,
            muted: 0xa6adc8,
            info: 0x74c7ec,
            success: 0xa6e3a1,
            warning: 0xf9e2af,
            danger: 0xf38ba8,
            orange: 0xfab387,
            teal: 0x94e2d5,
            purple: 0xcba6f7,
            pink: 0xf5c2e7,
        })
    }

    /// Nord Light.
    pub fn nord_light() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Nord Light",
            polarity: Polarity::Light,
            bg: 0xeceff4,
            fg: 0x2e3440,
            accent: 0x5e81ac,
            surface: 0xe5e9f0,
            elevated: 0xe5e9f0,
            recessed: 0xd8dee9,
            overlay: 0xeceff4,
            border: 0xd8dee9,
            muted: 0x4c566a,
            info: 0x5e81ac,
            success: 0xa3be8c,
            warning: 0xebcb8b,
            danger: 0xbf616a,
            orange: 0xd08770,
            teal: 0x8fbcbb,
            purple: 0xb48ead,
            pink: 0xb48ead,
        })
    }

    /// Nord (dark).
    pub fn nord() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Nord",
            polarity: Polarity::Dark,
            bg: 0x2e3440,
            fg: 0xeceff4,
            accent: 0x88c0d0,
            surface: 0x3b4252,
            elevated: 0x434c5e,
            recessed: 0x242933,
            overlay: 0x434c5e,
            border: 0x4c566a,
            muted: 0xd8dee9,
            info: 0x81a1c1,
            success: 0xa3be8c,
            warning: 0xebcb8b,
            danger: 0xbf616a,
            orange: 0xd08770,
            teal: 0x8fbcbb,
            purple: 0xb48ead,
            pink: 0xb48ead,
        })
    }

    /// Nord Deep (darker Polar Night variant for high-depth / OLED dark UIs).
    pub fn nord_deep() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Nord Deep",
            polarity: Polarity::Dark,
            bg: 0x191d24,
            fg: 0xeceff4,
            accent: 0x88c0d0,
            surface: 0x1e222a,
            elevated: 0x242933,
            recessed: 0x13161c,
            overlay: 0x242933,
            border: 0x3b4252,
            muted: 0xd8dee9,
            info: 0x81a1c1,
            success: 0xa3be8c,
            warning: 0xebcb8b,
            danger: 0xbf616a,
            orange: 0xd08770,
            teal: 0x8fbcbb,
            purple: 0xb48ead,
            pink: 0xb48ead,
        })
    }

    /// Nord Frost Light (light variant emphasizing cool Frost blues).
    pub fn nord_frost_light() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Nord Frost Light",
            polarity: Polarity::Light,
            bg: 0xeceff4,
            fg: 0x2e3440,
            accent: 0x5e81ac,
            surface: 0xe5e9f0,
            elevated: 0xdfe5ee,
            recessed: 0xd8dee9,
            overlay: 0xeceff4,
            border: 0xc8d3e3,
            muted: 0x4c566a,
            info: 0x81a1c1,
            success: 0xa3be8c,
            warning: 0xebcb8b,
            danger: 0xbf616a,
            orange: 0xd08770,
            teal: 0x8fbcbb,
            purple: 0xb48ead,
            pink: 0xb48ead,
        })
    }

    /// Nord Frost (dark variant emphasizing muted Frost blue `nord9`).
    pub fn nord_frost() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Nord Frost",
            polarity: Polarity::Dark,
            bg: 0x2e3440,
            fg: 0xeceff4,
            accent: 0x81a1c1,
            surface: 0x3b4252,
            elevated: 0x434c5e,
            recessed: 0x242933,
            overlay: 0x434c5e,
            border: 0x4c566a,
            muted: 0xd8dee9,
            info: 0x88c0d0,
            success: 0xa3be8c,
            warning: 0xebcb8b,
            danger: 0xbf616a,
            orange: 0xd08770,
            teal: 0x8fbcbb,
            purple: 0xb48ead,
            pink: 0xb48ead,
        })
    }

    /// Nord Aurora Light (light variant accented with Aurora purple `nord15`).
    pub fn nord_aurora_light() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Nord Aurora Light",
            polarity: Polarity::Light,
            bg: 0xeceff4,
            fg: 0x2e3440,
            accent: 0xb48ead,
            surface: 0xe5e9f0,
            elevated: 0xe5e9f0,
            recessed: 0xd8dee9,
            overlay: 0xeceff4,
            border: 0xd8dee9,
            muted: 0x4c566a,
            info: 0x5e81ac,
            success: 0xa3be8c,
            warning: 0xebcb8b,
            danger: 0xbf616a,
            orange: 0xd08770,
            teal: 0x8fbcbb,
            purple: 0xb48ead,
            pink: 0xbf616a,
        })
    }

    /// Nord Aurora (dark variant accented with Aurora purple `nord15`).
    pub fn nord_aurora() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Nord Aurora",
            polarity: Polarity::Dark,
            bg: 0x2e3440,
            fg: 0xeceff4,
            accent: 0xb48ead,
            surface: 0x3b4252,
            elevated: 0x434c5e,
            recessed: 0x242933,
            overlay: 0x434c5e,
            border: 0x4c566a,
            muted: 0xd8dee9,
            info: 0x88c0d0,
            success: 0xa3be8c,
            warning: 0xebcb8b,
            danger: 0xbf616a,
            orange: 0xd08770,
            teal: 0x8fbcbb,
            purple: 0xb48ead,
            pink: 0xd08770,
        })
    }

    /// Tokyo Night Day (light).
    pub fn tokyo_night_day() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Tokyo Night Day",
            polarity: Polarity::Light,
            bg: 0xe1e2e7,
            fg: 0x3760bf,
            accent: 0x2e7de9,
            surface: 0xd5d6db,
            elevated: 0xe9e9ec,
            recessed: 0xc4c8da,
            overlay: 0xe9e9ec,
            border: 0xa1a6c5,
            muted: 0x6172b0,
            info: 0x007197,
            success: 0x587539,
            warning: 0x8c6c3e,
            danger: 0xf52a65,
            orange: 0xb15c00,
            teal: 0x118c74,
            purple: 0x9854f1,
            pink: 0xd20065,
        })
    }

    /// Tokyo Night (dark).
    pub fn tokyo_night() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Tokyo Night",
            polarity: Polarity::Dark,
            bg: 0x1a1b26,
            fg: 0xc0caf5,
            accent: 0x7aa2f7,
            surface: 0x24283b,
            elevated: 0x292e42,
            recessed: 0x16161e,
            overlay: 0x292e42,
            border: 0x3b4261,
            muted: 0xa9b1d6,
            info: 0x7dcfff,
            success: 0x9ece6a,
            warning: 0xe0af68,
            danger: 0xf7768e,
            orange: 0xff9e64,
            teal: 0x73daca,
            purple: 0xbb9af7,
            pink: 0xff007c,
        })
    }

    /// Gruvbox Light.
    pub fn gruvbox_light() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Gruvbox Light",
            polarity: Polarity::Light,
            bg: 0xfbf1c7,
            fg: 0x3c3836,
            accent: 0x076678,
            surface: 0xf2e5bc,
            elevated: 0xebdbb2,
            recessed: 0xd5c4a1,
            overlay: 0xebdbb2,
            border: 0xbdae93,
            muted: 0x665c54,
            info: 0x076678,
            success: 0x79740e,
            warning: 0xb57614,
            danger: 0x9d0006,
            orange: 0xaf3a03,
            teal: 0x427b58,
            purple: 0x8f3f71,
            pink: 0xb16286,
        })
    }

    /// Gruvbox Dark.
    pub fn gruvbox_dark() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Gruvbox Dark",
            polarity: Polarity::Dark,
            bg: 0x282828,
            fg: 0xebdbb2,
            accent: 0x83a598,
            surface: 0x3c3836,
            elevated: 0x504945,
            recessed: 0x1d2021,
            overlay: 0x3c3836,
            border: 0x665c54,
            muted: 0xbdae93,
            info: 0x83a598,
            success: 0xb8bb26,
            warning: 0xfabd2f,
            danger: 0xfb4934,
            orange: 0xfe8019,
            teal: 0x8ec07c,
            purple: 0xd3869b,
            pink: 0xd3869b,
        })
    }

    /// Rosé Pine Dawn (light).
    pub fn rose_pine_dawn() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Rosé Pine Dawn",
            polarity: Polarity::Light,
            bg: 0xfaf4ed,
            fg: 0x575279,
            accent: 0x286983,
            surface: 0xfffaf3,
            elevated: 0xf2e9e1,
            recessed: 0xdfdad9,
            overlay: 0xfffaf3,
            border: 0xcecacd,
            muted: 0x797593,
            info: 0x56949f,
            success: 0x286983,
            warning: 0xea9d34,
            danger: 0xb4637a,
            orange: 0xd7827e,
            teal: 0x56949f,
            purple: 0x907aa9,
            pink: 0xd7827e,
        })
    }

    /// Rosé Pine (dark).
    pub fn rose_pine() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Rosé Pine",
            polarity: Polarity::Dark,
            bg: 0x191724,
            fg: 0xe0def4,
            accent: 0xc4a7e7,
            surface: 0x1f1d2e,
            elevated: 0x26233a,
            recessed: 0x14121d,
            overlay: 0x26233a,
            border: 0x403d52,
            muted: 0x908caa,
            info: 0x9ccfd8,
            success: 0x31748f,
            warning: 0xf6c177,
            danger: 0xeb6f92,
            orange: 0xebbcba,
            teal: 0x9ccfd8,
            purple: 0xc4a7e7,
            pink: 0xeb6f92,
        })
    }

    /// Solarized Light.
    pub fn solarized_light() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Solarized Light",
            polarity: Polarity::Light,
            bg: 0xfdf6e3,
            fg: 0x586e75,
            accent: 0x268bd2,
            surface: 0xeee8d5,
            elevated: 0xeee8d5,
            recessed: 0xe3dcc5,
            overlay: 0xfdf6e3,
            border: 0x93a1a1,
            muted: 0x657b83,
            info: 0x268bd2,
            success: 0x859900,
            warning: 0xb58900,
            danger: 0xdc322f,
            orange: 0xcb4b16,
            teal: 0x2aa198,
            purple: 0x6c71c4,
            pink: 0xd33682,
        })
    }

    /// Solarized Dark.
    pub fn solarized_dark() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Solarized Dark",
            polarity: Polarity::Dark,
            bg: 0x002b36,
            fg: 0x839496,
            accent: 0x268bd2,
            surface: 0x073642,
            elevated: 0x0b404e,
            recessed: 0x00212b,
            overlay: 0x073642,
            border: 0x586e75,
            muted: 0x586e75,
            info: 0x268bd2,
            success: 0x859900,
            warning: 0xb58900,
            danger: 0xdc322f,
            orange: 0xcb4b16,
            teal: 0x2aa198,
            purple: 0x6c71c4,
            pink: 0xd33682,
        })
    }

    /// Dracula (dark).
    pub fn dracula() -> ColorScheme {
        scheme_from_spec(PaletteSpec {
            name: "Dracula",
            polarity: Polarity::Dark,
            bg: 0x282a36,
            fg: 0xf8f8f2,
            accent: 0xbd93f9,
            surface: 0x21222c,
            elevated: 0x44475a,
            recessed: 0x1e1f29,
            overlay: 0x383a59,
            border: 0x6272a4,
            muted: 0x6272a4,
            info: 0x8be9fd,
            success: 0x50fa7b,
            warning: 0xf1fa8c,
            danger: 0xff5555,
            orange: 0xffb86c,
            teal: 0x8be9fd,
            purple: 0xbd93f9,
            pink: 0xff79c6,
        })
    }
}

/// All 24 built-in theme presets (Kumo Light/Dark plus 22 curated palettes and variants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemePreset {
    KumoLight,
    KumoDark,
    CatppuccinLatte,
    CatppuccinFrappe,
    CatppuccinMacchiato,
    CatppuccinMocha,
    NordLight,
    Nord,
    NordDeep,
    NordFrostLight,
    NordFrost,
    NordAuroraLight,
    NordAurora,
    NordHighContrastLight,
    NordHighContrast,
    TokyoNightDay,
    TokyoNight,
    GruvboxLight,
    GruvboxDark,
    RosePineDawn,
    RosePine,
    SolarizedLight,
    SolarizedDark,
    Dracula,
}

const ALL_PRESETS: &[ThemePreset] = &[
    ThemePreset::KumoLight,
    ThemePreset::KumoDark,
    ThemePreset::CatppuccinLatte,
    ThemePreset::CatppuccinFrappe,
    ThemePreset::CatppuccinMacchiato,
    ThemePreset::CatppuccinMocha,
    ThemePreset::NordLight,
    ThemePreset::Nord,
    ThemePreset::NordDeep,
    ThemePreset::NordFrostLight,
    ThemePreset::NordFrost,
    ThemePreset::NordAuroraLight,
    ThemePreset::NordAurora,
    ThemePreset::NordHighContrastLight,
    ThemePreset::NordHighContrast,
    ThemePreset::TokyoNightDay,
    ThemePreset::TokyoNight,
    ThemePreset::GruvboxLight,
    ThemePreset::GruvboxDark,
    ThemePreset::RosePineDawn,
    ThemePreset::RosePine,
    ThemePreset::SolarizedLight,
    ThemePreset::SolarizedDark,
    ThemePreset::Dracula,
];

static CATPPUCCIN_LATTE: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::catppuccin_latte()));
static CATPPUCCIN_FRAPPE: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::catppuccin_frappe()));
static CATPPUCCIN_MACCHIATO: LazyLock<Theme> =
    LazyLock::new(|| Theme::from_scheme(ColorScheme::catppuccin_macchiato()));
static CATPPUCCIN_MOCHA: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::catppuccin_mocha()));
static NORD_LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::nord_light()));
static NORD: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::nord()));
static NORD_DEEP: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::nord_deep()));
static NORD_FROST_LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::nord_frost_light()));
static NORD_FROST: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::nord_frost()));
static NORD_AURORA_LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::nord_aurora_light()));
static NORD_AURORA: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::nord_aurora()));
static NORD_HIGH_CONTRAST_LIGHT: LazyLock<Theme> =
    LazyLock::new(|| ThemeEngine::new(ColorScheme::nord_light()).contrast(ContrastLevel::High).build());
static NORD_HIGH_CONTRAST: LazyLock<Theme> =
    LazyLock::new(|| ThemeEngine::new(ColorScheme::nord()).contrast(ContrastLevel::High).build());
static TOKYO_NIGHT_DAY: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::tokyo_night_day()));
static TOKYO_NIGHT: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::tokyo_night()));
static GRUVBOX_LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::gruvbox_light()));
static GRUVBOX_DARK: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::gruvbox_dark()));
static ROSE_PINE_DAWN: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::rose_pine_dawn()));
static ROSE_PINE: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::rose_pine()));
static SOLARIZED_LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::solarized_light()));
static SOLARIZED_DARK: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::solarized_dark()));
static DRACULA: LazyLock<Theme> = LazyLock::new(|| Theme::from_scheme(ColorScheme::dracula()));

impl ThemePreset {
    /// Every built-in preset in canonical order.
    pub const fn all() -> &'static [ThemePreset] {
        ALL_PRESETS
    }

    /// Human-readable display name.
    pub const fn name(self) -> &'static str {
        match self {
            ThemePreset::KumoLight => "Kumo Light",
            ThemePreset::KumoDark => "Kumo Dark",
            ThemePreset::CatppuccinLatte => "Catppuccin Latte",
            ThemePreset::CatppuccinFrappe => "Catppuccin Frappé",
            ThemePreset::CatppuccinMacchiato => "Catppuccin Macchiato",
            ThemePreset::CatppuccinMocha => "Catppuccin Mocha",
            ThemePreset::NordLight => "Nord Light",
            ThemePreset::Nord => "Nord",
            ThemePreset::NordDeep => "Nord Deep",
            ThemePreset::NordFrostLight => "Nord Frost Light",
            ThemePreset::NordFrost => "Nord Frost",
            ThemePreset::NordAuroraLight => "Nord Aurora Light",
            ThemePreset::NordAurora => "Nord Aurora",
            ThemePreset::NordHighContrastLight => "Nord High Contrast Light",
            ThemePreset::NordHighContrast => "Nord High Contrast",
            ThemePreset::TokyoNightDay => "Tokyo Night Day",
            ThemePreset::TokyoNight => "Tokyo Night",
            ThemePreset::GruvboxLight => "Gruvbox Light",
            ThemePreset::GruvboxDark => "Gruvbox Dark",
            ThemePreset::RosePineDawn => "Rosé Pine Dawn",
            ThemePreset::RosePine => "Rosé Pine",
            ThemePreset::SolarizedLight => "Solarized Light",
            ThemePreset::SolarizedDark => "Solarized Dark",
            ThemePreset::Dracula => "Dracula",
        }
    }

    /// Kebab-case identifier slug.
    pub const fn slug(self) -> &'static str {
        match self {
            ThemePreset::KumoLight => "kumo-light",
            ThemePreset::KumoDark => "kumo-dark",
            ThemePreset::CatppuccinLatte => "catppuccin-latte",
            ThemePreset::CatppuccinFrappe => "catppuccin-frappe",
            ThemePreset::CatppuccinMacchiato => "catppuccin-macchiato",
            ThemePreset::CatppuccinMocha => "catppuccin-mocha",
            ThemePreset::NordLight => "nord-light",
            ThemePreset::Nord => "nord",
            ThemePreset::NordDeep => "nord-deep",
            ThemePreset::NordFrostLight => "nord-frost-light",
            ThemePreset::NordFrost => "nord-frost",
            ThemePreset::NordAuroraLight => "nord-aurora-light",
            ThemePreset::NordAurora => "nord-aurora",
            ThemePreset::NordHighContrastLight => "nord-high-contrast-light",
            ThemePreset::NordHighContrast => "nord-high-contrast",
            ThemePreset::TokyoNightDay => "tokyo-night-day",
            ThemePreset::TokyoNight => "tokyo-night",
            ThemePreset::GruvboxLight => "gruvbox-light",
            ThemePreset::GruvboxDark => "gruvbox-dark",
            ThemePreset::RosePineDawn => "rose-pine-dawn",
            ThemePreset::RosePine => "rose-pine",
            ThemePreset::SolarizedLight => "solarized-light",
            ThemePreset::SolarizedDark => "solarized-dark",
            ThemePreset::Dracula => "dracula",
        }
    }

    /// Looks up a preset by its kebab-case slug.
    pub fn from_slug(slug: &str) -> Option<ThemePreset> {
        Self::all().iter().copied().find(|p| p.slug() == slug)
    }

    /// Whether the preset is light or dark.
    pub const fn polarity(self) -> Polarity {
        match self {
            ThemePreset::KumoLight
            | ThemePreset::CatppuccinLatte
            | ThemePreset::NordLight
            | ThemePreset::NordFrostLight
            | ThemePreset::NordAuroraLight
            | ThemePreset::NordHighContrastLight
            | ThemePreset::TokyoNightDay
            | ThemePreset::GruvboxLight
            | ThemePreset::RosePineDawn
            | ThemePreset::SolarizedLight => Polarity::Light,
            ThemePreset::KumoDark
            | ThemePreset::CatppuccinFrappe
            | ThemePreset::CatppuccinMacchiato
            | ThemePreset::CatppuccinMocha
            | ThemePreset::Nord
            | ThemePreset::NordDeep
            | ThemePreset::NordFrost
            | ThemePreset::NordAurora
            | ThemePreset::NordHighContrast
            | ThemePreset::TokyoNight
            | ThemePreset::GruvboxDark
            | ThemePreset::RosePine
            | ThemePreset::SolarizedDark
            | ThemePreset::Dracula => Polarity::Dark,
        }
    }

    /// The underlying [`ColorScheme`], or `None` for the hardcoded Kumo defaults.
    pub fn scheme(self) -> Option<ColorScheme> {
        match self {
            ThemePreset::KumoLight | ThemePreset::KumoDark => None,
            ThemePreset::CatppuccinLatte => Some(ColorScheme::catppuccin_latte()),
            ThemePreset::CatppuccinFrappe => Some(ColorScheme::catppuccin_frappe()),
            ThemePreset::CatppuccinMacchiato => Some(ColorScheme::catppuccin_macchiato()),
            ThemePreset::CatppuccinMocha => Some(ColorScheme::catppuccin_mocha()),
            ThemePreset::NordLight => Some(ColorScheme::nord_light()),
            ThemePreset::Nord => Some(ColorScheme::nord()),
            ThemePreset::NordDeep => Some(ColorScheme::nord_deep()),
            ThemePreset::NordFrostLight => Some(ColorScheme::nord_frost_light()),
            ThemePreset::NordFrost => Some(ColorScheme::nord_frost()),
            ThemePreset::NordAuroraLight => Some(ColorScheme::nord_aurora_light()),
            ThemePreset::NordAurora => Some(ColorScheme::nord_aurora()),
            ThemePreset::NordHighContrastLight => Some(ColorScheme::nord_light().with_name(self.name())),
            ThemePreset::NordHighContrast => Some(ColorScheme::nord().with_name(self.name())),
            ThemePreset::TokyoNightDay => Some(ColorScheme::tokyo_night_day()),
            ThemePreset::TokyoNight => Some(ColorScheme::tokyo_night()),
            ThemePreset::GruvboxLight => Some(ColorScheme::gruvbox_light()),
            ThemePreset::GruvboxDark => Some(ColorScheme::gruvbox_dark()),
            ThemePreset::RosePineDawn => Some(ColorScheme::rose_pine_dawn()),
            ThemePreset::RosePine => Some(ColorScheme::rose_pine()),
            ThemePreset::SolarizedLight => Some(ColorScheme::solarized_light()),
            ThemePreset::SolarizedDark => Some(ColorScheme::solarized_dark()),
            ThemePreset::Dracula => Some(ColorScheme::dracula()),
        }
    }

    /// The cached [`Theme`] for this preset.
    pub fn theme(self) -> &'static Theme {
        match self {
            ThemePreset::KumoLight => Theme::light(),
            ThemePreset::KumoDark => Theme::dark(),
            ThemePreset::CatppuccinLatte => &CATPPUCCIN_LATTE,
            ThemePreset::CatppuccinFrappe => &CATPPUCCIN_FRAPPE,
            ThemePreset::CatppuccinMacchiato => &CATPPUCCIN_MACCHIATO,
            ThemePreset::CatppuccinMocha => &CATPPUCCIN_MOCHA,
            ThemePreset::NordLight => &NORD_LIGHT,
            ThemePreset::Nord => &NORD,
            ThemePreset::NordDeep => &NORD_DEEP,
            ThemePreset::NordFrostLight => &NORD_FROST_LIGHT,
            ThemePreset::NordFrost => &NORD_FROST,
            ThemePreset::NordAuroraLight => &NORD_AURORA_LIGHT,
            ThemePreset::NordAurora => &NORD_AURORA,
            ThemePreset::NordHighContrastLight => &NORD_HIGH_CONTRAST_LIGHT,
            ThemePreset::NordHighContrast => &NORD_HIGH_CONTRAST,
            ThemePreset::TokyoNightDay => &TOKYO_NIGHT_DAY,
            ThemePreset::TokyoNight => &TOKYO_NIGHT,
            ThemePreset::GruvboxLight => &GRUVBOX_LIGHT,
            ThemePreset::GruvboxDark => &GRUVBOX_DARK,
            ThemePreset::RosePineDawn => &ROSE_PINE_DAWN,
            ThemePreset::RosePine => &ROSE_PINE,
            ThemePreset::SolarizedLight => &SOLARIZED_LIGHT,
            ThemePreset::SolarizedDark => &SOLARIZED_DARK,
            ThemePreset::Dracula => &DRACULA,
        }
    }

    /// The [`ThemeFamily`] containing this preset.
    pub const fn family(self) -> ThemeFamily {
        match self {
            ThemePreset::KumoLight | ThemePreset::KumoDark => ThemeFamily::Kumo,
            ThemePreset::CatppuccinLatte | ThemePreset::CatppuccinMocha => ThemeFamily::Catppuccin,
            ThemePreset::CatppuccinFrappe => ThemeFamily::CatppuccinFrappe,
            ThemePreset::CatppuccinMacchiato => ThemeFamily::CatppuccinMacchiato,
            ThemePreset::NordLight | ThemePreset::Nord => ThemeFamily::Nord,
            ThemePreset::NordDeep => ThemeFamily::NordDeep,
            ThemePreset::NordFrostLight | ThemePreset::NordFrost => ThemeFamily::NordFrost,
            ThemePreset::NordAuroraLight | ThemePreset::NordAurora => ThemeFamily::NordAurora,
            ThemePreset::NordHighContrastLight | ThemePreset::NordHighContrast => ThemeFamily::NordHighContrast,
            ThemePreset::TokyoNightDay | ThemePreset::TokyoNight => ThemeFamily::TokyoNight,
            ThemePreset::GruvboxLight | ThemePreset::GruvboxDark => ThemeFamily::Gruvbox,
            ThemePreset::RosePineDawn | ThemePreset::RosePine => ThemeFamily::RosePine,
            ThemePreset::SolarizedLight | ThemePreset::SolarizedDark => ThemeFamily::Solarized,
            ThemePreset::Dracula => ThemeFamily::Dracula,
        }
    }
}

/// Paired light/dark theme families for adaptive UIs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeFamily {
    #[default]
    Kumo,
    Catppuccin,
    CatppuccinFrappe,
    CatppuccinMacchiato,
    Nord,
    NordDeep,
    NordFrost,
    NordAurora,
    NordHighContrast,
    TokyoNight,
    Gruvbox,
    RosePine,
    Solarized,
    Dracula,
}

const ALL_FAMILIES: &[ThemeFamily] = &[
    ThemeFamily::Kumo,
    ThemeFamily::Catppuccin,
    ThemeFamily::CatppuccinFrappe,
    ThemeFamily::CatppuccinMacchiato,
    ThemeFamily::Nord,
    ThemeFamily::NordDeep,
    ThemeFamily::NordFrost,
    ThemeFamily::NordAurora,
    ThemeFamily::NordHighContrast,
    ThemeFamily::TokyoNight,
    ThemeFamily::Gruvbox,
    ThemeFamily::RosePine,
    ThemeFamily::Solarized,
    ThemeFamily::Dracula,
];

impl ThemeFamily {
    /// Every built-in family in canonical order.
    pub const fn all() -> &'static [ThemeFamily] {
        ALL_FAMILIES
    }

    /// Human-readable display name.
    pub const fn name(self) -> &'static str {
        match self {
            ThemeFamily::Kumo => "Kumo",
            ThemeFamily::Catppuccin => "Catppuccin",
            ThemeFamily::CatppuccinFrappe => "Catppuccin Frappé",
            ThemeFamily::CatppuccinMacchiato => "Catppuccin Macchiato",
            ThemeFamily::Nord => "Nord",
            ThemeFamily::NordDeep => "Nord Deep",
            ThemeFamily::NordFrost => "Nord Frost",
            ThemeFamily::NordAurora => "Nord Aurora",
            ThemeFamily::NordHighContrast => "Nord High Contrast",
            ThemeFamily::TokyoNight => "Tokyo Night",
            ThemeFamily::Gruvbox => "Gruvbox",
            ThemeFamily::RosePine => "Rosé Pine",
            ThemeFamily::Solarized => "Solarized",
            ThemeFamily::Dracula => "Dracula",
        }
    }

    /// Kebab-case identifier slug.
    pub const fn slug(self) -> &'static str {
        match self {
            ThemeFamily::Kumo => "kumo",
            ThemeFamily::Catppuccin => "catppuccin",
            ThemeFamily::CatppuccinFrappe => "catppuccin-frappe",
            ThemeFamily::CatppuccinMacchiato => "catppuccin-macchiato",
            ThemeFamily::Nord => "nord",
            ThemeFamily::NordDeep => "nord-deep",
            ThemeFamily::NordFrost => "nord-frost",
            ThemeFamily::NordAurora => "nord-aurora",
            ThemeFamily::NordHighContrast => "nord-high-contrast",
            ThemeFamily::TokyoNight => "tokyo-night",
            ThemeFamily::Gruvbox => "gruvbox",
            ThemeFamily::RosePine => "rose-pine",
            ThemeFamily::Solarized => "solarized",
            ThemeFamily::Dracula => "dracula",
        }
    }

    /// Looks up a family by its kebab-case slug.
    pub fn from_slug(slug: &str) -> Option<ThemeFamily> {
        Self::all().iter().copied().find(|f| f.slug() == slug)
    }

    /// The light-mode preset for this family.
    pub const fn light_preset(self) -> ThemePreset {
        match self {
            ThemeFamily::Kumo => ThemePreset::KumoLight,
            ThemeFamily::Catppuccin | ThemeFamily::CatppuccinFrappe | ThemeFamily::CatppuccinMacchiato => {
                ThemePreset::CatppuccinLatte
            }
            ThemeFamily::Nord | ThemeFamily::NordDeep => ThemePreset::NordLight,
            ThemeFamily::NordFrost => ThemePreset::NordFrostLight,
            ThemeFamily::NordAurora => ThemePreset::NordAuroraLight,
            ThemeFamily::NordHighContrast => ThemePreset::NordHighContrastLight,
            ThemeFamily::TokyoNight => ThemePreset::TokyoNightDay,
            ThemeFamily::Gruvbox => ThemePreset::GruvboxLight,
            ThemeFamily::RosePine => ThemePreset::RosePineDawn,
            ThemeFamily::Solarized => ThemePreset::SolarizedLight,
            ThemeFamily::Dracula => ThemePreset::KumoLight,
        }
    }

    /// The dark-mode preset for this family.
    pub const fn dark_preset(self) -> ThemePreset {
        match self {
            ThemeFamily::Kumo => ThemePreset::KumoDark,
            ThemeFamily::Catppuccin => ThemePreset::CatppuccinMocha,
            ThemeFamily::CatppuccinFrappe => ThemePreset::CatppuccinFrappe,
            ThemeFamily::CatppuccinMacchiato => ThemePreset::CatppuccinMacchiato,
            ThemeFamily::Nord => ThemePreset::Nord,
            ThemeFamily::NordDeep => ThemePreset::NordDeep,
            ThemeFamily::NordFrost => ThemePreset::NordFrost,
            ThemeFamily::NordAurora => ThemePreset::NordAurora,
            ThemeFamily::NordHighContrast => ThemePreset::NordHighContrast,
            ThemeFamily::TokyoNight => ThemePreset::TokyoNight,
            ThemeFamily::Gruvbox => ThemePreset::GruvboxDark,
            ThemeFamily::RosePine => ThemePreset::RosePine,
            ThemeFamily::Solarized => ThemePreset::SolarizedDark,
            ThemeFamily::Dracula => ThemePreset::Dracula,
        }
    }

    /// The cached light or dark [`Theme`] for this family.
    pub fn theme(self, dark: bool) -> &'static Theme {
        if dark { self.dark_preset() } else { self.light_preset() }.theme()
    }
}

#[cfg(test)]
mod tests {
    use super::super::color_math::{composite_over, contrast_ratio};
    use super::*;

    fn assert_preset_contrast(preset: ThemePreset, text_min: f32, ui_min: f32) {
        let t = preset.theme();
        let level = if text_min >= 7.0 { "AAA" } else { "AA" };
        let neutrals = [
            ("canvas", t.canvas),
            ("base", t.base),
            ("elevated", t.elevated),
            ("recessed", t.recessed),
            ("control", t.control),
            ("overlay", t.overlay),
            ("tint", t.tint),
        ];
        for (bg_name, bg) in neutrals {
            for (fg_name, fg) in
                [("text_default", t.text_default), ("text_strong", t.text_strong), ("text_subtle", t.text_subtle)]
            {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= text_min,
                    "{} failed {level} contrast for {fg_name} on {bg_name}: {ratio:.2} < {text_min}",
                    preset.name()
                );
            }
        }
        for (bg_name, bg) in [("canvas", t.canvas), ("base", t.base)] {
            for (fg_name, fg) in [("brand", t.brand), ("focus_outline", t.focus_outline)] {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= ui_min,
                    "{} failed {level} UI contrast for {fg_name} on {bg_name}: {ratio:.2} < {ui_min}",
                    preset.name()
                );
            }
            for (fg_name, fg) in [("text_link", t.text_link), ("badge_teal_subtle", t.badge_teal_subtle)] {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= text_min,
                    "{} failed {level} contrast for {fg_name} on {bg_name}: {ratio:.2} < {text_min}",
                    preset.name()
                );
            }
        }
        for (name, fg, tint) in [
            ("info", t.text_info, t.info_tint),
            ("success", t.text_success, t.success_tint),
            ("warning", t.text_warning, t.warning_tint),
            ("danger", t.text_danger, t.danger_tint),
        ] {
            for (bg_name, bg) in [
                ("canvas", t.canvas),
                ("base", t.base),
                ("tint on canvas", composite_over(tint, t.canvas)),
                ("tint on base", composite_over(tint, t.base)),
            ] {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= text_min,
                    "{} failed {level} contrast for text_{name} on {bg_name}: {ratio:.2} < {text_min}",
                    preset.name()
                );
            }
        }
        let syn = t.syntax.expect("non-Kumo preset should derive syntax theme");
        for (bg_name, bg) in [("canvas", t.canvas), ("base", t.base)] {
            for (tok, fg) in [
                ("keyword", syn.keyword),
                ("operator", syn.operator),
                ("function", syn.function),
                ("type_name", syn.type_name),
                ("string", syn.string),
                ("number", syn.number),
                ("constant", syn.constant),
                ("parameter", syn.parameter),
                ("property", syn.property),
                ("tag", syn.tag),
                ("attribute", syn.attribute),
                ("diff_plus", syn.diff_plus),
                ("diff_minus", syn.diff_minus),
            ] {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= text_min,
                    "{} failed {level} syntax contrast for {tok} on {bg_name}: {ratio:.2} < {text_min}",
                    preset.name()
                );
            }
            for (tok, fg) in [("comment", syn.comment), ("punctuation", syn.punctuation)] {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= ui_min,
                    "{} failed {level} syntax UI contrast for {tok} on {bg_name}: {ratio:.2} < {ui_min}",
                    preset.name()
                );
            }
        }
    }

    #[test]
    fn kumo_presets_match_exact_defaults() {
        assert_eq!(ThemePreset::KumoLight.theme(), Theme::light());
        assert_eq!(ThemePreset::KumoDark.theme(), Theme::dark());
        assert!(std::ptr::eq(ThemePreset::KumoLight.theme(), Theme::light()));
        assert!(std::ptr::eq(ThemePreset::KumoDark.theme(), Theme::dark()));
        assert!(ThemePreset::KumoLight.scheme().is_none());
        assert!(ThemePreset::KumoDark.scheme().is_none());
        assert!(ThemePreset::KumoLight.theme().syntax.is_none());
        assert!(ThemePreset::KumoDark.theme().syntax.is_none());
    }

    #[test]
    fn slug_round_trips() {
        assert_eq!(ThemePreset::all().len(), 24);
        for &preset in ThemePreset::all() {
            assert_eq!(ThemePreset::from_slug(preset.slug()), Some(preset));
        }
        assert_eq!(ThemePreset::from_slug("does-not-exist"), None);

        assert_eq!(ThemeFamily::all().len(), 14);
        for &family in ThemeFamily::all() {
            assert_eq!(ThemeFamily::from_slug(family.slug()), Some(family));
        }
        assert_eq!(ThemeFamily::from_slug("does-not-exist"), None);
    }

    #[test]
    fn nord_high_contrast_meets_wcag_aaa_on_neutral_surfaces() {
        for preset in [ThemePreset::NordHighContrastLight, ThemePreset::NordHighContrast] {
            assert_preset_contrast(preset, 7.0, 4.5);
        }
    }

    #[test]
    fn family_polarities_and_presets() {
        assert_eq!(ThemeFamily::Dracula.light_preset(), ThemePreset::KumoLight);
        assert_eq!(ThemeFamily::Dracula.dark_preset(), ThemePreset::Dracula);

        for &family in ThemeFamily::all() {
            assert_eq!(family.light_preset().polarity(), Polarity::Light);
            assert_eq!(family.dark_preset().polarity(), Polarity::Dark);
            assert!(std::ptr::eq(family.theme(false), family.light_preset().theme()));
            assert!(std::ptr::eq(family.theme(true), family.dark_preset().theme()));
        }

        for &preset in ThemePreset::all() {
            let fam = preset.family();
            let resolved = if preset.polarity().is_dark() { fam.dark_preset() } else { fam.light_preset() };
            assert_eq!(resolved, preset, "family round-trip failed for {}", preset.name());
        }
    }

    #[test]
    fn solarized_dark_uses_base01_for_muted_hierarchy() {
        let scheme = ThemePreset::SolarizedDark.scheme().unwrap();
        assert_eq!(scheme.muted_foreground, Some(Color::srgb(0x586e75)));
        let t = ThemePreset::SolarizedDark.theme();
        let default_cr = contrast_ratio(t.text_default, t.base);
        let subtle_cr = contrast_ratio(t.text_subtle, t.base);
        assert!(
            default_cr + 0.05 >= subtle_cr,
            "Solarized Dark text_default ({default_cr:.2}) should not be dimmer than text_subtle ({subtle_cr:.2})"
        );
    }

    #[test]
    fn non_kumo_presets_pass_wcag_aa_contrast_audit() {
        for &preset in ThemePreset::all() {
            if matches!(preset, ThemePreset::KumoLight | ThemePreset::KumoDark) {
                continue;
            }
            let scheme = preset.scheme().expect("non-Kumo preset must provide a ColorScheme");
            assert_eq!(scheme.polarity, preset.polarity(), "{}", preset.name());
            assert_eq!(scheme.name, preset.name(), "{}", preset.name());

            let t = preset.theme();
            assert_eq!(t.dark, preset.polarity().is_dark(), "{}", preset.name());
            assert_preset_contrast(preset, 4.5, 3.0);

            let pairs = [
                ("text_on_brand on brand", t.text_on_brand, t.brand),
                ("text_on_danger on danger", t.text_on_danger, t.danger),
                ("badge_neutral_text on badge_neutral", t.badge_neutral_text, t.badge_neutral),
                ("badge_red_text on badge_red", t.badge_red_text, t.badge_red),
                ("badge_orange_text on badge_orange", t.badge_orange_text, t.badge_orange),
                ("badge_green_text on badge_green", t.badge_green_text, t.badge_green),
                ("badge_teal_text on badge_teal", t.badge_teal_text, t.badge_teal),
                ("badge_blue_text on badge_blue", t.badge_blue_text, t.badge_blue),
                ("badge_purple_text on badge_purple", t.badge_purple_text, t.badge_purple),
            ];

            for (label, fg, bg) in pairs {
                let ratio = contrast_ratio(fg, bg);
                assert!(ratio >= 4.5, "{} failed AA contrast for {label}: {ratio:.2} < 4.5", preset.name());
            }
        }
    }
}
