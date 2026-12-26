//! The audio and video player of the Artifacts block.
//!
//! The block keeps one [`Player`] for each open audio or video file, in [`MediaMemory`]. A player loads its length and
//! its first picture when the block draws it, and plays only when the person presses Play. The controls copy Chrome's
//! own `<audio controls>` and `<video controls>`, which Kumo leaves to the browser.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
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
use crate::base::{On, focus_ring, glyph};
use crate::dropdown::{Dropdown, DropdownItem, Submenu};
use crate::icons;
use crate::theme::Theme;

/// Seconds between two frames of the player while it plays or loads.
const FRAME: Duration = Duration::from_millis(33);

/// Seconds that a request for a build may wait before the block counts as gone.
const IDLE_SECONDS: f64 = 0.5;

/// Seconds that the video's controls stay up after the pointer rests while it plays.
const REST_SECONDS: f64 = 3.0;

/// Seconds that the Left and Right keys move the playback position.
const KEY_SEEK: f64 = 5.0;

/// The speeds the menu offers, as Chrome does.
const SPEEDS: [f32; 8] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

/// The width of the audio bar, `max-w-xl` in Kumo.
const AUDIO_WIDTH: f32 = 576.0;

/// The width of the video, `max-w-3xl` in Kumo.
const VIDEO_WIDTH: f32 = 768.0;

/// The tallest the video is drawn, in points. Kumo uses `70vh`, which has no equal in Rune's preview.
const VIDEO_MAX_HEIGHT: f32 = 480.0;

/// The audio bar's height. Chrome draws it 54 points tall.
const BAR_HEIGHT: f32 = 54.0;
/// A button and the rail's box. Chrome uses 32 points.
const BUTTON: f32 = 32.0;
/// A button's icon. Chrome draws its 24-unit icon at 24 points.
const ICON: f32 = 24.0;
/// The height of a track. Chrome uses 4 points.
const TRACK_HEIGHT: f32 = 4.0;
/// The thumb of a slider. Chrome uses 12 points.
const KNOB: f32 = 12.0;
/// The space before the track in a rail or in the open volume slider. Chrome uses 16 points.
const TRACK_INSET: f32 = 16.0;
/// The width of the volume group when the slider is open: the slider and the mute button. Chrome uses 100 points.
const VOLUME_OPEN: f32 = 100.0;
/// The width of the volume slider when open: the 16 points before its track and the 52-point track.
const VOLUME_SLIDER_OPEN: f32 = 68.0;
/// The space between the play button and the current time, in points.
const AFTER_PLAY: f32 = 5.0;
/// The space between the current time and the length, in points.
const AFTER_CURRENT: f32 = 4.0;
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

/// The audio bar. Chrome draws it on the page with no fill, and its controls keep 10 points from each side.
fn audio_bar(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme) -> El {
    let shown = entry.snapshot(input.ui.now);
    row()
        .key(format!("{}-bar", entry.key))
        .w_full()
        .max_w(AUDIO_WIDTH)
        .h(BAR_HEIGHT)
        .items_center()
        .px(10.0)
        .children(bar_parts(entry, input, k, shown))
}

fn video_frame(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme) -> El {
    let (w, h) = entry.player.natural_size().unwrap_or((16, 9));
    let shown = entry.snapshot(input.ui.now);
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
        })
    };
    let bar = col().key(format!("{}-bar", entry.key)).w_full().h_full().justify_end().child(
        row()
            .w_full()
            .h(BAR_HEIGHT)
            .items_center()
            .gap(8.0)
            .px(12.0)
            .fill(k.elevated)
            .opacity(if shown.controls { 1.0 } else { 0.0 })
            .children(bar_parts(entry, input, k, shown)),
    );
    el().key(format!("{}-picture", entry.key))
        .role("group")
        .label(input.path.to_owned())
        .w_full()
        .max_w(VIDEO_WIDTH)
        .max_h(VIDEO_MAX_HEIGHT)
        .aspect_ratio(w as f32 / h as f32)
        .radius(10.0)
        .clip_rounded(10.0)
        .video(&entry.player, SurfaceFit::Fit)
        .on_press(toggle)
        .on_pointer_move_local_handler(moved)
        .child(bar)
}

