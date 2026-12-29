//! The header, content, footer, trigger, close button, rail and resize handle of a sidebar.

use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Curve, Drag, DragHandler, El, Icon, Key, KeyEvent, KeyHandler, Live, Phase, ScrollSpec, Tx,
    col, el, row,
};

use crate::base::{EASE, PRESS_DOWN, PRESS_UP, Size, glyph, press_surface, still};
use crate::loader::shimmer_line;
use crate::{Button, Theme, icons};

use super::{SIDEBAR_EASE, SidebarCollapsible, SidebarContext, SidebarSide, SidebarVariant};

static PANEL_FRAME: Icon = Icon::svg(
    "sidebar_panel",
    r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M21.25 6.72v10.56a2.97 2.97 0 0 1-2.97 2.97H5.72a2.97 2.97 0 0 1-2.97-2.97V6.72a2.97 2.97 0 0 1 2.97-2.97h12.56a2.97 2.97 0 0 1 2.97 2.97"/></svg>"##,
);
static PANEL_LINE: Icon = Icon::svg(
    "sidebar_panel_line",
    r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M6.25 7.25v9.5"/></svg>"##,
);

/// The top section of a sidebar.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarHeader<'a> {
    ctx: &'a SidebarContext,
    gap: f32,
    px: f32,
    children: Vec<El>,
}

impl<'a> SidebarHeader<'a> {
    /// A header with a 4 point gap and 12 points of side padding.
    pub fn new(ctx: &'a SidebarContext) -> SidebarHeader<'a> {
        SidebarHeader { ctx, gap: 4.0, px: 12.0, children: Vec::new() }
    }

    /// The space between children in points. 4 by default.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The side padding in points. 12 by default.
    pub fn px(mut self, px: f32) -> Self {
        self.px = px;
        self
    }

    /// Adds one child at the end.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds each child at the end, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Draws a 58 point row with a bottom hairline, centred children and clipped overflow.
    pub fn build(self, k: &Theme) -> El {
        row()
            .key(self.ctx.keyed("header"))
            .w_full()
            .h(58.0)
            .shrink_by(0.0)
            .items_center()
            .gap(self.gap)
            .px(self.px)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.line)
            .border_layout()
            .clip_rounded(0.0)
            .children(self.children)
    }
}

/// The scrollable middle section of a sidebar.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarContent<'a> {
    ctx: &'a SidebarContext,
    view: String,
    children: Vec<El>,
}

/// Where one content part is scrolled to, and the parts that follow it.
#[derive(Clone)]
pub(super) struct ContentScroll {
    offset: f32,
    max: f32,
    view_h: f32,
    fade_top: Live<f32>,
    fade_bottom: Live<f32>,
    thumb: Live<[f32; 4]>,
}

impl Default for ContentScroll {
    fn default() -> Self {
        ContentScroll {
            offset: 0.0,
            max: 0.0,
            view_h: 0.0,
            fade_top: Live::new(0.0),
            fade_bottom: Live::new(0.0),
            thumb: Live::new([1.0, 1.0, 4.0, 0.0]),
        }
    }
}

