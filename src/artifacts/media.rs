//! The audio and video player of the Artifacts block.
//!
//! The block keeps one [`Player`] for each open audio or video file, in [`MediaMemory`]. A player loads its length and
//! its first picture when the block draws it, and plays only when the person presses Play. The controls copy Chrome's
//! own `<audio controls>` and `<video controls>`, which Kumo leaves to the browser.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use rune::{
    Anim, BoolHandler, Color, Curve, Drag, DragHandler, Easing, El, Family, Icon, Key, KeyEvent, KeyHandler,
    MediaSource, MediaStream, Phase, Player, PlayerState, PointerHandler, StepPosition, SurfaceFit, TextStyle, Tx,
    TxHandler, col, el, row, text,
};

use super::labels::Labels;
use super::previews::{PreviewError, PreviewInput, data_url_bytes, render_file_card};
use crate::base::{On, PRESS_DOWN, PRESS_UP, focus_ring, glyph};
use crate::dropdown::{Dropdown, DropdownItem, Submenu};
use crate::icons;
use crate::theme::Theme;

/// Seconds between two frames of the player while it plays or loads.
const FRAME: Duration = Duration::from_millis(33);

/// Seconds that a request for a build may wait before the block counts as gone.
const IDLE_SECONDS: f64 = 0.5;

/// Seconds that the video's controls stay up after the pointer rests while it plays. Chrome fades them after about 2.5.
const REST_SECONDS: f64 = 2.5;

/// Seconds that the Left and Right keys move the playback position.
const KEY_SEEK: f64 = 5.0;

/// The speeds the menu offers, as Chrome does.
const SPEEDS: [f32; 8] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

/// The width of the audio bar, `max-w-xl` in Kumo.
const AUDIO_WIDTH: f32 = 576.0;

/// The width of the video, `max-w-3xl` in Kumo.
const VIDEO_WIDTH: f32 = 768.0;

/// The window height the video assumes when Rune has not measured the window yet, in points.
const DEFAULT_WINDOW_HEIGHT: f32 = 768.0;

/// The share of the window height that the video may take. Kumo uses `70vh`.
const VIDEO_WINDOW_SHARE: f32 = 0.7;

/// The audio bar's height. Chrome draws it 54 points tall.
const BAR_HEIGHT: f32 = 54.0;
/// A button and the rail's box. Chrome uses 32 points.
const BUTTON: f32 = 32.0;
/// A button of the video's controls. Chrome uses 48 points.
const VIDEO_BUTTON: f32 = 48.0;
/// The height of the video's rail. Chrome uses 24 points, with the track at its top.
const VIDEO_RAIL: f32 = 24.0;
/// The height of the video's band of buttons and rail. Chrome uses 72 points.
const VIDEO_BAND: f32 = 72.0;
/// The height of the shade under the video's controls. Chrome uses 112 points.
const VIDEO_SHADE: f32 = 112.0;
/// A button's icon. Chrome draws its 24-unit icon at 24 points.
const ICON: f32 = 24.0;
/// The height of a track. Chrome uses 4 points.
const TRACK_HEIGHT: f32 = 4.0;
/// The thumb of a slider. Chrome uses 12 points.
const KNOB: f32 = 12.0;
/// The space before the track in a rail or in the open volume slider. Chrome uses 16 points.
const TRACK_INSET: f32 = 16.0;
/// The width of the volume slider when open: the 16 points before its track and the 52-point track.
const VOLUME_SLIDER_OPEN: f32 = 68.0;
/// The space between the play button and the current time, in points.
const AFTER_PLAY: f32 = 5.0;
/// The length of the width and opacity changes of the volume group and of the thumb. Chrome uses 0.3 seconds.
const MOTION: f32 = 0.3;
/// The length of the step that shows the open volume slider. Chrome uses 0.28 seconds.
const SLIDER_STEP: f32 = 0.28;

/// Whether a file is an audio file or a video file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MediaKind {
    Audio,
    Video,
}

/// Each open file keeps one player here, by file path and address.
pub(crate) struct MediaMemory {
    entries: RefCell<HashMap<(String, String), Rc<MediaEntry>>>,
    /// The number of polls so far. Builds that follow a poll draw with its number.
    frame: Cell<u64>,
    /// Whether a block build finished since the last poll.
    built: Cell<bool>,
    /// The clock of the poll that asked for a build, until a build finishes.
    asked_at: Cell<Option<f64>>,
}

