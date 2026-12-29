//! An orthographic globe with hatched land and geographic markers, drawn with Rune's shapes.

use std::cell::RefCell;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;
use std::sync::LazyLock;
use std::time::Duration;

use rune::{
    Anim, AnimExt, Color, Cursor, Curve, Easing, El, FillRule, Key, KeyEvent, LayoutHandler, LineCap, LineJoin, Shape,
    StateAccess, StrokeStyle, Transition, Tx, TxHandler, col, el,
};
use rune_headless::Lens;

use crate::Theme;
use crate::base::{SHADOW_LG, say};
use crate::chart::color::ChartPalette;
use crate::chart::geo::{circle_outline, circle_points};
use crate::type_::{XS, weight};
use crate::ui::lens;

const VIEWBOX: f64 = 640.0;
const RADIUS: f64 = 302.0;
const CENTER: f64 = 320.0;
const DEFAULT_ROTATION: [f32; 3] = [-10.0, -20.0, 0.0];
const MARKER_EDGE_FADE_DISTANCE: f32 = 24.0;
const AUTO_ROTATE_INTERVAL: f64 = 1.0 / 30.0;
const EPSILON: f64 = 1e-6;
const DELTA2: f64 = 0.25;
const COS_MIN_DISTANCE: f64 = 0.8660254037844387;

/// One geographic point drawn on the globe.
///
/// A marker is plain data; the app rebuilds the list each frame and keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::GlobeMarker;
/// # use rune::Color;
/// let marker = GlobeMarker::new("San Francisco", -122.42, 37.77)
///     .description("SFO")
///     .color(Color::srgb(0xF6821F))
///     .radius(8.0);
/// # let _ = marker;
/// ```
#[derive(Clone, Debug)]
pub struct GlobeMarker {
    /// Longitude in decimal degrees.
    pub longitude: f32,
    /// Latitude in decimal degrees.
    pub latitude: f32,
    /// Primary tooltip label.
    pub name: String,
    /// Optional secondary tooltip text.
    pub description: Option<String>,
    /// Marker fill, overriding the globe's marker colour.
    pub color: Option<Color>,
    /// Marker radius in view-box units, overriding the globe's marker radius.
    pub radius: Option<f32>,
}

impl GlobeMarker {
    /// A marker at a longitude and latitude.
    pub fn new(name: impl Into<String>, longitude: f32, latitude: f32) -> GlobeMarker {
        GlobeMarker { longitude, latitude, name: name.into(), description: None, color: None, radius: None }
    }

    /// The secondary line in the tooltip.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The marker fill, overriding the globe's marker colour.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The marker radius in view-box units, overriding the globe's marker radius.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    fn detail(&self) -> String {
        self.description.clone().unwrap_or_else(|| format!("{:.2}, {:.2}", self.latitude, self.longitude))
    }
}

#[derive(Clone, Debug)]
struct GlobeTooltip {
    name: String,
    detail: String,
    x: f32,
    y: f32,
}

#[derive(Clone, Copy, Debug)]
struct GlobeDrag {
    start_rotation: [f32; 3],
    start_x: f32,
    start_y: f32,
}

/// What a [`GlobeMap`] remembers between frames: its rotation, tooltip and drag.
///
/// The app keeps `GlobeState` in its own state and calls `poll` from its poll hook so auto-rotation runs.
///
/// ```
/// # use kumo_rune::{GlobeMap, GlobeState, Theme};
/// struct App { globe: GlobeState }
/// let app = App { globe: GlobeState::new([-10.0, -20.0, 0.0]) };
/// # fn poll(s: &mut App, clock: f64, tx: &mut rune::Tx) -> bool { s.globe.poll(clock, tx) }
/// # let _ = poll;
/// let _ = GlobeMap::new(&app.globe, |s: &mut App| &mut s.globe).build(Theme::light());
/// ```
#[derive(Clone, Debug)]
pub struct GlobeState {
    rotation: [f32; 3],
    tooltip: Option<GlobeTooltip>,
    drag: Option<GlobeDrag>,
    focused: bool,
    focused_marker: Option<usize>,
    auto_rotate: bool,
    auto_speed: f32,
    reduced_motion: bool,
    last_time: Option<f64>,
    content_size: [f32; 2],
}

impl Default for GlobeState {
    fn default() -> Self {
        GlobeState::new(DEFAULT_ROTATION)
    }
}

impl GlobeState {
    /// A globe at an initial `[longitude, latitude, roll]` rotation.
    pub fn new(default_rotation: [f32; 3]) -> GlobeState {
        GlobeState {
            rotation: normalize_rotation(default_rotation),
            tooltip: None,
            drag: None,
            focused: false,
            focused_marker: None,
            auto_rotate: false,
            auto_speed: 4.0,
            reduced_motion: false,
            last_time: None,
            content_size: [0.0, 0.0],
        }
    }

    /// Call this from the app's poll hook. It advances the rotation and returns whether the view changed.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        if !self.auto_rotate || self.reduced_motion || !tx.window_visible() || self.drag.is_some() || self.focused {
            self.last_time = None;
            return false;
        }
        let mut changed = false;
        match self.last_time {
            None => self.last_time = Some(clock),
            Some(previous) if clock - previous >= AUTO_ROTATE_INTERVAL - 1e-9 => {
                let delta = ((clock - previous) as f32).min(0.1);
                self.rotation[0] += self.auto_speed * delta;
                self.last_time = Some(clock);
                changed = true;
                tx.animated();
            }
            Some(_) => {}
        }
        let due = self.last_time.unwrap_or(clock) + AUTO_ROTATE_INTERVAL;
        tx.wake_at(due.max(clock + 0.001));
        changed
    }
}

