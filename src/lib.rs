#![forbid(unsafe_code)]

mod artifacts;
mod base;
mod blocks;
mod button;
mod chart;
mod choice;
mod clipboard;
mod date;
mod dialog;
mod display;
mod field;
pub mod icons;
mod input;
mod loader;
mod nav;
mod palette;
mod popup;
mod select;
mod sidebar;
mod slider;
mod suggest;
mod theme;
mod toast;
pub mod type_;
mod ui;

pub use base::Size;
pub use blocks::{DeleteResource, DeleteState, PageHeader, ResourceListPage};
pub use button::{Button, ButtonGroup, ButtonVariant};
pub use chart::{
    ChartPalette, ChartTooltip, LinkColor, MapColors, NodeLabelLayout, PieChart, PieSlice, PieTooltipParams,
    SankeyChart, SankeyLink, SankeyNode, SankeyTooltipParams, Semantic, Sequential, TextColor, TooltipValue,
    format_number,
};
pub use choice::{Checkbox, RadioAppearance, RadioGroup, Switch};
pub use clipboard::{ClipboardText, InlineCopyText};
pub use date::DatePicker;
pub use dialog::{Dialog, DialogSize, LayerDialog};
pub use display::{
    Badge, BadgeVariant, Banner, BannerVariant, Breadcrumbs, CloudflareLogo, Code, Column, Empty, Flow, Grid,
    GridVariant, LayerCard, Link, LinkVariant, Meter, StatusDot, Table, TableOfContents, Text, Token, kbd, surface,
};
pub use field::{Field, Label};
pub use input::{
    Input, InputArea, InputGroup, SensitiveInput, TagInput, TagInputState, Toolbar, pressable, search_input,
};
pub use loader::{Loader, SkeletonLine};
pub use nav::{Collapsible, PageState, Pagination, Tabs};
pub use popup::{Dropdown, DropdownItem, Popover, Select, Tooltip};
pub use rune_headless::{DatePickerState, DateRange, DateValue, Placement, SelectOption, SelectState};
pub use slider::Slider;
pub use suggest::{Autocomplete, Combobox, CommandPalette, SuggestState};
pub use theme::Theme;
pub use toast::{Toast, ToastVariant, toasts};
pub use ui::Ui;

/// The window's root: `page` fills it, and the popups that components pushed into `layer` sit on top.
///
/// Hover colours and layout changes land at once, as Kumo's do. For motion of your own inside the page, call
/// [`rune::El::animated_changes`] on the element that moves.
pub fn root(page: rune::El, layer: Vec<rune::El>) -> rune::El {
    rune_headless::root(page.instant_changes().hover_motion_within(rune::Anim::INSTANT, rune::Anim::INSTANT), layer)
}
