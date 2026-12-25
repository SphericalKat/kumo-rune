use kumo_rune::{
    Flow, FlowAlign, FlowAnchor, FlowList, FlowNode, FlowOrientation, FlowParallel, FlowParallelAlign, Theme, Ui,
};
use rune::{Color, El, Shadow, TextStyle, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

const BODY: TextStyle = TextStyle::new(16.0, 400.0).lh(20.0).features("'cv02' 1, 'cv03' 1, 'cv04' 1, 'calt' 1");
const MEDIUM: TextStyle = TextStyle { weight: 500.0, ..BODY };
const SM_SHADOW: [Shadow; 2] = [
    Shadow { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Color { r: 0.0, g: 0.0, b: 0.0, a: 26.0 / 255.0 }, inset: false },
    Shadow {
        x: 0.0,
        y: 1.0,
        blur: 2.0,
        spread: -1.0,
        color: Color { r: 0.0, g: 0.0, b: 0.0, a: 26.0 / 255.0 },
        inset: false,
    },
];

/// One line of Kumo text at the browser baseline for a 16 on 20 Inter style.
fn words(label: &str, style: TextStyle, color: Color) -> El {
    rune::text(label).font(style).color(color).offset(0.0, 0.1796)
}

fn circle(k: &Theme) -> El {
    el().size(16.0, 16.0).radius(8.0).fill(k.hairline)
}

fn parallel(ui: &Ui, key: &str, k: &Theme, layer: &mut Vec<El>) -> El {
    Flow::new(ui, key)
        .node("Start")
        .parallel(
            FlowParallel::new()
                .list(FlowList::new().node("Branch A1").node("Branch A2"))
                .node("Branch B")
                .node("Branch C"),
        )
        .node("End")
        .build(k, layer)
}

pub fn demos(s: &crate::State, _: f32, _: f32, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let ui = &s.ui;
    let basic = Flow::new(ui, "flow-basic").node("Step 1").node("Step 2").node("Step 3").build(k, layer);
    let hero = parallel(ui, "flow-hero", k, layer);
    let branches = parallel(ui, "flow-parallel", k, layer);
    let vertical = Flow::new(ui, "flow-vertical")
        .orientation(FlowOrientation::Vertical)
        .node("Step 1")
        .node("Step 2")
        .node("Step 3")
        .build(k, layer);
    let vertical_parallel = Flow::new(ui, "flow-vertical-parallel")
        .orientation(FlowOrientation::Vertical)
        .align(FlowAlign::Center)
        .node("Start")
        .parallel(
            FlowParallel::new().node("Branch A").node("Branch B").node("Branch C"),
        )
        .node("End")
        .build(k, layer);
    let custom = Flow::new(ui, "flow-custom")
        .node_with(FlowNode::custom(circle(k)))
        .node_with(FlowNode::custom(
            el()
                .px(12.0)
                .py(8.0)
                .radius(8.0)
                .fill(k.contrast)
                .child(words("my-worker", MEDIUM, k.text_inverse)),
        ))
        .build(k, layer);
    let centered = Flow::new(ui, "flow-centered")
        .align(FlowAlign::Center)
        .node_with(FlowNode::custom(circle(k)))
        .node("my-worker")
        .node_with(FlowNode::custom(
            el().px(12.0)
                .py(24.0)
                .radius(6.0)
                .fill(k.base)
                .shadow_outside()
                .box_shadow(Shadow { spread: 1.0, color: k.hairline, ..Shadow::default() })
                .box_shadow(SM_SHADOW[0])
                .box_shadow(SM_SHADOW[1])
                .child(words("Taller node", BODY, k.text_default)),
        ))
        .build(k, layer);
    let complex = Flow::new(ui, "flow-complex")
        .parallel(FlowParallel::new().node("HTTP Trigger").node("Cron Trigger"))
        .node("Process Request")
        .parallel(
            FlowParallel::new()
                .node("Log Analytics")
                .node("Update Cache")
                .node("Send Notification"),
        )
        .node("Complete")
        .build(k, layer);
    let anchor_node = FlowNode::custom(
        col().radius(8.0)
            .fill(k.overlay)
            .shadow_outside()
            .box_shadow(Shadow { spread: 1.0, color: k.hairline, ..Shadow::default() }),
    )
        .anchor(FlowAnchor::end(
            row()
                .h(40.0)
                .items_center()
                .px(10.0)
                .child(words("my-worker", BODY, k.text_subtle)),
        ))
        .anchor(FlowAnchor::start(
            el().mx(6.0)
                .mb(6.0)
                .px(8.0)
                .py(6.0)
                .radius(4.0)
                .fill(k.base)
                .shadow_outside()
                .box_shadow(Shadow { spread: 1.0, color: k.hairline, ..Shadow::default() })
                .box_shadow(SM_SHADOW[0])
                .box_shadow(SM_SHADOW[1])
                .child(
                    row()
                        .child(words("Bindings", BODY, k.text_default))
                        .child(el().ml(12.0).child(words("2", BODY, k.text_subtle))),
                ),
        ));
    let anchor = Flow::new(ui, "flow-anchor")
        .node("Load balancer")
        .node_with(anchor_node)
        .parallel(FlowParallel::new().node("DATABASE").node("OTHER_SERVICE"))
        .build(k, layer);
    let panning = Flow::new(ui, "flow-panning")
        .radius(8.0)
        .border(1.0, k.hairline)
        .node("Start")
        .node("Authenticate")
        .node("Validate")
        .node("Transform")
        .node("Process")
        .node("Store")
        .node("Notify")
        .node("Log")
        .node("Complete")
        .node("End")
        .build(k, layer);
    let disabled = Flow::new(ui, "flow-disabled")
        .node("Request")
        .parallel(
            FlowParallel::new()
                .node("Primary Handler")
                .node_with(FlowNode::new("Backup Handler (disabled)").disabled(true)),
        )
        .node("Response")
        .build(k, layer);
    let align_end = Flow::new(ui, "flow-align-end")
        .node("Start")
        .parallel(
            FlowParallel::new()
                .align(FlowParallelAlign::End)
                .node("Short")
                .node("Medium Length")
                .node("Very Long Node Name"),
        )
        .node("End")
        .build(k, layer);
    let nested = Flow::new(ui, "flow-nested")
        .parallel(
            FlowParallel::new()
                .list(FlowList::new().node("Client Users").node("Engineering Team Access"))
                .list(
                    FlowList::new()
                        .parallel(
                            FlowParallel::new()
                                .node("All Authenticated Users")
                                .node("Client Users")
                                .node("Site Users"),
                        )
                        .node("Contractor Access"),
                ),
        )
        .node("Destinations")
        .build(k, layer);
    vec![
        ("Parallel Branches", hero),
        ("Sequential Flow", basic),
        ("Parallel Branches", branches),
        ("Vertical Orientation", vertical),
        ("Vertical Parallel Branches", vertical_parallel),
        ("Custom Node Styling", custom),
        ("Centered Alignment", centered),
        ("Complex Flow", complex),
        ("Custom Anchor Points", anchor),
        ("Panning Large Diagrams", panning),
        ("Disabled Nodes", disabled),
        ("Parallel Node Alignment", align_end),
        ("Nested Node Lists in Parallel", nested),
    ]
}
