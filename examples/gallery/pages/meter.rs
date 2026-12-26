use kumo_rune::{Meter, Theme};
use rune::El;

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Default
    let default_meter = Meter::new("Storage used", 0.65).build(k);
    // end

    // code: Basic
    let basic = Meter::new("Storage used", 0.65).build(k);
    // end

    // code: Custom Value Display
    let custom_value = Meter::new("API requests", 0.75).value_text("750 / 1,000").build(k);
    // end

    // code: Hidden Value
    let hidden_value = Meter::new("Progress", 0.40).show_value(false).build(k);
    // end

    // code: Full Meter
    let full = Meter::new("Quota reached", 1.0).build(k);
    // end

    // code: Low Value
    let low = Meter::new("Memory usage", 0.15).build(k);
    // end

    vec![
        ("Default", default_meter),
        ("Basic", basic),
        ("Custom Value Display", custom_value),
        ("Hidden Value", hidden_value),
        ("Full Meter", full),
        ("Low Value", low),
    ]
}
