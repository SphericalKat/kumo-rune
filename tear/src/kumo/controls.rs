use super::*;

pub const MOVES: &[Move] = &[
    // switch.tsx:348, `transition-all duration-150 ease-out`
    control("track/thumb", What::X, 150.0, |f, i, _| {
        f.parts[i].goal[0] - f.parts[f.parts[i].parent.unwrap_or(i)].goal[0]
    }),
    // switch.tsx:334, `transition-colors duration-150 ease-out`
    control("kit-root/#0/track", What::Fill, 150.0, |f, i, _| {
        let thumb = f.parts.iter().find(|p| p.parent == Some(i) && p.path.ends_with("/thumb"));
        thumb.map_or(0.0, |t| f32::from(t.goal[0] > f.parts[i].goal[0] + 1.0))
    }),
    // switch.tsx:334. The themed switch changes both ends of the colour with the theme, so its
    // track is timed instead; it sits in a keyed parent "themed" of the buttons model.
    timed("track", What::Fill, 150.0, OUT),
    timed("themed", What::Fill, 150.0, OUT),
    // sensitive-input.tsx:447, `transition-opacity`
    timed("secret/copy", What::Opacity, 100.0, DEFAULT),
    // switch.tsx:348, the thumb's colour, 150 ms ease-out
    timed("track/thumb/#0", What::Fill, 150.0, OUT),
    // the keyed themed switch has path themed/thumb; switch.tsx:348 also moves it (transition-all)
    control("themed/thumb", What::X, 150.0, |f, i, _| {
        f.parts[i].goal[0] - f.parts[f.parts[i].parent.unwrap_or(i)].goal[0]
    }),
    timed("themed/thumb/#0", What::Fill, 150.0, OUT),
    // button.tsx:82, an outline button's text and icon, `transition-colors`. Its ring is a shadow, which that leaves
    // out, and its background is clear.
    // One that has a press of its own has a box around it.
    timed("outline/#0/label", What::TextColor, 100.0, DEFAULT),
    timed("outline/#0/icon", What::TextColor, 100.0, DEFAULT),
    timed("outline/label", What::TextColor, 100.0, DEFAULT),
    timed("outline/icon", What::TextColor, 100.0, DEFAULT),
    // link.tsx:47, :52, :58, `transition-colors`
    timed("link/#0/#0", What::TextColor, 100.0, DEFAULT),
    // The underline at rest. The full one over it fades with the pointer.
    timed("link/#0/#1", What::Fill, 100.0, DEFAULT),
    // clipboard-text.tsx:317, :326, :336, `transition-all duration-200`
    timed("clip-copy", What::Fill, 200.0, DEFAULT),
    // Its left border is a line of its own in ours.
    timed("clip-copy/#1", What::Fill, 200.0, DEFAULT),
    timed("clip-copy-icon", What::Opacity, 200.0, DEFAULT),
    timed("clip-copy-icon", What::Y, 200.0, DEFAULT),
    timed("clip-copy-icon-glyph", What::TextColor, 200.0, DEFAULT),
    timed("clip-check", What::Opacity, 200.0, DEFAULT),
    timed("clip-check", What::Y, 200.0, DEFAULT),
    timed("clip-check-glyph", What::TextColor, 200.0, DEFAULT),
    // date-picker.tsx:77, `transition-colors` of a day
    timed("date-day-*", What::Fill, 100.0, DEFAULT),
    timed("date-day-*/*", What::TextColor, 100.0, DEFAULT),
    // the same class on the days that cannot be chosen, which have no key in ours
    timed("date-tab-*/#0/*/*/#0/#1", What::TextColor, 100.0, DEFAULT),
    // kumo-binding.css:391 and :434 to :510, `rdp-slide_*` and `rdp-fade_*`
    timed("date-tab-*", What::X, 200.0, CSS_OUT),
    timed("date-cap-*", What::Opacity, 200.0, CSS_OUT),
];
