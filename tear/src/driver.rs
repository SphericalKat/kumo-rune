//! Runs a view without a window, and drives it with the pointer, the keyboard and the clock.

use rune::a11y::Role;
use rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, Tx};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};
use tear_host::{Choice, Failure, GenDesc, Host, HostCtx, Hosts, Test, TestInfo, World, g};

use crate::media;
use crate::motion::{FRAME, Frame, Watch, same_as_fresh};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Act {
    /// Moves the pointer in a straight line, as a hand does.
    Move(String),
    /// Moves the pointer there and clicks.
    Click(String),
    /// Presses this far right of the middle of the spot, pulls to the right by the second number, and lets go.
    Drag(String, i32, i32),
    /// The same, slowing down over the last few points.
    SlowClick(String),
    /// Scrolls the view under the pointer by this many points, positive down.
    Wheel(f32),
    Key(String),
    Type(String),
    Paste(String),
    Wait(u32),
    /// The system turns from light to dark or back. The pointer and the focus stay where they are.
    Theme,
}

impl Act {
    /// The spot this action clicked.
    pub fn clicked(&self) -> Option<&str> {
        match self {
            Act::Click(spot) | Act::SlowClick(spot) => Some(spot),
            _ => None,
        }
    }
}

/// An action, how long a press is held, and when the next action comes. All times are in frames of 1/60 s.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Step {
    act: Act,
    hold: u32,
    /// Nothing: after everything has come to rest.
    then: Option<u32>,
}

pub const SIZE: (f32, f32) = (600.0, 500.0);
const ENV: Env = Env { system_dark: false, scale: 2.0 };

type Check<S> = fn(&App<S>, &Act) -> Result<(), Failure>;

/// One screen and the rules it keeps. `spots` are element keys or accessible names.
pub type Keep<S> = fn(&S) -> Box<dyn FnOnce(&mut S)>;

pub struct Model<S: 'static> {
    pub id: &'static str,
    pub steps: u32,
    pub init: fn() -> S,
    pub view: fn(&S, &mut Cx<S>) -> El,
    pub poll: Option<fn(&mut S, f64, &mut Tx) -> bool>,
    /// Sees every key before the focused element, as `App::on_key_capture` does.
    pub key_capture: Option<fn(&mut S, &KeyEvent, &mut Tx) -> bool>,
    /// Copies what the fresh window of the comparison would overwrite, and puts it back. The Sidebar's phone sheet notes
    /// the focus when it mounts, and the fresh window has none.
    pub keep: Option<Keep<S>>,
    /// Runs before every action. A model remembers there what its rules compare with.
    pub note: fn(&S),
    pub spots: &'static [&'static str],
    pub keys: &'static [&'static str],
    pub texts: &'static [&'static str],
    pub pastes: &'static [&'static str],
    pub waits: &'static [u32],
    /// Spot, points right of its middle, points to pull it to the right.
    pub drags: &'static [(&'static str, i32, i32)],
    pub wheels: &'static [f32],
    pub check: Check<S>,
}

impl<S> Clone for Model<S> {
    fn clone(&self) -> Self {
        Model { ..*self }
    }
}

pub struct App<S: 'static> {
    pub rt: Runtime<S>,
    key_capture: Option<fn(&mut S, &KeyEvent, &mut Tx) -> bool>,
    /// The last text put on the clipboard by the last action.
    pub copied: Option<String>,
    /// Whether the last action pointed at a control that was on screen and enabled.
    pub hit: bool,
    /// The screen before the last action, and before the one ahead of it if that was cut short.
    before: Vec<ElementInfo>,
    earlier: Vec<ElementInfo>,
    pointer: (f32, f32),
    /// The path of the control with the focus, unless the pointer put it there.
    given: Option<String>,
    down: bool,
    /// The path of the focus before the last press.
    pressed_with: Option<String>,
    /// Whether the last action was cut short by this one.
    hurried: bool,
    /// The spot of the last action, if that was a click cut short.
    turnable: Option<String>,
    /// Seconds since the last frame that was checked, and whether it had motion.
    unseen: f64,
    moving: bool,
    watch: Watch,
}

impl<S> App<S> {
    /// The logical time after the last action.
    pub fn clock(&self) -> f64 {
        self.rt.clock()
    }

    pub fn at(&self, spot: &str) -> Option<ElementInfo> {
        self.rt.elements().into_iter().find(|e| shows(e, spot))
    }

    /// Whether the spot was on screen before the last action.
    pub fn had(&self, spot: &str) -> bool {
        self.before.iter().any(|e| shows(e, spot))
    }

