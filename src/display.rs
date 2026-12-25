use std::rc::Rc;

use rune::{
    Color, Cursor, Curve, El, GridTrack, IconSource, IntoPressHandler, Shape, Span, TextDecoration, TextStyle,
    TxHandler, col, el, row,
};
use rune_headless as headless;

use crate::base::{
    EASE, EASE_OUT, FAST, POPUP, SHADOW_SM, SHADOW_XS, Size, Wire, fade, focus_ring, glyph, ringed, say, still, wired,
};
use crate::type_::{BASE, LG, MD, MONO, SM, XL, XS, XXL, tabular, weight};
use crate::{Button, Theme, Ui, icons};

/// Text in Kumo's sizes and colours. One line until [`Text::wrap`].
pub struct Text {
    words: String,
    style: TextStyle,
    ink: Ink,
    wrap: bool,
    heading: Option<u8>,
}

enum Ink {
    Default,
    Subtle,
    Success,
    Error,
}

impl Text {
    pub fn new(words: impl Into<String>) -> Text {
        Text { words: words.into(), style: BASE, ink: Ink::Default, wrap: false, heading: None }
    }

    fn heading(mut self, level: u8, style: TextStyle) -> Self {
        self.heading = Some(level);
        self.style = weight(style, 600.0);
        self
    }

    /// 30 points.
    pub fn heading1(self) -> Self {
        self.heading(1, XXL)
    }

    /// 24 points.
    pub fn heading2(self) -> Self {
        self.heading(2, XL)
    }

    /// 16 points.
    pub fn heading3(self) -> Self {
        self.heading(3, MD)
    }

    /// 12, 13, 14 or 16 points.
    pub fn size(mut self, size: Size) -> Self {
        let weight = self.style.weight;
        self.style = match size {
            Size::Xs => XS,
            Size::Sm => SM,
            Size::Base => BASE,
            Size::Lg => MD,
        };
        self.style.weight = weight;
        self
    }

