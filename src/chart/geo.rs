//! Geographic shapes and the flat projection shared by `BubbleMap` and `ChoroplethMap`.

use std::cell::RefCell;
use std::f64::consts::FRAC_PI_2;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use rune::shape::Path;

/// One ring of `[longitude, latitude]` points.
pub type Ring = Vec<[f32; 2]>;
/// A polygon: its exterior ring followed by any holes.
pub type Polygon = Vec<Ring>;

/// A collection of named regions, like a GeoJSON `FeatureCollection`.
///
/// The app parses the map once and keeps the result in an `Rc` to pass to each map.
/// Each line of the compact format is a name, a tab, then polygons of `lon,lat` points.
/// Rings in a polygon are separated by `|` and polygons by `;`.
///
/// ```
/// # use kumo_rune::MapGeoJson;
/// let world = MapGeoJson::parse_compact("Square\t0,0 1,0 1,1 0,1\n");
/// # let _ = world.features;
/// ```
#[derive(Clone, Debug, Default)]
pub struct MapGeoJson {
    /// The regions, in file order.
    pub features: Vec<MapFeature>,
}

/// One named region: a name, its properties and its polygons.
///
/// A feature is plain data; the app keeps nothing extra for it between frames.
///
/// ```
/// # use kumo_rune::MapFeature;
/// let square = MapFeature {
///     name: "Square".into(),
///     properties: vec![("name".into(), "Square".into())],
///     polygons: vec![vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]]],
/// };
/// # let _ = square;
/// ```
#[derive(Clone, Debug)]
pub struct MapFeature {
    /// The region name. It also appears in `properties` under "name".
    pub name: String,
    /// Feature properties, including `name`. Used to join data rows to regions.
    pub properties: Vec<(String, String)>,
    /// Polygons, each with an exterior ring and zero or more holes.
    pub polygons: Vec<Polygon>,
}

impl MapGeoJson {
    /// Parses the compact text format used by the gallery's country file.
    ///
    /// Each line is `name<TAB>polygons`, where polygons are separated by `;`, the rings of a
    /// polygon by `|` (exterior first) and points by spaces as `lon,lat`. Lines starting with
    /// `#` are comments.
    pub fn parse_compact(text: &str) -> MapGeoJson {
        let mut features = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((name, rest)) = line.split_once('\t') else { continue };
            let polygons: Vec<Polygon> = rest
                .split(';')
                .filter_map(|polygon| {
                    let rings: Vec<Ring> = polygon
                        .split('|')
                        .map(|ring| {
                            ring.split_whitespace()
                                .filter_map(|point| {
                                    let (x, y) = point.split_once(',')?;
                                    Some([x.parse().ok()?, y.parse().ok()?])
                                })
                                .collect()
                        })
                        .filter(|ring: &Ring| ring.len() >= 3)
                        .collect();
                    (!rings.is_empty()).then_some(rings)
                })
                .collect();
            if polygons.is_empty() {
                continue;
            }
            let name = name.to_owned();
            features.push(MapFeature { properties: vec![("name".to_owned(), name.clone())], name, polygons });
        }
        MapGeoJson { features }
    }
}

impl MapFeature {
    /// The value of a feature property.
    pub fn property(&self, key: &str) -> Option<&str> {
        if key == "name" {
            return Some(&self.name);
        }
        self.properties.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
}

/// A geographic projection from `[longitude, latitude]` to projected coordinates.
///
/// The default is a latitude-clamped Mercator, matching d3-geo's `geoMercator()` as Kumo uses
/// it. Supply your own with [`MapProjection::custom`].
///
/// A projection is fixed; the app can build it once and keep it between frames.
///
/// ```
/// # use kumo_rune::MapProjection;
/// let projection = MapProjection::mercator();
/// let point = projection.project([-122.42, 37.77]);
/// # let _ = point;
/// ```
#[derive(Clone)]
pub struct MapProjection {
    id: u64,
    project: Rc<dyn Fn([f64; 2]) -> [f64; 2]>,
    unproject: Rc<dyn Fn([f64; 2]) -> [f64; 2]>,
}

/// Mercator's latitude cutoff, where it stretches toward the poles without bound.
const MERCATOR_MAX_LAT: f64 = 85.0511;
const RECT_CACHE_CAP: usize = 8;

static NEXT_PROJECTION_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static MERCATOR: MapProjection = MapProjection {
        id: 0,
        project: Rc::new(|point| {
            let lat = point[1].clamp(-MERCATOR_MAX_LAT, MERCATOR_MAX_LAT).to_radians();
            let x = point[0].to_radians();
            let y = ((FRAC_PI_2 + lat) / 2.0).tan().ln();
            [480.0 + 150.0 * x, 250.0 - 150.0 * y]
        }),
        unproject: Rc::new(|point| {
            let x = (point[0] - 480.0) / 150.0;
            let y = (250.0 - point[1]) / 150.0;
            [x.to_degrees(), (2.0 * y.exp().atan() - FRAC_PI_2).to_degrees()]
        }),
    };
    static RECT_CACHE: RefCell<Vec<(Option<u64>, [f64; 4])>> = const { RefCell::new(Vec::new()) };
}