    /// The elements as they were before the last action.
    pub fn before_elements(&self) -> &[ElementInfo] {
        &self.before
    }

    /// The spot as it was before the last action.
    pub fn had_element(&self, spot: &str) -> Option<ElementInfo> {
        self.before.iter().find(|e| shows(e, spot)).cloned()
    }

    /// Whether the spot had focus before the last action.
    pub fn had_focus(&self, spot: &str) -> bool {
        self.before.iter().any(|e| e.focused && shows(e, spot))
    }

    pub fn focus(&self) -> Option<ElementInfo> {
        self.rt.elements().into_iter().find(|e| e.focused && !e.exiting)
    }

    pub fn is_focused(&self, spot: &str) -> bool {
        self.at(spot).is_some_and(|e| e.focused)
    }

    pub fn count(&self, role: &str) -> usize {
        self.rt.elements().iter().filter(|e| e.role == role && !e.exiting).count()
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0).ceil() as u32 {
            self.frame(FRAME);
        }
    }

    fn frame(&mut self, seconds: f64) {
        // Toasts move by a timer that wakes for every frame, which the runtime does not count as motion.
        let mut moving =
            self.rt.frame(seconds) || self.rt.next_wake().is_some_and(|wait| wait.as_secs_f64() < 1.1 * FRAME);
        for id in self.rt.core_mut().take_after_presented() {
            self.rt.core_mut().answer_after_presented(id, rune::PresentedOutcome::Presented(None));
            moving = true;
        }
        self.unseen += seconds;
        if self.down {
            self.watch.held = Some((self.pointer, self.rt.clock()));
        }
        // The clipboard takes every text, and the app hears of it in the next frame.
        if let Some(write) = self.rt.take_copy_request() {
            self.copied = Some(write.to_string());
            if let Some(id) = write.id() {
                self.rt.complete_copy(id, Ok(()));
                moving = true;
            }
        }
        // The focus follows a press a frame later.
        if self.watch.pressed_at.is_some_and(|at| self.rt.clock() - at < 3.0 * FRAME)
            && self.focus().is_some_and(|e| Some(&e.path) != self.pressed_with.as_ref())
        {
            self.watch.refocused_at = self.watch.pressed_at;
        }
        let at = self.rt.pointer().unwrap_or((-1.0, -1.0));
        let given = self.focus().filter(|e| e.focus_visible || !crate::toast::contains(e.rect, at)).map(|e| e.path);
        if given.is_some() && given != self.given {
            self.watch.given_at = Some(self.rt.clock());
        }
        self.given = given;
        // A frame like the one before says nothing new. A pointer on its way is seen 60 times a second.
        let new = moving || self.moving || self.watch.touched || self.unseen > 6.0 * FRAME;
        if new && self.unseen > FRAME - 0.001 {
            let turn = |key: &str| self.rt.presented_pose(key).map(|p| p.rotation());
            self.watch.see(Frame::new(self.rt.clock(), self.rt.elements(), turn));
            (self.unseen, self.moving) = (0.0, moving);
        } else if !new {
            self.watch.quiet = self.rt.clock();
        }
    }

    fn press(&mut self, x: f32, y: f32) {
        self.pressed_with = self.focus().map(|e| e.path);
        self.rt.pointer_down(x, y);
        self.down = true;
        self.watch.pressed_at = Some(self.rt.clock());
    }

    /// Whether this key was on the screen before the last action or shortly before that.
    pub fn lately_had(&self, key: &str) -> bool {
        self.before.iter().chain(&self.earlier).any(|e| e.key.as_deref() == Some(key))
    }

    /// Whether a menu or a dialog was open before the last action or shortly before that. Its backdrop takes a press.
    pub fn lately_modal(&self) -> bool {
        self.before.iter().chain(&self.earlier).any(|e| ["menu", "dialog", "alertdialog"].contains(&e.role))
    }

    /// Whether this action came before the one ahead of it had come to rest.
    pub fn cut_in(&self) -> bool {
        !self.earlier.is_empty()
    }

    fn touch(&mut self, by_key: bool) {
        (self.watch.touched, self.watch.by_key) = (true, by_key);
    }

    fn slide(&mut self, spot: &str, slow: bool) {
        let Some(e) = self.at(spot) else { return };
        let (x0, y0) = self.pointer;
        let [x, y, w, h] = e.rect;
        let (x1, y1) = (x + w / 2.0, y + h / 2.0);
        let far = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0);
        let steps = if self.hurried && !slow { far.min(12.0) } else { far };
        for i in 1..=steps as u32 {
            let t = i as f32 / steps;
            self.rt.pointer_move(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
            self.touch(false);
            self.frame(1.0 / 240.0);
            if slow && i as f32 > steps - 30.0 {
                self.run(0.15);
            }
        }
        self.pointer = (x1, y1);
        self.hit = self.under(spot);
    }

    /// Whether the pointer is on the spot. A part in motion can leave the place where the pointer went.
    fn under(&self, spot: &str) -> bool {
        let (px, py) = self.pointer;
        self.at(spot).is_some_and(|e| {
            let [x, y, w, h] = e.rect;
            !e.disabled && (x..=x + w).contains(&px) && (y..=y + h).contains(&py)
        })
    }

    fn apply(&mut self, step: &Step) {
        (self.copied, self.hit) = (None, false);
        self.turnable = step.act.clicked().filter(|_| step.then.is_some()).map(str::to_owned);
        let before = std::mem::replace(&mut self.before, self.rt.elements());
        self.earlier = if self.hurried { before } else { Vec::new() };
        // Waiting and a change of the theme are no input: what the last key began goes on.
        let idle = matches!(step.act, Act::Wait(_) | Act::Theme);
        self.touch(matches!(step.act, Act::Key(_) | Act::Type(_)) || idle && self.watch.by_key);
        match &step.act {
            Act::Move(spot) => self.slide(spot, false),
            Act::Click(spot) | Act::SlowClick(spot) => {
                self.slide(spot, matches!(step.act, Act::SlowClick(_)));
                let (x, y) = self.pointer;
                self.press(x, y);
                self.touch(false);
                self.run(f64::from(step.hold + 1) * FRAME);
                // A click needs the part under the pointer at the press and at the release, as in a browser.
                self.hit &= self.under(spot);
                self.rt.pointer_up(x, y);
                self.down = false;
                self.watch.released_at = Some(self.rt.clock());
                self.touch(false);
            }
            Act::Drag(spot, off, by) => {
                self.slide(spot, false);
                let (mut x, y) = self.pointer;
                x += *off as f32;
                self.rt.pointer_move(x, y);
                self.press(x, y);
                self.touch(false);
                self.run(f64::from(step.hold + 1) * FRAME);
                for _ in 0..by.abs() {
                    x += by.signum() as f32;
                    self.rt.pointer_move(x, y);
                    self.touch(false);
                    self.frame(1.0 / 240.0);
                }
                self.rt.pointer_up(x, y);
                self.down = false;
                self.watch.released_at = Some(self.rt.clock());
                self.touch(false);
                self.pointer = (x, y);
            }
            Act::Wheel(dy) => {
                let (x, y) = self.pointer;
                self.rt.wheel(x, y, *dy);
            }
            Act::Key(name) => {
                let shift = matches!(
                    name.as_str(),
                    "BackTab" | "ShiftLeft" | "ShiftRight" | "ShiftUp" | "ShiftDown" | "ShiftHome" | "ShiftEnd"
                );
                let base = name.strip_prefix("Shift").filter(|_| name != "ShiftLeft").unwrap_or(name);
                let base = if name == "ShiftLeft" { "Left" } else { base };
                let mods = if shift { Mods::SHIFT } else { Mods::NONE };
                let event = KeyEvent { key: key(base), mods };
                let mut used = false;
                if let Some(capture) = self.key_capture {
                    self.rt.update(|s, tx| used = capture(s, &event, tx));
                }
                if !used {
                    if matches!(name.as_str(), "Enter" | "Space") {
                        let now = self.rt.clock();
                        self.watch.pressed_at = Some(now);
                        self.watch.released_at = Some(now);
                    }
                    self.rt.key(event);
                }
            }
            Act::Type(text) => {
                for c in text.chars() {
                    self.rt.key(KeyEvent { key: Key::Text(c.to_string()), mods: Mods::NONE });
                    self.frame(FRAME);
                }
            }
            Act::Paste(text) => self.rt.paste(text.clone()),
            Act::Theme => {
                self.rt.set_system_dark(!self.rt.env().system_dark);
                self.watch.recolour();
            }
            Act::Wait(ms) => self.run(f64::from(*ms) / 1000.0),
        }
        self.hurried = step.then.is_some();
        match step.then {
            Some(frames) => self.run(f64::from(frames) * FRAME),
            None => {
                self.run(0.4);
                // A timer can start a motion just before. Rest begins when it has ended.
                for _ in 0..60 {
                    if !self.moving {
                        break;
                    }
                    self.frame(FRAME);
                }
                self.watch.rest();
            }
        }
    }
}

