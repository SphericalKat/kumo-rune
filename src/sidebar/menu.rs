//! The groups, menus, badges and sliding views of a sidebar.

use std::f32::consts::FRAC_PI_2;

use rune::live::Property;
use rune::{
    Anim, AnimExt, BoolHandler, Color, Cursor, Curve, El, IconSource, IntoPressHandler, Live, Side, TextStyle,
    TxHandler, col, el, row,
};

use super::{SIDEBAR_EASE, SidebarContext};
use crate::base::{EASE, On, Wire, glyph, landed, on, press_overlay_feel, recolor, say, wired};
use crate::type_::{SM, weight};
use crate::{Theme, Ui, icons};

#[derive(Clone, Copy)]
struct MenuActive;

fn is_active(e: &El) -> bool {
    e.cold.rare_get().is_some_and(|r| r.data.iter().any(|d| d.is::<MenuActive>()))
}

fn has_active(e: &El) -> bool {
    is_active(e) || e.children.iter().any(has_active)
}

#[derive(Clone)]
struct GroupLabelText(String);

struct SidebarGroupTag;

fn collapsed(ctx: &SidebarContext) -> bool {
    !ctx.is_mobile() && ctx.is_collapsed()
}

fn side_motion(ctx: &SidebarContext) -> Anim {
    Curve::tween_proportional(ctx.animation(), SIDEBAR_EASE)
}

fn focus_ink(ctx: &SidebarContext, key: String) -> Live<f32> {
    ctx.state.focus_inks.borrow_mut().entry(key).or_insert_with(|| Live::new(0.0)).clone()
}

fn item_wrap(ctx: &SidebarContext, item_id: Option<String>, collapsed: bool, button: El) -> El {
    let mut item = col().w_full().min_w(0.0).role("listitem").child(button);
    if let Some(id) = item_id {
        item = item.key(ctx.item_key(&id));
    }
    if collapsed {
        item = item.clip_rounded(0.0);
    }
    item
}

/// A group of menu items with an optional label.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarGroup {
    children: Vec<El>,
}

impl SidebarGroup {
    pub fn new(_ctx: &SidebarContext) -> SidebarGroup {
        SidebarGroup { children: Vec::new() }
    }

    /// Adds one child after the existing ones.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds each child after the existing ones, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Draws the children in a column with a one point gap.
    pub fn build(self, _k: &Theme) -> El {
        col().w_full().min_w(0.0).gap(1.0).data(SidebarGroupTag).children(self.children)
    }
}

/// The heading of a group. It folds to a divider between groups while the sidebar is collapsed.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarGroupLabel<'a> {
    ctx: &'a SidebarContext,
    label: String,
}

