#![forbid(unsafe_code)]
//! Kumo components and the layout helpers they use, drawn with Rune.
//!
//! kumo-rune ports Cloudflare's Kumo design system to Rune apps.
//! Keep one [`Ui`] in your app state, take a [`Theme`] from the system setting, and pass a `layer`
//! list to the components that open popups.
//! Draw your page with [`root`] so popups sit above it and people can select page text.
//! The crate also provides the `artifacts` block for browsing repositories, the chart widgets,
//! and the text styles in [`type_`].

pub mod artifacts;
mod base;
mod blocks;
mod button;
mod chart;
mod checkbox;
mod choice;
mod clipboard;
mod code;
mod date;
mod dialog;
mod display;
mod dropdown;
mod field;
mod flow;
pub mod icons;
mod input;
mod input_area;
mod input_group;
mod loader;
mod logo;
mod nav;
mod palette;
mod place;
mod popup;
mod radio;
mod select;
mod sensitive;
mod sheet_swipe;
mod sidebar;
mod slider;
mod suggest;
mod switch;
mod table;
mod tags;
mod theme;
mod toast;
mod toolbar;
pub mod type_;
mod ui;

pub use artifacts::{ArtifactsData, ArtifactsError, ArtifactsOptions, ArtifactsState, Location};
pub use base::{Anchor, Modality, Size, say, say_pretty, smooth_scroll};
pub use blocks::{DeleteResource, DeleteState, PageHeader, ResourceListPage};
pub use button::{Button, ButtonGroup, ButtonVariant};
pub use chart::{
    BubbleMap, ChartKind, ChartLegend, ChartPalette, ChartTooltip, ChoroplethMap, FollowCursor, GeoView, GlobeMap,
    GlobeMarker, GlobeState, LegendItem, LinkColor, MapColors, MapFeature, MapGeoJson, MapProjection, MapTooltip,
    MarkerLineStyle, NodeLabelLayout, PieChart, PieSlice, PieTooltipParams, SankeyChart, SankeyLink, SankeyNode,
    SankeyTooltipParams, Semantic, Sequential, TextColor, TimeseriesChart, TimeseriesData, TimeseriesMarker,
    TimeseriesThreshold, TooltipMode, TooltipValue, format_number,
};
pub use checkbox::{Checkbox, CheckboxAppearance, CheckboxGroup};
pub use clipboard::{ClipboardText, ClipboardTooltip, InlineCopyText};
pub use code::{Code, CodeLang, CodeVariant, Token};
pub use date::{CaptionLayout, DateMode, DatePicker, DatePickerState, NavLayout, WeekNumberLabels};
pub use dialog::{
    Dialog, DialogSize, LayerDialog, LayerDialogAction, LayerDialogAlign, LayerDialogSize, SwipeDirection,
};
pub use display::{
    Badge, BadgeVariant, Banner, BannerAction, BannerActionVariant, BannerVariant, Breadcrumbs, Empty, Grid,
    GridVariant, LayerCard, Link, LinkVariant, Meter, StatusDot, TableOfContents, TableOfContentsActive, Text,
    TocGroup, kbd, surface,
};
pub use dropdown::{Dropdown, DropdownItem, IntoTrigger, Submenu};
pub use field::{Field, FieldError, Label};
pub use flow::{Flow, FlowAlign, FlowAnchor, FlowList, FlowNode, FlowOrientation, FlowParallel, FlowParallelAlign};
pub use input::{Input, pressable};
pub use input_area::InputArea;
pub use input_group::{InputGroup, search_input};
pub use loader::{Loader, SkeletonLine, SkeletonVariant};
pub use logo::{CloudflareLogo, CloudflareLogoColor, CloudflareLogoVariant, PoweredByCloudflare, cloudflare_logo_svg};
pub use nav::{Collapsible, PageSelector, PageState, Pagination, PaginationLabels, Parts, Tabs};
pub use palette::{
    CommandPalette, CommandPaletteDialog, CommandPalettePanel, HighlightRange, HighlightedText, ResultItem,
};
pub use popup::{Popover, Tooltip, TrackCursorAxis};
pub use radio::{RadioAppearance, RadioControlPosition, RadioGroup};
pub use rune_headless::{DateLabels, DateRange, DateValue, Placement, SelectState, Weekday};
pub use select::{Select, SelectOption};
pub use sensitive::SensitiveInput;
pub use sidebar::*;
pub use slider::{Slider, ThumbAlignment, ThumbCollision};
pub use suggest::{AutoHighlight, Autocomplete, Combobox, SuggestMode, SuggestState};
pub use switch::{Switch, SwitchGroup};
pub use table::{CheckCell, CheckHead, Column, ResizeHandle, StickySide, Table, TableLayout};
pub use tags::{TagInput, TagInputState};
pub use theme::{
    ChartTheme, ColorScheme, ColorSchemePair, ContrastLevel, Polarity, SyntaxTheme, Theme, ThemeEngine, ThemeFamily,
    ThemePreset, Words,
};
pub use toast::{Toast, ToastAction, ToastPriority, ToastVariant, toasts};
pub use toolbar::{Toolbar, ToolbarOrientation};
pub use ui::Ui;

/// The window's root: `page` fills it, and the popups that components pushed into `layer` sit on top.
///
/// Colours and layout changes land at once, as Kumo's do. For motion of your own inside the page, call
/// [`rune::El::animated_changes`] on the element that moves.
///
/// People can select text by dragging, as on a web page, except inside buttons, links and other things to press.
/// The highlight fits a dark page when `page` has a dark fill. Call [`rune::El::unselectable`] to keep text out.
pub fn root(page: rune::El, layer: Vec<rune::El>) -> rune::El {
    let highlight = base::page_highlight(page.vis.fill.a > 0.0 && page.vis.fill.luminance() < 0.2);
    root_with_highlight(page, layer, highlight)
}

/// Like [`root`], using `k`'s [`Theme::selection_page`] colour for page text selection.
pub fn root_themed(page: rune::El, layer: Vec<rune::El>, k: &Theme) -> rune::El {
    root_with_highlight(page, layer, k.selection_page)
}

fn root_with_highlight(mut page: rune::El, mut layer: Vec<rune::El>, highlight: rune::Color) -> rune::El {
    base::finish_tree(&mut page, highlight);
    let mut page = page.instant_changes().hover_motion_within(rune::Anim::INSTANT, rune::Anim::INSTANT);
    if page.key_ref().is_none() {
        page = page.key("kumo-page");
    }
    let watches = base::prepare_layer(&mut layer, highlight);
    layer.extend(popup::orphans());
    if cfg!(target_arch = "wasm32") {
        layer.push(first_fade());
    }
    let mut layer = base::order_layers(layer);
    if layer.len() > 1 {
        layer.insert(0, paint_order_keeper());
    }
    let layer = layer.into_iter().map(base::watch_keys);
    let root = rune_headless::root(base::watch_focus(page), layer);
    let root = base::watch_presses(base::watch_keys(root)).selection_group(true);
    watches.into_iter().fold(root, |root, watch| root.chain_on_pointer_move_local_handler(watch))
}

/// An empty element whose two children paint in reverse order.
///
/// Rune finds the top one of several open dialogs by paint order, but drops that order while it equals the
/// tree order and compares storage slots instead. A dialog that opens into a reused slot then ranks below
/// the one it covers, and Escape and presses go to the wrong dialog. This element keeps the two orders
/// different, so that Rune keeps the paint order.
fn paint_order_keeper() -> rune::El {
    let dot = || rune::el().absolute(0.0, 0.0).size(0.0, 0.0);
    rune::el()
        .key("paint-order")
        .absolute(0.0, 0.0)
        .size(0.0, 0.0)
        .inert()
        .a11y_hidden()
        .child(dot())
        .child(dot().paint_order(-1))
}

/// A see-through point that Rune draws as a group from the first frame on.
///
/// A browser takes a frame or two to accept what Rune needs for the first see-through group, and Rune draws that group
/// opaque until then. Without this point, the first popup of a page shows finished for one frame before it fades in.
fn first_fade() -> rune::El {
    let dot = || rune::el().absolute(0.0, 0.0).size(1.0, 1.0).fill(rune::Color::BLACK.alpha(0.003));
    rune::el()
        .key("first-fade")
        .absolute(0.0, 0.0)
        .size(1.0, 1.0)
        .inert()
        .a11y_hidden()
        .opacity(0.5)
        .child(dot())
        .child(dot())
}

#[cfg(test)]
mod press_tests {
    use rune::el::ElFlags;
    use rune::el::data::PressVisualExtra;
    use rune::{Anim, Curve, El, TextEdit, el};

    use super::*;

    struct TestApp {
        ui: Ui,
        sidebar: SidebarState,
    }

    fn is_inert(e: &El) -> bool {
        e.flags.has(ElFlags::INERT)
    }

    fn press_extra(e: &El) -> Option<&PressVisualExtra> {
        e.cold.rare_get().and_then(|r| r.data.iter().find_map(|d| d.downcast_ref::<PressVisualExtra>()))
    }

    fn has_press_scale(e: &El) -> bool {
        e.handlers.get().is_some_and(|h| h.has_press_scale())
    }

    fn has_press_group(e: &El) -> bool {
        press_extra(e).is_some_and(|p| p.press_group)
    }

    fn has_group_press(e: &El) -> bool {
        press_extra(e).is_some_and(|p| p.group_press)
    }

    fn has_any_press(e: &El) -> bool {
        e.vis.tracks_press() || has_press_scale(e)
    }