fn shows(e: &ElementInfo, spot: &str) -> bool {
    let name = e.accessible_name.as_deref().or(e.label.as_deref()).or(e.text.as_deref());
    !e.exiting && (e.key.as_deref() == Some(spot) || name == Some(spot))
}

fn key(name: &str) -> Key {
    match name {
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "Tab" | "BackTab" => Key::Tab,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Home" => Key::Home,
        "End" => Key::End,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        "Backspace" => Key::Backspace,
        "Space" => Key::Text(" ".into()),
        "F6" => Key::Function(6),
        other => panic!("unknown key {other}"),
    }
}

/// Fails with `name` unless `ok`.
pub fn rule(name: &str, ok: bool, message: impl FnOnce() -> String) -> Result<(), Failure> {
    if ok { Ok(()) } else { Err(Failure::assert(name, message())) }
}

impl<S: 'static> Host for Model<S> {
    type App = App<S>;
    type Action = Step;
    type Reply = Value;
    type Snap = Value;

    fn open(&self, _: &HostCtx) -> Result<App<S>, Failure> {
        let mut rt = Runtime::new((self.init)(), self.view, SIZE, ENV);
        rt.set_window_key(Some(&next_window()));
        rt.poll = self.poll;
        let mut app = App {
            rt,
            key_capture: self.key_capture,
            copied: None,
            hit: false,
            before: Vec::new(),
            earlier: Vec::new(),
            pointer: (590.0, 490.0),
            given: None,
            down: false,
            pressed_with: None,
            hurried: false,
            turnable: None,
            unseen: 0.0,
            moving: true,
            watch: Watch::new(self.id),
        };
        app.run(0.4);
        Ok(app)
    }

    fn act(&self, app: &mut App<S>, step: Step, _: &HostCtx) -> Result<Value, Failure> {
        (self.note)(&app.rt.state);
        app.apply(&step);
        if step.then.is_none() {
            let mut faults = vec![(self.check)(app, &step.act), says_once(app)];
            if std::env::var_os("TEAR_OWN").is_none() {
                faults.extend(self.same_as_fresh(app));
            }
            for fault in faults.into_iter().filter_map(Result::err) {
                app.watch.report(fault.name.as_deref().unwrap_or("unnamed"), fault.message);
            }
        }
        if let Some(fault) = app.watch.fault.take() {
            return Err(fault);
        }
        Ok(json!({ "copied": app.copied, "focus": app.focus().map(|e| e.key.or(e.label)) }))
    }

    fn observe(&self, app: &App<S>, _: &HostCtx) -> Option<Value> {
        let shown = |e: ElementInfo| (!e.exiting).then(|| e.text.or(e.label)).flatten();
        Some(json!(app.rt.elements().into_iter().filter_map(shown).collect::<Vec<_>>()))
    }
}

