use rune::{
    Color, Cursor, Curve, El, IconSource, IntoPressHandler, Link as TextLink, LinkPaint, Shadow, Span, TxHandler, col,
    el, row,
};

use crate::Theme;
use crate::base::{
    EASE, FAST, SHADOW_XS, Size, fade, glyph, oklab_gradient, press_emphasis_wash, press_surface, ringed, say, still,
    toward,
};
use crate::popup::Tooltip;
use crate::type_::{BASE, SM, XS, weight};
use crate::ui::Ui;

use super::{Link, underline};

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

/// The outline of a [`BannerAction`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ActionShape {
    #[default]
    Base,
    Square,
    Circle,
}

/// A banner call to action in the banner's accent colour. With [`BannerAction::href`] it is a link.
///
/// The action keeps nothing between frames; build it from your app state and pass it to [`Banner::cta`].
///
/// ```
/// # use kumo_rune::{Banner, BannerAction, Theme};
/// struct App { done: bool }
/// # let app = App { done: false };
/// let k = Theme::light();
/// let _ = Banner::new("Update available")
///     .description("Restart to apply it.")
///     .cta(BannerAction::new("Restart").on_press(|s: &mut App| s.done = true))
///     .cta(BannerAction::new("Later").secondary())
///     .build(k);
/// # let _ = app.done;
/// ```
pub struct BannerAction {
    label: String,
    content: Option<El>,
    icon: Option<IconSource>,
    variant: BannerActionVariant,
    shape: ActionShape,
    icon_only: bool,
    url: Option<String>,
    press: Option<TxHandler>,
    disabled: bool,
    title: Option<String>,
    key: Option<String>,
}

impl BannerAction {
    /// An action with a label.
    pub fn new(label: impl Into<String>) -> BannerAction {
        BannerAction {
            label: label.into(),
            content: None,
            icon: None,
            variant: BannerActionVariant::Primary,
            shape: ActionShape::Base,
            icon_only: false,
            url: None,
            press: None,
            disabled: false,
            title: None,
            key: None,
        }
    }

    /// An action that shows only `icon`. Screen readers read `label`.
    pub fn icon_only(icon: impl Into<IconSource>, label: impl Into<String>) -> BannerAction {
        BannerAction { icon: Some(icon.into()), icon_only: true, ..BannerAction::new(label) }
    }

    /// Replaces the label with content of your own.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The visual style of the action.
    pub fn variant(mut self, variant: BannerActionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// A transparent action with an outline in the banner's accent.
    pub fn secondary(self) -> Self {
        self.variant(BannerActionVariant::Secondary)
    }

    /// A text-only action in the banner's accent.
    pub fn ghost(self) -> Self {
        self.variant(BannerActionVariant::Ghost)
    }

    /// A square action for an icon alone.
    pub fn square(mut self) -> Self {
        self.shape = ActionShape::Square;
        self
    }

    /// A round action for an icon alone.
    pub fn circle(mut self) -> Self {
        self.shape = ActionShape::Circle;
        self
    }

    /// Renders the action as a link to `url`.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Runs `press` on a press or the Return key.
    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        self.press = Some(press.into_tx_handler());
        self
    }