type MarkerClick = Rc<dyn Fn(StateAccess<'_>, &GlobeMarker)>;
type RotationChange = Rc<dyn Fn(StateAccess<'_>, [f32; 3])>;

/// An orthographic globe with hatched land and geographic markers.
///
/// The app keeps `GlobeState` between frames and calls its `poll` from the app's poll hook.
///
/// ```
/// # use kumo_rune::{GlobeMap, GlobeMarker, GlobeState, Theme};
/// struct App { globe: GlobeState, picked: Option<String> }
/// let app = App { globe: GlobeState::default(), picked: None };
/// let k = Theme::light();
/// let globe = GlobeMap::new(&app.globe, |s: &mut App| &mut s.globe)
///     .markers([GlobeMarker::new("San Francisco", -122.42, 37.77).description("SFO")])
///     .show_graticule(true)
///     .on_marker_click(|s: &mut App, marker| s.picked = Some(marker.name.clone()));
/// # let _ = globe.build(k);
/// ```
pub struct GlobeMap<'a> {
    state: &'a GlobeState,
    access: Lens<GlobeState>,
    land_color: Option<Color>,
    land_hatch_spacing: f32,
    ocean_color: Option<Color>,
    markers: Vec<GlobeMarker>,
    marker_color: Option<Color>,
    marker_radius: f32,
    on_marker_click: Option<MarkerClick>,
    draggable: bool,
    auto_rotate: bool,
    auto_rotate_speed: f32,
    show_graticule: bool,
    show_tooltip: bool,
    on_user_rotation_change: Option<RotationChange>,
    aria_label: String,
    height: Option<f32>,
    is_dark_mode: Option<bool>,
    reduced_motion: bool,
}

impl<'a> GlobeMap<'a> {
    /// `access` reaches the [`GlobeState`] in your state.
    pub fn new<S: 'static>(
        state: &'a GlobeState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut GlobeState + 'static,
    ) -> GlobeMap<'a> {
        GlobeMap {
            state,
            access: lens(access),
            land_color: None,
            land_hatch_spacing: 10.0,
            ocean_color: None,
            markers: Vec::new(),
            marker_color: None,
            marker_radius: 7.0,
            on_marker_click: None,
            draggable: true,
            auto_rotate: false,
            auto_rotate_speed: 4.0,
            show_graticule: false,
            show_tooltip: true,
            on_user_rotation_change: None,
            aria_label: "Interactive globe map".to_owned(),
            height: None,
            is_dark_mode: None,
            reduced_motion: false,
        }
    }

    /// The points drawn above the land.
    pub fn markers(mut self, markers: impl IntoIterator<Item = GlobeMarker>) -> Self {
        self.markers.extend(markers);
        self
    }

    /// Stroke colour for the hatched land.
    pub fn land_color(mut self, color: Color) -> Self {
        self.land_color = Some(color);
        self
    }

    /// Spacing between land hatch lines in view-box units.
    pub fn land_hatch_spacing(mut self, spacing: f32) -> Self {
        self.land_hatch_spacing = spacing;
        self
    }

    /// Fill behind the land and graticule.
    pub fn ocean_color(mut self, color: Color) -> Self {
        self.ocean_color = Some(color);
        self
    }

    /// Default marker fill.
    pub fn marker_color(mut self, color: Color) -> Self {
        self.marker_color = Some(color);
        self
    }

    /// Default marker radius in view-box units.
    pub fn marker_radius(mut self, radius: f32) -> Self {
        self.marker_radius = radius;
        self
    }

    /// Called when a visible marker is clicked.
    pub fn on_marker_click<S: 'static>(mut self, f: impl Fn(&mut S, &GlobeMarker) + 'static) -> Self {
        self.on_marker_click = Some(Rc::new(move |s, marker| f(s.downcast::<S>(), marker)));
        self
    }

    /// Allows pointer dragging to rotate the globe.
    pub fn draggable(mut self, on: bool) -> Self {
        self.draggable = on;
        self
    }

    /// Continuously rotates the globe horizontally.
    pub fn auto_rotate(mut self, on: bool) -> Self {
        self.auto_rotate = on;
        self
    }

    /// Horizontal auto-rotation speed in degrees per second.
    pub fn auto_rotate_speed(mut self, speed: f32) -> Self {
        self.auto_rotate_speed = speed;
        self
    }

    /// Draws latitude and longitude guides.
    pub fn show_graticule(mut self, on: bool) -> Self {
        self.show_graticule = on;
        self
    }

    /// Shows the marker tooltip.
    pub fn show_tooltip(mut self, on: bool) -> Self {
        self.show_tooltip = on;
        self
    }

    /// Called after pointer or keyboard interaction changes the rotation.
    pub fn on_user_rotation_change<S: 'static>(mut self, f: impl Fn(&mut S, [f32; 3]) + 'static) -> Self {
        self.on_user_rotation_change = Some(Rc::new(move |s, rotation| f(s.downcast::<S>(), rotation)));
        self
    }

    /// The accessible label of the globe.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// A fixed height instead of the square aspect ratio.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Uses the chart palette for the other colour scheme.
    pub fn is_dark_mode(mut self, dark: bool) -> Self {
        self.is_dark_mode = Some(dark);
        self
    }

    /// Stops auto-rotation when the user prefers reduced motion.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced_motion = on;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let palette_theme = match self.is_dark_mode {
            Some(dark) if dark != k.dark => Theme::of(dark),
            Some(_) | None => k,
        };
        let palette = ChartPalette::map_colors(palette_theme);
        let land = self.land_color.unwrap_or(palette.area);
        let marker_fill = self.marker_color.unwrap_or(palette.bubble);
        let ocean = self.ocean_color.unwrap_or(k.base);
        let hatch_spacing = finite(self.land_hatch_spacing, 10.0).max(3.0);
        let safe_radius = finite(self.marker_radius, 7.0).max(0.0);
        let speed = finite(self.auto_rotate_speed, 4.0).clamp(-60.0, 60.0);
        let markers: Rc<[GlobeMarker]> = self.markers.into();
        let rotation = normalize_rotation(self.state.rotation);
        let projection = Orthographic::new(rotation);
        let center = projection.invert(CENTER, CENTER);
        let show_tooltip = self.show_tooltip;
        let show_graticule = self.show_graticule;
        let draggable = self.draggable;
        let notify = self.on_user_rotation_change;
        let click = self.on_marker_click;

        let mut e = el().w_full();
        e = match self.height {
            Some(height) => e.h(height),
            None => e.aspect_ratio(1.0),
        };
        if draggable {
            e = e.focusable(true).no_focus_ring().cursor(if self.state.drag.is_some() {
                Cursor::Grabbing
            } else {
                Cursor::Grab
            });
        }
        e = e.role("group").label(self.aria_label.clone()).justify_center().items_center();
        // Only the markers fade; everything else lands at once.
        let mut content =
            el().w_full().h_full().aspect_fit(1.0).clip_rounded(0.0).instant_changes().instant_entrances();
        let layout_access = Rc::clone(&self.access);
        content = content.on_layout_handler(LayoutHandler::from_erased(move |mut s, rect, tx| {
            let state = layout_access(s.reborrow());
            let size = [rect[2], rect[3]];
            if state.content_size != size {
                state.content_size = size;
            }
            tx.live_only();
        }));
        if draggable {
            e = e.description("Use the arrow keys to rotate the globe.");
        }

        let (auto_rotate, reduced_motion) = (self.auto_rotate, self.reduced_motion);
        let mount_access = Rc::clone(&self.access);
        let unmount_access = Rc::clone(&self.access);
        let lifecycle = el()
            .key("kumo-globe-lifecycle")
            .absolute(0.0, 0.0)
            .size(0.0, 0.0)
            .inert()
            .a11y_hidden()
            .on_mount_handler(TxHandler::from_erased(move |mut s, tx| {
                let state = mount_access(s.reborrow());
                state.auto_rotate = auto_rotate;
                state.auto_speed = speed;
                state.reduced_motion = reduced_motion;
                state.last_time = if auto_rotate && !reduced_motion { Some(tx.clock()) } else { None };
                if auto_rotate && !reduced_motion {
                    tx.wake_after(Duration::from_secs_f64(AUTO_ROTATE_INTERVAL));
                }
                tx.live_only();
            }))
            .on_unmount_handler(TxHandler::from_erased(move |mut s, tx| {
                let state = unmount_access(s.reborrow());
                state.auto_rotate = false;
                state.last_time = None;
                state.drag = None;
                state.focused = false;
                tx.live_only();
            }));
        e = e.child(lifecycle);

        // The globe's own shapes.
        let shape_rotation = rotation;
        let ocean_on = ocean.a > 0.0005;
        let line_color = k.line;
        content = content.shape_with(move |[w, h], _scale| {
            build_globe_shape(w, h, shape_rotation, line_color, ocean, ocean_on, land, hatch_spacing, show_graticule)
        });

        // Each marker composites as a group, as an SVG circle with opacity does, and fades towards the horizon.
        for (index, marker) in markers.iter().enumerate() {
            if !marker_visible(center, marker) {
                continue;
            }
            let pos = projection.project(marker.longitude as f64, marker.latitude as f64);
            let radius = marker_radius(marker, safe_radius);
            let fill = marker.color.unwrap_or(marker_fill);
            let base = k.base;
            let disc = el().absolute(0.0, 0.0).w_full().h_full().instant_changes().shape_with(move |[w, h], _| {
                let (scale, ox, oy) = viewbox_transform(w, h);
                let (cx, cy) = (ox + pos[0] as f32 * scale, oy + pos[1] as f32 * scale);
                let circle = circle_points(cx, cy, radius * scale, 128);
                let outline = circle_outline(cx, cy, radius * scale, 2.0 * scale);
                Shape::new().fill(circle, fill).fill_path_with(&outline, FillRule::EvenOdd, base)
            });
            let overlay = el()
                .key(format!("globe-marker-{index}"))
                .transition(Transition::none())
                .animated_changes()
                .frame_motion(Anim::INSTANT)
                .opacity_motion(
                    Curve::tween_proportional(0.1, Easing::cubic(0.4, 0.0, 0.2, 1.0)).preserve_reduced_easing(),
                )
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .inert()
                .a11y_hidden()
                .opacity(edge_opacity(pos))
                .child(disc);
            content = content.child(overlay);
        }

        if let Some(click) = click.clone() {
            for (index, marker) in markers.iter().enumerate() {
                if !marker_visible(center, marker) {
                    continue;
                }
                let pos = projection.project(marker.longitude as f64, marker.latitude as f64);
                let radius = f64::from(marker_radius(marker, safe_radius)) + 1.0;
                let left = ((pos[0] - radius) / VIEWBOX) as f32;
                let top = ((pos[1] - radius) / VIEWBOX) as f32;
                let size = (radius * 2.0 / VIEWBOX) as f32;
                let press_markers = Rc::clone(&markers);
                let press_click = Rc::clone(&click);
                let press = TxHandler::from_erased(move |mut s, _| {
                    if let Some(marker) = press_markers.get(index) {
                        press_click(s.reborrow(), marker);
                    }
                });
                let focus_access = Rc::clone(&self.access);
                let focus_markers = Rc::clone(&markers);
                let focus = rune::BoolHandler::from_erased(move |mut s, inside, _| {
                    let state = focus_access(s.reborrow());
                    if !inside {
                        if state.focused_marker == Some(index) {
                            state.focused_marker = None;
                        }
                        state.tooltip = None;
                        return;
                    }
                    state.focused_marker = Some(index);
                    if !show_tooltip {
                        return;
                    }
                    let Some(marker) = focus_markers.get(index) else { return };
                    let projection = Orthographic::new(state.rotation);
                    let pos = projection.project(marker.longitude as f64, marker.latitude as f64);
                    let scale = state.content_size[0] / VIEWBOX as f32;
                    let radius = marker_radius(marker, safe_radius);
                    state.tooltip = Some(GlobeTooltip {
                        name: marker.name.clone(),
                        detail: marker.detail(),
                        x: pos[0] as f32 * scale,
                        y: (pos[1] as f32 - radius) * scale,
                    });
                });
                let child = el()
                    .absolute_frac(left, top)
                    .w_frac(size)
                    .h_frac(size)
                    .focusable(true)
                    .no_focus_ring()
                    .role("button")
                    .label(format!("{}: {}", marker.name, marker.detail()))
                    .on_press(press)
                    .press_on_return()
                    .on_focus_change_handler(focus);
                content = content.child(child);
            }
        } else if !markers.is_empty() {
            let mut list = col()
                .absolute(-2.0, -2.0)
                .size(1.0, 1.0)
                .clip_rounded(0.0)
                .role("list")
                .label(format!("{} locations", self.aria_label));
            for marker in markers.iter() {
                let item = el().role("listitem").child(say(
                    format!("{}: {}", marker.name, marker.detail()),
                    XS,
                    k.text_default,
                ));
                list = list.child(item);
            }
            content = content.child(list);
        }

        // Pointer, keyboard and hover handlers.
        let move_access = Rc::clone(&self.access);
        let move_markers = Rc::clone(&markers);
        e = e.on_pointer_move_local_handler(rune::PointerHandler::from_erased(move |mut s, ev, tx| {
            let state = move_access(s.reborrow());
            if state.drag.is_some() || !show_tooltip {
                tx.live_only();
                return;
            }
            let (scale, ox, oy) = viewbox_transform(ev.w, ev.h);
            if scale <= 0.0 {
                tx.live_only();
                return;
            }
            let point = [(ev.x - ox) / scale, (ev.y - oy) / scale];
            let projection = Orthographic::new(state.rotation);
            let center = projection.invert(CENTER, CENTER);
            let hit = marker_at(&move_markers, &projection, center, point, safe_radius);
            match hit.and_then(|index| move_markers.get(index)) {
                Some(marker) => {
                    state.tooltip = Some(GlobeTooltip {
                        name: marker.name.clone(),
                        detail: marker.detail(),
                        x: ev.x - ox,
                        y: ev.y - oy,
                    });
                }
                None => {
                    if state.tooltip.take().is_none() {
                        tx.live_only();
                    }
                }
            }
        }));

        let leave_access = Rc::clone(&self.access);
        e = e.on_hover_change_handler(rune::BoolHandler::from_erased(move |mut s, inside, tx| {
            if inside {
                tx.live_only();
                return;
            }
            let state = leave_access(s.reborrow());
            if state.drag.is_some() || state.tooltip.take().is_none() {
                tx.live_only();
            }
        }));

        if draggable {
            let drag_access = Rc::clone(&self.access);
            let drag_markers = Rc::clone(&markers);
            let drag_notify = notify.clone();
            let drag_click = click.clone();
            e = e.touch_drags_at_once().on_drag_handler(rune::DragHandler::from_erased(move |mut s, drag, tx| {
                let state = drag_access(s.reborrow());
                match drag.phase {
                    rune::Phase::Down => {
                        if drag_click.is_some() {
                            let projection = Orthographic::new(state.rotation);
                            let (scale, ox, oy) = viewbox_transform(drag.w, drag.h);
                            if scale > 0.0 {
                                let center = projection.invert(CENTER, CENTER);
                                let point = [(drag.x - ox) / scale, (drag.y - oy) / scale];
                                if marker_at(&drag_markers, &projection, center, point, safe_radius).is_some() {
                                    tx.live_only();
                                    return;
                                }
                            }
                        }
                        state.drag = Some(GlobeDrag {
                            start_rotation: state.rotation,
                            start_x: drag.start_x,
                            start_y: drag.start_y,
                        });
                        state.tooltip = None;
                    }
                    rune::Phase::Move => {
                        let Some(current) = state.drag else {
                            tx.live_only();
                            return;
                        };
                        let delta_x = drag.x - current.start_x;
                        let delta_y = drag.y - current.start_y;
                        let next = [
                            current.start_rotation[0] + delta_x * 0.3,
                            (current.start_rotation[1] - delta_y * 0.3).clamp(-90.0, 90.0),
                            current.start_rotation[2],
                        ];
                        if next != state.rotation {
                            state.rotation = next;
                            tx.animated();
                            if let Some(f) = &drag_notify {
                                f(s, next);
                            }
                        } else {
                            tx.live_only();
                        }
                    }
                    rune::Phase::Up => {
                        let was_dragging = state.drag.take().is_some();
                        if was_dragging && state.auto_rotate && !state.reduced_motion && !state.focused {
                            state.last_time = Some(tx.clock());
                            tx.wake_after(Duration::from_secs_f64(AUTO_ROTATE_INTERVAL));
                        }
                        let mut tip_changed = false;
                        if show_tooltip {
                            let projection = Orthographic::new(state.rotation);
                            let (scale, ox, oy) = viewbox_transform(drag.w, drag.h);
                            if scale > 0.0 {
                                let center = projection.invert(CENTER, CENTER);
                                let point = [(drag.x - ox) / scale, (drag.y - oy) / scale];
                                if let Some(marker) = marker_at(&drag_markers, &projection, center, point, safe_radius)
                                    .and_then(|index| drag_markers.get(index))
                                {
                                    state.tooltip = Some(GlobeTooltip {
                                        name: marker.name.clone(),
                                        detail: marker.detail(),
                                        x: drag.x - ox,
                                        y: drag.y - oy,
                                    });
                                    tip_changed = true;
                                }
                            }
                        }
                        if !was_dragging && !tip_changed {
                            tx.live_only();
                        }
                    }
                }
            }));
        }

        let key_access = Rc::clone(&self.access);
        let key_notify = notify.clone();
        e = e.on_key_handler(rune::KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
            if !draggable || key_access(s.reborrow()).focused_marker.is_some() {
                return false;
            }
            let [longitude, latitude, roll] = key_access(s.reborrow()).rotation;
            let next = match ev.key {
                Key::Left => [longitude - 10.0, latitude, roll],
                Key::Right => [longitude + 10.0, latitude, roll],
                Key::Up => [longitude, (latitude + 10.0).min(90.0), roll],
                Key::Down => [longitude, (latitude - 10.0).max(-90.0), roll],
                _ => return false,
            };
            if next[0] == longitude && next[1] == latitude {
                return false;
            }
            {
                let state = key_access(s.reborrow());
                state.rotation = next;
                tx.animated();
            }
            if let Some(f) = &key_notify {
                f(s, next);
            }
            tx.wake_after(Duration::from_secs_f64(AUTO_ROTATE_INTERVAL));
            true
        }));

        let focus_access = Rc::clone(&self.access);
        e = e.on_focus_within_change_handler(rune::BoolHandler::from_erased(move |mut s, inside, tx| {
            let state = focus_access(s.reborrow());
            state.focused = inside;
            if !inside && state.auto_rotate && !state.reduced_motion && state.drag.is_none() {
                state.last_time = Some(tx.clock());
                tx.wake_after(Duration::from_secs_f64(AUTO_ROTATE_INTERVAL));
            }
            tx.live_only();
        }));
        // The tooltip.
        if let Some(tip) = &self.state.tooltip {
            let name_style = weight(XS, 700.0);
            let detail_style = XS;
            let name_w = rune::text::measure(&tip.name, &[], name_style, None).0;
            let detail_w = rune::text::measure(&tip.detail, &[], detail_style, None).0;
            let width = name_w.max(detail_w) + 16.0 + 2.0;
            let height = 16.0 + 16.0 + 2.0 + 12.0 + 2.0;
            let mut panel = col()
                .absolute(tip.x - width / 2.0, tip.y - 8.0 - height)
                .radius(8.0)
                .fill(k.base)
                .border(1.0, k.line)
                .border_layout()
                .px(8.0)
                .py(6.0)
                .gap(2.0)
                .inert()
                .role("tooltip")
                .child(say(tip.name.clone(), name_style, k.text_default))
                .child(say(tip.detail.clone(), detail_style, k.text_subtle));
            for shadow in SHADOW_LG {
                panel = panel.box_shadow(*shadow);
            }
            content = content.child(panel);
        }
        // Chrome outlines a focused svg after a press too, with a nearly square outer corner and a rounder inner one.
        let ring = |radius: f32| {
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(radius)
                .focus_ring(1.0, -1.0, crate::display::browser_focus(k))
                .focus_ring_always()
                .inert()
                .a11y_hidden()
        };
        e = e.child(content).child(ring(0.5)).child(ring(2.75).focus_ring_radius(2.75));
        e
    }
}