/// One open file: its player and the controls' state that the app keeps between frames.
pub(crate) struct MediaEntry {
    kind: MediaKind,
    key: String,
    player: Player,
    /// The build that drew it last.
    drawn: Cell<u64>,
    /// What the controls showed at the last poll. A change asks the app to build again.
    shown: Cell<Shown>,
    menu_open: Cell<bool>,
    /// Whether the video fills the window, as set by `set_full_screen`.
    full_screen: Cell<bool>,
    /// The tallest window seen while full screen. A window that ends well below it means the system left full screen.
    full_peak: Cell<Option<(f32, f32)>>,
    volume_open: Cell<bool>,
    /// Whether the pointer is over the rail. Its thumb shows then.
    rail_hover: Cell<bool>,
    /// The time under a dragged rail, in seconds.
    scrub: Cell<Option<f64>>,
    /// Set by a pointer move over the picture; the next poll turns it into `moved_at`.
    moved: Cell<bool>,
    moved_at: Cell<f64>,
}

/// The controls' state, as the poll compares it with the last poll. Times are whole milliseconds.
#[derive(Clone, Copy, Default, PartialEq)]
struct Shown {
    state: u8,
    playing: bool,
    time_ms: i64,
    length_ms: i64,
    volume_pct: i64,
    muted: bool,
    rate_pct: i64,
    controls: bool,
    menu: bool,
    volume_open: bool,
    rail_hover: bool,
    scrubbing: bool,
    picture_in_picture: bool,
}

impl Default for MediaMemory {
    fn default() -> MediaMemory {
        MediaMemory {
            entries: RefCell::new(HashMap::new()),
            frame: Cell::new(0),
            built: Cell::new(false),
            asked_at: Cell::new(None),
        }
    }
}

impl MediaMemory {
    /// The player of a file, made by `make` the first time. It is marked as drawn by the build that runs now.
    fn draw(
        &self,
        path: &str,
        url: &str,
        make: impl FnOnce() -> Option<Player>,
        kind: MediaKind,
    ) -> Option<Rc<MediaEntry>> {
        let mut entries = self.entries.borrow_mut();
        let key = (path.to_owned(), url.to_owned());
        if !entries.contains_key(&key) {
            let player = make()?;
            player.preload();
            let entry = MediaEntry::new(kind, path, player);
            entries.insert(key.clone(), Rc::new(entry));
        }
        let entry = Rc::clone(entries.get(&key)?);
        entry.drawn.set(self.frame.get());
        Some(entry)
    }

    /// Notes that a block build finished. The view may build more than once in a frame, so the players are not
    /// dropped here: the next poll does that, once.
    pub(crate) fn finish_build(&self) {
        self.built.set(true);
        self.asked_at.set(None);
    }

    /// Updates the controls and asks the app to build again when they changed. A playing player asks for frames.
    /// After a build, a player that the last frame did not draw is paused and dropped, so that a file the person has
    /// left makes no sound. When the app does not build for [`IDLE_SECONDS`] after such a request, the block is gone:
    /// its playing players are paused and dropped.
    pub(crate) fn poll(&self, clock: f64, tx: &mut Tx) -> bool {
        let frame = self.frame.get() + 1;
        self.frame.set(frame);
        let swept = self.built.replace(false);
        let stalled = self.asked_at.get().is_some_and(|asked| clock - asked > IDLE_SECONDS);
        let mut changed = false;
        self.entries.borrow_mut().retain(|_, entry| {
            if swept && entry.drawn.get() + 1 < frame {
                entry.player.pause();
                return false;
            }
            if stalled && entry.player.is_playing() {
                entry.player.pause();
                return false;
            }
            if entry.moved.replace(false) {
                entry.moved_at.set(clock);
            }
            let shown = entry.snapshot(clock);
            if entry.shown.get() != shown {
                entry.shown.set(shown);
                changed = true;
            }
            if shown.playing || shown.state == STATE_LOADING {
                tx.wake_after(FRAME);
            }
            true
        });
        if changed && self.asked_at.get().is_none() {
            self.asked_at.set(Some(clock));
        }
        changed
    }
}

const STATE_LOADING: u8 = 0;

impl MediaEntry {
    fn new(kind: MediaKind, path: &str, player: Player) -> MediaEntry {
        MediaEntry {
            kind,
            key: format!("media-{path}"),
            player,
            drawn: Cell::new(0),
            shown: Cell::new(Shown::default()),
            menu_open: Cell::new(false),
            full_screen: Cell::new(false),
            full_peak: Cell::new(None),
            volume_open: Cell::new(false),
            rail_hover: Cell::new(false),
            scrub: Cell::new(None),
            moved: Cell::new(false),
            moved_at: Cell::new(0.0),
        }
    }

