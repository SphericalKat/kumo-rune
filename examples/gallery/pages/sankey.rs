use kumo_rune::{
    ChartPalette, ChartTooltip, NodeLabelLayout, SankeyChart, SankeyLink, SankeyNode, SankeyTooltipParams, Theme,
    TooltipValue,
};
use rune::{Color, El, Family, TextStyle, col, row, text};

use super::Demos;

#[derive(Default)]
pub struct State {
    selected_source: Option<String>,
    selected_target: Option<String>,
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.sankey
}

fn light(i: usize) -> Color {
    ChartPalette::color(i, Theme::light())
}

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

fn arial(size: f32, weight: f32, lh: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Arial")).lh(lh)
}

fn measure(words: &str, style: TextStyle) -> f32 {
    rune::text::measure(words, &[], style, None).0
}

fn say(words: String, style: TextStyle, color: Color) -> El {
    let (up, down) = (0.96875 * style.size, 0.2412 * style.size);
    let line = style.line_px();
    let browser = up.round() + ((line - up.round() - down.round()) / 2.0).floor();
    let shift = browser - ((line - up - down) / 2.0 + up);
    text(words).font(style).color(color).offset(0.0, shift)
}

fn chart_number(value: f64) -> String {
    let rounded = value.round();
    let negative = rounded < 0.0;
    let mut n = rounded.abs() as u64;
    let mut parts = Vec::new();
    loop {
        parts.push(n % 1000);
        n /= 1000;
        if n == 0 {
            break;
        }
    }
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    for (i, part) in parts.iter().enumerate().rev() {
        if i + 1 != parts.len() {
            out.push_str(&format!("{part:03}"));
        } else {
            out.push_str(&part.to_string());
        }
        if i > 0 {
            out.push(',');
        }
    }
    out
}

const SOURCE_NAMES: [&str; 3] = ["Users", "Networks", "Devices"];
const TARGET_NAMES: [&str; 3] = ["Apps", "Tunnels", "BYOIP"];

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