fn finite(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

fn marker_radius(marker: &GlobeMarker, fallback: f32) -> f32 {
    marker.radius.map_or(fallback, |r| finite(r, fallback).max(0.0))
}

fn edge_opacity(pos: [f64; 2]) -> f32 {
    let distance = ((pos[0] - CENTER).powi(2) + (pos[1] - CENTER).powi(2)).sqrt();
    ((RADIUS - distance) / MARKER_EDGE_FADE_DISTANCE as f64).clamp(0.0, 1.0) as f32
}

fn marker_at(
    markers: &[GlobeMarker],
    projection: &Orthographic,
    center: [f64; 2],
    point: [f32; 2],
    fallback_radius: f32,
) -> Option<usize> {
    markers.iter().enumerate().rev().find_map(|(index, marker)| {
        if !marker_visible(center, marker) {
            return None;
        }
        let pos = projection.project(marker.longitude as f64, marker.latitude as f64);
        let radius = f64::from(marker_radius(marker, fallback_radius)) + 1.0;
        let dx = f64::from(point[0]) - pos[0];
        let dy = f64::from(point[1]) - pos[1];
        (dx * dx + dy * dy <= radius * radius).then_some(index)
    })
}

fn normalize_rotation(rotation: [f32; 3]) -> [f32; 3] {
    [finite(rotation[0], -10.0), finite(rotation[1], -20.0).clamp(-90.0, 90.0), finite(rotation[2], 0.0)]
}

fn viewbox_transform(w: f32, h: f32) -> (f32, f32, f32) {
    let scale = w.min(h) / VIEWBOX as f32;
    let ox = (w - VIEWBOX as f32 * scale) / 2.0;
    let oy = (h - VIEWBOX as f32 * scale) / 2.0;
    (scale, ox, oy)
}

fn round_round() -> StrokeStyle {
    StrokeStyle::new().with_cap(LineCap::Round).with_join(LineJoin::Round)
}

fn butt_miter() -> StrokeStyle {
    StrokeStyle::new().with_cap(LineCap::Butt).with_join(LineJoin::Miter)
}

const GLOBE_CACHE_CAP: usize = 8;

type GlobeGeometryKey = ([u32; 3], u32, u32, u32, bool);

struct GlobeGeometry {
    scale: f32,
    sphere: Vec<[f32; 2]>,
    graticule: Vec<Vec<[f32; 2]>>,
    hatch: Vec<Vec<[f32; 2]>>,
}

thread_local! {
    static GLOBE_CACHE: RefCell<Vec<(GlobeGeometryKey, Rc<GlobeGeometry>)>> = const { RefCell::new(Vec::new()) };
}

fn canonical_bits(x: f32) -> u32 {
    if x == 0.0 { 0.0_f32.to_bits() } else { x.to_bits() }
}

fn globe_geometry(w: f32, h: f32, rotation: [f32; 3], hatch_spacing: f32, show_graticule: bool) -> Rc<GlobeGeometry> {
    let key = (
        [canonical_bits(rotation[0]), canonical_bits(rotation[1]), canonical_bits(rotation[2])],
        canonical_bits(w),
        canonical_bits(h),
        canonical_bits(hatch_spacing),
        show_graticule,
    );
    if let Some(cached) = GLOBE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let index = cache.iter().position(|(k, _)| *k == key)?;
        let entry = cache.remove(index);
        let geometry = Rc::clone(&entry.1);
        cache.push(entry);
        Some(geometry)
    }) {
        return cached;
    }

    let (scale, ox, oy) = viewbox_transform(w, h);
    let projection = Orthographic::new(rotation);
    let at = |p: [f64; 2]| [ox + p[0] as f32 * scale, oy + p[1] as f32 * scale];
    let sphere_raw = sphere_ring(&projection);
    let sphere: Vec<[f32; 2]> = sphere_raw.into_iter().map(|p| at(round_point(p))).collect();

    let mut graticule = Vec::new();
    let mut resampled = Vec::new();
    if show_graticule {
        let lines = graticule_lines();
        graticule.reserve(lines.len());
        for line in lines {
            for subpath in clip_circle_line(&projection, line) {
                resampled.clear();
                resample_into(&projection, &subpath, false, &mut resampled);
                if resampled.len() < 2 {
                    continue;
                }
                let points: Vec<[f32; 2]> = resampled.iter().map(|&p| at(round_point(p))).collect();
                graticule.push(points);
            }
        }
    }

    let mut hatch = Vec::new();
    let mut current = Vec::with_capacity(64);
    let mut clipped = Vec::with_capacity(64);
    for_each_land_hatch_run(&projection, hatch_spacing, &mut current, |run| {
        clipped.clear();
        clip_polyline_circle_into(run, CENTER, CENTER, RADIUS, &mut clipped);
        if clipped.len() >= 2 {
            hatch.push(clipped.iter().map(|&p| at(p)).collect());
        }
    });

    let geometry = Rc::new(GlobeGeometry { scale, sphere, graticule, hatch });
    GLOBE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= GLOBE_CACHE_CAP {
            cache.remove(0);
        }
        cache.push((key, Rc::clone(&geometry)));
    });
    geometry
}