impl<S: 'static> Model<S> {
    /// Draws the same state in a window without a past and compares.
    fn same_as_fresh(&self, app: &mut App<S>) -> [Result<(), Failure>; 2] {
        let put_back = self.keep.map(|keep| keep(&app.rt.state));
        let state = std::mem::replace(&mut app.rt.state, (self.init)());
        let mut fresh = Runtime::new(state, self.view, SIZE, app.rt.env());
        fresh.set_window_key(Some(&next_window()));
        for _ in 0..4 {
            fresh.frame(1.0);
        }
        // Text that this screen holds but hides can follow the pointer, which the fresh window does not have.
        let texts = |elements: &[ElementInfo], least: f32| -> Vec<String> {
            let shown = |e: &&ElementInfo| !e.exiting && e.opacity >= least;
            elements.iter().filter(shown).filter_map(|e| e.text.as_deref().map(str::to_owned)).collect()
        };
        let mut drawn = texts(&app.rt.elements(), 0.0);
        let missing: Vec<String> = texts(&fresh.elements(), 0.01)
            .into_iter()
            .filter(|text| match drawn.iter().position(|t| t == text) {
                Some(at) => {
                    drawn.swap_remove(at);
                    false
                }
                None => true,
            })
            .collect();
        let frame = Frame::new(fresh.clock(), fresh.elements(), |_| None);
        app.rt.state = std::mem::replace(&mut fresh.state, (self.init)());
        if let Some(put_back) = put_back {
            put_back(&mut app.rt.state);
        }
        let shown = rule("the-screen-shows-the-state", missing.is_empty(), || {
            format!("{missing:?} is missing. The same state shows it in a fresh window")
        });
        [shown, app.watch.last().map_or(Ok(()), |now| same_as_fresh(now, &frame))]
    }
}

