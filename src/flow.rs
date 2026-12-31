use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use rune::{
    BoolHandler, Color, Cursor, Drag, DragHandler, El, GesturePhase, LayoutHandler, LineCap, LineJoin, Live, Phase,
    Shape, StrokeStyle, TextStyle, Tx, WheelEvent, WheelHandler, col, el,
};

use crate::base::{On, SHADOW_SM, fade, on, ringed, say};
use crate::{Theme, Ui};

const DEFAULT_PAD_X: f32 = 16.0;
const DEFAULT_PAD_Y: f32 = 64.0;
const COLUMN_GAP: f32 = 64.0;
const ROW_GAP: f32 = 16.0;
const MIN_SCROLLBAR_THUMB_SIZE: f32 = 10.0;
const FLOW_TEXT: TextStyle = crate::type_::sans(16.0, 24.0);

/// The direction nodes progress in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlowOrientation {
    /// Left to right.
    #[default]
    Horizontal,
    /// Top to bottom.
    Vertical,
}

/// How nodes line up across the inactive axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlowAlign {
    /// The top or left edge.
    #[default]
    Start,
    /// Centred across the inactive axis.
    Center,
}

/// How the branches of a parallel group line up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlowParallelAlign {
    /// Each branch starts at the leading edge.
    #[default]
    Start,
    /// Each branch ends at the trailing edge.
    End,
}

#[derive(Clone)]
pub(crate) struct FlowMemory {
    pub(crate) nodes: HashMap<String, FlowMeasure>,
    pub(crate) node_rects: HashMap<String, [f32; 4]>,
    pub(crate) anchors: HashMap<(String, u8), f32>,
    pub(crate) wrapper: Option<[f32; 4]>,
    /// `(bounds_x, bounds_y, vthumb_frac, hthumb_frac)` refreshed directly in `Flow::build` and
    /// wrapper layout so scrollbar thumb travel and coast clamping stay current across dynamic
    /// content/wrapper resizes without waiting for window-edge track layout callbacks.
    pub(crate) metrics: Cell<(f32, f32, f32, f32)>,
    pub(crate) pan: (f32, f32),
    pub(crate) live_offset: Live<[f32; 2]>,
    pub(crate) live_vthumb: Live<[f32; 2]>,
    pub(crate) live_hthumb: Live<[f32; 2]>,
    pub(crate) vtrack_h: f32,
    pub(crate) htrack_w: f32,
    pub(crate) vel: (f32, f32),
    pub(crate) last_wheel_at: f64,
    pub(crate) coasting: bool,
    pub(crate) last_coast_at: f64,
    pub(crate) panning: bool,
    pub(crate) hover: bool,
    pub(crate) overflow: (bool, bool),
    pub(crate) overflow_set: bool,
}

impl Default for FlowMemory {
    fn default() -> Self {
        FlowMemory {
            nodes: HashMap::new(),
            node_rects: HashMap::new(),
            anchors: HashMap::new(),
            wrapper: None,
            metrics: Cell::new((0.0, 0.0, 0.0, 0.0)),
            pan: (0.0, 0.0),
            live_offset: Live::new([0.0, 0.0]),
            live_vthumb: Live::new([0.0, 0.0]),
            live_hthumb: Live::new([0.0, 0.0]),
            vtrack_h: 0.0,
            htrack_w: 0.0,
            vel: (0.0, 0.0),
            last_wheel_at: 0.0,
            coasting: false,
            last_coast_at: 0.0,
            panning: false,
            hover: false,
            overflow: (false, false),
            overflow_set: false,
        }
    }
}

impl FlowMemory {
    pub(crate) fn sync_live(&self) {
        let (bx, by, vf, hf) = self.metrics.get();
        let px = self.pan.0.clamp(bx.min(0.0), 0.0);
        let py = self.pan.1.clamp(by.min(0.0), 0.0);
        self.live_offset.set([px, py]);
        let vy = if by < 0.0 { (py / by).clamp(0.0, 1.0) * (self.vtrack_h * (1.0 - vf)).max(0.0) } else { 0.0 };
        let hx = if bx < 0.0 { (px / bx).clamp(0.0, 1.0) * (self.htrack_w * (1.0 - hf)).max(0.0) } else { 0.0 };
        self.live_vthumb.set([0.0, vy]);
        self.live_hthumb.set([hx, 0.0]);
    }
}

pub(crate) fn poll(flows: &mut HashMap<String, FlowMemory>, clock: f64, tx: &mut Tx) -> bool {
    let mut any_coasting = false;
    for mem in flows.values_mut() {
        if !mem.coasting {
            continue;
        }
        let dt = (clock - mem.last_coast_at).clamp(0.0, 0.05) as f32;
        mem.last_coast_at = clock;
        let k = 4.5f32;
        let decay = (-k * dt).exp();
        let factor = if dt > 0.0 { (1.0 - decay) / k } else { 0.0 };
        let (bx, by, _, _) = mem.metrics.get();
        let min_x = bx.min(0.0);
        let min_y = by.min(0.0);
        let nx = (mem.pan.0 + mem.vel.0 * factor).clamp(min_x, 0.0);
        let ny = (mem.pan.1 + mem.vel.1 * factor).clamp(min_y, 0.0);
        let moved = (nx - mem.pan.0).abs() > 0.01 || (ny - mem.pan.1).abs() > 0.01;
        let (vx, vy) = if dt > 0.0 {
            let vx = if mem.vel.0 != 0.0 && (nx - mem.pan.0).abs() <= 0.001 { 0.0 } else { mem.vel.0 * decay };
            let vy = if mem.vel.1 != 0.0 && (ny - mem.pan.1).abs() <= 0.001 { 0.0 } else { mem.vel.1 * decay };
            (vx, vy)
        } else {
            mem.vel
        };
        mem.pan = (nx, ny);
        mem.sync_live();
        mem.vel = (vx, vy);
        if vx.hypot(vy) < 12.0 || (!moved && dt > 0.0) {
            mem.vel = (0.0, 0.0);
            mem.coasting = false;
        } else {
            any_coasting = true;
        }
    }
    if any_coasting {
        tx.wake_after(Duration::ZERO);
    }
    false
}

#[derive(Clone, Copy, Default)]
pub(crate) struct FlowMeasure {
    pub(crate) width: f32,
    pub(crate) height: f32,
}