    /// Stops presses and dims the action. With [`BannerAction::title`] it stays focusable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A tooltip shown on hover and keyboard focus, with [`Banner::build_with`].
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A stable name for this action, for tracing and tests.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    fn build(
        self,
        banner: BannerVariant,
        size: Size,
        ink: Color,
        k: &Theme,
        tip: Option<(&Ui, String)>,
        layer: &mut Vec<El>,
    ) -> El {
        let accent = match banner {
            BannerVariant::Default => k.info,
            BannerVariant::Alert => k.warning,
            BannerVariant::Error => k.danger,
            BannerVariant::Secondary => k.banner_secondary,
        };
        let (ring, hover_bg) = match banner {
            BannerVariant::Secondary => (fade(k.focus, 0.2), fade(k.contrast, 0.1)),
            _ => (fade(accent, 0.5), fade(accent, 0.1)),
        };
        let (h, pad, lead, radius) = match size {
            Size::Xs => (20.0, 6.0, 4.0, 4.0),
            _ => (26.0, 8.0, 6.0, 6.0),
        };
        let compact_shape = self.shape != ActionShape::Base;
        let (w, h, radius) = if compact_shape {
            let side = if size == Size::Xs { 14.0 } else { h };
            let radius = if self.shape == ActionShape::Circle { side / 2.0 } else { radius };
            (side, side, radius)
        } else {
            (0.0, h, radius)
        };
        let font = weight(XS, 500.0);
        let emphasis = self.variant == BannerActionVariant::Primary;
        let action_ink = if emphasis {
            match banner {
                BannerVariant::Default => k.text_on_info,
                BannerVariant::Alert => k.text_on_warning,
                BannerVariant::Error => k.text_on_danger,
                BannerVariant::Secondary => k.text_on_banner_secondary,
            }
        } else {
            ink
        };
        let has_label = self.content.is_some() || (!self.label.is_empty() && !self.icon_only && !compact_shape);
        let has_icon = self.icon.is_some();
        let (pl, pr) = if has_label && has_icon { (lead, pad) } else { (pad, pad) };
        let mut e = row().items_center().justify_center().gap(4.0).h(h).corners([radius; 4]).cursor(if self.disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        });
        e = if compact_shape { e.w(w) } else { e.pl(pl).pr(pr) };
        let motion = Curve::tween_proportional(FAST, EASE);
        let focus_ink = match self.variant {
            BannerActionVariant::Primary => toward(accent, 0.0, 0.1),
            _ => k.brand,
        };
        e = match self.variant {
            BannerActionVariant::Primary => {
                let bg = toward(accent, 1.0, 0.3);
                let start = toward(accent, 1.0, 0.15);
                let lit = Shadow { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: bg, inset: true };
                let e = ringed(oklab_gradient(e.fill(bg), start, accent), 1.0, focus_ink, SHADOW_XS).box_shadow(lit);
                let hovered = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners([radius; 4]);
                let hovered = oklab_gradient(hovered.fill(accent), bg, accent);
                let e = e.hover_group_pointer().child(hovered.group_opacity(0.0, 1.0).inert());
                if self.disabled { e } else { e.press_group().child(press_emphasis_wash(accent, [radius; 4])) }
            }
            BannerActionVariant::Secondary => ringed(e.fill(Color::TRANSPARENT), 1.0, ring, SHADOW_XS)
                .hover_fill(hover_bg)
                .hover_motion(motion, motion),
            BannerActionVariant::Ghost => e.fill(Color::TRANSPARENT).hover_fill(hover_bg),
        };
        if !self.disabled {
            e = match self.variant {
                BannerActionVariant::Primary => e,
                BannerActionVariant::Secondary | BannerActionVariant::Ghost => {
                    let press_bg = match banner {
                        BannerVariant::Secondary => fade(k.contrast, 0.18),
                        _ => fade(accent, 0.22),
                    };
                    press_surface(e, press_bg, false)
                }
            };
        }
        if has_icon && let Some(icon) = self.icon {
            e = e.child(glyph(icon, font.size, action_ink));
        }
        if has_label {
            e = e.child(self.content.unwrap_or_else(|| say(self.label.clone(), font, action_ink).a11y_hidden()));
        }
        let e = still(e).focus_ring(2.0, 0.0, focus_ink);
        let has_title = self.title.as_deref().is_some_and(|t| !t.is_empty());
        let name = if self.label.is_empty() && has_title {
            self.title.clone().unwrap_or_default()
        } else {
            self.label.clone()
        };
        let title = self.title.clone();
        let mut e = e.label(name);
        if self.disabled {
            e = e.layer_opacity(0.5).cursor(Cursor::NotAllowed);
            if has_title {
                e = e.role("button").focusable(true).aria_disabled(true);
                if let Some(title) = title.clone() {
                    e = e.description(title);
                }
            }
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
        match (tip, self.title.filter(|t| !t.is_empty())) {
            (Some((ui, key)), Some(title)) => Tooltip::new(ui, key, title).build(e, k, layer),
            _ => e,
        }
    }
}

enum BannerItem {
    Raw(El),
    Cta(BannerAction),
}

/// A message across the width of its parent.
///
/// ```
/// # use kumo_rune::{Banner, Theme};
/// let k = Theme::light();
/// let _ = Banner::new("Saved").build(k);
/// ```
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
    /// A banner with a title.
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

    /// Secondary text under the title.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Custom content under the title.
    pub fn description_el(mut self, e: El) -> Self {
        self.description_el = Some(e);
        self
    }

    /// The visual style of the banner.
    pub fn variant(mut self, variant: BannerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// `Sm` is the compact banner for dialogs. The default is `Base`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// An icon before the text.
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

    /// Builds the banner. A [`BannerAction::title`] tooltip needs [`Banner::build_with`].
    pub fn build(self, k: &Theme) -> El {
        self.build_inner(None, &mut Vec::new(), k)
    }

    /// Builds the banner with action tooltips keyed in the window for `ui`.
    pub fn build_with(self, ui: &Ui, layer: &mut Vec<El>, k: &Theme) -> El {
        self.build_inner(Some(ui), layer, k)
    }

    fn build_inner(self, ui: Option<&Ui>, layer: &mut Vec<El>, k: &Theme) -> El {
        let compact = self.size == Size::Sm;
        let small = SM.lh(17.875);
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
            .enumerate()
            .map(|(i, item)| match item {
                BannerItem::Raw(e) => e,
                BannerItem::Cta(a) => {
                    let key = a.key.clone().unwrap_or_else(|| format!("banner-action-{i}"));
                    a.build(variant, if compact { Size::Xs } else { Size::Sm }, ink, k, ui.map(|ui| (ui, key)), layer)
                }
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
                let mut el_text = say(text, small, ink).wrap();
                if start < end {
                    el_text = el_text
                        .spans(vec![Span::new(start, end).color(k.text_link)])
                        .text_decoration(underline(start..end, small.size).color(fade(k.text_link, k.link_line)));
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
                    inner = inner.child(say(title, weight(small, 500.0), ink).shrink());
                }
                if let Some(description) = description {
                    inner = inner.child(say(description, small, ink).wrap().shrink());
                }
                if let Some(e) = description_el {
                    inner = inner.child(e);
                }
                inner
            }
        } else {
            let mut stack = col().shrink().gap(2.0);
            if let Some(title) = title {
                stack = stack.child(say(title, weight(BASE, 500.0).lh(19.25), ink).wrap().copy_breaks(2, 2));
            }
            if let Some(description) = description {
                stack = stack.child(say(description, small, ink).wrap().copy_breaks(2, 2));
            }
            if let Some(e) = description_el {
                stack = stack.child(e);
            }
            stack
        };
        content = content.child(body);
        if let Some(group) = action_group {
            content = content.child(group);
        }
        root.child(content)
    }
}
