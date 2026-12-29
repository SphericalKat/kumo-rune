//! Checks every drawn frame against the transitions in Kumo's source.
//!
//! [`KUMO`] lists what Kumo animates. A listed property follows its CSS transition frame by frame, also when it turns
//! around halfway. Everything else lands at once.

use std::collections::{HashMap, HashSet, VecDeque};
use std::f32::consts::FRAC_PI_2;
use std::io::Write;
use std::sync::Mutex;

use rune::ElementInfo;
use tear_host::Failure;

use crate::driver::SIZE;
use crate::kumo::KUMO;

pub const FRAME: f64 = 1.0 / 60.0;

/// What one element looks like in one frame.
#[derive(Clone)]
pub struct Part {
    pub path: String,
    pub parent: Option<usize>,
    pub leaving: bool,
    pub inert: bool,
    pub expanded: Option<bool>,
    /// The drawn box, and the box layout wants, in the window.
    pub rect: [f32; 4],
    pub goal: [f32; 4],
    scrolled: [f32; 2],
    /// With the ancestors' share.
    opacity: f32,
    scale: f32,
    turn: f32,
    fill: Color,
    ink: Color,
    border: Color,
    /// Rides a scroll, repeats without end, or is the caret's field.
    free: bool,
    paints: bool,
    hidden: bool,
    /// Only a colour for the part it lies on, which has it mixed into its own.
    layer: bool,
}

type Color = [f32; 4];

pub struct Frame {
    pub time: f64,
    pub parts: Vec<Part>,
}

impl Frame {
    /// `turn` gives the angle of the part with this key.
    pub fn new(time: f64, elements: Vec<ElementInfo>, turn: impl Fn(&str) -> Option<f32>) -> Frame {
        let color = |c: Option<rune::Color>| c.map_or([0.0; 4], |c| oklab([c.r, c.g, c.b, c.a]));
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut parts: Vec<Part> = Vec::with_capacity(elements.len());
        let words: Vec<_> = elements.iter().map(|e| (e.text.is_some() || e.role == "icon", e.text.clone())).collect();
        for e in elements {
            let twin = seen.entry(e.path.clone()).or_default();
            *twin += 1;
            let path = if *twin > 1 { format!("{} (copy {twin})", e.path) } else { e.path };
            let fill = color(e.effective_fill);
            let above = e.parent.and_then(|p| parts.get(p));
            let up = above.is_some_and(|p| p.free);
            // The library puts a scrollbar's thumb where the scroll is, whatever its layout. Kumo has no transition there.
            let goal = if fits("*-scrollbar-thumb", &path) { e.rect } else { e.target };
            let hidden = above.is_some_and(|p| p.hidden) || (e.target[2] <= 0.0 && e.target[3] <= 0.0);
            let turns = KUMO.iter().any(|m| m.what == What::Turn && fits(m.at, &path));
            let turn = e.key.as_deref().filter(|_| turns).and_then(&turn).unwrap_or(0.0);
            parts.push(Part {
                turn,
                path,
                parent: e.parent,
                leaving: e.exiting,
                inert: e.inert,
                expanded: e.expanded,
                rect: e.rect,
                goal,
                scrolled: e.scrolled,
                opacity: e.opacity,
                scale: e.scale,
                hidden,
                fill,
                ink: color(e.text_color),
                border: color(e.border_color),
                free: up || e.scrolling || e.loop_phase.is_some() || e.revealing,
                paints: fill[3] > 0.0 || e.text.is_some() || e.border_color.is_some() || e.role == "icon",
                layer: false,
            });
        }
        mix_layers(&mut parts, |i| words[i].0, |a, b| words[a] == words[b], |i| words[i].1.is_some());
        let holders: Vec<usize> = parts.iter().filter(|p| p.paints).filter_map(|p| p.parent).collect();
        for mut at in holders {
            while !std::mem::replace(&mut parts[at].paints, true) {
                let Some(up) = parts[at].parent else { break };
                at = up;
            }
        }
        Frame { time, parts }
    }

    /// Whether the part waits for its removal, inert and unseen.
    pub fn is_cut(&self, i: usize) -> bool {
        self.parts[i].inert && self.parts[i].opacity < 0.01
    }

    fn up(&self, i: usize) -> Option<&Part> {
        self.parts[i].parent.map(|p| &self.parts[p])
    }

    /// The opacity the element adds itself.
    fn opacity(&self, i: usize) -> Option<f32> {
        let above = self.up(i).map_or(1.0, |p| p.opacity);
        (above > 0.05).then(|| self.parts[i].opacity / above)
    }

    fn scale(&self, i: usize) -> f32 {
        self.parts[i].scale / self.up(i).map_or(1.0, |p| p.scale)
    }

    /// Whether something around this part is in the middle of a turn, so that its box on the screen is a slanted one.
    fn is_turning(&self, i: usize) -> bool {
        let slanted = |p: &Part| (p.turn % FRAC_PI_2).abs() > 0.01 && FRAC_PI_2 - (p.turn % FRAC_PI_2).abs() > 0.01;
        std::iter::successors(self.up(i), |p| p.parent.map(|p| &self.parts[p])).any(slanted)
    }

