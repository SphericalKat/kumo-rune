//! Checks every drawn frame against the transitions in Kumo's source.
//!
//! [`KUMO`] lists what Kumo animates. A listed property follows its CSS transition frame by frame, also when it turns
//! around halfway. Everything else lands at once.

use std::collections::{HashMap, VecDeque};

use rune::ElementInfo;
use tear_host::Failure;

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
    /// With the ancestors' share.
    opacity: f32,
    scale: f32,
    fill: Color,
    ink: Color,
    /// Rides a scroll, repeats without end, or is the caret's field.
    free: bool,
    paints: bool,
}

type Color = [f32; 4];

pub struct Frame {
    pub time: f64,
    pub parts: Vec<Part>,
}

impl Frame {
    pub fn new(time: f64, elements: Vec<ElementInfo>) -> Frame {
        let color = |c: Option<rune::Color>| c.map_or([0.0; 4], |c| [c.r * c.a, c.g * c.a, c.b * c.a, c.a]);
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut parts: Vec<Part> = Vec::with_capacity(elements.len());
        for e in elements {
            let twin = seen.entry(e.path.clone()).or_default();
            *twin += 1;
            let path = if *twin > 1 { format!("{} (copy {twin})", e.path) } else { e.path };
            let fill = color(e.effective_fill);
            let up = e.parent.and_then(|p| parts.get(p)).is_some_and(|p| p.free);
            parts.push(Part {
                path,
                parent: e.parent,
                leaving: e.exiting,
                inert: e.inert,
                expanded: e.expanded,
                rect: e.rect,
                goal: e.target,
                opacity: e.opacity,
                scale: e.scale,
                fill,
                ink: color(e.text_color),
                free: up || e.scrolling || e.loop_phase.is_some() || e.revealing,
                paints: fill[3] > 0.0 || e.text.is_some() || e.border_color.is_some() || e.role == "icon",
            });
        }
        let holders: Vec<usize> = parts.iter().filter(|p| p.paints).filter_map(|p| p.parent).collect();
        for mut at in holders {
            while !std::mem::replace(&mut parts[at].paints, true) {
                let Some(up) = parts[at].parent else { break };
                at = up;
            }
        }
        Frame { time, parts }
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

    /// Place in the parent and size, drawn and wanted.
    fn boxes(&self, i: usize) -> ([f32; 4], [f32; 4]) {
        let (p, up) = (&self.parts[i], self.up(i));
        let place = |r: [f32; 4], base: [f32; 4], outer: f32, own: f32| {
            [(r[0] - base[0]) / outer, (r[1] - base[1]) / outer, r[2] / own, r[3] / own]
        };
        let (base, goal, outer) = up.map_or(([0.0; 4], [0.0; 4], 1.0), |u| (u.rect, u.goal, u.scale));
        (place(p.rect, base, outer.max(0.01), p.scale.max(0.01)), place(p.goal, goal, 1.0, 1.0))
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
    Width,
    Height,
    /// A turn by 180 degrees, read from the box around the turned square.
    HalfTurn,
    Fill,
    TextColor,
}

/// CSS `cubic-bezier`.
#[derive(Clone, Copy)]
pub struct Ease(pub f32, pub f32, pub f32, pub f32);

impl Ease {
    fn at(self, t: f32) -> f32 {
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
}

/// One transition of Kumo.
pub struct Move {
    /// The end of the element's path. `*` stands for the part's name.
    pub at: &'static str,
    pub what: What,
    pub ms: f64,
    /// The time on the way out, where it differs.
    pub out: f64,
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
        let from = self.at(m.ease, time);
        let running = time < self.begin + self.length;
        let factor = if running && (to - self.back).abs() < 0.01 {
            (self.done(m.ease, time) * self.factor + 1.0 - self.factor).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let back = if factor < 1.0 { self.to } else { from };
        Css { from, to, begin: time, length: ms / 1000.0 * f64::from(factor), back, factor }
    }
}

struct Track {
    now: Css,
    before: Css,
    /// The colours at both ends of a fill, once seen at rest.
    ends: [Option<Color>; 2],
    log: VecDeque<String>,
    missed: bool,
    seen: f64,
}

/// A stretch of frames in which a timed value changes.
struct Run {
    at: Color,
    from: Color,
    begin: f64,
    /// The longest way in one frame.
    step: f32,
    on: bool,
    /// Not cut into by an action.
    whole: bool,
    seen: f64,
}

/// How often in a row an unlisted value changed.
#[derive(Default)]
struct Still {
    look: Option<([f32; 4], f32, f32, Color, Color)>,
    runs: [u32; 5],
}

#[derive(Default)]
pub struct Watch {
    last: Option<Frame>,
    tracks: HashMap<(String, usize), Track>,
    runs: HashMap<(String, usize), Run>,
    stills: HashMap<String, Still>,
    known: HashMap<String, Vec<usize>>,
    /// Whether the input since the last frame came from the keyboard.
    pub by_key: bool,
    /// Whether anything happened since the last frame.
    pub touched: bool,
    key_until: f64,
    pub fault: Option<Failure>,
}

impl Watch {
    pub fn see(&mut self, frame: Frame) {
        if self.touched {
            self.key_until = if self.by_key { frame.time + 0.1 } else { f64::NEG_INFINITY };
        }
        for i in 0..frame.parts.len() {
            if frame.parts[i].free {
                continue;
            }
            let mut listed = Vec::new();
            for n in self.moves(&frame.parts[i].path) {
                listed.push(KUMO[n].what);
                self.follow(&frame, i, n, KUMO[n]);
            }
            self.lands(&frame, i, &listed);
        }
        let time = frame.time;
        self.tracks.retain(|_, t| t.seen == time);
        self.runs.retain(|_, r| r.seen == time);
        let paths: std::collections::HashSet<&str> = frame.parts.iter().map(|p| p.path.as_str()).collect();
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
        self.last.as_ref().map_or(frame.time, |l| l.time.max(frame.time - FRAME))
    }

    fn fail(&mut self, name: &str, message: String) {
        // `TEAR_RULE` looks for one rule and `TEAR_PART` at some elements only, to find a fault behind another one.
        let asked = |var, text: &str| std::env::var(var).map_or(true, |want| text.contains(&want));
        let wanted = asked("TEAR_RULE", name) && asked("TEAR_PART", &message);
        // `TEAR_SURVEY` names a file that collects every motion fault, and lets the run go on.
        if let Some(file) = std::env::var_os("TEAR_SURVEY") {
            use std::io::Write;
            let mut file =
                std::fs::OpenOptions::new().append(true).create(true).open(file).expect("the survey file opens");
            file.write_all(format!("{name}\t{message}\n").as_bytes()).expect("the survey is written");
        } else if wanted && self.fault.is_none() {
            self.fault = Some(Failure::assert(name, message));
        }
    }

    /// Holds a listed property to its transition.
    fn follow(&mut self, frame: &Frame, i: usize, n: usize, m: &Move) {
        let part = &frame.parts[i];
        let Goal::At(goal_of) = m.goal else { return self.take_time(frame, i, n, m) };
        let goal = goal_of(frame, i, !part.leaving);
        let ms = if part.leaving { m.out } else { m.ms };
        let first = self.last.is_none();
        let before = self.before(frame);
        let track = self.tracks.entry((part.path.clone(), n)).or_insert_with(|| {
            let rest = Css::rest(if first || !m.enters { goal } else { goal_of(frame, i, false) });
            Track { now: rest, before: rest, ends: [None; 2], log: VecDeque::new(), missed: false, seen: 0.0 }
        });
        track.seen = frame.time;
        if (goal - track.now.to).abs() > 0.05 {
            track.before = track.now;
            track.now = track.now.turn(m, goal, ms, before);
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
            What::Width => (own[2], 0.6),
            What::Height => (own[3], 0.6),
            What::HalfTurn => (part.rect[2] / part.goal[2].max(0.1), 0.05),
            What::Fill => {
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
                (if long > 0.0 { dot / long } else { track.now.to }, if over { 0.02 } else { 0.25 })
            }
            What::TextColor => unreachable!("a text colour is timed"),
        };
        if m.keys == Keys::Either && frame.time <= self.key_until && (seen - shape(goal)).abs() <= slack {
            track.now = Css::rest(goal);
            track.before = track.now;
        }
        let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
        for step in 0..=16 {
            let t = frame.time + (f64::from(step) / 8.0 - 1.0) * FRAME;
            let css = if t < track.now.begin { &track.before } else { &track.now };
            let v = shape(css.at(m.ease, t));
            (low, high) = (low.min(v), high.max(v));
        }
        let since = (frame.time - track.now.begin) * 1000.0;
        track.log.push_back(format!("{since:.0} ms: {seen:.2}, Kumo {low:.2} to {high:.2}"));
        if track.log.len() > 7 {
            track.log.pop_front();
        }
        let off = seen < low - slack || seen > high + slack;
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
            What::Width => (one(own[2]), 0.3),
            What::Height => (one(own[3]), 0.3),
            What::HalfTurn => (one(part.rect[2] / part.goal[2].max(0.1)), 0.02),
            What::Fill => (part.fill, 0.01),
            What::TextColor => (part.ink, 0.01),
        };
        let gap = |a: &Color, b: &Color| a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
        let before = self.before(frame);
        let free = m.keys == Keys::Either && frame.time <= self.key_until;
        let run = self.runs.entry((part.path.clone(), n)).or_insert(Run {
            at: value,
            from: value,
            begin: before,
            step: 0.0,
            on: false,
            whole: true,
            seen: 0.0,
        });
        run.seen = frame.time;
        let step = gap(&run.at, &value);
        let moves = step > slack * if run.on { 0.1 } else { 1.0 };
        let old = std::mem::replace(&mut run.at, value);
        if moves && (!run.on || self.touched) {
            (run.whole, run.from, run.begin, run.step) = (!run.on, old, before, 0.0);
        }
        let ended = run.on && !moves;
        run.on = moves;
        run.step = run.step.max(step);
        let (took, total) = ((frame.time - run.begin) * 1000.0, gap(&run.from, &value));
        let frames = (m.ms.max(m.out) / 1000.0 / FRAME).ceil();
        let steepest = (0..64)
            .map(|t| (f64::from(t) / 64.0, m.ease))
            .map(|(t, e)| e.at((t + 1.0 / frames).min(1.0) as f32) - e.at(t as f32))
            .fold(0.0, f32::max);
        let named = format!("{:?} of {}", m.what, part.path);
        if moves && took > m.ms.max(m.out) + 2.5 * FRAME * 1000.0 {
            self.fail(
                "a-motion-ends-on-time",
                format!("{named} still changes after {took:.0} ms, Kumo takes {:.0}", m.ms),
            );
        } else if ended && run.whole && !free && total > slack * 4.0 && run.step > total * (steepest + 0.15) {
            let share = run.step / total * 100.0;
            let most = steepest * 100.0;
            self.fail(
                "no-jump-where-kumo-moves",
                format!("{named} makes {share:.0}% of its way in one frame. In Kumo it is {most:.0}% at most"),
            );
        }
    }

    /// Holds everything that Kumo does not animate to its place.
    fn lands(&mut self, frame: &Frame, i: usize, listed: &[What]) {
        let part = &frame.parts[i];
        if !part.paints || part.opacity < 0.01 {
            self.stills.remove(&part.path);
            return;
        }
        let (own, goal) = frame.boxes(i);
        // How far the part is from where layout wants it. A fixed shift is a style, a changing one is a motion.
        let away: [f32; 4] = std::array::from_fn(|n| own[n] - goal[n]);
        let has = |what: &[What]| what.iter().any(|w| listed.contains(w));
        // A turned or growing part moves around its origin.
        let turned = has(&[What::HalfTurn, What::Scale]);
        let still = self.stills.entry(part.path.clone()).or_default();
        let look = (away, frame.opacity(i).unwrap_or(1.0), frame.scale(i), part.fill, part.ink);
        let old = still.look.replace(look).unwrap_or(look);
        let far = |a: &[f32], b: &[f32], by: f32| a.iter().zip(b).any(|(a, b)| (a - b).abs() > by);
        let changed = [
            !turned
                && ([What::X, What::Y, What::Width, What::Height].iter().enumerate())
                    .any(|(n, w)| !has(&[*w]) && (old.0[n] - away[n]).abs() > 0.2),
            !has(&[What::Opacity]) && (old.1 - look.1).abs() > 0.004,
            !has(&[What::Scale]) && (old.2 - look.2).abs() > 0.001,
            !has(&[What::Fill]) && far(&old.3, &look.3, 0.004),
            !has(&[What::TextColor]) && far(&old.4, &look.4, 0.004),
        ];
        let mut fault = None;
        for (n, (run, changed)) in still.runs.iter_mut().zip(changed).enumerate() {
            *run = if changed && !self.touched { *run + 1 } else { 0 };
            if *run > 2 {
                fault = Some(n);
            }
        }
        if let Some(n) = fault {
            let what = ["place or size", "opacity", "scale", "fill", "text colour"][n];
            let message = match n {
                0 => format!("{} is drawn at {own:.1?} and belongs at {goal:.1?}", part.path),
                _ => format!("{} changes its {what} over several frames, from {old:?} to {look:?}", part.path),
            };
            self.fail("only-what-kumo-animates-moves", message);
        }
    }

    /// At rest: nothing on its way out.
    pub fn rest(&mut self) {
        let left = self.last.as_ref().and_then(|f| f.parts.iter().find(|p| p.leaving)).map(|p| p.path.clone());
        if let Some(path) = left {
            self.fail("nothing-is-left-behind", format!("{path} still leaves"));
        }
    }

    pub fn last(&self) -> Option<&Frame> {
        self.last.as_ref()
    }
}

/// Compares the screen after its history with the same state drawn from nothing.
pub fn same_as_fresh(now: &Frame, fresh: &Frame) -> Result<(), Failure> {
    let there: HashMap<&str, usize> = fresh.parts.iter().enumerate().map(|(i, p)| (p.path.as_str(), i)).collect();
    for (i, part) in now.parts.iter().enumerate() {
        if part.free || !part.paints || part.opacity < 0.01 {
            continue;
        }
        let Some(&j) = there.get(part.path.as_str()) else { continue };
        let (a, b) = (now.boxes(i).0, fresh.boxes(j).0);
        let (o, p) = (part.opacity, fresh.parts[j].opacity);
        if a.iter().zip(b).any(|(a, b)| (a - b).abs() > 0.6) || (o - p).abs() > 0.01 {
            return Err(Failure::assert(
                "motion-leaves-no-trace",
                format!("{} rests at {a:.1?}, opacity {o:.2}. Without motion: {b:.1?}, opacity {p:.2}", part.path),
            ));
        }
    }
    Ok(())
}
