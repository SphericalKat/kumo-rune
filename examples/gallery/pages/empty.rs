use kumo_rune::{Button, Empty, Size, Text, Theme, icons};
use rune::{El, col, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let basic = Empty::new("No results found")
        .description("Try adjusting your search or filter to find what you're looking for.")
        .build(k);
    let sizes = col().gap(32.0).children([("Small", Size::Sm, 32.0), ("Base", Size::Base, 48.0), ("Large", Size::Lg, 64.0)].map(
        |(label, size, icon)| {
            col().child(Text::new(label).size(Size::Sm).secondary().build(k).mb(8.0))
                .child(
                    Empty::new("No data available")
                        .description("There is no data to display.")
                        .icon(&icons::DATABASE)
                        .icon_size(icon)
                        .icon_color(k.text_inactive)
                        .size(size)
                        .build(k),
                )
        },
    ));
    vec![
        (
            "Default",
            Empty::new("No packages found")
                .description("Get started by installing your first package.")
                .icon(&icons::PACKAGE)
                .command("cargo add kumo-rune --git https://github.com/SphericalKat/kumo-rune --branch main")
                .copies(&s.ui, "empty-command")
                .content(
                    row().gap(8.0).children([
                        Button::new("See examples").icon(&icons::CODE).build(k),
                        Button::new("View documentation").icon(&icons::GLOBE).primary().build(k),
                    ]),
                )
                .build(k),
        ),
        ("Basic", basic),
        ("Sizes", sizes),
        (
            "With Command Line",
            Empty::new("No projects found")
                .description("Get started by creating your first project using the command below.")
                .icon(&icons::FOLDER_OPEN)
                .icon_color(k.text_inactive)
                .command("cargo new kumo-project")
                .copies(&s.ui, "empty-project-command")
                .build(k),
        ),
        (
            "With Actions",
            Empty::new("No connection")
                .description("Unable to connect to the server. Please check your connection and try again.")
                .icon(&icons::CLOUD_SLASH)
                .icon_color(k.text_inactive)
                .content(
                    row().gap(8.0).children([
                        Button::new("Retry").primary().build(k),
                        Button::new("Go Back").build(k),
                    ]),
                )
                .build(k),
        ),
        ("Minimal", Empty::new("Nothing here").build(k)),
    ]
}
