//! Sankey charts, drawn with ECharts' layout and Rune's shapes.

use std::rc::Rc;

use rune::el::handlers::{BoolHandler, LayoutHandler};
use rune::{
    Color, Cursor, El, Family, PointerHandler, Shadow, Shape, StateAccess, TextStyle, TxHandler, col, el, row, text,
};

use crate::chart::color::{ChartPalette, TextColor};
use crate::chart::motion::{Channel, lift};
use crate::ui::{ChartHover, ChartTarget};
use crate::{Theme, Ui};

/// Where an edge inset is measured: points, or a percentage of the chart's width.
#[derive(Clone, Copy)]
enum Inset {
    Points(f32),
    Percent(f32),
}

impl Inset {
    fn resolve(self, width: f32) -> f64 {
        match self {
            Inset::Points(points) => points as f64,
            Inset::Percent(percent) => (width * percent / 100.0) as f64,
        }
    }
}

/// How long the chart takes to draw itself from the left, in seconds.
const ENTER_SECONDS: f64 = 1.0;

/// A value shown in a tooltip.
#[derive(Clone, Debug)]
pub enum TooltipValue {
    Number(f64),
    Text(String),
}

impl From<f64> for TooltipValue {
    fn from(value: f64) -> Self {
        TooltipValue::Number(value)
    }
}

impl From<&str> for TooltipValue {
    fn from(value: &str) -> Self {
        TooltipValue::Text(value.to_owned())
    }
}

impl From<String> for TooltipValue {
    fn from(value: String) -> Self {
        TooltipValue::Text(value)
    }
}

/// A node of a Sankey chart.
///
/// A node is data only; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::SankeyNode;
/// let node = SankeyNode::new("Users").value(103600.0).tooltip("Sessions", 1250.0).tooltip("Plan", "Pro");
/// # let _ = node;
/// ```
#[derive(Clone, Debug)]
pub struct SankeyNode {
    /// The node's label and the title of its default tooltip.
    pub name: String,
    /// The value shown above the label, and a lower bound for the node's height.
    pub value: Option<f64>,
    /// The node fill. Without it, the chart's default node colour or the palette decides.
    pub color: Option<Color>,
    /// Extra key and value rows for a custom tooltip. The default tooltip ignores them.
    pub tooltip_data: Vec<(String, TooltipValue)>,
}

impl SankeyNode {
    /// A node with no value and no explicit colour.
    pub fn new(name: impl Into<String>) -> SankeyNode {
        SankeyNode { name: name.into(), value: None, color: None, tooltip_data: Vec::new() }
    }

    /// The value shown above the label.
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// The node colour. Without one, the chart uses its default or the categorical palette.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// An extra row for a custom tooltip.
    pub fn tooltip(mut self, key: impl Into<String>, value: impl Into<TooltipValue>) -> Self {
        self.tooltip_data.push((key.into(), value.into()));
        self
    }
}

/// A link from one node to another, by node index.
///
/// A link is data only; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::SankeyLink;
/// let link = SankeyLink::new(0, 1, 100.0);
/// # let _ = link;
/// ```
#[derive(Clone, Debug)]
pub struct SankeyLink {
    /// The index of the source node in the chart's nodes.
    pub source: usize,
    /// The index of the target node in the chart's nodes.
    pub target: usize,
    /// The flow value. It sets the link's thickness and adds to both node totals; non-finite values count as zero.
    pub value: f64,
}

impl SankeyLink {
    pub fn new(source: usize, target: usize, value: f64) -> SankeyLink {
        SankeyLink { source, target, value }
    }
}

/// Where node labels put their values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NodeLabelLayout {
    #[default]
    Stacked,
    Inline,
}

/// The colour of links.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkColor {
    #[default]
    Gradient,
    Gray,
}

/// The content and size of a custom tooltip.
///
/// A tooltip is built when it shows; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::{ChartTooltip, Text, Theme};
/// let k = Theme::light();
/// let content = Text::new("100 MB").build(k);
/// let tip = ChartTooltip::new(content, 120.0, 40.0);
/// # let _ = tip;
/// ```
pub struct ChartTooltip {
    /// The element drawn inside the tooltip box.
    pub content: El,
    /// The width in points, used to keep the tooltip inside the chart.
    pub width: f32,
    /// The height in points, used to keep the tooltip inside the chart.
    pub height: f32,
}

impl ChartTooltip {
    pub fn new(content: El, width: f32, height: f32) -> ChartTooltip {
        ChartTooltip { content, width, height }
    }
}

/// The item a Sankey tooltip describes.
pub enum SankeyTooltipParams {
    /// The pointer is over a node.
    Node {
        /// The node's name.
        name: String,
        /// The node as the chart receives it, with its value, colour and extra tooltip rows.
        node: SankeyNode,
        /// The node's fill colour.
        color: Color,
    },
    /// The pointer is over a link.
    Link {
        /// The link's name, written as `source → target`.
        name: String,
        /// The source node's name.
        source: String,
        /// The target node's name.
        target: String,
        /// The flow value.
        value: f64,
    },
}