impl<'a> SidebarGroupLabel<'a> {
    /// A group heading with the given text.
    pub fn new(ctx: &'a SidebarContext, label: impl Into<String>) -> SidebarGroupLabel<'a> {
        SidebarGroupLabel { ctx, label: label.into() }
    }

    /// Draws the heading, or a one point divider between groups while the desktop sidebar is collapsed. The
    /// first label gets 8 points of top margin and the others 16.
    pub fn build(self, k: &Theme) -> El {
        build_group_label(self.ctx, k, self.label, false)
    }
}

fn build_group_label(ctx: &SidebarContext, k: &Theme, label_text: String, first: bool) -> El {
    let mobile = ctx.is_mobile();
    let shown = mobile || !ctx.is_collapsed();
    let line_on = !first && !mobile && ctx.is_collapsed();
    let text_h = SM.line_px();
    let top = if first { 8.0 } else { 16.0 };
    let content_h = top + text_h + 8.0;
    let expanded_total = 1.0 + content_h;
    let collapsed_total = if first { 1.0 } else { 25.0 };
    let margin_off = if first { 0.0 } else { 12.0 };
    let motion: Anim = if mobile { Anim::INSTANT } else { side_motion(ctx) };
    let outer_h = if shown { expanded_total } else { collapsed_total };
    let clip_h = if shown { content_h } else { 0.0 };
    let offset_y = if shown { 0.0 } else { margin_off };
    let line_opacity = if line_on { 1.0 } else { 0.0 };
    let font = weight(SM, 500.0);

    let inner = row()
        .key(ctx.keyed(&format!("group-label-inner-{label_text}")))
        .w_full()
        .px(12.0)
        .pt(top)
        .pb(8.0)
        .child(say(label_text.clone(), font, k.text_subtle).truncate().shrink());
    let clip = col()
        .key(ctx.keyed(&format!("group-label-clip-{label_text}")))
        .w_full()
        .min_w(0.0)
        .clip_rounded(0.0)
        .frame_motion(Anim::INSTANT)
        .animated_changes()
        .instant_entrances()
        .animated_height(clip_h, motion)
        .child(landed(inner));
    let line = recolor(
        el().key(ctx.keyed(&format!("group-label-line-{label_text}"))).w_full().h(1.0).fill(k.line),
        Property::Fill,
        k.line,
        motion,
    )
    .opacity(line_opacity)
    .opacity_motion(motion)
    .frame_motion(Anim::INSTANT);
    let border_box = col()
        .key(ctx.keyed(&format!("group-label-box-{label_text}")))
        .w_full()
        .offset(0.0, offset_y)
        .offset_motion(motion)
        .frame_motion(Anim::INSTANT)
        .child(clip)
        .child(line);
    let label = col()
        .key(ctx.keyed(&format!("group-label-{label_text}")))
        .w_full()
        .min_w(0.0)
        .animated_changes()
        .instant_entrances()
        .animated_height(outer_h, motion)
        .child(border_box);
    if first { label } else { label.data(GroupLabelText(label_text)) }
}

/// Gives the label of the first group in a content list the first-group spacing, as Kumo's `:first-child` does.
pub(super) fn mark_first_group(children: &mut [El], ctx: &SidebarContext, k: &Theme) {
    let Some(first) = children.first_mut() else { return };
    if !first.cold.rare_get().is_some_and(|r| r.data.iter().any(|d| d.is::<SidebarGroupTag>())) {
        return;
    }
    replace_first_label(first, ctx, k);
}

fn replace_first_label(e: &mut El, ctx: &SidebarContext, k: &Theme) -> bool {
    let text = e
        .cold
        .rare_get()
        .and_then(|r| r.data.iter().find_map(|d| d.downcast_ref::<GroupLabelText>()))
        .map(|t| t.0.clone());
    if let Some(text) = text {
        *e = build_group_label(ctx, k, text, true);
        return true;
    }
    for child in &mut e.children {
        if replace_first_label(child, ctx, k) {
            return true;
        }
    }
    false
}

/// A list of menu items.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenu {
    children: Vec<El>,
}

impl SidebarMenu {
    pub fn new(_ctx: &SidebarContext) -> SidebarMenu {
        SidebarMenu { children: Vec::new() }
    }

    /// Adds one child after the existing ones.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds each child after the existing ones, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Draws the children in a column with a one point gap and the list role.
    pub fn build(self, _k: &Theme) -> El {
        col().w_full().min_w(0.0).gap(1.0).role("list").children(self.children)
    }
}

/// An explicit list item, for wrapping a collapsible section.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenuItem<'a> {
    ctx: &'a SidebarContext,
    item_id: Option<String>,
    children: Vec<El>,
}

impl<'a> SidebarMenuItem<'a> {
    pub fn new(ctx: &'a SidebarContext) -> SidebarMenuItem<'a> {
        SidebarMenuItem { ctx, item_id: None, children: Vec::new() }
    }

    /// Lets `SidebarState::scroll_to_item` find this row.
    pub fn item_id(mut self, id: impl Into<String>) -> Self {
        self.item_id = Some(id.into());
        self
    }

    /// Adds one child after the existing ones.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds each child after the existing ones, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Draws the children in a list item and clips them while the desktop sidebar is collapsed.
    pub fn build(self, _k: &Theme) -> El {
        let ctx = self.ctx;
        let mut item = col().w_full().min_w(0.0).role("listitem").children(self.children);
        if let Some(id) = self.item_id {
            item = item.key(ctx.item_key(&id));
        }
        if collapsed(ctx) {
            item = item.clip_rounded(0.0);
        }
        item
    }
}

/// A primary menu button, with an icon, an active state and an optional link.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenuButton<'a> {
    ctx: &'a SidebarContext,
    label: String,
    icon: Option<IconSource>,
    active: bool,
    size: crate::Size,
    href: Option<String>,
    tooltip: Option<String>,
    item_id: Option<String>,
    press: Option<TxHandler>,
    children: Vec<El>,
    chevron: Option<bool>,
    wire: Vec<Wire>,
}