impl MapProjection {
    /// Latitude-clamped Mercator, the default for flat maps.
    pub fn mercator() -> MapProjection {
        MERCATOR.with(Clone::clone)
    }

    /// A projection with your own forward and inverse functions.
    pub fn custom(
        project: impl Fn([f64; 2]) -> [f64; 2] + 'static,
        unproject: impl Fn([f64; 2]) -> [f64; 2] + 'static,
    ) -> MapProjection {
        MapProjection {
            id: NEXT_PROJECTION_ID.fetch_add(1, Ordering::Relaxed),
            project: Rc::new(project),
            unproject: Rc::new(unproject),
        }
    }

    fn id(&self) -> u64 {
        self.id
    }

    /// Projects a `[longitude, latitude]` point.
    pub fn project(&self, point: [f64; 2]) -> [f64; 2] {
        (self.project)(point)
    }

    /// Converts a projected point back to `[longitude, latitude]`.
    pub fn unproject(&self, point: [f64; 2]) -> [f64; 2] {
        (self.unproject)(point)
    }
}

/// The displayed window, as `[[west, north], [east, south]]`.
const BOUNDING_COORDS: [[f64; 2]; 2] = [[-180.0, 80.0], [180.0, -58.0]];

/// Width over height of the projected window, for sizing a map container without letterboxing.
pub(crate) fn projected_aspect(projection: Option<&MapProjection>) -> f32 {
    let [[west, north], [east, south]] = BOUNDING_COORDS;
    let project = |point: [f64; 2]| projection.map_or(point, |p| p.project(point));
    let mid_lat = north.min(0.0f64.max(south));
    let w = (project([east, mid_lat])[0] - project([west, mid_lat])[0]).abs();
    let h = (project([0.0, north])[1] - project([0.0, south])[1]).abs();
    if w > 0.0 && h > 0.0 { (w / h) as f32 } else { 16.0 / 9.0 }
}

/// The flat map view: ECharts' 80% contain-fit layout with `center`, `zoom` and optional roam.
#[derive(Clone)]
pub struct GeoView {
    projection: Option<MapProjection>,
    raw_scale: [f64; 2],
    raw_offset: [f64; 2],
    default_center: [f64; 2],
    center: [f64; 2],
    zoom: f64,
    width: f32,
    height: f32,
    factor: f64,
    pan: [f32; 2],
}

impl GeoView {
    /// Lays out a map in `size` points. `zoom` multiplies the auto-fit scale.
    pub fn new(
        projection: Option<&MapProjection>,
        size: [f32; 2],
        center: Option<[f64; 2]>,
        zoom: f32,
        roam: ([f32; 2], f32),
    ) -> GeoView {
        let [width, height] = size;
        let rect = projected_rect(projection);
        let aspect = rect[2] / rect[3];
        let (vw, vh) = if aspect > f64::from(width) / f64::from(height) {
            let vw = f64::from(width) * 0.8;
            (vw, vw / aspect)
        } else {
            let vh = f64::from(height) * 0.8;
            (vh * aspect, vh)
        };
        let vx = (f64::from(width) - vw) / 2.0;
        let vy = (f64::from(height) - vh) / 2.0;

        let (raw_scale, raw_offset) = match projection {
            Some(_) => {
                let sx = vw / rect[2];
                let sy = vh / rect[3];
                ([sx, sy], [vx - rect[0] * sx, vy - rect[1] * sy])
            }
            None => {
                let sx = vw / rect[2];
                let sy = -vh / rect[3];
                let top = rect[1] + rect[3];
                ([sx, sy], [vx - rect[0] * sx, vy - top * sy])
            }
        };
        let default_center_coord = [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0];
        let raw_point =
            |point: [f64; 2]| [point[0] * raw_scale[0] + raw_offset[0], point[1] * raw_scale[1] + raw_offset[1]];
        let default_center = raw_point(default_center_coord);
        let center_coord = match center {
            Some(point) => projection.map_or(point, |p| p.project(point)),
            None => default_center_coord,
        };
        let center_px = raw_point(center_coord);
        let (pan, factor) = roam;
        GeoView {
            projection: projection.cloned(),
            raw_scale,
            raw_offset,
            default_center,
            center: center_px,
            zoom: f64::from(zoom),
            width,
            height,
            factor: f64::from(factor),
            pan,
        }
    }

    /// Projects `[longitude, latitude]` to the element's own points.
    pub fn point(&self, lonlat: [f64; 2]) -> [f32; 2] {
        let q = self.projection.as_ref().map_or(lonlat, |p| p.project(lonlat));
        let raw = [q[0] * self.raw_scale[0] + self.raw_offset[0], q[1] * self.raw_scale[1] + self.raw_offset[1]];
        let base = [
            self.default_center[0] + (raw[0] - self.center[0]) * self.zoom,
            self.default_center[1] + (raw[1] - self.center[1]) * self.zoom,
        ];
        let (cx, cy) = (f64::from(self.width) / 2.0, f64::from(self.height) / 2.0);
        let x = cx + (base[0] - cx) * self.factor + f64::from(self.pan[0]);
        let y = cy + (base[1] - cy) * self.factor + f64::from(self.pan[1]);
        [x as f32, y as f32]
    }