impl<'a> SidebarContent<'a> {
    /// A content area that shares the default scroll offset until you call `view`.
    pub fn new(ctx: &'a SidebarContext) -> SidebarContent<'a> {
        SidebarContent { ctx, view: String::new(), children: Vec::new() }
    }

    /// Names the sliding view this content belongs to, so that it scrolls on its own. Name every view but the first.
    pub fn view(mut self, value: impl Into<String>) -> Self {
        self.view = value.into();
        self
    }

    /// Adds one child at the end.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds each child at the end, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Draws the scrolling viewport with 14 points of side padding when expanded and 11 when collapsed, 12 points
    /// above and below, and a fade at each edge where more content is hidden. A named view keeps its own scroll
    /// offset.
    pub fn build(mut self, k: &Theme) -> El {
        let ctx = self.ctx;
        let view = self.view;
        super::menu::mark_first_group(&mut self.children, ctx, k);
        let keyed = |part: &str| ctx.keyed(&if view.is_empty() { part.to_owned() } else { format!("{part}-{view}") });
        let collapsed = ctx.is_collapsed();
        let extra = if collapsed { 0.0 } else { 3.0 };
        let pad_anim = ctx.ease_anim(ctx.animation());
        let inner = col().key(keyed("content-inner")).grow(1.0).shrink().min_w(0.0).children(self.children);
        let content_row = row()
            .w_full()
            .items_start()
            .child(el().key(keyed("pad-left")).shrink_by(0.0).animated_width(extra, pad_anim))
            .child(inner)
            .child(el().key(keyed("pad-right")).shrink_by(0.0).animated_width(extra, pad_anim));

        let scrolls = Rc::clone(&ctx.state.scrolls);
        let scroll = scrolls.borrow_mut().entry(view.clone()).or_default().clone();
        let view_key = view.clone();
        let viewport = col()
            .key(keyed("viewport"))
            .w_full()
            .h_full()
            .px(11.0)
            .py(12.0)
            .scroll(ScrollSpec::default())
            .on_scroll_offset_handler(move |_, pos, tx| {
                let mut scrolls = scrolls.borrow_mut();
                let st = scrolls.entry(view_key.clone()).or_default();
                let max = pos.max[1];
                let offset = pos.offset[1];
                let view_h = pos.viewport[1];
                st.offset = offset;
                st.max = max;
                st.view_h = view_h;
                st.thumb.set(thumb_rect(offset, max, view_h));
                let norm = if max <= 0.0 {
                    0.0
                } else {
                    let clamped = offset.clamp(0.0, max);
                    let start = clamped;
                    let end = max - clamped;
                    let within_start = start <= 1.0;
                    let within_end = end <= 1.0;
                    if within_start && within_end {
                        if start <= end { 0.0 } else { max }
                    } else if within_start {
                        0.0
                    } else if within_end {
                        max
                    } else {
                        clamped
                    }
                };
                let top = norm.min(24.0);
                let bottom = (max - norm).min(24.0);
                st.fade_top.set(top);
                st.fade_bottom.set(bottom);
                tx.live_only();
            })
            .child(content_row);

        let top_fade = el()
            .key(keyed("fade-top"))
            .pin(Some(0.0), Some(0.0), Some(0.0), None)
            .live_height(&scroll.fade_top)
            .linear_gradient(std::f32::consts::PI, [(0.0, k.base), (1.0, k.base.alpha(0.0))])
            .inert()
            .a11y_hidden();
        let bottom_fade = el()
            .key(keyed("fade-bottom"))
            .pin(Some(0.0), None, Some(0.0), Some(0.0))
            .live_height(&scroll.fade_bottom)
            .linear_gradient(std::f32::consts::PI, [(0.0, k.base.alpha(0.0)), (1.0, k.base)])
            .inert()
            .a11y_hidden();

        let mut content = el()
            .key(keyed("content"))
            .min_w(0.0)
            .min_h(0.0)
            .grow(1.0)
            .clip_rounded(0.0)
            .hover_group_pointer()
            .child(viewport)
            .child(top_fade)
            .child(bottom_fade);
        if !collapsed {
            let curve = Curve::tween_proportional(0.15, EASE);
            let thumb = el()
                .key(keyed("scrollbar-thumb"))
                .pin(Some(0.0), Some(0.0), None, None)
                .size(4.0, 4.0)
                .radius(2.0)
                .fill(k.line)
                .live_rect(&scroll.thumb);
            let track = el()
                .key(keyed("scrollbar"))
                .pin(None, Some(0.0), Some(0.0), Some(0.0))
                .w(6.0)
                .group_opacity(0.0, 1.0)
                .group_motion(curve, curve)
                .on_drag_handler(scrollbar_drag(ctx, keyed("viewport"), view.clone()))
                .child(thumb);
            content = content.child(track);
        }
        content
    }
}

fn thumb_rect(offset: f32, max: f32, view_h: f32) -> [f32; 4] {
    if max <= 0.0 || view_h <= 0.0 {
        return [1.0, 1.0, 4.0, 0.0];
    }
    let ratio = view_h / (view_h + max);
    let size = ((view_h - 1.0) * ratio).max(16.0);
    let travel = (view_h - size - 1.0).max(0.0);
    let top = 1.0 + (offset.clamp(0.0, max) / max) * travel;
    [1.0, top, 4.0, size]
}

fn scrollbar_drag(ctx: &SidebarContext, viewport: String, view: String) -> DragHandler {
    let scrolls = Rc::clone(&ctx.state.scrolls);
    DragHandler::from_erased(move |_, drag: &mut Drag, tx: &mut Tx| {
        let (offset, max, view_h) = {
            let mut scrolls = scrolls.borrow_mut();
            let st = scrolls.entry(view.clone()).or_default();
            (st.offset, st.max, st.view_h)
        };
        let rect = thumb_rect(offset, max, view_h);
        let travel = (view_h - rect[3] - 1.0).max(0.0);
        if max <= 0.0 || travel <= 0.0 {
            return;
        }
        match drag.phase {
            Phase::Down => {
                let on_thumb = drag.y >= rect[1] && drag.y <= rect[1] + rect[3];
                drag.data = if on_thumb { drag.y - rect[1] } else { rect[3] / 2.0 };
                if !on_thumb {
                    let top = (drag.y - drag.data - 1.0).clamp(0.0, travel);
                    tx.scroll_to_instant(viewport.clone(), 0.0, top / travel * max);
                }
            }
            Phase::Move => {
                let top = (drag.y - drag.data - 1.0).clamp(0.0, travel);
                tx.scroll_to_instant(viewport.clone(), 0.0, top / travel * max);
            }
            Phase::Up => {}
        }
    })
}

/// The bottom section of a sidebar.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarFooter<'a> {
    ctx: &'a SidebarContext,
    padding_x: Option<f32>,
    children: Vec<El>,
}