impl<'a> SidebarMenuButton<'a> {
    /// A base-size button with the given label. It starts inactive, without an icon, link or tooltip.
    pub fn new(ctx: &'a SidebarContext, label: impl Into<String>) -> SidebarMenuButton<'a> {
        SidebarMenuButton {
            ctx,
            label: label.into(),
            icon: None,
            active: false,
            size: crate::Size::Base,
            href: None,
            tooltip: None,
            item_id: None,
            press: None,
            children: Vec::new(),
            chevron: None,
            wire: Vec::new(),
        }
    }

    /// The icon before the label. It draws at 16 points in the base row and 14 points in the compact row.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Gives the button its tint fill to mark the current page.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// `Size::Xs` and `Size::Sm` give the compact row: 28 points tall with 8 points of side padding. Other sizes
    /// give the base row: 34 points tall with 12 points of side padding.
    pub fn size(mut self, size: crate::Size) -> Self {
        self.size = size;
        self
    }

    /// Opens `url` when pressed, and reads as a link.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.href = Some(url.into());
        self
    }

    /// Shows this text in a tooltip while the sidebar is collapsed and not peekable.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Lets `SidebarState::scroll_to_item` find this row.
    pub fn item_id(mut self, id: impl Into<String>) -> Self {
        self.item_id = Some(id.into());
        self
    }

    /// Runs when the button is pressed. If the button also triggers a collapsible section, the section toggle
    /// runs after it.
    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.press = Some(handler.into_tx_handler());
        self
    }

    /// A child after the label, such as a badge or chevron.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds the rotating chevron for a collapsible trigger.
    pub fn chevron(mut self, open: bool) -> Self {
        self.chevron = Some(open);
        self
    }

    /// Changes the finished button: a margin, a ring, a handler the builder doesn't offer.
    pub fn with(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
        self.wire.push(Box::new(f));
        self
    }

    /// Draws the button inside a list item. This form ignores `tooltip`; use `build_with` to show it.
    pub fn build(self, k: &Theme) -> El {
        let ctx = self.ctx;
        let item_id = self.item_id.clone();
        let collapsed = collapsed(ctx);
        let button = self.make_button(k, None, None, None);
        item_wrap(ctx, item_id, collapsed, button)
    }

    /// Like [`Self::build`], with the tooltip layer available for the collapsed tooltip.
    pub fn build_with(self, k: &Theme, ui: &Ui, layer: &mut Vec<El>) -> El {
        let ctx = self.ctx;
        let item_id = self.item_id.clone();
        let label = self.label.clone();
        let tooltip = self.tooltip.clone();
        let collapsed = collapsed(ctx);
        let button = self.make_button(k, None, None, None);
        let button = match tooltip {
            Some(text) => {
                let show = collapsed && !ctx.peekable();
                let key = ctx.keyed(&format!("menu-tip-{label}"));
                crate::Tooltip::new(ui, key, text)
                    .group(ctx.keyed("menu-tips"))
                    .side(Side::Right)
                    .disabled(!show)
                    .build(button, k, layer)
            }
            None => button,
        };
        item_wrap(ctx, item_id, collapsed, button)
    }

    pub(crate) fn build_trigger(self, k: &Theme, expanded: bool, controls: String, extra_press: TxHandler) -> El {
        self.make_button(k, Some(expanded), Some(controls), Some(extra_press))
    }

    fn make_button(
        mut self,
        k: &Theme,
        expanded: Option<bool>,
        controls: Option<String>,
        extra_press: Option<TxHandler>,
    ) -> El {
        let ctx = self.ctx;
        let small = matches!(self.size, crate::Size::Xs | crate::Size::Sm);
        let ink = k.text_default;
        let font = if small { SM } else { weight(SM, 500.0) };
        let icon_size = if small { 14.0 } else { 16.0 };
        let active = self.active;
        let active_child = self.children.iter().any(has_active);
        let rest = if active && !active_child { k.tint } else { Color::TRANSPARENT };
        let shift = if ctx.is_collapsed() { -3.0 } else { 0.0 };
        let shift_motion: Anim = Curve::tween_proportional(ctx.animation(), EASE);
        let label = self.label.clone();
        let button_key = ctx.keyed(&format!("menu-button-{label}"));
        let hover_key = ctx.keyed(&format!("menu-hover-{label}"));
        let color_curve: Anim = Curve::tween_proportional(ctx.animation(), EASE);
        let focus_live = focus_ink(ctx, format!("{button_key}-focus"));

        let mut extras = std::mem::take(&mut self.children);
        if let Some(open) = self.chevron {
            extras.push(
                SidebarMenuChevron::new(ctx, open)
                    .color_motion(color_curve)
                    .named(&label)
                    .hover_with(hover_key.clone())
                    .focus_with(button_key.clone())
                    .build(k),
            );
        }
        let mut content = row()
            .key(ctx.keyed(&format!("menu-content-{label}")))
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .items_center()
            .gap(12.0)
            .offset(shift, 0.0)
            .offset_motion(shift_motion)
            .animated_changes()
            .instant_entrances();
        if let Some(icon) = self.icon.take() {
            let base = recolor(
                glyph(icon.clone(), icon_size, ink).frame_motion(Anim::INSTANT),
                Property::TextColor,
                ink,
                color_curve,
            );
            let strong = recolor(
                glyph(icon, icon_size, k.text_strong).absolute(0.0, 0.0).frame_motion(Anim::INSTANT),
                Property::TextColor,
                k.text_strong,
                color_curve,
            )
            .live_opacity(focus_live.clone().smooth_with(color_curve));
            content = content.child(
                el().key(ctx.keyed(&format!("menu-icon-{label}")))
                    .shrink_by(0.0)
                    .opacity(0.4)
                    .child(base)
                    .child(strong),
            );
        }
        let label_base = recolor(
            say(self.label.clone(), font, ink).truncate().frame_motion(Anim::INSTANT),
            Property::TextColor,
            ink,
            color_curve,
        );
        let label_strong = recolor(
            say(self.label.clone(), font, k.text_strong)
                .truncate()
                .absolute(0.0, 0.0)
                .w_full()
                .frame_motion(Anim::INSTANT),
            Property::TextColor,
            k.text_strong,
            color_curve,
        )
        .live_opacity(focus_live.clone().smooth_with(color_curve))
        .a11y_hidden();
        content = content.child(landed(
            row()
                .key(ctx.keyed(&format!("menu-label-{label}")))
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .items_center()
                .gap(8.0)
                .clip_rounded(0.0)
                .child(el().shrink().min_w(0.0).child(label_base).child(label_strong))
                .children(extras),
        ));

        let mut button = press_overlay_feel(
            row()
                .key(button_key)
                .w_full()
                .min_w(0.0)
                .items_center()
                .gap(10.0)
                .radius(8.0)
                .min_h(if small { 28.0 } else { 34.0 })
                .px(if small { 8.0 } else { 12.0 })
                .py(0.0)
                .fill(rest)
                .hover_fill(k.tint)
                .focus_fill(k.tint)
                .hover_group_pointer()
                .no_focus_ring()
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .unselectable()
                .role(if self.href.is_some() { "link" } else { "button" })
                .child(content)
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .hover_group_shared(hover_key)
                        .paint_order(1)
                        .a11y_hidden(),
                ),
            k.interact,
        );
        if let Some(url) = self.href.take() {
            button = button.href(url);
        }
        if let Some(open) = expanded {
            button = button.expanded(open);
        }
        if let Some(key) = controls {
            button = button.controls(key);
        }
        let focus_set = focus_live.clone();
        button = button.on_focus_change_any(move |focused, tx| {
            let target = if focused && tx.focus_visible() { 1.0 } else { 0.0 };
            if focus_set.get() != target {
                focus_set.set(target);
                tx.animated();
            }
            tx.live_only();
        });
        let press = match (self.press.take(), extra_press) {
            (Some(first), Some(second)) => Some(TxHandler::from_erased(move |mut s, tx| {
                first.call(s.reborrow(), tx);
                second.call(s, tx);
            })),
            (Some(first), None) => Some(first),
            (None, Some(second)) => Some(second),
            (None, None) => None,
        };
        if let Some(press) = press {
            button = button.on_press(press);
        }
        if active {
            button = button.data(MenuActive);
        }
        wired(button, self.wire)
    }
}

