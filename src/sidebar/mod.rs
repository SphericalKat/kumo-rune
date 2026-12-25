//! Sidebar navigation with collapsible groups, icon mode, peeking, sliding views and a mobile sheet.

mod chrome;
mod menu;

pub use chrome::*;
#[allow(unused_imports)]
pub use menu::*;

use std::collections::HashSet;
use std::rc::Rc;

use rune::{Anim, AnimExt, BoolHandler, Curve, Easing, El, Live, Spring, Tx, TxHandler, Velocity, col, el, row};
use rune_headless::Lens;

use crate::Theme;
use crate::base::{EASE, On, on};
use crate::ui::lens;

/// How the sidebar sits in the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    /// A bordered column flush with the page.
    #[default]
    Sidebar,
    /// A raised card with a margin.
    Floating,
    /// A column inside the recessed content area, with no border.
    Inset,
}

/// What happens when the sidebar closes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    /// Keeps a rail of icons.
    #[default]
    Icon,
    /// Slides out of view.
    Offcanvas,
    /// Never closes.
    None,
}

/// Which edge holds the sidebar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

/// The open, collapsed or peeking condition of a sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarStatus {
    Expanded,
    Collapsed,
    Peeking,
}

/// Where a tagged item lands when scrolled into view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarScrollAlign {
    Start,
    Center,
    End,
    /// Scrolls only when the item is outside the viewport.
    #[default]
    Auto,
}

/// How the sidebar looks and behaves. Set it on the [`Sidebar`] and on its [`SidebarContext`].
#[derive(Clone, Debug)]
pub struct SidebarConfig {
    pub variant: SidebarVariant,
    pub collapsible: SidebarCollapsible,
    pub side: SidebarSide,
    pub resizable: bool,
    pub min_width: f32,
    pub max_width: f32,
    pub peekable: bool,
    pub contained: bool,
    pub animation_ms: f32,
    pub mobile_breakpoint: f32,
    pub full_screen_on_mobile: bool,
    /// The window width that decides whether the mobile sheet shows. Default 1280.
    pub viewport_width: f32,
    /// The width of the sidebar's container when `full_screen_on_mobile` slides the sheet.
    pub container_width: Option<f32>,
}

impl Default for SidebarConfig {
    fn default() -> Self {
        SidebarConfig {
            variant: SidebarVariant::Sidebar,
            collapsible: SidebarCollapsible::Icon,
            side: SidebarSide::Left,
            resizable: false,
            min_width: 200.0,
            max_width: 480.0,
            peekable: false,
            contained: false,
            animation_ms: 250.0,
            mobile_breakpoint: 768.0,
            full_screen_on_mobile: false,
            viewport_width: 1280.0,
            container_width: None,
        }
    }
}

impl SidebarConfig {
    pub fn new() -> SidebarConfig {
        SidebarConfig::default()
    }

    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn collapsible(mut self, collapsible: SidebarCollapsible) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    pub fn peekable(mut self, peekable: bool) -> Self {
        self.peekable = peekable;
        self
    }

    pub fn contained(mut self, contained: bool) -> Self {
        self.contained = contained;
        self
    }

    pub fn animation_ms(mut self, ms: f32) -> Self {
        self.animation_ms = ms;
        self
    }

    pub fn mobile_breakpoint(mut self, width: f32) -> Self {
        self.mobile_breakpoint = width;
        self
    }

    pub fn full_screen_on_mobile(mut self, full: bool) -> Self {
        self.full_screen_on_mobile = full;
        self
    }

    pub fn viewport_width(mut self, width: f32) -> Self {
        self.viewport_width = width;
        self
    }

    pub fn container_width(mut self, width: f32) -> Self {
        self.container_width = Some(width);
        self
    }
}

