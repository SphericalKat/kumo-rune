use std::rc::Rc;

use rune::{Color, Cursor, Curve, El, IconSource, IntoPressHandler, TxHandler, row};

use crate::Theme;
use crate::base::{EASE, FAST, Size, glyph, say};
use crate::type_::{BASE, SM, weight};
use crate::{Ui, icons};

use super::browser_focus;

enum Crumb {
    Link(String, Option<IconSource>, TxHandler),
    Page(String, Option<IconSource>),
    Loading(Option<IconSource>),
}

/// Where a page sits in the app.
#[derive(Default)]
pub struct Breadcrumbs<'a> {
    items: Vec<Crumb>,
    small: bool,
    compact: bool,
    copy: Option<Copy<'a>>,
}

struct Copy<'a> {
    ui: &'a Ui,
    key: String,
    text: String,
}

impl<'a> Breadcrumbs<'a> {
    pub fn new() -> Self {
        Self::default()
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
    pub fn copies(mut self, ui: &'a Ui, key: impl Into<String>, text: impl Into<String>) -> Self {
        self.copy = Some(Copy { ui, key: key.into(), text: text.into() });
        self
    }

    /// Builds the trail. A copy button's tooltip goes into `layer`.
    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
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
                    let (lens, key, text) = (Rc::clone(&ui.lens), key.clone(), text.clone());
                    move |s, tx| lens(s).copy_for(&key, &text, 2.0, tx)
                }))
                .child(face);
            let tip = format!("{key}-tip");
            e = e.child(crate::Tooltip::new(ui, tip, "Click to copy").build(trigger, k, layer));
        }
        e
    }
}