#[allow(clippy::too_many_arguments)]
fn build_globe_shape(
    w: f32,
    h: f32,
    rotation: [f32; 3],
    line_color: Color,
    ocean: Color,
    ocean_on: bool,
    land: Color,
    hatch_spacing: f32,
    show_graticule: bool,
) -> Shape {
    let geometry = globe_geometry(w, h, rotation, hatch_spacing, show_graticule);
    let scale = geometry.scale;
    let butt = butt_miter();
    let round = round_round();
    let mut shape = Shape::new();
    if ocean_on && geometry.sphere.len() >= 3 {
        shape = shape.fill(geometry.sphere.clone(), ocean);
    }
    shape = shape.stroke_styled(geometry.sphere.clone(), true, 1.5 * scale, butt.clone(), line_color);
    for points in &geometry.graticule {
        shape = shape.stroke_styled(points.clone(), false, 0.75 * scale, butt.clone(), line_color);
    }
    for points in &geometry.hatch {
        shape = shape.stroke_styled(points.clone(), false, 1.25 * scale, round.clone(), land);
    }
    shape = shape.stroke_styled(geometry.sphere.clone(), true, 2.0 * scale, butt, line_color);
    shape
}

fn round_point(p: [f64; 2]) -> [f64; 2] {
    [js_round(p[0] * 1000.0) / 1000.0, js_round(p[1] * 1000.0) / 1000.0]
}

fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

fn asin_clamped(x: f64) -> f64 {
    if x > 1.0 {
        FRAC_PI_2
    } else if x < -1.0 {
        -FRAC_PI_2
    } else {
        x.asin()
    }
}

#[derive(Clone, Copy)]
enum RotationMode {
    Identity,
    Lambda,
    PhiGamma,
    Both,
}

#[derive(Clone, Copy)]
struct Orthographic {
    dl: f64,
    cos_dp: f64,
    sin_dp: f64,
    cos_dg: f64,
    sin_dg: f64,
    mode: RotationMode,
}

impl Orthographic {
    fn new(rotation: [f32; 3]) -> Orthographic {
        let dl = (rotation[0] as f64 % 360.0) * PI / 180.0;
        let dp = (rotation[1] as f64 % 360.0) * PI / 180.0;
        let dg = (rotation[2] as f64 % 360.0) * PI / 180.0;
        let mode = match (dl != 0.0, dp != 0.0 || dg != 0.0) {
            (true, true) => RotationMode::Both,
            (true, false) => RotationMode::Lambda,
            (false, true) => RotationMode::PhiGamma,
            (false, false) => RotationMode::Identity,
        };
        Orthographic { dl, cos_dp: dp.cos(), sin_dp: dp.sin(), cos_dg: dg.cos(), sin_dg: dg.sin(), mode }
    }

    fn rotate_forward(&self, lambda: f64, phi: f64) -> [f64; 2] {
        match self.mode {
            RotationMode::Identity => normalize_lambda(lambda, phi),
            RotationMode::Lambda => lambda_rotate(lambda, phi, self.dl),
            RotationMode::PhiGamma => self.phi_gamma_forward(lambda, phi),
            RotationMode::Both => {
                let p = lambda_rotate(lambda, phi, self.dl);
                self.phi_gamma_forward(p[0], p[1])
            }
        }
    }