/// The open state, width and mobile sheet of a sidebar. Your state owns one of these.
#[derive(Clone)]
pub struct SidebarState {
    open: bool,
    width: f32,
    peeking: bool,
    open_mobile: bool,
    resizing: bool,
    pointer_in_peek: bool,
    armed_open: Option<bool>,
    armed_mobile: Option<bool>,
    keyboard_expanded: HashSet<String>,
    auto_scroll_pending: HashSet<String>,
    pending_scroll: Option<(String, SidebarScrollAlign, bool)>,
    measured_width: f32,
    fade_top: Live<f32>,
    fade_bottom: Live<f32>,
}

impl Default for SidebarState {
    fn default() -> Self {
        SidebarState {
            open: true,
            width: 256.0,
            peeking: false,
            open_mobile: false,
            resizing: false,
            pointer_in_peek: false,
            armed_open: None,
            armed_mobile: None,
            keyboard_expanded: HashSet::new(),
            auto_scroll_pending: HashSet::new(),
            pending_scroll: None,
            measured_width: 0.0,
            fade_top: Live::new(0.0),
            fade_bottom: Live::new(0.0),
        }
    }
}

impl SidebarState {
    /// Open on the desktop, closed on mobile, 256 points wide.
    pub fn new() -> SidebarState {
        SidebarState::default()
    }

    pub fn open(&self) -> bool {
        self.open
    }

    /// Opens or closes the desktop sidebar.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.armed_open = Some(open);
    }

    /// Sets the width used when the sidebar is resizable.
    pub fn with_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn width(&self) -> f32 {
        self.width
    }

    pub fn set_width(&mut self, width: f32) {
        self.width = width;
    }

    pub fn is_open_mobile(&self) -> bool {
        self.open_mobile
    }

    pub fn set_open_mobile(&mut self, open: bool) {
        self.open_mobile = open;
        self.armed_mobile = Some(open);
    }

    pub fn is_peeking(&self) -> bool {
        self.peeking
    }

    pub fn status(&self) -> SidebarStatus {
        if self.peeking {
            SidebarStatus::Peeking
        } else if self.open {
            SidebarStatus::Expanded
        } else {
            SidebarStatus::Collapsed
        }
    }

    pub fn is_resizing(&self) -> bool {
        self.resizing
    }

    /// Scrolls the item tagged `id` to the middle of the sidebar.
    pub fn scroll_to_item(&mut self, id: impl Into<String>) {
        self.pending_scroll = Some((id.into(), SidebarScrollAlign::Center, false));
    }

    /// Scrolls the item tagged `id` into view with `align`.
    pub fn scroll_to_item_align(&mut self, id: impl Into<String>, align: SidebarScrollAlign) {
        self.pending_scroll = Some((id.into(), align, false));
    }

    /// Scrolls the item tagged `id` into view only when it is outside the viewport.
    pub fn scroll_item_into_view(&mut self, id: impl Into<String>) {
        self.pending_scroll = Some((id.into(), SidebarScrollAlign::Auto, true));
    }
}

pub(crate) const SIDEBAR_EASE: Easing = Easing::cubic(0.77, 0.0, 0.175, 1.0);
pub(crate) const SIDEBAR_WIDTH: f32 = 260.0;
pub(crate) const SIDEBAR_ICON_WIDTH: f32 = 57.0;

/// A snapshot of the sidebar's state and configuration, shared by its parts.
#[derive(Clone)]
pub struct SidebarContext {
    key: Rc<str>,
    pub state: SidebarState,
    pub config: SidebarConfig,
    pub(crate) access: Lens<SidebarState>,
    pub(crate) on_open_change: Option<On<bool>>,
    pub(crate) on_open_complete: Option<On<bool>>,
    pub(crate) on_width_change: Option<On<f32>>,
    pub(crate) is_mobile: bool,
    status: SidebarStatus,
}

impl SidebarContext {
    pub fn key(&self) -> &str {
        &self.key
    }

    pub(crate) fn keyed(&self, suffix: &str) -> String {
        format!("{}-{suffix}", self.key)
    }

    pub fn status(&self) -> SidebarStatus {
        self.status
    }

    /// Whether the sidebar shows its collapsed styling. On mobile this is whether the sheet is shut.
    pub fn is_collapsed(&self) -> bool {
        self.status == SidebarStatus::Collapsed
    }

