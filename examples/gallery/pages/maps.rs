use std::rc::Rc;

use kumo_rune::{BubbleMap, ChoroplethMap, MapGeoJson, MapTooltip, Theme, format_number};
use rune::{Color, El};

use super::Demos;

pub struct State {
    world: Rc<MapGeoJson>,
}

impl Default for State {
    fn default() -> State {
        State { world: Rc::new(MapGeoJson::parse_compact(include_str!("../assets/world.txt"))) }
    }
}

struct Colo {
    city: &'static str,
    lat: f64,
    lon: f64,
    requests: f64,
}

const COLOS: &[Colo] = &[
    Colo { city: "San Francisco", lat: 37.77, lon: -122.42, requests: 1600.0 },
    Colo { city: "New York", lat: 40.71, lon: -74.0, requests: 980.0 },
    Colo { city: "São Paulo", lat: -23.55, lon: -46.63, requests: 540.0 },
    Colo { city: "London", lat: 51.5, lon: -0.12, requests: 1500.0 },
    Colo { city: "Lagos", lat: 6.52, lon: 3.38, requests: 320.0 },
    Colo { city: "Frankfurt", lat: 50.11, lon: 8.68, requests: 760.0 },
    Colo { city: "Mumbai", lat: 19.07, lon: 72.87, requests: 640.0 },
    Colo { city: "Singapore", lat: 1.35, lon: 103.82, requests: 880.0 },
    Colo { city: "Tokyo", lat: 35.68, lon: 139.69, requests: 1100.0 },
    Colo { city: "Sydney", lat: -33.86, lon: 151.21, requests: 410.0 },
];

struct CfLocation {
    city: &'static str,
    iata: &'static str,
    lat: f64,
    lon: f64,
}

const CLOUDFLARE_LOCATIONS: &[CfLocation] = &[
    CfLocation { city: "San Francisco", iata: "SFO", lat: 37.77, lon: -122.42 },
    CfLocation { city: "Los Angeles", iata: "LAX", lat: 34.05, lon: -118.24 },
    CfLocation { city: "Seattle", iata: "SEA", lat: 47.61, lon: -122.33 },
    CfLocation { city: "Dallas", iata: "DFW", lat: 32.78, lon: -96.8 },
    CfLocation { city: "Chicago", iata: "ORD", lat: 41.88, lon: -87.63 },
    CfLocation { city: "Atlanta", iata: "ATL", lat: 33.75, lon: -84.39 },
    CfLocation { city: "Miami", iata: "MIA", lat: 25.76, lon: -80.19 },
    CfLocation { city: "Ashburn", iata: "IAD", lat: 39.04, lon: -77.49 },
    CfLocation { city: "New York", iata: "EWR", lat: 40.71, lon: -74.01 },
    CfLocation { city: "Toronto", iata: "YYZ", lat: 43.65, lon: -79.38 },
    CfLocation { city: "Mexico City", iata: "MEX", lat: 19.43, lon: -99.13 },
    CfLocation { city: "São Paulo", iata: "GRU", lat: -23.55, lon: -46.63 },
    CfLocation { city: "Buenos Aires", iata: "EZE", lat: -34.6, lon: -58.38 },
    CfLocation { city: "London", iata: "LHR", lat: 51.51, lon: -0.13 },
    CfLocation { city: "Amsterdam", iata: "AMS", lat: 52.37, lon: 4.9 },
    CfLocation { city: "Paris", iata: "CDG", lat: 48.86, lon: 2.35 },
    CfLocation { city: "Frankfurt", iata: "FRA", lat: 50.11, lon: 8.68 },
    CfLocation { city: "Madrid", iata: "MAD", lat: 40.42, lon: -3.7 },
    CfLocation { city: "Milan", iata: "MXP", lat: 45.46, lon: 9.19 },
    CfLocation { city: "Stockholm", iata: "ARN", lat: 59.33, lon: 18.06 },
    CfLocation { city: "Istanbul", iata: "IST", lat: 41.01, lon: 28.98 },
    CfLocation { city: "Dubai", iata: "DXB", lat: 25.2, lon: 55.27 },
    CfLocation { city: "Cairo", iata: "CAI", lat: 30.04, lon: 31.24 },
    CfLocation { city: "Lagos", iata: "LOS", lat: 6.52, lon: 3.38 },
    CfLocation { city: "Johannesburg", iata: "JNB", lat: -26.2, lon: 28.05 },
    CfLocation { city: "Mumbai", iata: "BOM", lat: 19.08, lon: 72.88 },
    CfLocation { city: "Delhi", iata: "DEL", lat: 28.61, lon: 77.21 },
    CfLocation { city: "Singapore", iata: "SIN", lat: 1.35, lon: 103.82 },
    CfLocation { city: "Jakarta", iata: "CGK", lat: -6.21, lon: 106.85 },
    CfLocation { city: "Hong Kong", iata: "HKG", lat: 22.32, lon: 114.17 },
    CfLocation { city: "Tokyo", iata: "NRT", lat: 35.68, lon: 139.69 },
    CfLocation { city: "Seoul", iata: "ICN", lat: 37.57, lon: 126.98 },
    CfLocation { city: "Sydney", iata: "SYD", lat: -33.87, lon: 151.21 },
];

