use std::rc::Rc;

use rune::{
    AnimExt, BoolHandler, Color, Cursor, Curve, El, GridTrack, IconSource, IntoPressHandler, Link as TextLink,
    LinkPaint, Shadow, Shape, Side, Span, TextDecoration, TextStyle, Transition, TxHandler, col, el, oklch, row,
};
use rune_headless::{self as headless, FloatingPlacement, Placement};

use crate::base::{
    EASE, EASE_OUT, FAST, POPUP, SHADOW_MD, SHADOW_XS, Size, Wire, fade, focus_ring, glyph, oklab_gradient, ringed,
    say, still, wired,
};
use crate::type_::{BASE, LG, MD, MONO, MONO_LG, SM, XL, XS, XXL, tabular, weight};
use crate::{Theme, Ui, icons};

/// Text in Kumo's sizes and colours. Wraps by default; one line with [`Text::truncate`] or [`Text::nowrap`].
pub struct Text {
    words: String,
    ink: Ink,
    size: Size,
    mono: bool,
    heading: Option<Heading>,
    weight: f32,
    tabular: bool,
    wrap: bool,
    truncate: bool,
    level: Option<u8>,
    line: Option<f32>,
}

enum Ink {
    Default,
    Subtle,
    Success,
    Error,
}

#[derive(Clone, Copy)]
enum Heading {
    Default,
    H1,
    H2,
    H3,
}

impl Text {
    pub fn new(words: impl Into<String>) -> Text {
        Text {
            words: words.into(),
            ink: Ink::Default,
            size: Size::Base,
            mono: false,
            heading: None,
            weight: 400.0,
            tabular: false,
            wrap: true,
            truncate: false,
            level: None,
            line: None,
        }
    }

    /// A heading at 16 on 24, weight 600. Pass [`Text::level`] for a semantic heading.
    pub fn heading(mut self) -> Self {
        self.heading = Some(Heading::Default);
        self
    }

    /// 30 points. Kept for older callers; prefer [`Text::heading`] with a level.
    pub fn heading1(self) -> Self {
        self.heading_level(Heading::H1, 1)
    }

    /// 24 points. Kept for older callers; prefer [`Text::heading`] with a level.
    pub fn heading2(self) -> Self {
        self.heading_level(Heading::H2, 2)
    }

    /// 16 points. Kept for older callers; prefer [`Text::heading`] with a level.
    pub fn heading3(self) -> Self {
        self.heading_level(Heading::H3, 3)
    }

    fn heading_level(mut self, kind: Heading, level: u8) -> Self {
        self.heading = Some(kind);
        self.level = Some(level);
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

    /// Weight 500.
    pub fn medium(mut self) -> Self {
        self.weight = 500.0;
        self
    }

    /// Kumo's `bold` prop: weight 500 on body variants.
    pub fn bold(self) -> Self {
        self.medium()
    }

    /// Weight 600.
    pub fn semibold(mut self) -> Self {
        self.weight = 600.0;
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

    pub fn success(mut self) -> Self {
        self.ink = Ink::Success;
        self
    }

    pub fn error(mut self) -> Self {
        self.ink = Ink::Error;
        self
    }

    /// Monospaced text. At `Lg` it is 14 on 21; otherwise 13 on 18.57.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Lets the text wrap at its width. Text wraps by default.
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self.truncate = false;
        self
    }

    /// Keeps the text on one line.
    pub fn nowrap(mut self) -> Self {
        self.wrap = false;
        self.truncate = false;
        self
    }

    /// Cuts the text with an ellipsis when it overflows its container.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self.wrap = false;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let ink = match self.ink {
            Ink::Default => k.text_default,
            Ink::Subtle => k.text_subtle,
            Ink::Success => k.text_link,
            Ink::Error => k.text_danger,
        };
        let style = match self.heading {
            Some(Heading::Default) => weight(if self.size == Size::Lg { LG } else { MD }, 600.0),
            Some(Heading::H1) => weight(XXL, 600.0),
            Some(Heading::H2) => weight(XL, 600.0),
            Some(Heading::H3) => weight(MD, 600.0),
            None if self.mono => {
                if self.size == Size::Lg {
                    MONO_LG
                } else {
                    MONO
                }
            }
            None => {
                let style = match self.size {
                    Size::Xs => XS,
                    Size::Sm => SM,
                    Size::Base => BASE,
                    Size::Lg => MD,
                };
                weight(style, self.weight)
            }
        };
        let style = if self.tabular { crate::type_::tabular(style) } else { style };
        let style = if let Some(px) = self.line { style.lh(px) } else { style };
        let e = say(self.words, style, ink);
        let e = if self.truncate {
            e.truncate().min_w(0.0)
        } else if self.wrap {
            e.wrap()
        } else {
            e.nowrap()
        };
        match self.level {
            Some(level) => e.role("heading").level(level.into()),
            None => e,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkVariant {
    #[default]
    Default,
    /// The colour of the text around it: pass it to [`Link::color`].
    Current,
    /// No underline.
    Plain,
}

/// A text link.
pub struct Link {
    label: String,
    variant: LinkVariant,
    style: TextStyle,
    color: Option<Color>,
    icon: Option<IconSource>,
    external: bool,
    content: Option<El>,
    pill: bool,
    url: Option<String>,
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
            icon: None,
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
            icon: None,
            external: false,
            content: None,
            pill: false,
            url: None,
            wire,
        }
    }

