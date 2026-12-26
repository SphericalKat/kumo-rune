use kumo_rune::{
    ChartPalette, ChartTooltip, NodeLabelLayout, SankeyChart, SankeyLink, SankeyNode, SankeyTooltipParams, Theme,
    TooltipValue, format_number,
};
use rune::{Color, El, Family, TextStyle, col, row, text};

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: Drill-Down Filtering
    selected_source: Option<String>,
    selected_target: Option<String>,
    // end
}

// code: Multi-Level Flow | Drill-Down Filtering
fn light(i: usize) -> Color {
    ChartPalette::color(i, Theme::light())
}
// end

fn basic_nodes() -> Vec<SankeyNode> {
    vec![
        SankeyNode::new("Users").value(103600.0).color(light(0)),
        SankeyNode::new("Networks").value(84100.0).color(light(1)),
        SankeyNode::new("Devices").value(50800.0).color(light(2)),
        SankeyNode::new("Other").value(2000.0).color(light(3)),
        SankeyNode::new("Apps").value(122600.0).color(light(4)),
        SankeyNode::new("Tunnels").value(87800.0).color(light(5)),
        SankeyNode::new("BYOIP").value(29500.0).color(light(6)),
        SankeyNode::new("Other Target").value(600.0).color(light(7)),
    ]
}

fn basic_links() -> Vec<SankeyLink> {
    vec![
        SankeyLink::new(0, 4, 80000.0),
        SankeyLink::new(0, 5, 20000.0),
        SankeyLink::new(0, 6, 3600.0),
        SankeyLink::new(1, 4, 30000.0),
        SankeyLink::new(1, 5, 50000.0),
        SankeyLink::new(1, 6, 4100.0),
        SankeyLink::new(2, 4, 10000.0),
        SankeyLink::new(2, 5, 15000.0),
        SankeyLink::new(2, 6, 20000.0),
        SankeyLink::new(2, 7, 5800.0),
        SankeyLink::new(3, 5, 1400.0),
        SankeyLink::new(3, 7, 600.0),
    ]
}

fn rich_nodes() -> Vec<SankeyNode> {
    vec![
        SankeyNode::new("Apps").value(122600.0).color(light(0)).tooltip("Apps", 166.0).tooltip("Sessions", 122600.0),
        SankeyNode::new("Tunnels").value(31800.0).color(light(1)).tooltip("Tunnels", 42.0).tooltip("Sessions", 31800.0),
        SankeyNode::new("Users").value(103600.0).color(light(2)).tooltip("Users", 1250.0).tooltip("Sessions", 103600.0),
        SankeyNode::new("Devices").value(50800.0).color(light(3)).tooltip("Devices", 890.0).tooltip("Sessions", 50800.0),
    ]
}

fn rich_links() -> Vec<SankeyLink> {
    vec![
        SankeyLink::new(2, 0, 80000.0),
        SankeyLink::new(2, 1, 23600.0),
        SankeyLink::new(3, 0, 42600.0),
        SankeyLink::new(3, 1, 8200.0),
    ]
}

// code: Rich Tooltips
fn arial(size: f32, weight: f32, lh: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Arial")).lh(lh)
}

fn measure(words: &str, style: TextStyle) -> f32 {
    rune::text::measure(words, &[], style, None).0
}
// end

// code: Drill-Down Filtering
fn say(words: String, style: TextStyle, color: Color) -> El {
    let (up, down) = (0.96875 * style.size, 0.2412 * style.size);
    let line = style.line_px();
    let browser = up.round() + ((line - up.round() - down.round()) / 2.0).floor();
    let shift = browser - ((line - up - down) / 2.0 + up);
    text(words).font(style).color(color).offset(0.0, shift)
}

const SOURCE_NAMES: [&str; 3] = ["Users", "Networks", "Devices"];
const TARGET_NAMES: [&str; 3] = ["Apps", "Tunnels", "BYOIP"];