    fn walk(e: &El, parent_inert: bool, parent_press_group: bool, f: &mut impl FnMut(&El, bool, bool)) {
        let inert = parent_inert || is_inert(e);
        f(e, inert, parent_press_group);
        let pg = parent_press_group || has_press_group(e);
        for child in &e.children {
            walk(child, inert, pg, f);
        }
    }

    fn assert_press_tree_valid(name: &str, root: &El) {
        let mut any_press = false;
        walk(root, false, false, &mut |e, inert, ancestor_pg| {
            assert!(
                !(inert && has_any_press(e)),
                "{name}: inert node (key={:?}) must not carry press feedback",
                e.key_ref()
            );
            assert!(
                !(has_press_group(e) && has_group_press(e)),
                "{name}: node (key={:?}) must not set both press_group and group_press",
                e.key_ref()
            );
            if has_group_press(e) {
                assert!(
                    ancestor_pg,
                    "{name}: group_press node (key={:?}) has no enclosing press_group ancestor",
                    e.key_ref()
                );
            }
            if has_any_press(e) {
                any_press = true;
            }
        });
        assert!(any_press, "{name}: expected at least one node with press feedback");
    }

    fn assert_no_press_feedback(name: &str, root: &El) {
        walk(root, false, false, &mut |e, _, _| {
            assert!(!has_any_press(e), "{name}: node (key={:?}) must not have press feedback", e.key_ref());
            assert!(!has_press_group(e), "{name}: node (key={:?}) must not set press_group", e.key_ref());
            assert!(!has_group_press(e), "{name}: node (key={:?}) must not set group_press", e.key_ref());
        });
    }

    fn find_by_key<'a>(e: &'a El, key: &str) -> Option<&'a El> {
        if e.key_ref() == Some(key) {
            return Some(e);
        }
        e.children.iter().find_map(|c| find_by_key(c, key))
    }

    #[test]
    fn row_fill_press_tint_is_not_inert() {
        let motion = Curve::tween_proportional(0.1, base::EASE);
        for k in [Theme::light(), Theme::dark()] {
            for (name, e) in [
                ("row_fill_press", base::row_fill_press(el(), true, k.tint, k.interact, motion)),
                ("row_fill_steady_press", base::row_fill_steady_press(el(), true, k.tint, k.interact, motion)),
                ("row_fill_press_instant", base::row_fill_press(el(), true, k.tint, k.interact, Anim::INSTANT)),
            ] {
                assert_press_tree_valid(name, &e);
            }
        }
    }

    #[test]
    fn switch_and_switch_group_press_invariants() {
        for k in [Theme::light(), Theme::dark()] {
            for on in [false, true] {
                for neutral in [false, true] {
                    let s = Switch::new("Notify", on).text();
                    let s = if neutral { s.neutral() } else { s }.build(k);
                    assert_press_tree_valid("switch", &s);
                }
            }
            let disabled = Switch::new("Notify", true).text().disabled(true).build(k);
            assert_no_press_feedback("switch disabled", &disabled);
            let read_only = Switch::new("Notify", true).text().read_only(true).build(k);
            assert_no_press_feedback("switch read_only", &read_only);

            let group = SwitchGroup::new("Prefs").item("A", true).item("B", false).build(k);
            assert_press_tree_valid("switch group", &group);
            let disabled_group =
                SwitchGroup::new("Prefs").item("A", true).item("B", false).disable_group(true).build(k);
            assert_no_press_feedback("switch group disabled", &disabled_group);
        }
    }

    #[test]
    fn checkbox_and_checkbox_group_press_invariants() {
        for k in [Theme::light(), Theme::dark()] {
            for checked in [false, true] {
                let labelled = Checkbox::new("Agree", checked).build(k);
                assert_press_tree_valid("checkbox labelled", &labelled);

                let bare = Checkbox::new("", checked).build(k);
                assert_press_tree_valid("checkbox bare", &bare);
                assert!(has_press_group(&bare), "bare checkbox should own press_group for its inner visual face");
                assert!(!has_group_press(&bare), "bare checkbox must not set group_press on itself");
                assert!(!has_press_scale(&bare), "bare checkbox outer focus-ring box must not scale");
            }
            let disabled = Checkbox::new("Agree", true).disabled(true).build(k);
            assert_no_press_feedback("checkbox disabled", &disabled);
            let read_only = Checkbox::new("Agree", true).read_only(true).build(k);
            assert_no_press_feedback("checkbox read_only", &read_only);

            let group = CheckboxGroup::new("Items").item("a", "A", true).item("b", "B", false).build(k);
            assert_press_tree_valid("checkbox group list", &group);
            let card_group = CheckboxGroup::new("Items")
                .item("a", "A", true)
                .item("b", "B", false)
                .appearance(CheckboxAppearance::Card)
                .build(k);
            assert_press_tree_valid("checkbox group card", &card_group);
        }
    }

    #[test]
    fn radio_group_press_invariants() {
        for k in [Theme::light(), Theme::dark()] {
            for appearance in [RadioAppearance::List, RadioAppearance::Card, RadioAppearance::Segmented] {
                let group = RadioGroup::new("mode", "Mode", Some(0))
                    .item_appearance(appearance)
                    .option("Alpha")
                    .option("Beta")
                    .build(k);
                assert_press_tree_valid(&format!("radio {appearance:?}"), &group);
            }
        }
    }

    #[test]
    fn slider_press_invariants() {
        for k in [Theme::light(), Theme::dark()] {
            let single = Slider::new("vol", "Volume", 50.0).limits(0.0, 100.0).build(k);
            assert_press_tree_valid("slider single", &single);
            let slider_node = find_by_key(&single, "vol").expect("single slider keyed node");
            assert!(has_press_group(slider_node), "single slider rail must own press_group");
            let mut thumb_pg = false;
            for child in &slider_node.children {
                walk(child, false, false, &mut |e, _, _| {
                    if has_press_group(e) {
                        thumb_pg = true;
                    }
                });
            }
            assert!(!thumb_pg, "single slider thumb must not set press_group");

            let range = Slider::range("range", "Range", 20.0, 80.0).limits(0.0, 100.0).build(k);
            assert_press_tree_valid("slider range", &range);

            let disabled = Slider::new("vol", "Volume", 50.0).limits(0.0, 100.0).disabled(true).build(k);
            assert_no_press_feedback("slider disabled", &disabled);
        }
    }

    #[test]
    fn toolbar_buttons_press_without_scale_and_disabled_buttons_do_not_press() {
        for k in [Theme::light(), Theme::dark()] {
            let enabled = Toolbar::new("Format")
                .button(Button::new("Bold").key("bold"))
                .button(Button::new("Italic").key("italic"))
                .build(k);
            for key in ["bold", "italic"] {
                let btn = find_by_key(&enabled, key).expect("toolbar button");
                assert!(btn.vis.tracks_press(), "toolbar {key} should track press");
                assert!(!has_press_scale(btn), "toolbar {key} must not scale");
            }

            let disabled_bar = Toolbar::new("Format").disabled(true).button(Button::new("Bold").key("bold")).build(k);
            let locked = find_by_key(&disabled_bar, "bold").expect("disabled toolbar button");
            assert_no_press_feedback("disabled toolbar button", locked);

            let disabled_item = Toolbar::new("Format").button(Button::new("Bold").key("bold").disabled(true)).build(k);
            let locked_item = find_by_key(&disabled_item, "bold").expect("disabled toolbar item");
            assert_no_press_feedback("disabled toolbar item", locked_item);

            let edit = TextEdit::default();
            let disabled_group = Toolbar::new("Search")
                .disabled(true)
                .input_group(
                    InputGroup::new(&edit)
                        .start_button(Button::icon_only(&icons::MAGNIFYING_GLASS, "Search").key("ig-start"))
                        .button(Button::new("Go").key("ig-end")),
                )
                .build(k);
            for key in ["ig-start", "ig-end"] {
                let btn = find_by_key(&disabled_group, key).expect("disabled toolbar input_group button");
                assert_no_press_feedback("disabled toolbar input_group button", btn);
            }
        }
    }

    #[test]
    fn sidebar_menu_buttons_use_press_overlay_not_press_fill() {
        let app = TestApp { ui: Ui::new(|s: &mut TestApp| &mut s.ui), sidebar: SidebarState::new() };
        let k = Theme::light();
        let sb = Sidebar::new("sb", &app.sidebar, |s: &mut TestApp| &mut s.sidebar, SidebarConfig::new());
        let ctx = sb.context();
        let btn_wrap = SidebarMenuButton::new(&ctx, "Home").build(k);
        let btn = find_by_key(&btn_wrap, "sb-menu-button-Home").expect("SidebarMenuButton inner button");
        assert!(btn.vis.press().a > 0.0, "SidebarMenuButton must use overlay .press() so focus_fill cannot hide it");
        let sub_wrap = SidebarMenuSubButton::new(&ctx, "Details").build(k);
        let sub = find_by_key(&sub_wrap, "sb-sub-button-Details").expect("SidebarMenuSubButton inner button");
        assert!(sub.vis.press().a > 0.0, "SidebarMenuSubButton must use overlay .press() so focus_fill cannot hide it");
    }

    #[test]
    fn clipboard_visibility_and_sensitive_copy_do_not_scale() {
        let ui = Ui::new(|s: &mut TestApp| &mut s.ui);
        for k in [Theme::light(), Theme::dark()] {
            let mut layer = Vec::new();
            let clip = ClipboardText::new(&ui, "tok", "secret").masked(true).build(k, &mut layer);
            let eye = find_by_key(&clip, "tok-eye").expect("clipboard eye button");
            assert!(eye.vis.tracks_press(), "clipboard eye should track press");
            assert!(!has_press_scale(eye), "clipboard eye must not scale");

            let edit = TextEdit::new("secret");
            let sens = SensitiveInput::new(&ui, "api", &edit, false).build(k);
            let mask = find_by_key(&sens, "mask").expect("sensitive mask");
            assert!(mask.vis.tracks_press(), "sensitive mask should track press");
            assert!(
                mask.vis.cold.get().is_some_and(|c| c.press_fill.is_some()),
                "sensitive mask should use press_fill"
            );
            let copy = find_by_key(&sens, "copy").expect("sensitive copy tab");
            assert!(copy.vis.tracks_press(), "sensitive copy tab should track press");
            assert!(!has_press_scale(copy), "sensitive copy tab must not scale");

            let sens_revealed = SensitiveInput::new(&ui, "api", &edit, true).build(k);
            let toggle = find_by_key(&sens_revealed, "toggle").expect("sensitive revealed eye");
            assert!(has_press_scale(toggle), "sensitive revealed eye should scale on press");
        }
    }

    #[test]
    fn legend_item_with_press_tracks_press() {
        for k in [Theme::light(), Theme::dark()] {
            let item = LegendItem::small("Requests", k.brand, "42").on_press(|_: &mut TestApp| {}).build(k);
            assert!(item.vis.tracks_press(), "interactive legend item should track press");
        }
    }
}