    pub fn variant(mut self, variant: LinkVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn font(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    /// An icon after the words, such as `icons::ARROW_SQUARE_OUT`.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The external-link arrow after the words. Its stroke is thicker in dark mode.
    pub fn external(mut self) -> Self {
        self.external = true;
        self
    }

    /// Shows `content` instead of the words, such as a [`Badge`].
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

    pub fn build(self, k: &Theme) -> El {
        let ink = match (self.color, self.variant) {
            (Some(color), _) => color,
            (None, LinkVariant::Current) => k.text_default,
            _ => k.text_link,
        };
        let motion = Curve::tween(FAST, EASE);
        let em = self.style.size;
        let len = self.label.len();
        let line =
            |color: Color| TextDecoration::underline(0..len).color(color).thickness(em * 0.0625).offset(em * 0.15);
        let plain = self.variant == LinkVariant::Plain;
        let hover_ink = fade(ink, 0.7);
        let body = self.content.or_else(|| {
            let words = say(self.label.clone(), self.style, ink).a11y_hidden();
            Some(if plain {
                words.group_color(hover_ink).group_motion(motion, motion)
            } else {
                let solid =
                    say(self.label.clone(), self.style, Color::TRANSPARENT).text_decoration(line(ink)).a11y_hidden();
                el().child(words.text_decoration(line(fade(ink, k.link_line))))
                    .child(solid.absolute(0.0, 0.0).group_opacity(0.0, 1.0).group_motion(motion, motion).inert())
            })
        });
        let mut e = row()
            .w_fit()
            .items_center()
            .gap(em * 0.1875)
            .radius(if self.pill { 999.0 } else { 3.0 })
            .focus_ring(2.0, 0.0, browser_focus(k))
            .role("link")
            .label(self.label)
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .hover_group_pointer();
        if let Some(body) = body {
            e = e.child(body);
        }
        if let Some(i) = self.icon {
            let g = glyph(i, em, ink);
            e = e.child(if plain { g.group_color(hover_ink).group_motion(motion, motion) } else { g });
        }
        if self.external {
            let i = if k.dark { &icons::EXTERNAL_DARK } else { &icons::EXTERNAL };
            let g = glyph(i, em, ink);
            e = e.child(if plain { g.group_color(hover_ink).group_motion(motion, motion) } else { g });
        }
        wired(e, self.wire)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Secondary,
    Primary,
    Inverted,
    Outline,
    Beta,
    Info,
    Success,
    Warning,
    Error,
    Neutral,
    Red,
    Orange,
    Green,
    Teal,
    TealSubtle,
    Blue,
    Purple,
}

/// A small label for a state or a count.
pub struct Badge {
    label: String,
    variant: BadgeVariant,
    icon: Option<IconSource>,
    dot: Option<StatusDot>,
}

impl Badge {
    pub fn new(label: impl Into<String>, variant: BadgeVariant) -> Badge {
        Badge { label: label.into(), variant, icon: None, dot: None }
    }

    /// A bordered badge with a coloured dot.
    pub fn dot(label: impl Into<String>, dot: StatusDot) -> Badge {
        Badge { dot: Some(dot), ..Badge::new(label, BadgeVariant::Secondary) }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let is_dot = self.dot.is_some();
        let has_dot = matches!(self.dot, Some(d) if d != StatusDot::Info);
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
        let radius = match self.variant {
            BadgeVariant::Outline | BadgeVariant::Beta if !is_dot => 11.0,
            _ => 10.0,
        };
        let mut e = row()
            .w_fit()
            .items_center()
            .gap(if is_dot { 6.0 } else { 4.0 })
            .pl(if has_icon { 6.0 } else { 8.0 })
            .pr(8.0)
            .py(2.0)
            .fill(fill)
            .radius(radius);
        e = match self.variant {
            BadgeVariant::Outline if !is_dot => e.border(1.0, k.fill).border_layout(),
            BadgeVariant::Beta if !is_dot => e.border(1.0, k.brand).border_dash(3.0, 2.0).border_layout(),
            _ => e,
        };
        if is_dot {
            e = ringed(e, 1.0, k.hairline, &[]);
        }
        if has_dot && let Some(d) = self.dot {
            e = e.child(d.build(k));
        }
        if has_icon && let Some(i) = self.icon {
            e = e.child(glyph(i, 12.0, ink));
        }
        e = e.child(say(self.label, weight(XS, 500.0), ink));
        let outer = radius + 1.0;
        let border = match self.variant {
            BadgeVariant::Outline | BadgeVariant::Beta if !is_dot => 1.0,
            _ => 0.0,
        };
        let out = border + 1.0;
        e.child(
            el().pin(Some(-out), Some(-out), Some(-out), Some(-out))
                .corners([outer; 4])
                .border(1.0, ink)
                .group_opacity(0.0, 1.0)
                .inert(),
        )
    }
}

/// A 7-point dot that shows a state. Kumo's `info` dot is empty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusDot {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Error,
}

impl StatusDot {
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerVariant {
    #[default]
    Default,
    Secondary,
    Alert,
    Error,
}

/// The visual style of a [`BannerAction`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerActionVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
}

/// A banner call to action in the banner's accent colour. With [`BannerAction::href`] it is a link.
pub struct BannerAction {
    label: String,
    icon: Option<IconSource>,
    variant: BannerActionVariant,
    icon_only: bool,
    url: Option<String>,
    press: Option<TxHandler>,
    disabled: bool,
    key: Option<String>,
}

impl BannerAction {
    pub fn new(label: impl Into<String>) -> BannerAction {
        BannerAction {
            label: label.into(),
            icon: None,
            variant: BannerActionVariant::Primary,
            icon_only: false,
            url: None,
            press: None,
            disabled: false,
            key: None,
        }
    }

    /// An action that shows only `icon`. Screen readers read `label`.
    pub fn icon_only(icon: impl Into<IconSource>, label: impl Into<String>) -> BannerAction {
        BannerAction { icon: Some(icon.into()), icon_only: true, ..BannerAction::new(label) }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn variant(mut self, variant: BannerActionVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(BannerActionVariant::Primary)
    }

    pub fn secondary(self) -> Self {
        self.variant(BannerActionVariant::Secondary)
    }

    pub fn ghost(self) -> Self {
        self.variant(BannerActionVariant::Ghost)
    }

    /// Renders the action as a link to `url`.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A stable name for this action, for tracing and tests.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    fn build(self, banner: BannerVariant, size: Size, ink: Color, k: &Theme) -> El {
        let accent = match banner {
            BannerVariant::Secondary => oklch(0.371, 0.0, 0.0),
            _ => accent(banner, k),
        };
        let (ring, hover_bg) = match banner {
            BannerVariant::Secondary => (fade(k.focus, 0.2), fade(k.contrast, 0.1)),
            _ => (fade(accent, 0.5), fade(accent, 0.1)),
        };
        let (h, pad, lead, radius) = match size {
            Size::Xs => (20.0, 6.0, 4.0, 4.0),
            _ => (26.0, 8.0, 6.0, 6.0),
        };
        let font = weight(XS, 500.0);
        let emphasis = self.variant == BannerActionVariant::Primary;
        let action_ink = if emphasis { Color::WHITE } else { ink };
        let has_label = !self.label.is_empty() && !self.icon_only;
        let has_icon = self.icon.is_some();
        let (pl, pr) = if has_label && has_icon { (lead, pad) } else { (pad, pad) };
        let mut e = row()
            .items_center()
            .justify_center()
            .gap(4.0)
            .h(h)
            .pl(pl)
            .pr(pr)
            .corners([radius; 4])
            .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Pointer });
        let motion = Curve::tween(FAST, EASE);
        let focus_ink = match self.variant {
            BannerActionVariant::Primary => mix_black(accent, 0.1),
            _ => k.brand,
        };
        e = match self.variant {
            BannerActionVariant::Primary => {
                let bg = mix_white(accent, 0.3);
                let start = mix_white(accent, 0.15);
                let lit = Shadow { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: bg, inset: true };
                let e = ringed(oklab_gradient(e.fill(bg), start, accent), 1.0, focus_ink, SHADOW_XS).box_shadow(lit);
                let hovered = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners([radius; 4]);
                let hovered = oklab_gradient(hovered.fill(accent), bg, accent);
                e.hover_group_pointer().child(hovered.group_opacity(0.0, 1.0).inert())
            }
            BannerActionVariant::Secondary => ringed(e.fill(Color::TRANSPARENT), 1.0, ring, SHADOW_XS)
                .hover_fill(hover_bg)
                .hover_motion(motion, motion),
            BannerActionVariant::Ghost => e.fill(Color::TRANSPARENT).hover_fill(hover_bg),
        };
        if has_icon && let Some(icon) = self.icon {
            e = e.child(glyph(icon, font.size, action_ink));
        }
        if has_label {
            e = e.child(say(self.label.clone(), font, action_ink).a11y_hidden());
        }
        let e = still(e).focus_ring(2.0, 0.0, focus_ink);
        let mut e = e.label(self.label);
        if self.disabled {
            e = e.layer_opacity(0.5).cursor(Cursor::NotAllowed);
        } else if let Some(url) = self.url {
            e = e.role("link").focusable(true).press_on_return().href(url);
        } else {
            e = e.role("button").focusable(true).press_on_return();
            if let Some(press) = self.press {
                e = e.on_press(press);
            }
        }
        if let Some(key) = &self.key {
            e = e.key(key.clone());
        }
        e
    }
}

