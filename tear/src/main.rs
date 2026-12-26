//! Tear models for kumo-rune. Run them with `tear test tear/Cargo.toml`.

mod artifacts;
mod buttons;
mod clipboard_text;
mod code;
mod date;
mod delete_resource;
mod driver;
mod dropdown;
mod fields;
mod folds;
mod kumo;
mod layers;
mod media;
mod motion;
mod pagination;
mod popups;
mod select;
mod sensitive;
mod sidebar;
mod slider;
mod states;
mod suggest;
mod table;
mod tabs;
mod tags;
mod toast;
mod toc;
mod toolbar;
mod tooltip;

fn main() -> std::io::Result<()> {
    tear_host::serve_tests(vec![
        Box::new(sensitive::model()),
        Box::new(suggest::fields_model()),
        Box::new(suggest::palette_model()),
        Box::new(popups::popups_model()),
        Box::new(popups::dialogs_model()),
        Box::new(toast::model()),
        Box::new(tabs::model()),
        Box::new(pagination::model()),
        Box::new(date::model()),
        Box::new(sidebar::model()),
        Box::new(slider::model()),
        Box::new(table::model()),
        Box::new(tags::model()),
        Box::new(dropdown::model()),
        Box::new(fields::typing_model()),
        Box::new(fields::picking_model()),
        Box::new(select::model()),
        Box::new(layers::model()),
        Box::new(tooltip::model()),
        Box::new(delete_resource::model()),
        Box::new(folds::model()),
        Box::new(artifacts::tree_model()),
        Box::new(artifacts::tabs_model()),
        Box::new(toolbar::model()),
        Box::new(clipboard_text::model()),
        Box::new(buttons::model()),
        Box::new(states::model()),
        Box::new(toc::model()),
        Box::new(code::model()),
        Box::new(media::model()),
    ])
}