/// A node in a [`Flow`].
pub struct FlowNode {
    content: NodeContent,
    disabled: bool,
    anchors: Vec<FlowAnchor>,
}

enum NodeContent {
    Text(String),
    Styled(El),
    Custom(El),
}

impl FlowNode {
    /// A default-styled node with one line of text.
    pub fn new(label: impl Into<String>) -> FlowNode {
        FlowNode { content: NodeContent::Text(label.into()), disabled: false, anchors: Vec::new() }
    }

    /// A default-styled node around your own content.
    pub fn el(content: El) -> FlowNode {
        FlowNode { content: NodeContent::Styled(content), disabled: false, anchors: Vec::new() }
    }

    /// A node that uses your element as its complete box, as Kumo's `render` prop does.
    pub fn custom(content: El) -> FlowNode {
        FlowNode { content: NodeContent::Custom(content), disabled: false, anchors: Vec::new() }
    }

    /// Greys out every connector that touches this node.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds an attachment point for connectors.
    pub fn anchor(mut self, anchor: FlowAnchor) -> Self {
        self.anchors.push(anchor);
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnchorType {
    Both,
    Start,
    End,
}

/// A custom connector attachment point inside a [`FlowNode`].
pub struct FlowAnchor {
    kind: AnchorType,
    content: El,
}

impl FlowAnchor {
    /// Serves as both the end of the previous connector and the start of the next.
    pub fn new(content: El) -> FlowAnchor {
        FlowAnchor { kind: AnchorType::Both, content }
    }

    /// Where the next connector leaves.
    pub fn start(content: El) -> FlowAnchor {
        FlowAnchor { kind: AnchorType::Start, content }
    }

    /// Where the previous connector arrives.
    pub fn end(content: El) -> FlowAnchor {
        FlowAnchor { kind: AnchorType::End, content }
    }
}

/// A group of branches laid out beside each other.
pub struct FlowParallel {
    align: FlowParallelAlign,
    items: Vec<Item>,
}

impl FlowParallel {
    /// Starts an empty group aligned at the start edge.
    pub fn new() -> FlowParallel {
        FlowParallel { align: FlowParallelAlign::Start, items: Vec::new() }
    }

    /// Lines branches up at their end edge.
    pub fn align(mut self, align: FlowParallelAlign) -> Self {
        self.align = align;
        self
    }

    /// Adds a node that shows one line of text.
    pub fn node(mut self, label: impl Into<String>) -> Self {
        self.items.push(Item::Node(FlowNode::new(label)));
        self
    }

    /// Adds a node built with [`FlowNode`], with its anchors and disabled state.
    pub fn node_with(mut self, node: FlowNode) -> Self {
        self.items.push(Item::Node(node));
        self
    }

    /// Adds a sequence that connects node after node.
    pub fn list(mut self, list: FlowList) -> Self {
        self.items.push(Item::List(list));
        self
    }

    /// Adds a group of branches that run side by side.
    pub fn parallel(mut self, parallel: FlowParallel) -> Self {
        self.items.push(Item::Parallel(parallel));
        self
    }
}

impl Default for FlowParallel {
    fn default() -> Self {
        FlowParallel::new()
    }
}

/// A sequence of nodes with connectors between them.
pub struct FlowList {
    items: Vec<Item>,
}

impl FlowList {
    /// Starts an empty sequence.
    pub fn new() -> FlowList {
        FlowList { items: Vec::new() }
    }

    /// Adds a node that shows one line of text.
    pub fn node(mut self, label: impl Into<String>) -> Self {
        self.items.push(Item::Node(FlowNode::new(label)));
        self
    }

    /// Adds a node built with [`FlowNode`], with its anchors and disabled state.
    pub fn node_with(mut self, node: FlowNode) -> Self {
        self.items.push(Item::Node(node));
        self
    }

    /// Adds a nested sequence inside this one.
    pub fn list(mut self, list: FlowList) -> Self {
        self.items.push(Item::List(list));
        self
    }

    /// Adds a group of branches that run side by side.
    pub fn parallel(mut self, parallel: FlowParallel) -> Self {
        self.items.push(Item::Parallel(parallel));
        self
    }
}

impl Default for FlowList {
    fn default() -> Self {
        FlowList::new()
    }
}

enum Item {
    Node(FlowNode),
    Parallel(FlowParallel),
    List(FlowList),
}

/// A diagram of steps, branches and connectors.
///
/// Keep the [`Ui`] in your app state. It remembers node sizes and the pan position for each `key`.
///
/// ```
/// # use kumo_rune::{Flow, Theme, Ui};
/// struct App { ui: Ui }
/// let app = App { ui: Ui::new(|s: &mut App| &mut s.ui) };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Flow::new(&app.ui, "request-flow")
///     .node("Request")
///     .node("Process")
///     .node("Response")
///     .build(k, &mut layer);
/// ```
pub struct Flow<'a> {
    ui: &'a Ui,
    key: String,
    orientation: FlowOrientation,
    canvas: bool,
    align: FlowAlign,
    pad_x: f32,
    pad_y: f32,
    radius: f32,
    border: Option<(f32, Color)>,
    overflow_change: Option<On<(bool, bool)>>,
    items: Vec<Item>,
}

impl<'a> Flow<'a> {
    /// Starts an empty horizontal diagram on a canvas. `key` names its memory in `ui`.
    pub fn new(ui: &'a Ui, key: impl Into<String>) -> Flow<'a> {
        Flow {
            ui,
            key: key.into(),
            orientation: FlowOrientation::Horizontal,
            canvas: true,
            align: FlowAlign::Start,
            pad_x: DEFAULT_PAD_X,
            pad_y: DEFAULT_PAD_Y,
            radius: 0.0,
            border: None,
            overflow_change: None,
            items: Vec::new(),
        }
    }

    /// Sets the direction nodes progress in. Horizontal by default.
    pub fn orientation(mut self, orientation: FlowOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Turns off the pannable canvas, its grab cursor and its scrollbars.
    pub fn canvas(mut self, canvas: bool) -> Self {
        self.canvas = canvas;
        self
    }

    /// Lines nodes up across the inactive axis. Start by default.
    pub fn align(mut self, align: FlowAlign) -> Self {
        self.align = align;
        self
    }

    /// Space around the diagram. The defaults are 16 horizontally and 64 vertically.
    pub fn padding(mut self, x: f32, y: f32) -> Self {
        self.pad_x = x;
        self.pad_y = y;
        self
    }

    /// Corner radius of the canvas, which also clips the diagram.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// A border around the canvas.
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width, color));
        self
    }