    /// Place in the parent and size, drawn and wanted.
    fn boxes(&self, i: usize) -> ([f32; 4], [f32; 4]) {
        let (p, up) = (&self.parts[i], self.up(i));
        let place = |r: [f32; 4], base: [f32; 4], outer: f32, own: f32| {
            [(r[0] - base[0]) / outer, (r[1] - base[1]) / outer, r[2] / own, r[3] / own]
        };
        // Where it would be if nothing were scrolled. A scroll is judged by the models.
        let still = |p: &Part| [p.rect[0] + p.scrolled[0], p.rect[1] + p.scrolled[1], p.rect[2], p.rect[3]];
        let (base, goal, outer) = up.map_or(([0.0; 4], [0.0; 4], 1.0), |u| (still(u), u.goal, u.scale));
        (place(still(p), base, outer.max(0.01), p.scale.max(0.01)), place(p.goal, goal, 1.0, 1.0))
    }

    /// Whether the part holds anything that is not on its way out.
    pub fn child_stays(&self, i: usize) -> bool {
        self.parts.iter().any(|p| p.parent == Some(i) && !p.leaving)
    }

    /// The first child, by order in the tree.
    pub fn child(&self, i: usize) -> Option<&Part> {
        self.parts.iter().find(|p| p.parent == Some(i))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Opacity,
    Scale,
    X,
    Y,
    /// The place on the screen, for a part whose parent changes its size at the same time.
    Top,
    Width,
    Height,
    /// A turn by 180 degrees, read from the box around the turned square.
    HalfTurn,
    /// The angle in radians, which the box of the part does not show for a quarter turn.
    Turn,
    Fill,
    TextColor,
    Border,
}

/// CSS `cubic-bezier`.
#[derive(Clone, Copy)]
pub struct Ease(pub f32, pub f32, pub f32, pub f32);

impl Ease {
    pub fn at(self, t: f32) -> f32 {
        let bezier = |a: f32, b: f32, s: f32| 3.0 * a * s * (1.0 - s).powi(2) + 3.0 * b * s * s * (1.0 - s) + s.powi(3);
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if bezier(self.0, self.2, mid) < t { lo = mid } else { hi = mid }
        }
        bezier(self.1, self.3, lo)
    }
}

/// What a key does to a transition that a pointer would start.
#[derive(Clone, Copy, PartialEq)]
pub enum Keys {
    Same,
    /// Base UI sets `data-instant` for some keys and not for others.
    Either,
    /// A tooltip, see `Watch::tip_at_once`.
    Tip,
}

/// One transition of Kumo.
pub struct Move {
    /// The end of the element's path. `*` stands for the part's name.
    pub at: &'static str,
    pub what: What,
    pub ms: f64,
    /// The time on the way out, where it differs.
    pub out: f64,
    /// The time before a part comes back, `transition-delay`. The way out does not wait.
    pub wait: f64,
    pub ease: Ease,
    pub keys: Keys,
    pub goal: Goal,
    /// Whether a part that mounts comes from the hidden value, as `data-starting-style` says.
    pub enters: bool,
}

#[derive(Clone, Copy)]
pub enum Goal {
    /// The value CSS moves to, for a part that is there or on its way out. 0 or 1 for a turn and a fill.
    At(fn(&Frame, usize, bool) -> f32),
    /// Not to be read from the screen. The change must still take its time, no more and no less.
    Timed,
}

fn fits(at: &str, path: &str) -> bool {
    let (mut want, mut have) = (at.rsplit('/'), path.rsplit('/'));
    want.all(|w| {
        have.next().is_some_and(|h| match w.split_once('*') {
            Some((a, b)) => h.len() >= a.len() + b.len() && h.starts_with(a) && h.ends_with(b),
            None => h == w,
        })
    })
}

/// A CSS transition as a browser runs it: <https://www.w3.org/TR/css-transitions-1/#reversing>.
#[derive(Clone, Copy)]
struct Css {
    from: f32,
    to: f32,
    begin: f64,
    length: f64,
    /// "Reversing-adjusted start value" and "reversing shortening factor".
    back: f32,
    factor: f32,
}

impl Css {
    fn rest(value: f32) -> Css {
        Css { from: value, to: value, begin: f64::NEG_INFINITY, length: 0.0, back: value, factor: 1.0 }
    }

    fn done(&self, ease: Ease, time: f64) -> f32 {
        if time >= self.begin + self.length {
            1.0
        } else {
            ease.at(((time - self.begin) / self.length).max(0.0) as f32)
        }
    }

    fn at(&self, ease: Ease, time: f64) -> f32 {
        self.from + (self.to - self.from) * self.done(ease, time)
    }