type Click = Rc<dyn Fn(StateAccess<'_>, usize)>;
type Formatter = Rc<dyn Fn(SankeyTooltipParams) -> Option<ChartTooltip>>;

/// A Sankey diagram of flows between nodes.
///
/// The app keeps `Ui` between frames for hover state, and its own selection if it needs one.
///
/// ```
/// # use kumo_rune::{SankeyChart, SankeyLink, SankeyNode, Theme, Ui};
/// struct App { ui: Ui, selected: Option<usize> }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui), selected: None };
/// let k = Theme::light();
/// let nodes = vec![SankeyNode::new("Users").value(100.0), SankeyNode::new("Apps").value(100.0)];
/// let links = vec![SankeyLink::new(0, 1, 100.0)];
/// let chart = SankeyChart::new(&app.ui, "requests", nodes, links)
///     .on_node_click(|s: &mut App, index| s.selected = Some(index));
/// # let _ = chart.build(&k);
/// ```
pub struct SankeyChart<'a> {
    ui: &'a Ui,
    key: String,
    nodes: Vec<SankeyNode>,
    links: Vec<SankeyLink>,
    height: f32,
    node_width: f32,
    node_padding: f32,
    show_tooltip: bool,
    show_node_values: Option<bool>,
    node_label_layout: NodeLabelLayout,
    format_value: Rc<dyn Fn(f64) -> String>,
    tooltip_formatter: Option<Formatter>,
    default_node_color: Option<Color>,
    left: Option<Inset>,
    right: Option<Inset>,
    link_color: LinkColor,
    link_opacity: f32,
    is_dark_mode: Option<bool>,
    on_node_click: Option<Click>,
    on_link_click: Option<Click>,
}

impl<'a> SankeyChart<'a> {
    /// `key` names this chart in [`Ui`]. Links refer to nodes by index.
    pub fn new(ui: &'a Ui, key: impl Into<String>, nodes: Vec<SankeyNode>, links: Vec<SankeyLink>) -> SankeyChart<'a> {
        SankeyChart {
            ui,
            key: key.into(),
            nodes,
            links,
            height: 400.0,
            node_width: 8.0,
            node_padding: 10.0,
            show_tooltip: true,
            show_node_values: None,
            node_label_layout: NodeLabelLayout::Stacked,
            format_value: Rc::new(format_number),
            tooltip_formatter: None,
            default_node_color: None,
            left: None,
            right: None,
            link_color: LinkColor::Gradient,
            link_opacity: 0.5,
            is_dark_mode: None,
            on_node_click: None,
            on_link_click: None,
        }
    }

    /// The chart's height in points. 400 by default.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The width of each node's bar in points. 8 by default.
    pub fn node_width(mut self, width: f32) -> Self {
        self.node_width = width;
        self
    }

    /// The gap between nodes in the same column, in points. 10 by default.
    pub fn node_padding(mut self, padding: f32) -> Self {
        self.node_padding = padding;
        self
    }

    /// Sets whether the SankeyChart shows its tooltip.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }

    /// Shows node values above labels. By default they show when any node has a value.
    pub fn show_node_values(mut self, show: bool) -> Self {
        self.show_node_values = Some(show);
        self
    }

    /// Puts values above the label or after it on the same line. Stacked by default.
    pub fn node_label_layout(mut self, layout: NodeLabelLayout) -> Self {
        self.node_label_layout = layout;
        self
    }

    /// Formats node label values and link values in the default tooltip.
    /// By default it rounds to three decimals and groups thousands with commas.
    pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_value = Rc::new(format);
        self
    }

    /// Builds the tooltip content yourself. Return `None` to hide it.
    pub fn tooltip_formatter(mut self, format: impl Fn(SankeyTooltipParams) -> Option<ChartTooltip> + 'static) -> Self {
        self.tooltip_formatter = Some(Rc::new(format));
        self
    }

    /// The fill for nodes that set no colour of their own. Without it the palette decides.
    pub fn default_node_color(mut self, color: Color) -> Self {
        self.default_node_color = Some(color);
        self
    }

    /// Left inset of the layout in points. The default is 5% of the width.
    pub fn left(mut self, points: f32) -> Self {
        self.left = Some(Inset::Points(points));
        self
    }

    /// Left inset of the layout as a percentage of the chart's width. The default is 5%.
    pub fn left_percent(mut self, percent: f32) -> Self {
        self.left = Some(Inset::Percent(percent));
        self
    }

    /// Right inset of the layout in points. The default is 20% of the width.
    pub fn right(mut self, points: f32) -> Self {
        self.right = Some(Inset::Points(points));
        self
    }

    /// Right inset of the layout as a percentage of the chart's width. The default is 20%.
    pub fn right_percent(mut self, percent: f32) -> Self {
        self.right = Some(Inset::Percent(percent));
        self
    }

    /// Gradient takes the source node's colour. Gray uses a fixed grey at 0.4 opacity.
    pub fn link_color(mut self, color: LinkColor) -> Self {
        self.link_color = color;
        self
    }

    /// The opacity of gradient links. 0.5 by default; Gray links ignore it and draw at 0.4.
    pub fn link_opacity(mut self, opacity: f32) -> Self {
        self.link_opacity = opacity;
        self
    }

    /// Picks the dark or light palette. It follows the theme by default.
    pub fn dark(mut self, dark: bool) -> Self {
        self.is_dark_mode = Some(dark);
        self
    }

