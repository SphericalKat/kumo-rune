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
                rt.wheel(200.0, 200.0, -10.0);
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
                audit.wheel(200.0, 200.0, -10.0);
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
        for _ in 0..10 {
            drive_poll_generic(&mut rt, DT);
        }
        let min_x = rt.state.ui.flow.get("panflow").map_or(0.0, |m| {
            let content_w = m.nodes.values().map(|n| n.width).sum::<f32>() + 64.0 * 2.0;
            (m.wrapper.unwrap()[2] - 32.0 - content_w).min(0.0)
        });
        assert!(min_x < -40.0, "expected overflowing horizontal Flow canvas (min_x={min_x})");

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
        assert!(
            pan_mid_coast < pan_before_release,
            "Flow pan should keep gliding after release (release={pan_before_release}, mid={pan_mid_coast})"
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
    }
}