    fn turn(&self, m: &Move, to: f32, ms: f64, time: f64) -> Css {
        let begin = if to > self.to { time + m.wait / 1000.0 } else { time };
        let from = self.at(m.ease, time);
        let running = time < self.begin + self.length;
        let factor = if running && (to - self.back).abs() < 0.01 {
            (self.done(m.ease, time) * self.factor + 1.0 - self.factor).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let back = if factor < 1.0 { self.to } else { from };
        Css { from, to, begin, length: ms / 1000.0 * f64::from(factor), back, factor }
    }
}

struct Track {
    now: Css,
    before: Css,
    /// The colours at both ends of a fill, once seen at rest.
    ends: [Option<Color>; 2],
    log: VecDeque<String>,
    missed: bool,
    /// Opened by the focus, which Base UI shows and hides without motion.
    focused: bool,
    seen: f64,
}

/// A stretch of frames in which a timed value changes.
struct Run {
    at: Color,
    from: Color,
    begin: f64,
    /// The way made in each frame, and the seconds it took.
    steps: Vec<(f32, f64)>,
    /// The last step with its direction.
    last: Color,
    on: bool,
    /// Not cut into by an action.
    whole: bool,
    moved: f64,
    seen: f64,
}

/// How often in a row an unlisted value changed.
#[derive(Default)]
struct Still {
    look: Option<([f32; 4], f32, f32, Color, Color, Color)>,
    runs: [u32; 6],
}

/// Whether the tooltip belongs to the button of a menu that has just closed, `<button>-tip-tooltip` and
/// `<button>-content`. Base UI shows it at once when the menu gives the focus back.
fn button_of_closed_menu(menus_closed: &HashMap<String, f64>, tip: &str, time: f64) -> bool {
    // Parts are named by their path, `holder/content`; only the last name is compared.
    let name = |path: &str| path.rsplit('/').next().unwrap_or(path).to_owned();
    let Some(button) = name(tip).strip_suffix("-tip-tooltip").map(str::to_owned) else {
        return false;
    };
    let content = format!("{button}-content");
    menus_closed.iter().any(|(path, at)| name(path) == content && time - at < 3.0 * FRAME)
}

#[derive(Default)]
pub struct Watch {
    model: &'static str,
    last: Option<Frame>,
    tracks: HashMap<(String, usize), Track>,
    runs: HashMap<(String, usize), Run>,
    /// Up to when nothing moved since the last frame seen here.
    pub quiet: f64,
    /// When the theme changed.
    recoloured: Option<f64>,
    /// Since when each leaving part leaves.
    leaving: HashMap<String, f64>,
    /// Parts that have mounted and were not visible yet.
    unshown: HashMap<String, f64>,
    stills: HashMap<String, Still>,
    known: HashMap<String, Vec<usize>>,
    /// Whether the input since the last frame came from the keyboard.
    pub by_key: bool,
    /// Whether anything happened since the last frame.
    pub touched: bool,
    touched_at: f64,
    key_until: f64,
    /// When the pointer last went down.
    pub pressed_at: Option<f64>,
    /// When the pointer or activation key last released.
    pub released_at: Option<f64>,
    /// The pointer while it is down and shortly after.
    pub held: Option<((f32, f32), f64)>,
    /// When a press last put the focus on another control. Base UI then closes a popup at once, `data-instant="focus"`.
    pub refocused_at: Option<f64>,
    /// When the focus last came to a control other than by a press on it, as after a closed menu. A tooltip it opens is
    /// there at once, `data-instant="focus"`.
    pub given_at: Option<f64>,
    /// When each menu's content last left, by path. The focus of a closed menu stays on its button, so `given_at` does
    /// not change; its tooltip is there at once all the same.
    menus_closed: HashMap<String, f64>,
    /// What a scroll has carried along, unfollowed. It is judged again once it has come to rest.
    rode: HashSet<(String, usize)>,
    /// When each tooltip was last open.
    tips: HashMap<String, f64>,
    pub fault: Option<Failure>,
}

impl Watch {
    pub fn new(model: &'static str) -> Watch {
        Watch { model, ..Watch::default() }
    }

    pub fn see(&mut self, frame: Frame) {
        if self.touched {
            let after_key = self.key_until == f64::INFINITY && frame.time - self.touched_at < 0.1;
            self.touched_at = frame.time;
            // Focus can come back later than the key, as when a dialog has closed. Base UI shows what focus opens at once.
            // A pointer that moves right after the key does not change that.
            self.key_until = match (self.by_key, after_key) {
                (true, _) => f64::INFINITY,
                (_, true) => frame.time + 0.3,
                _ if self.key_until.is_finite() && self.key_until > frame.time => self.key_until,
                _ => f64::NEG_INFINITY,
            };
        }
        for p in frame.parts.iter().filter(|p| fits("*-tooltip", &p.path) && !p.leaving && !p.inert) {
            self.tips.insert(p.path.clone(), frame.time);
        }
        // A menu's content leaves, or it is gone from one frame to the next when it closes at once.
        let gone = self
            .last
            .iter()
            .flat_map(|l| &l.parts)
            .filter(|p| p.path.ends_with("-content") && !frame.parts.iter().any(|q| q.path == p.path));
        let closing = gone
            .map(|p| p.path.clone())
            .chain(frame.parts.iter().filter(|p| p.leaving && p.path.ends_with("-content")).map(|p| p.path.clone()));
        for path in closing.collect::<Vec<_>>() {
            self.menus_closed.insert(path, frame.time);
        }
        for i in 0..frame.parts.len() {
            if frame.parts[i].free || frame.parts[i].layer {
                let path = &frame.parts[i].path;
                let moves = self.moves(path);
                self.rode.extend(moves.into_iter().map(|n| (path.clone(), n)));
                continue;
            }
            // A part without a size is `display: none`. It has no motion of its own, but a panel can open from there.
            let hidden = frame.parts[i].hidden;
            let mut listed = Vec::new();
            for n in self.moves(&frame.parts[i].path) {
                listed.push(KUMO[n].what);
                if hidden && matches!(KUMO[n].goal, Goal::Timed) {
                    continue;
                }
                self.follow(&frame, i, n, KUMO[n]);
            }
            if !hidden {
                self.lands(&frame, i, &listed);
            }
        }
        let time = frame.time;
        let known: HashSet<&str> = self.last.iter().flat_map(|l| &l.parts).map(|p| p.path.as_str()).collect();
        // Only for its first frames. A part that waits unseen on the screen has a history like any other.
        let mounted = |p: &Part| {
            let since = if known.contains(p.path.as_str()) { *self.unshown.get(&p.path)? } else { time };
            (p.opacity < 0.01 && time - since < 3.0 * FRAME).then(|| (p.path.clone(), since))
        };
        self.unshown = frame.parts.iter().filter_map(mounted).collect();
        let since = |p: &Part| (p.path.clone(), self.leaving.get(&p.path).copied().unwrap_or(time));
        self.leaving = frame.parts.iter().filter(|p| p.leaving).map(since).collect();
        // A popup that is gone from one frame to the next without its exit.
        let before = self.before(&frame);
        let refocused = self.refocused_at.is_some_and(|at| time - at < 5.0 * FRAME);
        let gone = |(path, n): &(String, usize), t: &Track| {
            let m = KUMO[*n];
            let shown = self.last.iter().flat_map(|l| &l.parts).find(|p| p.path == *path);
            let at_once = match m.keys {
                Keys::Same => false,
                Keys::Either => time <= self.key_until || refocused,
                Keys::Tip => {
                    time <= self.key_until
                        || t.focused
                        || shown.is_some_and(|p| self.tip_at_once(&frame, p))
                        || self.pressed_at.is_some_and(|at| time - at < 4.0 * FRAME)
                }
            };
            m.enters
                && m.what == What::Opacity
                && t.seen != time
                // A part that rides a scroll is not followed, but it is still there.
                && !frame.parts.iter().any(|q| q.path == *path)
                && !at_once
                && time - before < 2.5 * FRAME
                && shown.is_some_and(|p| p.opacity > 0.3)
        };
        let gone = self
            .tracks
            .iter()
            .find(|(key, t)| gone(key, t))
            .map(|((path, _), t)| format!("{path} vanished. {}", t.log.back().map_or("", String::as_str)));
        if let Some(message) = gone {
            self.fail("a-popup-leaves-with-its-motion", message);
        }
        self.tracks.retain(|_, t| t.seen == time);
        self.runs.retain(|_, r| r.seen == time);
        let paths: HashSet<&str> = frame.parts.iter().map(|p| p.path.as_str()).collect();
        self.stills.retain(|path, _| paths.contains(path.as_str()));
        self.touched = false;
        self.last = Some(frame);
    }