    /// Runs with the index of a clicked node.
    pub fn on_node_click<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_node_click = Some(Rc::new(move |s, index| f(s.downcast::<S>(), index)));
        self
    }

    /// Runs with the index of a clicked link.
    pub fn on_link_click<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_link_click = Some(Rc::new(move |s, index| f(s.downcast::<S>(), index)));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let dark = self.is_dark_mode.unwrap_or(k.dark);
        let palette = Theme { dark, ..*k };
        let k = &palette;
        let ui = self.ui;
        let key = self.key.clone();
        let mem = ui.charts.get(&key);
        if let Some(memory) = mem {
            memory.scheme(dark, ui.now);
        }
        let width = mem.map_or(0.0, |m| m.width);
        let now = ui.now;
        let raw_hover = mem.and_then(|m| m.lit());
        let raw_tip = mem.and_then(|m| m.tip.get());
        let progress = mem.map_or(0.0, |m| m.entrance(now)) as f64;

        let lens = Rc::clone(&ui.lens);
        let layout_key = key.clone();
        let layout = LayoutHandler::from_erased(move |mut s, rect: [f32; 4], tx: &mut rune::Tx| {
            let ui = lens(s.reborrow());
            let clock = tx.clock();
            ui.now = clock;
            let memory = ui.charts.entry(layout_key.clone()).or_default();
            memory.place(rect);
            memory.enter(clock, ENTER_SECONDS);
        });

        let mut root = el().key(key.clone()).w_full().h(self.height).on_layout_handler(layout);

        if width <= 0.0 {
            return root;
        }

        let mut chart = self.compute(width, k, &raw_hover);
        let hover = raw_hover.and_then(|h| chart.hit.hit(h.x, h.y).map(|target| ChartHover { target, x: h.x, y: h.y }));
        if hover != raw_hover {
            chart = self.compute(width, k, &hover);
        }
        let tip_hover =
            raw_tip.and_then(|h| chart.hit.hit(h.x, h.y).map(|target| ChartHover { target, x: h.x, y: h.y }));
        // Links count after the nodes.
        let first_link = chart.nodes.len();
        let state = |channel: Channel, part: usize, to: f32| {
            mem.map_or(to, |m| {
                m.motion.fit(first_link + chart.edges.len());
                m.motion.state(channel, part, to, now)
            })
        };
        let lifted = |target: ChartTarget| if hover.is_some_and(|h| h.target == target) { 1.0 } else { 0.0 };
        let revealed = progress >= 1.0;
        let reveal_x = if revealed { 0.0 } else { chart.clip_x as f32 };
        let mut inner = el().absolute(-reveal_x, 0.0).w(width).h(self.height);

        for (index, edge) in chart.edges.iter().enumerate() {
            let part = first_link + index;
            let amount = state(Channel::Lift, part, lifted(ChartTarget::Link(index)));
            let shape = link_shape(edge, lift(edge.color, amount));
            inner = inner.child(el().absolute(0.0, 0.0).w(width).h(self.height).shape(shape).opacity(state(
                Channel::Opacity,
                part,
                edge.opacity,
            )));
        }

        for (index, node) in chart.nodes.iter().enumerate() {
            let opacity = state(Channel::Opacity, index, node.opacity);
            let amount = state(Channel::Lift, index, lifted(ChartTarget::Node(index)));
            let shape = Shape::new().fill(
                vec![
                    [node.x as f32, node.y as f32],
                    [(node.x + node.w) as f32, node.y as f32],
                    [(node.x + node.w) as f32, (node.y + node.h) as f32],
                    [node.x as f32, (node.y + node.h) as f32],
                ],
                lift(node.color, amount),
            );
            inner = inner.child(el().absolute(0.0, 0.0).w(width).h(self.height).shape(shape).opacity(opacity));
            for label in &chart.labels[index] {
                inner = inner.child(
                    text(label.words.clone())
                        .font(label.style)
                        .color(label.color)
                        .absolute(label.x, label.y)
                        .opacity(opacity)
                        .a11y_hidden(),
                );
            }
        }

        // The reveal stops 10 points after the last node; the rest of the labels appear when it ends.
        let reveal_width = if revealed { width } else { (chart.clip_w * progress) as f32 };
        let clipped = el()
            .pixel_snap(false)
            .absolute(0.0, 0.0)
            .w(width)
            .h(self.height)
            .clip_rounded(0.0)
            .child(el().absolute(reveal_x, 0.0).w(reveal_width).h(self.height).clip_x().child(inner));
        let mut canvas = mem.map_or_else(el, |m| m.canvas()).child(clipped);

        if self.show_tooltip
            && let Some(memory) = mem
            && let Some(hover) = tip_hover
            && matches!(hover.target, ChartTarget::Node(_) | ChartTarget::Link(_))
        {
            if let Some(tip) =
                chart.tooltip(hover, k, self.tooltip_formatter.as_deref(), &self.format_value, &self.nodes)
            {
                canvas = canvas.child(memory.float(tooltip_shell(tip.border, tip.content, k), tip.x, tip.y));
            } else {
                let (x, y) = tooltip_position(hover.x, hover.y, 0.0, 0.0, width, self.height);
                canvas = canvas.child(memory.float_empty(x, y));
            }
        }
        root = root.child(canvas);

        let geometry = Rc::new(chart.hit);
        let press_geometry = Rc::clone(&geometry);
        let show_tooltip = self.show_tooltip;
        let move_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let pointer = PointerHandler::from_erased(move |mut s, p: rune::PointerEvent, tx: &mut rune::Tx| {
            let target = geometry.hit(p.x, p.y);
            let ui = lens(s.reborrow());
            let memory = ui.charts.entry(move_key.clone()).or_default();
            let next = target.map(|target| ChartHover { target, x: p.x, y: p.y });
            memory.hover_on(next);
            if !show_tooltip {
                return;
            }
            memory.point_tip(next, tx);
        });
        let leave_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let leave = BoolHandler::from_erased(move |mut s, inside, tx| {
            if inside {
                return;
            }
            let ui = lens(s.reborrow());
            if let Some(memory) = ui.charts.get_mut(&leave_key) {
                memory.hover_out();
                if show_tooltip {
                    memory.point_tip(None, tx);
                }
            }
        });
        let press_key = key.clone();
        let lens = Rc::clone(&ui.lens);
        let node_click = self.on_node_click;
        let link_click = self.on_link_click;
        let press = TxHandler::from_erased(move |mut s, tx| {
            let press_point = tx.press_point();
            let target = {
                let ui = lens(s.reborrow());
                let memory = ui.charts.entry(press_key.clone()).or_default();
                let point = memory
                    .hover
                    .get()
                    .map(|h| (h.x, h.y))
                    .or_else(|| press_point.map(|p| (p.x - memory.origin[0], p.y - memory.origin[1])));
                let target = point.and_then(|(x, y)| press_geometry.hit(x, y));
                if let (Some(target), Some((x, y))) = (target, point) {
                    let hover = ChartHover { target, x, y };
                    memory.hover_on(Some(hover));
                    if show_tooltip {
                        memory.point_tip(Some(hover), tx);
                    }
                }
                target
            };
            match target {
                Some(ChartTarget::Node(index)) => {
                    if let Some(click) = &node_click {
                        click(s.reborrow(), index);
                    }
                }
                Some(ChartTarget::Link(index)) => {
                    if let Some(click) = &link_click {
                        click(s.reborrow(), index);
                    }
                }
                _ => {}
            }
        });
        // ECharts shows a hand over its links, and the arrow over its nodes.
        let on_link = mem.and_then(|m| m.hover.get()).is_some_and(|hover| matches!(hover.target, ChartTarget::Link(_)));
        let cursor = if on_link { Cursor::Pointer } else { Cursor::Default };
        root.on_pointer_move_local_handler(pointer).on_hover_change_handler(leave).on_press(press).cursor(cursor)
    }

    fn compute(&self, width: f32, k: &Theme, hover: &Option<ChartHover>) -> Chart {
        let height = self.height;
        let left = self.left.map_or(width as f64 * 0.05, |inset| inset.resolve(width));
        let right = self.right.map_or(width as f64 * 0.20, |inset| inset.resolve(width));
        let layout = sankey_layout(
            &self.nodes,
            &self.links,
            width as f64,
            height as f64,
            left,
            right,
            self.node_width as f64,
            self.node_padding as f64,
        );

        let has_values = self.nodes.iter().any(|n| n.value.is_some());
        let show_values = self.show_node_values.unwrap_or(has_values);
        let label_color = ChartPalette::text(TextColor::Primary, k);
        let node_colors: Vec<Color> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| n.color.or(self.default_node_color).unwrap_or_else(|| ChartPalette::color(i, k)))
            .collect();

        let active = hover.as_ref().map(|h| match h.target {
            ChartTarget::Node(index) => {
                let mut nodes = vec![false; self.nodes.len()];
                let mut edges = vec![false; layout.edges.len()];
                if index < nodes.len() {
                    nodes[index] = true;
                    for (ei, edge) in layout.edges.iter().enumerate() {
                        if edge.node1 == index || edge.node2 == index {
                            edges[ei] = true;
                            nodes[edge.node1] = true;
                            nodes[edge.node2] = true;
                        }
                    }
                }
                (nodes, edges)
            }
            ChartTarget::Link(index) => {
                let mut nodes = vec![false; self.nodes.len()];
                let mut edges = vec![false; layout.edges.len()];
                if let Some(edge) = layout.edges.get(index) {
                    edges[index] = true;
                    nodes[edge.node1] = true;
                    nodes[edge.node2] = true;
                }
                (nodes, edges)
            }
            ChartTarget::Slice(_) | ChartTarget::Bubble(_) | ChartTarget::Axis | ChartTarget::Marker(_) => {
                (vec![true; self.nodes.len()], vec![true; layout.edges.len()])
            }
        });
        let (active_nodes, active_edges) =
            active.unwrap_or((vec![true; self.nodes.len()], vec![true; layout.edges.len()]));
        let hovered_edge = hover.as_ref().and_then(|h| match h.target {
            ChartTarget::Link(index) => Some(index),
            _ => None,
        });

        let label_style = arial(12.0, 400.0, 12.0);
        let name_style = arial(12.0, 700.0, 12.0);
        let value_stacked = arial(11.0, 400.0, 16.0);
        let value_inline = arial(11.0, 400.0, 12.0);
        let space_width = measure_text(" ", label_style);

        let mut nodes = Vec::with_capacity(layout.nodes.len());
        let mut labels = Vec::with_capacity(layout.nodes.len());
        let mut hit_nodes = Vec::with_capacity(layout.nodes.len());
        let mut max_x = 0.0_f64;
        let mut min_x = f64::INFINITY;
        for (i, node) in layout.nodes.iter().enumerate() {
            let x = layout.info_x + node.x;
            let y = layout.info_y + node.y;
            let w = node.dx;
            let h = node.dy;
            let color = node_colors[i];
            let opacity = if active_nodes[i] { 1.0 } else { 0.1 };
            min_x = min_x.min(x);
            max_x = max_x.max(x + w);
            let original = &self.nodes[i];
            let label_x = x + w + 5.0;
            let center = y + h / 2.0;
            let mut node_labels = Vec::new();
            if let Some(raw_value) = if show_values { original.value } else { None } {
                let value = (self.format_value)(raw_value);
                match self.node_label_layout {
                    NodeLabelLayout::Stacked => {
                        let top = center - 14.0;
                        node_labels.push(AbsLabel {
                            words: value,
                            style: value_stacked,
                            color: label_color,
                            x: label_x as f32,
                            y: top as f32,
                        });
                        node_labels.push(AbsLabel {
                            words: original.name.clone(),
                            style: name_style,
                            color: label_color,
                            x: label_x as f32,
                            y: (top + 16.0) as f32,
                        });
                    }
                    NodeLabelLayout::Inline => {
                        let name_w = measure_text(&original.name, name_style) as f64;
                        let top = center - 6.0;
                        node_labels.push(AbsLabel {
                            words: original.name.clone(),
                            style: name_style,
                            color: label_color,
                            x: label_x as f32,
                            y: top as f32,
                        });
                        node_labels.push(AbsLabel {
                            words: value,
                            style: value_inline,
                            color: label_color,
                            x: (label_x + name_w + space_width as f64) as f32,
                            y: top as f32,
                        });
                    }
                }
            } else {
                node_labels.push(AbsLabel {
                    words: original.name.clone(),
                    style: label_style,
                    color: label_color,
                    x: label_x as f32,
                    y: (center - 6.0) as f32,
                });
            }
            nodes.push(AbsNode { x, y, w, h, color, opacity });
            labels.push(node_labels);
            hit_nodes.push(HitNode { x, y, w, h, index: i });
        }

        let mut edges = Vec::with_capacity(layout.edges.len());
        let mut hit_edges = Vec::with_capacity(layout.edges.len());
        for (ei, edge) in layout.edges.iter().enumerate() {
            let n1 = &layout.nodes[edge.node1];
            let n2 = &layout.nodes[edge.node2];
            let x1 = layout.info_x + n1.x + n1.dx;
            let y1 = layout.info_y + n1.y + edge.sy;
            let x2 = layout.info_x + n2.x;
            let y2 = layout.info_y + n2.y + edge.ty;
            let extent = edge.dy.max(1.0);
            let level = |y: f64| crate::base::quarter_pixel(y as f32) as f64;
            let above = link_line([x1, level(y1)], [x2, level(y2)]);
            let below = link_line([x1, level(y1 + extent)], [x2, level(y2 + extent)]);
            let points: Vec<[f64; 2]> = above.into_iter().chain(below.into_iter().rev()).collect();
            let source_color = node_colors[edge.node1];
            let color = match self.link_color {
                LinkColor::Gradient => source_color,
                LinkColor::Gray => Color::srgb(0xd1d5db),
            };
            let base = match self.link_color {
                LinkColor::Gradient => self.link_opacity,
                LinkColor::Gray => 0.4,
            };
            let opacity = if hovered_edge == Some(ei) {
                0.5
            } else if active_edges[ei] {
                base
            } else {
                base * 0.1
            };
            let hit_points: Vec<[f32; 2]> = points.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
            edges.push(AbsEdge { points, color, opacity, source: edge.node1, target: edge.node2, value: edge.value });
            hit_edges.push(HitEdge { points: hit_points, index: ei });
        }

        let (clip_x, clip_w) = if min_x.is_finite() && max_x.is_finite() {
            (min_x - 10.0, (max_x - min_x) + 20.0)
        } else {
            (0.0, width as f64)
        };
        Chart { clip_x, clip_w, nodes, edges, labels, hit: Hit { nodes: hit_nodes, edges: hit_edges }, width, height }
    }
}

