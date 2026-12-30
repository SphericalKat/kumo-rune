//! Sidebar navigation with collapsible groups, icon mode, peeking, sliding views and a mobile sheet.

mod chrome;
mod menu;
mod scroll;

pub use chrome::*;
#[allow(unused_imports)]
pub use menu::*;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::LazyLock;

use rune::{Anim, AnimExt, BoolHandler, Curve, Easing, El, Live, Tx, TxHandler, col, el, row};
use rune_headless::Lens;

use crate::Theme;
use crate::base::{EASE, On, landed, on};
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
    /// Scrolls the item to the top of the sidebar viewport.
    Start,
    /// Puts the item in the middle of the sidebar viewport.
    Center,
    /// Scrolls the item to the bottom of the sidebar viewport.
    End,
    /// Scrolls only when the item is outside the viewport.
    #[default]
    Auto,
}

/// How the sidebar looks and behaves. Set it on the [`Sidebar`] and on its [`SidebarContext`].
#[derive(Clone, Debug)]
///
/// See [`Sidebar`] for an example.
pub struct SidebarConfig {
    /// The look of the sidebar. Sidebar by default.
    pub variant: SidebarVariant,
    /// What happens when the sidebar closes. Icon by default.
    pub collapsible: SidebarCollapsible,
    /// Which edge holds the sidebar. Left by default.
    pub side: SidebarSide,
    /// Makes the expanded width follow `SidebarState::width` and lets the resize handle change it. Off by default.
    pub resizable: bool,
    /// The narrowest width the resize handle allows, in points. 200 by default.
    pub min_width: f32,
    /// The widest width the resize handle allows, in points. 480 by default.
    pub max_width: f32,
    /// Opens the collapsed sidebar while the pointer is over it or focus is inside it on desktop. Off by default.
    pub peekable: bool,
    /// How long the expand, collapse and fold animations take, in milliseconds. 250 by default.
    pub animation_ms: f32,
    /// The window width below which the sidebar becomes a mobile sheet. 768 by default.
    pub mobile_breakpoint: f32,
    /// Makes the mobile sheet fill its container's width and hides the backdrop. Off by default.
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
            animation_ms: 250.0,
            mobile_breakpoint: 768.0,
            full_screen_on_mobile: false,
            viewport_width: 1280.0,
            container_width: None,
        }
    }
}

impl SidebarConfig {
    /// Starts with the default settings: Sidebar variant, Icon collapsible, left side and a 250 ms animation.
    pub fn new() -> SidebarConfig {
        SidebarConfig::default()
    }

    /// Sets the look of the sidebar. Sidebar by default.
    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets what happens when the sidebar closes. Icon by default.
    pub fn collapsible(mut self, collapsible: SidebarCollapsible) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Sets which edge holds the sidebar. Left by default.
    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    /// Makes the expanded width follow `SidebarState::width` and lets the resize handle change it. Off by default.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// The narrowest width the resize handle allows, in points. 200 by default.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// The widest width the resize handle allows, in points. 480 by default.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    /// Opens the collapsed sidebar while the pointer is over it or focus is inside it on desktop. Off by default.
    pub fn peekable(mut self, peekable: bool) -> Self {
        self.peekable = peekable;
        self
    }

    /// How long the expand, collapse and fold animations take, in milliseconds. 250 by default.
    pub fn animation_ms(mut self, ms: f32) -> Self {
        self.animation_ms = ms;
        self
    }

    /// The window width below which the sidebar becomes a mobile sheet. 768 by default.
    pub fn mobile_breakpoint(mut self, width: f32) -> Self {
        self.mobile_breakpoint = width;
        self
    }

    /// Makes the mobile sheet fill its container's width and hides the backdrop. Off by default.
    pub fn full_screen_on_mobile(mut self, full: bool) -> Self {
        self.full_screen_on_mobile = full;
        self
    }

    /// The window width, compared with `mobile_breakpoint` to choose the mobile sheet. 1280 by default.
    pub fn viewport_width(mut self, width: f32) -> Self {
        self.viewport_width = width;
        self
    }