impl<'a> SidebarFooter<'a> {
    /// A footer with no children. Its padding follows the collapsed state until you call `padding_x`.
    pub fn new(ctx: &'a SidebarContext) -> SidebarFooter<'a> {
        SidebarFooter { ctx, padding_x: None, children: Vec::new() }
    }

    /// Fixes the side padding in points in both open and collapsed states.
    pub fn padding_x(mut self, padding: f32) -> Self {
        self.padding_x = Some(padding);
        self
    }

    /// Adds one child at the end.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Adds each child at the end, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Draws a 48 point row with a top hairline and the sidebar's width. Its side padding is 11 points collapsed
    /// and 16 expanded, unless `padding_x` fixes it. With the inset variant it also gets a right border when
    /// collapsed.
    pub fn build(self, k: &Theme) -> El {
        let ctx = self.ctx;
        let collapsed = ctx.is_collapsed();
        let mut border = [1.0, 0.0, 0.0, 0.0];
        if collapsed && ctx.variant() == SidebarVariant::Inset {
            border[1] = 1.0;
        }
        let width = if collapsed { super::SIDEBAR_ICON_WIDTH } else { ctx.expanded_width() };
        let width_anim = ctx.side_curve();
        let mut outer = row()
            .key(ctx.keyed("footer"))
            .animated_width(width, width_anim)
            .h(48.0)
            .shrink_by(0.0)
            .items_center()
            .fill(k.base)
            .border_sides(border, k.line)
            .border_layout()
            .clip_rounded(0.0);
        let inner = row()
            .key(ctx.keyed("footer-inner"))
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .items_center()
            .gap(16.0)
            .children(self.children);
        if let Some(padding) = self.padding_x {
            outer = outer.px(padding).child(inner);
        } else {
            let extra = if collapsed { 0.0 } else { 5.0 };
            let curve = ctx.side_curve();
            outer = outer
                .px(11.0)
                .child(el().key(ctx.keyed("footer-pad-left")).shrink_by(0.0).animated_width(extra, curve));
            outer = outer.child(inner);
            outer = outer.child(el().key(ctx.keyed("footer-pad-right")).shrink_by(0.0).animated_width(extra, curve));
        }
        outer
    }
}

/// Placeholder rows shown while a sidebar's navigation loads.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarLoading<'a> {
    ctx: &'a SidebarContext,
    label: String,
}