enum BannerItem {
    Raw(El),
    Cta(BannerAction),
}

/// A message across the width of its parent.
pub struct Banner {
    title: Option<String>,
    description: Option<String>,
    description_el: Option<El>,
    variant: BannerVariant,
    size: Size,
    icon: Option<IconSource>,
    actions: Vec<BannerItem>,
    link_action: Option<Link>,
}

impl Banner {
    pub fn new(title: impl Into<String>) -> Banner {
        Banner {
            title: Some(title.into()),
            description: None,
            description_el: None,
            variant: BannerVariant::Default,
            size: Size::Base,
            icon: None,
            actions: Vec::new(),
            link_action: None,
        }
    }

    /// A banner with only the smaller text.
    pub fn text(text: impl Into<String>) -> Banner {
        Banner { title: None, ..Banner::new("") }.description(text)
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Custom content under the title.
    pub fn description_el(mut self, e: El) -> Self {
        self.description_el = Some(e);
        self
    }

    pub fn variant(mut self, variant: BannerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// `Sm` is the compact banner for dialogs. The default is `Base`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// An element at the end of the banner.
    pub fn action(mut self, e: El) -> Self {
        self.actions.push(BannerItem::Raw(e));
        self
    }

    /// An accent-aware button or link action at the end of the banner.
    pub fn cta(mut self, action: BannerAction) -> Self {
        self.actions.push(BannerItem::Cta(action));
        self
    }

    /// A link action. In a compact banner it flows inline with the description.
    pub fn link_action(mut self, link: Link) -> Self {
        self.link_action = Some(link);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let compact = self.size == Size::Sm;
        let fill = match self.variant {
            BannerVariant::Default => k.info_tint,
            BannerVariant::Secondary => fade(k.contrast, 0.05),
            BannerVariant::Alert => k.warning_tint,
            BannerVariant::Error => k.danger_tint,
        };
        let ink = match self.variant {
            BannerVariant::Default => k.text_info,
            BannerVariant::Secondary => fade(k.text_default, 0.7),
            BannerVariant::Alert => k.text_warning,
            BannerVariant::Error => k.text_danger,
        };
        let (px, py, radius, gap) = if compact { (12.0, 8.0, 6.0, 8.0) } else { (16.0, 12.0, 8.0, 12.0) };
        let mut root = row().w_full().gap(gap).px(px).py(py).radius(radius).fill(fill);
        root = if compact { root.items_center() } else { root.items_start() };
        if let Some(icon) = self.icon {
            let (size, h) = if compact { (13.0, 16.25) } else { (14.0, 19.25) };
            root = root.child(row().h(h).items_center().child(glyph(icon, size, ink)));
        }
        let variant = self.variant;
        let no_title = self.title.is_none();
        let title = self.title;
        let description = self.description;
        let description_el = self.description_el;
        let link = self.link_action;
        let inline_link = compact && link.as_ref().is_some_and(|l| l.url.is_some());
        let mut actions: Vec<El> = self
            .actions
            .into_iter()
            .map(|item| match item {
                BannerItem::Raw(e) => e,
                BannerItem::Cta(a) => a.build(variant, if compact { Size::Xs } else { Size::Sm }, ink, k),
            })
            .collect();
        let link = if inline_link {
            link
        } else {
            if let Some(link) = link {
                actions.push(link.build(k));
            }
            None
        };
        let action_group = (!actions.is_empty()).then(|| row().items_center().gap(8.0).children(actions));
        let mut content = row().min_w(0.0).grow(1.0).shrink().items_center().justify_between().gap(gap);
        if no_title {
            content = content.pt(1.0);
        }
        let body = if compact {
            if let Some(link) = link {
                let desc = description.unwrap_or_default();
                let sep = " \u{2009}";
                let label = link.label.clone();
                let start = desc.len() + sep.len();
                let end = start + label.len();
                let text = format!("{desc}{sep}{label}");
                let style = SM.lh(17.875);
                let mut el_text = say(text, style, ink).wrap();
                if start < end {
                    el_text = el_text.spans(vec![Span::new(start, end).color(k.text_link)]).text_decoration(
                        TextDecoration::underline(start..end)
                            .color(fade(k.text_link, k.link_line))
                            .thickness(style.size * 0.0625)
                            .offset(style.size * 0.15),
                    );
                    if let Some(url) = link.url {
                        let paint = LinkPaint::new().underline(k.text_link);
                        el_text =
                            el_text.link(TextLink::new(start..end, url.clone()).href(url).hover(paint).focused(paint));
                    }
                }
                el_text.wrap().shrink().min_w(0.0)
            } else {
                let mut inner = row().flex_wrap().items_baseline().gaps(0.0, 6.0).min_w(0.0).shrink();
                if let Some(title) = title {
                    inner = inner.child(say(title, weight(style_sm(), 500.0), ink).shrink());
                }
                if let Some(description) = description {
                    inner = inner.child(say(description, style_sm(), ink).wrap().shrink());
                }
                if let Some(e) = description_el {
                    inner = inner.child(e);
                }
                inner
            }
        } else {
            let mut stack = col().shrink().gap(2.0);
            if let Some(title) = title {
                stack = stack.child(say(title, weight(BASE, 500.0).lh(19.25), ink).wrap());
            }
            if let Some(description) = description {
                stack = stack.child(say(description, SM.lh(17.875), ink).wrap());
            }
            if let Some(e) = description_el {
                stack = stack.child(e);
            }
            stack
        };
        let body = if no_title { body.offset(0.0, if inline_link { 0.25 } else { 0.5 }) } else { body };
        content = content.child(body);
        if let Some(group) = action_group {
            let group = if no_title { group.offset(0.0, 0.5) } else { group };
            content = content.child(group);
        }
        root.child(content)
    }
}

fn style_sm() -> TextStyle {
    SM.lh(17.875)
}

fn accent(variant: BannerVariant, k: &Theme) -> Color {
    match variant {
        BannerVariant::Default => k.info,
        BannerVariant::Alert => k.warning,
        BannerVariant::Error => k.danger,
        BannerVariant::Secondary => oklch(0.371, 0.0, 0.0),
    }
}

/// The browser's own keyboard focus outline colour for links.
fn browser_focus(k: &Theme) -> Color {
    if k.dark { Color::srgb_u8(153, 200, 255) } else { Color::srgb_u8(0, 95, 204) }
}

fn mix_white(color: Color, amount: f32) -> Color {
    let [l, a, b, alpha] = color.to_oklab();
    let chroma = (a * a + b * b).sqrt() * (1.0 - amount);
    let hue = b.atan2(a);
    Color::from_oklab_unclamped([l * (1.0 - amount) + amount, chroma * hue.cos(), chroma * hue.sin(), alpha])
}

fn mix_black(color: Color, amount: f32) -> Color {
    let [l, a, b, alpha] = color.to_oklab();
    let keep = 1.0 - amount;
    Color::from_oklab_unclamped([l * keep, a * keep, b * keep, alpha])
}

/// A card with a quiet header and a raised body.
pub struct LayerCard {
    secondary: El,
    primary: El,
}

impl LayerCard {
    pub fn new(title: impl Into<String>, body: El, k: &Theme) -> LayerCard {
        LayerCard::with_header(say(title, weight(BASE, 500.0), k.text_subtle), body)
    }

    pub fn with_header(header: El, body: El) -> LayerCard {
        LayerCard { secondary: header, primary: body }
    }

    pub fn build(self, k: &Theme) -> El {
        let head = row().w_full().items_center().gap(8.0).px(16.0).py(8.0).child(self.secondary);
        let body =
            col().w_full().gap(8.0).pt(16.0).pr(12.0).pb(16.0).pl(16.0).radius(8.0).fill(k.base).child(self.primary);
        let card = col().w_full().radius(8.0).clip_rounded(8.0).fill(k.elevated).child(head);
        let card = card.child(ringed(body, 1.0, k.fill, &[]));
        ringed(col().w_full().radius(8.0), 1.0, k.hairline, &[]).child(card)
    }
}

/// A plain surface with a ring and a small shadow. It clips `content` to its corners.
pub fn surface(content: El, k: &Theme) -> El {
    let inner = col().w_full().radius(8.0).clip_rounded(8.0).fill(k.base).child(content);
    ringed(col().w_full().radius(8.0), 1.0, k.line, SHADOW_XS).child(inner)
}

/// How much of a limit is used.
pub struct Meter {
    label: String,
    value: f32,
    text: Option<String>,
}

impl Meter {
    /// `value` runs from 0 to 1.
    pub fn new(label: impl Into<String>, value: f32) -> Meter {
        Meter { label: label.into(), value: value.clamp(0.0, 1.0), text: None }
    }

    /// Replaces the percentage, for example "100 / 5,000".
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let value = self.text.unwrap_or_else(|| format!("{:.0}%", self.value * 100.0));
        let head = row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(16.0)
            .child(say(self.label.clone(), XS, k.text_subtle))
            .child(say(value.clone(), tabular(weight(SM, 500.0)), k.text_default));
        let fill = el()
            .key("fill")
            .h_full()
            .w_frac(self.value)
            .radius(4.0)
            .fill(k.brand)
            .animated_changes()
            .frame_motion(Curve::tween(0.3, EASE_OUT));
        let track = row().w_full().h(8.0).radius(4.0).clip_rounded(4.0).fill(k.fill).child(fill);
        col()
            .role("meter")
            .label(self.label)
            .range_value(f64::from(self.value * 100.0), 0.0, 100.0)
            .a11y_value(value)
            .w_full()
            .gap(8.0)
            .child(head)
            .child(track)
    }
}

enum Crumb {
    Link(String, Option<IconSource>, TxHandler),
    Page(String, Option<IconSource>),
    Loading(Option<IconSource>),
}

/// Where a page sits in the app.
#[derive(Default)]
pub struct Breadcrumbs {
    items: Vec<Crumb>,
    small: bool,
    compact: bool,
    copy: Option<Copy>,
}

struct Copy {
    lens: headless::Lens<Ui>,
    key: String,
    text: String,
    done: bool,
    tip: Option<bool>,
}

impl Breadcrumbs {
    pub fn new() -> Breadcrumbs {
        Breadcrumbs::default()
    }

