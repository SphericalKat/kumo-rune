use kumo_rune::{Size, Slider, Text, Theme, ThumbAlignment, ThumbCollision};
use rune::{El, col};

use super::Demos;

pub struct State {
    // code: Price range
    hero: (f32, f32),
    // end
    // code: Basic
    volume: f32,
    // end
    // code: Range
    price: (f32, f32),
    // end
    // code: Step
    match_count: f32,
    // end
    // code: Format
    sampling: f32,
    // end
    // code: Sizes
    sizes: (f32, f32),
    // end
    // code: Controlled
    brightness: f32,
    // end
    // code: Disabled
    locked: f32,
    // end
    // code: Ten steps apart
    steps: (f32, f32),
    // end
    // code: Swap
    swap: (f32, f32),
    // end
    // code: Stop
    stop: (f32, f32),
    // end
    // code: Centred
    centred: f32,
    // end
    // code: Centred range
    centred_range: (f32, f32),
    // end
    // code: Large step
    large: f32,
    // end
    // code: Committed
    committed: f32,
    live: f32,
    // end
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
            steps: (25.0, 75.0),
            swap: (25.0, 75.0),
            stop: (25.0, 75.0),
            centred: 40.0,
            centred_range: (25.0, 75.0),
            large: 40.0,
            committed: 40.0,
            live: 40.0,
        }
    }
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Price range
    let hero = Slider::range("price-range-hero", "Price range", s.pages.slider.hero.0, s.pages.slider.hero.1)
        .get_aria_label(|index| if index == 0 { "Minimum price" } else { "Maximum price" }.into())
        .width(288.0)
        .on_range_change(|s: &mut crate::State, low, high| s.pages.slider.hero = (low, high))
        .build(k);
    // end

    // code: Basic
    let basic = Slider::new("volume", "Volume", s.pages.slider.volume)
        .width(288.0)
        .on_change(|s: &mut crate::State, value| s.pages.slider.volume = value)
        .build(k);
    // end

    // code: Range
    let range = Slider::range("price-range", "Price range", s.pages.slider.price.0, s.pages.slider.price.1)
        .get_aria_label(|index| if index == 0 { "Minimum price" } else { "Maximum price" }.into())
        .width(288.0)
        .on_range_change(|s: &mut crate::State, low, high| s.pages.slider.price = (low, high))
        .build(k);
    // end

    // code: Step
    let step = Slider::new("match-count", "Match count", s.pages.slider.match_count)
        .limits(0.0, 5.0)
        .width(288.0)
        .on_change(|s: &mut crate::State, value| s.pages.slider.match_count = value)
        .build(k);
    // end

    // code: Format
    let format = Slider::new("sampling", "Sampling rate", s.pages.slider.sampling)
        .limits(0.0, 1.0)
        .step(0.05)
        .format(|value| format!("{}%", (value * 100.0).round() as i32))
        .width(288.0)
        .on_change(|s: &mut crate::State, value| s.pages.slider.sampling = value)
        .build(k);
    // end

    // code: Sizes
    let sizes = col()
        .w(288.0)
        .gap(24.0)
        .child(
            Slider::new("small", "Small", s.pages.slider.sizes.0)
                .size(Size::Sm)
                .on_change(|s: &mut crate::State, value| s.pages.slider.sizes.0 = value)
                .build(k),
        )
        .child(
            Slider::new("base", "Base", s.pages.slider.sizes.1)
                .on_change(|s: &mut crate::State, value| s.pages.slider.sizes.1 = value)
                .build(k),
        );
    // end

    // code: Controlled
    let controlled = col()
        .w(288.0)
        .gap(12.0)
        .child(
            Slider::new("brightness", "Brightness", s.pages.slider.brightness)
                .on_change(|s: &mut crate::State, value| s.pages.slider.brightness = value)
                .build(k),
        )
        .child(Text::new(format!("Brightness: {}%", s.pages.slider.brightness)).size(Size::Sm).secondary().build(k));
    // end

    // code: Disabled
    let disabled = Slider::new("locked", "Locked", s.pages.slider.locked)
        .width(288.0)
        .disabled(true)
        .on_change(|s: &mut crate::State, value| s.pages.slider.locked = value)
        .build(k);
    // end

    // code: Ten steps apart
    let steps = Slider::range("steps", "Ten steps apart", s.pages.slider.steps.0, s.pages.slider.steps.1)
        .min_steps_between_values(10.0)
        .width(288.0)
        .on_range_change(|s: &mut crate::State, low, high| s.pages.slider.steps = (low, high))
        .build(k);
    // end

    // code: Swap
    let swap = Slider::range("swap", "Swap", s.pages.slider.swap.0, s.pages.slider.swap.1)
        .thumb_collision(ThumbCollision::Swap)
        .width(288.0)
        .on_range_change(|s: &mut crate::State, low, high| s.pages.slider.swap = (low, high))
        .build(k);
    // end

    // code: Stop
    let stop = Slider::range("stop", "Stop", s.pages.slider.stop.0, s.pages.slider.stop.1)
        .thumb_collision(ThumbCollision::None)
        .width(288.0)
        .on_range_change(|s: &mut crate::State, low, high| s.pages.slider.stop = (low, high))
        .build(k);
    // end

    // code: Centred
    let centred = Slider::new("centred", "Centred", s.pages.slider.centred)
        .thumb_alignment(ThumbAlignment::Center)
        .width(288.0)
        .on_change(|s: &mut crate::State, value| s.pages.slider.centred = value)
        .build(k);
    // end

    // code: Centred range
    let centred_range =
        Slider::range("centred-range", "Centred range", s.pages.slider.centred_range.0, s.pages.slider.centred_range.1)
            .thumb_alignment(ThumbAlignment::Center)
            .width(288.0)
            .on_range_change(|s: &mut crate::State, low, high| s.pages.slider.centred_range = (low, high))
            .build(k);
    // end

    // code: Large step
    let large = Slider::new("large", "Large step 25", s.pages.slider.large)
        .large_step(25.0)
        .width(288.0)
        .on_change(|s: &mut crate::State, value| s.pages.slider.large = value)
        .build(k);
    // end

    // code: Committed
    let committed = col()
        .w(288.0)
        .gap(12.0)
        .child(
            Slider::new("committed", "Committed", s.pages.slider.live)
                .width(288.0)
                .on_change(|s: &mut crate::State, value| s.pages.slider.live = value)
                .on_value_committed(|s: &mut crate::State, value| s.pages.slider.committed = value)
                .build(k),
        )
        .child(Text::new(format!("Committed: {}", s.pages.slider.committed)).size(Size::Sm).secondary().build(k));
    // end

    vec![
        ("Price range", hero),
        ("Basic", basic),
        ("Range", range),
        ("Step", step),
        ("Format", format),
        ("Sizes", sizes),
        ("Controlled", controlled),
        ("Disabled", disabled),
        ("Ten steps apart", steps),
        ("Swap", swap),
        ("Stop", stop),
        ("Centred", centred),
        ("Centred range", centred_range),
        ("Large step", large),
        ("Committed", committed),
    ]
}