fn drill_data(s: &crate::State) -> (Vec<SankeyNode>, Vec<SankeyLink>) {
    if s.pages.sankey.selected_source.is_none() && s.pages.sankey.selected_target.is_none() {
        let nodes = ALL_NODES.iter().map(|&(name, value, ci)| SankeyNode::new(name).value(value).color(light(ci))).collect();
        let links = ALL_LINKS.iter().map(|&(source, target, value)| SankeyLink::new(source, target, value)).collect();
        return (nodes, links);
    }
    let source_idx = s.pages.sankey.selected_source.as_deref().and_then(|name| ALL_NODES.iter().position(|n| n.0 == name));
    let target_idx = s.pages.sankey.selected_target.as_deref().and_then(|name| ALL_NODES.iter().position(|n| n.0 == name));
    let relevant: Vec<(usize, usize, f64)> = ALL_LINKS
        .iter()
        .copied()
        .filter(|&(source, target, _)| match (source_idx, target_idx) {
            (Some(si), Some(ti)) => source == si && target == ti,
            (Some(si), None) => source == si,
            (None, Some(ti)) => target == ti,
            (None, None) => true,
        })
        .collect();
    let mut sums: [Option<f64>; 6] = [None; 6];
    for &(source, target, value) in &relevant {
        sums[source] = Some(sums[source].unwrap_or(0.0) + value);
        sums[target] = Some(sums[target].unwrap_or(0.0) + value);
    }
    let mut nodes = Vec::new();
    let mut mapping = [0; 6];
    for (i, &(name, _, ci)) in ALL_NODES.iter().enumerate() {
        if let Some(total) = sums[i] {
            mapping[i] = nodes.len();
            nodes.push(SankeyNode::new(name).value(total).color(light(ci)));
        }
    }
    let links = relevant.iter().map(|&(source, target, value)| SankeyLink::new(mapping[source], mapping[target], value)).collect();
    (nodes, links)
}
// end

// Sample data for the demos. The names and values are the same as Kumo's examples.
const ALL_NODES: [(&str, f64, usize); 6] = [
    ("Users", 103600.0, 0),
    ("Networks", 84100.0, 1),
    ("Devices", 50800.0, 2),
    ("Apps", 122600.0, 3),
    ("Tunnels", 87800.0, 4),
    ("BYOIP", 29500.0, 5),
];

