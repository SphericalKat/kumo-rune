use kumo_rune::{Size, SkeletonLine, SkeletonVariant, Text, Theme};
use rune::{El, Shadow, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

fn line(seed: u64) -> SkeletonLine {
    SkeletonLine::new().seed(seed)
}

fn sketch(seed: u64) -> SkeletonLine {
    SkeletonLine::new().seed(seed).variant(SkeletonVariant::Sketch)
}

fn card(children: Vec<El>, k: &Theme) -> El {
    let ring = el()
        .shadow_outside()
        .box_shadow(Shadow { spread: 1.0, color: k.hairline, ..Shadow::default() });
    ring.radius(8.0).w(256.0).padding(16.0).children(children)
}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let block_height = [("32px", 32.0, 147314), ("48px", 48.0, 212000), ("64px", 64.0, 117202)]
        .map(|(label, height, seed)| {
            let tag = row()
                .w(40.73)
                .pin(Some(-48.73), Some(0.0), None, Some(0.0))
                .items_center()
                .justify_end()
                .pr(8.0)
                .border_sides([0.0, 2.0, 0.0, 0.0], k.fill)
                .border_layout()
                .child(Text::new(label).size(Size::Sm).build(k));
            el().w_full()
                .child(tag)
                .child(line(seed).block_height(height).build(k))
        });
    let sketch_card = card(
        vec![
            sketch(33008).min_width(40.0).max_width(60.0).block_height(16.0).build(k).mb(16.0),
            col()
                .gap(12.0)
                .children([
                    sketch(1577).build(k),
                    sketch(171102).build(k),
                    sketch(181839).min_width(50.0).max_width(70.0).build(k),
                ]),
            row()
                .gap(8.0)
                .mt(24.0)
                .children([
                    sketch(1091).min_width(100.0).max_width(100.0).width_points(96.0).height(36.0).build(k),
                    sketch(525).min_width(100.0).max_width(100.0).width_points(96.0).height(36.0).build(k),
                ]),
        ],
        k,
    );
    let card_demo = card(
        vec![
            el().h(16.0)
                .mb(16.0)
                .child(line(11855).min_width(40.0).max_width(60.0).build(k)),
            col()
                .gap(8.0)
                .children([
                    line(38112).build(k),
                    line(52732).build(k),
                    line(87173).min_width(50.0).max_width(70.0).build(k),
                ]),
        ],
        k,
    );
    vec![
        (
            "Default",
            col().w(256.0).gap(12.0).children([line(138064).build(k), line(23078).build(k), line(163742).build(k)]),
        ),
        (
            "Custom Widths",
            col().w(256.0).gap(12.0).children([
                line(19094).min_width(80.0).max_width(100.0).build(k),
                line(20007).min_width(60.0).max_width(80.0).build(k),
                line(35650).min_width(40.0).max_width(60.0).build(k),
            ]),
        ),
        (
            "Custom Height",
            col().w(256.0).gap(12.0).children([
                line(147433).height(8.0).build(k),
                line(528111).height(16.0).build(k),
                line(96672).height(24.0).build(k),
                line(127603).height(32.0).build(k),
            ]),
        ),
        ("Block Height", col().w(256.0).gap(4.0).children(block_height)),
        (
            "Sketch Variant",
            col().w(256.0).gap(12.0).children([sketch(237696).build(k), sketch(103441).build(k), sketch(189563).build(k)]),
        ),
        ("Sketch Card", sketch_card),
        ("Card", card_demo),
    ]
}