/// A badge inside a menu button. It hides while the sidebar is collapsed.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenuBadge<'a> {
    ctx: &'a SidebarContext,
    text: String,
}

impl<'a> SidebarMenuBadge<'a> {
    pub fn new(ctx: &'a SidebarContext, text: impl Into<String>) -> SidebarMenuBadge<'a> {
        SidebarMenuBadge { ctx, text: text.into() }
    }

    /// Draws an 11 point pill with a dashed hairline border and 6 points of side padding. It hides while the
    /// sidebar is collapsed.
    pub fn build(self, k: &Theme) -> El {
        let font = TextStyle { size: 11.0, weight: 500.0, ..SM }.lh(11.0);
        row()
            .key(self.ctx.keyed(&format!("menu-badge-{}", self.text)))
            .w_fit()
            .shrink_by(0.0)
            .items_center()
            .px(6.0)
            .py(2.0)
            .radius(8.5)
            .border(1.0, k.line)
            .border_dash(3.0, 2.0)
            .border_layout()
            .unselectable()
            .hidden(self.ctx.is_collapsed())
            .child(say(self.text, font, k.text_strong))
    }
}

/// An indented list of sub-items, with a vertical guide line.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenuSub {
    children: Vec<El>,
}

impl SidebarMenuSub {
    pub fn new(_ctx: &SidebarContext) -> SidebarMenuSub {
        SidebarMenuSub { children: Vec::new() }
    }