    pub fn is_open(&self) -> bool {
        if self.is_mobile { self.state.open_mobile } else { self.state.open }
    }

    pub fn is_mobile(&self) -> bool {
        self.is_mobile
    }

    pub fn variant(&self) -> SidebarVariant {
        self.config.variant
    }

    pub fn side(&self) -> SidebarSide {
        self.config.side
    }

    pub fn collapsible(&self) -> SidebarCollapsible {
        self.config.collapsible
    }

    pub fn peekable(&self) -> bool {
        self.config.peekable
    }

    pub fn animation(&self) -> f32 {
        self.config.animation_ms / 1000.0
    }

    pub fn expanded_width(&self) -> f32 {
        if self.config.resizable { self.state.width } else { SIDEBAR_WIDTH }
    }

    pub fn collapsed_width(&self) -> f32 {
        match self.config.collapsible {
            SidebarCollapsible::Icon => SIDEBAR_ICON_WIDTH,
            SidebarCollapsible::Offcanvas => 0.0,
            SidebarCollapsible::None => SIDEBAR_WIDTH,
        }
    }

    pub fn rail_width(&self) -> f32 {
        if self.state.open { self.expanded_width() } else { self.collapsed_width() }
    }

    pub fn content_width(&self) -> f32 {
        if self.state.open || self.state.peeking { self.expanded_width() } else { self.collapsed_width() }
    }

    pub fn border_horizontal(&self) -> f32 {
        match self.config.variant {
            SidebarVariant::Sidebar => 1.0,
            SidebarVariant::Floating => 2.0,
            SidebarVariant::Inset => 0.0,
        }
    }

    pub fn content_inner_width(&self) -> f32 {
        (self.content_width() - self.border_horizontal()).max(0.0)
    }

    /// The sidebar's own 250 ms curve, or none while the edge is being dragged.
    pub(crate) fn side_anim(&self) -> Anim {
        if self.state.resizing { Anim::INSTANT } else { self.side_curve() }
    }

    /// The sidebar's width curve without the drag override. A resizable width can retarget to
    /// a third value mid-flight, which CSS runs for the full duration.
    pub(crate) fn side_curve(&self) -> Anim {
        if self.config.resizable {
            Curve::tween(self.animation(), SIDEBAR_EASE).merge().velocity(Velocity::Zero)
        } else {
            Curve::tween_proportional(self.animation(), SIDEBAR_EASE)
        }
    }

    /// A transition that uses the default ease.
    pub(crate) fn ease_anim(&self, seconds: f32) -> Anim {
        Curve::tween_proportional(seconds, EASE)
    }

    pub(crate) fn viewport_key(&self) -> String {
        self.keyed("viewport")
    }

    pub(crate) fn item_key(&self, id: &str) -> String {
        format!("{}-item-{}", self.key, id)
    }

    pub(crate) fn set_open_handler(&self, open: bool) -> TxHandler {
        let (access, cb) = (self.access.clone(), self.on_open_change.clone());
        TxHandler::from_erased(move |mut s, tx| {
            {
                let st = access(s.reborrow());
                st.open = open;
                st.armed_open = Some(open);
            }
            if let Some(cb) = &cb {
                cb(open).call(s, tx);
            }
        })
    }

    pub(crate) fn set_open_mobile_handler(&self, open: bool) -> TxHandler {
        let (access, cb) = (self.access.clone(), self.on_open_change.clone());
        TxHandler::from_erased(move |mut s, tx| {
            {
                let st = access(s.reborrow());
                st.open_mobile = open;
                st.armed_mobile = Some(open);
            }
            if let Some(cb) = &cb {
                cb(open).call(s, tx);
            }
        })
    }

    pub(crate) fn toggle_handler(&self) -> TxHandler {
        let (access, cb, is_mobile) = (self.access.clone(), self.on_open_change.clone(), self.is_mobile);
        TxHandler::from_erased(move |mut s, tx| {
            let next = {
                let st = access(s.reborrow());
                if is_mobile {
                    st.open_mobile = !st.open_mobile;
                    st.armed_mobile = Some(st.open_mobile);
                    st.open_mobile
                } else {
                    st.peeking = false;
                    st.open = !st.open;
                    st.armed_open = Some(st.open);
                    st.open
                }
            };
            if let Some(cb) = &cb {
                cb(next).call(s, tx);
            }
        })
    }
}