struct Chart {
    clip_x: f64,
    clip_w: f64,
    nodes: Vec<AbsNode>,
    edges: Vec<AbsEdge>,
    labels: Vec<Vec<AbsLabel>>,
    hit: Hit,
    width: f32,
    height: f32,
}

struct AbsNode {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    color: Color,
    opacity: f32,
}

struct AbsEdge {
    points: Vec<[f64; 2]>,
    color: Color,
    opacity: f32,
    source: usize,
    target: usize,
    value: f64,
}

struct AbsLabel {
    words: String,
    style: TextStyle,
    color: Color,
    x: f32,
    y: f32,
}

#[derive(Default)]
struct Hit {
    nodes: Vec<HitNode>,
    edges: Vec<HitEdge>,
}

struct HitNode {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    index: usize,
}

struct HitEdge {
    points: Vec<[f32; 2]>,
    index: usize,
}

impl Hit {
    fn hit(&self, x: f32, y: f32) -> Option<ChartTarget> {
        for node in &self.nodes {
            if x as f64 >= node.x && x as f64 <= node.x + node.w && y as f64 >= node.y && y as f64 <= node.y + node.h {
                return Some(ChartTarget::Node(node.index));
            }
        }
        for edge in self.edges.iter().rev() {
            if point_in_polygon([x, y], &edge.points) {
                return Some(ChartTarget::Link(edge.index));
            }
        }
        None
    }
}