    /// Adds one child after the existing ones.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds each child after the existing ones, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Draws the children 28 points in from the left with a vertical hairline at 19 points, clipped to the sidebar.
    pub fn build(self, k: &Theme) -> El {
        col()
            .w_full()
            .min_w(0.0)
            .gap(1.0)
            .pl(28.0)
            .clip_rounded(0.0)
            .role("list")
            .child(
                el().pin(Some(19.0), Some(1.0), None, Some(1.0))
                    .w(1.0)
                    .fill(k.line)
                    .inert()
                    .a11y_hidden()
                    .paint_order(10),
            )
            .children(self.children)
    }
}

/// An explicit item inside a sub-menu.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenuSubItem {
    children: Vec<El>,
}

impl SidebarMenuSubItem {
    pub fn new(_ctx: &SidebarContext) -> SidebarMenuSubItem {
        SidebarMenuSubItem { children: Vec::new() }
    }

    /// Adds one child after the existing ones.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds each child after the existing ones, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, _k: &Theme) -> El {
        col().w_full().min_w(0.0).role("listitem").children(self.children)
    }
}

/// A button inside a sub-menu.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenuSubButton<'a> {
    ctx: &'a SidebarContext,
    label: String,
    active: bool,
    href: Option<String>,
    press: Option<TxHandler>,
    children: Vec<El>,
    chevron: Option<bool>,
    wire: Vec<Wire>,
}

impl<'a> SidebarMenuSubButton<'a> {
    pub fn new(ctx: &'a SidebarContext, label: impl Into<String>) -> SidebarMenuSubButton<'a> {
        SidebarMenuSubButton {
            ctx,
            label: label.into(),
            active: false,
            href: None,
            press: None,
            children: Vec::new(),
            chevron: None,
            wire: Vec::new(),
        }
    }

    /// Gives the button its tint fill to mark the current page.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Opens `url` when pressed, and reads as a link.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.href = Some(url.into());
        self
    }

    /// Runs when the button is pressed. If the button also triggers a collapsible section, the section toggle
    /// runs after it.
    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.press = Some(handler.into_tx_handler());
        self
    }

    /// Adds a child after the label, such as a badge or chevron.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds the rotating chevron for a collapsible trigger, pointing down when `open` is true.
    pub fn chevron(mut self, open: bool) -> Self {
        self.chevron = Some(open);
        self
    }

    /// Adds a function that rewrites the SidebarMenuSubButton element before it is drawn.
    pub fn with(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
        self.wire.push(Box::new(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let button = self.make_button(k, None, None, None);
        col().w_full().min_w(0.0).role("listitem").child(button)
    }

    pub(crate) fn build_trigger(self, k: &Theme, expanded: bool, controls: String, extra_press: TxHandler) -> El {
        self.make_button(k, Some(expanded), Some(controls), Some(extra_press))
    }

    fn make_button(
        mut self,
        k: &Theme,
        expanded: Option<bool>,
        controls: Option<String>,
        extra_press: Option<TxHandler>,
    ) -> El {
        let ctx = self.ctx;
        let font = weight(SM, 500.0);
        let ink = k.text_default;
        let rest = if self.active { k.tint } else { Color::TRANSPARENT };
        let label = self.label.clone();
        let button_key = ctx.keyed(&format!("sub-button-{label}"));
        let hover_key = ctx.keyed(&format!("sub-hover-{label}"));
        let color_curve: Anim = Curve::tween_proportional(0.15, EASE);
        let focus_live = focus_ink(ctx, format!("{button_key}-focus"));
        let mut extras = std::mem::take(&mut self.children);
        if let Some(open) = self.chevron {
            extras.push(
                SidebarMenuChevron::new(ctx, open)
                    .color_motion(color_curve)
                    .named(&label)
                    .hover_with(hover_key.clone())
                    .focus_with(button_key.clone())
                    .build(k),
            );
        }
        let label_base = recolor(
            say(self.label.clone(), font, ink).truncate().frame_motion(Anim::INSTANT),
            Property::TextColor,
            ink,
            color_curve,
        );
        let label_strong = recolor(
            say(self.label.clone(), font, k.text_strong)
                .truncate()
                .absolute(0.0, 0.0)
                .w_full()
                .frame_motion(Anim::INSTANT),
            Property::TextColor,
            k.text_strong,
            color_curve,
        )
        .live_opacity(focus_live.clone().smooth_with(color_curve))
        .a11y_hidden();
        let content = row()
            .key(ctx.keyed(&format!("sub-content-{label}")))
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .items_center()
            .gap(8.0)
            .clip_rounded(0.0)
            .animated_changes()
            .instant_entrances()
            .child(el().shrink().min_w(0.0).child(label_base).child(label_strong))
            .children(extras.into_iter().map(landed));
        let mut button = press_overlay_feel(
            row()
                .key(button_key)
                .w_full()
                .min_w(0.0)
                .min_h(34.0)
                .items_center()
                .gap(8.0)
                .px(12.0)
                .py(0.0)
                .radius(8.0)
                .fill(rest)
                .hover_fill(k.tint)
                .focus_fill(k.tint)
                .hover_group_pointer()
                .no_focus_ring()
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .unselectable()
                .role(if self.href.is_some() { "link" } else { "button" })
                .child(content)
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .hover_group_shared(hover_key)
                        .paint_order(1)
                        .a11y_hidden(),
                ),
            k.interact,
        );
        if let Some(url) = self.href.take() {
            button = button.href(url);
        }
        if let Some(open) = expanded {
            button = button.expanded(open);
        }
        if let Some(key) = controls {
            button = button.controls(key);
        }
        let focus_set = focus_live.clone();
        button = button.on_focus_change_any(move |focused, tx| {
            let target = if focused && tx.focus_visible() { 1.0 } else { 0.0 };
            if focus_set.get() != target {
                focus_set.set(target);
                tx.animated();
            }
            tx.live_only();
        });
        let press = match (self.press.take(), extra_press) {
            (Some(first), Some(second)) => Some(TxHandler::from_erased(move |mut s, tx| {
                first.call(s.reborrow(), tx);
                second.call(s, tx);
            })),
            (Some(first), None) => Some(first),
            (None, Some(second)) => Some(second),
            (None, None) => None,
        };
        if let Some(press) = press {
            button = button.on_press(press);
        }
        if self.active {
            button = button.data(MenuActive);
        }
        wired(button, self.wire)
    }
}