impl<'a> SidebarLoading<'a> {
    /// A loading placeholder with the label "Loading".
    pub fn new(ctx: &'a SidebarContext) -> SidebarLoading<'a> {
        SidebarLoading { ctx, label: "Loading".into() }
    }

    /// The accessible status label announced to assistive technology. "Loading" by default.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Draws two groups of shimmering placeholder rows. Each group has a heading bar and each row has an icon
    /// square and a label bar; collapsed sidebars show only the icon squares.
    pub fn build(self, k: &Theme) -> El {
        let collapsed = self.ctx.is_collapsed();
        let groups: [[f32; 3]; 2] = [[112.0, 160.0, 96.0], [96.0, 144.0, 128.0]];
        let mut root = col()
            .key(self.ctx.keyed("loading"))
            .role("status")
            .label(self.label)
            .w_full()
            .min_h(0.0)
            .grow(1.0)
            .gap(16.0)
            .px(8.0)
            .py(12.0);
        let mut seeds = 0..;
        let mut bar = |w, h, radius| shimmer_line(w, h, radius, seeds.next().unwrap_or_default(), k);
        for widths in groups {
            let mut group = col().gap(2.0);
            if !collapsed {
                group = group.child(bar(64.0, 8.0, 4.0).mb(4.0).ml(8.0));
            }
            for width in widths {
                let mut item = row().w_full().min_h(34.0).items_center().gap(12.0);
                item = if collapsed { item.justify_center().px(0.0) } else { item.px(12.0) };
                item = item.child(bar(18.0, 18.0, 6.0).shrink_by(0.0));
                if !collapsed {
                    item = item.child(bar(width, 10.0, 5.0));
                }
                group = group.child(item);
            }
            root = root.child(group);
        }
        root
    }
}

/// A button that opens or closes its sidebar, with an animated panel icon.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarTrigger<'a> {
    ctx: &'a SidebarContext,
}

impl<'a> SidebarTrigger<'a> {
    pub fn new(ctx: &'a SidebarContext) -> SidebarTrigger<'a> {
        SidebarTrigger { ctx }
    }

    /// Draws a 34 point button that toggles the sidebar. Its label reads "Collapse sidebar" or "Expand sidebar"
    /// from the open state, and the panel line follows the desktop open state even while a mobile sheet shows.
    pub fn build(self, k: &Theme) -> El {
        let ctx = self.ctx;
        let open = ctx.is_open();
        // Kumo's icon follows the desktop state, also while the sidebar is a mobile sheet.
        let line_x = if ctx.state.open { 0.75 } else { 7.875 };
        let curve = Curve::tween_proportional(ctx.animation(), SIDEBAR_EASE);
        let line = glyph(&PANEL_LINE, 18.0, k.text_subtle)
            .key(ctx.keyed("trigger-line"))
            .absolute(0.0, 0.0)
            .offset(line_x, 0.0)
            .offset_motion(curve)
            .animated_changes()
            .instant_entrances()
            .frame_motion(Anim::INSTANT)
            .group_color(k.text_default);
        let frame = glyph(&PANEL_FRAME, 18.0, k.text_subtle).group_color(k.text_default);
        let icon = el().size(18.0, 18.0).shrink_by(0.0).child(frame).child(line);
        press_surface(
            still(el())
                .key(ctx.keyed("trigger"))
                .role("button")
                .label(if open { "Collapse sidebar" } else { "Expand sidebar" })
                .expanded(open)
                .focusable(true)
                .press_on_return()
                .hover_group_pointer()
                .size(34.0, 34.0)
                .shrink_by(0.0)
                .center()
                .radius(8.0)
                .cursor(Cursor::Pointer)
                .hover_fill(k.tint)
                .focus_ring(2.0, -2.0, k.brand)
                .on_press(ctx.toggle_handler())
                .child(icon),
            k.interact,
            false,
        )
    }
}

/// The close button for a mobile sidebar sheet.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarClose<'a> {
    ctx: &'a SidebarContext,
}

impl<'a> SidebarClose<'a> {
    pub fn new(ctx: &'a SidebarContext) -> SidebarClose<'a> {
        SidebarClose { ctx }
    }

    /// Draws a small ghost X button that closes the mobile sheet. On desktop it does nothing.
    pub fn build(self, k: &Theme) -> El {
        let ctx = self.ctx;
        Button::icon_only(&icons::X, "Close navigation")
            .ghost()
            .size(Size::Sm)
            .icon_size(18.0)
            .key(ctx.keyed("close"))
            .on_press(ctx.set_open_mobile_handler(false))
            .with(|e| e.shrink_by(0.0))
            .build(k)
    }
}

/// The thin strip at a sidebar's edge that toggles it when clicked.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarRail<'a> {
    ctx: &'a SidebarContext,
}