    /// Runs with whether the diagram overflows horizontally and vertically.
    pub fn on_overflow_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, bool) + 'static) -> Self {
        self.overflow_change = Some(on(move |s, (x, y): (bool, bool)| f(s, x, y)));
        self
    }

    /// Adds a node that shows one line of text.
    pub fn node(mut self, label: impl Into<String>) -> Self {
        self.items.push(Item::Node(FlowNode::new(label)));
        self
    }

    /// Adds a node built with [`FlowNode`], with its anchors and disabled state.
    pub fn node_with(mut self, node: FlowNode) -> Self {
        self.items.push(Item::Node(node));
        self
    }

    /// Adds a group of branches that run side by side.
    pub fn parallel(mut self, parallel: FlowParallel) -> Self {
        self.items.push(Item::Parallel(parallel));
        self
    }

    /// Adds a sequence that connects node after node.
    pub fn list(mut self, list: FlowList) -> Self {
        self.items.push(Item::List(list));
        self
    }

    /// Builds the diagram. Scrollbars go into `layer` so they can sit at the window edges.
    pub fn build(mut self, k: &Theme, layer: &mut Vec<El>) -> El {
        let mem = self.ui.flow.get(&self.key).cloned().unwrap_or_default();
        let mut next_id = 0usize;
        let mut nodes = Vec::new();
        let tree =
            TreeNode::List { children: build_children(std::mem::take(&mut self.items), &mut next_id, &mut nodes) };
        let mut measured = measure_nodes(&nodes, &mem);
        let mut positions = HashMap::new();
        Layout { measured: &measured, orientation: self.orientation, align: self.align }.layout(
            &tree,
            0.0,
            0.0,
            &mut positions,
        );
        let mut edges = Vec::new();
        collect_edges(&tree, &mut edges);
        let (content_w, content_h) = compute_diagram_rect(&positions, &measured);

        let (bounds_x, bounds_y, center_ml) = match mem.wrapper {
            Some([_, _, w, h]) => {
                let available_w = w - self.pad_x * 2.0;
                let available_h = h - self.pad_y * 2.0;
                let border = self.border.map_or(0.0, |(width, _)| width);
                let box_w = w - border * 2.0 - self.pad_x * 2.0;
                let bounds_x = (available_w - content_w).min(0.0);
                let bounds_y = (available_h - content_h).min(0.0);
                let ml = ((box_w - content_w) / 2.0).max(0.0);
                (bounds_x, bounds_y, ml)
            }
            None => (0.0, 0.0, 0.0),
        };
        let bounds = mem.wrapper.map(|_| (bounds_x, bounds_y));
        let pan_x = mem.pan.0.clamp(bounds_x.min(0.0), 0.0);
        let pan_y = mem.pan.1.clamp(bounds_y.min(0.0), 0.0);
        let can_x = bounds_x < 0.0;
        let can_y = bounds_y < 0.0;
        let can_pan = self.canvas && (can_x || can_y);

        for (id, node) in &nodes {
            let has_start = node.anchors.iter().any(|a| matches!(a.kind, AnchorType::Both | AnchorType::Start));
            let has_end = node.anchors.iter().any(|a| matches!(a.kind, AnchorType::Both | AnchorType::End));
            let start = if has_start { mem.anchors.get(&(id.clone(), 0)).copied() } else { None };
            let end = if has_end { mem.anchors.get(&(id.clone(), 1)).copied() } else { None };
            if let Some(m) = measured.get_mut(id) {
                m.start = start;
                m.end = end;
            }
        }
        let current_ids: Rc<HashSet<String>> =
            if self.canvas { Rc::new(nodes.iter().map(|(id, _)| id.clone()).collect()) } else { Rc::default() };
        let mut node_els = Vec::with_capacity(nodes.len());
        for (id, node) in nodes {
            let (x, y) = positions.get(&id).copied().unwrap_or((0.0, 0.0));
            let shown = measured.get(&id).is_some_and(|m| m.reported);
            node_els.push(
                build_node(node, &id, self.ui, &self.key, k).opacity(if shown { 1.0 } else { 0.0 }).absolute(x, y),
            );
        }

        let mut connector_els = Vec::new();
        let mut ordered = edges;
        ordered.sort_by_key(|(from, to)| {
            let disabled =
                measured.get(from).is_some_and(|m| m.disabled) || measured.get(to).is_some_and(|m| m.disabled);
            !disabled
        });
        for (from, to) in ordered {
            let Some(from_pos) = positions.get(&from).copied() else { continue };
            let Some(to_pos) = positions.get(&to).copied() else { continue };
            let Some(from_node) = measured.get(&from) else { continue };
            let Some(to_node) = measured.get(&to) else { continue };
            if !from_node.reported || !to_node.reported {
                continue;
            }
            let (x1, y1, x2, y2) = match self.orientation {
                FlowOrientation::Vertical => (
                    from_pos.0 + from_node.width / 2.0,
                    from_pos.1 + from_node.height,
                    to_pos.0 + to_node.width / 2.0,
                    to_pos.1,
                ),
                FlowOrientation::Horizontal => (
                    from_pos.0 + from_node.width,
                    from_pos.1 + from_node.start.unwrap_or(from_node.height / 2.0),
                    to_pos.0,
                    to_pos.1 + to_node.end.unwrap_or(to_node.height / 2.0),
                ),
            };
            let mut shape = Shape::new();
            let path = rounded_path(x1, y1, x2, y2, self.orientation);
            shape = shape.stroke_styled(
                path.points,
                false,
                2.0,
                StrokeStyle::new().with_cap(LineCap::Butt).with_join(LineJoin::Round),
                k.text_placeholder,
            );
            shape = shape.fill(arrow_points(path.arrow), k.text_placeholder);
            let mut c = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).a11y_hidden().inert().shape(shape);
            if from_node.disabled || to_node.disabled {
                c = c.layer_opacity(0.4);
            }
            connector_els.push(c);
        }
        let overlay =
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert().a11y_hidden().children(connector_els);
        let content = el()
            .key(format!("{}-content", self.key))
            .w(content_w)
            .h(content_h)
            .ml(center_ml)
            .children(node_els)
            .child(overlay);
        let content = if let Some(m) = self.ui.flow.get(&self.key) {
            m.live_offset.set([pan_x, pan_y]);
            content.live_offset(&m.live_offset)
        } else {
            content.offset(pan_x, pan_y)
        };
        let mut wrapper = el()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .px(self.pad_x)
            .py(self.pad_y)
            .radius(self.radius)
            .clip_rounded(self.radius)
            .child(content);
        if let Some((width, color)) = self.border {
            wrapper = wrapper.border(width, color).border_layout();
        }
        let cursor = if self.canvas {
            if mem.panning {
                Cursor::Grabbing
            } else if can_pan {
                Cursor::Grab
            } else {
                Cursor::Default
            }
        } else {
            Cursor::Default
        };
        wrapper = wrapper.cursor(cursor);

        let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
        let (pad_x, pad_y) = (self.pad_x, self.pad_y);
        let canvas = self.canvas;
        let overflow_change = self.overflow_change;
        wrapper = wrapper.chain_on_layout_handler(LayoutHandler::from_erased(move |mut s, rect, tx| {
            let mut rebuild = false;
            let mut callback = None;
            let overflow = {
                let ui = lens(s.reborrow());
                let mem = ui.flow.entry(key.clone()).or_default();
                let size_changed =
                    mem.wrapper.is_none_or(|old| (old[2] - rect[2]).abs() > 0.01 || (old[3] - rect[3]).abs() > 0.01);
                mem.wrapper = Some(rect);
                if size_changed {
                    let bx = (rect[2] - pad_x * 2.0 - content_w).min(0.0);
                    let by = (rect[3] - pad_y * 2.0 - content_h).min(0.0);
                    let (_, _, vf, hf) = mem.metrics.get();
                    mem.metrics.set((bx, by, vf, hf));
                    mem.pan = (mem.pan.0.clamp(bx, 0.0), mem.pan.1.clamp(by, 0.0));
                    mem.sync_live();
                    rebuild = true;
                }
                if canvas {
                    let ox = content_w > rect[2] - pad_x * 2.0;
                    let oy = content_h > rect[3] - pad_y * 2.0;
                    if !mem.overflow_set || mem.overflow != (ox, oy) {
                        mem.overflow = (ox, oy);
                        mem.overflow_set = true;
                        callback = overflow_change.clone();
                    }
                    Some((ox, oy))
                } else {
                    None
                }
            };
            if let (Some(callback), Some(overflow)) = (callback, overflow) {
                callback(overflow).call(s, tx);
            } else if !rebuild {
                tx.live_only();
            }
        }));

        if self.canvas {
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            wrapper = wrapper.on_hover_change_handler(BoolHandler::from_erased(move |s, hovered, tx| {
                let ui = lens(s);
                let mem = ui.flow.entry(key.clone()).or_default();
                if mem.hover != hovered {
                    mem.hover = hovered;
                } else {
                    tx.live_only();
                }
            }));
            let border_w = self.border.map_or(0.0, |(w, _)| w);
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            // Behind the nodes, not around them: Rune gives a drag to the element around a text, which then cannot be selected.
            let ground = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
            let ground =
                ground.on_drag_handler(DragHandler::from_erased(move |s, drag: &mut Drag, tx| match drag.phase {
                    Phase::Down => {
                        let ui = lens(s);
                        let (hit, start_pan) = ui.flow.get(&key).map_or((false, (0.0, 0.0)), |mem| {
                            let pan =
                                (mem.pan.0.clamp(bounds_x.min(0.0), 0.0), mem.pan.1.clamp(bounds_y.min(0.0), 0.0));
                            let hit = mem.wrapper.is_some_and(|[wx, wy, _, _]| {
                                mem.node_rects.iter().any(|(id, r)| {
                                    if !current_ids.contains(id) {
                                        return false;
                                    }
                                    let rx = r[0] - wx - border_w + pan.0;
                                    let ry = r[1] - wy - border_w + pan.1;
                                    drag.start_x >= rx
                                        && drag.start_x <= rx + r[2]
                                        && drag.start_y >= ry
                                        && drag.start_y <= ry + r[3]
                                })
                            });
                            (hit, pan)
                        });
                        if hit {
                            drag.data = 1.0;
                            tx.live_only();
                            return;
                        }
                        if let Some(mem) = ui.flow.get_mut(&key) {
                            mem.coasting = false;
                            mem.vel = (0.0, 0.0);
                        }
                        drag.data = 0.0;
                        drag.set_data_xy([start_pan.0, start_pan.1]);
                        drag.set_data_rect([0.0; 4]);
                        tx.live_only();
                    }
                    Phase::Move => {
                        if drag.data == 1.0 {
                            tx.live_only();
                            return;
                        }
                        if drag.data == 0.0 {
                            if (drag.dx * drag.dx + drag.dy * drag.dy).sqrt() < 3.0 {
                                tx.live_only();
                                return;
                            }
                            drag.data = 2.0;
                            drag.set_data_rect([drag.dx, drag.dy, 0.0, 0.0]);
                            let ui = lens(s);
                            let mem = ui.flow.entry(key.clone()).or_default();
                            if !mem.panning {
                                mem.panning = true;
                            } else {
                                tx.live_only();
                            }
                            return;
                        }
                        let Some((min_x, min_y)) = bounds else {
                            tx.live_only();
                            return;
                        };
                        let [sx, sy] = drag.data_xy();
                        let [first_dx, first_dy, _, _] = drag.data_rect();
                        let nx = (sx + drag.dx - first_dx).clamp(min_x, 0.0);
                        let ny = (sy + drag.dy - first_dy).clamp(min_y, 0.0);
                        let ui = lens(s);
                        let mem = ui.flow.entry(key.clone()).or_default();
                        if mem.pan != (nx, ny) {
                            mem.pan = (nx, ny);
                            let (_, _, vf, hf) = mem.metrics.get();
                            mem.metrics.set((min_x, min_y, vf, hf));
                            mem.sync_live();
                        }
                        tx.live_only();
                    }
                    Phase::Up => {
                        if drag.data != 2.0 {
                            tx.live_only();
                            return;
                        }
                        let ui = lens(s);
                        let mem = ui.flow.entry(key.clone()).or_default();
                        if mem.panning {
                            mem.panning = false;
                        } else {
                            tx.live_only();
                        }
                    }
                }));
            wrapper.children.insert(0, ground);
            let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
            wrapper = wrapper.on_wheel_handler(WheelHandler::from_erased(move |s, ev: WheelEvent, tx| {
                let Some((min_x, min_y)) = bounds else { return false };
                let can_x = min_x < 0.0;
                let can_y = min_y < 0.0;
                if !can_x && !can_y {
                    return false;
                }
                let now = ev.time.unwrap_or_else(|| tx.clock());
                let trackpad = ev.precise && !ev.notch && !ev.touch;
                if ev.phase == GesturePhase::Ended {
                    let ui = lens(s);
                    let Some(mem) = ui.flow.get_mut(&key) else {
                        return false;
                    };
                    if ev.cancelled {
                        if mem.coasting || mem.vel != (0.0, 0.0) {
                            mem.vel = (0.0, 0.0);
                            mem.coasting = false;
                            tx.live_only();
                            return true;
                        }
                        return false;
                    }
                    if trackpad && !ev.momentum && mem.vel.0.hypot(mem.vel.1) > 40.0 && now - mem.last_wheel_at < 0.12 {
                        mem.coasting = true;
                        mem.last_coast_at = now;
                        let (_, _, vf, hf) = mem.metrics.get();
                        mem.metrics.set((min_x, min_y, vf, hf));
                        tx.wake_after(Duration::ZERO);
                        tx.live_only();
                        return true;
                    }
                    return false;
                }
                let (dx, dy) = if ev.mods.shift && ev.dx == 0.0 { (ev.dy, 0.0) } else { (ev.dx, ev.dy) };
                if (!can_x || dx == 0.0) && (!can_y || dy == 0.0) {
                    return false;
                }
                if (!can_y && dy.abs() > dx.abs()) || (!can_x && dx.abs() > dy.abs()) {
                    return false;
                }
                let ui = lens(s);
                let (old_pan, was_coasting) = ui.flow.get(&key).map_or(((0.0, 0.0), false), |mem| {
                    ((mem.pan.0.clamp(min_x, 0.0), mem.pan.1.clamp(min_y, 0.0)), mem.coasting)
                });
                // `WheelEvent` says how far the content moves, the opposite sign of `deltaX` in a browser.
                let nx = if can_x { (old_pan.0 + dx).clamp(min_x, 0.0) } else { old_pan.0 };
                let ny = if can_y { (old_pan.1 + dy).clamp(min_y, 0.0) } else { old_pan.1 };
                if (nx - old_pan.0).abs() <= 0.0001 && (ny - old_pan.1).abs() <= 0.0001 && !was_coasting {
                    return false;
                }
                let mem = ui.flow.entry(key.clone()).or_default();
                let (_, _, vf, hf) = mem.metrics.get();
                mem.metrics.set((min_x, min_y, vf, hf));
                if trackpad && !ev.momentum {
                    mem.coasting = false;
                    let dt = now - mem.last_wheel_at;
                    if ev.phase == GesturePhase::Began || dt >= 0.12 || dt <= 0.0 {
                        mem.vel = (0.0, 0.0);
                    } else {
                        let dt_f = dt.max(0.004) as f32;
                        let moved_x = nx - old_pan.0;
                        let moved_y = ny - old_pan.1;
                        let rvx = if can_x { (moved_x / dt_f).clamp(-4000.0, 4000.0) } else { 0.0 };
                        let rvy = if can_y { (moved_y / dt_f).clamp(-4000.0, 4000.0) } else { 0.0 };
                        mem.vel = (
                            (mem.vel.0 * 0.4 + rvx * 0.6).clamp(-4000.0, 4000.0),
                            (mem.vel.1 * 0.4 + rvy * 0.6).clamp(-4000.0, 4000.0),
                        );
                    }
                    mem.last_wheel_at = now;
                } else {
                    mem.coasting = false;
                    mem.vel = (0.0, 0.0);
                }
                mem.pan = (nx, ny);
                mem.sync_live();
                tx.live_only();
                true
            }));
        }

        if self.canvas && (bounds_x < 0.0 || bounds_y < 0.0) {
            let viewport_w = mem.wrapper.map_or(0.0, |r| r[2] - self.pad_x * 2.0);
            let viewport_h = mem.wrapper.map_or(0.0, |r| r[3] - self.pad_y * 2.0);
            let thumb_w = if content_w > 0.0 && viewport_w > 0.0 {
                (viewport_w / content_w * 100.0).max(MIN_SCROLLBAR_THUMB_SIZE)
            } else {
                0.0
            };
            let thumb_h = if content_h > 0.0 && viewport_h > 0.0 {
                (viewport_h / content_h * 100.0).max(MIN_SCROLLBAR_THUMB_SIZE)
            } else {
                0.0
            };
            let mut tracks = Vec::new();
            let opacity = if mem.hover { 1.0 } else { 0.0 };
            let vfrac = if bounds_y < 0.0 { thumb_h / 100.0 } else { 0.0 };
            let hfrac = if bounds_x < 0.0 { thumb_w / 100.0 } else { 0.0 };
            let flow_mem = self.ui.flow.get(&self.key);
            if let Some(m) = flow_mem {
                m.metrics.set((bounds_x, bounds_y, vfrac, hfrac));
                m.sync_live();
            }
            if bounds_y < 0.0 {
                let thumb = el()
                    .key(format!("{}-vthumb", self.key))
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_frac(vfrac)
                    .radius(3.0)
                    .fill(k.fill);
                let thumb = if let Some(m) = flow_mem { thumb.live_offset(&m.live_vthumb) } else { thumb };
                let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
                let track = el()
                    .key(format!("{}-vtrack", self.key))
                    .pin(None, Some(4.0), Some(4.0), Some(4.0))
                    .w(6.0)
                    .radius(3.0)
                    .fill(fade(k.hairline, 0.5))
                    .opacity(opacity)
                    .chain_on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
                        let ui = lens(s);
                        let mem = ui.flow.entry(key.clone()).or_default();
                        mem.vtrack_h = rect[3];
                        mem.sync_live();
                        tx.live_only();
                    }))
                    .child(thumb);
                tracks.push(track);
            }
            if bounds_x < 0.0 {
                let thumb = el()
                    .key(format!("{}-hthumb", self.key))
                    .absolute(0.0, 0.0)
                    .h_full()
                    .w_frac(hfrac)
                    .radius(3.0)
                    .fill(k.fill);
                let thumb = if let Some(m) = flow_mem { thumb.live_offset(&m.live_hthumb) } else { thumb };
                let (lens, key) = (Rc::clone(&self.ui.lens), self.key.clone());
                let track = el()
                    .key(format!("{}-htrack", self.key))
                    .pin(Some(4.0), None, Some(4.0), Some(4.0))
                    .h(6.0)
                    .radius(3.0)
                    .fill(fade(k.hairline, 0.5))
                    .opacity(opacity)
                    .chain_on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
                        let ui = lens(s);
                        let mem = ui.flow.entry(key.clone()).or_default();
                        mem.htrack_w = rect[2];
                        mem.sync_live();
                        tx.live_only();
                    }))
                    .child(thumb);
                tracks.push(track);
            }
            layer.push(
                el().absolute(0.0, 0.0).w_full().h_full().instant_changes().inert().a11y_hidden().children(tracks),
            );
        } else if let Some(m) = self.ui.flow.get(&self.key)
            && mem.wrapper.is_some()
        {
            m.metrics.set((bounds_x, bounds_y, 0.0, 0.0));
            m.sync_live();
        }

        wrapper
    }
}