    pub fn link<M>(mut self, label: impl Into<String>, press: impl IntoPressHandler<M>) -> Self {
        self.items.push(Crumb::Link(label.into(), None, press.into_tx_handler()));
        self
    }

    pub fn icon_link<M>(
        mut self,
        icon: impl Into<IconSource>,
        label: impl Into<String>,
        press: impl IntoPressHandler<M>,
    ) -> Self {
        self.items.push(Crumb::Link(label.into(), Some(icon.into()), press.into_tx_handler()));
        self
    }

    /// The page you are on.
    pub fn page(mut self, label: impl Into<String>) -> Self {
        self.items.push(Crumb::Page(label.into(), None));
        self
    }

    pub fn icon_page(mut self, icon: impl Into<IconSource>, label: impl Into<String>) -> Self {
        self.items.push(Crumb::Page(label.into(), Some(icon.into())));
        self
    }

    /// A placeholder for a page whose name is still loading.
    pub fn loading(mut self) -> Self {
        self.items.push(Crumb::Loading(None));
        self
    }

    /// A loading placeholder with an icon before it.
    pub fn loading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.items.push(Crumb::Loading(Some(icon.into())));
        self
    }

    /// `Sm` is 40 points tall with smaller text. The default is 48.
    pub fn size(mut self, size: Size) -> Self {
        self.small = matches!(size, Size::Xs | Size::Sm);
        self
    }

    /// Shows only the last two crumbs after "...". Kumo does this in windows narrower than 640 points.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Adds a button that copies `text`. It shows while the pointer is over the crumbs.
    pub fn copies(mut self, ui: &Ui, key: impl Into<String>, text: impl Into<String>) -> Self {
        let key = key.into();
        let tip_key = format!("{key}-tip");
        let tip = ui.tip_open(&tip_key).then(|| ui.tip_from_keys(&tip_key));
        self.copy = Some(Copy { lens: Rc::clone(&ui.lens), text: text.into(), done: ui.is_copied(&key), key, tip });
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let mut layer = Vec::new();
        self.build_with_layer(k, &mut layer)
    }