    fn rotate_invert(&self, lambda: f64, phi: f64) -> [f64; 2] {
        match self.mode {
            RotationMode::Identity => normalize_lambda(lambda, phi),
            RotationMode::Lambda => lambda_rotate(lambda, phi, -self.dl),
            RotationMode::PhiGamma => self.phi_gamma_invert(lambda, phi),
            RotationMode::Both => {
                let p = self.phi_gamma_invert(lambda, phi);
                lambda_rotate(p[0], p[1], -self.dl)
            }
        }
    }

    fn phi_gamma_forward(&self, lambda: f64, phi: f64) -> [f64; 2] {
        let cos_phi = phi.cos();
        let (x, y, z) = (lambda.cos() * cos_phi, lambda.sin() * cos_phi, phi.sin());
        let k = z * self.cos_dp + x * self.sin_dp;
        [
            (y * self.cos_dg - k * self.sin_dg).atan2(x * self.cos_dp - z * self.sin_dp),
            asin_clamped(k * self.cos_dg + y * self.sin_dg),
        ]
    }

    fn phi_gamma_invert(&self, lambda: f64, phi: f64) -> [f64; 2] {
        let cos_phi = phi.cos();
        let (x, y, z) = (lambda.cos() * cos_phi, lambda.sin() * cos_phi, phi.sin());
        let k = z * self.cos_dg - y * self.sin_dg;
        [
            (y * self.cos_dg + z * self.sin_dg).atan2(x * self.cos_dp + k * self.sin_dp),
            asin_clamped(k * self.cos_dp - x * self.sin_dp),
        ]
    }

    fn project_rotated(&self, lambda: f64, phi: f64) -> [f64; 2] {
        let x = phi.cos() * lambda.sin();
        let y = phi.sin();
        [CENTER + RADIUS * x, CENTER - RADIUS * y]
    }

    fn project(&self, longitude: f64, latitude: f64) -> [f64; 2] {
        let rotated = self.rotate_forward(longitude.to_radians(), latitude.to_radians());
        self.project_rotated(rotated[0], rotated[1])
    }

    fn invert(&self, px: f64, py: f64) -> [f64; 2] {
        let x = (px - CENTER) / RADIUS;
        let y = (CENTER - py) / RADIUS;
        let z = (x * x + y * y).sqrt();
        let c = asin_clamped(z);
        let sc = c.sin();
        let cc = c.cos();
        let lambda = (x * sc).atan2(z * cc);
        let phi = asin_clamped(if z != 0.0 { y * sc / z } else { 0.0 });
        let unrotated = self.rotate_invert(lambda, phi);
        [unrotated[0] * 180.0 / PI, unrotated[1] * 180.0 / PI]
    }
}

fn normalize_lambda(lambda: f64, phi: f64) -> [f64; 2] {
    let lambda = if lambda.abs() > PI { lambda - js_round(lambda / TAU) * TAU } else { lambda };
    [lambda, phi]
}

fn lambda_rotate(lambda: f64, phi: f64, delta: f64) -> [f64; 2] {
    let lambda = lambda + delta;
    let lambda = if lambda.abs() > PI { lambda - js_round(lambda / TAU) * TAU } else { lambda };
    [lambda, phi]
}

fn cartesian(point: [f64; 2]) -> [f64; 3] {
    let cos_phi = point[1].cos();
    [cos_phi * point[0].cos(), cos_phi * point[0].sin(), point[1].sin()]
}