struct Tip {
    x: f32,
    y: f32,
    border: Color,
    content: El,
}

impl Chart {
    fn tooltip(
        &self,
        hover: ChartHover,
        k: &Theme,
        formatter: Option<&dyn Fn(SankeyTooltipParams) -> Option<ChartTooltip>>,
        format_value: &Rc<dyn Fn(f64) -> String>,
        nodes: &[SankeyNode],
    ) -> Option<Tip> {
        let (border, content, w, h) = match hover.target {
            ChartTarget::Node(index) => {
                let original = nodes.get(index)?.clone();
                let color = self.nodes.get(index)?.color;
                if let Some(format) = formatter {
                    let tip = format(SankeyTooltipParams::Node { name: original.name.clone(), node: original, color })?;
                    (color, tip.content, tip.width, tip.height)
                } else {
                    let (content, w, h) = node_tooltip(&original.name, color, k);
                    (color, content, w, h)
                }
            }
            ChartTarget::Link(index) => {
                let edge = self.edges.get(index)?;
                let source = nodes.get(edge.source)?.name.clone();
                let target = nodes.get(edge.target)?.name.clone();
                let source_color = self.nodes.get(edge.source)?.color;
                let target_color = self.nodes.get(edge.target)?.color;
                let value = edge.value;
                if let Some(format) = formatter {
                    let tip = format(SankeyTooltipParams::Link {
                        name: format!("{source} → {target}"),
                        source,
                        target,
                        value,
                    })?;
                    (Color::TRANSPARENT, tip.content, tip.width, tip.height)
                } else {
                    let (content, w, h) =
                        link_tooltip(&source, &target, value, source_color, target_color, k, format_value);
                    (Color::TRANSPARENT, content, w, h)
                }
            }
            ChartTarget::Slice(_) | ChartTarget::Bubble(_) | ChartTarget::Axis | ChartTarget::Marker(_) => return None,
        };
        let (x, y) = tooltip_position(hover.x, hover.y, w, h, self.width, self.height);
        Some(Tip { x, y, border, content })
    }
}