    /// The width of the container a full-screen mobile sheet fills, until the wrapper is measured.
    pub fn container_width(mut self, width: f32) -> Self {
        self.container_width = Some(width);
        self
    }
}

/// The open state, width and mobile sheet of a sidebar. Your state owns one of these.
#[derive(Clone)]
///
/// See [`Sidebar`] for an example.
pub struct SidebarState {
    open: bool,
    width: f32,
    peeking: bool,
    open_mobile: bool,
    resizing: bool,
    pointer_in_peek: bool,
    armed_open: Option<bool>,
    armed_mobile: Option<bool>,
    /// The control that had focus when the mobile sheet opened.
    return_focus: Option<String>,
    keyboard_expanded: HashSet<String>,
    auto_scroll_pending: HashSet<String>,
    pending_scroll: Option<(String, SidebarScrollAlign)>,
    measured_width: f32,
    /// The scroll state of each content part, by the sliding view it belongs to.
    scrolls: Rc<RefCell<HashMap<String, ContentScroll>>>,
    /// How much of each folding part shows, by key.
    folds: Rc<RefCell<HashMap<String, Live<f32>>>>,
    /// How far the text and icon of each menu item have gone to the focus colour, by key.
    focus_inks: Rc<RefCell<HashMap<String, Live<f32>>>>,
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
            return_focus: None,
            keyboard_expanded: HashSet::new(),
            auto_scroll_pending: HashSet::new(),
            pending_scroll: None,
            measured_width: 0.0,
            scrolls: Rc::default(),
            folds: Rc::default(),
            focus_inks: Rc::default(),
        }
    }
}

impl SidebarState {
    /// Open on the desktop, closed on mobile. It is 256 points wide when resizable.
    pub fn new() -> SidebarState {
        SidebarState::default()
    }

    /// Whether the desktop sidebar is open. On mobile the sheet has its own flag.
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

    /// The expanded width in points for a resizable sidebar. 256 by default.
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Sets the width in points for a resizable sidebar. It does not clamp to `min_width` or `max_width`.
    pub fn set_width(&mut self, width: f32) {
        self.width = width;
    }

    /// Whether the mobile sheet is open.
    pub fn is_open_mobile(&self) -> bool {
        self.open_mobile
    }

    /// Opens or closes the mobile sheet.
    pub fn set_open_mobile(&mut self, open: bool) {
        self.open_mobile = open;
        self.armed_mobile = Some(open);
    }

    /// Whether the sidebar is peeking open while collapsed.
    pub fn is_peeking(&self) -> bool {
        self.peeking
    }

    /// The status from the desktop open and peek flags. On mobile, use [`SidebarContext::status`].
    pub fn status(&self) -> SidebarStatus {
        if self.peeking {
            SidebarStatus::Peeking
        } else if self.open {
            SidebarStatus::Expanded
        } else {
            SidebarStatus::Collapsed
        }
    }

    /// Whether someone is dragging the resize handle.
    pub fn is_resizing(&self) -> bool {
        self.resizing
    }

    /// Scrolls the item tagged `id` to the middle of the sidebar.
    pub fn scroll_to_item(&mut self, id: impl Into<String>) {
        self.pending_scroll = Some((id.into(), SidebarScrollAlign::Center));
    }

    /// Scrolls the item tagged `id` into view with `align`.
    pub fn scroll_to_item_align(&mut self, id: impl Into<String>, align: SidebarScrollAlign) {
        self.pending_scroll = Some((id.into(), align));
    }

    /// Scrolls the item tagged `id` into view only when it is outside the viewport.
    pub fn scroll_item_into_view(&mut self, id: impl Into<String>) {
        self.pending_scroll = Some((id.into(), SidebarScrollAlign::Auto));
    }
}

pub(crate) const SIDEBAR_EASE: Easing = Easing::cubic(0.77, 0.0, 0.175, 1.0);
/// [`SIDEBAR_EASE`] squared, for content that opens or shuts. See [`SidebarContext::fold_clip`].
static FOLD_OPEN: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| fold_stops(|e| e * e));
static FOLD_SHUT: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| fold_stops(|e| 1.0 - (1.0 - e) * (1.0 - e)));

