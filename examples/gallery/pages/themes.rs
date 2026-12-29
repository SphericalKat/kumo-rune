use kumo_rune::{
    Badge, BadgeVariant, Banner, BannerVariant, Button, Code, CodeLang, ColorScheme, ContrastLevel, Switch, Text,
    Theme, ThemeEngine, ThemeFamily, icons, say, type_,
};
use rune::{Color, Cursor, Curve, Easing, El, GridTrack, Icon, TextStyle, col, el, row};

use super::Demos;

pub struct State {
    pub preview_switch: bool,
    pub seed: usize,
    pub high_contrast: bool,
}

impl Default for State {
    fn default() -> Self {
        Self { preview_switch: true, seed: 0, high_contrast: false }
    }
}

// code: Custom Seed & Contrast
struct SeedPreset {
    name: &'static str,
    bg: u32,
    fg: u32,
    accent: u32,
}

const SEEDS: &[SeedPreset] = &[
    SeedPreset { name: "Sunset", bg: 0x1c1412, fg: 0xf5e9e2, accent: 0xf97316 },
    SeedPreset { name: "Forest", bg: 0x0f1a14, fg: 0xe2f0e8, accent: 0x22c55e },
    SeedPreset { name: "Paper", bg: 0xfaf8f5, fg: 0x1f2328, accent: 0x0969da },
    SeedPreset { name: "Lavender", bg: 0xf6f4fb, fg: 0x241f31, accent: 0x7c3aed },
];
// end

// code: Built-in Themes
fn theme_card(fam: ThemeFamily, active: bool, dark: bool, k: &Theme) -> El {
    let preview = fam.theme(dark);
    let hover = Curve::tween_proportional(0.1, Easing::cubic(0.4, 0.0, 0.2, 1.0));
    let dots = [preview.canvas, preview.base, preview.brand, preview.success, preview.danger].into_iter().map(|c| {
        el().w(16.0).h(16.0).radius(8.0).fill(c).border(1.0, preview.hairline).border_layout()
    });
    let mut header = row().w_full().min_h(22.0).items_center().justify_between().gap(8.0).child(
        say(fam.name(), TextStyle { weight: 600.0, ..type_::SM }, preview.text_default).truncate().shrink(),
    );
    if active {
        header = header.child(Badge::new("Active", BadgeVariant::Primary).build(preview));
    }
    col()
        .key(format!("theme-card-{}", fam.slug()))
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .radius(8.0)
        .fill(preview.canvas)
        .hover_fill(preview.base)
        .hover_motion(hover, hover)
        .press_fill(preview.interact)
        .press_scale(0.98)
        .press_motion(
            Curve::tween_proportional(0.06, Easing::cubic(0.0, 0.0, 0.2, 1.0)),
            Curve::tween_proportional(0.14, Easing::cubic(0.0, 0.0, 0.2, 1.0)),
        )
        .border(if active { 2.0 } else { 1.0 }, if active { k.brand } else { preview.hairline })
        .border_layout()
        .cursor(Cursor::Pointer)
        .role("button")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, 2.0, k.brand)
        .unselectable()
        .on_press(move |s: &mut crate::State| s.family = fam)
        .child(header)
        .child(row().items_center().gap(6.0).children(dots))
}
// end

