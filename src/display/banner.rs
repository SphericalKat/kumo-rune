use rune::{
    Color, Cursor, Curve, El, IconSource, IntoPressHandler, Link as TextLink, LinkPaint, Shadow, Span, TxHandler, col,
    el, oklch, row,
};

use crate::Theme;
use crate::base::{EASE, FAST, SHADOW_XS, Size, fade, glyph, oklab_gradient, ringed, say, still, toward};
use crate::type_::{BASE, SM, XS, weight};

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
            BannerVariant::Default => k.info,
            BannerVariant::Alert => k.warning,
            BannerVariant::Error => k.danger,
            BannerVariant::Secondary => oklch(0.371, 0.0, 0.0),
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
                stack = stack.child(say(title, weight(BASE, 500.0).lh(19.25), ink).wrap());
            }
            if let Some(description) = description {
                stack = stack.child(say(description, small, ink).wrap());
            }
            if let Some(e) = description_el {
                stack = stack.child(e);
            }
            stack
        };
        let body = if inline_link {
            body.offset(0.0, 0.0)
        } else if no_title {
            body.offset(0.0, 0.5)
        } else {
            body
        };
        content = content.child(body);
        if let Some(group) = action_group {
            let group = if no_title { group.offset(0.0, 0.5) } else { group };
            content = content.child(group);
        }
        root.child(content)
    }
}