const ALL_LINKS: [(usize, usize, f64); 9] = [
    (0, 3, 80000.0),
    (0, 4, 20000.0),
    (0, 5, 3600.0),
    (1, 3, 30000.0),
    (1, 4, 50000.0),
    (1, 5, 4100.0),
    (2, 3, 12600.0),
    (2, 4, 17800.0),
    (2, 5, 20400.0),
];

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic Sankey
    let basic_sankey = SankeyChart::new(&s.ui, "sankey-0", basic_nodes(), basic_links()).height(350.0).build(k);
    // end

    // code: Basic
    let basic = SankeyChart::new(&s.ui, "sankey-1", basic_nodes(), basic_links()).height(350.0).build(k);
    // end

    // code: Multi-Level Flow
    let multi_nodes = vec![
        SankeyNode::new("Input 1").color(light(0)),
        SankeyNode::new("Input 2").color(light(1)),
        SankeyNode::new("Process A").color(light(2)),
        SankeyNode::new("Process B").color(light(3)),
        SankeyNode::new("Output X").color(light(4)),
        SankeyNode::new("Output Y").color(light(5)),
    ];
    let multi_links = vec![
        SankeyLink::new(0, 2, 40.0),
        SankeyLink::new(0, 3, 20.0),
        SankeyLink::new(1, 2, 30.0),
        SankeyLink::new(1, 3, 35.0),
        SankeyLink::new(2, 4, 50.0),
        SankeyLink::new(2, 5, 20.0),
        SankeyLink::new(3, 4, 25.0),
        SankeyLink::new(3, 5, 30.0),
    ];
    let multi = SankeyChart::new(&s.ui, "sankey-2", multi_nodes, multi_links)
        .height(350.0)
        .node_width(20.0)
        .node_padding(15.0)
        .build(k);
    // end

    // code: Full-Width Layout
    let full = SankeyChart::new(&s.ui, "sankey-3", basic_nodes(), basic_links())
        .height(350.0)
        .left(0.0)
        .right(0.0)
        .build(k);
    // end

    // code: Rich Tooltips
    let dark = k.dark;
    let rich_formatter = move |params: SankeyTooltipParams| -> Option<ChartTooltip> {
        let fg = if dark { Color::srgb(0xb3b4b7) } else { Color::srgb(0x6d6e73) };
        let strong = arial(14.0, 700.0, 21.0);
        let normal = arial(14.0, 400.0, 21.0);
        match params {
            SankeyTooltipParams::Node { name, node, color } => {
                let mut content = col().child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(6.0)
                        .mb(4.0)
                        .child(rune::el().size(10.0, 10.0).radius(5.0).fill(color))
                        .child(text(name.clone()).font(strong).color(fg)),
                );
                let header_w = 10.0 + 6.0 + measure(&name, strong);
                let mut width = header_w;
                let mut height = 21.0 + 4.0;
                for (key, val) in &node.tooltip_data {
                    let formatted = match val {
                        TooltipValue::Number(n) => format_number(*n),
                        TooltipValue::Text(s) => s.clone(),
                    };
                    width = width.max(measure(key, normal) + 16.0 + measure(&formatted, strong));
                    height += 21.0;
                    content = content.child(
                        row()
                            .w_full()
                            .justify_between()
                            .gap(16.0)
                            .child(text(key.clone()).font(normal).color(fg))
                            .child(text(formatted).font(strong).color(fg)),
                    );
                }
                let content = content.w(width);
                Some(ChartTooltip::new(content, width + 22.0, height + 22.0))
            }
            SankeyTooltipParams::Link { source, target, value, .. } => {
                let formatted = format_number(value);
                let head = format!("{source} → {target}: ");
                let width = measure(&head, normal) + measure(&formatted, strong);
                let content = row()
                    .child(text(head).font(normal).color(fg))
                    .child(text(formatted).font(strong).color(fg));
                Some(ChartTooltip::new(content, width + 22.0, 21.0 + 22.0))
            }
        }
    };
    let rich = SankeyChart::new(&s.ui, "sankey-4", rich_nodes(), rich_links())
        .height(300.0)
        .tooltip_formatter(rich_formatter)
        .build(k);
    // end

    // code: Interactive
    let interactive = SankeyChart::new(&s.ui, "sankey-5", basic_nodes(), basic_links())
        .height(350.0)
        .on_node_click(|_: &mut crate::State, _| {})
        .on_link_click(|_: &mut crate::State, _| {})
        .build(k);
    // end

    // code: Drill-Down Filtering
    let (drill_nodes, drill_links) = drill_data(s);
    let drill_chart = SankeyChart::new(&s.ui, "sankey-6", drill_nodes, drill_links)
        .height(300.0)
        .on_node_click(|s: &mut crate::State, index| {
            let (nodes, _) = drill_data(s);
            let Some(node) = nodes.get(index) else { return };
            let name = node.name.clone();
            if SOURCE_NAMES.contains(&name.as_str()) {
                s.pages.sankey.selected_source = if s.pages.sankey.selected_source.as_deref() == Some(name.as_str()) { None } else { Some(name) };
            } else if TARGET_NAMES.contains(&name.as_str()) {
                s.pages.sankey.selected_target = if s.pages.sankey.selected_target.as_deref() == Some(name.as_str()) { None } else { Some(name) };
            }
        })
        .build(k);
    let has_selection = s.pages.sankey.selected_source.is_some() || s.pages.sankey.selected_target.is_some();
    let label = if has_selection {
        let parts: Vec<&str> = [s.pages.sankey.selected_source.as_deref(), s.pages.sankey.selected_target.as_deref()].into_iter().flatten().collect();
        format!("Showing: {}", parts.join(" → "))
    } else {
        "Click a node to filter".to_owned()
    };
    let line_style = kumo_rune::type_::SM;
    let mut head = row().items_center().gap(8.0).child(say(label, line_style, k.text_subtle));
    if has_selection {
        head = head.child(say("Reset".to_owned(), line_style, Color::srgb(0xf6821f)).on_press(|s: &mut crate::State| {
            s.pages.sankey.selected_source = None;
            s.pages.sankey.selected_target = None;
        }));
    }
    let drill = col().w_full().gap(8.0).child(head).child(drill_chart);
    // end

    // code: Inline Label Layout
    let inline_nodes = vec![
        SankeyNode::new("Workloads").value(109870.0),
        SankeyNode::new("Users").value(45.0),
        SankeyNode::new("API Management").value(42.0),
        SankeyNode::new("Device Enrollment").value(38.0),
        SankeyNode::new("Service Token").value(109870.0),
        SankeyNode::new("Self-hosted").value(109826.0),
        SankeyNode::new("Tunnels").value(87.0),
        SankeyNode::new("Mesh").value(87.0),
    ];
    let inline_links = vec![
        SankeyLink::new(0, 4, 80000.0),
        SankeyLink::new(0, 5, 29870.0),
        SankeyLink::new(1, 5, 45.0),
        SankeyLink::new(2, 6, 42.0),
        SankeyLink::new(3, 7, 38.0),
    ];
    let inline = SankeyChart::new(&s.ui, "sankey-7", inline_nodes, inline_links)
        .height(300.0)
        .node_label_layout(NodeLabelLayout::Inline)
        .build(k);
    // end

    // code: Percentage Insets
    let percent = SankeyChart::new(&s.ui, "sankey-8", basic_nodes(), basic_links())
        .height(350.0)
        .left_percent(12.0)
        .right_percent(18.0)
        .build(k);
    // end

    vec![
        ("Basic Sankey", basic_sankey),
        ("Basic", basic),
        ("Multi-Level Flow", multi),
        ("Full-Width Layout", full),
        ("Rich Tooltips", rich),
        ("Interactive", interactive),
        ("Drill-Down Filtering", drill),
        ("Inline Label Layout", inline),
        ("Percentage Insets", percent),
    ]
}