    fn snapshot(&self, clock: f64) -> Shown {
        let playing = self.player.is_playing();
        let length = self.player.duration().filter(|d| *d > 0.0).unwrap_or(0.0);
        let time = self.shown_time(length);
        Shown {
            state: state_tag(&self.player.state()),
            playing,
            time_ms: (time * 1000.0).round() as i64,
            length_ms: (length * 1000.0).round() as i64,
            volume_pct: (f64::from(self.player.volume()) * 100.0).round() as i64,
            muted: self.player.muted(),
            rate_pct: (f64::from(self.player.rate()) * 100.0).round() as i64,
            controls: self.kind == MediaKind::Audio || !playing || clock - self.moved_at.get() <= REST_SECONDS,
            menu: self.menu_open.get(),
            volume_open: self.volume_open.get(),
            rail_hover: self.rail_hover.get(),
            scrubbing: self.scrub.get().is_some(),
            picture_in_picture: self.player.is_picture_in_picture(),
        }
    }

    /// The position the bar shows: the dragged rail, or the player's clock. It stays between 0 and the length.
    fn shown_time(&self, length: f64) -> f64 {
        if length <= 0.0 {
            return 0.0;
        }
        self.scrub.get().unwrap_or_else(|| self.player.time()).clamp(0.0, length)
    }

    fn toggle(&self) {
        if self.player.is_playing() { self.player.pause() } else { self.player.play() }
    }
}

fn state_tag(state: &PlayerState) -> u8 {
    match state {
        PlayerState::Loading => STATE_LOADING,
        PlayerState::Ready => 1,
        PlayerState::Playing => 2,
        PlayerState::Ended => 3,
        PlayerState::Failed(_) => 4,
        _ => 5,
    }
}

/// Makes a player for a file. A data URL becomes a byte stream; any other address is played from the address.
fn new_player(path: &str, url: &str, kind: MediaKind) -> Option<Player> {
    let player = if let Some(bytes) = data_url_bytes(url) {
        let mime = url.strip_prefix("data:").and_then(|rest| rest.split(';').next()).unwrap_or_default();
        let ext = path.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).unwrap_or_default();
        let stream = MediaStream::from_bytes(Arc::<[u8]>::from(bytes), mime, ext);
        match kind {
            MediaKind::Audio => Player::audio_stream(stream),
            MediaKind::Video => Player::stream(stream),
        }
    } else {
        let source = MediaSource::from(url.to_owned());
        match kind {
            MediaKind::Audio => Player::audio(source),
            MediaKind::Video => Player::new(source),
        }
    };
    if kind == MediaKind::Video {
        player.set_muted(false);
    }
    Some(player)
}

/// Draws an audio or video file, or the file card when the system cannot play it.
pub(super) fn render(input: &PreviewInput, kind: MediaKind) -> Result<El, PreviewError> {
    let Some(url) = input.url else { return render_file_card(input) };
    let memory = &input.ui.artifacts.media;
    let Some(entry) = memory.draw(input.path, url, || new_player(input.path, url, kind), kind) else {
        return render_file_card(input);
    };
    if matches!(entry.player.state(), PlayerState::Failed(_)) {
        return render_file_card(input);
    }
    let k = input.theme;
    let panel = col().key(format!("{}-panel", entry.key)).w_full().items_center().fill(k.recessed);
    Ok(match kind {
        MediaKind::Audio => panel.px(24.0).py(40.0).child(audio_bar(&entry, input, k)),
        MediaKind::Video => panel.padding(24.0).child(video_frame(&entry, input, k)),
    })
}

/// The look of one Chrome control set: the audio bar, or the controls over a video.
#[derive(Clone, Copy)]
struct Look {
    /// The size of a button. Chrome's icon is 24 points in it.
    button: f32,
    /// The colour of the icons.
    icon: Color,
    /// The colour of the times.
    time: Color,
    /// The played part of a track, and the thumb.
    played: Color,
    /// The rest of a track once the file has loaded.
    buffered: Color,
    /// The rest of a track before the file has loaded.
    unbuffered: Color,
    /// The height of the rail's box.
    rail: f32,
    /// Whether the track sits at the top of the rail's box, as it does under a video.
    at_top: bool,
}

