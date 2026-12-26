use std::rc::Rc;

use rune::{Color, Cursor, Curve, El, IconSource, IntoPressHandler, TxHandler, row};

use super::browser_focus;
use crate::Theme;
use crate::base::{EASE, FAST, PRESS_DOWN, PRESS_UP, Size, glyph, press_ink_feel, say};
use crate::type_::{BASE, SM, weight};
use crate::{Ui, icons};

enum Label {
    Text(String),
    El(El),
}

enum Crumb {
    Link(Label, Option<IconSource>, Option<TxHandler>, Option<String>),
    Page(Label, Option<IconSource>),
    Loading(Option<IconSource>),
}

/// A trail of links that shows where a page sits in the app.
///
/// Build it from your app state on each frame, with the current page last.
///
/// ```
/// # use kumo_rune::{Breadcrumbs, Theme};
/// struct App { section: &'static str }
/// let app = App { section: "Breadcrumbs" };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Breadcrumbs::new()
///     .link("Home", |s: &mut App| s.section = "Home")
///     .link("Docs", |s: &mut App| s.section = "Docs")
///     .page(app.section)
///     .build(k, &mut layer);
/// ```
#[derive(Default)]
pub struct Breadcrumbs<'a> {
    items: Vec<Crumb>,
    small: bool,
    compact: Option<bool>,
    copy: Option<Copy<'a>>,
    aria_label: Option<String>,
}

struct Copy<'a> {
    ui: &'a Ui,
    key: String,
    text: String,
}

impl<'a> Breadcrumbs<'a> {
    /// An empty trail.
    pub fn new() -> Self {
        Self::default()
    }

    /// A link that runs `press`.
    pub fn link<M>(mut self, label: impl Into<String>, press: impl IntoPressHandler<M>) -> Self {
        self.items.push(Crumb::Link(Label::Text(label.into()), None, Some(press.into_tx_handler()), None));
        self
    }

    /// A link whose content is an element of your own.
    pub fn link_el<M>(mut self, content: El, press: impl IntoPressHandler<M>) -> Self {
        self.items.push(Crumb::Link(Label::El(content), None, Some(press.into_tx_handler()), None));
        self
    }

    /// A link that opens `url`.
    pub fn link_to(mut self, label: impl Into<String>, url: impl Into<String>) -> Self {
        self.items.push(Crumb::Link(Label::Text(label.into()), None, None, Some(url.into())));
        self
    }

    /// A link with content of your own that opens `url`.
    pub fn link_el_to(mut self, content: El, url: impl Into<String>) -> Self {
        self.items.push(Crumb::Link(Label::El(content), None, None, Some(url.into())));
        self
    }

    /// A link with an icon that runs `press`.
    pub fn icon_link<M>(
        mut self,
        icon: impl Into<IconSource>,
        label: impl Into<String>,
        press: impl IntoPressHandler<M>,
    ) -> Self {
        self.items.push(Crumb::Link(Label::Text(label.into()), Some(icon.into()), Some(press.into_tx_handler()), None));
        self
    }

    /// A link with an icon and content of your own that runs `press`.
    pub fn icon_link_el<M>(
        mut self,
        icon: impl Into<IconSource>,
        content: El,
        press: impl IntoPressHandler<M>,
    ) -> Self {
        self.items.push(Crumb::Link(Label::El(content), Some(icon.into()), Some(press.into_tx_handler()), None));
        self
    }

    /// A link with an icon that opens `url`.
    pub fn icon_link_to(
        mut self,
        icon: impl Into<IconSource>,
        label: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        self.items.push(Crumb::Link(Label::Text(label.into()), Some(icon.into()), None, Some(url.into())));
        self
    }

    /// A link with an icon and content of your own that opens `url`.
    pub fn icon_link_el_to(mut self, icon: impl Into<IconSource>, content: El, url: impl Into<String>) -> Self {
        self.items.push(Crumb::Link(Label::El(content), Some(icon.into()), None, Some(url.into())));
        self
    }

    /// The page you are on.
    pub fn page(mut self, label: impl Into<String>) -> Self {
        self.items.push(Crumb::Page(Label::Text(label.into()), None));
        self
    }

    /// The page you are on, with content of your own.
    pub fn page_el(mut self, content: El) -> Self {
        self.items.push(Crumb::Page(Label::El(content), None));
        self
    }

    /// The page you are on, with an icon before it.
    pub fn icon_page(mut self, icon: impl Into<IconSource>, label: impl Into<String>) -> Self {
        self.items.push(Crumb::Page(Label::Text(label.into()), Some(icon.into())));
        self
    }