    /// The transitions of the part at this path.
    fn moves(&mut self, path: &str) -> Vec<usize> {
        if let Some(known) = self.known.get(path) {
            return known.clone();
        }
        let found: Vec<usize> = (0..KUMO.len()).filter(|n| fits(KUMO[*n].at, path)).collect();
        self.known.insert(path.to_owned(), found.clone());
        found
    }

    /// When the screen last stood as it did. Frames without news are not recorded.
    fn before(&self, frame: &Frame) -> f64 {
        self.last.as_ref().map_or(frame.time, |l| l.time.max(self.quiet))
    }

    /// Takes a motion fault. `TEAR_OWN` leaves the models' own rules alone in the run.
    fn fail(&mut self, name: &str, message: String) {
        if std::env::var_os("TEAR_OWN").is_none() {
            self.report(name, message);
        }
    }

    /// Keeps the first fault of a step, which ends the run. Two variables stop a fault from hiding the next one:
    /// `TEAR_RULE` and `TEAR_PART` count only faults whose rule and message hold their text, and `TEAR_SURVEY` names a
    /// file that collects every fault, and lets the run go on.
    pub fn report(&mut self, name: &str, message: String) {
        let asked = |var, text: &str| std::env::var(var).map_or(true, |want| text.contains(&want));
        if !asked("TEAR_RULE", name) || !asked("TEAR_PART", &message) {
            return;
        }
        if let Some(file) = std::env::var_os("TEAR_SURVEY") {
            let mut file =
                std::fs::OpenOptions::new().append(true).create(true).open(file).expect("the survey file opens");
            let line = format!("{}\t{name}\t{}\n", self.model, message.replace(['\t', '\n'], " "));
            file.write_all(line.as_bytes()).expect("the survey is written");
        } else if self.fault.is_none() {
            self.fault = Some(Failure::assert(name, message));
        }
    }