#[cfg(test)]
mod perf_tests {
    use super::*;
    use rune::{Cx, Env, Runtime, ScrollSpec, Spring, col, el, row, text, text_input};

    const DT: f64 = 1.0 / 60.0;
    // Exceeds Rune's 0.25s LIVE_ONLY_CHECK cooldown so every audited step verifies the view.
    const AUDIT_DT: f64 = 0.26;

    struct ScrollPerfApp {
        ui: Ui,
        select: SelectState,
        auto: SuggestState,
        combo: SuggestState,
        dropdown_open: bool,
        popover_open: bool,
    }

    impl ScrollPerfApp {
        fn new() -> Self {
            Self {
                ui: Ui::new(|s: &mut Self| &mut s.ui),
                select: SelectState::new(),
                auto: SuggestState::default(),
                combo: SuggestState::default(),
                dropdown_open: false,
                popover_open: false,
            }
        }
    }

    fn drive_poll(rt: &mut Runtime<ScrollPerfApp>, dt: f64) {
        rt.frame(dt);
        let clock = rt.clock();
        rt.update_if(|s, tx| s.ui.poll(clock, tx));
        rt.frame(0.0);
    }

    fn scroll_perf_view(s: &ScrollPerfApp, _: &mut Cx<ScrollPerfApp>) -> rune::El {
        let k = Theme::light();
        let mut layer = Vec::new();
        let content = col()
            .w_full()
            .gap(16.0)
            .child(el().w_full().h(180.0))
            .child(Tooltip::new(&s.ui, "tip", "Helpful tooltip").open(true).build(
                Button::new("Hover me").key("tip-btn").build(k),
                k,
                &mut layer,
            ))
            .child(
                Select::new(&s.ui, "sel", &s.select, |s: &mut ScrollPerfApp| &mut s.select)
                    .placeholder("Pick one")
                    .option("a", "Alpha")
                    .build(k, &mut layer),
            )
            .child(
                Autocomplete::new("auto", "Auto", &s.auto, |s: &mut ScrollPerfApp| &mut s.auto)
                    .options(["One", "Two"])
                    .build(k, &mut layer),
            )
            .child(
                Combobox::new("combo", "Combo", &s.combo, |s: &mut ScrollPerfApp| &mut s.combo)
                    .option("a", "Alpha")
                    .build(k, &mut layer),
            )
            .child(
                Dropdown::new(&s.ui, "dd", "Menu", s.dropdown_open)
                    .item(DropdownItem::new("Item"))
                    .on_open_change(|s: &mut ScrollPerfApp, open| s.dropdown_open = open)
                    .build(Button::new("Open menu"), k, &mut layer),
            )
            .child(
                Popover::new(&s.ui, "pop", s.popover_open)
                    .content(text("Body"))
                    .on_open_change(|s: &mut ScrollPerfApp, open| s.popover_open = open)
                    .build(Button::new("Open popover").build(k), k, &mut layer),
            )
            .child(Flow::new(&s.ui, "flow").node("A").node("B").build(k, &mut layer))
            .child(el().w_full().h(800.0));
        let page = col().key("scroll").size(400.0, 400.0).scroll(ScrollSpec::default()).child(content);
        root_themed(page, layer, k)
    }

    fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing element key={key:?}"))
            .rect
    }

    #[test]
    fn scroll_with_popups_select_suggest_dropdown_flow_commits_zero_times() {
        for scale in [1.0f32, 2.0f32] {
            let mut rt = Runtime::new(ScrollPerfApp::new(), scroll_perf_view, (400.0, 400.0), Env::new(true, scale));
            rt.check_live_only(false);
            for _ in 0..8 {
                drive_poll(&mut rt, DT);
            }
            let commits0 = rt.stats.commits;
            rt.pointer_move(200.0, 200.0);
            drive_poll(&mut rt, DT);
            let commits0 = rt.stats.commits.max(commits0);
            for _ in 0..8 {
                rt.wheel(200.0, 200.0, -10.37);
                drive_poll(&mut rt, DT);
            }
            assert_eq!(
                rt.stats.commits, commits0,
                "scale={scale}: scrolling with closed controls and an in-bounds open tooltip must not commit the view"
            );

            // Re-run with the debug live_only auditor enabled and AUDIT_DT spacing so every step runs verification.
            let mut audit = Runtime::new(ScrollPerfApp::new(), scroll_perf_view, (400.0, 400.0), Env::new(true, scale));
            for _ in 0..8 {
                drive_poll(&mut audit, DT);
            }
            audit.pointer_move(200.0, 200.0);
            drive_poll(&mut audit, AUDIT_DT);
            for _ in 0..8 {
                audit.wheel(200.0, 200.0, -10.37);
                drive_poll(&mut audit, AUDIT_DT);
            }
            assert!(
                audit.live_only_warnings().is_empty(),
                "scale={scale}: live_only audit reported stale view warnings: {:?}",
                audit.live_only_warnings()
            );
        }
    }

    #[test]
    fn open_tooltip_still_flips_when_scrolled_to_top_edge() {
        let mut rt = Runtime::new(ScrollPerfApp::new(), scroll_perf_view, (400.0, 400.0), Env::new(true, 1.0));
        for _ in 0..8 {
            drive_poll(&mut rt, DT);
        }
        // Scroll the trigger right to the top edge so Side::Top no longer fits.
        rt.update(|_, tx| tx.scroll_to_instant("scroll", 0.0, 188.0));
        for _ in 0..8 {
            drive_poll(&mut rt, DT);
        }
        let trigger = rect_of(&rt, "tip-trigger");
        let panel = rect_of(&rt, "tip-tooltip");
        assert!(
            panel[1] >= trigger[1] + trigger[3] - 1.0,
            "tooltip should flip below trigger when scrolled to top edge (trigger={trigger:?}, panel={panel:?})"
        );
    }

    #[test]
    fn finish_tree_matches_colors_at_once_and_selectable_texts() {
        let highlight = rune::Color::srgb(0x336699);
        let animated_inner = text("anim").motion(Spring::smooth(0.2, 0.0));
        let animated_box = col().animated_changes().child(animated_inner);
        let plain = text("plain");
        let pressed = row().on_press(|_: &mut ()| {}).child(text("btn-label"));
        let hidden = row().unselectable().child(text("no-select"));
        let input = text_input(&rune::TextEdit::default(), type_::BASE).child(text("in-input"));
        let mut tree = col().child(plain).child(animated_box).child(pressed).child(hidden).child(input);

        base::finish_tree(&mut tree, highlight);
        assert_eq!(tree.cold.rare_get().and_then(|r| r.motion), Some(Spring::NONE));
        let plain_el = &tree.children[0];
        assert!(plain_el.text.as_ref().is_some_and(|t| t.selectable));
        assert_eq!(plain_el.cold.rare_get().and_then(|r| r.motion), None);

        let anim_box = &tree.children[1];
        assert_eq!(anim_box.cold.rare_get().and_then(|r| r.motion), None);
        let anim_txt = &anim_box.children[0];
        assert!(anim_txt.text.as_ref().is_some_and(|t| t.selectable));
        assert_eq!(anim_txt.cold.rare_get().and_then(|r| r.motion), Some(Spring::smooth(0.2, 0.0)));

        let btn_txt = &tree.children[2].children[0];
        assert!(!btn_txt.text.as_ref().is_some_and(|t| t.selectable));
        let hidden_txt = &tree.children[3].children[0];
        assert!(!hidden_txt.text.as_ref().is_some_and(|t| t.selectable));
        let input_txt = &tree.children[4].children[0];
        assert!(!input_txt.text.as_ref().is_some_and(|t| t.selectable));
    }

    struct ChartToastApp {
        ui: Ui,
    }

    impl ChartToastApp {
        fn new() -> Self {
            Self { ui: Ui::new(|s: &mut Self| &mut s.ui) }
        }
    }

    fn drive_poll_generic(rt: &mut Runtime<ChartToastApp>, dt: f64) {
        rt.frame(dt);
        let clock = rt.clock();
        rt.update_if(|s, tx| s.ui.poll(clock, tx));
        rt.frame(0.0);
    }

    fn chart_toast_view(s: &ChartToastApp, _: &mut Cx<ChartToastApp>) -> rune::El {
        let k = Theme::light();
        let mut layer = Vec::new();
        let series = TimeseriesData::new("Requests", k.brand, [[1.0, 10.0], [2.0, 20.0], [3.0, 15.0]]);
        let slices = vec![PieSlice::new("OK", 70.0), PieSlice::new("Err", 30.0)];
        toasts(&s.ui, k, &mut layer);
        let content = col()
            .w_full()
            .gap(16.0)
            .child(el().w_full().h(120.0))
            .child(TimeseriesChart::new(&s.ui, "ts", [series]).height(180.0).build(k))
            .child(PieChart::new(&s.ui, "pie", slices).height(180.0).build(k))
            .child(el().w_full().h(800.0));
        let page = col().key("scroll").size(400.0, 400.0).scroll(ScrollSpec::default()).child(content);
        root_themed(page, layer, k)
    }

    #[test]
    fn scroll_with_charts_and_toasts_commits_zero_times() {
        for scale in [1.0f32, 2.0f32] {
            let mut rt = Runtime::new(ChartToastApp::new(), chart_toast_view, (400.0, 400.0), Env::new(true, scale));
            rt.check_live_only(false);
            rt.update(|s, tx| {
                s.ui.toast(Toast::new("Saved"), tx);
            });
            // Settle past chart entrance animations (~2s at 60Hz) and toast measurement.
            for _ in 0..150 {
                drive_poll_generic(&mut rt, DT);
            }
            let commits0 = rt.stats.commits;
            for _ in 0..8 {
                rt.wheel(200.0, 200.0, -10.0);
                drive_poll_generic(&mut rt, DT);
            }
            assert_eq!(
                rt.stats.commits, commits0,
                "scale={scale}: scrolling with settled charts and a visible toast must not commit the view"
            );

            // Re-run with the debug live_only auditor enabled and AUDIT_DT spacing so every step runs verification.
            let mut audit = Runtime::new(ChartToastApp::new(), chart_toast_view, (400.0, 400.0), Env::new(true, scale));
            audit.update(|s, tx| {
                s.ui.toast(Toast::new("Saved"), tx);
            });
            for _ in 0..150 {
                drive_poll_generic(&mut audit, DT);
            }
            for _ in 0..8 {
                audit.wheel(200.0, 200.0, -10.0);
                drive_poll_generic(&mut audit, AUDIT_DT);
            }
            assert!(
                audit.live_only_warnings().is_empty(),
                "scale={scale}: live_only audit reported stale view warnings: {:?}",
                audit.live_only_warnings()
            );
        }
    }

    fn layer_dialog_view(s: &ChartToastApp, _: &mut Cx<ChartToastApp>) -> rune::El {
        let k = Theme::light();
        let mut layer = Vec::new();
        LayerDialog::new(&s.ui, "ld", "Edit Worker", text("Body content"), true)
            .description("Update configuration settings for this worker.")
            .build(k, &mut layer);
        root_themed(col().size(400.0, 400.0), layer, k)
    }

    #[test]
    fn drawer_and_layer_dialog_steady_layout_commits_zero_times() {
        for size in [(800.0, 600.0), (390.0, 600.0)] {
            let mut rt = Runtime::new(ChartToastApp::new(), layer_dialog_view, size, Env::new(true, 1.0));
            rt.check_live_only(false);
            for _ in 0..60 {
                drive_poll_generic(&mut rt, DT);
            }
            let commits0 = rt.stats.commits;
            rt.pointer_move(10.0, 10.0);
            drive_poll_generic(&mut rt, DT);
            rt.pointer_move(200.0, 200.0);
            drive_poll_generic(&mut rt, DT);
            assert_eq!(
                rt.stats.commits, commits0,
                "size={size:?}: steady open LayerDialog must not trigger spurious layout commits"
            );

            let mut audit = Runtime::new(ChartToastApp::new(), layer_dialog_view, size, Env::new(true, 1.0));
            for _ in 0..60 {
                drive_poll_generic(&mut audit, DT);
            }
            audit.pointer_move(10.0, 10.0);
            drive_poll_generic(&mut audit, AUDIT_DT);
            audit.pointer_move(200.0, 200.0);
            drive_poll_generic(&mut audit, AUDIT_DT);
            assert!(
                audit.live_only_warnings().is_empty(),
                "size={size:?}: live_only audit reported stale view warnings on LayerDialog: {:?}",
                audit.live_only_warnings()
            );
        }
    }

    fn flow_canvas_view(s: &ChartToastApp, _: &mut Cx<ChartToastApp>) -> rune::El {
        let k = Theme::light();
        let mut layer = Vec::new();
        let flow =
            Flow::new(&s.ui, "panflow").canvas(true).node("First").node("Second").node("Third").build(k, &mut layer);
        root_themed(col().size(220.0, 200.0).child(flow), layer, k)
    }

    #[test]
    fn flow_canvas_drag_on_second_node_does_not_pan() {
        let mut rt = Runtime::new(ChartToastApp::new(), flow_canvas_view, (220.0, 200.0), Env::new(true, 1.0));
        for _ in 0..10 {
            drive_poll_generic(&mut rt, DT);
        }
        let node2 = rect_of(&rt, "panflow-node-1");
        let pan_before = rt.state.ui.flow.get("panflow").map_or((0.0, 0.0), |m| m.pan);
        // Drag starting on the real post-layout center of node 2 must not pan the canvas.
        let sx = node2[0] + node2[2] * 0.5;
        let sy = node2[1] + node2[3] * 0.5;
        rt.pointer_down(sx, sy);
        rt.frame(DT);
        rt.pointer_move(sx - 10.0, sy);
        rt.frame(DT);
        rt.pointer_move(sx - 60.0, sy);
        rt.frame(DT);
        rt.pointer_up(sx - 60.0, sy);
        drive_poll_generic(&mut rt, DT);
        let pan_after_node = rt.state.ui.flow.get("panflow").map_or((0.0, 0.0), |m| m.pan);
        assert_eq!(pan_after_node, pan_before, "dragging on node 2 must select text, not pan the canvas");

        // Dragging on empty canvas (top margin above nodes) past the 3px slop threshold must pan.
        rt.pointer_down(180.0, 6.0);
        rt.frame(DT);
        rt.pointer_move(170.0, 6.0);
        rt.frame(DT);
        rt.pointer_move(110.0, 6.0);
        rt.frame(DT);
        rt.pointer_up(110.0, 6.0);
        drive_poll_generic(&mut rt, DT);
        let pan_after_canvas = rt.state.ui.flow.get("panflow").map_or((0.0, 0.0), |m| m.pan);
        assert!(
            pan_after_canvas.0 < pan_before.0 - 5.0,
            "dragging empty canvas should pan horizontally (before={pan_before:?}, after={pan_after_canvas:?})"
        );
    }

    fn flow_anchor_view(s: &ChartToastApp, _: &mut Cx<ChartToastApp>) -> rune::El {
        let k = Theme::light();
        let mut layer = Vec::new();
        let tall = col().child(el().w(60.0).h(80.0));
        let anchored = FlowNode::custom(col().key("anchored-node").w(80.0).h(60.0).child(el().h(36.0)))
            .anchor(FlowAnchor::new(el().key("anchor-dot").w(12.0).h(12.0)));
        let flow = Flow::new(&s.ui, "ancflow")
            .orientation(FlowOrientation::Horizontal)
            .node("Start")
            .parallel(FlowParallel::new().node_with(FlowNode::el(tall)).node_with(anchored))
            .node("End")
            .build(k, &mut layer);
        let content = col().w_full().child(el().w_full().h(120.0)).child(flow).child(el().w_full().h(800.0));
        let page = col().key("scroll").size(500.0, 400.0).scroll(ScrollSpec::default()).child(content);
        root_themed(page, layer, k)
    }

    #[test]
    fn flow_parallel_anchor_connectors_align_after_layout() {
        let mut rt = Runtime::new(ChartToastApp::new(), flow_anchor_view, (500.0, 400.0), Env::new(true, 1.0));
        for _ in 0..12 {
            drive_poll_generic(&mut rt, DT);
        }
        let node_rect = rect_of(&rt, "anchored-node");
        let anchor_rect = rect_of(&rt, "anchor-dot");
        let expected_local_y = anchor_rect[1] + anchor_rect[3] * 0.5 - node_rect[1];
        let mem = rt.state.ui.flow.get("ancflow").expect("flow memory");
        let stored_y = *mem.anchors.get(&("2".to_owned(), 0)).expect("stored start anchor");
        assert!(
            (stored_y - expected_local_y).abs() <= 0.5,
            "stored anchor local_y ({stored_y}) must match anchor center relative to node ({expected_local_y})"
        );
        rt.check_live_only(false);
        let commits0 = rt.stats.commits;
        for _ in 0..6 {
            rt.wheel(250.0, 200.0, -10.0);
            drive_poll_generic(&mut rt, DT);
        }
        assert_eq!(rt.stats.commits, commits0, "scrolling flow with anchors must commit zero times");

        let mut audit = Runtime::new(ChartToastApp::new(), flow_anchor_view, (500.0, 400.0), Env::new(true, 1.0));
        for _ in 0..12 {
            drive_poll_generic(&mut audit, DT);
        }
        for _ in 0..6 {
            audit.wheel(250.0, 200.0, -10.0);
            drive_poll_generic(&mut audit, AUDIT_DT);
        }
        assert!(
            audit.live_only_warnings().is_empty(),
            "live_only audit reported stale view warnings on flow anchors: {:?}",
            audit.live_only_warnings()
        );
    }

    struct PopupReopenApp {
        ui: Ui,
        open: bool,
    }

    fn drive_poll_reopen(rt: &mut Runtime<PopupReopenApp>, dt: f64) {
        rt.frame(dt);
        let clock = rt.clock();
        rt.update_if(|s, tx| s.ui.poll(clock, tx));
        rt.frame(0.0);
    }

    fn popup_reopen_view(s: &PopupReopenApp, _: &mut Cx<PopupReopenApp>) -> rune::El {
        let k = Theme::light();
        let mut layer = Vec::new();
        let pop = Popover::new(&s.ui, "repop", s.open)
            .side(rune::Side::Top)
            .content(el().w(120.0).h(80.0).child(text("Popover body")))
            .on_open_change(|s: &mut PopupReopenApp, open| s.open = open)
            .build(Button::new("Toggle").key("repop-btn").build(k), k, &mut layer);
        let content = col().w_full().child(el().w_full().h(200.0)).child(pop).child(el().w_full().h(800.0));
        let page = col().key("scroll").size(400.0, 400.0).scroll(ScrollSpec::default()).child(content);
        root_themed(page, layer, k)
    }

    #[test]
    fn popover_reopen_after_scroll_updates_placement_on_first_frame() {
        let mut rt = Runtime::new(
            PopupReopenApp { ui: Ui::new(|s: &mut PopupReopenApp| &mut s.ui), open: true },
            popup_reopen_view,
            (400.0, 400.0),
            Env::new(true, 1.0),
        );
        // Scroll so trigger sits near the top edge (y ~= 20): Side::Top does not fit, flips below.
        rt.update(|_, tx| tx.scroll_to_instant("scroll", 0.0, 180.0));
        for _ in 0..8 {
            drive_poll_reopen(&mut rt, DT);
        }
        let trigger1 = rect_of(&rt, "repop-trigger");
        let panel1 = rect_of(&rt, "repop-content");
        assert!(panel1[1] >= trigger1[1] + trigger1[3] - 1.0, "expected initial flip below trigger");

        // Close and wait for exit animation + unmount.
        rt.update(|s, _| s.open = false);
        for _ in 0..30 {
            drive_poll_reopen(&mut rt, DT);
        }
        assert!(
            rt.state.ui.popups.arrow("repop").is_none(),
            "unmounted popover must clear stale arrow/shift placement"
        );

        // Scroll back up so there is plenty of room above (trigger at y ~= 200).
        rt.update(|_, tx| tx.scroll_to_instant("scroll", 0.0, 0.0));
        for _ in 0..4 {
            drive_poll_reopen(&mut rt, DT);
        }
        // Re-open and check Frame 1 placement immediately after the open commit.
        rt.update(|s, _| s.open = true);
        rt.frame(DT);
        let trigger2 = rect_of(&rt, "repop-trigger");
        let panel2 = rect_of(&rt, "repop-content");
        assert!(
            panel2[1] + panel2[3] <= trigger2[1] + 1.0,
            "re-opened popover must land above trigger on Frame 1 (trigger={trigger2:?}, panel={panel2:?})"
        );
    }

    fn dropdown_scroll_view(s: &PopupReopenApp, _: &mut Cx<PopupReopenApp>) -> rune::El {
        let k = Theme::light();
        let mut layer = Vec::new();
        let dd = Dropdown::new(&s.ui, "dd", "Menu", s.open)
            .item(DropdownItem::new("Alpha"))
            .on_open_change(|s: &mut PopupReopenApp, open| s.open = open)
            .build(Button::new("Open").key("dd-btn"), k, &mut layer);
        let content = col().w_full().child(el().w_full().h(200.0)).child(dd).child(el().w_full().h(900.0));
        let page = col().key("scroll").size(400.0, 400.0).scroll(ScrollSpec::default()).child(content);
        root_themed(page, layer, k)
    }

    #[test]
    fn open_dropdown_scrolled_out_and_back_in_reappears() {
        let mut rt = Runtime::new(
            PopupReopenApp { ui: Ui::new(|s: &mut PopupReopenApp| &mut s.ui), open: true },
            dropdown_scroll_view,
            (400.0, 400.0),
            Env::new(true, 1.0),
        );
        for _ in 0..8 {
            drive_poll_reopen(&mut rt, DT);
        }
        assert!(
            rt.elements().iter().any(|e| e.key.as_deref() == Some("dd-content")),
            "dropdown should be visible initially"
        );
        // Scroll trigger completely out of view.
        rt.update(|_, tx| tx.scroll_to_instant("scroll", 0.0, 500.0));
        for _ in 0..8 {
            drive_poll_reopen(&mut rt, DT);
        }
        assert!(
            !rt.elements().iter().any(|e| e.key.as_deref() == Some("dd-content")),
            "dropdown should hide while trigger is scrolled out of view"
        );
        // Scroll trigger back into view.
        rt.update(|_, tx| tx.scroll_to_instant("scroll", 0.0, 0.0));
        for _ in 0..8 {
            drive_poll_reopen(&mut rt, DT);
        }
        assert!(
            rt.elements().iter().any(|e| e.key.as_deref() == Some("dd-content")),
            "dropdown should reappear once its trigger scrolls back into view"
        );
    }

    fn tabs_bounce_view(s: &ChartToastApp, _: &mut Cx<ChartToastApp>) -> rune::El {
        let k = Theme::light();
        let layer = Vec::new();
        let tabs = Tabs::new(&s.ui, "tb", "Sections", 0)
            .tab("Overview")
            .tab("Analytics")
            .tab("Settings")
            .tab("Deployments")
            .tab("Domains")
            .tab("Logs")
            .build(k);
        root_themed(col().size(200.0, 100.0).child(tabs), layer, k)
    }

    #[test]
    fn tabs_phased_overscroll_bounces_without_view_commits() {
        let mut rt = Runtime::new(ChartToastApp::new(), tabs_bounce_view, (200.0, 100.0), Env::new(true, 1.0));
        rt.set_trackpad_momentum(true);
        rt.check_live_only(false);
        for _ in 0..8 {
            drive_poll_generic(&mut rt, DT);
        }
        let tab_before = rect_of(&rt, "tb-tab-0");
        let commits0 = rt.stats.commits;
        let t0 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(60.0, 0.0)
                .at(100.0, tab_before[1] + tab_before[3] * 0.5)
                .phase(rune::GesturePhase::Began)
                .precise(true)
                .time(Some(t0)),
        );
        drive_poll_generic(&mut rt, DT);
        let tab_pulled = rect_of(&rt, "tb-tab-0");
        assert!(
            tab_pulled[0] > tab_before[0] + 1.0,
            "Tabs should bounce past left edge on phased trackpad pull (before={tab_before:?}, pulled={tab_pulled:?})"
        );
        let t1 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(0.0, 0.0)
                .at(100.0, tab_before[1] + tab_before[3] * 0.5)
                .phase(rune::GesturePhase::Ended)
                .precise(true)
                .time(Some(t1)),
        );
        for _ in 0..60 {
            drive_poll_generic(&mut rt, DT);
        }
        let tab_after = rect_of(&rt, "tb-tab-0");
        assert!(
            (tab_after[0] - tab_before[0]).abs() < 0.5,
            "Tabs should rebound back to 0.0 (before={tab_before:?}, after={tab_after:?})"
        );
        assert_eq!(rt.stats.commits, commits0, "Tabs phased overscroll and rebound must commit zero times");

        let mut audit = Runtime::new(ChartToastApp::new(), tabs_bounce_view, (200.0, 100.0), Env::new(true, 1.0));
        audit.set_trackpad_momentum(true);
        for _ in 0..8 {
            drive_poll_generic(&mut audit, DT);
        }
        let a0 = audit.clock();
        audit.wheel_event(
            rune::WheelEvent::new(60.0, 0.0)
                .at(100.0, tab_before[1] + tab_before[3] * 0.5)
                .phase(rune::GesturePhase::Began)
                .precise(true)
                .time(Some(a0)),
        );
        drive_poll_generic(&mut audit, AUDIT_DT);
        let a1 = audit.clock();
        audit.wheel_event(
            rune::WheelEvent::new(0.0, 0.0)
                .at(100.0, tab_before[1] + tab_before[3] * 0.5)
                .phase(rune::GesturePhase::Ended)
                .precise(true)
                .time(Some(a1)),
        );
        for _ in 0..4 {
            drive_poll_generic(&mut audit, AUDIT_DT);
        }
        assert!(
            audit.live_only_warnings().is_empty(),
            "live_only audit reported stale view warnings during Tabs bounce: {:?}",
            audit.live_only_warnings()
        );
    }

    #[test]
    fn flow_trackpad_pan_accumulates_deltas_and_coasts_cleanly() {
        let mut rt = Runtime::new(ChartToastApp::new(), flow_canvas_view, (220.0, 200.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        for _ in 0..10 {
            drive_poll_generic(&mut rt, DT);
        }
        // Hover the canvas so scrollbar thumbs are visible and active during pan + coast.
        rt.pointer_move(110.0, 100.0);
        drive_poll_generic(&mut rt, DT);
        assert!(rt.state.ui.flow.get("panflow").is_some_and(|m| m.hover), "canvas should be hovered");
        let min_x = rt.state.ui.flow.get("panflow").map_or(0.0, |m| {
            let content_w = m.nodes.values().map(|n| n.width).sum::<f32>() + 64.0 * 2.0;
            (m.wrapper.unwrap()[2] - 32.0 - content_w).min(0.0)
        });
        assert!(min_x < -40.0, "expected overflowing horizontal Flow canvas (min_x={min_x})");
        let node0_x0 = rect_of(&rt, "panflow-node-0")[0];
        let thumb_x0 = rect_of(&rt, "panflow-hthumb")[0];
        let commits0 = rt.stats.commits;

        // Two wheel events dispatched in the same frame must accumulate against live mem.pan.
        let t0 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(-15.0, 0.0)
                .at(110.0, 100.0)
                .phase(rune::GesturePhase::Moved)
                .precise(true)
                .time(Some(t0)),
        );
        rt.wheel_event(
            rune::WheelEvent::new(-20.0, 0.0)
                .at(110.0, 100.0)
                .phase(rune::GesturePhase::Moved)
                .precise(true)
                .time(Some(t0 + 0.016)),
        );
        drive_poll_generic(&mut rt, DT);
        let pan_accum = rt.state.ui.flow.get("panflow").unwrap().pan.0;
        assert!(
            (pan_accum - (-35.0)).abs() < 0.01,
            "two same-frame deltas should accumulate to -35.0 (got {pan_accum})"
        );
        let node0_x1 = rect_of(&rt, "panflow-node-0")[0];
        let thumb_x1 = rect_of(&rt, "panflow-hthumb")[0];
        assert!(
            (node0_x1 - (node0_x0 - 35.0)).abs() < 1.0,
            "node-0 should move live with pan.0 ({node0_x0} -> {node0_x1}, pan={pan_accum})"
        );
        assert!(thumb_x1 > thumb_x0 + 1.0, "horizontal thumb should move live with pan.0 ({thumb_x0} -> {thumb_x1})");

        // Phased trackpad flick should start coasting on Ended, glide further, and settle clamped in [min_x, 0].
        drive_poll_generic(&mut rt, DT);
        let t1 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(-10.0, 0.0)
                .at(110.0, 100.0)
                .phase(rune::GesturePhase::Began)
                .precise(true)
                .time(Some(t1)),
        );
        drive_poll_generic(&mut rt, DT);
        let t2 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(-16.0, 0.0)
                .at(110.0, 100.0)
                .phase(rune::GesturePhase::Moved)
                .precise(true)
                .time(Some(t2)),
        );
        drive_poll_generic(&mut rt, DT);
        let pan_before_release = rt.state.ui.flow.get("panflow").unwrap().pan.0;
        let thumb_before_release = rect_of(&rt, "panflow-hthumb")[0];
        let t3 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(0.0, 0.0)
                .at(110.0, 100.0)
                .phase(rune::GesturePhase::Ended)
                .precise(true)
                .time(Some(t3)),
        );
        drive_poll_generic(&mut rt, DT);
        let coasting_after_end = rt.state.ui.flow.get("panflow").unwrap().coasting;
        assert!(coasting_after_end, "trackpad flick should start coasting on GesturePhase::Ended");

        drive_poll_generic(&mut rt, DT);
        let pan_mid_coast = rt.state.ui.flow.get("panflow").unwrap().pan.0;
        let thumb_mid_coast = rect_of(&rt, "panflow-hthumb")[0];
        assert!(
            pan_mid_coast < pan_before_release,
            "Flow pan should keep gliding after release (release={pan_before_release}, mid={pan_mid_coast})"
        );
        assert!(
            thumb_mid_coast > thumb_before_release,
            "horizontal thumb should keep gliding during coast ({thumb_before_release} -> {thumb_mid_coast})"
        );
        assert!(
            pan_mid_coast >= min_x,
            "Flow coast must stay clamped within [min_x, 0] (min_x={min_x}, mid={pan_mid_coast})"
        );

        for _ in 0..60 {
            drive_poll_generic(&mut rt, DT);
        }
        let mem = rt.state.ui.flow.get("panflow").unwrap();
        assert!(!mem.coasting, "Flow coast should settle within 60 frames");
        assert_eq!(mem.vel, (0.0, 0.0), "Flow velocity should reset to zero once settled");
        assert!(
            mem.pan.0 >= min_x && mem.pan.0 <= 0.0,
            "Flow pan must end clamped within [{min_x}, 0] (got {})",
            mem.pan.0
        );
        assert_eq!(rt.stats.commits, commits0, "Flow hovered wheel panning and coasting must commit zero times");

        let mut audit = Runtime::new(ChartToastApp::new(), flow_canvas_view, (220.0, 200.0), Env::new(true, 1.0));
        for _ in 0..10 {
            drive_poll_generic(&mut audit, DT);
        }
        audit.pointer_move(110.0, 100.0);
        drive_poll_generic(&mut audit, AUDIT_DT);
        let a0 = audit.clock();
        audit.wheel_event(
            rune::WheelEvent::new(-15.0, 0.0)
                .at(110.0, 100.0)
                .phase(rune::GesturePhase::Began)
                .precise(true)
                .time(Some(a0)),
        );
        drive_poll_generic(&mut audit, AUDIT_DT);
        let a1 = audit.clock();
        audit.wheel_event(
            rune::WheelEvent::new(-20.0, 0.0)
                .at(110.0, 100.0)
                .phase(rune::GesturePhase::Moved)
                .precise(true)
                .time(Some(a1)),
        );
        drive_poll_generic(&mut audit, AUDIT_DT);
        let a2 = audit.clock();
        audit.wheel_event(
            rune::WheelEvent::new(0.0, 0.0)
                .at(110.0, 100.0)
                .phase(rune::GesturePhase::Ended)
                .precise(true)
                .time(Some(a2)),
        );
        for _ in 0..4 {
            drive_poll_generic(&mut audit, AUDIT_DT);
        }
        assert!(
            audit.live_only_warnings().is_empty(),
            "live_only audit reported stale view warnings during Flow pan/coast: {:?}",
            audit.live_only_warnings()
        );
    }

    #[test]
    fn tabs_interior_scroll_commits_zero_times() {
        let mut rt = Runtime::new(ChartToastApp::new(), tabs_bounce_view, (200.0, 100.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        for _ in 0..8 {
            drive_poll_generic(&mut rt, DT);
        }
        let tab = rect_of(&rt, "tb-tab-0");
        let mid_y = tab[1] + tab[3] * 0.5;
        // Move past the 48pt left fade ramp into the interior.
        rt.wheel_event(rune::WheelEvent::new(-80.0, 0.0).at(100.0, mid_y).precise(true));
        for _ in 0..4 {
            drive_poll_generic(&mut rt, DT);
        }
        let st = rt.state.ui.tabs.get("tb").expect("tabs scroll state");
        assert!(
            st.offset > 48.0 && st.max - st.offset > 48.0,
            "expected interior scroll range (offset={}, max={})",
            st.offset,
            st.max
        );
        let commits0 = rt.stats.commits;
        let offset0 = st.offset;
        rt.wheel_event(rune::WheelEvent::new(-40.0, 0.0).at(100.0, mid_y).precise(true));
        for _ in 0..4 {
            drive_poll_generic(&mut rt, DT);
        }
        let offset1 = rt.state.ui.tabs.get("tb").unwrap().offset;
        assert!(offset1 > offset0 + 10.0, "tabs should have scrolled further inside interior ({offset0} -> {offset1})");
        assert_eq!(rt.stats.commits, commits0, "tabs interior scroll must commit zero times");

        let mut audit = Runtime::new(ChartToastApp::new(), tabs_bounce_view, (200.0, 100.0), Env::new(true, 1.0));
        for _ in 0..8 {
            drive_poll_generic(&mut audit, DT);
        }
        audit.wheel_event(rune::WheelEvent::new(-80.0, 0.0).at(100.0, mid_y).precise(true));
        drive_poll_generic(&mut audit, AUDIT_DT);
        audit.wheel_event(rune::WheelEvent::new(-40.0, 0.0).at(100.0, mid_y).precise(true));
        for _ in 0..3 {
            drive_poll_generic(&mut audit, AUDIT_DT);
        }
        assert!(
            audit.live_only_warnings().is_empty(),
            "live_only audit reported stale view warnings during Tabs interior scroll: {:?}",
            audit.live_only_warnings()
        );
    }

    fn code_and_disabled_checkbox_view(s: &ChartToastApp, _: &mut Cx<ChartToastApp>) -> rune::El {
        let k = Theme::light();
        let layer = Vec::new();
        let cb = Checkbox::new("Disabled option", false).disabled(true).build(k);
        let code = Code::new("fn hello() {\n    println!(\"hi\");\n}\n")
            .show_copy_button(true)
            .copies(&s.ui, "perf-code")
            .build(k)
            .key("perf-code-block");
        let content = col().w_full().gap(16.0).padding(16.0).child(cb).child(code).child(el().w_full().h(600.0));
        let scroll = col().key("perf-cb-scroll").size(400.0, 300.0).scroll(ScrollSpec::default()).child(content);
        root_themed(scroll, layer, k)
    }

    #[test]
    fn code_copy_hover_and_disabled_checkbox_keep_spatial_scroll_fast_path() {
        let mut rt =
            Runtime::new(ChartToastApp::new(), code_and_disabled_checkbox_view, (400.0, 300.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        for _ in 0..8 {
            drive_poll_generic(&mut rt, DT);
        }
        let code_rect = rect_of(&rt, "perf-code-block");
        let cx = code_rect[0] + code_rect[2] * 0.5;
        let cy = code_rect[1] + code_rect[3] * 0.5;

        let check_no_spill = |rt: &Runtime<ChartToastApp>, phase: &str| {
            assert!(
                !rt.spatial_nodes().is_empty() && rt.has_non_identity_spatial_nodes(),
                "{phase}: expected active non-identity spatial scroll nodes"
            );
            assert!(
                !rt.has_layer_effects_in_chunks(),
                "{phase}: unexpected layer effects inside spatial scroll chunks"
            );
            assert!(
                !rt.instances().iter().any(|i| i.kind() == Some(rune::render::Kind::Layer)),
                "{phase}: unfolded Kind::Layer emitted while hovering Code copy button / disabled Checkbox"
            );
        };

        // Step at DT across hover fade-in, hovered scroll, and fade-out scroll.
        rt.pointer_move(cx, cy);
        for step in 0..6 {
            drive_poll_generic(&mut rt, DT);
            if step == 3 {
                rt.wheel_event(rune::WheelEvent::new(0.0, -24.0).at(cx, cy).precise(true));
                drive_poll_generic(&mut rt, DT);
            }
            check_no_spill(&rt, "hover fade-in");
        }
        rt.pointer_move(10.0, 290.0);
        for step in 0..6 {
            drive_poll_generic(&mut rt, DT);
            if step == 3 {
                rt.wheel_event(rune::WheelEvent::new(0.0, -24.0).at(200.0, 150.0).precise(true));
                drive_poll_generic(&mut rt, DT);
            }
            check_no_spill(&rt, "hover fade-out");
        }

        let mut audit =
            Runtime::new(ChartToastApp::new(), code_and_disabled_checkbox_view, (400.0, 300.0), Env::new(true, 1.0));
        for _ in 0..8 {
            drive_poll_generic(&mut audit, DT);
        }
        audit.pointer_move(cx, cy);
        drive_poll_generic(&mut audit, AUDIT_DT);
        audit.wheel_event(rune::WheelEvent::new(0.0, -40.0).at(cx, cy).precise(true));
        drive_poll_generic(&mut audit, AUDIT_DT);
        audit.pointer_move(10.0, 290.0);
        drive_poll_generic(&mut audit, AUDIT_DT);
        audit.wheel_event(rune::WheelEvent::new(0.0, -40.0).at(200.0, 150.0).precise(true));
        drive_poll_generic(&mut audit, AUDIT_DT);
        assert!(
            audit.live_only_warnings().is_empty(),
            "live_only audit reported warnings with Code copy hover + disabled Checkbox: {:?}",
            audit.live_only_warnings()
        );
    }

    fn checkbox_alignment_view(_: &ChartToastApp, _: &mut Cx<ChartToastApp>) -> rune::El {
        let k = Theme::light();
        let enabled = Checkbox::new("Enabled", false).build(k).key("cb-enabled");
        let disabled = Checkbox::new("Disabled", false).disabled(true).build(k).key("cb-disabled");
        root_themed(col().size(300.0, 200.0).gap(12.0).child(enabled).child(disabled), Vec::new(), k)
    }

    #[test]
    fn disabled_checkbox_matches_enabled_alignment_and_size() {
        let mut rt = Runtime::new(ChartToastApp::new(), checkbox_alignment_view, (300.0, 200.0), Env::new(true, 1.0));
        for _ in 0..4 {
            drive_poll_generic(&mut rt, DT);
        }
        let en = rect_of(&rt, "cb-enabled");
        let dis = rect_of(&rt, "cb-disabled");
        assert!(
            (en[3] - dis[3]).abs() < 0.01,
            "disabled Checkbox outer height must match enabled (en={en:?}, dis={dis:?})"
        );
        let els = rt.elements();
        let en_box = els.iter().find(|e| e.path.contains("cb-enabled") && e.rect[2] == 16.0).expect("enabled box");
        let dis_box = els.iter().find(|e| e.path.contains("cb-disabled") && e.rect[2] == 16.0).expect("disabled box");
        let en_rel_y = en_box.rect[1] - en[1];
        let dis_rel_y = dis_box.rect[1] - dis[1];
        assert!(
            (en_rel_y - dis_rel_y).abs() < 0.01 && (en_box.rect[3] - dis_box.rect[3]).abs() < 0.01,
            "disabled Checkbox box alignment must match enabled (en_rel_y={en_rel_y}, dis_rel_y={dis_rel_y}, en_box={:?}, dis_box={:?})",
            en_box.rect,
            dis_box.rect
        );
    }

    #[test]
    fn code_copy_button_keeps_focus_and_fades_out_including_pointer_ring() {
        let mut rt =
            Runtime::new(ChartToastApp::new(), code_and_disabled_checkbox_view, (400.0, 300.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        for _ in 0..8 {
            drive_poll_generic(&mut rt, DT);
        }
        // Tab into Code scroller, then Tab to the copy button.
        let key_ev = |key| rune::KeyEvent { key, mods: rune::Mods::default() };
        let focused_key =
            |rt: &Runtime<ChartToastApp>| rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key);
        rt.key(key_ev(rune::Key::Tab));
        drive_poll_generic(&mut rt, DT);
        rt.key(key_ev(rune::Key::Tab));
        drive_poll_generic(&mut rt, DT);
        assert_eq!(focused_key(&rt).as_deref(), Some("code-copy-btn"), "Tab should focus code-copy-btn");
        for _ in 0..12 {
            drive_poll_generic(&mut rt, DT);
        }
        // Activating Copy via Enter must keep focus on code-copy-btn and mark copied after clipboard ack.
        rt.key(key_ev(rune::Key::Enter));
        drive_poll_generic(&mut rt, DT);
        if let Some(write) = rt.take_copy_request() {
            rt.complete_copy(write.id().unwrap(), Ok(()));
        }
        for _ in 0..4 {
            drive_poll_generic(&mut rt, DT);
        }
        assert!(rt.state.ui.is_copied("perf-code"), "copy button should enter copied state");
        assert_eq!(
            focused_key(&rt).as_deref(),
            Some("code-copy-btn"),
            "copy button must retain focus after activating Copy"
        );
        // Click Copy (re-triggers copied state with pointer focus) and move pointer out so we can
        // verify both 150ms fade-out after 2s expiry AND that pointer_ring fades out too.
        let btn = rect_of(&rt, "code-copy-btn");
        rt.pointer_down(btn[0] + btn[2] * 0.5, btn[1] + btn[3] * 0.5);
        drive_poll_generic(&mut rt, DT);
        rt.pointer_up(btn[0] + btn[2] * 0.5, btn[1] + btn[3] * 0.5);
        drive_poll_generic(&mut rt, DT);
        if let Some(write) = rt.take_copy_request() {
            rt.complete_copy(write.id().unwrap(), Ok(()));
        }
        drive_poll_generic(&mut rt, DT);
        assert!(rt.state.ui.is_copied("perf-code"), "clicking copy button should set copied state");
        let start = rt.clock();
        rt.pointer_move(10.0, 290.0);
        // Advance just past 2.0s expiry (+2.06s) so the 150ms fade-out is mid-flight.
        while rt.clock() < start + 2.06 {
            drive_poll_generic(&mut rt, DT);
        }
        let btn_path = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("code-copy-btn")).unwrap().path;
        let child_prefix = format!("{btn_path}/");
        let mid_children: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| e.path.starts_with(&child_prefix) && !e.path[child_prefix.len()..].contains('/'))
            .collect();
        let mid_opacities: Vec<f32> = mid_children.iter().map(|e| e.opacity).collect();
        assert!(
            mid_opacities.iter().any(|&o| o > 0.05 && o < 0.95),
            "copy button should fade out smoothly over 150ms after 2s expiry (mid opacities={mid_opacities:?})"
        );
        // After the 150ms fade settles, face, label, and pointer_ring must all be hidden.
        for _ in 0..20 {
            drive_poll_generic(&mut rt, DT);
        }
        let settled_children: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| e.path.starts_with(&child_prefix) && !e.path[child_prefix.len()..].contains('/'))
            .take(3)
            .collect();
        assert_eq!(settled_children.len(), 3, "expected face, label, and pointer_ring children");
        assert!(
            settled_children.iter().all(|e| e.opacity <= 0.01),
            "face, label, and pointer_ring must all fade to 0.0 when unhovered and !done (settled={:?})",
            settled_children.iter().map(|e| (&e.path, e.opacity)).collect::<Vec<_>>()
        );
    }

    struct FlowNestedApp {
        ui: Ui,
        extra: bool,
    }

    impl FlowNestedApp {
        fn new() -> Self {
            Self { ui: Ui::new(|s: &mut Self| &mut s.ui), extra: false }
        }
    }

    fn flow_nested_view(s: &FlowNestedApp, _: &mut Cx<FlowNestedApp>) -> rune::El {
        let k = Theme::light();
        let mut layer = Vec::new();
        let mut f = Flow::new(&s.ui, "nestflow").border(1.0, k.line).canvas(true).node("One").node("Two").node("Three");
        if s.extra {
            f = f.node("Four").node("Five").node("Six");
        }
        let flow = f.build(k, &mut layer);
        let content = col().w_full().child(col().w_full().h(200.0).child(flow)).child(el().w_full().h(600.0));
        let scroll = col().key("outer-scroll").size(220.0, 200.0).scroll(ScrollSpec::default()).child(content);
        root_themed(scroll, layer, k)
    }

    fn drive_poll_nested(rt: &mut Runtime<FlowNestedApp>, dt: f64) {
        rt.frame(dt);
        let clock = rt.clock();
        rt.update_if(|s, tx| s.ui.poll(clock, tx));
        rt.frame(0.0);
    }

    #[test]
    fn flow_nested_scroll_passthrough_shift_cancel_border_drag_and_resize() {
        let mut rt = Runtime::new(FlowNestedApp::new(), flow_nested_view, (220.0, 200.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        for _ in 0..10 {
            drive_poll_nested(&mut rt, DT);
        }

        // 1. Vertical trackpad swipe with slight lateral jitter over horizontal Flow must scroll outer viewport.
        let outer_before = rect_of(&rt, "nestflow-node-0")[1];
        let t0 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(-0.5, -40.0)
                .at(110.0, 80.0)
                .phase(rune::GesturePhase::Began)
                .precise(true)
                .time(Some(t0)),
        );
        drive_poll_nested(&mut rt, DT);
        rt.wheel_event(
            rune::WheelEvent::new(-0.5, -40.0)
                .at(110.0, 80.0)
                .phase(rune::GesturePhase::Moved)
                .precise(true)
                .time(Some(t0 + 0.016)),
        );
        drive_poll_nested(&mut rt, DT);
        rt.wheel_event(
            rune::WheelEvent::new(0.0, 0.0)
                .at(110.0, 80.0)
                .phase(rune::GesturePhase::Ended)
                .precise(true)
                .time(Some(t0 + 0.032)),
        );
        for _ in 0..4 {
            drive_poll_nested(&mut rt, DT);
        }
        let outer_after = rect_of(&rt, "nestflow-node-0")[1];
        assert!(
            outer_after < outer_before - 20.0,
            "vertical swipe with lateral jitter over horizontal Flow must scroll outer viewport ({outer_before} -> {outer_after})"
        );
        assert_eq!(rt.state.ui.flow.get("nestflow").unwrap().pan.0, 0.0, "Flow must not lock perpendicular swipe");

        // Scroll outer viewport back to top for remaining checks.
        rt.update(|_, tx| tx.scroll_to_instant("outer-scroll", 0.0, 0.0));
        for _ in 0..4 {
            drive_poll_nested(&mut rt, DT);
        }

        // 2. Shift + vertical wheel pans Flow horizontally.
        rt.wheel_event(
            rune::WheelEvent::new(0.0, -30.0)
                .at(110.0, 80.0)
                .mods(rune::Mods { shift: true, ..Default::default() })
                .precise(true),
        );
        drive_poll_nested(&mut rt, DT);
        let pan_after_shift = rt.state.ui.flow.get("nestflow").unwrap().pan.0;
        assert!(
            (pan_after_shift - (-30.0)).abs() < 0.01,
            "Shift+wheel should pan horizontal Flow by -30.0 (got {pan_after_shift})"
        );

        // 3. Drag starting on a panned node inside a bordered Flow must not pan.
        let n1 = rect_of(&rt, "nestflow-node-1");
        rt.pointer_down(n1[0] + n1[2] * 0.5, n1[1] + n1[3] * 0.5);
        drive_poll_nested(&mut rt, DT);
        rt.pointer_move(n1[0] + n1[2] * 0.5 - 10.0, n1[1] + n1[3] * 0.5);
        drive_poll_nested(&mut rt, DT);
        rt.pointer_move(n1[0] + n1[2] * 0.5 - 50.0, n1[1] + n1[3] * 0.5);
        drive_poll_nested(&mut rt, DT);
        rt.pointer_up(n1[0] + n1[2] * 0.5 - 50.0, n1[1] + n1[3] * 0.5);
        drive_poll_nested(&mut rt, DT);
        assert_eq!(
            rt.state.ui.flow.get("nestflow").unwrap().pan.0,
            pan_after_shift,
            "dragging on a panned node inside bordered Flow must not pan"
        );

        // 4. Cancelled GesturePhase::Ended stops active coasting immediately.
        let t1 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(-12.0, 0.0)
                .at(110.0, 80.0)
                .phase(rune::GesturePhase::Began)
                .precise(true)
                .time(Some(t1)),
        );
        drive_poll_nested(&mut rt, DT);
        let t2 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(-20.0, 0.0)
                .at(110.0, 80.0)
                .phase(rune::GesturePhase::Moved)
                .precise(true)
                .time(Some(t2)),
        );
        drive_poll_nested(&mut rt, DT);
        let t3 = rt.clock();
        rt.wheel_event(
            rune::WheelEvent::new(0.0, 0.0)
                .at(110.0, 80.0)
                .phase(rune::GesturePhase::Ended)
                .cancelled(true)
                .precise(true)
                .time(Some(t3)),
        );
        drive_poll_nested(&mut rt, DT);
        let mem = rt.state.ui.flow.get("nestflow").unwrap();
        assert!(!mem.coasting && mem.vel == (0.0, 0.0), "cancelled Ended must stop coast and reset vel");

        // 5. Dynamic node growth updates thumb fraction and bounds without OS window resize,
        // and shrinking back clamps live_offset so content is never stranded out of bounds.
        let (_, _, _, hfrac_before) = mem.metrics.get();
        let bx_before = mem.metrics.get().0;
        let initial_x = rect_of(&rt, "nestflow-node-0")[0] - pan_after_shift;
        rt.update(|s, _| s.extra = true);
        for _ in 0..8 {
            drive_poll_nested(&mut rt, DT);
        }
        let (bx_after, _, _, hfrac_after) = rt.state.ui.flow.get("nestflow").unwrap().metrics.get();
        assert!(
            bx_after < bx_before - 50.0 && hfrac_after < hfrac_before,
            "adding Flow nodes must update metrics without window resize (bx: {bx_before} -> {bx_after}, hfrac: {hfrac_before} -> {hfrac_after})"
        );
        rt.wheel_event(rune::WheelEvent::new(bx_after, 0.0).at(110.0, 80.0).precise(true));
        drive_poll_nested(&mut rt, DT);
        let x_panned_far = rect_of(&rt, "nestflow-node-0")[0];
        assert!(
            x_panned_far < initial_x + bx_before - 10.0,
            "panning grown Flow should reach past old bounds (x: {x_panned_far}, initial_x + bx_before: {})",
            initial_x + bx_before
        );
        rt.update(|s, _| s.extra = false);
        for _ in 0..8 {
            drive_poll_nested(&mut rt, DT);
        }
        let x_after_shrink = rect_of(&rt, "nestflow-node-0")[0];
        assert!(
            x_after_shrink >= initial_x + bx_before - 1.0,
            "shrinking Flow must clamp live_offset back into bounds (x: {x_after_shrink}, min allowed: {})",
            initial_x + bx_before
        );
    }

    #[test]
    fn tabs_web_bounce_right_edge_and_subpixel_fade_ramp() {
        let mut rt = Runtime::new(ChartToastApp::new(), tabs_bounce_view, (200.0, 100.0), Env::new(true, 1.0));
        rt.set_web_trackpad_bounce(true);
        rt.check_live_only(false);
        for _ in 0..8 {
            drive_poll_generic(&mut rt, DT);
        }
        let tab_before = rect_of(&rt, "tb-tab-0");
        let mid_y = tab_before[1] + tab_before[3] * 0.5;
        let commits0 = rt.stats.commits;

        // Unphased web trackpad bounce at left edge, then 100ms+ idle rebound with 0 commits.
        let t0 = rt.clock();
        rt.web_wheel_event(rune::WheelEvent::new(50.0, 0.0).at(100.0, mid_y).precise(true).time(Some(t0)));
        drive_poll_generic(&mut rt, DT);
        let tab_pulled = rect_of(&rt, "tb-tab-0");
        assert!(
            tab_pulled[0] > tab_before[0] + 1.0,
            "web unphased pull should bounce left edge ({tab_before:?} -> {tab_pulled:?})"
        );
        for _ in 0..60 {
            drive_poll_generic(&mut rt, DT);
        }
        let tab_after = rect_of(&rt, "tb-tab-0");
        assert!(
            (tab_after[0] - tab_before[0]).abs() < 0.5,
            "web unphased bounce should rebound cleanly ({tab_before:?} -> {tab_after:?})"
        );
        assert_eq!(rt.stats.commits, commits0, "web unphased left bounce must commit zero times");

        // Scroll to right edge and bounce past max with 0 commits while overscrolling.
        let max_scroll = rt.state.ui.tabs.get("tb").unwrap().max;
        rt.web_wheel_event(rune::WheelEvent::new(-(max_scroll + 40.0), 0.0).at(100.0, mid_y).precise(true));
        for _ in 0..10 {
            drive_poll_generic(&mut rt, DT);
        }
        let right_base = rect_of(&rt, "tb-tab-0")[0];
        let commits_right = rt.stats.commits;
        let tr = rt.clock();
        rt.web_wheel_event(rune::WheelEvent::new(-50.0, 0.0).at(100.0, mid_y).precise(true).time(Some(tr)));
        drive_poll_generic(&mut rt, DT);
        let right_pulled = rect_of(&rt, "tb-tab-0")[0];
        assert!(right_pulled < right_base - 1.0, "Tabs should bounce past right edge ({right_base} -> {right_pulled})");
        for _ in 0..60 {
            drive_poll_generic(&mut rt, DT);
        }
        assert_eq!(rt.stats.commits, commits_right, "right-edge bounce must commit zero times");

        // Sub-0.01/frame fade ramp drift check under live_only auditor.
        let mut audit = Runtime::new(ChartToastApp::new(), tabs_bounce_view, (200.0, 100.0), Env::new(true, 1.0));
        for _ in 0..8 {
            drive_poll_generic(&mut audit, DT);
        }
        audit.wheel_event(rune::WheelEvent::new(-10.0, 0.0).at(100.0, mid_y).precise(true));
        drive_poll_generic(&mut audit, AUDIT_DT);
        for _ in 0..10 {
            audit.wheel_event(rune::WheelEvent::new(-0.005, 0.0).at(100.0, mid_y).precise(true));
            drive_poll_generic(&mut audit, DT);
        }
        drive_poll_generic(&mut audit, AUDIT_DT);
        assert!(
            audit.live_only_warnings().is_empty(),
            "sub-0.01 fade-ramp scroll must not drift under live_only: {:?}",
            audit.live_only_warnings()
        );
    }
}
