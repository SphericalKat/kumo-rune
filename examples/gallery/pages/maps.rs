use kumo_rune::{GlobeMap, GlobeMarker, GlobeState, Theme};
use rune::{Color, El, Tx, el};

use super::Demos;

#[derive(Default)]
pub struct State {
    globe: GlobeState,
}

impl State {
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        self.globe.poll(clock, tx)
    }
}

fn state(s: &mut crate::State) -> &mut GlobeState {
    &mut s.pages.maps.globe
}

const AVAILABILITY_LOCATIONS: [(&str, &str, f32, f32); 23] = [
    ("SFO", "San Francisco", 37.77, -122.42),
    ("LAX", "Los Angeles", 34.05, -118.24),
    ("SEA", "Seattle", 47.61, -122.33),
    ("DFW", "Dallas", 32.78, -96.8),
    ("ORD", "Chicago", 41.88, -87.63),
    ("IAD", "Ashburn", 39.04, -77.49),
    ("EWR", "New York", 40.71, -74.01),
    ("GRU", "São Paulo", -23.55, -46.63),
    ("EZE", "Buenos Aires", -34.6, -58.38),
    ("LHR", "London", 51.51, -0.13),
    ("AMS", "Amsterdam", 52.37, 4.9),
    ("CDG", "Paris", 48.86, 2.35),
    ("FRA", "Frankfurt", 50.11, 8.68),
    ("MAD", "Madrid", 40.42, -3.7),
    ("DXB", "Dubai", 25.2, 55.27),
    ("LOS", "Lagos", 6.52, 3.38),
    ("JNB", "Johannesburg", -26.2, 28.05),
    ("BOM", "Mumbai", 19.08, 72.88),
    ("SIN", "Singapore", 1.35, 103.82),
    ("HKG", "Hong Kong", 22.32, 114.17),
    ("NRT", "Tokyo", 35.68, 139.69),
    ("ICN", "Seoul", 37.57, 126.98),
    ("SYD", "Sydney", -33.87, 151.21),
];

fn prefers_reduced_motion() -> bool {
    if std::env::var_os("GALLERY_REDUCED_MOTION").is_some() {
        return true;
    }
    let mut args = std::env::args();
    while let Some(arg) = args.next() {
        if arg == "--prefer" && args.next().is_some_and(|v| v.contains("reduce-motion")) {
            return true;
        }
        if arg.starts_with("--prefer=") && arg.contains("reduce-motion") {
            return true;
        }
    }
    false
}

/// The Cloudflare availability locations globe.
pub fn globe(s: &crate::State, k: &'static Theme) -> El {
    let markers = AVAILABILITY_LOCATIONS
        .iter()
        .map(|&(name, description, latitude, longitude)| GlobeMarker::new(name, longitude, latitude).description(description));
    let globe = GlobeMap::new(&s.pages.maps.globe, state)
        .markers(markers)
        .land_color(k.text_inactive)
        .land_hatch_spacing(8.0)
        .ocean_color(Color::TRANSPARENT)
        .show_graticule(true)
        .marker_color(k.brand)
        .marker_radius(8.0)
        .auto_rotate(true)
        .aria_label("Cloudflare availability locations")
        .is_dark_mode(k.dark)
        .reduced_motion(prefers_reduced_motion())
        .build(k);
    el().max_w(576.0).w(300.0).max_w_frac(1.0).child(globe)
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    vec![("Cloudflare Availability Locations", globe(s, k))]
}