fn drill_data(page: &State) -> (Vec<SankeyNode>, Vec<SankeyLink>) {
    if page.selected_source.is_none() && page.selected_target.is_none() {
        let nodes = ALL_NODES.iter().map(|&(name, value, ci)| SankeyNode::new(name).value(value).color(light(ci))).collect();
        let links = ALL_LINKS.iter().map(|&(s, t, v)| SankeyLink::new(s, t, v)).collect();
        return (nodes, links);
    }
    let source_idx = page.selected_source.as_deref().and_then(|name| ALL_NODES.iter().position(|n| n.0 == name));
    let target_idx = page.selected_target.as_deref().and_then(|name| ALL_NODES.iter().position(|n| n.0 == name));
    let relevant: Vec<(usize, usize, f64)> = ALL_LINKS
        .iter()
        .copied()
        .filter(|&(s, t, _)| match (source_idx, target_idx) {
            (Some(si), Some(ti)) => s == si && t == ti,
            (Some(si), None) => s == si,
            (None, Some(ti)) => t == ti,
            (None, None) => true,
        })
        .collect();
    let mut involved = [false; 6];
    for &(s, t, _) in &relevant {
        involved[s] = true;
        involved[t] = true;
    }
    let mut sums: [Option<f64>; 6] = [None; 6];
    for &(s, t, v) in &relevant {
        sums[s] = Some(sums[s].unwrap_or(0.0) + v);
        sums[t] = Some(sums[t].unwrap_or(0.0) + v);
    }
    let mut nodes = Vec::new();
    let mut mapping: [usize; 6] = [0; 6];
    for (i, &(name, value, ci)) in ALL_NODES.iter().enumerate() {
        if involved[i] {
            mapping[i] = nodes.len();
            nodes.push(SankeyNode::new(name).value(sums[i].unwrap_or(value)).color(light(ci)));
        }
    }
    let links = relevant.iter().map(|&(s, t, v)| SankeyLink::new(mapping[s], mapping[t], v)).collect();
    (nodes, links)
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.sankey;
    let dark = k.dark;
    let rich_formatter = move |params: SankeyTooltipParams| -> Option<ChartTooltip> {
        let (fg, _) = if dark { (Color::srgb(0xb3b4b7), Color::srgb(0x3a3e44)) } else { (Color::srgb(0x6d6e73), Color::srgb(0xffffff)) };
        let strong = arial(14.0, 700.0, 21.0);
        let normal = arial(14.0, 400.0, 21.0);
        match params {
            SankeyTooltipParams::Node { name, node, color } => {
                let mut content = col().child(
                    row().w_full()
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
                        TooltipValue::Number(n) => chart_number(*n),
                        TooltipValue::Text(s) => s.clone(),
                    };
                    width = width.max(measure(key, normal) + 16.0 + measure(&formatted, strong));
                    height += 21.0;
                    content = content.child(
                        row().w_full()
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
                let formatted = chart_number(value);
                let head = format!("{source} → {target}: ");
                let width = measure(&head, normal) + measure(&formatted, strong);
                let content = row()
                    .child(text(head).font(normal).color(fg))
                    .child(text(formatted).font(strong).color(fg));
                Some(ChartTooltip::new(content, width + 22.0, 21.0 + 22.0))
            }
        }
    };

    let basic = |key: &str| {
        SankeyChart::new(&s.ui, key, basic_nodes(), basic_links()).height(350.0).build(k)
    };
    let multi_nodes: Vec<SankeyNode> = ["Input 1", "Input 2", "Process A", "Process B", "Output X", "Output Y"]
        .iter()
        .enumerate()
        .map(|(i, name)| SankeyNode::new(*name).color(light(i)))
        .collect();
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
    let full = SankeyChart::new(&s.ui, "sankey-3", basic_nodes(), basic_links())
        .height(350.0)
        .left(0.0)
        .right(0.0)
        .build(k);
    let rich = SankeyChart::new(&s.ui, "sankey-4", rich_nodes(), rich_links())
        .height(300.0)
        .tooltip_formatter(rich_formatter)
        .build(k);
    let interactive = SankeyChart::new(&s.ui, "sankey-5", basic_nodes(), basic_links())
        .height(350.0)
        .on_node_click(|_: &mut crate::State, _| {})
        .on_link_click(|_: &mut crate::State, _| {})
        .build(k);
    let (drill_nodes, drill_links) = drill_data(page);
    let drill_chart = SankeyChart::new(&s.ui, "sankey-6", drill_nodes, drill_links)
        .height(300.0)
        .on_node_click(|s: &mut crate::State, index| {
            let page = state(s);
            let (nodes, _) = drill_data(page);
            let Some(node) = nodes.get(index) else { return };
            let name = node.name.clone();
            if SOURCE_NAMES.contains(&name.as_str()) {
                page.selected_source = if page.selected_source.as_deref() == Some(name.as_str()) { None } else { Some(name) };
            } else if TARGET_NAMES.contains(&name.as_str()) {
                page.selected_target = if page.selected_target.as_deref() == Some(name.as_str()) { None } else { Some(name) };
            }
        })
        .build(k);
    let has_selection = page.selected_source.is_some() || page.selected_target.is_some();
    let label = if has_selection {
        let parts: Vec<&str> = [page.selected_source.as_deref(), page.selected_target.as_deref()].into_iter().flatten().collect();
        format!("Showing: {}", parts.join(" → "))
    } else {
        "Click a node to filter".to_owned()
    };
    let line_style = kumo_rune::type_::SM;
    let mut head = row().items_center().gap(8.0).child(say(label, line_style, k.text_subtle));
    if has_selection {
        head = head.child(
            say("Reset".to_owned(), line_style, Color::srgb(0xf6821f))
                .on_press(|s: &mut crate::State| {
                    let page = state(s);
                    page.selected_source = None;
                    page.selected_target = None;
                }),
        );
    }
    let drill = col().w_full().gap(8.0).child(head).child(drill_chart);

    let inline_nodes: Vec<SankeyNode> = [
        ("Workloads", 109870.0),
        ("Users", 45.0),
        ("API Management", 42.0),
        ("Device Enrollment", 38.0),
        ("Service Token", 109870.0),
        ("Self-hosted", 109826.0),
        ("Tunnels", 87.0),
        ("Mesh", 87.0),
    ]
    .iter()
    .map(|&(name, value)| SankeyNode::new(name).value(value))
    .collect();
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

    vec![
        ("Basic Sankey", basic("sankey-0")),
        ("Basic", basic("sankey-1")),
        ("Multi-Level Flow", multi),
        ("Full-Width Layout", full),
        ("Rich Tooltips", rich),
        ("Interactive", interactive),
        ("Drill-Down Filtering", drill),
        ("Inline Label Layout", inline),
    ]
}