/// A sidebar layout: a provider with the sidebar and the page beside it.
pub struct Sidebar<'a> {
    key: String,
    state: &'a SidebarState,
    config: SidebarConfig,
    access: Lens<SidebarState>,
    header: Option<El>,
    body: Vec<El>,
    footer: Option<El>,
    main: Vec<El>,
    rail: bool,
    resize_handle: bool,
    on_open_change: Option<On<bool>>,
    on_open_complete: Option<On<bool>>,
    on_width_change: Option<On<f32>>,
}

impl<'a> Sidebar<'a> {
    /// `key` names the sidebar in the window; `access` reaches its [`SidebarState`] in your state.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &'a SidebarState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut SidebarState + 'static,
        config: SidebarConfig,
    ) -> Sidebar<'a> {
        Sidebar {
            key: key.into(),
            state,
            config,
            access: lens(access),
            header: None,
            body: Vec::new(),
            footer: None,
            main: Vec::new(),
            rail: false,
            resize_handle: false,
            on_open_change: None,
            on_open_complete: None,
            on_width_change: None,
        }
    }

    pub fn header(mut self, header: El) -> Self {
        self.header = Some(header);
        self
    }

    /// A child between the header and the footer: content, loading rows or sliding views.
    pub fn body(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// A sibling beside the sidebar: the page's main content.
    pub fn main(mut self, main: El) -> Self {
        self.main.push(main);
        self
    }

    /// Adds the click-to-toggle strip at the sidebar's edge.
    pub fn rail(mut self) -> Self {
        self.rail = true;
        self
    }

    /// Adds the drag and keyboard resize handle.
    pub fn resize_handle(mut self) -> Self {
        self.resize_handle = true;
        self
    }

    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change = Some(on(f));
        self
    }

    /// Runs when the open or close transition settles.
    pub fn on_open_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_complete = Some(on(f));
        self
    }

    pub fn on_width_change<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_width_change = Some(on(f));
        self
    }

    /// The snapshot its parts read. Call it before you build children.
    pub fn context(&self) -> SidebarContext {
        let is_mobile = self.config.viewport_width < self.config.mobile_breakpoint;
        let status = if is_mobile {
            if self.state.open_mobile { SidebarStatus::Expanded } else { SidebarStatus::Collapsed }
        } else if self.state.peeking {
            SidebarStatus::Peeking
        } else if self.state.open {
            SidebarStatus::Expanded
        } else {
            SidebarStatus::Collapsed
        };
        SidebarContext {
            key: Rc::from(self.key.clone().into_boxed_str()),
            state: self.state.clone(),
            config: self.config.clone(),
            access: self.access.clone(),
            on_open_change: self.on_open_change.clone(),
            on_open_complete: self.on_open_complete.clone(),
            on_width_change: self.on_width_change.clone(),
            is_mobile,
            status,
        }
    }

    pub fn build(self, k: &Theme) -> El {
        let ctx = self.context();
        let main: Vec<El> = self.main;
        let wrapper_key = ctx.keyed("wrapper");
        let mut wrapper = row().key(wrapper_key).w_full().h_full().min_h(0.0).items_start();
        if self.config.variant == SidebarVariant::Inset {
            wrapper = wrapper.fill(k.recessed);
        }
        if self.state.resizing {
            wrapper = wrapper.unselectable();
        }
        let mut mut_wrapper = wrapper;
        // The scroll request is performed after layout, when the target item has a rectangle.
        if let Some((id, align, only_hidden)) = &self.state.pending_scroll {
            let (access, item, align, _only_hidden) = (self.access.clone(), ctx.item_key(id), *align, *only_hidden);
            let viewport = ctx.viewport_key();
            mut_wrapper = mut_wrapper.on_layout_handler(rune::LayoutHandler::from_erased(
                move |mut s, _rect: [f32; 4], tx: &mut Tx| {
                    let pending = access(s.reborrow()).pending_scroll.take();
                    if pending.is_none() {
                        return;
                    }
                    tx.animated();
                    let (vp, it) = (viewport.clone(), item.clone());
                    tx.read_scroll_offset_erased(vp.clone(), move |_s, pos, tx| {
                        let Some(pos) = pos else { return };
                        let (offset, max) = (pos.offset[1], pos.max[1]);
                        let (vp2, it2) = (vp.clone(), it.clone());
                        tx.read_layout_erased(vp2.clone(), move |_s, vr, tx| {
                            let Some(vr) = vr else { return };
                            let vp3 = vp2.clone();
                            tx.read_layout_erased(it2, move |_s, ir, tx| {
                                let Some(ir) = ir else { return };
                                let item_top = offset + (ir[1] - vr[1]);
                                let item_h = ir[3];
                                let vp_h = vr[3];
                                let desired = match align {
                                    SidebarScrollAlign::Center => item_top - ((vp_h - item_h) / 2.0).max(0.0),
                                    SidebarScrollAlign::Start => item_top,
                                    SidebarScrollAlign::End => item_top + item_h - vp_h,
                                    SidebarScrollAlign::Auto => {
                                        if item_top >= offset && item_top + item_h <= offset + vp_h {
                                            return;
                                        }
                                        if item_top < offset { item_top } else { item_top + item_h - vp_h }
                                    }
                                };
                                let target = desired.clamp(0.0, max);
                                if (target - offset).abs() < 0.01 {
                                    return;
                                }
                                let distance = (target - offset).abs();
                                // Chrome's smooth scroll eases out over about 0.3 s for 500 pt. Rune glides scroll
                                // views on a spring only, so an overdamped spring approximates it: 0.05 bounce under
                                // critical, checked against Chrome's frame trace for 23, 373 and 501 pt.
                                let duration = (0.00055 * distance + 0.005).clamp(0.015, 0.45);
                                tx.animated();
                                tx.scroll_to_with(vp3, 0.0, target, Spring::new(duration, -0.05));
                            });
                        });
                    });
                },
            ));
        }
        if self.config.full_screen_on_mobile {
            let access = self.access.clone();
            mut_wrapper = mut_wrapper.chain_on_layout_handler(rune::LayoutHandler::from_erased(
                move |mut s, rect: [f32; 4], _tx: &mut Tx| {
                    let st = access(s.reborrow());
                    if (st.measured_width - rect[2]).abs() > 0.01 {
                        st.measured_width = rect[2];
                    }
                },
            ));
        }
        if self.config.collapsible == SidebarCollapsible::None {
            let aside = build_uncollapsible(&ctx, self.header, self.body, self.footer, k);
            match self.config.side {
                SidebarSide::Left => mut_wrapper.child(aside).children(main),
                SidebarSide::Right => mut_wrapper.children(main).child(aside),
            }
        } else if ctx.is_mobile {
            let sheets = build_mobile(&ctx, self.header, self.body, self.footer, self.rail, self.resize_handle, k);
            mut_wrapper.children(sheets).children(main)
        } else {
            let aside = build_desktop(&ctx, self.header, self.body, self.footer, self.rail, self.resize_handle, k);
            match self.config.side {
                SidebarSide::Left => mut_wrapper.child(aside).children(main),
                SidebarSide::Right => mut_wrapper.children(main).child(aside),
            }
        }
    }
}

