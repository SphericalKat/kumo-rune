use kumo_rune::{Size, Slider, Text, Theme};
use rune::{El, col};

use super::Demos;

pub struct State {
    hero: (f32, f32),
    price: (f32, f32),
    volume: f32,
    match_count: f32,
    sampling: f32,
    sizes: (f32, f32),
    brightness: f32,
    locked: f32,
}

impl Default for State {
    fn default() -> State {
        State {
            hero: (25.0, 75.0),
            price: (25.0, 75.0),
            volume: 40.0,
            match_count: 2.0,
            sampling: 0.25,
            sizes: (30.0, 30.0),
            brightness: 50.0,
            locked: 70.0,
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.slider
}

fn price_range(key: &str, value: (f32, f32), set: fn(&mut State, (f32, f32)), k: &Theme) -> El {
    Slider::range(key, "Price range", value.0, value.1)
        .get_aria_label(|index| if index == 0 { "Minimum price" } else { "Maximum price" }.into())
        .width(288.0)
        .on_range_change(move |s: &mut crate::State, low, high| set(state(s), (low, high)))
        .build(k)
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.slider;
    let basic = Slider::new("volume", "Volume", page.volume)
        .width(288.0)
        .on_change(|s: &mut crate::State, value| state(s).volume = value)
        .build(k);
    let step = Slider::new("match-count", "Match count", page.match_count)
        .limits(0.0, 5.0)
        .width(288.0)
        .on_change(|s: &mut crate::State, value| state(s).match_count = value)
        .build(k);
    let format = Slider::new("sampling", "Sampling rate", page.sampling)
        .limits(0.0, 1.0)
        .step(0.05)
        .format(|value| format!("{}%", (value * 100.0).round() as i32))
        .width(288.0)
        .on_change(|s: &mut crate::State, value| state(s).sampling = value)
        .build(k);
    let sizes = col()
        .w(288.0)
        .gap(24.0)
        .child(
            Slider::new("small", "Small", page.sizes.0)
                .size(Size::Sm)
                .on_change(|s: &mut crate::State, value| state(s).sizes.0 = value)
                .build(k),
        )
        .child(
            Slider::new("base", "Base", page.sizes.1)
                .on_change(|s: &mut crate::State, value| state(s).sizes.1 = value)
                .build(k),
        );
    let controlled = col()
        .w(288.0)
        .gap(12.0)
        .child(
            Slider::new("brightness", "Brightness", page.brightness)
                .on_change(|s: &mut crate::State, value| state(s).brightness = value)
                .build(k),
        )
        .child(Text::new(format!("Brightness: {}%", page.brightness)).size(Size::Sm).secondary().build(k));
    let disabled = Slider::new("locked", "Locked", page.locked)
        .width(288.0)
        .disabled(true)
        .on_change(|s: &mut crate::State, value| state(s).locked = value)
        .build(k);
    vec![
        ("Price range", price_range("price-range-hero", page.hero, |s, value| s.hero = value, k)),
        ("Basic", basic),
        ("Range", price_range("price-range", page.price, |s, value| s.price = value, k)),
        ("Step", step),
        ("Format", format),
        ("Sizes", sizes),
        ("Controlled", controlled),
        ("Disabled", disabled),
    ]
}