fn build_children(items: Vec<Item>, next_id: &mut usize, nodes: &mut Vec<(String, FlowNode)>) -> Vec<TreeNode> {
    let mut children = Vec::new();
    for item in items {
        match item {
            Item::Node(node) => {
                let id = next_id.to_string();
                *next_id += 1;
                children.push(TreeNode::Node { id: id.clone() });
                nodes.push((id, node));
            }
            Item::Parallel(parallel) => {
                let inner = build_children(parallel.items, next_id, nodes);
                children.push(TreeNode::Parallel { children: inner, align: parallel.align });
            }
            Item::List(list) => {
                let inner = build_children(list.items, next_id, nodes);
                children.push(TreeNode::List { children: inner });
            }
        }
    }
    children
}

#[derive(Clone, Copy, Default)]
struct Measured {
    width: f32,
    height: f32,
    start: Option<f32>,
    end: Option<f32>,
    disabled: bool,
    reported: bool,
}

fn measure_nodes(nodes: &[(String, FlowNode)], mem: &FlowMemory) -> HashMap<String, Measured> {
    let mut measured = HashMap::new();
    for (id, node) in nodes {
        let m = mem.nodes.get(id).copied().unwrap_or_default();
        measured.insert(
            id.clone(),
            Measured {
                width: m.width,
                height: m.height,
                start: None,
                end: None,
                disabled: node.disabled,
                reported: mem.nodes.contains_key(id),
            },
        );
    }
    measured
}

