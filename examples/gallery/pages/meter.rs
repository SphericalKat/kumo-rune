use kumo_rune::{Meter, Theme};
use rune::El;

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    vec![
        ("Default", Meter::new("Storage used", 0.65).build(k)),
        ("Basic", Meter::new("Storage used", 0.65).build(k)),
        ("Custom Value Display", Meter::new("API requests", 0.75).value_text("750 / 1,000").build(k)),
        ("Hidden Value", Meter::new("Progress", 0.40).show_value(false).build(k)),
        ("Full Meter", Meter::new("Quota reached", 1.0).build(k)),
        ("Low Value", Meter::new("Memory usage", 0.15).build(k)),
    ]
}