    /// Like [`Breadcrumbs::build`], with a layer for the copy button's tooltip.
    pub fn build_with_layer(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let (h, gap, font) = if self.small { (40.0, 2.0, SM) } else { (48.0, 4.0, BASE) };
        let mut e = row()
            .role("navigation")
            .label("breadcrumb")
            .grow(1.0)
            .min_w(0.0)
            .h(h)
            .mr(16.0)
            .items_center()
            .gap(gap)
            .clip_x()
            .hover_group_pointer();
        let mut items = self.items;
        let mut first = true;
        if self.compact && items.len() > 2 {
            items = items.split_off(items.len() - 2);
            e = e.child(say("...", font, k.text_subtle).a11y_hidden());
            first = false;
        }
        for crumb in items {
            if !first {
                e = e.child(glyph(&icons::CRUMB, 24.0, k.text_inactive));
            }
            first = false;
            e = e.child(match crumb {
                Crumb::Link(label, icon, press) => row()
                    .items_center()
                    .gap(4.0)
                    .radius(3.0)
                    .focus_ring(2.0, 0.0, browser_focus(k))
                    .role("link")
                    .label(label.clone())
                    .focusable(true)
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .on_press(press)
                    .children(icon.map(|i| glyph(i, 16.0, k.text_subtle)))
                    .child(say(label, font, k.text_subtle).a11y_hidden()),
                Crumb::Page(label, icon) => row()
                    .items_center()
                    .gap(4.0)
                    .max_w_full()
                    .shrink()
                    .children(icon.map(|i| glyph(i, 16.0, k.text_default)))
                    .child(say(label, weight(font, 500.0), k.text_default).truncate().shrink())
                    .current(rune::Current::Page),
                Crumb::Loading(icon) => row()
                    .w(125.0)
                    .shrink()
                    .items_center()
                    .gap(4.0)
                    .children(icon.map(|i| glyph(i, 16.0, k.text_default)))
                    .child(crate::SkeletonLine::new(1.0).build(k)),
            });
        }
        e.children(self.copy.map(|c| {
            let (icon, ink) =
                if c.done { (&icons::CHECK_BOLD, k.text_success) } else { (&icons::COPY, k.text_default) };
            let Copy { lens, key, text, tip, .. } = c;
            let motion = Curve::tween(FAST, EASE);
            let face = row()
                .key(format!("{key}-face"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(6.0)
                .center()
                .fill(Color::TRANSPARENT)
                .hover_fill(k.tint)
                .focus_ring_for(key.clone(), 2.0, 0.0, k.brand)
                .group_opacity(0.0, 1.0)
                .group_motion(motion, motion)
                .child(glyph(icon, 12.0, ink));
            let trigger = row()
                .key(key.clone())
                .role("button")
                .label("Copy")
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Default)
                .w(26.0)
                .h(26.0)
                .radius(6.0)
                .on_press(TxHandler::from_erased({
                    let (lens, key, text) = (Rc::clone(&lens), key.clone(), text.clone());
                    move |s, tx| lens(s).copy_within(&key, &text, 2.0, tx)
                }))
                .child(face);
            copy_tooltip(&lens, &key, "Click to copy", tip, trigger, k, layer)
        }))
    }
}

const ARROW_FILL: &str = "M9.66437 2.60207L4.80758 6.97318C4.07308 7.63423 3.11989 8 2.13172 8H0V10H20V8H18.5349C17.5468 8 16.5936 7.63423 15.8591 6.97318L11.0023 2.60207C10.622 2.2598 10.0447 2.25979 9.66437 2.60207Z";
const ARROW_EDGE: &str = "M8.99542 1.85876C9.75604 1.17425 10.9106 1.17422 11.6713 1.85878L16.5281 6.22989C17.0789 6.72568 17.7938 7.00001 18.5349 7.00001L15.89 7L11.0023 2.60207C10.622 2.2598 10.0447 2.2598 9.66436 2.60207L4.77734 7L2.13171 7.00001C2.87284 7.00001 3.58774 6.72568 4.13861 6.22989L8.99542 1.85876Z";
const ARROW_STROKE: &str = "M10.3333 3.34539L5.47654 7.71648C4.55842 8.54279 3.36693 9 2.13172 9H0V8H2.13172C3.11989 8 4.07308 7.63423 4.80758 6.97318L9.66437 2.60207C10.0447 2.25979 10.622 2.2598 11.0023 2.60207L15.8591 6.97318C16.5936 7.63423 17.5468 8 18.5349 8H20V9H18.5349C17.2998 9 16.1083 8.54278 15.1901 7.71648L10.3333 3.34539Z";

fn copy_tooltip(
    lens: &headless::Lens<Ui>,
    key: &str,
    text: &str,
    tip: Option<bool>,
    trigger: El,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let tip_key = format!("{key}-tip");
    let open = tip.is_some();
    let from_keys = tip.unwrap_or(false);
    let hover = {
        let (lens, key) = (Rc::clone(lens), tip_key.clone());
        BoolHandler::from_erased(move |s, on, tx: &mut rune::Tx| {
            let ui = lens(s);
            if on {
                ui.tip_enter(&key, 0.6, tx);
            } else {
                ui.tip_leave(&key, 0.0, tx);
            }
        })
    };
    let focus = {
        let (lens, key) = (Rc::clone(lens), tip_key.clone());
        BoolHandler::from_erased(move |s, on, tx: &mut rune::Tx| {
            if on {
                if tx.focus_visible() {
                    lens(s).tip_focus(&key, tx);
                }
            } else {
                lens(s).tip_blur(&key, 0.0, tx);
            }
        })
    };
    let press = {
        let (lens, key) = (Rc::clone(lens), tip_key.clone());
        TxHandler::from_erased(move |s, tx| lens(s).tip_press(&key, tx))
    };
    let mut trigger = trigger.chain_on_pressing_change_handler(BoolHandler::from_erased(move |s, down, tx| {
        if down {
            press.call(s, tx);
        }
    }));
    if open {
        let escape = {
            let (lens, key) = (Rc::clone(lens), tip_key.clone());
            TxHandler::from_erased(move |s, tx| lens(s).tip_escape(&key, tx))
        };
        trigger = trigger.chain_on_escape_handler(escape);
    }
    let content = open.then(|| {
        let shape = Shape::new()
            .fill_svg(ARROW_FILL, k.base)
            .fill_svg(ARROW_EDGE, k.arrow_edge)
            .fill_svg(ARROW_STROKE, k.arrow_stroke);
        let arrow = el().size(20.0, 10.0).shape(shape).rotate(std::f32::consts::PI).inert().a11y_hidden();
        let holder = row().h(10.0).justify_center().pin(Some(0.0), None, Some(0.0), Some(-8.0)).child(arrow);
        let ring = if k.dark { -1.0 } else { 0.0 };
        let edge = el()
            .pin(Some(-1.0 - ring), Some(-1.0 - ring), Some(-1.0 - ring), Some(-1.0 - ring))
            .radius(7.0 + ring)
            .border(1.0, k.line)
            .inert();
        let mut panel = col().px(10.0).py(6.0).child(say(text.to_owned(), SM, k.text_default)).inert();
        panel = panel.radius(6.0).fill(k.base).shadow_outside();
        for shadow in SHADOW_MD {
            panel = panel.box_shadow(*shadow);
        }
        let panel = panel.key(headless::tooltip_key(&tip_key)).child(edge).child(holder);
        let curve = Curve::tween(POPUP, EASE);
        let _ = from_keys;
        panel.transition(Transition::scale(0.9)).transition_motion(curve, curve)
    });
    let mut tip = headless::Tooltip::new(tip_key.clone())
        .label(text.to_owned())
        .open(open)
        .trigger(trigger)
        .floating(
            FloatingPlacement::new(Placement::from_parts(Side::Top, rune::Align::Center))
                .gap(10.0)
                .margin(0.0)
                .fit(false),
        )
        .on_trigger_hover_handler(hover)
        .on_trigger_focus_handler(focus);
    if let Some(content) = content {
        tip = tip.content(content);
    }
    tip.build(layer)
}

/// The kinds of token that [`Code`] colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Keyword,
    Function,
    Parameter,
    Constant,
}