fn build_node(node: FlowNode, id: &str, ui: &Ui, key: &str, k: &Theme) -> El {
    let FlowNode { content, disabled: _, anchors } = node;
    let custom = matches!(content, NodeContent::Custom(_));
    let node_key = match &content {
        NodeContent::Custom(c) => c.key_ref().map_or_else(|| format!("{key}-node-{id}"), str::to_owned),
        _ => format!("{key}-node-{id}"),
    };
    let mut inner = match content {
        NodeContent::Text(label) => col().child(say(label, FLOW_TEXT, k.text_default)),
        NodeContent::Styled(content) => col().child(content),
        NodeContent::Custom(content) => content,
    };
    for anchor in anchors {
        let slots: Vec<u8> = match anchor.kind {
            AnchorType::Both => vec![0, 1],
            AnchorType::Start => vec![0],
            AnchorType::End => vec![1],
        };
        let anchor_el = attach_anchor_measure(anchor.content, ui, key, id, &node_key, slots);
        inner = inner.child(anchor_el);
    }
    let mut e = if custom {
        inner
    } else {
        let base = col().px(12.0).py(8.0).radius(6.0).fill(k.base);
        ringed(base, 1.0, k.line, SHADOW_SM).child(inner)
    };
    if e.key_ref().is_none() {
        e = e.key(node_key);
    }
    let e = attach_node_measure(e, ui, key, id);
    // The canvas takes drags, but not on a node: there a drag selects text, as in Kumo.
    // `root()` enables text selection across the page for elements without pointer press/drag handlers.
    e.cursor(Cursor::Default).role("listitem")
}