    /// Holds a listed property to its transition.
    fn follow(&mut self, frame: &Frame, i: usize, n: usize, m: &Move) {
        let part = &frame.parts[i];
        let Goal::At(goal_of) = m.goal else { return self.take_time(frame, i, n, m) };
        let goal = goal_of(frame, i, !part.leaving);
        // What waits is there all the time, so only its goal tells the way.
        let ms = if part.leaving || m.wait > 0.0 && goal < 0.5 { m.out } else { m.ms };
        let first = self.last.is_none();
        let before = self.before(frame);
        // It came and went between two seen frames. Nothing tells how far it had come.
        if part.leaving && m.enters && !first && !self.tracks.contains_key(&(part.path.clone(), n)) {
            return;
        }
        let tip = m.keys == Keys::Tip;
        // Taken off the screen without motion, it has no size to judge.
        let cut = frame.is_cut(i);
        if tip && m.what == What::Scale && cut {
            return;
        }
        let tip_at_once = tip && self.tip_at_once(frame, part);
        let press_active = self.press_window(frame.time);
        let track = self.tracks.entry((part.path.clone(), n)).or_insert_with(|| {
            let rest = Css::rest(if first || !m.enters { goal } else { goal_of(frame, i, false) });
            Track {
                now: rest,
                before: rest,
                ends: [None; 2],
                log: VecDeque::new(),
                missed: false,
                focused: false,
                seen: 0.0,
            }
        });
        track.seen = frame.time;
        let turned = (goal - track.now.to).abs() > 0.05;
        if turned {
            used(n);
            track.before = track.now;
            track.now = track.before.turn(m, goal, ms, before);
        }
        let (own, _) = frame.boxes(i);
        let shape = |v: f32| match m.what {
            What::HalfTurn => (v * std::f32::consts::PI).cos().abs() + (v * std::f32::consts::PI).sin().abs(),
            _ => v,
        };
        let over = frame.time >= track.now.begin + track.now.length + FRAME;
        let (seen, slack) = match m.what {
            What::Opacity => match frame.opacity(i) {
                Some(o) => (o, 0.03),
                None => return,
            },
            What::Scale => (frame.scale(i), 0.006),
            What::X => (own[0], 0.6),
            What::Y => (own[1], 0.6),
            What::Top => (part.rect[1], 0.6),
            What::Width => (own[2], 0.6),
            What::Height => (own[3], 0.6),
            What::HalfTurn => (part.rect[2] / part.goal[2].max(0.1), 0.05),
            What::Fill => {
                // The theme or an active press is shifting the fill away from the unpressed toggle endpoints.
                let press_held = self.held.is_some_and(|(_, at)| frame.time - at <= 3.0 * FRAME);
                if self.recoloured.is_some_and(|then| frame.time < then + 0.5) || press_held || press_active {
                    return;
                }
                let end = usize::from(track.now.to > 0.5);
                if over && track.ends[end].is_none() {
                    track.ends[end] = Some(part.fill);
                }
                let [Some(a), Some(b)] = track.ends else { return };
                let (mut dot, mut long) = (0.0, 0.0);
                for c in 0..4 {
                    dot += (part.fill[c] - a[c]) * (b[c] - a[c]);
                    long += (b[c] - a[c]).powi(2);
                }
                (if long > 0.0 { dot / long } else { track.now.to }, if over { 0.02 } else { 0.04 })
            }
            What::TextColor | What::Border | What::Turn => unreachable!("this is timed"),
        };
        if self.rode.contains(&(part.path.clone(), n)) {
            track.now = Css::rest(goal);
            (track.before, track.missed) = (track.now, false);
            if (seen - shape(goal)).abs() <= slack {
                self.rode.remove(&(part.path.clone(), n));
            }
            return;
        }
        let by_key = m.keys != Keys::Same && frame.time <= self.key_until;
        let by_focus = by_key
            || self.given_at.is_some_and(|at| frame.time - at < 3.0 * FRAME)
            || button_of_closed_menu(&self.menus_closed, &part.path, frame.time);
        track.focused |= tip && turned && by_focus && !part.leaving && !cut;
        if (by_key || tip_at_once || track.focused) && (seen - shape(goal)).abs() <= slack {
            track.now = Css::rest(goal);
            track.before = track.now;
        }
        let band = |now: &Css, before: &Css| {
            let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
            for step in 0..=16 {
                let t = frame.time + (f64::from(step) / 8.0 - 1.0) * FRAME;
                let v = shape(if t < now.begin { before } else { now }.at(m.ease, t));
                (low, high) = (low.min(v), high.max(v));
            }
            (low, high)
        };
        let misses = |(low, high): (f32, f32)| seen < low - slack || seen > high + slack;
        let (mut low, mut high) = band(&track.now, &track.before);
        if turned && misses((low, high)) {
            // A browser shows one more frame of the old motion and turns then. A part that did so follows that curve
            // from here on. A part that turned at once does not get the extra frame.
            // Between two seen frames the pointer moves in smaller steps, so the turn may lie there too.
            let turn = |step: u32| {
                let at = before + (frame.time - before) * f64::from(step) / 4.0;
                track.before.turn(m, goal, ms, at)
            };
            let apart = |css: &Css| (shape(css.at(m.ease, frame.time)) - seen).abs();
            let late = (1..=4).map(turn).min_by(|a, b| apart(a).total_cmp(&apart(b))).expect("there are four");
            let wide = band(&late, &track.before);
            if !misses(wide) {
                track.now = late;
                (low, high) = wide;
            }
        }
        let since = (frame.time - track.now.begin) * 1000.0;
        track.log.push_back(format!("{since:.0} ms: {seen:.2}, Kumo {low:.2} to {high:.2}"));
        if track.log.len() > 7 {
            track.log.pop_front();
        }
        let off = misses((low, high));
        // One frame off can be a late measurement. Two are a fault, unless the first one is already the end.
        let finished = off && since < ms * 0.4 && (seen - shape(goal)).abs() <= slack;
        let fault = off && (track.missed || finished);
        track.missed = off;
        if fault {
            let log = track.log.iter().cloned().collect::<Vec<_>>().join("; ");
            let name = if finished {
                "no-finished-frame-before-the-motion"
            } else if track.now.factor < 1.0 {
                "a-turned-motion-goes-straight-back"
            } else if over {
                "a-motion-ends-on-time"
            } else {
                "motion-follows-kumo"
            };
            let message = format!("{:?} of {}: {log}", m.what, part.path);
            self.fail(name, message);
        }
    }

    /// Whether Base UI moves this tooltip without motion, `data-instant`: its trigger was pressed, or another tooltip
    /// takes over, up to 400 ms after that one closed. What the keyboard does is looked at where this is called.
    fn tip_at_once(&self, frame: &Frame, part: &Part) -> bool {
        let closes = part.leaving || part.inert && part.opacity < 0.01;
        let since = if closes { 0.0 } else { 0.4 + FRAME };
        let other = self.tips.iter().any(|(path, seen)| *path != part.path && frame.time - seen <= since);
        other || closes && self.pressed_at.is_some_and(|at| frame.time - at < 4.0 * FRAME)
    }