    /// The projected ring, in the element's own points.
    pub fn ring(&self, ring: &[[f32; 2]]) -> Vec<[f32; 2]> {
        ring.iter().map(|p| self.point([f64::from(p[0]), f64::from(p[1])])).collect()
    }

    /// Cache key capturing every parameter that determines [`GeoView::point`].
    pub(crate) fn cache_key(&self) -> GeoViewKey {
        let bits64 = |x: f64| if x == 0.0 { 0.0_f64.to_bits() } else { x.to_bits() };
        let bits32 = |x: f32| if x == 0.0 { 0.0_f32.to_bits() } else { x.to_bits() };
        GeoViewKey {
            projection: self.projection.as_ref().map(MapProjection::id),
            raw_scale: [bits64(self.raw_scale[0]), bits64(self.raw_scale[1])],
            raw_offset: [bits64(self.raw_offset[0]), bits64(self.raw_offset[1])],
            default_center: [bits64(self.default_center[0]), bits64(self.default_center[1])],
            center: [bits64(self.center[0]), bits64(self.center[1])],
            zoom: bits64(self.zoom),
            width: bits32(self.width),
            height: bits32(self.height),
            factor: bits64(self.factor),
            pan: [bits32(self.pan[0]), bits32(self.pan[1])],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct GeoViewKey {
    projection: Option<u64>,
    raw_scale: [u64; 2],
    raw_offset: [u64; 2],
    default_center: [u64; 2],
    center: [u64; 2],
    zoom: u64,
    width: u32,
    height: u32,
    factor: u64,
    pan: [u32; 2],
}

fn projected_rect(projection: Option<&MapProjection>) -> [f64; 4] {
    let key = projection.map(MapProjection::id);
    if let Some(cached) = RECT_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let index = cache.iter().position(|(k, _)| *k == key)?;
        let entry = cache.remove(index);
        let rect = entry.1;
        cache.push(entry);
        Some(rect)
    }) {
        return cached;
    }
    let [[x0, y0], [x1, y1]] = BOUNDING_COORDS;
    let rect = if let Some(projection) = projection {
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        let mut sample = |a: [f64; 2], b: [f64; 2]| {
            for i in 0..=100 {
                let t = f64::from(i) / 100.0;
                let point = projection.project([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
                min[0] = min[0].min(point[0]);
                min[1] = min[1].min(point[1]);
                max[0] = max[0].max(point[0]);
                max[1] = max[1].max(point[1]);
            }
        };
        sample([x0, y0], [x1, y0]);
        sample([x1, y0], [x1, y1]);
        sample([x1, y1], [x0, y1]);
        sample([x0, y1], [x1, y0]);
        [min[0], min[1], max[0] - min[0], max[1] - min[1]]
    } else {
        let (x, w) = if x1 < x0 { (x1, x0 - x1) } else { (x0, x1 - x0) };
        let (y, h) = if y1 < y0 { (y1, y0 - y1) } else { (y0, y1 - y0) };
        [x, y, w, h]
    };
    RECT_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= RECT_CACHE_CAP {
            cache.remove(0);
        }
        cache.push((key, rect));
    });
    rect
}

/// A circle as a polygon with `steps` points.
pub(crate) fn circle_points(cx: f32, cy: f32, radius: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..steps)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::TAU / steps as f32;
            let (sin, cos) = angle.sin_cos();
            [cx + cos * radius, cy + sin * radius]
        })
        .collect()
}

/// The outline of a circle, filled as one shape. A stroke lays its short pieces over each other, and their soft edges
/// add up to a line that is too wide.
pub(crate) fn circle_outline(cx: f32, cy: f32, radius: f32, width: f32) -> Path {
    let mut path = Path::new();
    for radius in [radius + width / 2.0, (radius - width / 2.0).max(0.0)] {
        for (i, point) in circle_points(cx, cy, radius, 128).into_iter().enumerate() {
            path = if i == 0 { path.move_to(point) } else { path.line_to(point) };
        }
        path = path.close();
    }
    path
}

/// Whether `point` lies inside the projected polygons, respecting holes.
pub(crate) fn contains(polygons: &[Vec<Vec<[f32; 2]>>], point: [f32; 2]) -> bool {
    for polygon in polygons {
        let Some(exterior) = polygon.first() else { continue };
        if in_ring(exterior, point) && !polygon.iter().skip(1).any(|hole| in_ring(hole, point)) {
            return true;
        }
    }
    false
}

fn in_ring(ring: &[[f32; 2]], point: [f32; 2]) -> bool {
    let mut inside = false;
    let mut j = ring.len().saturating_sub(1);
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[j]);
        if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}