impl<'a> SidebarRail<'a> {
    pub fn new(ctx: &'a SidebarContext) -> SidebarRail<'a> {
        SidebarRail { ctx }
    }

    /// Draws a 16 point invisible strip centred on the sidebar's edge that toggles the sidebar when pressed. A
    /// 2 point brand-tinted line shows on hover. The strip is hidden below 640 points.
    pub fn build(self, k: &Theme) -> El {
        let ctx = self.ctx;
        let line = el()
            .absolute(8.0, 0.0)
            .w(2.0)
            .h_full()
            .fill(Color::TRANSPARENT)
            .group_fill(k.brand.alpha(0.2))
            .group_press()
            .press_fill(k.brand.alpha(0.35))
            .press_motion(PRESS_DOWN, PRESS_UP);
        let mut e = el()
            .key(ctx.keyed("rail"))
            .role("button")
            .label("Toggle sidebar")
            .focusable(false)
            .hover_group()
            .press_group()
            .cursor(Cursor::Pointer)
            .w(16.0)
            .shrink_by(0.0)
            .offset(-8.0, 0.0)
            .paint_order(1)
            .on_press(ctx.toggle_handler())
            .child(line);
        e = match ctx.side() {
            SidebarSide::Left => e.pin(None, Some(0.0), Some(0.0), Some(0.0)),
            SidebarSide::Right => e.pin(Some(0.0), Some(0.0), None, Some(0.0)),
        };
        if ctx.config.viewport_width < 640.0 { e.hidden(true) } else { e }
    }
}

/// The drag and keyboard handle on a resizable sidebar's edge.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarResizeHandle<'a> {
    ctx: &'a SidebarContext,
}