/// The Arial font ECharts draws canvas text with.
pub(crate) fn arial(size: f32, weight: f32, line_height: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Arial")).lh(line_height)
}

/// The width of one line of text.
pub(crate) fn measure_text(words: &str, style: TextStyle) -> f32 {
    rune::text::measure(words, &[], style, None).0
}

/// The tooltip's foreground and background colours.
pub(crate) fn tooltip_colors(k: &Theme) -> (Color, Color) {
    if k.dark { (Color::srgb(0xb3b4b7), Color::srgb(0x3a3e44)) } else { (Color::srgb(0x6d6e73), Color::srgb(0xffffff)) }
}

/// The ECharts tooltip box around `content`.
pub(crate) fn tooltip_shell(border: Color, content: El, k: &Theme) -> El {
    let (_, bg) = tooltip_colors(k);
    let shadow = Shadow { x: 1.0, y: 2.0, blur: 10.0, spread: 0.0, color: Color::BLACK.alpha(0.2), inset: false };
    el().padding(11.0).border(1.0, border).radius(4.0).fill(bg).box_shadow(shadow).inert().a11y_hidden().child(content)
}

/// ECharts flips a tooltip that would overflow the chart.
pub(crate) fn tooltip_position(x: f32, y: f32, w: f32, h: f32, width: f32, height: f32) -> (f32, f32) {
    let x = if x + w + 20.0 + 2.0 > width { x - w - 20.0 } else { x + 20.0 };
    let y = if y + h + 20.0 > height { y - h - 20.0 } else { y + 20.0 };
    (x, y)
}

fn dot(color: Color) -> El {
    el().size(10.0, 10.0).radius(5.0).fill(color)
}

fn node_tooltip(name: &str, color: Color, k: &Theme) -> (El, f32, f32) {
    let (fg, _) = tooltip_colors(k);
    let style = arial(14.0, 700.0, 21.0);
    let content = row().items_center().gap(6.0).child(dot(color)).child(text(name.to_owned()).font(style).color(fg));
    let width = 10.0 + 6.0 + measure_text(name, style) + 22.0;
    (content, width, 21.0 + 22.0)
}

fn link_tooltip(
    source: &str,
    target: &str,
    value: f64,
    source_color: Color,
    target_color: Color,
    k: &Theme,
    format_value: &Rc<dyn Fn(f64) -> String>,
) -> (El, f32, f32) {
    let (fg, _) = tooltip_colors(k);
    let strong = arial(14.0, 700.0, 21.0);
    let normal = arial(14.0, 400.0, 21.0);
    let secondary = ChartPalette::text(TextColor::Secondary, k);
    let head = row()
        .items_center()
        .gap(6.0)
        .mb(4.0)
        .child(dot(source_color))
        .child(text(source.to_owned()).font(strong).color(fg))
        .child(text("→").font(normal).color(secondary))
        .child(dot(target_color))
        .child(text(target.to_owned()).font(strong).color(fg));
    let value = format_value(value);
    let content = col().child(head).child(text(value.clone()).font(strong).color(fg));
    let head_w = 10.0
        + 6.0
        + measure_text(source, strong)
        + 6.0
        + measure_text("→", normal)
        + 6.0
        + 10.0
        + 6.0
        + measure_text(target, strong);
    let width = head_w.max(measure_text(&value, strong)) + 22.0;
    (content, width, 21.0 + 4.0 + 21.0 + 22.0)
}