/// The chevron of a collapsible menu button. It rotates when open and brightens under the pointer.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenuChevron<'a> {
    ctx: &'a SidebarContext,
    open: bool,
    name: Option<String>,
    hover_key: Option<String>,
    focus_key: Option<String>,
    color_motion: Anim,
}

impl<'a> SidebarMenuChevron<'a> {
    pub fn new(ctx: &'a SidebarContext, open: bool) -> SidebarMenuChevron<'a> {
        let color_motion = Curve::tween_proportional(ctx.animation(), EASE);
        SidebarMenuChevron { ctx, open, name: None, hover_key: None, focus_key: None, color_motion }
    }

    /// The curve of the button's text colour, which the arrow follows. Main buttons take 250 ms, sub buttons 150 ms.
    pub(crate) fn color_motion(mut self, motion: Anim) -> Self {
        self.color_motion = motion;
        self
    }

    pub(crate) fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub(crate) fn hover_with(mut self, key: String) -> Self {
        self.hover_key = Some(key);
        self
    }

    pub(crate) fn focus_with(mut self, key: String) -> Self {
        self.focus_key = Some(key);
        self
    }

    /// Draws a 12 point caret that points down when `open` is true. It is hidden while the sidebar is collapsed,
    /// brightens on hover and takes the strong text colour on keyboard focus.
    pub fn build(self, k: &Theme) -> El {
        let curve: Anim = Curve::tween_proportional(0.2, EASE);
        let base = recolor(
            glyph(&icons::CARET_RIGHT_BOLD, 12.0, k.text_default).frame_motion(Anim::INSTANT),
            Property::TextColor,
            k.text_default,
            self.color_motion,
        );
        let mut icon = el().shrink_by(0.0).child(base);
        if let Some(key) = self.focus_key {
            let strong = recolor(
                glyph(&icons::CARET_RIGHT_BOLD, 12.0, k.text_strong).absolute(0.0, 0.0).frame_motion(Anim::INSTANT),
                Property::TextColor,
                k.text_strong,
                self.color_motion,
            )
            .live_opacity(focus_ink(self.ctx, format!("{key}-focus")).smooth_with(self.color_motion))
            .a11y_hidden();
            icon = icon.child(strong);
        }
        icon = icon
            .animated_changes()
            .instant_entrances()
            .rotate(if self.open { FRAC_PI_2 } else { 0.0 })
            .rotate_motion(curve)
            .group_opacity(0.4, 1.0)
            .group_motion(curve, curve);
        let mut wrap =
            row().grow(1.0).shrink_by(0.0).min_w(12.0).justify_end().items_center().hidden(self.ctx.is_collapsed());
        if let Some(key) = self.hover_key {
            wrap = wrap.hover_group_shared(key);
        }
        if let Some(name) = self.name {
            wrap = wrap.key(self.ctx.keyed(&format!("menu-chevron-{name}")));
            icon = icon.key(self.ctx.keyed(&format!("menu-chevron-icon-{name}")));
        }
        wrap.child(icon)
    }
}

/// A collapsible section inside a menu.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarMenuCollapsible<'a> {
    ctx: &'a SidebarContext,
    key: String,
    open: bool,
    trigger_menu: Option<SidebarMenuButton<'a>>,
    trigger_sub: Option<SidebarMenuSubButton<'a>>,
    content: Vec<El>,
    toggle: Option<On<bool>>,
    complete: Option<On<bool>>,
    auto_scroll: bool,
}

