//! One page for each component, with the demos of Kumo's documentation in the same order.

use kumo_rune::Theme;
use rune::{El, Tx};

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

        pub fn demos(slug: &str, s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
            if slug == "layer-order" {
                return layer_order::demos(s, k, layer);
            }
            match slug {
                $($($slug => $module::demos(s, k, layer),)*)*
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

/// Runs the timers of the demos.
pub fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    toast::poll(s, clock, tx)
        | (s.page.as_deref() == Some("select") && select::poll(s, clock, tx))
        | s.pages.command_palette.poll(clock)
        | s.pages.maps.poll(clock, tx)
}

/// The window width the pages lay out for.
pub fn width() -> f32 {
    rune::memo::window_width().unwrap_or(1088.0)
}