/// Formats a number with commas, as `Number.toLocaleString` does.
pub fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let rounded = (value * 1000.0).round() / 1000.0;
    let negative = rounded < 0.0;
    let abs = rounded.abs();
    let mut whole = abs.trunc() as u64;
    let mut frac = ((abs - abs.trunc()) * 1000.0).round() as u32;
    if frac >= 1000 {
        whole += 1;
        frac -= 1000;
    }
    let mut parts = Vec::new();
    let mut n = whole;
    loop {
        parts.push(n % 1000);
        n /= 1000;
        if n == 0 {
            break;
        }
    }
    let mut out = String::new();
    if negative && (whole != 0 || frac != 0) {
        out.push('-');
    }
    for (i, part) in parts.iter().enumerate().rev() {
        if i + 1 != parts.len() {
            out.push_str(&format!("{part:03}"));
        } else {
            out.push_str(&part.to_string());
        }
        if i != 0 {
            out.push(',');
        }
    }
    if frac != 0 {
        let mut digits = format!("{frac:03}");
        while digits.ends_with('0') {
            digits.pop();
        }
        out.push('.');
        out.push_str(&digits);
    }
    out
}

#[derive(Clone, Copy)]
struct NodeLayout {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    value: f64,
}

#[derive(Clone, Copy)]
struct EdgeLayout {
    node1: usize,
    node2: usize,
    sy: f64,
    ty: f64,
    dy: f64,
    value: f64,
}

struct Layout {
    info_x: f64,
    info_y: f64,
    nodes: Vec<NodeLayout>,
    edges: Vec<EdgeLayout>,
}