fn fold_stops(shown: impl Fn(f32) -> f32) -> Vec<[f32; 2]> {
    (0..=64u8).map(|i| f32::from(i) / 64.0).map(|x| [x, shown(SIDEBAR_EASE.eval(x))]).collect()
}

pub(crate) const SIDEBAR_WIDTH: f32 = 260.0;
pub(crate) const SIDEBAR_ICON_WIDTH: f32 = 57.0;

/// A snapshot of the sidebar's state and configuration, shared by its parts.
#[derive(Clone)]
///
/// See [`Sidebar`] for an example.
pub struct SidebarContext {
    key: Rc<str>,
    /// The sidebar state as it was when the context was built.
    pub state: SidebarState,
    /// The configuration the sidebar was built with.
    pub config: SidebarConfig,
    pub(crate) access: Lens<SidebarState>,
    pub(crate) on_open_change: Option<On<bool>>,
    pub(crate) on_open_complete: Option<On<bool>>,
    pub(crate) on_width_change: Option<On<f32>>,
    pub(crate) is_mobile: bool,
    status: SidebarStatus,
}

impl SidebarContext {
    /// The key that names the sidebar and prefixes its parts' keys.
    pub fn key(&self) -> &str {
        &self.key
    }

    pub(crate) fn keyed(&self, suffix: &str) -> String {
        format!("{}-{suffix}", self.key)
    }

    /// The status on screen. On mobile it is Expanded when the sheet is open and Collapsed otherwise.
    pub fn status(&self) -> SidebarStatus {
        self.status
    }

    /// Whether the sidebar shows its collapsed styling. On mobile this is whether the sheet is shut.
    pub fn is_collapsed(&self) -> bool {
        self.status == SidebarStatus::Collapsed
    }

    /// Whether the sidebar is open: the mobile sheet on mobile, the desktop sidebar otherwise.
    pub fn is_open(&self) -> bool {
        if self.is_mobile { self.state.open_mobile } else { self.state.open }
    }

    /// Whether `viewport_width` is below `mobile_breakpoint`.
    pub fn is_mobile(&self) -> bool {
        self.is_mobile
    }

    pub fn variant(&self) -> SidebarVariant {
        self.config.variant
    }

    pub fn side(&self) -> SidebarSide {
        self.config.side
    }

    pub fn peekable(&self) -> bool {
        self.config.peekable
    }

    /// The animation duration in seconds, converted from `animation_ms`.
    pub fn animation(&self) -> f32 {
        self.config.animation_ms / 1000.0
    }

    /// The open width in points: `state.width` when resizable, otherwise 260 points.
    pub fn expanded_width(&self) -> f32 {
        if self.config.resizable {
            self.state.width.max(self.config.min_width).min(self.config.max_width)
        } else {
            SIDEBAR_WIDTH
        }
    }

    /// The closed width in points: 57 for Icon, 0 for Offcanvas and 260 for None.
    pub fn collapsed_width(&self) -> f32 {
        match self.config.collapsible {
            SidebarCollapsible::Icon => SIDEBAR_ICON_WIDTH,
            SidebarCollapsible::Offcanvas => 0.0,
            SidebarCollapsible::None => SIDEBAR_WIDTH,
        }
    }

    /// The width of the bar in points: the expanded width when open, otherwise the collapsed width.
    pub fn rail_width(&self) -> f32 {
        if self.state.open { self.expanded_width() } else { self.collapsed_width() }
    }

    /// The width of the scrolling content in points: expanded while open or peeking, collapsed otherwise.
    pub fn content_width(&self) -> f32 {
        if self.state.open || self.state.peeking { self.expanded_width() } else { self.collapsed_width() }
    }

    /// The horizontal border width in points: 1 for Sidebar, 2 for Floating and 0 for Inset.
    pub fn border_horizontal(&self) -> f32 {
        match self.config.variant {
            SidebarVariant::Sidebar => 1.0,
            SidebarVariant::Floating => 2.0,
            SidebarVariant::Inset => 0.0,
        }
    }