fn attach_node_measure(el: El, ui: &Ui, key: &str, node_id: &str) -> El {
    let (lens, key, node_id) = (Rc::clone(&ui.lens), key.to_owned(), node_id.to_owned());
    el.chain_on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
        let ui = lens(s);
        let mem = ui.flow.entry(key.clone()).or_default();
        let mut changed = !mem.nodes.contains_key(&node_id);
        let entry = mem.nodes.entry(node_id.clone()).or_default();
        if (entry.width - rect[2]).abs() > 0.0001 || (entry.height - rect[3]).abs() > 0.0001 {
            entry.width = rect[2];
            entry.height = rect[3];
            changed = true;
        }
        if mem.node_rects.insert(node_id.clone(), rect).is_none() {
            changed = true;
        }
        if !changed {
            tx.live_only();
        }
    }))
}

fn attach_anchor_measure(el: El, ui: &Ui, key: &str, node_id: &str, node_key: &str, slots: Vec<u8>) -> El {
    let (lens, key, node_id, node_key) = (Rc::clone(&ui.lens), key.to_owned(), node_id.to_owned(), node_key.to_owned());
    el.chain_on_layout_handler(LayoutHandler::from_erased(move |_, rect, tx| {
        let (lens, key, node_id, slots) = (Rc::clone(&lens), key.clone(), node_id.clone(), slots.clone());
        tx.read_layout_erased(node_key.clone(), move |s, node_rect, tx| {
            let Some([_, node_y, _, _]) = node_rect else {
                tx.live_only();
                return;
            };
            let local_y = rect[1] + rect[3] / 2.0 - node_y;
            let ui = lens(s);
            let mem = ui.flow.entry(key).or_default();
            let mut changed = false;
            for slot in &slots {
                let slot_key = (node_id.clone(), *slot);
                let prev = mem.anchors.get(&slot_key).copied();
                if prev.is_none_or(|old| (old - local_y).abs() > 0.01) {
                    mem.anchors.insert(slot_key, local_y);
                    changed = true;
                }
            }
            if !changed {
                tx.live_only();
            }
        });
        tx.live_only();
    }))
}

enum TreeNode {
    List { children: Vec<TreeNode> },
    Parallel { children: Vec<TreeNode>, align: FlowParallelAlign },
    Node { id: String },
}