/// A block of code. Mark its tokens yourself or with the highlighter of your choice.
pub struct Code {
    code: String,
    tokens: Vec<(std::ops::Range<usize>, Token)>,
}

impl Code {
    pub fn new(code: impl Into<String>) -> Code {
        Code { code: code.into(), tokens: Vec::new() }
    }

    /// Colours a byte range of the code.
    pub fn token(mut self, range: std::ops::Range<usize>, token: Token) -> Self {
        self.tokens.push((range, token));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let spans: Vec<Span> = self
            .tokens
            .into_iter()
            .map(|(range, token)| {
                Span::new(range.start, range.end).color(match token {
                    Token::Keyword => k.code_keyword,
                    Token::Function => k.code_function,
                    Token::Parameter => k.code_parameter,
                    Token::Constant => k.code_constant,
                })
            })
            .collect();
        let body = say(self.code, MONO.lh(21.125), k.code_text).nowrap().spans(spans).selectable(true);
        let view = row().w_full().scroll_x().child(el().padding(16.0).child(body));
        col().w_full().radius(6.0).clip_rounded(6.0).border(1.0, k.fill).border_layout().fill(k.base).child(view)
    }
}

/// What to show when there is nothing to list.
pub struct Empty {
    title: String,
    description: Option<String>,
    icon: Option<El>,
    command: Option<String>,
    content: Option<El>,
    size: Size,
}

impl Empty {
    pub fn new(title: impl Into<String>) -> Empty {
        Empty { title: title.into(), description: None, icon: None, command: None, content: None, size: Size::Base }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>, k: &Theme) -> Self {
        self.icon = Some(glyph(icon, 48.0, k.text_inactive));
        self
    }

    /// A shell command with a copy button.
    pub fn command(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }

    /// Buttons or links at the bottom.
    pub fn content(mut self, e: El) -> Self {
        self.content = Some(e);
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let (gap, px, py) = match self.size {
            Size::Xs | Size::Sm => (16.0, 24.0, 32.0),
            Size::Base => (24.0, 40.0, 64.0),
            Size::Lg => (32.0, 48.0, 80.0),
        };
        let words = col()
            .items_center()
            .gap(10.0)
            .child(say(self.title, weight(LG, 600.0), k.text_default).role("heading").level(2))
            .children(
                self.description.map(|d| say(d, BASE, k.text_subtle).wrap().align(rune::Align::Center).max_w(560.0)),
            );
        let command = self.command.map(|c| {
            let copied = c.clone();
            let copy = crate::Button::icon_only(&icons::COPY, "Copy command")
                .ghost()
                .size(Size::Sm)
                .on_press(TxHandler::any(move |tx| tx.copy(copied.clone())));
            let line = row()
                .h(40.0)
                .items_center()
                .gap(8.0)
                .pl(12.0)
                .pr(8.0)
                .radius(8.0)
                .fill(k.overlay)
                .border(1.0, Color::WHITE)
                .border_layout()
                .child(say("$", TextStyle { size: 16.0, ..MONO }, k.text_subtle).a11y_hidden())
                .child(say(c, TextStyle { size: 14.0, ..MONO.lh(21.0) }, k.text_default).selectable(true))
                .child(copy.build(k));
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
            .children(self.icon)
            .child(words)
            .children(command)
            .children(self.content)
    }
}

/// The column layouts of Kumo's grid. They follow the grid's own width, passed to [`Grid::build`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridVariant {
    TwoUp,
    /// Two columns at every width.
    SideBySide,
    /// Two thirds and one third.
    TwoOne,
    /// One third and two thirds.
    OneTwo,
    OneThreeUp,
    ThreeUp,
    FourUp,
    SixUp,
}

/// Children in equal columns.
pub struct Grid {
    variant: GridVariant,
    gap: Option<f32>,
    items: Vec<El>,
}

impl Grid {
    pub fn new(variant: GridVariant) -> Grid {
        Grid { variant, gap: None, items: Vec::new() }
    }

    /// Kumo's gaps are 0, 12 and 32. The default is 8, 24 or 32, by width.
    pub fn gap(mut self, points: f32) -> Self {
        self.gap = Some(points);
        self
    }

    pub fn child(mut self, e: El) -> Self {
        self.items.push(e);
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.items.extend(items);
        self
    }

    /// `width` is the width to choose the columns by, usually `cx.window_width()`.
    pub fn build(self, width: f32) -> El {
        let (md, lg, xl) = (width >= 768.0, width >= 1024.0, width >= 1280.0);
        let equal = |n: usize| vec![GridTrack::fr(1.0); n];
        let pick = |base: usize, m: usize, l: usize, x: usize| {
            equal(if xl {
                x
            } else if lg {
                l
            } else if md {
                m
            } else {
                base
            })
        };
        let tracks = match self.variant {
            GridVariant::TwoUp => pick(1, 2, 2, 2),
            GridVariant::SideBySide => equal(2),
            GridVariant::TwoOne if md => vec![GridTrack::fr(2.0), GridTrack::fr(1.0)],
            GridVariant::OneTwo if md => vec![GridTrack::fr(1.0), GridTrack::fr(2.0)],
            GridVariant::TwoOne | GridVariant::OneTwo => equal(1),
            GridVariant::OneThreeUp => pick(1, 1, 3, 3),
            GridVariant::ThreeUp => pick(1, 2, 3, 3),
            GridVariant::FourUp => pick(1, 2, 3, 4),
            GridVariant::SixUp => pick(2, 3, 4, 6),
        };
        let gap = self.gap.unwrap_or(if lg {
            32.0
        } else if md {
            24.0
        } else {
            8.0
        });
        el().w_full().grid_columns(&tracks).gap(gap).children(self.items)
    }
}

/// One column of a [`Table`].
pub struct Column {
    title: String,
    track: GridTrack,
    align: Edge,
}

#[derive(Clone, Copy)]
enum Edge {
    Start,
    Center,
    End,
}

impl Column {
    /// A column that shares the free width.
    pub fn new(title: impl Into<String>) -> Column {
        Column { title: title.into(), track: GridTrack::fr(1.0), align: Edge::Start }
    }

    /// A fixed width in points.
    pub fn width(mut self, points: f32) -> Self {
        self.track = GridTrack::fixed(points);
        self
    }

    /// How much of the free width it takes beside the other columns.
    pub fn share(mut self, share: f32) -> Self {
        self.track = GridTrack::fr(share);
        self
    }