impl<'a> SidebarResizeHandle<'a> {
    pub fn new(ctx: &'a SidebarContext) -> SidebarResizeHandle<'a> {
        SidebarResizeHandle { ctx }
    }

    /// Draws a 12 point drag strip on the sidebar's edge, hidden when `resizable` is false or the window is below
    /// 640 points. Dragging past `min_width` opens the sidebar; dragging inward below `min_width` collapses it.
    /// Arrow keys change the width by 10 points, Home collapses and End opens at `max_width`.
    pub fn build(self, k: &Theme) -> El {
        let ctx = self.ctx;
        if !ctx.config.resizable {
            return el().key(ctx.keyed("resize")).hidden(true);
        }
        let mut_line = el().w(2.0).fill(Color::TRANSPARENT).group_fill(k.hairline);
        let line = match ctx.side() {
            SidebarSide::Left => mut_line.pin(None, Some(0.0), Some(0.0), Some(0.0)),
            SidebarSide::Right => mut_line.pin(Some(0.0), Some(0.0), None, Some(0.0)),
        };
        let mut hit = el()
            .key(ctx.keyed("resize"))
            .role("button")
            .label("Resize sidebar")
            .focusable(true)
            .focus_ring(0.0, 0.0, Color::TRANSPARENT)
            .hover_group()
            .cursor(Cursor::ResizeColumn)
            .w(12.0)
            .shrink_by(0.0)
            .paint_order(2)
            .on_drag_handler(drag_handler(ctx))
            .on_key_handler(key_handler(ctx))
            .child(line);
        hit = match ctx.side() {
            SidebarSide::Left => hit.pin(None, Some(0.0), Some(0.0), Some(0.0)),
            SidebarSide::Right => hit.pin(Some(0.0), Some(0.0), None, Some(0.0)),
        };
        if ctx.config.viewport_width < 640.0 { hit.hidden(true) } else { hit }
    }
}

fn drag_handler(ctx: &SidebarContext) -> DragHandler {
    let (access, open_cb, width_cb) = (ctx.access.clone(), ctx.on_open_change.clone(), ctx.on_width_change.clone());
    let side = ctx.config.side;
    let collapsible = ctx.config.collapsible;
    let (min_w, max_w) = (ctx.config.min_width, ctx.config.max_width);
    let resizable = ctx.config.resizable;
    DragHandler::from_erased(move |mut s, drag: &mut Drag, tx: &mut Tx| match drag.phase {
        Phase::Down => {
            let (start_width, was_collapsed) = {
                let st = access(s.reborrow());
                st.resizing = true;
                let width = if st.open {
                    if resizable { st.width.max(min_w).min(max_w) } else { super::SIDEBAR_WIDTH }
                } else {
                    match collapsible {
                        SidebarCollapsible::Icon => super::SIDEBAR_ICON_WIDTH,
                        SidebarCollapsible::Offcanvas => 0.0,
                        SidebarCollapsible::None => super::SIDEBAR_WIDTH,
                    }
                };
                (width, !st.open)
            };
            drag.data = start_width;
            drag.data_xy = [drag.window[0], if was_collapsed { 1.0 } else { 0.0 }];
        }
        Phase::Move => {
            let delta = match side {
                SidebarSide::Left => drag.window[0] - drag.data_xy[0],
                SidebarSide::Right => drag.data_xy[0] - drag.window[0],
            };
            let raw = drag.data + delta;
            let was_collapsed = drag.data_xy[1] > 0.5;
            let mut opened: Option<bool> = None;
            let mut new_width: Option<f32> = None;
            {
                let st = access(s.reborrow());
                if was_collapsed {
                    if raw >= min_w {
                        drag.data_xy[1] = 0.0;
                        st.open = true;
                        st.armed_open = Some(true);
                        opened = Some(true);
                        let clamped = raw.max(min_w).min(max_w);
                        st.width = clamped;
                        new_width = Some(clamped);
                    }
                } else if raw < min_w {
                    st.open = false;
                    st.armed_open = Some(false);
                    drag.data_xy[1] = 1.0;
                    opened = Some(false);
                } else {
                    let clamped = raw.max(min_w).min(max_w);
                    st.width = clamped;
                    new_width = Some(clamped);
                }
            }
            if opened.is_some() || new_width.is_some() {
                tx.animated();
            }
            if let Some(open) = opened
                && let Some(cb) = &open_cb
            {
                cb(open).call(s.reborrow(), tx);
            }
            if let Some(width) = new_width
                && let Some(cb) = &width_cb
            {
                cb(width).call(s, tx);
            }
        }
        Phase::Up => {
            access(s.reborrow()).resizing = false;
        }
    })
}

fn key_handler(ctx: &SidebarContext) -> KeyHandler {
    let (access, open_cb, width_cb) = (ctx.access.clone(), ctx.on_open_change.clone(), ctx.on_width_change.clone());
    let side = ctx.config.side;
    let (min_w, max_w) = (ctx.config.min_width, ctx.config.max_width);
    KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx: &mut Tx| {
        let grow = match side {
            SidebarSide::Left => Key::Right,
            SidebarSide::Right => Key::Left,
        };
        let shrink = match side {
            SidebarSide::Left => Key::Left,
            SidebarSide::Right => Key::Right,
        };
        let mut open_change: Option<bool> = None;
        let mut width_change: Option<f32> = None;
        if ev.key == grow {
            let st = access(s.reborrow());
            if !st.open {
                st.open = true;
                st.armed_open = Some(true);
                st.width = min_w;
                open_change = Some(true);
                width_change = Some(min_w);
            } else {
                let next = (st.width.max(min_w).min(max_w) + 10.0).max(min_w).min(max_w);
                st.width = next;
                width_change = Some(next);
            }
        } else if ev.key == shrink {
            let st = access(s.reborrow());
            let next = st.width.max(min_w).min(max_w) - 10.0;
            if next < min_w {
                st.open = false;
                st.armed_open = Some(false);
                open_change = Some(false);
            } else {
                st.width = next;
                width_change = Some(next);
            }
        } else if ev.key == Key::Home {
            let st = access(s.reborrow());
            st.open = false;
            st.armed_open = Some(false);
            open_change = Some(false);
        } else if ev.key == Key::End {
            let st = access(s.reborrow());
            st.open = true;
            st.armed_open = Some(true);
            st.width = max_w;
            open_change = Some(true);
            width_change = Some(max_w);
        } else {
            return false;
        }
        if let Some(open) = open_change
            && let Some(cb) = &open_cb
        {
            cb(open).call(s.reborrow(), tx);
        }
        if let Some(width) = width_change
            && let Some(cb) = &width_cb
        {
            cb(width).call(s, tx);
        }
        true
    })
}

/// A horizontal divider between sidebar sections.
///
/// See [`Sidebar`](crate::Sidebar) for an example.
pub struct SidebarSeparator<'a> {
    ctx: &'a SidebarContext,
}

impl<'a> SidebarSeparator<'a> {
    pub fn new(ctx: &'a SidebarContext) -> SidebarSeparator<'a> {
        SidebarSeparator { ctx }
    }

    /// Draws a full-width hairline with 8 points of side padding and 12 points above and below.
    pub fn build(self, k: &Theme) -> El {
        col().key(self.ctx.keyed("separator")).w_full().my(12.0).px(8.0).child(el().w_full().h(1.0).fill(k.line))
    }
}