#[allow(clippy::too_many_arguments)]
fn sankey_layout(
    nodes: &[SankeyNode],
    links: &[SankeyLink],
    width: f64,
    height: f64,
    left: f64,
    right: f64,
    node_width: f64,
    node_gap: f64,
) -> Layout {
    let top = height * 0.05;
    let bottom = height * 0.05;
    let lw = (width - right - left).max(0.0);
    let lh = (height - bottom - top).max(0.0);
    let n = nodes.len();
    let mut layout_nodes: Vec<NodeLayout> = vec![NodeLayout { x: 0.0, y: 0.0, dx: node_width, dy: 0.0, value: 0.0 }; n];
    let mut out_edges: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut in_edges: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut edges: Vec<EdgeLayout> = Vec::new();
    for link in links {
        if link.source >= n || link.target >= n {
            continue;
        }
        let index = edges.len();
        let value = if link.value.is_finite() { link.value } else { 0.0 };
        edges.push(EdgeLayout { node1: link.source, node2: link.target, sy: 0.0, ty: 0.0, dy: 0.0, value });
        out_edges[link.source].push(index);
        in_edges[link.target].push(index);
    }
    for i in 0..n {
        let out: f64 = out_edges[i].iter().map(|&e| edges[e].value).sum();
        let inc: f64 = in_edges[i].iter().map(|&e| edges[e].value).sum();
        let raw = nodes[i].value.filter(|v| v.is_finite()).unwrap_or(0.0);
        layout_nodes[i].value = out.max(inc).max(raw).max(0.0);
    }
    let iterations = if layout_nodes.iter().any(|n| n.value == 0.0) { 0 } else { 32 };

    // Node breadths: Kahn topological order, then justify sinks right.
    let mut indegree: Vec<usize> = in_edges.iter().map(|e| e.len()).collect();
    let mut zero: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
    let mut next: Vec<usize> = Vec::new();
    let mut depths = vec![0usize; n];
    let mut x = 0usize;
    while !zero.is_empty() {
        for &node in &zero {
            depths[node] = x;
            for &ei in &out_edges[node] {
                let target = edges[ei].node2;
                indegree[target] = indegree[target].saturating_sub(1);
                if indegree[target] == 0 && !next.contains(&target) {
                    next.push(target);
                }
            }
        }
        x += 1;
        zero = std::mem::take(&mut next);
    }
    let max_depth = x.saturating_sub(1);
    for (i, outs) in out_edges.iter().enumerate() {
        if outs.is_empty() {
            depths[i] = max_depth;
        }
    }
    let kx = if max_depth > 0 { (lw - node_width) / max_depth as f64 } else { 0.0 };
    for (node, depth) in layout_nodes.iter_mut().zip(&depths) {
        node.x = *depth as f64 * kx;
    }

    // Node depths: Gauss-Seidel relaxation.
    let mut buckets: Vec<(f64, Vec<usize>)> = Vec::new();
    for (i, node) in layout_nodes.iter().enumerate() {
        let key = node.x;
        if let Some(bucket) = buckets.iter_mut().find(|(k, _)| *k == key) {
            bucket.1.push(i);
        } else {
            buckets.push((key, vec![i]));
        }
    }
    buckets.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut breadth: Vec<Vec<usize>> = buckets.into_iter().map(|(_, v)| v).collect();
    let mut min_ky = f64::INFINITY;
    for ns in &breadth {
        let count = ns.len();
        let sum: f64 = ns.iter().map(|&i| layout_nodes[i].value).sum();
        let ky = if sum > 0.0 && sum.is_finite() {
            let ky = (lh - (count.saturating_sub(1)) as f64 * node_gap) / sum;
            if ky.is_finite() { ky } else { 0.0 }
        } else {
            0.0
        };
        if ky < min_ky {
            min_ky = ky;
        }
    }
    for ns in &breadth {
        for (i, &node) in ns.iter().enumerate() {
            layout_nodes[node].y = i as f64;
            layout_nodes[node].dy = layout_nodes[node].value * min_ky;
        }
    }
    for edge in &mut edges {
        edge.dy = edge.value * min_ky;
    }
    let center = |node: usize, layout_nodes: &[NodeLayout]| layout_nodes[node].y + layout_nodes[node].dy / 2.0;
    let resolve = |breadth: &mut Vec<Vec<usize>>, layout_nodes: &mut [NodeLayout]| {
        for ns in breadth.iter_mut() {
            ns.sort_by(|&a, &b| layout_nodes[a].y.total_cmp(&layout_nodes[b].y));
            let mut y0 = 0.0;
            for &node in ns.iter() {
                let dy = y0 - layout_nodes[node].y;
                if dy > 0.0 {
                    layout_nodes[node].y += dy;
                }
                y0 = layout_nodes[node].y + layout_nodes[node].dy + node_gap;
            }
            let mut dy = y0 - node_gap - lh;
            if dy > 0.0
                && let Some(&last) = ns.last()
            {
                layout_nodes[last].y -= dy;
                y0 = layout_nodes[last].y;
                for &node in ns.iter().rev().skip(1) {
                    dy = layout_nodes[node].y + layout_nodes[node].dy + node_gap - y0;
                    if dy > 0.0 {
                        layout_nodes[node].y -= dy;
                    }
                    y0 = layout_nodes[node].y;
                }
            }
        }
    };
    resolve(&mut breadth, &mut layout_nodes);
    let mut alpha = 1.0;
    for _ in 0..iterations {
        alpha *= 0.99;
        for ns in breadth.iter().rev() {
            for &node in ns {
                if !out_edges[node].is_empty() {
                    let mut sum = 0.0;
                    let mut weight = 0.0;
                    for &ei in &out_edges[node] {
                        let e = edges[ei];
                        sum += center(e.node2, &layout_nodes) * e.value;
                        weight += e.value;
                    }
                    let mut y = sum / weight;
                    if !y.is_finite() {
                        y = out_edges[node].iter().map(|&ei| center(edges[ei].node2, &layout_nodes)).sum::<f64>()
                            / out_edges[node].len() as f64;
                    }
                    layout_nodes[node].y += (y - center(node, &layout_nodes)) * alpha;
                }
            }
        }
        resolve(&mut breadth, &mut layout_nodes);
        for ns in &breadth {
            for &node in ns {
                if !in_edges[node].is_empty() {
                    let mut sum = 0.0;
                    let mut weight = 0.0;
                    for &ei in &in_edges[node] {
                        let e = edges[ei];
                        sum += center(e.node1, &layout_nodes) * e.value;
                        weight += e.value;
                    }
                    let mut y = sum / weight;
                    if !y.is_finite() {
                        y = in_edges[node].iter().map(|&ei| center(edges[ei].node1, &layout_nodes)).sum::<f64>()
                            / in_edges[node].len() as f64;
                    }
                    layout_nodes[node].y += (y - center(node, &layout_nodes)) * alpha;
                }
            }
        }
        resolve(&mut breadth, &mut layout_nodes);
    }
    for node in 0..n {
        out_edges[node].sort_by(|&a, &b| layout_nodes[edges[a].node2].y.total_cmp(&layout_nodes[edges[b].node2].y));
        in_edges[node].sort_by(|&a, &b| layout_nodes[edges[a].node1].y.total_cmp(&layout_nodes[edges[b].node1].y));
    }
    for node in 0..n {
        let mut sy = 0.0;
        let mut ty = 0.0;
        for &ei in &out_edges[node] {
            edges[ei].sy = sy;
            sy += edges[ei].dy;
        }
        for &ei in &in_edges[node] {
            edges[ei].ty = ty;
            ty += edges[ei].dy;
        }
    }
    Layout { info_x: left, info_y: top, nodes: layout_nodes, edges }
}

fn cubic_point(p0: [f64; 2], p1: [f64; 2], p2: [f64; 2], p3: [f64; 2], t: f64) -> [f64; 2] {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    [a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0], a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1]]
}

/// One side of a link, as points along its curve.
fn link_line(from: [f64; 2], to: [f64; 2]) -> Vec<[f64; 2]> {
    const STEPS: usize = 48;
    let middle = (from[0] + to[0]) / 2.0;
    let point = |i: usize| cubic_point(from, [middle, from[1]], [middle, to[1]], to, i as f64 / STEPS as f64);
    (0..=STEPS).map(point).collect()
}

fn link_shape(edge: &AbsEdge, color: Color) -> Shape {
    let points: Vec<[f32; 2]> = edge.points.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
    Shape::new().fill(points, color)
}

fn point_in_polygon(point: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let mut j = polygon.len().saturating_sub(1);
    for i in 0..polygon.len() {
        let (xi, yi) = (polygon[i][0], polygon[i][1]);
        let (xj, yj) = (polygon[j][0], polygon[j][1]);
        if ((yi > point[1]) != (yj > point[1])) && (point[0] < (xj - xi) * (point[1] - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}