    /// The content width minus the horizontal border, never below 0.
    pub fn content_inner_width(&self) -> f32 {
        (self.content_width() - self.border_horizontal()).max(0.0)
    }

    /// The sidebar's own 250 ms curve, or none while the edge is being dragged.
    pub(crate) fn side_anim(&self) -> Anim {
        if self.state.resizing { Anim::INSTANT } else { self.side_curve() }
    }

    /// The sidebar's width curve without the drag override.
    pub(crate) fn side_curve(&self) -> Anim {
        Curve::tween_proportional(self.animation(), SIDEBAR_EASE)
    }

    /// Clips `content` inside a part whose height folds with [`Self::side_curve`].
    ///
    /// Kumo folds with `grid-template-rows: 0fr`. CSS applies the fraction twice: the part keeps `f` of its
    /// height, and the content shows only `f * f` of it.
    pub(crate) fn fold_clip(&self, key: String, shown: bool, content: El) -> El {
        let target = if shown { 1.0 } else { 0.0 };
        let mut folds = self.state.folds.borrow_mut();
        let live = folds.entry(key).or_insert_with(|| Live::new(target));
        live.set(target);
        let easing = Easing::Piecewise(if shown { FOLD_OPEN.as_slice() } else { FOLD_SHUT.as_slice() });
        content
            .clip_rounded(0.0)
            .origin(0.5, 0.0)
            .live_h_frac(live.smooth_with(Curve::tween_proportional(self.animation(), easing)))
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

    pub(crate) fn set_open_mobile_handler(&self, open: bool) -> TxHandler {
        let (access, cb, is_mobile) = (self.access.clone(), self.on_open_change.clone(), self.is_mobile);
        TxHandler::from_erased(move |mut s, tx| {
            {
                let st = access(s.reborrow());
                st.open_mobile = open;
                if is_mobile {
                    st.armed_mobile = Some(open);
                }
            }
            if is_mobile && let Some(cb) = &cb {
                cb(open).call(s, tx);
            }
        })
    }

    /// Shuts the mobile sheet with Escape or a press outside it, and gives focus back.
    fn dismiss_handler(&self) -> TxHandler {
        let (access, shut) = (self.access.clone(), self.set_open_mobile_handler(false));
        TxHandler::from_erased(move |mut s, tx| {
            let to = access(s.reborrow()).return_focus.take();
            shut.call(s, tx);
            if let Some(to) = to {
                tx.focus(to, tx.by_keys());
            }
        })
    }

    /// A control's press handler that opens the peek of a closed, peekable sidebar on a wide window.
    pub fn start_peek_handler(&self) -> TxHandler {
        let (access, peekable, is_mobile) = (self.access.clone(), self.config.peekable, self.is_mobile);
        TxHandler::from_erased(move |mut s, _tx| {
            let st = access(s.reborrow());
            if peekable && !st.open && !is_mobile {
                st.peeking = true;
            }
        })
    }

    /// A control's press handler that closes the peek.
    pub fn stop_peek_handler(&self) -> TxHandler {
        let access = self.access.clone();
        TxHandler::from_erased(move |mut s, _tx| {
            access(s.reborrow()).peeking = false;
        })
    }

    /// A control's press handler that toggles the sidebar, or the mobile sheet on a narrow window. It ends a peek.
    pub fn toggle_handler(&self) -> TxHandler {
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
///
/// Keep the [`SidebarState`] in your app state, and read [`Sidebar::context`] before you build its parts.
///
/// ```
/// # use kumo_rune::{
/// #     Sidebar, SidebarConfig, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader, SidebarMenu,
/// #     SidebarMenuButton, SidebarMenuCollapsible, SidebarMenuSub, SidebarMenuSubButton, SidebarState,
/// #     SidebarTrigger, Text, Theme, Ui, icons,
/// # };
/// struct App { ui: Ui, sidebar: SidebarState, compute: bool }
/// let app = App {
///     ui: Ui::new(|s: &mut App| &mut s.ui),
///     sidebar: SidebarState::new(),
///     compute: false,
/// };
/// let k = Theme::light();
/// let sidebar = Sidebar::new("app", &app.sidebar, |s: &mut App| &mut s.sidebar, SidebarConfig::new());
/// let ctx = sidebar.context();
/// let header = SidebarHeader::new(&ctx).child(Text::new("Acme").build(k)).build(k);
/// let menu = SidebarMenu::new(&ctx)
///     .child(SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k))
///     .child(
///         SidebarMenuCollapsible::new(&app.ui, &ctx, "compute", app.compute)
///             .trigger(SidebarMenuButton::new(&ctx, "Compute").icon(&icons::CODE).chevron(app.compute))
///             .content(SidebarMenuSub::new(&ctx).child(SidebarMenuSubButton::new(&ctx, "Workers").build(k)).build(k))
///             .on_toggle(|s: &mut App, open| s.compute = open)
///             .build(k),
///     )
///     .build(k);
/// let group = SidebarGroup::new(&ctx).child(menu).build(k);
/// let body = SidebarContent::new(&ctx).child(group).build(k);
/// let trigger = SidebarTrigger::new(&ctx).build(k);
/// let footer = SidebarFooter::new(&ctx).child(trigger).build(k);
/// let _ = sidebar
///     .header(header)
///     .body(body)
///     .footer(footer)
///     .main(Text::new("Page content").build(k))
///     .build(k);
/// ```
pub struct Sidebar<'a> {
    key: String,
    state: &'a SidebarState,
    config: SidebarConfig,
    access: Lens<SidebarState>,
    header: Option<El>,
    body: Vec<El>,
    footer: Option<El>,
    main: Vec<El>,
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
            resize_handle: false,
            on_open_change: None,
            on_open_complete: None,
            on_width_change: None,
        }
    }