/// The parts of the bar in order: play, time, rail, length, mute with volume, and the more menu.
fn bar_parts(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme, shown: Shown) -> Vec<El> {
    let labels = input.labels;
    let scrubber = match entry.kind {
        MediaKind::Audio => labels.media_scrubber_audio.clone(),
        MediaKind::Video => labels.media_scrubber_video.clone(),
    };
    let length = shown.length_ms as f64 / 1000.0;
    let time = shown.time_ms as f64 / 1000.0;
    let play_label = if shown.playing { labels.media_pause.clone() } else { labels.media_play.clone() };
    let play_icon = if shown.playing { &icons::PAUSE } else { &icons::PLAY };
    let play = {
        let entry = Rc::clone(entry);
        let button = control_button(format!("{}-play", entry.key), play_label, play_icon, k);
        button.on_press(TxHandler::from_erased(move |_s, tx| {
            entry.toggle();
            poke(tx);
        }))
    };
    let mute_label = if shown.muted { labels.media_unmute.clone() } else { labels.media_mute.clone() };
    let mute_icon = if shown.muted { &icons::SPEAKER_X } else { &icons::SPEAKER_HIGH };
    let mute = {
        let entry = Rc::clone(entry);
        control_button(format!("{}-mute", entry.key), mute_label, mute_icon, k).on_press(TxHandler::from_erased(
            move |_s, tx| {
                entry.player.set_muted(!entry.player.muted());
                poke(tx);
            },
        ))
    };
    let volume_group = {
        let hovered = Rc::clone(entry);
        let hover = BoolHandler::from_erased(move |_s, inside, tx| {
            hovered.volume_open.set(inside);
            poke(tx);
        });
        let open = shown.volume_open;
        row()
            .key(format!("{}-volume-group", entry.key))
            .items_center()
            .animated_changes()
            .animated_width(if open { VOLUME_OPEN } else { BUTTON }, Anim::new(Curve::tween(MOTION, Easing::EASE)))
            .children([volume_slider(entry, labels, k, shown), mute])
            .on_hover_change_handler(hover)
    };
    let menu = more_menu(entry, input, k, shown);
    vec![
        play,
        spacer(AFTER_PLAY),
        time_text(time, k),
        spacer(AFTER_CURRENT),
        time_text(length, k),
        rail(entry, &scrubber, k, shown),
        volume_group,
        menu,
    ]
}

/// A time as the bar shows it: Chrome's 14-point Helvetica on 20 points, at 87% of the ink.
fn time_text(seconds: f64, k: &Theme) -> El {
    text(clock_text(seconds)).font(time_style()).color(ink(k, 0.87))
}

/// Chrome's time text. Chrome asks for Roboto and draws it in Helvetica on macOS.
fn time_style() -> TextStyle {
    TextStyle::new(14.0, 400.0).lh(20.0).family(Family::Named("Helvetica"))
}

/// The ink of the controls. Chrome draws them in `WindowText`: black in light mode and white in dark mode.
fn ink(k: &Theme, alpha: f32) -> Color {
    let rgb = if k.dark { Color::srgb_u8(255, 255, 255) } else { Color::srgb_u8(0, 0, 0) };
    rgb.alpha(alpha)
}

/// A gap of fixed width between two parts of the bar.
fn spacer(width: f32) -> El {
    el().w(width).h(BUTTON)
}

/// Asks the app to build again on the next frame, after a handler changed the controls.
fn poke(tx: &mut Tx) {
    tx.wake_after(Duration::ZERO);
}

/// `m:ss`, or `h:mm:ss` from an hour on, as Chrome writes it. A negative time shows as zero.
fn clock_text(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u64;
    let (hours, minutes, secs) = (total / 3600, total % 3600 / 60, total % 60);
    if hours > 0 { format!("{hours}:{minutes:02}:{secs:02}") } else { format!("{minutes}:{secs:02}") }
}

fn control_button(key: String, label: String, icon: &'static Icon, k: &Theme) -> El {
    let button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .size(BUTTON, BUTTON)
        .radius(BUTTON / 2.0)
        .center()
        .hover_fill(Color::srgb_u8(32, 33, 36).alpha(0.06))
        .hover_motion(Anim::new(Curve::tween(0.25, Easing::EASE)), Anim::new(Curve::tween(0.25, Easing::EASE)))
        .child(glyph(icon, ICON, ink(k, 1.0)));
    focus_ring(button, k)
}

/// The look of a slider: which part of the track is filled, and whether the thumb shows.
#[derive(Clone, Copy)]
struct SliderLook {
    /// Whether the file has loaded, so the rest of the track counts as buffered.
    loaded: bool,
    /// Whether the thumb shows.
    thumb: bool,
    /// The space before and after the track, in points.
    inset: (f32, f32),
}