fn spherical(point: [f64; 3]) -> [f64; 2] {
    [point[1].atan2(point[0]), asin_clamped(point[2])]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

const CR: f64 = 6.123233995736766e-17;

fn point_visible(lambda: f64, phi: f64) -> bool {
    lambda.cos() * phi.cos() > CR
}

fn point_equal(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < EPSILON && (a[1] - b[1]).abs() < EPSILON
}

fn intersect_circle(a: [f64; 2], b: [f64; 2]) -> Option<[f64; 2]> {
    let pa = cartesian(a);
    let pb = cartesian(b);
    let n1 = [1.0, 0.0, 0.0];
    let n2 = cross(pa, pb);
    let n2n2 = dot(n2, n2);
    let n1n2 = n2[0];
    let determinant = n2n2 - n1n2 * n1n2;
    if determinant == 0.0 {
        return Some(a);
    }
    let c1 = CR * n2n2 / determinant;
    let c2 = -CR * n1n2 / determinant;
    let n1xn2 = cross(n1, n2);
    let point_a = add(scale(n1, c1), scale(n2, c2));
    let u = n1xn2;
    let w = dot(point_a, u);
    let uu = dot(u, u);
    let t2 = w * w - uu * (dot(point_a, point_a) - 1.0);
    if t2 < 0.0 {
        return None;
    }
    let t = t2.sqrt();
    let q = add(scale(u, (-w - t) / uu), point_a);
    Some(spherical(q))
}

fn clip_circle_line(projection: &Orthographic, line: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut current: Option<Vec<[f64; 2]>> = None;
    let mut point0: Option<[f64; 2]> = None;
    let mut v0 = false;
    let start_line = |current: &mut Option<Vec<[f64; 2]>>| {
        *current = Some(Vec::new());
    };
    let push_point = |current: &mut Option<Vec<[f64; 2]>>, p: [f64; 2]| {
        current.get_or_insert_with(Vec::new).push(p);
    };
    let end_line = |current: &mut Option<Vec<[f64; 2]>>, out: &mut Vec<Vec<[f64; 2]>>| {
        if let Some(points) = current.take()
            && !points.is_empty()
        {
            out.push(points);
        }
    };
    for &coordinate in line {
        let rotated = projection.rotate_forward(coordinate[0].to_radians(), coordinate[1].to_radians());
        let point1 = rotated;
        let v = point_visible(point1[0], point1[1]);
        let first = point0.is_none();
        if first {
            v0 = v;
        }
        if first && v {
            start_line(&mut current);
        }
        let mut anchor = point0;
        if v != v0
            && let Some(previous) = point0
        {
            let point2 = intersect_circle(previous, point1);
            if v {
                start_line(&mut current);
                let entry = intersect_circle(point1, previous).or(point2);
                if let Some(entry) = entry {
                    push_point(&mut current, entry);
                }
                anchor = entry;
            } else {
                if let Some(exit) = point2 {
                    push_point(&mut current, exit);
                }
                end_line(&mut current, &mut out);
                anchor = point2;
            }
        }
        if v && anchor.is_none_or(|previous| !point_equal(previous, point1)) {
            push_point(&mut current, point1);
        }
        point0 = Some(point1);
        v0 = v;
    }
    if v0 {
        end_line(&mut current, &mut out);
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn resample_line_to(
    x0: f64,
    y0: f64,
    lambda0: f64,
    a0: f64,
    b0: f64,
    c0: f64,
    x1: f64,
    y1: f64,
    lambda1: f64,
    a1: f64,
    b1: f64,
    c1: f64,
    depth: i32,
    projection: &Orthographic,
    out: &mut Vec<[f64; 2]>,
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let d2 = dx * dx + dy * dy;
    if d2 > 4.0 * DELTA2 && depth > 0 {
        let a = a0 + a1;
        let b = b0 + b1;
        let c = c0 + c1;
        let m = (a * a + b * b + c * c).sqrt();
        let c = c / m;
        let phi2 = asin_clamped(c);
        let lambda2 = if (c.abs() - 1.0).abs() < EPSILON || (lambda0 - lambda1).abs() < EPSILON {
            (lambda0 + lambda1) / 2.0
        } else {
            b.atan2(a)
        };
        let p = projection.project_rotated(lambda2, phi2);
        let (x2, y2) = (p[0], p[1]);
        let dx2 = x2 - x0;
        let dy2 = y2 - y0;
        let dz = dy * dx2 - dx * dy2;
        if dz * dz / d2 > DELTA2
            || ((dx * dx2 + dy * dy2) / d2 - 0.5).abs() > 0.3
            || a0 * a1 + b0 * b1 + c0 * c1 < COS_MIN_DISTANCE
        {
            let (a, b) = (a / m, b / m);
            resample_line_to(x0, y0, lambda0, a0, b0, c0, x2, y2, lambda2, a, b, c, depth - 1, projection, out);
            out.push([x2, y2]);
            resample_line_to(x2, y2, lambda2, a, b, c, x1, y1, lambda1, a1, b1, c1, depth - 1, projection, out);
        }
    }
}

fn resample_into(projection: &Orthographic, points: &[[f64; 2]], close: bool, out: &mut Vec<[f64; 2]>) {
    let Some(&first) = points.first() else { return };
    out.reserve(points.len());
    let mut previous = first;
    let mut p = projection.project_rotated(first[0], first[1]);
    let mut c = cartesian(first);
    out.push(p);
    for &point in &points[1..] {
        let pc = cartesian(point);
        let pp = projection.project_rotated(point[0], point[1]);
        resample_line_to(
            p[0],
            p[1],
            previous[0],
            c[0],
            c[1],
            c[2],
            pp[0],
            pp[1],
            point[0],
            pc[0],
            pc[1],
            pc[2],
            16,
            projection,
            out,
        );
        out.push(pp);
        previous = point;
        p = pp;
        c = pc;
    }
    if close {
        let fc = cartesian(first);
        let fp = projection.project_rotated(first[0], first[1]);
        resample_line_to(
            p[0],
            p[1],
            previous[0],
            c[0],
            c[1],
            c[2],
            fp[0],
            fp[1],
            first[0],
            fc[0],
            fc[1],
            fc[2],
            16,
            projection,
            out,
        );
    }
}

fn sphere_ring(projection: &Orthographic) -> Vec<[f64; 2]> {
    let radius = FRAC_PI_2;
    let delta = 2.0_f64.to_radians();
    let cr = radius.cos();
    let sr = radius.sin();
    let step = delta;
    let t0 = radius + TAU;
    let t1 = radius - step / 2.0;
    let mut points = Vec::with_capacity(182);
    let mut t = t0;
    while t > t1 {
        let point = spherical([cr, -sr * t.cos(), -sr * t.sin()]);
        points.push(point);
        t -= step;
    }
    let mut out = Vec::with_capacity(points.len());
    resample_into(projection, &points, true, &mut out);
    out
}

fn js_range(start: f64, stop: f64, step: f64) -> Vec<f64> {
    let count = ((stop - start) / step).ceil();
    if !count.is_finite() || count <= 0.0 {
        return Vec::new();
    }
    (0..count as usize).map(|i| start + i as f64 * step).collect()
}

static GRATICULE_LINES: LazyLock<Vec<Vec<[f64; 2]>>> = LazyLock::new(build_graticule_lines);

fn graticule_lines() -> &'static [Vec<[f64; 2]>] {
    &GRATICULE_LINES
}

fn build_graticule_lines() -> Vec<Vec<[f64; 2]>> {
    let x0: f64 = -180.0;
    let x1: f64 = 180.0;
    let y0: f64 = -90.0 + EPSILON;
    let y1: f64 = 90.0 - EPSILON;
    let major_x = js_range((x0 / 90.0).ceil() * 90.0, x1, 90.0);
    let major_y = js_range(y0, y1 - EPSILON, 90.0);
    let major_y: Vec<f64> = major_y.into_iter().chain([y1]).collect();
    let minor_x0: f64 = -180.0;
    let minor_x1: f64 = 180.0;
    let minor_y0: f64 = -80.0 - EPSILON;
    let minor_y1: f64 = 80.0 + EPSILON;
    let minor_x_lons = js_range((minor_x0 / 10.0).ceil() * 10.0, minor_x1, 10.0);
    let minor_x_lats = js_range(minor_y0, minor_y1 - EPSILON, 90.0);
    let minor_x_lats: Vec<f64> = minor_x_lats.into_iter().chain([minor_y1]).collect();
    let minor_y_lats = js_range((minor_y0 / 10.0).ceil() * 10.0, minor_y1, 10.0);
    let minor_y_lons = js_range(x0, x1 - EPSILON, 2.5);
    let minor_y_lons: Vec<f64> = minor_y_lons.into_iter().chain([x1]).collect();
    let mut lines = Vec::new();
    for &lon in &major_x {
        lines.push(major_y.iter().map(|&lat| [lon, lat]).collect::<Vec<_>>());
    }
    let major_lats = js_range((y0 / 360.0).ceil() * 360.0, y1, 360.0);
    for &lat in &major_lats {
        lines.push(major_x.iter().map(|&lon| [lon, lat]).collect::<Vec<_>>());
    }
    for &lon in &minor_x_lons {
        if (lon % 90.0).abs() <= EPSILON {
            continue;
        }
        lines.push(minor_x_lats.iter().map(|&lat| [lon, lat]).collect::<Vec<_>>());
    }
    for &lat in &minor_y_lats {
        if (lat % 360.0).abs() <= EPSILON {
            continue;
        }
        lines.push(minor_y_lons.iter().map(|&lon| [lon, lat]).collect::<Vec<_>>());
    }
    lines
}

fn marker_visible(center: [f64; 2], marker: &GlobeMarker) -> bool {
    let longitude = marker.longitude as f64;
    let latitude = marker.latitude as f64;
    let lambda0 = center[0].to_radians();
    let phi0 = center[1].to_radians();
    let lambda = longitude.to_radians();
    let phi = latitude.to_radians();
    let delta = (lambda - lambda0).abs();
    let sin_phi0 = phi0.sin();
    let cos_phi0 = phi0.cos();
    let sin_phi = phi.sin();
    let cos_phi = phi.cos();
    let x = cos_phi * delta.sin();
    let y = cos_phi0 * sin_phi - sin_phi0 * cos_phi * delta.cos();
    let z = sin_phi0 * sin_phi + cos_phi0 * cos_phi * delta.cos();
    (x * x + y * y).sqrt().atan2(z) <= FRAC_PI_2
}

fn for_each_land_hatch_run(
    projection: &Orthographic,
    spacing: f32,
    current: &mut Vec<[f64; 2]>,
    mut on_run: impl FnMut(&[[f64; 2]]),
) {
    let spacing = spacing as f64;
    let max_r2 = (RADIUS + 8.0) * (RADIUS + 8.0);
    let mut offset = -VIEWBOX;
    while offset < VIEWBOX * 2.0 {
        current.clear();
        let mut y = 0.0;
        while y <= VIEWBOX {
            let x = y + offset;
            let mut on_land = false;
            let mut point = [x, y];
            if (0.0..=VIEWBOX).contains(&x) {
                let dx = x - CENTER;
                let dy = y - CENTER;
                if dx * dx + dy * dy <= max_r2 {
                    let coordinate = projection.invert(x, y);
                    on_land = is_canonical_land(coordinate[0], coordinate[1]);
                    point = [js_round(x * 10.0) / 10.0, js_round(y * 10.0) / 10.0];
                }
            }
            if on_land {
                current.push(point);
            } else if !current.is_empty() {
                if current.len() >= 2 {
                    on_run(current);
                }
                current.clear();
            }
            y += 3.0;
        }
        if current.len() >= 2 {
            on_run(current);
        }
        offset += spacing;
    }
}

fn clip_polyline_circle_into(points: &[[f64; 2]], cx: f64, cy: f64, radius: f64, out: &mut Vec<[f64; 2]>) {
    let r2 = radius * radius;
    let inside = |p: [f64; 2]| {
        let dx = p[0] - cx;
        let dy = p[1] - cy;
        dx * dx + dy * dy <= r2
    };
    let intersect = |p: [f64; 2], q: [f64; 2]| -> [f64; 2] {
        let dx = q[0] - p[0];
        let dy = q[1] - p[1];
        let fx = p[0] - cx;
        let fy = p[1] - cy;
        let a = dx * dx + dy * dy;
        let b = 2.0 * (fx * dx + fy * dy);
        let c = fx * fx + fy * fy - r2;
        let disc = (b * b - 4.0 * a * c).max(0.0).sqrt();
        let mut t = (-b - disc) / (2.0 * a);
        if t < 0.0 || t > 1.0 {
            t = ((-b + disc) / (2.0 * a)).clamp(0.0, 1.0);
        }
        [p[0] + t * dx, p[1] + t * dy]
    };
    if points.is_empty() {
        return;
    }
    out.reserve(points.len());
    let mut previous = points[0];
    let mut prev_inside = inside(previous);
    if prev_inside {
        out.push(previous);
    }
    for &point in &points[1..] {
        let point_inside = inside(point);
        if point_inside {
            if !prev_inside {
                out.push(intersect(previous, point));
            }
            out.push(point);
        } else if prev_inside {
            out.push(intersect(previous, point));
        }
        previous = point;
        prev_inside = point_inside;
    }
}

fn is_canonical_land(longitude: f64, latitude: f64) -> bool {
    let column = (longitude + 180.0).floor().clamp(0.0, 359.0) as usize;
    let row = (latitude + 90.0).floor().clamp(0.0, 179.0) as usize;
    let index = row * 360 + column;
    LAND_MASK.get(index >> 3).is_some_and(|byte| (byte & (1 << (index & 7))) != 0)
}

static LAND_MASK: LazyLock<Vec<u8>> = LazyLock::new(|| decode_base64(LAND_MASK_BASE64));

const LAND_MASK_BASE64: &str = "////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////f///////////////////////////////////////////////////////3x8AAP7///////////////////////////////////////////////////8/AAAA/P///////////////////////////////////////////////////x8AAAAA+P//////////////4f///////////////////////////////////wAAAAAA/v////////////8HAAD4////////////////////////////////HwAAAAAAAP7//////////wf8wD8AwP//////////////////////////////DwAAAAAcgP//////////fwAAAP4BwP//////////////////////////////HwAAAACH////////////PwAAAPgA/////////////////////////////////wcAAADA/////////////wEAAAAA8P///////////////////////////////wAAAAAAAPz//////////z8AAAAAAP///////////////////////////////wAAAAAAAPz///////////8HAAAAAAD+/////////////////////////////wAAAAAAAADwv/MXgP////8fAAAAAADw/////////////////////////////wMAAAAAAAAAYAYA4ON/OPh/AAAAAADw/////////////////////////////x8AAAAAAAAAAAAAAAAAAAB+AAAAAACA/////////////////////////////38AAAAAAAAAAAAAAAAAAP5+AAAAAAAA5v////////////D//////////////38AAAAAAAAAAAAAAAAAAHA/AAAAAAAAAAA8//P//////+D/////////////HwAAAAAAAAAAAAAAAAAAADAfAAAAAAAAAAAAAADw8////wP+////////////AwAAAAAAAAAAAAAAAAAAAAAHAAAAAAAAAAAAAAAAgP///wH4//////////8DAAAAAAAAAAAAAAAAAAAAAAAHAAAAAAAAAAAAAAAAAPD/AADA/////////z8AAAAAAAAAAAAAAAAAAAAAAAAOAAAAAAAAAAAAAAAAAIAfAAAAAAAeeADADwAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAAAAAAAAAAAAAAAAAAAAAAAAABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAH4AAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAH4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP8AAAAAAAAAAAAAAAAAAAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP8BAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP4DAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP4BAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAAAAAAAAAAAAAAAAAAAP4BAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHgAAAAAAAAAAAAAAAAAAPwHAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHAAAAAAAAAAAAAAAAAAAPgHAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAAAMABAAAAAAAAAAAAAAAAAPwfAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAOAAAIADAAAAAAAAAAAAAAAAAPwHAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAOAAAAALAAAAAAAAAAAAAAAAAPw/AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYAAAAAAAAAAAAAAAAAPg/AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcAAAAAAAAAAAAAAAAAPj/AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGgAAAA4AAAAAAAAAAAAAAAAAPz/BwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP8DAAAIAAAAAAAAAAAAAAAAAPj/BwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP8DAAAEAAAAAAAAAAAAAAAAAPj/BwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwP8DAAACAAAAAAAAAAAAAAAAAPD/OwAAAAAAAAAAgAEAAAAAAAAAAAAAAAcA6P8HAAAAAAAAAAAAAAAAAAAAAPD/fwAAAAAAAAAAwH8AAAAAAAAAAAAAgP8A2P8HAAAAAAAAAAAAAAAAAAAAAOD//wAAAAAAAAAAwP8BAAAAAAAAAAAAAP8D/P8PAAAAAAAAAAAAAAAAAAAAAPD//wEAAAAAAAAAwP8DAAAAAAAAAAAAAP////8fAAAAAAAAAAAAAAAAAAAAAPD//wMAAAAAAAAA4P8HAAAAAAAAAAAAgP////8fAAAAAAAAAAAAAAAAAAAAAOD//wMAAAAAAAAA4P8HAAAAAAAAAAAAgP////8fAAAAAAAAAAAAAAAAAAAAAOD//wcAAAAAAAAA8P8PAAAAAAAAAAAAgP////8/AAAAAAAAAAAAAAAAAAAAAOD//wcAAAAAAAAA+P8fAAAAAAAAAAAAwP////8fAAAAAAAAAAAAAAAAAAAAAOD//wcAAAAAAAAA+P8fAAAAAAAAAAAA4P////8fAAAAAAAAAAAAAAAAAAAAAOD//w8AAAAAAAAA+P8fAAIAAAAAAAAAwP////8fAAAAAAAAAAAAAAAAAAAAAOD//x8AAAAAAAAA+P9/AAcAAAAAAAAA4P////8PAAAAAAAAAAAAAAAAAAAAAMD//38AAAAAAAAA/P9/AA8AAAAAAAAAwP////8HAAAAAAAAAAAAAAAAAAAAAMD///8DAAAAAAAA/P//gA8AAAAAAAAAwP////8DAAAAAAAAAAAAAAAAAAAAAMD///8HAAAAAAAA/P9/gA8AAAAAAAAAgP////8BAAIAAAAAAAAAAAAAAAAAAMD///8PAAAAAAAA/v9/AB8AAAAAAAAAAPz///8BAAEAAAAAAAAAAAAAAAAAAMD///8PAAAAAAAA/v9/AB8AAAAAAAAAAOD//38AAAAAAAAAAAAAAAAAAAAAAMD///8PAAAAAAAA////AB8AAAAAAAAAAMD//z8AAAAAAAAAAAAAAAAAAAAAAOD///8fAAAAAAAA////Ax8AAAAAAAAAAMD//z4AAABAAAAAAAAAAAAAAAAAAPj///8fAAAAAAAA////Dz8AAAAAAAAAAAD/Pz4AAAiAAAAAAAAAAAAAAAAAAP7///8fAAAAAAAA////DzgAAAAAAAAAAAD/DxwAAAAAAAAAAAAAAAAAAAAAAP////8fAAAAAAAA////HzAAAAAAAAAAAADsDxwAAAAAAAAAAAAAAAAAAAAAAP////8fAAAAAAAA/v//HyAAAAAAAAAAAADADwwAAAAAAAAAAAAAAAAAAAAAgP////8/AAAAAAAA/v//HyAAAAAAAAAAAACAHwQAAAAAAAAAAAAAAAAAAAAAgP////9/AAAAAAAA/P//DwAAAAAAAAAAAAAAAQQAAAAAAAAAAAAAAAAAAAAAwP//////AAAAAAAA/v//DwAAAAAAAAAAAAAAAAAEAAAAAAAAAAAAAAAAAAAA4P//////AAAAAAAA/v//DwAAAAAAAAAAAAgBAIABMAAAAAAAAAAAAAAAAAAA4P//////AQAAAAAA/v//BwAAAAAAAAAAQFYEAMcAAAAAAAAAAAAAAAAAAAAA8P//////AQAAAAAA/v//BwAAAAAAAACAHwAAwH8ABAAAAAAAAAAAAAAAAAAA+P//////AQAAAAAA////BwAAAAAAAADAAQAAxP+AAAAAAAAAAAAAAAAAAAAA+P//////AQAAAAAA////BwAAAAAAAAAwAEAAxD8NAAAAAAAAAAAAAAAAAAAA+P////8/AAAAAACA////BwAAAAAAAAA4AEAA8B8AAAAAAAAAAAAAAAAAAAAA8P////8fAAAAAACA////DwAAAAAAAAA8wChE/gcAAAAAAAAAAAAAAAAAAAAA+P///38BAAAAAADA////HwAAAAAAAAA+/DkA8gAAAAAAAAAAAAAAAAAAAAAA+P///38AAAAAAADg////PwAAAAAAAAAO/DmAAwAAAAAAAAAAAAAAAAAAAAAA8P///wcAAAAAAADg////PwAAAAAAAAAP/gMAAQAAAAAAAAAAAAAAAAAAAAAA8P///wMAAAAAAADg////fwAAAAAAAIAH/vMQAAAAAAAAAAAAAAAAAAAAAAAA4P///wMAAAAAAADg/////wEAAAAAAIAL/gMQAAAAAAAAAAAAAAAAAAAAAAAA4P///wEAAAAAAADA/////wMAAAAAAMAM+AMAAAAAAAAAAAAAAAAAAAAAAAAAgP///wEAAAAAAADA/////wcAAAAAAGAG4AEAAAAAAAAAAAAAAAAAAAAAAAAAgP///wAAAAAAEAD8/////w8AAAAAADAGwAcAAAAAAAAAAAAAAAAAAAAAAAAAwP//fwAAAAAA/A/+/////x8AAAAAAAAHAAcAAAAAAAAAAAAAAAAAAAAAAAAAgP//AwAAAAAA/v///////x8AAAAwAAADAAMBAAAAAAAAAAAAAAAAAAAAAAAAyP//AQAAAACA/////////z8AAAAwAIAAAEAHAAAAAAAAAAAAAAAAAAAAAAAAz///AAAAAACA/////////z8AAAASAMAAAIACAAAAAAAAAAAAAAAAAAAAAAAAE+9/AAAAAADA/////////38AAAAXAEAgAAQCAAAAAAAAAAAAAAAAAAAAAADAAe9TAAAAAADg/////////34AAAAPAEBwAAgAAAAAAAAAAAAAAAAAAAAAAADAAAgAAAAAAADw////////f2AAAAAPAID4AUACAAAAAAAAAAAAAAAAAAAAAADgAQAAAAAAAAD4////////fwAAAIAPAMD8AQABAAAAAAAAAAAAAAAAAAAAAAD8AAAAAAAAAAD4////////vwcAAIAPAMD/AcAAAAAAAAAAAAAAAAAAAAAAAAD/AQAAAAAAAAD4////////nx8AAMAPAMD/ATAAAAAAAAAAAAAAAAAAAAAAAID/AAAAAAAAAAD4////////j/8AAMAPAMD/ATAAAAAAAAAAAAAAAAAAAAAAAP4PAAAAAAAAAAD4////////h/8BAOA/APz/ADAAAAAAAAAAAAAAAAAAAAAAgP8PAAAAAAAAAADw////////x/8HAOB/APx/ADAAAAAAAAAAAAAAAAAAAAAA8J8PAPwCAAAAAADw////////4/8fAOD/APw/AgAAAAAAAAAAAAAAAQAAAAAA+A8eADgAAAAAAADw////////4f8/AOD/Afw/BgAAAAAAAAAAAAAAAAAAAAAA/AccgAEAAAAAAADw////////8f9/AOD/B/5/AAAAAAAAAAAAAAAAAAAAAAAA+AcAYAAAAAAAAAD4////////+f9/APz/B///BgAAAAAAAAAAAAAAAAAAAAAA/AMAHQAAAAAAAADw////////+P//APz/f///fxAAAAAAAAAAAAAAAAAAAAAA/gMAAAAAAAAAAADw////////+P9/AP///////xEAAAAAAAAAAAAAAAAAAAAQ/wMAAAAAAAAAAADg//////9//n8cgP///////ycAAAAAAAAAAAAAAAAAAACQ/wcACAAAAAAAAADg//////9//r+A/////////wcAAAAAAAAAAAAAAAAAAACI/wcALAAAAAAAAADA//////8//z/g/////////w8AAAAAAAAAAAAAAAAAAADu/wcADgAAAAAAAACA//////8f/x/+/////////x8AAAAAAAAAAAAAAAAAAAD0/w8ABgAAAAAAAAAA/v////+//4///////////z8AAAAAAAAAAAAAAAAAAADy/x8GBgAAAAAAAAAA/P/////v/8///////////z8AAAAAAAAAAAAAAAAAAAD5////BwAAAAAAAAAA/P//f////////////////x8AAAAAAAAAAAAAAAAAAID9////BwAAAAAAAAAA/P//D3+E/////////////z9AAAAAAAAAAAAAAAAAAID/////DwAAAAAAAAAA+P//BwaA/////////////x/AAAAAAAAAAAAAAAAAAMD/////HwAAAAAAAAAA8P9/AACA/////////////x/AAwAAAAAAAAAAAAAAAPD/////fwAAAAAAAAAA4P8/AAAA/////////////w+EGwAAAAAAAAAAAAAAAPj//////wAAAAAAAAAAQPx/AAAA/////////////w8Y/gEAAAAAAAAAAAAAAPz//////wAAAAAAAAAAQOB/AAQ2/////////////x8c8AEAAAAAAAAAAAAAAP7//////wAAAAAAAAAA+AcABob//z/8/////////zccwAEAAAAAAAAAAAAAAP7//////wEAAAAAAAAA+A8AAM7//x/8/////////wMOAAEAAAAAAAAAAAAAAP///////wMAAAAAAAAA+A8wEMf//x/+/////////0cOAAMAAAAAAAAAAAAAAP///////wMAAAAAAAAA+B8wuE/+/z/+/////////98fAAMAAAAAAAAAAAAAAP///////x8AAAAAAAAA+D8Aj//w4R/8//////////8/AAAAAAAAAAAAAAAAAP///////x8AAAAAAAAA+H+Aw/8AwA/+//////////9/AA8AAAAAAAAAAAAAAP///////z8AAAAAAAAAcPzH8/8A8I//////////////Bx4AAAAAAAAAAAAAAP////////8MAAAAAAAAAPj/+P8B/Mf/////////////DwQAAAAAAAAAAAAAAP////////9/AAAAAAAAAPj//f9j/g/+////////////HwAAAAAAAAAAAAAAAP////////+XAAAAAAAAAPz///93/D/+////////////PwwAAAAAAAAAAAAAAP3///////8HUAAAAAAAAP7/////////////////////fwQAAAAAAAAAAAAAAP7//////38HfgAAAAAAgP///////////////////////wQAAAAAAAAAAAAAYP////////8xLAAAAAAAAPz//////////////////////wwAAAAAAAAAAAAA0P//////////DAAAAAAAgOH//////////////////////w0AAAAAAAAAAAAA8P//////7///FwAAAAAAAB///////////////////////wUAAgAAAAAAAAAA8P//////4///DwAAAAAAGD///////////////////////wUAAwAAAAAAAACA+P//////4///DwAAAAAAOA74/////////////////////wUADwAAAIAAAAAA/v//////8///BwAAAAAAOAcgcP//////////////////HwAAHwAAAAAGAAAA//////8/wP//AAAAAAAAwAOwA/7/////////////////DwCAPwAAAAAwAAAA//////8PgP8/AAAAAAAAwAFwD/7/////////////////PwAAfwAAAADADgDA/////38AgP8/AAAAAAAAwANAH/T//////////////////wAAfgAAAACAAwD8/////38AwP8eAAAAAAAAgAGcH/D//////////////////wEAOAAAAAD8MwD//////x8AwH8MAAAAAAAAAAD+P2D///////////////////95cAAAAID///z//////z8AwD8AAMABAAAAAAD+P/z///////////////////9/wH8AAMD//////////z8AwA8AAPgBAAAAAAD+H/7/////////////////////Of8BAID///////////8AQ4ABAPwBAAAAAAD8P/7///////////////////////9fAAP4///////////BBPAHAP4HAAAAAADg//z///////////////////////9/QID4///////////Pw/0DAP8HAMAfAACA//F//v////////////////////8//vD///////////9fAPwYgP8PAOA/AAAA/+N/8P//////////////////////34H8////////////Afw/gP//AQAQAAAA/v8fH////+//////////////////DwD////////////vh/kPwP//BwAAAAAA/P//H/P//5//////////////////A+D///////8DB8TPB/4AAP///wAAAAAA8P//AwDjf77/////////////////AAD+///h/4//H+/Bg/8BwP7//w8AAAAAwP8fAAAAj9///////////////88/AAD4HwAAAAD4H/D4/38A4P///xMAAAAAAPAHAAAAgN//////////////DwAAAQAAAAAAAO//B3f8/wsA4P///z8AAAAAAAAAAAAPAG////////8f2f8HAAAAAAAAAAAAgN9/xzf8RwAA4P///z8AAAAAAAAAAAAPAB7g//////8fgD8AAAAAAAAAAAAAAP8Ahvc5OwAA8P///38AAAAAAAAAAAAcAADg////34cHAAcAAAAAAAAAAAAAAAAMAAB8AgAA+P////8AAAAAAAAAAABwAAAA/P//AwAAAAAAAAAAAAAAAAAAAIC/g7PfBwAA/v////8AAAAAAAAAAADgBwAAwP//PwAA4B8AAAAAAAAAAAAAADzAgPP5H8D//////38AAAAAAAAAAAAA4AEAAAD+DwAAAAAAAAAAAAAAAAAAAOAQACDwP4D///////8BAAAAPAQAAAAAAAAAAAAYAAAAAAAAAAAAAAAAAAAAAAA4+I73//n///////8AAAAAfwAAAAAAAAAAAAAfAAAAAAAAAAAAAAAAAAAAAAAAAOD//wP8//////8BAACAfx4AAAAAAAAAAP4AAAAAAAAAAAAAAAAAAAAAAAAAAPAH/j/+//////8PAAAAgB0AAHgAAAAAAH8AAAAAAAAAAAAAAAAAAAAAAAAAAAD+///D/////5//AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADA/v8/AOD//z8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADg/wEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

fn decode_base64(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    out
}