    pub fn center(mut self) -> Self {
        self.align = Edge::Center;
        self
    }

    /// Aligns to the right edge, for numbers.
    pub fn end(mut self) -> Self {
        self.align = Edge::End;
        self
    }

    fn place(&self, e: El) -> El {
        match self.align {
            Edge::Start => e,
            Edge::Center => e.justify_center(),
            Edge::End => e.justify_end(),
        }
    }
}

/// The least height of a table row: a browser keeps room for one line of text.
const ROW: f32 = 44.5;

/// Rows and columns of data.
pub struct Table {
    label: String,
    columns: Vec<Column>,
    rows: Vec<(Vec<El>, bool, Option<TxHandler>)>,
    compact: bool,
}

impl Table {
    /// Screen readers read `label` as the table's name.
    pub fn new(label: impl Into<String>, columns: impl IntoIterator<Item = Column>) -> Table {
        Table { label: label.into(), columns: columns.into_iter().collect(), rows: Vec::new(), compact: false }
    }

    /// A shorter, tinted header.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// One row, with a cell for each column.
    pub fn row(mut self, cells: impl IntoIterator<Item = El>) -> Self {
        self.rows.push((cells.into_iter().collect(), false, None));
        self
    }

    /// Tints the row added last.
    pub fn selected(mut self, selected: bool) -> Self {
        if let Some(row) = self.rows.last_mut() {
            row.1 = selected;
        }
        self
    }

    /// Runs when someone presses the row added last.
    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        if let Some(row) = self.rows.last_mut() {
            row.2 = Some(press.into_tx_handler());
        }
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let tracks: Vec<GridTrack> = self.columns.iter().map(|c| c.track).collect();
        let font = weight(BASE, 600.0);
        let (ink, fill, py) =
            if self.compact { (k.text_strong, k.elevated, 8.0) } else { (k.text_default, k.base, 12.0) };
        let head = self.columns.iter().map(|c| {
            c.place(row()).items_center().px(12.0).py(py).role("columnheader").child(say(c.title.clone(), font, ink))
        });
        let head = el()
            .role("row")
            .w_full()
            .grid_columns(&tracks)
            .fill(fill)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.fill)
            .border_layout()
            .children(head);
        let mut table = col().role("table").label(self.label).w_full().child(head);
        for (i, (cells, selected, press)) in self.rows.into_iter().enumerate() {
            let cells = cells
                .into_iter()
                .zip(&self.columns)
                .map(|(e, c)| c.place(row()).items_center().padding(12.0).min_h(ROW).role("cell").child(e));
            let mut line = still(el()).role("row").w_full().grid_columns(&tracks).children(cells);
            if selected {
                line = line.fill(k.tint);
            } else if i % 2 == 1 {
                line = line.fill(k.elevated);
            }
            if let Some(press) = press {
                line = focus_ring(line, k).focusable(true).press_on_return().cursor(Cursor::Pointer).on_press(press);
            }
            table = table.child(line);
        }
        table
    }
}

/// Links to the headings of a page.
pub struct TableOfContents {
    title: Option<String>,
    entries: Vec<TocEntry>,
}

enum TocEntry {
    Item { label: String, current: bool, press: TxHandler },
    Group { label: String, link: Option<(bool, TxHandler)>, items: Vec<(String, bool, TxHandler)> },
}

/// The nested links of a [`TableOfContents`] group.
#[derive(Default)]
pub struct TocGroup {
    items: Vec<(String, bool, TxHandler)>,
}

impl TocGroup {
    pub fn item<M>(mut self, label: impl Into<String>, current: bool, press: impl IntoPressHandler<M>) -> Self {
        self.items.push((label.into(), current, press.into_tx_handler()));
        self
    }
}

impl TableOfContents {
    pub fn new(title: impl Into<String>) -> TableOfContents {
        TableOfContents { title: Some(title.into()), entries: Vec::new() }
    }

    /// A list with no title above it.
    pub fn without_title() -> TableOfContents {
        TableOfContents { title: None, entries: Vec::new() }
    }

    pub fn item<M>(mut self, label: impl Into<String>, current: bool, press: impl IntoPressHandler<M>) -> Self {
        self.entries.push(TocEntry::Item { label: label.into(), current, press: press.into_tx_handler() });
        self
    }

    /// A titled group whose links sit in a nested list, indented by 28 points.
    pub fn group(mut self, label: impl Into<String>, f: impl FnOnce(TocGroup) -> TocGroup) -> Self {
        self.entries.push(TocEntry::Group { label: label.into(), link: None, items: f(TocGroup::default()).items });
        self
    }

    /// A group whose label is a link.
    pub fn group_link<M>(
        mut self,
        label: impl Into<String>,
        current: bool,
        press: impl IntoPressHandler<M>,
        f: impl FnOnce(TocGroup) -> TocGroup,
    ) -> Self {
        self.entries.push(TocEntry::Group {
            label: label.into(),
            link: Some((current, press.into_tx_handler())),
            items: f(TocGroup::default()).items,
        });
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let title = weight(XS, 600.0).tracking(0.3);
        let last = self.entries.len().saturating_sub(1);
        let mut list = col().w_full();
        for (i, entry) in self.entries.into_iter().enumerate() {
            match entry {
                TocEntry::Item { label, current, press } => {
                    list = list.child(toc_item(label, current, press, 16.0, k));
                }
                TocEntry::Group { label, link, items } => {
                    let mut group = col().w_full();
                    match link {
                        Some((current, press)) => group = group.child(toc_item(label, current, press, 16.0, k)),
                        None => group = group.child(toc_title(label, k)),
                    }
                    group = group.child(toc_gap(k));
                    for (j, (label, current, press)) in items.into_iter().enumerate() {
                        if j > 0 {
                            group = group.child(toc_gap(k));
                        }
                        group = group.child(toc_item(label, current, press, 28.0, k));
                    }
                    list = list.child(group);
                }
            }
            if i < last {
                list = list.child(toc_gap(k));
            }
        }
        let nav = col().role("navigation").label("Table of contents").w_full().gap(12.0);
        match self.title {
            Some(title_text) => nav.child(say(title_text.to_uppercase(), title, k.text_subtle)).child(list),
            None => nav.child(list),
        }
    }
}

fn toc_gap(k: &Theme) -> El {
    el().w(2.0).h(8.0).fill(k.hairline)
}

fn toc_title(label: String, k: &Theme) -> El {
    let font = weight(SM.lh(20.0), 500.0);
    row().w_full().child(el().absolute(0.0, 0.0).w(2.0).h(24.0).fill(k.hairline)).child(
        el().grow(1.0).min_w(0.0).py(2.0).pl(16.0).child(say(label, font, k.text_subtle).truncate().a11y_hidden()),
    )
}