/// The look of the audio bar. Chrome draws its controls in `WindowText`, black in light mode and white in dark mode.
fn audio_look(k: &Theme) -> Look {
    Look {
        button: BUTTON,
        icon: ink(k, 1.0),
        time: ink(k, 0.87),
        played: ink(k, 0.87),
        buffered: ink(k, 0.54),
        unbuffered: ink(k, 0.2),
        rail: BUTTON,
        at_top: false,
    }
}

/// The look of the controls over a video. Chrome draws the times and the track in white, and the icons in `Window`,
/// which is white in light mode and near black in dark mode.
fn video_look(k: &Theme) -> Look {
    let white = Color::srgb_u8(255, 255, 255);
    let window = if k.dark { Color::srgb_u8(18, 18, 18) } else { white };
    Look {
        button: VIDEO_BUTTON,
        icon: window,
        time: white,
        played: white,
        buffered: white.alpha(0.54),
        unbuffered: white.alpha(0.3),
        rail: VIDEO_RAIL,
        at_top: true,
    }
}

/// The audio bar. Chrome draws it on the page with no fill, and its controls keep 10 points from each side.
fn audio_bar(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme) -> El {
    let shown = entry.snapshot(input.ui.now);
    let look = audio_look(k);
    row()
        .key(format!("{}-bar", entry.key))
        .w_full()
        .max_w(AUDIO_WIDTH)
        .h(BAR_HEIGHT)
        .items_center()
        .px(10.0)
        .children(audio_parts(entry, input, k, shown, look))
}

/// The parts of the audio bar in order: play, time, rail, length, mute with volume, and the more menu.
fn audio_parts(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme, shown: Shown, look: Look) -> Vec<El> {
    let (time, length) = times(shown);
    vec![
        play_button(entry, input, k, shown, look),
        spacer(AFTER_PLAY),
        time_text(time_label(time, length), look.time),
        rail(entry, input.labels, shown, look),
        volume_group(entry, input, k, shown, look),
        more_menu(entry, input, k, shown, look),
    ]
}

/// The video picture. Chrome's small controls sit over its lower 112 points, which fade with a 0.25 second ease when
/// the pointer rests. A press on the picture plays or pauses it. In full screen the picture moves to a layer over the
/// window, and its place keeps a black box.
fn video_frame(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme) -> El {
    let (w, h) = entry.player.natural_size().unwrap_or((16, 9));
    let ratio = w as f32 / h as f32;
    let max_height = window_height() * VIDEO_WINDOW_SHARE;
    let window = rune::memo::window_size();
    if entry.full_screen.get() {
        let peak = entry.full_peak.get();
        if window_left_full_screen(window, peak) {
            entry.full_screen.set(false);
            entry.full_peak.set(None);
        } else {
            entry.full_peak.set(tallest(window, peak));
        }
    }
    if entry.full_screen.get() {
        let overlay = full_screen_layer(entry, input, k);
        input.layer.borrow_mut().push(overlay);
        return el()
            .key(format!("{}-frame", entry.key))
            .w_full()
            .max_w(VIDEO_WIDTH)
            .max_h(max_height)
            .aspect_ratio(ratio)
            .fill(Color::srgb_u8(0, 0, 0));
    }
    picture(entry, input, k).w_full().max_w(VIDEO_WIDTH).max_h(max_height).aspect_ratio(ratio)
}

/// The picture over the whole window. Escape leaves full screen, and the layer takes focus when it opens.
fn full_screen_layer(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme) -> El {
    let escape = {
        let entry = Rc::clone(entry);
        KeyHandler::from_erased(move |_s, ev: &KeyEvent, tx| {
            if ev.key != Key::Escape {
                return false;
            }
            set_full_screen(&entry, false, tx);
            true
        })
    };
    el().key(format!("{}-full-screen", entry.key))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::srgb_u8(0, 0, 0))
        .focusable(true)
        .on_key_handler(escape)
        .child(picture(entry, input, k).w_full().h_full())
}