fn build_uncollapsible(ctx: &SidebarContext, header: Option<El>, body: Vec<El>, footer: Option<El>, k: &Theme) -> El {
    let width = ctx.expanded_width();
    let mut aside = col()
        .key(ctx.keyed("aside"))
        .h_full()
        .shrink_by(0.0)
        .w(width)
        .min_w(width)
        .max_w(width)
        .clip_rounded(0.0)
        .fill(k.base)
        .paint_order(1);
    if ctx.variant() == SidebarVariant::Sidebar {
        let widths = match ctx.side() {
            SidebarSide::Left => [0.0, 1.0, 0.0, 0.0],
            SidebarSide::Right => [0.0, 0.0, 0.0, 1.0],
        };
        aside = aside.border_sides(widths, k.line).border_layout();
    } else if ctx.variant() == SidebarVariant::Floating {
        aside = aside.mx(8.0).my(8.0).radius(8.0).border(1.0, k.line).border_layout();
        for shadow in crate::base::SHADOW_LG {
            aside = aside.box_shadow(*shadow);
        }
    }
    aside = aside.children(header).children(body).children(footer);
    aside
}

fn build_desktop(
    ctx: &SidebarContext,
    header: Option<El>,
    body: Vec<El>,
    footer: Option<El>,
    rail: bool,
    resize_handle: bool,
    k: &Theme,
) -> El {
    let curve = ctx.side_anim();
    let mut aside_anim = curve;
    let mut completion = None;
    if let (Some(armed), Some(cb)) = (ctx.state.armed_open, ctx.on_open_complete.clone()) {
        let access = ctx.access.clone();
        aside_anim = curve.completion(if armed { 2 } else { 1 });
        completion = Some((access, cb));
    }
    let mut aside = col().key(ctx.keyed("aside")).h_full().shrink_by(0.0).paint_order(1);
    aside =
        if ctx.state.resizing { aside.w(ctx.rail_width()) } else { aside.animated_width(ctx.rail_width(), aside_anim) };
    if let Some((access, cb)) = completion {
        aside = aside.on_anim_complete_handler(move |mut s, token, finished, tx| {
            if !finished {
                return;
            }
            {
                let st = access(s.reborrow());
                if st.armed_open.is_none() {
                    return;
                }
                st.armed_open = None;
            }
            cb(token == 2).call(s, tx);
        });
    }
    if ctx.variant() == SidebarVariant::Floating {
        aside = aside.mx(8.0).my(8.0).radius(8.0);
        for shadow in crate::base::SHADOW_LG {
            aside = aside.box_shadow(*shadow);
        }
    }

    // The content container: its own width transition, a border, and absolute overlay while closed.
    let mut container = col().key(ctx.keyed("container")).h_full().min_w(0.0).fill(k.base).clip_rounded(0.0);
    container = if ctx.state.resizing {
        container.w(ctx.content_width())
    } else {
        container.animated_width(ctx.content_width(), curve)
    };
    match ctx.variant() {
        SidebarVariant::Sidebar => {
            let widths = match ctx.side() {
                SidebarSide::Left => [0.0, 1.0, 0.0, 0.0],
                SidebarSide::Right => [0.0, 0.0, 0.0, 1.0],
            };
            container = container.border_sides(widths, k.line).border_layout();
        }
        SidebarVariant::Floating => {
            container = container.border(1.0, k.line).border_layout();
        }
        SidebarVariant::Inset => {}
    }
    if !ctx.state.open {
        container = match ctx.side() {
            SidebarSide::Left => container.pin(Some(0.0), Some(0.0), None, Some(0.0)),
            SidebarSide::Right => container.pin(None, Some(0.0), Some(0.0), Some(0.0)),
        };
    }

    let mut peek_zone = col().key(ctx.keyed("peek")).w_full().min_h(0.0).grow(1.0);
    if ctx.config.peekable && !ctx.is_mobile {
        let (hover_access, focus_access) = (ctx.access.clone(), ctx.access.clone());
        let (peekable, open) = (ctx.config.peekable, ctx.state.open);
        peek_zone = peek_zone
            .on_hover_change_handler(BoolHandler::from_erased(move |mut s, inside, _tx| {
                let st = hover_access(s.reborrow());
                st.pointer_in_peek = inside;
                if inside {
                    if peekable && !st.open {
                        st.peeking = true;
                    }
                } else if st.peeking {
                    st.peeking = false;
                }
            }))
            .on_focus_within_change_handler(BoolHandler::from_erased(move |mut s, inside, _tx| {
                let st = focus_access(s.reborrow());
                if inside {
                    if peekable && !st.open && !st.peeking {
                        st.peeking = true;
                    }
                } else if st.peeking && !st.pointer_in_peek {
                    st.peeking = false;
                }
            }));
        let _ = open;
    }
    peek_zone = peek_zone.children(header).children(body);
    if rail {
        peek_zone = peek_zone.child(SidebarRail::new(ctx).build(k));
    }
    if resize_handle {
        peek_zone = peek_zone.child(SidebarResizeHandle::new(ctx).build(k));
    }
    container = container.child(peek_zone);
    if let Some(footer) = footer {
        container = container.child(footer);
    }
    aside = aside.child(container);
    aside
}

