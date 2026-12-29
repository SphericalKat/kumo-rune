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

fn root_with_highlight(page: rune::El, mut layer: Vec<rune::El>, highlight: rune::Color) -> rune::El {
    let finish = |e| base::selectable_texts(base::colors_at_once(e), highlight);
    let page = finish(page).instant_changes().hover_motion_within(rune::Anim::INSTANT, rune::Anim::INSTANT);
    let watches = base::take_watches(&mut layer);
    let mut layer: Vec<_> = layer.into_iter().map(|e| base::still_layer(e, finish)).collect();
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
