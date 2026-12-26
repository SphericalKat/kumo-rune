//! The audio player of the Artifacts block: play and pause, the rail, the volume, mute, and leaving the file.

use std::sync::OnceLock;
use std::time::Duration;

use kumo_rune::artifacts::{
    Artifacts, ArtifactsData, ArtifactsOptions, ArtifactsState, FileContents, FileData, ListResource, Page, RefEntry,
    Refs, Repo, RepoLocation, Resource, TreeEntry, TreeEntryType,
};
use kumo_rune::{Theme, Ui};
use rune::{Cx, El, ElementInfo, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

const FILE: &str = "chime.wav";
const FILE_ROW: &str = "artifacts-tree-row-chime.wav";
const OTHER_ROW: &str = "artifacts-tree-row-README.md";
const RAIL: &str = "audio time scrubber";
const VOLUME: &str = "volume";
const PLAY: &str = "play";
const PAUSE: &str = "pause";
const MUTE: &str = "mute";
const UNMUTE: &str = "unmute";

/// The length of the test file, in seconds.
const LENGTH: f64 = 60.0;
/// The sample rate of the test file.
const RATE: u32 = 8000;
/// The distance that the Left and Right keys move the rail, as in `KEY_SEEK`.
const KEY_SEEK: f64 = 5.0;
/// The distance that the arrow keys move the volume, as in the player.
const VOLUME_STEP: f32 = 0.1;
/// The alpha of the rest of the track once the file has loaded. Before loading it is 0.2.
const LOADED_REST: f32 = 0.54;
/// The height of a track in the player.
const TRACK_HEIGHT: f32 = 4.0;
/// The width of the thumb, which the rail and the volume keep clear of the track ends, as in the player.
const KNOB: f64 = 12.0;
/// Seconds the time may differ from the expected value: the text shows whole seconds, and a seek lands a little late.
const TIME_SLACK: f64 = 1.0;

pub struct State {
    ui: Ui,
    artifacts: ArtifactsState,
}

/// The bar as one frame shows it.
#[derive(Default)]
struct Bar {
    open: bool,
    /// Whether the file has loaded: its track shows the rest of the track at 54%, as the player does after loading.
    loaded: bool,
    play: Option<&'static str>,
    time: Option<f64>,
    length: Option<f64>,
    time_text: Option<String>,
    rail: Option<[f32; 4]>,
    volume: Option<f32>,
    muted: Option<bool>,
}

fn init() -> State {
    // Headless runs create no player until the window's loop would; the test turns playback on.
    rune::media::video::enable_playback();
    let at = RepoLocation::new("docs").namespace("acme").file(FILE);
    let mut artifacts = ArtifactsState::at(Some(at.into()));
    artifacts.sidebar_open = false;
    State { ui: Ui::new(|s: &mut State| &mut s.ui), artifacts }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn wav_bytes() -> Vec<u8> {
    let samples = (RATE as f64 * LENGTH) as u32;
    let mut out = Vec::with_capacity(44 + samples as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + samples).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&samples.to_le_bytes());
    out.resize(44 + samples as usize, 128);
    out
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() / 3 * 4 + 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The test file as a data URL. It is made once, since every view build asks for it.
fn chime_url() -> &'static str {
    static URL: OnceLock<String> = OnceLock::new();
    URL.get_or_init(|| format!("data:audio/wav;base64,{}", base64(&wav_bytes())))
}

fn entries(path: &str) -> Vec<TreeEntry> {
    let entry = |name: &str, kind: TreeEntryType| TreeEntry { name: name.into(), kind };
    match path {
        "" => vec![entry("README.md", TreeEntryType::Blob), entry(FILE, TreeEntryType::Blob)],
        _ => Vec::new(),
    }
}

fn data(state: &ArtifactsState) -> ArtifactsData {
    let mut data = ArtifactsData::default();
    data.repo = Resource::ready(Repo { name: "docs".into(), default_branch: Some("main".into()), ..Repo::default() });
    data.refs = Resource::ready(Refs {
        default_branch: Some("main".into()),
        branches: vec![RefEntry { name: "main".into(), hash: "abc123456789".into() }],
        tags: Vec::new(),
    });
    data.tree = Resource::ready(entries(""));
    data.paths = Resource::ready(vec!["README.md".into(), FILE.into()]);
    data.commits = ListResource::ready(Page::new(Vec::new()));
    data.tokens = ListResource::ready(Page::new(Vec::new()));
    let path = state.repo_location().and_then(|l| l.file.clone()).unwrap_or_else(|| FILE.into());
    data.file = Resource::ready(if path == FILE {
        FileData {
            path,
            file: FileContents { contents: String::new() },
            is_binary: true,
            size: Some(44 + (RATE as f64 * LENGTH) as u64),
            url: Some(chime_url().to_owned()),
            ..FileData::default()
        }
    } else {
        let contents = "# Docs\n\nThe player file is chime.wav.\n".to_owned();
        FileData { path, line_count: Some(3), file: FileContents { contents }, ..FileData::default() }
    });
    data
}

fn options() -> ArtifactsOptions {
    ArtifactsOptions {
        namespaces: vec!["acme".into()],
        can_fork: false,
        has_tokens: false,
        ..ArtifactsOptions::default()
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let mut layer = Vec::new();
    let data = data(&s.artifacts);
    let opts = options();
    let view = Artifacts::new(&s.ui, &s.artifacts, &data, &opts, |s: &mut State| &mut s.artifacts)
        .key("artifacts")
        .width(768.0)
        .viewport_width(768.0)
        .viewport_height(640.0)
        .build(k, &mut layer);
    let page = col().w_full().h_full().padding(8.0).items_start().child(view.h(460.0));
    kumo_rune::root(page, layer)
}

/// Whether a text is a time as the bar writes it: `m:ss` or `h:mm:ss`.
pub fn is_time(text: &str) -> bool {
    parse_time(text).is_some()
}

fn parse_time(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.split(':').collect();
    if !(parts.len() == 2 || parts.len() == 3) || parts.iter().skip(1).any(|p| p.len() != 2) {
        return None;
    }
    let numbers: Option<Vec<f64>> = parts.iter().map(|p| p.parse::<f64>().ok()).collect();
    let numbers = numbers?;
    Some(numbers.iter().fold(0.0, |acc, n| acc * 60.0 + n))
}

fn read(elements: &[ElementInfo]) -> Bar {
    let live = || elements.iter().filter(|e| !e.exiting);
    let button = |name: &str| live().find(|e| e.role == "button" && e.label.as_deref() == Some(name));
    let rail = live().find(|e| e.role == "slider" && e.label.as_deref() == Some(RAIL));
    let slider = live().find(|e| e.role == "slider" && e.label.as_deref() == Some(VOLUME));
    let mut times: Vec<&ElementInfo> = live().filter(|e| e.text.as_deref().and_then(parse_time).is_some()).collect();
    times.sort_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
    let mut bar = Bar { open: rail.is_some(), ..Bar::default() };
    bar.play = [PLAY, PAUSE].into_iter().find(|name| button(name).is_some());
    bar.muted = button(UNMUTE).map(|_| true).or_else(|| button(MUTE).map(|_| false));
    if let [time, length, ..] = times.as_slice() {
        bar.time_text = time.text.clone();
        bar.time = time.text.as_deref().and_then(parse_time);
        bar.length = length.text.as_deref().and_then(parse_time);
    }
    bar.rail = rail.map(|e| e.rect);
    bar.loaded = rail.is_some_and(|rail| {
        let [x, y, w, h] = rail.rect;
        live().any(|e| {
            let [ex, ey, ew, eh] = e.rect;
            eh == TRACK_HEIGHT
                && ex >= x
                && ey >= y
                && ex + ew <= x + w
                && ey + eh <= y + h
                && e.effective_fill.is_some_and(|c| (c.a - LOADED_REST).abs() < 0.02)
        })
    });
    if let Some(slider) = slider {
        bar.volume = volume_of(elements, slider.rect);
    }
    bar
}

/// The volume as the share of the track that is filled. The track is the two thin fills inside the slider.
fn volume_of(elements: &[ElementInfo], [x, y, w, _]: [f32; 4]) -> Option<f32> {
    let mut fills: Vec<[f32; 4]> = elements
        .iter()
        .filter(|e| {
            !e.exiting && e.rect[3] == 4.0 && e.rect[1] >= y && e.rect[0] >= x && e.rect[0] + e.rect[2] <= x + w
        })
        .map(|e| e.rect)
        .collect();
    fills.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let track: f32 = fills.iter().map(|r| r[2]).sum();
    let played = fills.first()?[2];
    (track > 0.0).then(|| (played / track).clamp(0.0, 1.0))
}

fn is_seek(act: &Act) -> bool {
    match act {
        Act::Click(spot) | Act::SlowClick(spot) | Act::Drag(spot, _, _) => spot == RAIL,
        Act::Key(key) => matches!(key.as_str(), "Left" | "Right" | "Home" | "End"),
        _ => false,
    }
}

fn presses_play(act: &Act, before: &Bar, app: &App<State>) -> bool {
    match act {
        Act::Click(spot) | Act::SlowClick(spot) => spot == PLAY || spot == PAUSE,
        Act::Key(key) if key == "Enter" || key == "Space" => {
            app.had_focus(PLAY) || app.had_focus(PAUSE) || before.play.is_some_and(|name| app.had_focus(name))
        }
        _ => false,
    }
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let now = read(&app.rt.elements());
    let before = read(app.before_elements());
    if !now.open {
        return Ok(());
    }
    if let (Some(time), Some(length)) = (now.time, now.length) {
        rule("the-time-stays-between-zero-and-the-length", (0.0..=length).contains(&time), || {
            format!("time {time} with length {length}")
        })?;
    }
    if act.clicked() == Some(FILE_ROW) && app.hit && !before.open {
        rule("coming-back-starts-paused-at-zero", now.play == Some(PLAY) && now.time == Some(0.0), || {
            format!("back on the file: button {:?}, time {:?}", now.play, now.time_text)
        })?;
    }
    if presses_play(act, &before, app) && (app.hit || matches!(act, Act::Key(_))) {
        let flipped = match before.play {
            Some(PLAY) => Some(PAUSE),
            Some(PAUSE) => Some(PLAY),
            _ => None,
        };
        rule("the-play-button-says-what-the-press-did", now.play == flipped, || {
            format!("the button was {:?} and is {:?}, after the press it should be {flipped:?}", before.play, now.play)
        })?;
    }
    if let (Some(PAUSE), Some(PAUSE)) = (now.play, before.play)
        && !is_seek(act)
        && !presses_play(act, &before, app)
        && let (Some(was), Some(time), Some(length)) = (before.time, now.time, now.length)
        && was < length - 0.5
    {
        rule("the-time-runs-while-the-button-says-pause", time > was, || {
            format!("the button says pause, the time stayed at {was} to {time}")
        })?;
    }
    if let (Some(PLAY), Some(PLAY)) = (now.play, before.play)
        && !is_seek(act)
        && !presses_play(act, &before, app)
        && let (Some(was), Some(time)) = (before.time, now.time)
    {
        rule("the-time-stands-still-while-paused", time == was, || {
            format!("the button says play, the time went from {was} to {time}")
        })?;
    }
    if now.play == Some(PLAY) && now.loaded {
        // Paused, nothing may wake the runtime: not the player, and not a timer of the page.
        let wake = app.rt.next_wake();
        rule("a-paused-player-draws-no-frames", wake.is_none(), || {
            format!("paused, and the runtime wakes in {wake:?}")
        })?;
    }
    if let Some(rail) = now.rail
        && let (Some(time), Some(length)) = (now.time, now.length)
        && app.hit
    {
        let centre = rail[0] + rail[2] / 2.0;
        let seek = match act {
            Act::Click(spot) | Act::SlowClick(spot) if spot == RAIL => Some(centre),
            Act::Drag(spot, off, by) if spot == RAIL => Some(centre + *off as f32 + *by as f32),
            _ => None,
        };
        if let Some(x) = seek {
            let share = ((f64::from(x - rail[0]) - KNOB / 2.0) / (f64::from(rail[2]) - KNOB)).clamp(0.0, 1.0);
            let want = share * length;
            rule("a-press-on-the-rail-seeks-to-the-pointer", (time - want).abs() <= TIME_SLACK, || {
                format!("pointer at {share:.2} of the rail, want {want:.1} s, time is {time} s")
            })?;
        }
    }
    if let (Some(was), Some(time), Some(length)) = (before.time, now.time, now.length)
        && app.had_focus(RAIL)
        && let Act::Key(key) = act
    {
        let want = match key.as_str() {
            "Left" => (was - KEY_SEEK).max(0.0),
            "Right" => (was + KEY_SEEK).min(length),
            "Home" => 0.0,
            "End" => length,
            _ => was,
        };
        if want != was || key == "Home" || key == "End" {
            rule("arrow-keys-move-the-rail-by-five-seconds", (time - want).abs() <= TIME_SLACK, || {
                format!("{key} from {was} s, want {want} s, time is {time} s")
            })?;
        }
    }
    if let (Some(was), Some(volume), Some(false)) = (before.volume, now.volume, before.muted)
        && app.had_focus(VOLUME)
        && let Act::Key(key) = act
    {
        let want = match key.as_str() {
            "Up" | "Right" => (was + VOLUME_STEP).min(1.0),
            "Down" | "Left" => (was - VOLUME_STEP).max(0.0),
            _ => was,
        };
        if want != was {
            rule("arrow-keys-move-the-volume-by-a-tenth", (volume - want).abs() <= 0.02, || {
                format!("{key} from {was} to {want}, volume is {volume}")
            })?;
        }
    }
    if let (Some(was), Some(muted)) = (before.muted, now.muted)
        && act.clicked().is_some_and(|spot| spot == MUTE || spot == UNMUTE)
        && app.hit
        && !app.lately_modal()
    {
        rule("the-mute-button-says-what-the-press-did", muted != was, || format!("muted was {was}, now {muted}"))?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "audio-player",
        steps: 16,
        init,
        view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note: |_| {},
        spots: &[FILE_ROW, OTHER_ROW, PLAY, PAUSE, MUTE, UNMUTE, RAIL, VOLUME],
        keys: &["Tab", "BackTab", "Enter", "Space", "Left", "Right", "Up", "Down", "Home"],
        texts: &[],
        pastes: &[],
        waits: &[300, 2000],
        drags: &[(RAIL, 0, 60), (RAIL, -30, 0), (RAIL, 0, -90)],
        wheels: &[],
        check,
    }
}