fn build_mobile(
    ctx: &SidebarContext,
    header: Option<El>,
    body: Vec<El>,
    footer: Option<El>,
    rail: bool,
    resize_handle: bool,
    k: &Theme,
) -> Vec<El> {
    let curve = ctx.side_anim();
    let open = ctx.state.open_mobile;
    let full = ctx.config.full_screen_on_mobile;
    let wrapper_width = if full && ctx.state.measured_width > 0.0 {
        ctx.state.measured_width
    } else {
        ctx.config.container_width.unwrap_or(ctx.config.viewport_width)
    };
    let nav_width = if full { wrapper_width } else { ctx.expanded_width() };

    // Backdrop.
    let backdrop = el()
        .key(ctx.keyed("backdrop"))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(k.recessed)
        .animated_changes()
        .frame_motion(Anim::INSTANT)
        .opacity(if open && !full { 0.8 } else { 0.0 })
        .opacity_motion(curve)
        .a11y_hidden()
        .on_press(ctx.set_open_mobile_handler(false));
    let backdrop = if open { backdrop } else { backdrop.inert() };
    let backdrop = backdrop.paint_order(40);

    // Navigation sheet.
    let mut nav_anim = curve;
    let mut completion = None;
    if let (Some(armed), Some(cb)) = (ctx.state.armed_mobile, ctx.on_open_complete.clone()) {
        let access = ctx.access.clone();
        nav_anim = curve.completion(if armed { 2 } else { 1 });
        completion = Some((access, cb));
    }
    let offset = if open {
        0.0
    } else if ctx.side() == SidebarSide::Left {
        -nav_width
    } else {
        nav_width
    };
    let mut nav = col()
        .key(ctx.keyed("nav"))
        .role("navigation")
        .label("Navigation")
        .fill(k.base)
        .clip_rounded(0.0)
        .animated_changes()
        .offset(offset, 0.0)
        .offset_motion(nav_anim)
        .frame_motion(Anim::INSTANT)
        .paint_order(50);
    nav = if full {
        nav.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    } else {
        match ctx.side() {
            SidebarSide::Left => nav.pin(Some(0.0), Some(0.0), None, Some(0.0)).w(nav_width),
            SidebarSide::Right => nav.pin(None, Some(0.0), Some(0.0), Some(0.0)).w(nav_width),
        }
    };
    if !full {
        nav = nav.border_sides([0.0, 1.0, 0.0, 0.0], k.line).border_layout();
    }
    if !open {
        nav = nav.inert().a11y_hidden();
    } else {
        nav = nav.on_escape_handler(ctx.set_open_mobile_handler(false));
    }
    if let Some((access, cb)) = completion {
        nav = nav.on_anim_complete_handler(move |mut s, token, finished, tx| {
            if !finished {
                return;
            }
            {
                let st = access(s.reborrow());
                if st.armed_mobile.is_none() {
                    return;
                }
                st.armed_mobile = None;
            }
            cb(token == 2).call(s, tx);
        });
    }
    nav = nav.children(header).children(body);
    if let Some(footer) = footer {
        nav = nav.child(footer);
    }
    if rail {
        nav = nav.child(SidebarRail::new(ctx).build(k));
    }
    if resize_handle {
        nav = nav.child(SidebarResizeHandle::new(ctx).build(k));
    }
    let _ = curve;
    vec![backdrop, nav]
}