    /// Holds a change with an unknown end to its time.
    fn take_time(&mut self, frame: &Frame, i: usize, n: usize, m: &Move) {
        let part = &frame.parts[i];
        let (own, _) = frame.boxes(i);
        let one = |v: f32| [v, 0.0, 0.0, 0.0];
        let (value, slack) = match m.what {
            What::Opacity => match frame.opacity(i) {
                Some(o) => (one(o), 0.02),
                None => return,
            },
            What::Scale => (one(frame.scale(i)), 0.002),
            What::X => (one(own[0]), 0.3),
            What::Y => (one(own[1]), 0.3),
            What::Top => (one(part.rect[1]), 0.3),
            What::Width => (one(own[2]), 0.3),
            What::Height => (one(own[3]), 0.3),
            What::HalfTurn => (one(part.rect[2] / part.goal[2].max(0.1)), 0.02),
            What::Turn => (one(part.turn), 0.01),
            What::Fill => (part.fill, 0.01),
            What::TextColor => (part.ink, 0.01),
            What::Border => (part.border, 0.01),
        };
        let gap = |a: &Color, b: &Color| a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
        let before = self.before(frame);
        let free = m.keys == Keys::Either && frame.time <= self.key_until;
        // A part that has just mounted may be measured first, unseen. Its motion starts where it shows.
        if part.opacity < 0.01 && m.what != What::Opacity || self.unshown.contains_key(&part.path) {
            self.runs.remove(&(part.path.clone(), n));
        }
        // A part that was there but not followed, as while its list scrolls, may be in the middle of a motion.
        let pressing = self.press_window(frame.time);
        let key = (part.path.clone(), n);
        let shown_before = !self.runs.contains_key(&key)
            && !self.unshown.contains_key(&part.path)
            && self.last.as_ref().is_some_and(|l| l.parts.iter().any(|p| p.path == part.path));
        let run = self.runs.entry(key).or_insert(Run {
            at: value,
            from: value,
            begin: before,
            steps: Vec::new(),
            last: Color::default(),
            on: false,
            whole: true,
            moved: if shown_before { frame.time } else { f64::NEG_INFINITY },
            seen: 0.0,
        });
        run.seen = frame.time;
        let step = gap(&run.at, &value);
        let moves = step > slack * if run.on { 0.1 } else { 1.0 };
        let old = std::mem::replace(&mut run.at, value);
        // An action may turn a motion back a frame or two later, once the state has changed. Without an action near it,
        // a way back is a flash and is judged.
        let way: Color = std::array::from_fn(|n| value[n] - old[n]);
        let back = run.on && way.iter().zip(run.last).map(|(a, b)| a * b).sum::<f32>() < 0.0;
        let turned = self.touched || back && frame.time - self.touched_at < 3.5 * FRAME;
        if moves {
            run.last = way;
        }
        // Frames in which nothing moves at all are not seen, so a run may have ended among them.
        let anew = before - run.moved > 1.5 * FRAME;
        if moves && (!run.on || turned || anew) {
            // A turn holds still for a frame or two. What follows is the rest of a motion, not a new one.
            let rested = frame.time - run.moved > 5.0 * FRAME;
            (run.whole, run.from, run.begin) = (!run.on && rested, old, before);
            run.steps.clear();
        }
        if moves {
            run.moved = frame.time;
            used(n);
        }
        // Kumo's toast stands still for as long as a press rests on it.
        let held =
            self.held.is_some_and(|(p, at)| frame.time - at < 3.0 * FRAME && crate::toast::contains(part.rect, p));
        if run.on && !moves && held && fits("toast-*", &part.path) {
            return;
        }
        // One still frame is a new target that takes over, as when a toast makes room again. Two are the end.
        if run.on && !moves && frame.time - run.moved < 1.5 * FRAME {
            return;
        }
        let ended = run.on && !moves;
        run.on = moves;
        if moves {
            // One eased motion speeds up once and then slows down. If it speeds up again, it has a new target, as a toast
            // that leaves while it still makes room, and CSS starts its time anew.
            // The same holds if it goes back.
            let top = run.steps.iter().map(|s| s.0).fold(0.0, f32::max);
            let again = matches!(run.steps[..], [.., (a, _), (b, _)]
                if (b < a || b < top * 0.5) && step > b * 1.5 && step > slack);
            if again || back {
                run.begin = before;
            }
            run.steps.push((step, frame.time - before));
        }
        let (took, total) = ((frame.time - run.begin) * 1000.0, gap(&run.from, &value));
        if !moves && !ended {
            return;
        }
        // The longest share of the way that Kumo makes in this time.
        let in_press = |t: f64| {
            self.pressed_at.is_some_and(|at| (t - at).abs() <= 0.06 + 3.0 * FRAME)
                || self.released_at.is_some_and(|at| (t - at).abs() <= 0.14 + 3.0 * FRAME)
        };
        let press_fill = m.what == What::Fill && (pressing || in_press(run.begin));
        let min_ms = if press_fill { m.ms.min(m.out).min(60.0) } else { m.ms.min(m.out) };
        let max_ms = if press_fill { m.ms.max(m.out).max(140.0) } else { m.ms.max(m.out) };
        let curve = if press_fill { Ease(0.0, 0.0, 0.2, 1.0) } else { m.ease };
        let most = |seconds: f64| {
            let share = seconds * 1000.0 / min_ms;
            (0..64)
                .map(|t| f64::from(t) / 64.0)
                .fold(0.0, |most: f32, t| most.max(curve.at((t + share).min(1.0) as f32) - curve.at(t as f32)))
        };
        let judged = ended && run.whole && !free && total > slack * 4.0;
        let jump_slack = if press_fill { 0.25 } else { 0.15 };
        let far = |(step, time): &&(f32, f64)| judged && *step > total * (most(*time) + jump_slack);
        let jump = run.steps.iter().find(far).copied();
        let named = format!("{:?} of {}", m.what, part.path);
        if moves && took > max_ms + 2.5 * FRAME * 1000.0 {
            self.fail(
                "a-motion-ends-on-time",
                format!("{named} still changes after {took:.0} ms, Kumo takes {:.0}", m.ms),
            );
        } else if let Some((step, time)) = jump {
            let way: Vec<String> =
                run.steps.iter().map(|(s, t)| format!("{:.0}% in {:.0} ms", s / total * 100.0, t * 1000.0)).collect();
            let way = way.join(", ");
            let share = step / total * 100.0;
            let most = most(time) * 100.0;
            self.fail(
                "no-jump-where-kumo-moves",
                format!("{named} makes {share:.0}% of its way in one frame. In Kumo it is {most:.0}% at most. All steps: {way}"),
            );
        }
    }