/// A slider with its track and thumb, drawn as Chrome draws a media control. The played part is 87% of the text
/// colour. The rest is 54% when the file has loaded, and 20% before. The thumb fades in over 0.3 seconds.
/// The thumb sits between the played part and the rest, so its centre is `fraction * (width - KNOB) + KNOB / 2`.
fn slider(
    key: String,
    label: String,
    (value, max): (f64, f64),
    value_text: String,
    handlers: (DragHandler, KeyHandler),
    look: SliderLook,
    k: &Theme,
) -> El {
    let fraction = if max > 0.0 { (value / max).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let (drag, keys) = handlers;
    let played = ink(k, 0.87);
    let rest = ink(k, if look.loaded { 0.54 } else { 0.2 });
    let (left, right) = look.inset;
    el().key(key)
        .role("slider")
        .label(label)
        .focusable(true)
        .h(BUTTON)
        .range_value(value, 0.0, max.max(1e-6))
        .a11y_value(value_text)
        .on_drag_handler(drag)
        .on_key_handler(keys)
        .child(
            row().w_full().h_full().items_center().pl(left).pr(right).children([
                el().h(TRACK_HEIGHT).grow(fraction).radius(TRACK_HEIGHT / 2.0).fill(played),
                el().size(KNOB, KNOB)
                    .radius(KNOB / 2.0)
                    .fill(played)
                    .animated_changes()
                    .opacity(if look.thumb { 1.0 } else { 0.0 })
                    .opacity_motion(Anim::new(Curve::tween(MOTION, Easing::EASE))),
                el().h(TRACK_HEIGHT).grow(1.0 - fraction).radius(TRACK_HEIGHT / 2.0).fill(rest),
            ]),
        )
}

fn rail(entry: &Rc<MediaEntry>, label: &str, k: &Theme, shown: Shown) -> El {
    let time = shown.time_ms as f64 / 1000.0;
    let length = shown.length_ms as f64 / 1000.0;
    let hovered = Rc::clone(entry);
    let hover = BoolHandler::from_erased(move |_s, inside, tx| {
        hovered.rail_hover.set(inside);
        poke(tx);
    });
    let drag = {
        let entry = Rc::clone(entry);
        DragHandler::from_erased(move |_s, d: &mut Drag, tx: &mut Tx| {
            let Some(length) = entry.player.duration().filter(|len| *len > 0.0) else { return };
            let travel = (d.w - KNOB).max(1.0);
            let target = f64::from(((d.x - KNOB / 2.0) / travel).clamp(0.0, 1.0)) * length;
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
    let look = SliderLook {
        loaded: shown.state != STATE_LOADING,
        thumb: shown.rail_hover || shown.scrubbing,
        inset: (TRACK_INSET, TRACK_INSET),
    };
    slider(
        format!("{}-rail", entry.key),
        label.to_owned(),
        (time, length),
        format!("{} / {}", clock_text(time), clock_text(length)),
        (drag, keys),
        look,
        k,
    )
    .grow(1.0)
    .on_hover_change_handler(hover)
}

fn volume_slider(entry: &Rc<MediaEntry>, labels: &Labels, k: &Theme, shown: Shown) -> El {
    let volume = if shown.muted { 0.0 } else { shown.volume_pct as f64 / 100.0 };
    let drag = {
        let entry = Rc::clone(entry);
        DragHandler::from_erased(move |_s, d: &mut Drag, tx: &mut Tx| {
            let travel = (d.w - KNOB).max(1.0);
            let volume = ((d.x - KNOB / 2.0) / travel).clamp(0.0, 1.0);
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
    let look = SliderLook { loaded: true, thumb: open, inset: (TRACK_INSET, 0.0) };
    slider(
        format!("{}-volume", entry.key),
        labels.media_volume.clone(),
        (volume, 1.0),
        format!("{}%", shown.volume_pct),
        (drag, keys),
        look,
        k,
    )
    .focusable(open)
    .animated_changes()
    .animated_width(if open { VOLUME_SLIDER_OPEN } else { 0.0 }, Anim::new(Curve::tween(MOTION, Easing::EASE)))
    .opacity(if open { 1.0 } else { 0.0 })
    .opacity_motion(Anim::new(Curve::tween(SLIDER_STEP, Easing::Steps(1, StepPosition::End))))
}

fn more_menu(entry: &Rc<MediaEntry>, input: &PreviewInput, k: &Theme, shown: Shown) -> El {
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
    let trigger = control_button(format!("{}-more", entry.key), labels.media_more.clone(), &icons::MEDIA_MORE, k);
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