struct CountryTraffic {
    country: &'static str,
    requests: f64,
}

const COUNTRIES: &[CountryTraffic] = &[
    CountryTraffic { country: "United States of America", requests: 4200.0 },
    CountryTraffic { country: "Germany", requests: 3100.0 },
    CountryTraffic { country: "United Kingdom", requests: 2800.0 },
    CountryTraffic { country: "Japan", requests: 2500.0 },
    CountryTraffic { country: "France", requests: 2200.0 },
    CountryTraffic { country: "Brazil", requests: 1700.0 },
    CountryTraffic { country: "India", requests: 1500.0 },
    CountryTraffic { country: "Canada", requests: 1300.0 },
    CountryTraffic { country: "Australia", requests: 1100.0 },
    CountryTraffic { country: "Spain", requests: 900.0 },
    CountryTraffic { country: "Netherlands", requests: 700.0 },
    CountryTraffic { country: "Mexico", requests: 600.0 },
    CountryTraffic { country: "Argentina", requests: 420.0 },
    CountryTraffic { country: "Nigeria", requests: 300.0 },
    CountryTraffic { country: "South Africa", requests: 220.0 },
];

fn fmt_bubble(n: f64) -> String {
    let amount = if n > 1000.0 { format!("{}k", format_number(n / 1000.0)) } else { format_number(n) };
    format!("{amount} requests")
}

fn fmt_choropleth(n: f64) -> String {
    let amount = if n >= 1000.0 { format!("{}k", format_number(n / 1000.0)) } else { format_number(n) };
    format!("{amount} requests")
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let world = Rc::clone(&s.pages.maps.world);
    let cloudflare = BubbleMap::new(&s.ui, "bubble-cloudflare", Rc::clone(&world), CLOUDFLARE_LOCATIONS)
        .lng(|row| row.lon)
        .lat(|row| row.lat)
        .name(|row| row.city.to_owned())
        .value(|_| 1.0)
        .bubble_color(Color::srgb(0xF6821F))
        .min_radius(8.0)
        .max_radius(8.0)
        .tooltip_formatter(|row| MapTooltip::new(row.city).inline(row.iata))
        .build(k);
    let basic = BubbleMap::new(&s.ui, "bubble-basic", Rc::clone(&world), COLOS)
        .lng(|row| row.lon)
        .lat(|row| row.lat)
        .name(|row| row.city.to_owned())
        .value(|row| row.requests)
        .value_format(fmt_bubble)
        .min_radius(8.0)
        .build(k);
    let choropleth = ChoroplethMap::new(&s.ui, "choropleth-basic", Rc::clone(&world), COUNTRIES)
        .name(|row| row.country.to_owned())
        .value(|row| row.requests)
        .value_format(fmt_choropleth)
        .build(k);
    // The docs page's fourth demo is GlobeMap (Cloudflare Availability Locations); it follows here.
    vec![
        ("Cloudflare Locations", cloudflare),
        ("Bubble Map", basic),
        ("Choropleth Map", choropleth),
    ]
}