impl<'a> SidebarMenuCollapsible<'a> {
    /// `key` must be unique in the window.
    pub fn new(_ui: &'a Ui, ctx: &'a SidebarContext, key: impl Into<String>, open: bool) -> SidebarMenuCollapsible<'a> {
        SidebarMenuCollapsible {
            ctx,
            key: key.into(),
            open,
            trigger_menu: None,
            trigger_sub: None,
            content: Vec::new(),
            toggle: None,
            complete: None,
            auto_scroll: false,
        }
    }

    /// Sets the main menu button that toggles the section. It gets the expanded and controls attributes and a
    /// press handler. If you set a sub trigger too, this one wins.
    pub fn trigger(mut self, button: SidebarMenuButton<'a>) -> Self {
        self.trigger_menu = Some(button);
        self
    }

    /// Sets the sub-menu button that toggles the section instead of a main button.
    pub fn trigger_sub(mut self, button: SidebarMenuSubButton<'a>) -> Self {
        self.trigger_sub = Some(button);
        self
    }

    /// Adds one element to the collapsing panel.
    pub fn content(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }

    /// Adds each element to the collapsing panel, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.content.extend(children);
        self
    }

    /// Runs with the next open state when someone presses the trigger, or when keyboard focus opens or closes
    /// the section.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    /// Runs after the section finishes showing or hiding.
    pub fn on_open_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.complete = Some(on(f));
        self
    }

    /// Scrolls the sidebar so this section is visible after it opens.
    pub fn auto_scroll_on_open(mut self) -> Self {
        self.auto_scroll = true;
        self
    }

    /// Draws the trigger and the collapsing panel. The panel stays inert and hidden from assistive technology
    /// while closed. On desktop it hides whenever the sidebar is collapsed; on mobile it shows only while the
    /// sheet is open.
    pub fn build(self, k: &Theme) -> El {
        let ctx = self.ctx;
        let key = self.key;
        let is_open = self.open;
        let auto_scroll = self.auto_scroll;
        let mobile = ctx.is_mobile();
        let shown = is_open && if mobile { ctx.is_open() } else { !ctx.is_collapsed() };
        let motion = side_motion(ctx);
        let content_key = ctx.keyed(&format!("collapse-{key}-content"));
        let wrapper_key = ctx.keyed(&format!("collapse-{key}"));
        let viewport = ctx.viewport_key();

        let (access, on_toggle) = (ctx.access.clone(), self.toggle.clone());
        let toggle_handler = {
            let (access, on_toggle, key, auto_scroll) = (access.clone(), on_toggle.clone(), key.clone(), auto_scroll);
            TxHandler::from_erased(move |mut s, tx| {
                let next = !is_open;
                {
                    let st = access(s.reborrow());
                    st.keyboard_expanded.remove(&key);
                    if auto_scroll {
                        if next {
                            st.auto_scroll_pending.insert(key.clone());
                        } else {
                            st.auto_scroll_pending.remove(&key);
                        }
                    }
                }
                if let Some(cb) = &on_toggle {
                    cb(next).call(s, tx);
                }
            })
        };

        let trigger = if let Some(button) = self.trigger_menu {
            Some(button.build_trigger(k, is_open, content_key.clone(), toggle_handler.clone()))
        } else {
            self.trigger_sub.map(|button| button.build_trigger(k, is_open, content_key.clone(), toggle_handler))
        };
        let active_inside = trigger.as_ref().is_some_and(has_active) || self.content.iter().any(has_active);

        let complete_motion = motion.completion(if shown { 2 } else { 1 });
        let mut panel = col()
            .key(content_key.clone())
            .w_full()
            .min_w(0.0)
            .role("region")
            .animated_changes()
            .instant_entrances()
            .animated_height_auto(shown, complete_motion)
            .child(landed(ctx.fold_clip(content_key.clone(), shown, col().w_full().min_w(0.0).children(self.content))));
        let complete = self.complete;
        if complete.is_some() || auto_scroll {
            let (access, content_key, viewport, key) =
                (access.clone(), content_key.clone(), viewport.clone(), key.clone());
            panel = panel.on_anim_complete_handler(move |mut s, token, finished, tx| {
                let want = if shown { 2 } else { 1 };
                if !finished || token != want {
                    return;
                }
                if auto_scroll && {
                    let st = access(s.reborrow());
                    st.auto_scroll_pending.remove(&key)
                } {
                    super::scroll::glide_to(tx, viewport.clone(), content_key.clone(), super::SidebarScrollAlign::Auto);
                }
                if let Some(cb) = &complete {
                    cb(shown).call(s, tx);
                }
            });
        }
        if !shown {
            panel = panel.inert().a11y_hidden();
        }

        let focus_handler = {
            let (access, toggle, key) = (access, on_toggle, key);
            BoolHandler::from_erased(move |mut s, inside, tx| {
                let (expand, collapse) = {
                    let st = access(s.reborrow());
                    if inside {
                        if !is_open && tx.focus_visible() {
                            st.keyboard_expanded.insert(key.clone());
                            if auto_scroll {
                                st.auto_scroll_pending.insert(key.clone());
                            }
                            (true, false)
                        } else {
                            (false, false)
                        }
                    } else if st.keyboard_expanded.contains(&key) && !active_inside {
                        st.keyboard_expanded.remove(&key);
                        (false, true)
                    } else {
                        (false, false)
                    }
                };
                if expand {
                    if let Some(cb) = &toggle {
                        cb(true).call(s, tx);
                    }
                } else if collapse && let Some(cb) = &toggle {
                    cb(false).call(s, tx);
                }
            })
        };

        col()
            .key(wrapper_key)
            .w_full()
            .min_w(0.0)
            .on_focus_within_change_handler(focus_handler)
            .children(trigger)
            .child(panel)
    }
}