    /// A text style of your own, such as a smaller size or another line height.
    pub fn font(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    /// Tabular digits, so numbers keep their width as they change.
    pub fn tabular(mut self) -> Self {
        self.style = crate::type_::tabular(self.style);
        self
    }

    /// Weight 500.
    pub fn medium(mut self) -> Self {
        self.style.weight = 500.0;
        self
    }

    /// Weight 600.
    pub fn semibold(mut self) -> Self {
        self.style.weight = 600.0;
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

    pub fn mono(mut self) -> Self {
        self.style = MONO;
        self
    }

    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let ink = match self.ink {
            Ink::Default => k.text_default,
            Ink::Subtle => k.text_subtle,
            Ink::Success => k.text_link,
            Ink::Error => k.text_danger,
        };
        let e = say(self.words, self.style, ink);
        let e = if self.wrap { e.wrap() } else { e };
        match self.heading {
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
    wire: Vec<Wire>,
}

impl Link {
    /// Pressing the link opens `url`.
    pub fn new(label: impl Into<String>, url: impl Into<String>) -> Link {
        let url = url.into();
        let wire: Vec<Wire> = vec![Box::new(move |e| e.href(url))];
        Link { label: label.into(), variant: LinkVariant::Default, style: BASE, color: None, icon: None, wire }
    }

    /// Runs `press` instead of opening an address.
    pub fn action<M>(label: impl Into<String>, press: impl IntoPressHandler<M>) -> Link {
        let press = press.into_tx_handler();
        Link { wire: vec![Box::new(move |e| e.on_press(press).press_on_return())], ..Link::new(label, "") }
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

    pub fn build(self, k: &Theme) -> El {
        let ink = match (self.color, self.variant) {
            (Some(color), _) => color,
            (None, LinkVariant::Current) => k.text_default,
            _ => k.text_link,
        };
        let motion = Curve::tween(FAST, EASE);
        let em = self.style.size;
        let len = self.label.len();
        let line = |color: Color| TextDecoration::underline(0..len).color(color).thickness(em * 0.0625);
        let words = say(self.label.clone(), self.style, ink).a11y_hidden();
        let words = if self.variant == LinkVariant::Plain {
            words.group_color(fade(ink, 0.7)).group_motion(motion, motion)
        } else {
            let solid =
                say(self.label.clone(), self.style, Color::TRANSPARENT).text_decoration(line(ink)).a11y_hidden();
            el().child(words.text_decoration(line(fade(ink, k.link_line))))
                .child(solid.absolute(0.0, 0.0).group_opacity(0.0, 1.0).group_motion(motion, motion).inert())
        };
        let e = focus_ring(row(), k)
            .w_fit()
            .items_center()
            .gap(em * 0.1875)
            .radius(2.0)
            .role("link")
            .label(self.label)
            .focusable(true)
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .child(words)
            .children(self.icon.map(|i| glyph(i, em, ink)));
        wired(e, self.wire)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Secondary,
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
        let (fill, ink) = match self.variant {
            _ if self.dot.is_some() => (Color::TRANSPARENT, k.text_default),
            BadgeVariant::Secondary => (k.badge_secondary, k.badge_secondary_text),
            BadgeVariant::Inverted => (k.badge_inverted, k.badge_inverted_text),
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
            BadgeVariant::Blue => (k.badge_blue, Color::WHITE),
            BadgeVariant::Purple => (k.badge_purple, Color::WHITE),
        };
        let mut e = row()
            .w_fit()
            .items_center()
            .gap(if self.dot.is_some() { 6.0 } else { 4.0 })
            .pl(if self.icon.is_some() { 6.0 } else { 8.0 })
            .pr(8.0)
            .py(2.0)
            .fill(fill);
        e = match self.variant {
            BadgeVariant::Outline => e.radius(11.0).border(1.0, k.fill).border_layout(),
            BadgeVariant::Beta => e.radius(11.0).border(1.0, k.brand).border_dash(3.0, 2.0).border_layout(),
            _ => e.radius(10.0),
        };
        if self.dot.is_some() {
            e = ringed(e, 1.0, k.hairline, &[]);
        }
        e.children(self.dot.map(|d| d.build(k))).children(self.icon.map(|i| glyph(i, 12.0, ink))).child(say(
            self.label,
            weight(XS, 500.0),
            ink,
        ))
    }
}

/// A 7-point dot that shows a state.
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
            StatusDot::Info => k.info,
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

/// A message across the width of its parent.
pub struct Banner {
    title: Option<String>,
    description: Option<String>,
    variant: BannerVariant,
    icon: Option<IconSource>,
    action: Option<El>,
}

impl Banner {
    pub fn new(title: impl Into<String>) -> Banner {
        Banner {
            title: Some(title.into()),
            description: None,
            variant: BannerVariant::Default,
            icon: None,
            action: None,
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

    pub fn variant(mut self, variant: BannerVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A button at the end.
    pub fn action(mut self, e: El) -> Self {
        self.action = Some(e);
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let (fill, ink, role) = match self.variant {
            BannerVariant::Default => (k.info_tint, k.text_info, "status"),
            BannerVariant::Secondary => (fade(k.contrast, 0.05), fade(k.text_default, 0.7), "status"),
            BannerVariant::Alert => (k.warning_tint, k.text_warning, "status"),
            BannerVariant::Error => (k.danger_tint, k.text_danger, "alert"),
        };
        let words = col()
            .grow(1.0)
            .shrink()
            .gap(2.0)
            .pt(if self.title.is_some() { 0.0 } else { 1.0 })
            .children(self.title.map(|t| say(t, weight(BASE, 500.0).lh(19.25), ink).wrap()))
            .children(self.description.map(|d| say(d, SM.lh(17.875), ink).wrap()));
        row()
            .role(role)
            .w_full()
            .items_start()
            .gap(12.0)
            .px(16.0)
            .py(12.0)
            .radius(8.0)
            .fill(fill)
            .children(self.icon.map(|i| glyph(i, 14.0, ink).my(2.625)))
            .child(words)
            .children(self.action.map(|a| a.self_center()))
    }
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
    Loading,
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
        self.items.push(Crumb::Loading);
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
        self.copy = Some(Copy { lens: Rc::clone(&ui.lens), text: text.into(), done: ui.is_copied(&key), key });
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let (h, gap, font) = if self.small { (40.0, 2.0, SM) } else { (48.0, 4.0, BASE) };
        let mut e = row().role("navigation").label("Breadcrumbs").h(h).mr(16.0).items_center().gap(gap).hover_group();
        let mut items = self.items;
        let mut first = true;
        if self.compact && items.len() > 2 {
            items.drain(..items.len() - 2);
            e = e.child(say("...", font, k.text_subtle).a11y_hidden());
            first = false;
        }
        for crumb in items {
            if !first {
                e = e.child(glyph(&icons::CRUMB, 24.0, k.text_inactive));
            }
            first = false;
            e = e.child(match crumb {
                Crumb::Link(label, icon, press) => focus_ring(row(), k)
                    .items_center()
                    .gap(4.0)
                    .radius(2.0)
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
                    .shrink()
                    .children(icon.map(|i| glyph(i, 16.0, k.text_default)))
                    .child(say(label, weight(font, 500.0), k.text_default).truncate().shrink())
                    .current(rune::Current::Page),
                Crumb::Loading => row().w(125.0).shrink().items_center().child(crate::SkeletonLine::new(1.0).build(k)),
            });
        }
        e.children(self.copy.map(|c| {
            let (icon, ink) =
                if c.done { (&icons::CHECK_BOLD, k.text_success) } else { (&icons::COPY, k.text_default) };
            let Copy { lens, key, text, .. } = c;
            Button::icon_only(icon, "Copy to clipboard")
                .ghost()
                .size(Size::Sm)
                .ink(ink)
                .key(key.clone())
                .on_press(TxHandler::from_erased(move |s, tx| lens(s).copy(&key, &text, tx)))
                .with(|e| {
                    let motion = Curve::tween(POPUP, EASE);
                    e.group_opacity(0.0, 1.0).group_motion(motion, motion)
                })
                .build(k)
        }))
    }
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

/// Steps joined by arrows.
pub struct Flow {
    label: String,
    steps: Vec<Vec<El>>,
}

impl Flow {
    pub fn new(label: impl Into<String>) -> Flow {
        Flow { label: label.into(), steps: Vec::new() }
    }

    pub fn node(self, label: impl Into<String>, k: &Theme) -> Self {
        self.node_el(say(label, MD, k.text_default))
    }

    pub fn node_el(mut self, content: El) -> Self {
        self.steps.push(vec![content]);
        self
    }

    /// Nodes that run at the same time.
    pub fn parallel(mut self, nodes: impl IntoIterator<Item = El>) -> Self {
        self.steps.push(nodes.into_iter().collect());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let mut e = row().role("list").label(self.label).w_fit().items_center();
        let mut before = 0;
        for step in self.steps {
            if before > 0 {
                e = e.child(connectors(before, step.len(), k));
            }
            before = step.len();
            e = e.child(col().gap(NODE_GAP).children(step.into_iter().map(|content| {
                let node = row().role("listitem").px(12.0).py(8.0).radius(6.0).fill(k.base);
                ringed(node, 1.0, k.line, SHADOW_SM).child(content)
            })));
        }
        e
    }
}

const NODE_GAP: f32 = 16.0;
const ARROW: &str = "M56 2.5Q56 1 57.5 1 59.5 2 61.8 4.2 62.5 5 61.8 5.8 59.5 8 57.5 9 56 9 56 7.5Z";

/// The lines from `from` stacked nodes to `to` stacked nodes, for nodes of equal height.
fn connectors(from: usize, to: usize, k: &Theme) -> El {
    let ink = k.text_placeholder;
    el().w(64.0).self_stretch().a11y_hidden().shape_with(move |[_, h], _| {
        let at = |i: usize, n: usize| {
            let node = (h - NODE_GAP * (from.max(to) - 1) as f32) / from.max(to) as f32;
            h / 2.0 + (i as f32 - (n - 1) as f32 / 2.0) * (node + NODE_GAP)
        };
        let mut shape = Shape::new();
        for a in 0..from {
            for b in 0..to {
                let (y0, y1) = (at(a, from), at(b, to));
                let points = if y0 == y1 {
                    vec![[0.0, y0], [56.0, y0]]
                } else {
                    vec![[0.0, y0], [28.0, y0], [28.0, y1], [56.0, y1]]
                };
                shape = shape.stroke(points, 2.0, ink);
            }
        }
        for b in 0..to {
            let y = at(b, to) - 5.0;
            shape = shape.fill_svg(&shift(ARROW, y), ink);
        }
        shape
    })
}

/// The path moved down by `dy`. The path must hold only absolute commands.
fn shift(path: &str, dy: f32) -> String {
    let mut out = String::with_capacity(path.len() * 2);
    let mut odd = false;
    for word in path.split_inclusive([' ', 'M', 'Q', 'Z']) {
        let (number, end) = word.split_at(word.len() - 1);
        if !number.is_empty() {
            let value: f32 = number.parse().unwrap_or(0.0);
            out.push_str(&(if odd { value + dy } else { value }).to_string());
            odd = !odd;
        }
        out.push_str(end);
    }
    out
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