    /// The page you are on, with an icon and content of your own.
    pub fn icon_page_el(mut self, icon: impl Into<IconSource>, content: El) -> Self {
        self.items.push(Crumb::Page(Label::El(content), Some(icon.into())));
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

    /// Shows only the last two crumbs after "...". By default Kumo does this in windows narrower than 640 points.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = Some(compact);
        self
    }

    /// Adds a button that copies `text`. It shows while the pointer is over the crumbs.
    pub fn copies(mut self, ui: &'a Ui, key: impl Into<String>, text: impl Into<String>) -> Self {
        self.copy = Some(Copy { ui, key: key.into(), text: text.into() });
        self
    }

    /// The accessible name of the trail, instead of `Words::breadcrumbs_label`.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Builds the trail. A copy button's tooltip goes into `layer`.
    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let (h, gap, font) = if self.small { (40.0, 2.0, SM) } else { (48.0, 4.0, BASE) };
        let label = self.aria_label.unwrap_or_else(|| k.words.breadcrumbs_label.to_owned());
        let mut e = row()
            .role("navigation")
            .label(label)
            .grow(1.0)
            .min_w(0.0)
            .h(h)
            .mr(16.0)
            .items_center()
            .gap(gap)
            .clip_x()
            .hover_group_pointer();
        let mut items = self.items;
        let auto_compact = rune::memo::window_width().unwrap_or(1088.0) < 640.0;
        let mut first = true;
        if self.compact.unwrap_or(auto_compact) && items.len() > 2 {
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
                Crumb::Link(label, icon, press, url) => {
                    let halo = k.focus_outline_halo;
                    let mut link = row()
                        .items_center()
                        .gap(4.0)
                        .radius(2.0)
                        .focus_ring(2.0, 0.0, browser_focus(k))
                        .role("link")
                        .focusable(true)
                        .press_on_return()
                        .cursor(Cursor::Pointer)
                        .children(icon.map(|i| glyph(i, 16.0, k.text_subtle)))
                        .child(
                            rune::el()
                                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                                .radius(2.0)
                                .focus_ring(1.0, 2.0, halo)
                                .inert(),
                        );
                    if let Some(url) = url {
                        link = link.href(url);
                        if let Some(press) = press {
                            link = link.chain_on_press(press);
                        }
                    } else if let Some(press) = press {
                        link = link.on_press(press);
                    }
                    let link = press_ink_feel(link, k);
                    match label {
                        Label::Text(label) => {
                            link.label(label.clone()).child(say(label, font, k.text_subtle).a11y_hidden())
                        }
                        Label::El(content) => link.child(content),
                    }
                }
                Crumb::Page(label, icon) => {
                    let content = match label {
                        Label::Text(label) => say(label, weight(font, 500.0), k.text_default).truncate().shrink(),
                        Label::El(content) => content,
                    };
                    row()
                        .items_center()
                        .gap(4.0)
                        .max_w_full()
                        .shrink()
                        .children(icon.map(|i| glyph(i, 16.0, k.text_default)))
                        .child(content)
                        .current(rune::Current::Page)
                }
                Crumb::Loading(icon) => row()
                    .w(125.0)
                    .shrink()
                    .items_center()
                    .gap(4.0)
                    .children(icon.map(|i| glyph(i, 16.0, k.text_default)))
                    .child(crate::SkeletonLine::new().key("breadcrumbs-loading").build(k)),
            });
        }
        if let Some(Copy { ui, key, text }) = self.copy {
            let (icon, ink) =
                if ui.is_copied(&key) { (&icons::CHECK_BOLD, k.text_success) } else { (&icons::COPY, k.text_default) };
            let motion = Curve::tween_proportional(FAST, EASE);
            let face = row()
                .key(format!("{key}-face"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(6.0)
                .center()
                .fill(Color::TRANSPARENT)
                .hover_fill(k.tint)
                .group_press()
                .press_fill(k.interact)
                .press_scale(0.94)
                .press_motion(PRESS_DOWN, PRESS_UP)
                .focus_ring_for(key.clone(), 2.0, 0.0, k.brand)
                .group_opacity(0.0, 1.0)
                .group_motion(motion, motion)
                .child(glyph(icon, 12.0, ink));
            let trigger = row()
                .key(key.clone())
                .role("button")
                .label(k.words.breadcrumbs_copy)
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Default)
                .press_group()
                .w(26.0)
                .h(26.0)
                .radius(6.0)
                .on_press(TxHandler::from_erased({
                    let (lens, key, text) = (Rc::clone(&ui.lens), key.clone(), text.clone());
                    move |s, tx| lens(s).copy_for(&key, &text, 2.0, tx)
                }))
                .child(face);
            let tip = format!("{key}-tip");
            e = e.child(crate::Tooltip::new(ui, tip, k.words.breadcrumbs_copy_tooltip).build(trigger, k, layer));
        }
        e
    }
}