struct Layout<'a> {
    measured: &'a HashMap<String, Measured>,
    orientation: FlowOrientation,
    align: FlowAlign,
}

impl Layout<'_> {
    fn layout(
        &self,
        node: &TreeNode,
        origin_x: f32,
        origin_y: f32,
        out: &mut HashMap<String, (f32, f32)>,
    ) -> (f32, f32) {
        match node {
            TreeNode::Node { id } => {
                let m = self.measured.get(id).copied().unwrap_or_default();
                out.insert(id.clone(), (origin_x, origin_y));
                (m.width, m.height)
            }
            TreeNode::List { children } => {
                if self.orientation == FlowOrientation::Vertical {
                    if self.align == FlowAlign::Center {
                        let sizes: Vec<(f32, f32)> =
                            children.iter().map(|c| self.layout(c, 0.0, 0.0, &mut HashMap::new())).collect();
                        let column_w = sizes.iter().fold(0.0f32, |m, s| m.max(s.0));
                        let mut cursor_y = origin_y;
                        for (i, child) in children.iter().enumerate() {
                            let child_x = origin_x + (column_w - sizes[i].0) / 2.0;
                            self.layout(child, child_x, cursor_y, out);
                            cursor_y += sizes[i].1;
                            if i < children.len() - 1 {
                                cursor_y += COLUMN_GAP;
                            }
                        }
                        return (column_w, cursor_y - origin_y);
                    }
                    let mut cursor_y = origin_y;
                    let mut total_w = 0.0f32;
                    for (i, child) in children.iter().enumerate() {
                        let (w, h) = self.layout(child, origin_x, cursor_y, out);
                        cursor_y += h;
                        if i < children.len() - 1 {
                            cursor_y += COLUMN_GAP;
                        }
                        total_w = total_w.max(w);
                    }
                    return (total_w, cursor_y - origin_y);
                }
                if self.align == FlowAlign::Center {
                    let sizes: Vec<(f32, f32)> =
                        children.iter().map(|c| self.layout(c, 0.0, 0.0, &mut HashMap::new())).collect();
                    let row_h = sizes.iter().fold(0.0f32, |m, s| m.max(s.1));
                    let mut cursor_x = origin_x;
                    for (i, child) in children.iter().enumerate() {
                        let child_y = origin_y + (row_h - sizes[i].1) / 2.0;
                        self.layout(child, cursor_x, child_y, out);
                        cursor_x += sizes[i].0;
                        if i < children.len() - 1 {
                            cursor_x += COLUMN_GAP;
                        }
                    }
                    return (cursor_x - origin_x, row_h);
                }
                let mut cursor_x = origin_x;
                let mut total_h = 0.0f32;
                for (i, child) in children.iter().enumerate() {
                    let (w, h) = self.layout(child, cursor_x, origin_y, out);
                    cursor_x += w;
                    if i < children.len() - 1 {
                        cursor_x += COLUMN_GAP;
                    }
                    total_h = total_h.max(h);
                }
                (cursor_x - origin_x, total_h)
            }
            TreeNode::Parallel { children, align } => {
                if self.orientation == FlowOrientation::Vertical {
                    if *align == FlowParallelAlign::End {
                        let sizes: Vec<(f32, f32)> =
                            children.iter().map(|c| self.layout(c, 0.0, 0.0, &mut HashMap::new())).collect();
                        let max_h = sizes.iter().fold(0.0f32, |m, s| m.max(s.1));
                        let mut cursor_x = origin_x;
                        for (i, child) in children.iter().enumerate() {
                            let child_y = origin_y + max_h - sizes[i].1;
                            self.layout(child, cursor_x, child_y, out);
                            cursor_x += sizes[i].0;
                            if i < children.len() - 1 {
                                cursor_x += ROW_GAP;
                            }
                        }
                        return (cursor_x - origin_x, max_h);
                    }
                    let mut cursor_x = origin_x;
                    let mut max_h = 0.0f32;
                    for (i, child) in children.iter().enumerate() {
                        let (w, h) = self.layout(child, cursor_x, origin_y, out);
                        max_h = max_h.max(h);
                        cursor_x += w;
                        if i < children.len() - 1 {
                            cursor_x += ROW_GAP;
                        }
                    }
                    return (cursor_x - origin_x, max_h);
                }
                if *align == FlowParallelAlign::End {
                    let sizes: Vec<(f32, f32)> =
                        children.iter().map(|c| self.layout(c, 0.0, 0.0, &mut HashMap::new())).collect();
                    let max_w = sizes.iter().fold(0.0f32, |m, s| m.max(s.0));
                    let mut cursor_y = origin_y;
                    for (i, child) in children.iter().enumerate() {
                        let child_x = origin_x + max_w - sizes[i].0;
                        self.layout(child, child_x, cursor_y, out);
                        cursor_y += sizes[i].1;
                        if i < children.len() - 1 {
                            cursor_y += ROW_GAP;
                        }
                    }
                    return (max_w, cursor_y - origin_y);
                }
                let mut cursor_y = origin_y;
                let mut max_w = 0.0f32;
                for (i, child) in children.iter().enumerate() {
                    let (w, h) = self.layout(child, origin_x, cursor_y, out);
                    max_w = max_w.max(w);
                    cursor_y += h;
                    if i < children.len() - 1 {
                        cursor_y += ROW_GAP;
                    }
                }
                (max_w, cursor_y - origin_y)
            }
        }
    }
}

fn entry_ids(node: &TreeNode) -> Vec<String> {
    match node {
        TreeNode::Node { id } => vec![id.clone()],
        TreeNode::Parallel { children, .. } => children.iter().flat_map(entry_ids).collect(),
        TreeNode::List { children } => children.first().map_or_else(Vec::new, entry_ids),
    }
}

fn exit_ids(node: &TreeNode) -> Vec<String> {
    match node {
        TreeNode::Node { id } => vec![id.clone()],
        TreeNode::Parallel { children, .. } => children.iter().flat_map(exit_ids).collect(),
        TreeNode::List { children } => children.last().map_or_else(Vec::new, exit_ids),
    }
}