    /// The element at the top of the sidebar, above its body.
    pub fn header(mut self, header: El) -> Self {
        self.header = Some(header);
        self
    }

    /// A child between the header and the footer: content, loading rows or sliding views.
    pub fn body(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    /// The element at the bottom of the sidebar.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// A sibling beside the sidebar: the page's main content.
    pub fn main(mut self, main: El) -> Self {
        self.main.push(main);
        self
    }

    /// Adds the drag and keyboard resize handle. It shows only when `SidebarConfig::resizable` is true.
    pub fn resize_handle(mut self) -> Self {
        self.resize_handle = true;
        self
    }

    /// Runs with the new open state when someone opens or closes the sidebar or its mobile sheet.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change = Some(on(f));
        self
    }

    /// Runs when the open or close transition settles.
    pub fn on_open_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_complete = Some(on(f));
        self
    }

    /// Runs with the new width in points when someone resizes the sidebar with pointer or keyboard.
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
        let state = self.state.clone();
        let ctx = SidebarContext {
            key: Rc::from(self.key.into_boxed_str()),
            state,
            config: self.config,
            access: self.access,
            on_open_change: self.on_open_change,
            on_open_complete: self.on_open_complete,
            on_width_change: self.on_width_change,
            is_mobile,
            status,
        };
        let main: Vec<El> = self.main;
        let wrapper_key = ctx.keyed("wrapper");
        let mut wrapper = row().key(wrapper_key).w_full().h_full().min_h(0.0).items_start();
        if ctx.config.variant == SidebarVariant::Inset {
            wrapper = wrapper.fill(k.recessed);
        }
        if ctx.state.resizing {
            wrapper = wrapper.unselectable();
        }
        let mut mut_wrapper = wrapper;
        // The scroll request is performed after layout, when the target item has a rectangle.
        if let Some((id, align)) = &ctx.state.pending_scroll {
            let (access, item, align) = (ctx.access.clone(), ctx.item_key(id), *align);
            let viewport = ctx.viewport_key();
            mut_wrapper = mut_wrapper.on_layout_handler(rune::LayoutHandler::from_erased(
                move |mut s, _rect: [f32; 4], tx: &mut Tx| {
                    if access(s.reborrow()).pending_scroll.take().is_none() {
                        tx.live_only();
                        return;
                    }
                    scroll::glide_to(tx, viewport.clone(), item.clone(), align);
                },
            ));
        }
        if ctx.config.full_screen_on_mobile {
            let access = ctx.access.clone();
            mut_wrapper = mut_wrapper.chain_on_layout_handler(rune::LayoutHandler::from_erased(
                move |mut s, rect: [f32; 4], tx: &mut Tx| {
                    let st = access(s.reborrow());
                    if (st.measured_width - rect[2]).abs() > 0.01 {
                        st.measured_width = rect[2];
                    } else {
                        tx.live_only();
                    }
                },
            ));
        }
        if ctx.config.collapsible == SidebarCollapsible::None {
            let aside = build_uncollapsible(&ctx, self.header, self.body, self.footer, k);
            match ctx.config.side {
                SidebarSide::Left => mut_wrapper.child(aside).children(main),
                SidebarSide::Right => mut_wrapper.children(main).child(aside),
            }
        } else if ctx.is_mobile {
            let sheets = build_mobile(&ctx, self.header, self.body, self.footer, self.resize_handle, k);
            mut_wrapper.children(sheets).children(main)
        } else {
            let aside = build_desktop(&ctx, self.header, self.body, self.footer, self.resize_handle, k);
            match ctx.config.side {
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
        let peekable = ctx.config.peekable;
        peek_zone = peek_zone
            .on_hover_change_handler(BoolHandler::from_erased(move |mut s, inside, tx| {
                let st = hover_access(s.reborrow());
                st.pointer_in_peek = inside;
                let was_peeking = st.peeking;
                if inside {
                    if peekable && !st.open {
                        st.peeking = true;
                    }
                } else if st.peeking {
                    st.peeking = false;
                }
                if st.peeking == was_peeking {
                    tx.live_only();
                }
            }))
            .on_focus_within_change_handler(BoolHandler::from_erased(move |mut s, inside, tx| {
                let st = focus_access(s.reborrow());
                let was_peeking = st.peeking;
                if inside {
                    if peekable && !st.open && !st.peeking {
                        st.peeking = true;
                    }
                } else if st.peeking && !st.pointer_in_peek {
                    st.peeking = false;
                }
                if st.peeking == was_peeking {
                    tx.live_only();
                }
            }));
    }
    peek_zone = peek_zone.children(header).children(body);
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

    let backdrop = el()
        .key(ctx.keyed("backdrop"))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(k.recessed)
        .animated_changes()
        .instant_entrances()
        .frame_motion(Anim::INSTANT)
        .opacity(if open && !full { 0.8 } else { 0.0 })
        .opacity_motion(curve)
        .a11y_hidden()
        .on_press(ctx.dismiss_handler());
    let backdrop = if open { backdrop } else { backdrop.inert() };
    let backdrop = backdrop.paint_order(40);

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
        .instant_entrances()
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
        let (access, scope) = (ctx.access.clone(), ctx.keyed("nav"));
        // This part is there only while the sheet is open, so its first layout is the moment the sheet opens.
        let opened = el().key(ctx.keyed("opened")).absolute(0.0, 0.0).size(1.0, 1.0).inert().a11y_hidden();
        nav = nav.on_escape_handler(ctx.dismiss_handler()).child(opened.on_layout_handler(
            rune::LayoutHandler::from_erased(move |mut s, _rect: [f32; 4], tx: &mut Tx| {
                access(s.reborrow()).return_focus = tx.focused().map(str::to_owned);
                tx.focus_next_in(scope.clone(), tx.focus_visible());
                tx.live_only();
            }),
        ));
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
    nav = nav.children(header.map(landed)).children(body.into_iter().map(landed));
    if let Some(footer) = footer {
        nav = nav.child(landed(footer));
    }
    if resize_handle {
        nav = nav.child(landed(SidebarResizeHandle::new(ctx).build(k)));
    }
    vec![backdrop, nav]
}