/// The picture with its controls, at the size its caller gives it.
fn picture(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme) -> El {
    let shown = entry.snapshot(input.ui.now);
    let look = video_look(k);
    let toggle = {
        let entry = Rc::clone(entry);
        TxHandler::from_erased(move |_s, tx| {
            entry.toggle();
            poke(tx);
        })
    };
    let moved = {
        let entry = Rc::clone(entry);
        PointerHandler::from_erased(move |_s, _p, tx| {
            entry.moved.set(true);
            poke(tx);
            tx.live_only();
        })
    };
    let band = col().key(format!("{}-band", entry.key)).w_full().h(VIDEO_BAND).children([
        row().w_full().h(look.button).items_center().children(video_buttons(entry, input, k, shown, look)),
        row().w_full().h(look.rail).children([rail(entry, input.labels, shown, look)]),
    ]);
    let shade = col()
        .key(format!("{}-shade", entry.key))
        .w_full()
        .h(VIDEO_SHADE)
        .justify_end()
        .linear_gradient(PI, shade_stops())
        .child(band);
    let bar = col()
        .key(format!("{}-bar", entry.key))
        .w_full()
        .h_full()
        .justify_end()
        .animated_changes()
        .opacity(if shown.controls { 1.0 } else { 0.0 })
        .opacity_motion(Anim::new(Curve::tween(0.25, Easing::EASE)))
        .child(shade);
    el().key(format!("{}-picture", entry.key))
        .role("group")
        .label(input.path.to_owned())
        .video(&entry.player, SurfaceFit::Fit)
        .on_press(toggle)
        .on_pointer_move_local_handler(moved)
        .child(bar)
}

/// The buttons of the video's controls in order: play, time, length, a flexible gap, mute with volume, and the menu.
fn video_buttons(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme, shown: Shown, look: Look) -> Vec<El> {
    let (time, length) = times(shown);
    vec![
        play_button(entry, input, k, shown, look),
        time_text(time_label(time, length), look.time),
        el().grow(1.0),
        volume_group(entry, input, k, shown, look),
        more_menu(entry, input, k, shown, look),
    ]
}

/// The stops of Chrome's shade over the video: black that grows from transparent at the top of the 112 points to
/// opaque at the bottom.
fn shade_stops() -> Vec<(f32, Color)> {
    const STOPS: [(f32, f32); 16] = [
        (0.0, 0.0),
        (8.1, 0.01),
        (15.5, 0.047),
        (22.5, 0.106),
        (29.0, 0.176),
        (35.3, 0.26),
        (41.2, 0.353),
        (47.1, 0.45),
        (52.9, 0.55),
        (58.8, 0.647),
        (64.7, 0.74),
        (71.0, 0.824),
        (77.5, 0.894),
        (84.5, 0.953),
        (91.9, 0.99),
        (100.0, 1.0),
    ];
    STOPS.iter().map(|(at, alpha)| (at / 100.0, Color::srgb_u8(0, 0, 0).alpha(*alpha))).collect()
}

/// The current time and the length, in seconds. The bar shows zero when the player has no length.
fn times(shown: Shown) -> (f64, f64) {
    (shown.time_ms as f64 / 1000.0, shown.length_ms as f64 / 1000.0)
}

/// The current time and the length as one text, as Chrome writes them: `0:01 / 0:06`.
fn time_label(time: f64, length: f64) -> String {
    format!("{} / {}", clock_text(time), clock_text(length))
}

/// A time as the bar shows it: Chrome's 14-point Helvetica on 20 points.
fn time_text(text_: String, color: Color) -> El {
    text(text_).font(time_style()).color(color)
}

/// Chrome's time text. Chrome asks for Roboto and draws it in Helvetica on macOS.
fn time_style() -> TextStyle {
    TextStyle::new(14.0, 400.0).lh(20.0).family(Family::Named("Helvetica"))
}

/// Black or white at the given opacity, as the controls of the audio bar use.
fn ink(k: &Theme, alpha: f32) -> Color {
    let rgb = if k.dark { Color::srgb_u8(255, 255, 255) } else { Color::srgb_u8(0, 0, 0) };
    rgb.alpha(alpha)
}

/// A gap of fixed width between two parts of the bar.
fn spacer(width: f32) -> El {
    el().w(width)
}

/// Asks the app to build again on the next frame, after a handler changed the controls.
fn poke(tx: &mut Tx) {
    tx.wake_after(Duration::ZERO);
}

/// Enters or leaves full screen for a player. Entering moves focus to the layer, so Escape reaches it.
fn set_full_screen(entry: &MediaEntry, full: bool, tx: &mut Tx) {
    entry.full_screen.set(full);
    tx.set_full_screen(full);
    if full {
        tx.focus(format!("{}-full-screen", entry.key), true);
    }
    poke(tx);
}

/// Points the window may lose from its tallest full-screen height before the video takes it as the system leaving full
/// screen. A few points of change do not count.
const FULL_SCREEN_SHRINK: f32 = 16.0;