/// A text that is drawn twice for its colour fade must still be read once.
fn says_once<S>(app: &App<S>) -> Result<(), Failure> {
    // A text of the author can repeat itself. Only a name that was put together is judged.
    for e in app.rt.elements().iter().filter(|e| !e.exiting && e.text.is_none()) {
        let words: Vec<&str> = e.accessible_name.as_deref().unwrap_or_default().split_whitespace().collect();
        let (first, second) = words.split_at(words.len() / 2);
        rule("a-name-says-its-words-once", words.is_empty() || first != second, || {
            format!("{} is named {:?}", e.path, words.join(" "))
        })?;
    }
    let tree = app.rt.accessibility_tree();
    let nodes: std::collections::HashMap<_, _> = tree.nodes.iter().map(|(id, node)| (*id, node)).collect();
    for (_, parent) in &tree.nodes {
        // Outside a control. Rune itself leaves out what a control's name already says.
        let mut read = std::collections::HashSet::new();
        for node in parent.children().iter().filter_map(|id| nodes.get(id)) {
            if node.role() != Role::Label {
                continue;
            }
            // Two times that read the same, such as the time and the length at the end, are two texts.
            if let (Some(text), Some(b)) = (node.value().or(node.label()), node.bounds())
                && !media::is_time(text)
            {
                let place = [b.x0, b.y0].map(|v| v.round() as i64);
                rule("a-text-is-read-once", read.insert((text.to_owned(), place)), || {
                    format!("{text:?} is in the tree twice at {place:?} of {:?} {:?}", parent.role(), parent.label())
                })?;
            }
        }
    }
    Ok(())
}

/// Half of the steps wait for rest. The others are cut short after 17 to 300 ms.
fn step(name: &str, act: Act) -> Choice<Step> {
    let hold = if act.clicked().is_some() || matches!(act, Act::Drag(..)) { g::int(0, 12) } else { g::constant(0) };
    let then: GenDesc = g::frequency([(1, g::constant(Value::Null)), (1, g::int(1, 18))]);
    Choice::generated(name, g::object([("act", g::constant(json!(act))), ("hold", hold), ("then", then)]))
}

impl<S: 'static> Test for Model<S> {
    type State = ();
    type Action = Step;

    fn info(&self) -> TestInfo {
        TestInfo {
            id: self.id.to_owned(),
            description: None,
            max_steps: Some(self.steps),
            bug: None,
            services: None,
            hosts: vec!["ui".to_owned()],
            concurrency: None,
            allow_pending: None,
            processes: None,
            cover: None,
        }
    }

    fn hosts(&self) -> Hosts {
        Hosts::new().host("ui", self.clone())
    }

    fn state(&self) {}

    fn choices(&self, w: &World<'_, ()>) -> Vec<Choice<Step>> {
        let app = w.app::<App<S>>("ui");
        let on_screen = self.spots.iter().filter(|s| app.at(s).is_some());
        let mut all: Vec<_> = on_screen
            .flat_map(|s| {
                [
                    step("click", Act::Click(s.to_string())).weight(2),
                    step("slowclick", Act::SlowClick(s.to_string())),
                    step("move", Act::Move(s.to_string())),
                ]
            })
            .collect();
        all.extend(self.keys.iter().map(|k| step("key", Act::Key(k.to_string())).weight(2)));
        all.extend(self.texts.iter().map(|t| step("type", Act::Type(t.to_string()))));
        all.extend(self.pastes.iter().map(|t| step("paste", Act::Paste(t.to_string()))));
        all.extend(self.waits.iter().map(|ms| step("wait", Act::Wait(*ms))));
        let drags = self.drags.iter().filter(|(s, ..)| app.at(s).is_some());
        all.extend(drags.map(|(s, off, by)| step("drag", Act::Drag(s.to_string(), *off, *by))));
        all.push(step("theme", Act::Theme));
        all.extend(self.wheels.iter().map(|dy| step("wheel", Act::Wheel(*dy))));
        // The same click again turns a motion halfway. By chance alone that is rare in a model with many controls.
        if let Some(spot) = app.turnable.as_ref().filter(|s| app.at(s).is_some()) {
            let others = all.len() as u32;
            all.push(step("again", Act::Click(spot.clone())).weight(others));
        }
        all
    }

    fn act(&self, w: &mut World<'_, ()>, act: Step) -> Result<(), Failure> {
        w.send("ui", act);
        Ok(())
    }
}

/// Every window has its own name, as in the native host. The library may tell windows apart by it.
fn next_window() -> String {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    format!("window-{}", COUNT.fetch_add(1, Ordering::Relaxed))
}
