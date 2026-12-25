//! One page for each component, with the demos of Kumo's documentation in the same order.

use std::cell::Cell;

use kumo_rune::Theme;
use rune::El;

thread_local! {
    static WIDTH: Cell<f32> = const { Cell::new(689.0) };
}

/// The window width for responsive demos, set by the gallery before it builds them.
pub fn set_width(width: f32) {
    WIDTH.with(|w| w.set(width));
}

/// The width the demo is laid out at.
pub fn width() -> f32 {
    WIDTH.with(Cell::get)
}

/// A title and the demo.
pub type Demos = Vec<(&'static str, El)>;

mod layer_order;

macro_rules! pages {
    ($($group:literal: { $($module:ident $slug:literal $title:literal),* $(,)? })*) => {
        $($(mod $module;)*)*

        #[derive(Default)]
        pub struct States {
            $($(pub $module: $module::State,)*)*
            pub layer_order: layer_order::State,
        }

        /// The group, the slug and the title of every page.
        pub const PAGES: &[(&str, &str, &str)] = &[$($(($group, $slug, $title),)*)*];

        pub fn demos(slug: &str, s: &crate::State, width: f32, height: f32, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
            if slug == "layer-order" {
                return layer_order::demos(s, width, height, k, layer);
            }
            match slug {
                $($($slug => $module::demos(s, width, height, k, layer),)*)*
                _ => vec![],
            }
        }
    };
}

pages! {
    "Components": {
        autocomplete "autocomplete" "Autocomplete",
        badge "badge" "Badge",
        banner "banner" "Banner",
        breadcrumbs "breadcrumbs" "Breadcrumbs",
        button_group "button-group" "Button Group",
        button "button" "Button",
        checkbox "checkbox" "Checkbox",
        clipboard_text "clipboard-text" "Clipboard Text",
        cloudflare_logo "cloudflare-logo" "Cloudflare Logo",
        code_highlighted "code-highlighted" "Code Highlighted",
        collapsible "collapsible" "Collapsible",
        combobox "combobox" "Combobox",
        command_palette "command-palette" "Command Palette",
        date_picker "date-picker" "Date Picker",
        dialog "dialog" "Dialog",
        dropdown "dropdown" "Dropdown",
        empty "empty" "Empty",
        field "field" "Field",
        flow "flow" "Flow",
        grid "grid" "Grid",
        inline_copy_text "inline-copy-text" "Inline Copy Text",
        input_area "input-area" "Input Area",
        input_group "input-group" "Input Group",
        input "input" "Input",
        label "label" "Label",
        layer_card "layer-card" "Layer Card",
        layer_dialog "layer-dialog" "Layer Dialog",
        link "link" "Link",
        loader "loader" "Loader",
        meter "meter" "Meter",
        pagination "pagination" "Pagination",
        popover "popover" "Popover",
        radio "radio" "Radio",
        select "select" "Select",
        sensitive_input "sensitive-input" "Sensitive Input",
        sidebar "sidebar" "Sidebar",
        skeleton_line "skeleton-line" "Skeleton Line",
        slider "slider" "Slider",
        switch "switch" "Switch",
        table_of_contents "table-of-contents" "Table Of Contents",
        table "table" "Table",
        tabs "tabs" "Tabs",
        tag_input "tag-input" "Tag Input",
        text "text" "Text",
        toast "toast" "Toast",
        toolbar "toolbar" "Toolbar",
        tooltip "tooltip" "Tooltip",
    }
    "Charts": {
        timeseries "timeseries" "Timeseries",
        sankey "sankey" "Sankey",
        maps "maps" "Maps",
        custom "custom" "Custom Chart",
    }
    "Blocks": {
        page_header "page-header" "Page Header",
        resource_list "resource-list" "Resource List",
        delete_resource "delete-resource" "Delete Resource",
        artifacts "artifacts" "Artifacts",
    }
}