/// Whether the window ends more than `FULL_SCREEN_SHRINK` points below the tallest height it had in full screen.
fn window_left_full_screen(now: Option<(f32, f32)>, peak: Option<(f32, f32)>) -> bool {
    matches!((now, peak), (Some((_, h)), Some((_, peak_h))) if h < peak_h - FULL_SCREEN_SHRINK)
}

/// The larger of the two windows by height. A missing size takes the other.
fn tallest(now: Option<(f32, f32)>, peak: Option<(f32, f32)>) -> Option<(f32, f32)> {
    match (now, peak) {
        (Some(a), Some(b)) => Some(if a.1 >= b.1 { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// The height of the window in points, or the default when Rune has not measured the window.
fn window_height() -> f32 {
    rune::memo::window_size().map_or(DEFAULT_WINDOW_HEIGHT, |(_, h)| h)
}

/// `m:ss`, or `h:mm:ss` from an hour on, as Chrome writes it. A negative time shows as zero.
fn clock_text(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u64;
    let (hours, minutes, secs) = (total / 3600, total % 3600 / 60, total % 60);
    if hours > 0 { format!("{hours}:{minutes:02}:{secs:02}") } else { format!("{minutes}:{secs:02}") }
}

/// The play button, which plays or pauses the file.
fn play_button(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme, shown: Shown, look: Look) -> El {
    let labels = input.labels;
    let label = if shown.playing { labels.media_pause.clone() } else { labels.media_play.clone() };
    let icon = if shown.playing { &icons::PAUSE } else { &icons::PLAY };
    let entry = Rc::clone(entry);
    control_button(format!("{}-play", entry.key), label, icon, look, k).on_press(TxHandler::from_erased(
        move |_s, tx| {
            entry.toggle();
            poke(tx);
        },
    ))
}

fn control_button(key: String, label: String, icon: &'static Icon, look: Look, k: &Theme) -> El {
    let button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(look.button, look.button)
        .radius(look.button / 2.0)
        .center()
        .hover_fill(Color::srgb_u8(32, 33, 36).alpha(0.06))
        .hover_motion(Anim::new(Curve::tween(0.25, Easing::EASE)), Anim::new(Curve::tween(0.25, Easing::EASE)))
        .press_fill(Color::srgb_u8(32, 33, 36).alpha(0.14))
        .press_scale(0.92)
        .press_motion(PRESS_DOWN, PRESS_UP)
        .child(glyph(icon, ICON, look.icon));
    focus_ring(button, k)
}

/// Where the thumb of a slider sits, and how far the track is inset.
#[derive(Clone, Copy)]
struct Seek {
    /// Whether the file has loaded, so the rest of the track counts as buffered.
    loaded: bool,
    /// Whether the thumb shows.
    thumb: bool,
    /// The space before and after the track, in points.
    inset: (f32, f32),
    /// The height of the slider's box.
    height: f32,
    /// Whether the track sits at the top of the box.
    at_top: bool,
}

/// A slider with its track and thumb, drawn as Chrome draws a media control. The played part, the buffered part and
/// the rest use the colours of `look`. The thumb is 12 points and fades in over 0.3 seconds. Its centre sits on the
/// track, so the centre is `fraction * (width - KNOB) + KNOB / 2`.
fn slider(
    key: String,
    label: String,
    (value, max): (f64, f64),
    value_text: String,
    handlers: (DragHandler, KeyHandler),
    look: Look,
    seek: Seek,
) -> El {
    let fraction = if max > 0.0 { (value / max).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let (drag, keys) = handlers;
    let rest = if seek.loaded { look.buffered } else { look.unbuffered };
    let (left, right) = seek.inset;
    let track = row().w_full().h_full().pl(left).pr(right);
    let track = if seek.at_top { track.items_start() } else { track.items_center() };
    el().key(key)
        .role("slider")
        .label(label)
        .focusable(true)
        .h(seek.height)
        .range_value(value, 0.0, max.max(1e-6))
        .a11y_value(value_text)
        .on_drag_handler(drag)
        .on_key_handler(keys)
        .child(
            track.children([
                el().h(TRACK_HEIGHT).grow(fraction).radius(TRACK_HEIGHT / 2.0).fill(look.played),
                el().size(KNOB, KNOB)
                    .radius(KNOB / 2.0)
                    .fill(look.played)
                    .offset(0.0, if seek.at_top { -(KNOB - TRACK_HEIGHT) / 2.0 } else { 0.0 })
                    .animated_changes()
                    .opacity(if seek.thumb { 1.0 } else { 0.0 })
                    .opacity_motion(Anim::new(Curve::tween(MOTION, Easing::EASE))),
                el().h(TRACK_HEIGHT).grow(1.0 - fraction).radius(TRACK_HEIGHT / 2.0).fill(rest),
            ]),
        )
}

/// The rail that moves through the file. Dragging it seeks, and the arrow keys move by 5 seconds.
fn rail(entry: &Rc<MediaEntry>, labels: &Labels, shown: Shown, look: Look) -> El {
    let (time, length) = times(shown);
    let scrubber = match entry.kind {
        MediaKind::Audio => labels.media_scrubber_audio.clone(),
        MediaKind::Video => labels.media_scrubber_video.clone(),
    };
    let hovered = Rc::clone(entry);
    let hover = BoolHandler::from_erased(move |_s, inside, tx| {
        hovered.rail_hover.set(inside);
        poke(tx);
    });
    let drag = {
        let entry = Rc::clone(entry);
        DragHandler::from_erased(move |_s, d: &mut Drag, tx: &mut Tx| {
            let Some(length) = entry.player.duration().filter(|len| *len > 0.0) else { return };
            let travel = (d.w - 2.0 * TRACK_INSET - KNOB).max(1.0);
            let target = f64::from(((d.x - TRACK_INSET - KNOB / 2.0) / travel).clamp(0.0, 1.0)) * length;
            match d.phase {
                Phase::Down => {
                    d.data = entry.player.time() as f32;
                    entry.scrub.set(Some(target));
                    entry.player.seek_fast(target);
                }
                Phase::Move => {
                    entry.scrub.set(Some(target));
                    entry.player.seek_fast(target);
                }
                Phase::Up => {
                    entry.scrub.set(None);
                    entry.player.seek(if d.cancelled() { f64::from(d.data) } else { target });
                }
            }
            poke(tx);
        })
    };
    let keys = {
        let entry = Rc::clone(entry);
        KeyHandler::from_erased(move |_s, ev: &KeyEvent, tx| {
            let Some(length) = entry.player.duration().filter(|len| *len > 0.0) else { return false };
            let to = match &ev.key {
                Key::Left => entry.player.time() - KEY_SEEK,
                Key::Right => entry.player.time() + KEY_SEEK,
                Key::Home => 0.0,
                Key::End => length,
                _ => return false,
            };
            entry.player.seek(to.clamp(0.0, length));
            poke(tx);
            true
        })
    };
    let seek = Seek {
        loaded: shown.state != STATE_LOADING,
        thumb: shown.rail_hover || shown.scrubbing,
        inset: (TRACK_INSET, TRACK_INSET),
        height: look.rail,
        at_top: look.at_top,
    };
    slider(
        format!("{}-rail", entry.key),
        scrubber,
        (time, length),
        format!("{} / {}", clock_text(time), clock_text(length)),
        (drag, keys),
        look,
        seek,
    )
    .grow(1.0)
    .on_hover_change_handler(hover)
}

/// The mute button and the volume slider that opens to its left. The mute button stays in place while the slider
/// opens.
fn volume_group(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme, shown: Shown, look: Look) -> El {
    let labels = input.labels;
    let hovered = Rc::clone(entry);
    let hover = BoolHandler::from_erased(move |_s, inside, tx| {
        hovered.volume_open.set(inside);
        poke(tx);
    });
    let mute = {
        let entry = Rc::clone(entry);
        let label = if shown.muted { labels.media_unmute.clone() } else { labels.media_mute.clone() };
        let icon = if shown.muted { &icons::SPEAKER_X } else { &icons::SPEAKER_HIGH };
        control_button(format!("{}-mute", entry.key), label, icon, look, k).on_press(TxHandler::from_erased(
            move |_s, tx| {
                entry.player.set_muted(!entry.player.muted());
                poke(tx);
            },
        ))
    };
    let open = shown.volume_open;
    row()
        .key(format!("{}-volume-group", entry.key))
        .items_center()
        .animated_changes()
        .animated_width(
            if open { look.button + VOLUME_SLIDER_OPEN } else { look.button },
            Anim::new(Curve::tween(MOTION, Easing::EASE)),
        )
        .children([volume_slider(entry, labels, shown, look), mute])
        .on_hover_change_handler(hover)
}

fn volume_slider(entry: &Rc<MediaEntry>, labels: &Labels, shown: Shown, look: Look) -> El {
    let volume = if shown.muted { 0.0 } else { shown.volume_pct as f64 / 100.0 };
    let drag = {
        let entry = Rc::clone(entry);
        DragHandler::from_erased(move |_s, d: &mut Drag, tx: &mut Tx| {
            let travel = (d.w - TRACK_INSET - KNOB).max(1.0);
            let volume = ((d.x - TRACK_INSET - KNOB / 2.0) / travel).clamp(0.0, 1.0);
            entry.player.set_volume(volume);
            entry.player.set_muted(volume <= 0.0);
            poke(tx);
        })
    };
    let keys = {
        let entry = Rc::clone(entry);
        KeyHandler::from_erased(move |_s, ev: &KeyEvent, tx| {
            let volume = match &ev.key {
                Key::Up | Key::Right => (entry.player.volume() + 0.1).min(1.0),
                Key::Down | Key::Left => (entry.player.volume() - 0.1).max(0.0),
                _ => return false,
            };
            entry.player.set_volume(volume);
            entry.player.set_muted(volume <= 0.0);
            poke(tx);
            true
        })
    };
    let open = shown.volume_open;
    let seek = Seek { loaded: true, thumb: open, inset: (TRACK_INSET, 0.0), height: look.button, at_top: false };
    slider(
        format!("{}-volume", entry.key),
        labels.media_volume.clone(),
        (volume, 1.0),
        format!("{}%", shown.volume_pct),
        (drag, keys),
        look,
        seek,
    )
    .focusable(open)
    .animated_changes()
    .animated_width(if open { VOLUME_SLIDER_OPEN } else { 0.0 }, Anim::new(Curve::tween(MOTION, Easing::EASE)))
    .opacity(if open { 1.0 } else { 0.0 })
    .opacity_motion(Anim::new(Curve::tween(SLIDER_STEP, Easing::Steps(1, StepPosition::End))))
}

fn more_menu(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme, shown: Shown, look: Look) -> El {
    let labels = input.labels;
    let toggle: On<bool> = {
        let entry = Rc::clone(entry);
        Rc::new(move |open| {
            let entry = Rc::clone(&entry);
            TxHandler::from_erased(move |_s, tx| {
                entry.menu_open.set(open);
                poke(tx);
            })
        })
    };
    let trigger = control_button(format!("{}-more", entry.key), labels.media_more.clone(), &icons::MEDIA_MORE, look, k);
    let rate = entry.player.rate();
    let speeds = SPEEDS.into_iter().map(|speed| {
        let entry = Rc::clone(entry);
        let name = if speed == 1.0 { labels.media_speed_normal.clone() } else { format!("{speed}x") };
        DropdownItem::new(name).radio((rate - speed).abs() < 1e-3).on_press(TxHandler::from_erased(move |_s, tx| {
            entry.player.set_rate(speed);
            poke(tx);
        }))
    });
    let speed_submenu = Submenu::new().label(labels.media_playback_speed.clone()).radio_group(speeds);
    let mut menu = Dropdown::new(input.ui, format!("{}-menu", entry.key), labels.media_more.clone(), shown.menu)
        .on_open_handler(toggle);
    if let Some(download) = input.download {
        menu = menu
            .item(DropdownItem::new(labels.download.clone()).icon(&icons::MEDIA_DOWNLOAD).on_press(download.clone()));
    }
    menu =
        menu.submenu(DropdownItem::new(labels.media_playback_speed.clone()).icon(&icons::MEDIA_SPEED), speed_submenu);
    if entry.kind == MediaKind::Video {
        let (label, icon) = if entry.full_screen.get() {
            (labels.media_exit_full_screen.clone(), &icons::FULLSCREEN_EXIT)
        } else {
            (labels.media_full_screen.clone(), &icons::FULLSCREEN)
        };
        let entry = Rc::clone(entry);
        menu = menu.item(DropdownItem::new(label).icon(icon).on_press(TxHandler::from_erased(move |_s, tx| {
            let full = !entry.full_screen.get();
            set_full_screen(&entry, full, tx);
        })));
    }
    if entry.kind == MediaKind::Video && entry.player.can_enter_picture_in_picture() {
        let entry = Rc::clone(entry);
        menu = menu.item(
            DropdownItem::new(labels.media_picture_in_picture.clone()).icon(&icons::PICTURE_IN_PICTURE).on_press(
                TxHandler::from_erased(move |_s, tx| {
                    if entry.player.is_picture_in_picture() {
                        entry.player.exit_picture_in_picture();
                    } else {
                        entry.player.request_picture_in_picture();
                    }
                    poke(tx);
                }),
            ),
        );
    }
    menu.build(trigger, k, &mut input.layer.borrow_mut())
}