    /// Whether an approved 60 ms press-down or 140 ms press-up visual ramp may be in flight.
    fn press_window(&self, time: f64) -> bool {
        self.pressed_at.is_some_and(|at| time - at <= 0.06 + 3.0 * FRAME)
            || self.released_at.is_some_and(|at| time - at <= 0.14 + 3.0 * FRAME)
    }

    /// Holds everything that Kumo does not animate to its place.
    fn lands(&mut self, frame: &Frame, i: usize, listed: &[What]) {
        let part = &frame.parts[i];
        let [x, y, w, h] = part.rect;
        let outside = x >= SIZE.0 || y >= SIZE.1 || x + w <= 0.0 || y + h <= 0.0;
        if !part.paints || part.opacity < 0.01 || outside {
            self.stills.remove(&part.path);
            return;
        }
        // Chrome's own audio controls fade their thumb on hover; Kumo's source has no such motion to list.
        if part.path.contains("media-") {
            self.stills.remove(&part.path);
            return;
        }
        let (own, goal) = frame.boxes(i);
        // How far the part is from where layout wants it. A fixed shift is a style, a changing one is a motion.
        let away: [f32; 4] = std::array::from_fn(|n| own[n] - goal[n]);
        let has = |what: &[What]| what.iter().any(|w| listed.contains(w));
        let pressing = self.press_window(frame.time);
        let scale = frame.scale(i);
        // A turned or growing part moves around its origin.
        let press_scaled = pressing && ((scale - 1.0).abs() > 0.001 && (0.90..=1.20).contains(&scale));
        let turned = has(&[What::HalfTurn, What::Turn, What::Scale]) || frame.is_turning(i) || press_scaled;
        let still = self.stills.entry(part.path.clone()).or_default();
        let look = (away, frame.opacity(i).unwrap_or(1.0), scale, part.fill, part.ink, part.border);
        let old = still.look.replace(look).unwrap_or(look);
        let far = |a: &[f32], b: &[f32], by: f32| a.iter().zip(b).any(|(a, b)| (a - b).abs() > by);
        let changed = [
            !turned
                && ([What::X, What::Y, What::Width, What::Height].iter().enumerate())
                    .any(|(n, w)| !has(&[*w]) && (old.0[n] - away[n]).abs() > 0.2),
            !has(&[What::Opacity]) && (old.1 - look.1).abs() > 0.004,
            !has(&[What::Scale]) && !(pressing && (0.90..=1.20).contains(&look.2)) && (old.2 - look.2).abs() > 0.001,
            !has(&[What::Fill]) && !pressing && far(&old.3, &look.3, 0.004),
            !has(&[What::TextColor]) && !pressing && far(&old.4, &look.4, 0.004),
            !has(&[What::Border]) && far(&old.5, &look.5, 0.004),
        ];
        // A popup goes where its anchor goes, and that may sit in a dialog that still grows. At rest the place is
        // compared with a fresh window.
        let carried =
            fits("*-content", &part.path) && frame.parts.iter().any(|p| fits("*-dialog", &p.path) && p.scale < 0.999);
        let mut fault = None;
        for (n, (run, changed)) in still.runs.iter_mut().zip(changed).enumerate() {
            *run = if changed && !self.touched && !(n == 0 && carried) { *run + 1 } else { 0 };
            if *run > 2 {
                fault = Some(n);
            }
        }
        if let Some(n) = fault {
            let what = ["place or size", "opacity", "scale", "fill", "text colour", "border colour"][n];
            let message = match n {
                0 => format!("{} is drawn at {own:.1?} and belongs at {goal:.1?}", part.path),
                _ => format!("{} changes its {what} over several frames, from {old:?} to {look:?}", part.path),
            };
            self.fail("only-what-kumo-animates-moves", message);
        }
    }

    /// The theme changes with the next frame.
    pub fn recolour(&mut self) {
        self.recoloured = self.last.as_ref().map(|l| l.time);
        self.tracks.values_mut().for_each(|t| t.ends = [None; 2]);
    }

    /// At rest: nothing on its way out.
    pub fn rest(&mut self) {
        let Some(last) = &self.last else { return };
        // A timer can start an exit while the screen comes to rest. It still gets the time of an exit.
        let time = |path: &str| {
            let listed = KUMO.iter().filter(|m| fits(m.at, path)).map(|m| m.out / 1000.0);
            listed.fold(0.3, f64::max) + 3.0 * FRAME
        };
        let late = |(path, since): &(&String, &f64)| last.time - **since > time(path);
        if let Some(path) = self.leaving.iter().filter(late).map(|(path, _)| path.clone()).min() {
            self.fail("nothing-is-left-behind", format!("{path} still leaves"));
        }
    }

