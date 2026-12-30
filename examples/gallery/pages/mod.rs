//! One page for each component, with the demos of Kumo's documentation in the same order.

mod artifacts_data;

use kumo_rune::{Theme, Words};
use rune::{El, Tx};

/// A title and the demo.
pub type Demos = Vec<(&'static str, El)>;

/// German words for the demos that show translated text.
pub static GERMAN: Words = Words {
    breadcrumbs_label: "Navigationspfad",
    breadcrumbs_copy: "Kopieren",
    breadcrumbs_copy_tooltip: "In die Zwischenablage kopieren",
    label_optional: "(fakultativ)",
    label_tooltip: "Mehr Informationen",
    layer_dialog_close: "Schließen",
    layer_dialog_cancel: "Abbrechen",
};

macro_rules! pages {
    ($($group:literal: { $($module:ident $slug:literal $title:literal),* $(,)? })*) => {
        $($(pub mod $module;)*)*

        // Every page gets a field, also a page that keeps no state.
        #[allow(dead_code)]
        #[derive(Default)]
        pub struct States {
            $($(pub $module: $module::State,)*)*
        }

        /// The group, the slug and the title of every page.
        pub const PAGES: &[(&str, &str, &str)] = &[$($(($group, $slug, $title),)*)*];

        pub fn demos(slug: &str, s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
            match slug {
                $($($slug => $module::demos(s, k, layer),)*)*
                _ => vec![],
            }
        }

        /// The source file of a page.
        pub fn source(slug: &str) -> &'static str {
            match slug {
                $($($slug => include_str!(concat!(stringify!($module), ".rs")),)*)*
                _ => "",
            }
        }
    };
}

pages! {
    "": {
        themes "themes" "Themes",
    }
    "Components": {
        autocomplete "autocomplete" "Autocomplete",
        badge "badge" "Badge",
        banner "banner" "Banner",
        breadcrumbs "breadcrumbs" "Breadcrumbs",
        button "button" "Button",
        button_group "button-group" "Button Group",
        checkbox "checkbox" "Checkbox",
        clipboard_text "clipboard-text" "Clipboard Text",
        cloudflare_logo "cloudflare-logo" "Cloudflare Logo",
        code_highlighted "code-highlighted" "CodeHighlighted",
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
        input "input" "Input",
        input_area "input-area" "InputArea",
        input_group "input-group" "InputGroup",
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
        table "table" "Table",
        table_of_contents "table-of-contents" "Table of Contents",
        tag_input "tag-input" "Tag Input",
        tabs "tabs" "Tabs",
        text "text" "Text",
        toolbar "toolbar" "Toolbar",
        toast "toast" "Toast",
        tooltip "tooltip" "Tooltip",
    }
    "Charts": {
        charts "charts" "Charts",
        timeseries "timeseries" "Timeseries",
        maps "maps" "Maps",
        sankey "sankey" "Sankey",
        custom "custom" "Custom Chart",
    }
    "Blocks": {
        page_header "page-header" "Page Header",
        resource_list "resource-list" "Resource List",
        delete_resource "delete-resource" "Delete Resource",
        artifacts "artifacts" "Artifacts",
    }
}

/// The source of this file, for the words that several pages share.
pub const SHARED: &str = include_str!("mod.rs");

/// Runs the timers of the demos.
pub fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    let is_select = s.page.as_deref() == Some("select");
    let is_artifacts = s.page.as_deref() == Some("artifacts");
    let is_palette = s.page.is_none() || s.page.as_deref() == Some("command-palette");
    let is_maps = s.page.as_deref() == Some("maps");
    toast::poll(s, clock, tx)
        | (is_select && select::poll(s, clock, tx))
        | (is_artifacts && artifacts::poll(s, clock, tx))
        | (is_palette && s.pages.command_palette.poll(clock))
        | (is_maps && s.pages.maps.poll(clock, tx))
}
