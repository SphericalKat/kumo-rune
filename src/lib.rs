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