fn collect_edges(node: &TreeNode, edges: &mut Vec<(String, String)>) {
    match node {
        TreeNode::Node { .. } => {}
        TreeNode::Parallel { children, .. } => {
            for child in children {
                collect_edges(child, edges);
            }
        }
        TreeNode::List { children } => {
            for child in children {
                collect_edges(child, edges);
            }
            for pair in children.windows(2) {
                let current = &pair[0];
                let next = &pair[1];
                if matches!(current, TreeNode::Parallel { .. }) && matches!(next, TreeNode::Parallel { .. }) {
                    continue;
                }
                for from in exit_ids(current) {
                    for to in entry_ids(next) {
                        edges.push((from.clone(), to.clone()));
                    }
                }
            }
        }
    }
}

fn compute_diagram_rect(positions: &HashMap<String, (f32, f32)>, measured: &HashMap<String, Measured>) -> (f32, f32) {
    let mut width = 0.0f32;
    let mut height = 0.0f32;
    for (id, pos) in positions {
        let Some(node) = measured.get(id) else { continue };
        if !node.reported {
            continue;
        }
        width = width.max(pos.0 + node.width);
        height = height.max(pos.1 + node.height);
    }
    (width, height)
}

struct RoundedPath {
    points: Vec<[f32; 2]>,
    arrow: (f32, f32, f32, f32),
}

enum Cmd {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
}

const FLAT_THRESHOLD: f32 = 2.0;
const CORNER_SAMPLES: usize = 16;

fn rounded_path(x1: f32, y1: f32, x2: f32, y2: f32, orientation: FlowOrientation) -> RoundedPath {
    let mut commands = vec![Cmd::Move(x1, y1)];
    match orientation {
        FlowOrientation::Horizontal => {
            if (y2 - y1).abs() <= FLAT_THRESHOLD {
                commands.push(Cmd::Line(x2 - 8.0, y2));
            } else {
                let corner = 8.0f32.min((y2 - y1).abs() / 2.0);
                let vertical_x = x2 - 32.0;
                let horizontal_sign = if x2 > x1 { 1.0 } else { -1.0 };
                let vertical_sign = if y2 > y1 { 1.0 } else { -1.0 };
                let first_h_end = vertical_x - horizontal_sign * corner;
                let vertical_start = y1 + vertical_sign * corner;
                let vertical_end = y2 - vertical_sign * corner;
                let second_h_start = vertical_x + horizontal_sign * corner;
                let path_end_x = x2 - horizontal_sign * 8.0;
                commands.push(Cmd::Line(first_h_end, y1));
                commands.push(Cmd::Quad(vertical_x, y1, vertical_x, vertical_start));
                commands.push(Cmd::Line(vertical_x, vertical_end));
                commands.push(Cmd::Quad(vertical_x, y2, second_h_start, y2));
                commands.push(Cmd::Line(path_end_x, y2));
            }
        }
        FlowOrientation::Vertical => {
            if (x2 - x1).abs() <= FLAT_THRESHOLD {
                commands.push(Cmd::Line(x2, y2 - 8.0));
            } else {
                let corner = 8.0f32.min((x2 - x1).abs() / 2.0);
                let horizontal_y = y2 - 32.0;
                let horizontal_sign = if x2 > x1 { 1.0 } else { -1.0 };
                let vertical_sign = if y2 > y1 { 1.0 } else { -1.0 };
                let first_v_end = horizontal_y - corner;
                let horizontal_start = x1 + horizontal_sign * corner;
                let horizontal_end = x2 - horizontal_sign * corner;
                let second_v_start = horizontal_y + corner;
                let path_end_y = y2 - vertical_sign * 8.0;
                commands.push(Cmd::Line(x1, first_v_end));
                commands.push(Cmd::Quad(x1, horizontal_y, horizontal_start, horizontal_y));
                commands.push(Cmd::Line(horizontal_end, horizontal_y));
                commands.push(Cmd::Quad(x2, horizontal_y, x2, second_v_start));
                commands.push(Cmd::Line(x2, path_end_y));
            }
        }
    }
    let mut points: Vec<[f32; 2]> = Vec::new();
    for cmd in commands {
        match cmd {
            Cmd::Move(x, y) => points.push([x, y]),
            Cmd::Line(x, y) => points.push([x, y]),
            Cmd::Quad(cx, cy, ex, ey) => {
                let Some(&[sx, sy]) = points.last() else { continue };
                for i in 1..=CORNER_SAMPLES {
                    let t = i as f32 / CORNER_SAMPLES as f32;
                    let mt = 1.0 - t;
                    let x = mt * mt * sx + 2.0 * mt * t * cx + t * t * ex;
                    let y = mt * mt * sy + 2.0 * mt * t * cy + t * t * ey;
                    points.push([x, y]);
                }
            }
        }
    }
    let (arrow_x, arrow_y, arrow_dx, arrow_dy) = if points.len() >= 2 {
        let a = points[points.len() - 2];
        let b = points[points.len() - 1];
        (b[0], b[1], b[0] - a[0], b[1] - a[1])
    } else {
        (x2, y2, 1.0, 0.0)
    };
    RoundedPath { points, arrow: (arrow_x, arrow_y, arrow_dx, arrow_dy) }
}

fn arrow_points(arrow: (f32, f32, f32, f32)) -> Vec<[f32; 2]> {
    let (ax, ay, dx, dy) = arrow;
    let len = (dx * dx + dy * dy).sqrt();
    let (cos, sin) = if len > 0.0 { (dx / len, dy / len) } else { (1.0, 0.0) };
    let curves: [(f32, f32, f32, f32, f32, f32); 5] = [
        (0.0, -2.5, 0.0, -4.0, 1.5, -4.0),
        (1.5, -4.0, 3.5, -3.0, 5.8, -0.8),
        (5.8, -0.8, 6.5, 0.0, 5.8, 0.8),
        (5.8, 0.8, 3.5, 3.0, 1.5, 4.0),
        (1.5, 4.0, 0.0, 4.0, 0.0, 2.5),
    ];
    let mut points = Vec::with_capacity(curves.len() * 8 + 1);
    for (sx, sy, cx, cy, ex, ey) in curves {
        for i in 0..8 {
            let t = i as f32 / 8.0;
            let mt = 1.0 - t;
            let x = mt * mt * sx + 2.0 * mt * t * cx + t * t * ex;
            let y = mt * mt * sy + 2.0 * mt * t * cy + t * t * ey;
            points.push([ax + x * cos - y * sin, ay + x * sin + y * cos]);
        }
    }
    let last = curves[4];
    let (x, y) = (last.4, last.5);
    points.push([ax + x * cos - y * sin, ay + x * sin + y * cos]);
    points
}
