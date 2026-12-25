use super::*;

pub const MOVES: &[Move] = &[
    // switch.tsx:348, `transition-all duration-150 ease-out`
    control("track/thumb", What::X, 150.0, |f, i, _| {
        f.parts[i].goal[0] - f.parts[f.parts[i].parent.unwrap_or(i)].goal[0]
    }),
    // switch.tsx:334, `transition-colors duration-150 ease-out`
    control("track", What::Fill, 150.0, |f, i, _| {
        let thumb = f.parts.iter().find(|p| p.parent == Some(i) && p.path.ends_with("/thumb"));
        thumb.map_or(0.0, |t| f32::from(t.goal[0] > f.parts[i].goal[0] + 1.0))
    }),
    // sensitive-input.tsx:447, `transition-opacity`
    timed("secret/copy", What::Opacity, 100.0, DEFAULT),
    // clipboard-text.tsx:317, :326, :336, `transition-all duration-200`
    timed("clip-copy", What::Fill, 200.0, DEFAULT),
    timed("clip-copy-icon", What::Opacity, 200.0, DEFAULT),
    timed("clip-copy-icon", What::Y, 200.0, DEFAULT),
    timed("clip-check", What::Opacity, 200.0, DEFAULT),
    timed("clip-check", What::Y, 200.0, DEFAULT),
    // date-picker.tsx:77, `transition-colors` of a day
    timed("date-day-*", What::Fill, 100.0, DEFAULT),
    timed("date-day-*/#0", What::Opacity, 100.0, DEFAULT),
    timed("date-day-*/#1", What::TextColor, 100.0, DEFAULT),
    // kumo-binding.css:391 and :434 to :510, `rdp-slide_*` and `rdp-fade_*`
    timed("date-tab-*", What::X, 200.0, CSS_OUT),
    timed("date-cap-*", What::Opacity, 200.0, CSS_OUT),
];