// code: Semantic Tokens
fn token_swatch(name: &str, color: Color, k: &Theme) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(el().w_full().h(36.0).radius(6.0).fill(color).border(1.0, k.hairline).border_layout())
        .child(say(name, TextStyle { size: 12.0, ..type_::MONO }.lh(16.0), k.text_subtle).truncate())
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Built-in Themes | Semantic Tokens
    let w = s.window.get().0;
    // end

    // code: Built-in Themes
    let modes: [(&str, Option<bool>, &'static Icon); 3] = [
        ("Light", Some(false), &icons::SUN),
        ("Dark", Some(true), &icons::MOON),
        ("System", None, &icons::DESKTOP),
    ];
    let mode_bar = row().flex_wrap().items_center().gap(8.0).children(modes.into_iter().map(|(label, value, glyph)| {
        let btn = Button::new(label).icon(glyph).on_press(move |s: &mut crate::State| s.dark = value);
        if s.dark == value { btn.primary().build(k) } else { btn.build(k) }
    }));
    let cols = if w >= 1024.0 {
        3
    } else if w >= 640.0 {
        2
    } else {
        1
    };
    let cards = ThemeFamily::all().iter().copied().map(|fam| theme_card(fam, s.family == fam, k.dark, k));
    let presets = col().w_full().gap(16.0).child(mode_bar).child(
        el().w_full()
            .grid_columns(&vec![GridTrack::minmax(GridTrack::fixed(0.0), GridTrack::fr(1.0)); cols])
            .gap(12.0)
            .children(cards),
    );
    // end

    // code: Active Theme Preview
    let preview = col()
        .w_full()
        .gap(16.0)
        .child(row().flex_wrap().items_center().gap(8.0).children([
            Button::new("Primary").primary().build(k),
            Button::new("Secondary").build(k),
            Button::new("Destructive").destructive().build(k),
            Button::new("Ghost").ghost().build(k),
        ]))
        .child(row().flex_wrap().items_center().gap(8.0).children([
            Badge::new("Primary", BadgeVariant::Primary).build(k),
            Badge::new("Secondary", BadgeVariant::Secondary).build(k),
            Badge::new("Info", BadgeVariant::Info).build(k),
            Badge::new("Success", BadgeVariant::Success).build(k),
            Badge::new("Warning", BadgeVariant::Warning).build(k),
            Badge::new("Error", BadgeVariant::Error).build(k),
            Badge::new("Outline", BadgeVariant::Outline).build(k),
        ]))
        .child(
            Switch::new("Enable live theme tokens", s.pages.themes.preview_switch)
                .text()
                .on_change(|s: &mut crate::State, on| s.pages.themes.preview_switch = on)
                .build(k),
        )
        .child(
            Banner::new("Active color scheme")
                .variant(BannerVariant::Default)
                .description(format!(
                    "{} ({}) is applied across buttons, badges, banners, syntax highlighting, and charts.",
                    s.family.name(),
                    if k.dark { "dark" } else { "light" },
                ))
                .build(k),
        )
        .child(
            Code::new("let theme = ThemePreset::CatppuccinMocha.theme();\nroot_themed(app, layer, theme)")
                .lang(CodeLang::Rust)
                .build(k),
        );
    // end

    // code: Custom Seed & Contrast
    let selected = &SEEDS[s.pages.themes.seed.min(SEEDS.len() - 1)];
    let contrast = if s.pages.themes.high_contrast { ContrastLevel::High } else { ContrastLevel::Standard };
    let scheme = ColorScheme::from_seed(
        Color::srgb(selected.bg),
        Color::srgb(selected.fg),
        Color::srgb(selected.accent),
    );
    let custom = ThemeEngine::new(scheme).contrast(contrast).build();
    let seed_buttons = SEEDS.iter().enumerate().map(|(i, preset)| {
        let btn = Button::new(preset.name).on_press(move |s: &mut crate::State| s.pages.themes.seed = i);
        if s.pages.themes.seed == i { btn.primary().build(k) } else { btn.build(k) }
    });
    let controls = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(12.0)
        .child(row().flex_wrap().items_center().gap(8.0).children(seed_buttons))
        .child(
            Switch::new("High contrast (AAA)", s.pages.themes.high_contrast)
                .text()
                .on_change(|s: &mut crate::State, on| s.pages.themes.high_contrast = on)
                .build(k),
        );
    let card = col()
        .w_full()
        .padding(20.0)
        .gap(14.0)
        .radius(8.0)
        .fill(custom.canvas)
        .border(1.0, custom.hairline)
        .border_layout()
        .child(Text::new(selected.name).bold().build(&custom))
        .child(
            Text::new("Derived from 3 seed colours in OKLab with automatic WCAG contrast enforcement.")
                .secondary()
                .build(&custom),
        )
        .child(row().flex_wrap().items_center().gap(8.0).children([
            Button::new("Deploy").primary().build(&custom),
            Button::new("Cancel").build(&custom),
            Badge::new("Success", BadgeVariant::Success).build(&custom),
            Badge::new("Warning", BadgeVariant::Warning).build(&custom),
            Badge::new("Error", BadgeVariant::Error).build(&custom),
        ]))
        .child(
            Banner::new(if s.pages.themes.high_contrast {
                "ContrastLevel::High (7.0:1 text, 4.5:1 UI)"
            } else {
                "ContrastLevel::Standard (4.5:1 text, 3.0:1 UI)"
            })
            .variant(BannerVariant::Alert)
            .build(&custom),
        );
    let custom_seed = col().w_full().gap(16.0).child(controls).child(card);
    // end

    // code: Semantic Tokens
    let swatch_cols = if w >= 1024.0 {
        6
    } else if w >= 640.0 {
        3
    } else {
        2
    };
    let tracks = vec![GridTrack::minmax(GridTrack::fixed(0.0), GridTrack::fr(1.0)); swatch_cols];
    let surfaces = [
        ("canvas", k.canvas),
        ("base", k.base),
        ("elevated", k.elevated),
        ("recessed", k.recessed),
        ("control", k.control),
        ("tint", k.tint),
    ];
    let accents = [
        ("brand", k.brand),
        ("info", k.info),
        ("success", k.success),
        ("warning", k.warning),
        ("danger", k.danger),
        ("focus_outline", k.focus_outline),
    ];
    let tokens = col()
        .w_full()
        .gap(16.0)
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(say("Surfaces", TextStyle { weight: 500.0, ..type_::SM }, k.text_default))
                .child(
                    el().w_full()
                        .grid_columns(&tracks)
                        .gap(10.0)
                        .children(surfaces.into_iter().map(|(n, c)| token_swatch(n, c, k))),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(say("Semantic accents", TextStyle { weight: 500.0, ..type_::SM }, k.text_default))
                .child(
                    el().w_full()
                        .grid_columns(&tracks)
                        .gap(10.0)
                        .children(accents.into_iter().map(|(n, c)| token_swatch(n, c, k))),
                ),
        );
    // end

    vec![
        ("Built-in Themes", presets),
        ("Active Theme Preview", preview),
        ("Custom Seed & Contrast", custom_seed),
        ("Semantic Tokens", tokens),
    ]
}