    pub fn last(&self) -> Option<&Frame> {
        self.last.as_ref()
    }
}

/// Gives every part the colour a person sees. Rune fades a colour by laying it over the old one: a highlight is a
/// child of the size of its row, and a text that changes its colour is there twice. Neither is a part of its own.
/// A layer that Kumo's table names stays one.
fn mix_layers(
    parts: &mut [Part],
    writes: impl Fn(usize) -> bool,
    same: impl Fn(usize, usize) -> bool,
    text: impl Fn(usize) -> bool,
) {
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); parts.len()];
    for (i, part) in parts.iter().enumerate() {
        if let Some(up) = part.parent {
            below[up].push(i);
        }
    }
    let over = |under: Color, top: Color, share: f32| -> Color {
        std::array::from_fn(|n| top[n] * share + under[n] * (1.0 - share * top[3]))
    };
    let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.6);
    // The lit copy of a text can be bolder and so wider.
    let starts = |a: [f32; 4], b: [f32; 4]| near([a[0], a[1], 0.0, a[3]], [b[0], b[1], 0.0, b[3]]);
    let named = |path: &str| KUMO.iter().any(|m| matches!(m.what, What::Fill | What::Opacity) && fits(m.at, path));
    let fades = |path: &str| KUMO.iter().any(|m| m.what == What::TextColor && fits(m.at, path));
    for up in 0..parts.len() {
        let share = |parts: &[Part], i: usize| parts[i].opacity / parts[up].opacity.max(0.001);
        if let [a, b] = below[up][..]
            && writes(a)
            && same(a, b)
            && starts(parts[a].goal, parts[b].goal)
            && below[a].is_empty()
            && below[b].is_empty()
            // Nothing says which icon it is. Two that are both there in full are two halves of one picture.
            // Where Kumo fades the colour of the icon itself, they are its two colours.
            && (text(a) || fades(&parts[up].path) || share(parts, a) + share(parts, b) < 1.02)
        {
            // Two copies that fade against each other add up, `dissolve` in Rune. Otherwise the second covers the first.
            let (low, high) = (share(parts, a), share(parts, b));
            let rest = parts[a].ink.map(|c| c * low);
            parts[up].ink = if low + high < 1.02 {
                std::array::from_fn(|n| rest[n] + parts[b].ink[n] * high)
            } else {
                over(rest, parts[b].ink, high)
            };
            (parts[a].layer, parts[b].layer) = (true, true);
        }
        for &i in &below[up] {
            let part = &parts[i];
            if part.fill[3] > 0.0
                && !writes(i)
                && below[i].is_empty()
                && near(part.goal, parts[up].goal)
                && !named(&part.path)
            {
                parts[up].fill = over(parts[up].fill, part.fill, share(parts, i));
                parts[i].layer = true;
            }
        }
    }
}

/// Tells the survey which lines of Kumo's table had a motion to judge. A line without one checks nothing.
fn used(n: usize) {
    static USED: Mutex<Option<HashSet<usize>>> = Mutex::new(None);
    let Some(file) = std::env::var_os("TEAR_SURVEY") else { return };
    let line = |mark: &str, m: &Move| format!("-\t{mark}\t{} {:?}\n", m.at, m.what);
    let mut lines = String::new();
    let mut used = USED.lock().expect("no thread stops while it holds the lock");
    let used = used.get_or_insert_with(|| {
        lines = KUMO.iter().map(|m| line("=table", m)).collect();
        HashSet::new()
    });
    if used.insert(n) {
        lines += &line("=used", KUMO[n]);
        let mut file = std::fs::OpenOptions::new().append(true).create(true).open(file).expect("the survey file opens");
        file.write_all(lines.as_bytes()).expect("the survey is written");
    }
}

/// From Rune's linear colour to Oklab times alpha, the space in which a browser mixes Kumo's colours.
fn oklab([r, g, b, a]: Color) -> Color {
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        a * (0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s),
        a * (1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s),
        a * (0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s),
        a,
    ]
}

/// Compares the screen after its history with the same state drawn from nothing.
pub fn same_as_fresh(now: &Frame, fresh: &Frame) -> Result<(), Failure> {
    let there: HashMap<&str, usize> = fresh.parts.iter().enumerate().map(|(i, p)| (p.path.as_str(), i)).collect();
    // A listed opacity can follow the pointer or the focus, which the fresh window does not have.
    // The words of a masked field change places at once, sensitive-input.tsx:395 and :401.
    // The ring of an outline button gives way to its border under the pointer, button.tsx:82.
    let words = ["mask/#0/#0/#0", "mask/#0/#0/#1", "outline/#0/#1", "outline/#0/#0/#1"];
    let hovers = |path: &str| {
        KUMO.iter().any(|m| m.what == What::Opacity && fits(m.at, path)) || words.iter().any(|at| fits(at, path))
    };
    let mut skip = vec![false; now.parts.len()];
    for (i, part) in now.parts.iter().enumerate() {
        skip[i] = part.parent.is_some_and(|p| skip[p]) || hovers(&part.path);
        if part.free || part.layer || !part.paints || part.opacity < 0.01 {
            continue;
        }
        let Some(&j) = there.get(part.path.as_str()) else { continue };
        // Neither is drawn, or it is a thumb that takes its place only once the library has seen a scroll.
        if part.hidden && fresh.parts[j].hidden || fits("*-scrollbar-thumb", &part.path) {
            continue;
        }
        let (a, b) = (now.boxes(i).0, fresh.boxes(j).0);
        let (o, p) = (part.opacity, fresh.parts[j].opacity);
        if a.iter().zip(b).any(|(a, b)| (a - b).abs() > 0.6) || (!skip[i] && (o - p).abs() > 0.01) {
            return Err(Failure::assert(
                "motion-leaves-no-trace",
                format!("{} rests at {a:.1?}, opacity {o:.2}. Without motion: {b:.1?}, opacity {p:.2}", part.path),
            ));
        }
    }
    Ok(())
}
