use kumo_rune::{Size, Text, Theme};
use rune::{El, GridTrack, col, el};

use super::Demos;

#[derive(Default)]
pub struct State {}

// code: Variants
fn card(k: &Theme) -> El {
    col()
        .justify_end()
        .gap(4.0)
        .padding(16.0)
        .radius(8.0)
        .border(1.0, k.hairline)
        .border_layout()
        .fill(k.base)
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Variants
    let mono = |t: &str| Text::new(t).mono().secondary().build(k);
    let sample = |a: El, b: &str| card(k).child(a).child(mono(b));
    let cards = vec![
        sample(Text::new("Heading").heading().build(k), "text-lg (16px)"),
        sample(Text::new("Heading large").heading().size(Size::Lg).level(2).build(k), "text-xl (20px)"),
        sample(Text::new("Body").build(k), "text-base (14px)"),
        sample(Text::new("Body bold").bold().build(k), "text-base (14px)"),
        sample(Text::new("Body lg").size(Size::Lg).build(k), "text-lg (16px)"),
        sample(Text::new("Body sm").size(Size::Sm).build(k), "text-sm (13px)"),
        sample(Text::new("Body xs").size(Size::Xs).build(k), "text-xs (12px)"),
        sample(Text::new("Body secondary").secondary().build(k), "text-base (14px)"),
        sample(Text::new("Monospace").mono().build(k), "text-sm (13px)"),
        sample(Text::new("Monospace lg").mono().size(Size::Lg).build(k), "text-base (14px)"),
        sample(Text::new("Monospace secondary").mono().secondary().build(k), "text-sm (13px)"),
        sample(Text::new("Success").success().build(k), "text-base (14px)"),
        sample(Text::new("Error").error().build(k), "text-base (14px)"),
    ];
    let columns = match s.window.get().0 {
        w if w >= 1024.0 => 3,
        w if w >= 768.0 => 2,
        _ => 1,
    };
    let grid = el().w_full().grid_columns(&vec![GridTrack::fr(1.0); columns]).gap(16.0).children(cards);
    // end

    // code: Truncate
    let truncate = el()
        .w(256.0)
        .radius(8.0)
        .border(1.0, k.hairline)
        .border_layout()
        .fill(k.base)
        .padding(16.0)
        .child(
            Text::new(
                "This is a long piece of text that will be truncated with an ellipsis when it overflows its \
                 container.",
            )
            .truncate()
            .build(k),
        );
    // end

    vec![("Variants", grid), ("Truncate", truncate)]
}