fn toc_item(label: String, current: bool, press: TxHandler, indent: f32, k: &Theme) -> El {
    let bar = if current { k.brand } else { k.hairline };
    let ink = if current { k.text_default } else { k.text_subtle };
    let font = SM.lh(20.0);
    let words = if current {
        say(label.clone(), weight(font, 500.0), ink).truncate()
    } else {
        let hovered = say(label.clone(), weight(font, 500.0), k.text_default);
        el().w_full()
            .child(say(label.clone(), font, ink).truncate().group_opacity(1.0, 0.0))
            .child(hovered.absolute(0.0, 0.0).w_full().truncate().group_opacity(0.0, 1.0))
    };
    let mut line = el().w(2.0).h(24.0).fill(bar);
    if !current {
        line = line.group_fill(k.line);
    }
    let item = still(focus_ring(row(), k))
        .role("link")
        .label(label)
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .on_press(press)
        .w_full()
        .child(line)
        .child(el().grow(1.0).min_w(0.0).py(2.0).pl(indent).child(words.a11y_hidden()));
    if current { item.current(rune::Current::True) } else { item }
}

/// One key, or keys pressed together.
pub fn kbd(keys: impl Into<String>, k: &Theme) -> El {
    let e = row().min_w(24.0).justify_center().px(6.0).py(4.0).radius(6.0).fill(k.base);
    ringed(e, 1.0, k.line, &[]).child(say(keys, weight(XS.mono(), 500.0), k.text_default))
}

/// The Cloudflare logo. It is a trademark of Cloudflare, Inc.: follow <https://www.cloudflare.com/trademark/>.
pub struct CloudflareLogo {
    width: f32,
}

impl CloudflareLogo {
    pub fn new(width: f32) -> CloudflareLogo {
        CloudflareLogo { width }
    }

    pub fn build(self, k: &Theme) -> El {
        let mut shape = Shape::new();
        for (path, fill) in LOGO {
            shape = shape.fill_svg(path, fill.map_or(k.text_default, Color::srgb));
        }
        el().size(self.width, self.width * 143.63 / 425.6)
            .role("img")
            .label("Cloudflare logo")
            .shape(shape.view_box(425.6, 143.63))
    }
}

const LOGO: [(&str, Option<u32>); 12] = [
    (
        "M360.8,90.69l1-3.6c1.24-4.28.78-8.24-1.3-11.15a11.32,11.32,0,0,0-9-4.43l-73.35-.94a1.49,1.49,0,0,1-1.16-.61,1.51,1.51,0,0,1-.15-1.33,2,2,0,0,1,1.7-1.3l74-.94c8.78-.4,18.29-7.53,21.62-16.22l4.22-11a2.51,2.51,0,0,0,.16-.94,2.35,2.35,0,0,0-.05-.52,48.21,48.21,0,0,0-92.7-5,21.69,21.69,0,0,0-34.58,15.15,22,22,0,0,0,.56,7.59,30.83,30.83,0,0,0-29.93,30.82,31.22,31.22,0,0,0,.32,4.46A1.44,1.44,0,0,0,223.68,92H359.13A1.79,1.79,0,0,0,360.8,90.69Z",
        Some(0xff5e1f),
    ),
    (
        "M385.24,40c-.68,0-1.36,0-2,0a1.55,1.55,0,0,0-.31.07,1.14,1.14,0,0,0-.74.78l-2.89,10c-1.24,4.28-.77,8.24,1.31,11.14a11.3,11.3,0,0,0,9,4.44l15.63.94a1.44,1.44,0,0,1,1.12.6,1.5,1.5,0,0,1,.16,1.34,2,2,0,0,1-1.7,1.3l-16.24.94c-8.82.4-18.33,7.52-21.66,16.21l-1.17,3.07a.87.87,0,0,0,.77,1.18h55.94a1.49,1.49,0,0,0,1.45-1.07A40.15,40.15,0,0,0,385.24,40Z",
        Some(0xff9911),
    ),
    ("M47.34 108.53 L56.88 108.53 L56.88 134.59 L73.54 134.59 L73.54 142.94 L47.34 142.94 L47.34 108.53", None),
    (
        "M83.42,125.84v-.10c0-9.88,8-17.9,18.58-17.9s18.48,7.92,18.48,17.8v.1c0,9.88-8,17.89-18.58,17.89s-18.48-7.91-18.48-17.79m27.33,0v-.1c0-5-3.59-9.29-8.85-9.29s-8.7,4.23-8.7,9.19v.1c0,5,3.59,9.29,8.8,9.29s8.75-4.23,8.75-9.19",
        None,
    ),
    (
        "M132.15,127.85V108.53h9.69v19.13c0,5,2.51,7.32,6.34,7.32s6.34-2.26,6.34-7.08V108.53h9.69v19.08c0,11.11-6.34,16-16.13,16s-15.93-5-15.93-15.73",
        None,
    ),
    (
        "M178.8,108.53h13.27c12.29,0,19.42,7.08,19.42,17v.1c0,9.93-7.22,17.3-19.61,17.3H178.8Zm13.42,26c5.71,0,9.49-3.15,9.49-8.7v-.1c0-5.51-3.78-8.7-9.49-8.7h-3.88v17.5Z",
        None,
    ),
    (
        "M225.35 108.53 L252.88 108.53 L252.88 116.89 L234.89 116.89 L234.89 122.74 L251.16 122.74 L251.16 130.65 L234.89 130.65 L234.89 142.94 L225.35 142.94 L225.35 108.53",
        None,
    ),
    ("M266.15 108.53 L275.69 108.53 L275.69 134.59 L292.35 134.59 L292.35 142.94 L266.15 142.94 L266.15 108.53", None),
    ("M317.27,108.29h9.19l14.65,34.65H330.89l-2.51-6.14H315.11l-2.46,6.14h-10Zm8.36,21.09-3.84-9.79-3.88,9.79Z", None),
    (
        "M353.4,108.53h16.27c5.26,0,8.89,1.38,11.21,3.74a10.69,10.69,0,0,1,3,8v.1A10.89,10.89,0,0,1,376.85,131l8.21,12H374l-6.93-10.42h-4.18v10.42H353.4Zm15.83,16.52c3.24,0,5.11-1.57,5.11-4.08v-.1c0-2.7-2-4.08-5.16-4.08h-6.25v8.26Z",
        None,
    ),
    (
        "M397.68 108.53 L425.36 108.53 L425.36 116.64 L407.12 116.64 L407.12 121.85 L423.64 121.85 L423.64 129.38 L407.12 129.38 L407.12 134.83 L425.61 134.83 L425.61 142.94 L397.68 142.94 L397.68 108.53",
        None,
    ),
    (
        "M26.46,129.87A8.44,8.44,0,0,1,18.58,135c-5.21,0-8.8-4.33-8.8-9.29v-.1c0-5,3.49-9.19,8.7-9.19a8.63,8.63,0,0,1,8.18,5.7H36.72c-1.61-8.19-8.81-14.31-18.14-14.31C8,107.84,0,115.86,0,125.74v.09c0,9.89,7.86,17.8,18.48,17.8,9.08,0,16.18-5.88,18.05-13.76Z",
        None,
    ),
];