/// Horizontal navigation surfaces that slide when the active key changes.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarSlidingViews<'a> {
    ctx: &'a SidebarContext,
    active: String,
    views: Vec<(String, El)>,
}

impl<'a> SidebarSlidingViews<'a> {
    /// A sliding view container with `active_key` as the open view. It starts with no views.
    pub fn new(ctx: &'a SidebarContext, active_key: impl Into<String>) -> SidebarSlidingViews<'a> {
        SidebarSlidingViews { ctx, active: active_key.into(), views: Vec::new() }
    }

    /// Adds a view with its key and content. Views slide in the order you add them.
    pub fn view(mut self, value: impl Into<String>, content: El) -> Self {
        self.views.push((value.into(), content));
        self
    }

    /// Draws the views in a row shifted so the active view shows. Views other than the active one are inert and
    /// hidden from assistive technology. An `active_key` that matches no view shows the first view.
    pub fn build(self, _k: &Theme) -> El {
        let ctx = self.ctx;
        let active_index =
            self.views.iter().position(|(value, _)| *value == self.active).map(|i| i as i32).unwrap_or(-1);
        let width = if ctx.is_mobile() {
            let full = ctx.config.full_screen_on_mobile;
            let total = if full {
                ctx.config.container_width.unwrap_or(ctx.config.viewport_width)
            } else {
                ctx.expanded_width()
            };
            if full { total } else { (total - 1.0).max(0.0) }
        } else {
            ctx.content_inner_width()
        };
        let shift = if active_index > 0 { -(active_index as f32) * width } else { 0.0 };
        let motion = side_motion(ctx);
        let mut track = row()
            .key(ctx.keyed("sliding-track"))
            .w_full()
            .min_h(0.0)
            .shrink_by(0.0)
            .animated_changes()
            .instant_entrances()
            .offset(shift, 0.0)
            .offset_motion(motion);
        for (value, content) in self.views {
            let active = value == self.active;
            let mut view = col()
                .key(ctx.keyed(&format!("sliding-view-{value}")))
                .w_full()
                .min_h(0.0)
                .shrink_by(0.0)
                .child(content);
            if !active {
                view = view.inert().a11y_hidden();
            }
            track = track.child(landed(view));
        }
        row()
            .key(ctx.keyed("sliding-views"))
            .min_h(0.0)
            .grow(1.0)
            .max_w(ctx.expanded_width())
            .clip_rounded(0.0)
            .child(track)
    }
}
