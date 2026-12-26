use kumo_rune::{Size, SkeletonLine, SkeletonVariant, Text, Theme};
use rune::{El, Shadow, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

// code: Block Height
fn block_row(label: &str, height: f32, seed: u64, k: &Theme) -> El {
    let tag = row()
        .w(40.73)
        .pin(Some(-48.73), Some(0.0), None, Some(0.0))
        .items_center()
        .justify_end()
        .pr(8.0)
        .border_sides([0.0, 2.0, 0.0, 0.0], k.fill)
        .border_layout()
        .child(Text::new(label).size(Size::Sm).build(k));
    el().w_full().child(tag).child(SkeletonLine::new().seed(seed).block_height(height).build(k))
}
// end

// code: Sketch Card | Card
fn card(children: Vec<El>, k: &Theme) -> El {
    let ring = el()
        .shadow_outside()
        .box_shadow(Shadow { spread: 1.0, color: k.hairline, ..Shadow::default() });
    ring.radius(8.0).w(256.0).padding(16.0).children(children)
}
// end

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Default
    let default_lines = col().w(256.0).gap(12.0).children([
        SkeletonLine::new().seed(138064).build(k),
        SkeletonLine::new().seed(23078).build(k),
        SkeletonLine::new().seed(163742).build(k),
    ]);
    // end

    // code: Custom Widths
    let custom_widths = col().w(256.0).gap(12.0).children([
        SkeletonLine::new().seed(19094).min_width(80.0).max_width(100.0).build(k),
        SkeletonLine::new().seed(20007).min_width(60.0).max_width(80.0).build(k),
        SkeletonLine::new().seed(35650).min_width(40.0).max_width(60.0).build(k),
    ]);
    // end

    // code: Custom Height
    let custom_height = col().w(256.0).gap(12.0).children([
        SkeletonLine::new().seed(147433).height(8.0).build(k),
        SkeletonLine::new().seed(528111).height(16.0).build(k),
        SkeletonLine::new().seed(96672).height(24.0).build(k),
        SkeletonLine::new().seed(127603).height(32.0).build(k),
    ]);
    // end

    // code: Block Height
    let block_height = col().w(256.0).gap(4.0).children([
        block_row("32px", 32.0, 147314, k),
        block_row("48px", 48.0, 212000, k),
        block_row("64px", 64.0, 117202, k),
    ]);
    // end

    // code: Sketch Variant
    let sketch_variant = col().w(256.0).gap(12.0).children([
        SkeletonLine::new().seed(237696).variant(SkeletonVariant::Sketch).build(k),
        SkeletonLine::new().seed(103441).variant(SkeletonVariant::Sketch).build(k),
        SkeletonLine::new().seed(189563).variant(SkeletonVariant::Sketch).build(k),
    ]);
    // end

    // code: Sketch Card
    let sketch_card = card(
        vec![
            SkeletonLine::new()
                .seed(33008)
                .variant(SkeletonVariant::Sketch)
                .min_width(40.0)
                .max_width(60.0)
                .block_height(16.0)
                .build(k)
                .mb(16.0),
            col().gap(12.0).children([
                SkeletonLine::new().seed(1577).variant(SkeletonVariant::Sketch).build(k),
                SkeletonLine::new().seed(171102).variant(SkeletonVariant::Sketch).build(k),
                SkeletonLine::new()
                    .seed(181839)
                    .variant(SkeletonVariant::Sketch)
                    .min_width(50.0)
                    .max_width(70.0)
                    .build(k),
            ]),
            row().gap(8.0).mt(24.0).children([
                SkeletonLine::new()
                    .seed(1091)
                    .variant(SkeletonVariant::Sketch)
                    .min_width(100.0)
                    .max_width(100.0)
                    .width_points(96.0)
                    .height(36.0)
                    .build(k),
                SkeletonLine::new()
                    .seed(525)
                    .variant(SkeletonVariant::Sketch)
                    .min_width(100.0)
                    .max_width(100.0)
                    .width_points(96.0)
                    .height(36.0)
                    .build(k),
            ]),
        ],
        k,
    );
    // end

    // code: Card
    let card_demo = card(
        vec![
            el().h(16.0)
                .mb(16.0)
                .child(SkeletonLine::new().seed(11855).min_width(40.0).max_width(60.0).build(k)),
            col().gap(8.0).children([
                SkeletonLine::new().seed(38112).build(k),
                SkeletonLine::new().seed(52732).build(k),
                SkeletonLine::new().seed(87173).min_width(50.0).max_width(70.0).build(k),
            ]),
        ],
        k,
    );
    // end

    vec![
        ("Default", default_lines),
        ("Custom Widths", custom_widths),
        ("Custom Height", custom_height),
        ("Block Height", block_height),
        ("Sketch Variant", sketch_variant),
        ("Sketch Card", sketch_card),
        ("Card", card_demo),
    ]
}
