//! The docs site's menu icon: the character for cloud, which folds into three bars under the pointer.

use std::cell::Cell;

use rune::{Color, Easing, El, LiveShape, Path, Shape, Tx, el};

use crate::State;

const EASE: Easing = Easing::cubic(0.4, 0.0, 0.2, 1.0);
const SECONDS: f64 = 0.8;
/// Kumo's icon is 108 by 107 in a box of 20 by 19.8 points. Rune rounds that box to 40 by 40 pixels on a 2x screen
/// and would stretch the drawing, so the view is square too.
const VIEW: f32 = 108.0;
/// The strokes of the character show only below this line.
const CLIP_TOP: f32 = 25.0;

/// One stroke of the character: its outline, how far it moves, its height when folded, and its delay.
struct Stroke {
    points: &'static [[f32; 2]],
    shift: f32,
    squash: f32,
    fades: bool,
    clipped: bool,
    delay: f64,
}

/// One bar: `x`, `y`, width and height at rest, then folded.
struct Bar {
    rest: [f32; 4],
    folded: [f32; 4],
    fades: bool,
}

const fn stroke(points: &'static [[f32; 2]], shift: f32, delay: f64) -> Stroke {
    Stroke { points, shift, squash: 0.01, fades: false, clipped: true, delay }
}

const STROKES: [Stroke; 14] = [
    Stroke {
        points: &[[48.8398, 2.75977], [57.5998, 2.75977], [57.5998, 52.9198], [48.8398, 52.9198]],
        shift: 22.0,
        squash: 0.0,
        fades: true,
        clipped: false,
        delay: 0.03,
    },
    stroke(&[[13.7998, 57.96], [93.2398, 57.96], [93.2398, 65.04], [13.7998, 65.04]], -33.0, 0.05),
    stroke(&[[0.0, 73.5601], [107.28, 73.5601], [107.28, 80.7601], [0.0, 80.7601]], 0.0, 0.1),
    stroke(
        &[
            [33.0002, 75.2402],
            [43.5602, 77.1602],
            [40.987, 81.12],
            [38.227, 85.16],
            [35.28, 89.28],
            [32.374, 93.174],
            [29.574, 96.694],
            [26.88, 99.84],
            [19.2002, 97.5602],
            [20.88, 95.454],
            [22.56, 93.134],
            [24.24, 90.6],
            [25.96, 87.96],
            [27.6, 85.32],
            [29.16, 82.68],
            [30.6, 80.04],
            [31.88, 77.56],
        ],
        -51.0,
        0.15,
    ),
    stroke(
        &[
            [6.6001, 94.92],
            [13.707, 94.76],
            [21.587, 94.6],
            [30.24, 94.44],
            [39.547, 94.267],
            [49.227, 94.067],
            [59.28, 93.84],
            [69.587, 93.533],
            [79.867, 93.253],
            [90.12, 93.0],
            [89.7601, 100.2],
            [79.813, 100.533],
            [69.813, 100.893],
            [59.76, 101.28],
            [49.867, 101.653],
            [40.347, 101.973],
            [31.2, 102.24],
            [22.587, 102.48],
            [14.667, 102.72],
            [7.44, 102.96],
        ],
        -70.0,
        0.2,
    ),
    stroke(&[[9.35986, 0.0], [97.7999, 0.0], [97.7999, 7.2], [9.35986, 7.2]], 25.0, 0.0),
    stroke(&[[17.1602, 30.2402], [42.6002, 30.2402], [42.6002, 36.4802], [17.1602, 36.4802]], -5.0, 0.05),
    stroke(&[[14.6401, 44.04], [42.4801, 44.04], [42.4801, 50.28], [14.6401, 50.28]], -19.0, 0.1),
    stroke(&[[63.96, 44.04], [93.0, 44.04], [93.0, 50.28], [63.96, 50.28]], -19.0, 0.1),
    stroke(&[[63.96, 30.2402], [89.76, 30.2402], [89.76, 36.4802], [63.96, 36.4802]], -5.0, 0.05),
    stroke(&[[2.75977, 22.9198], [10.9198, 22.9198], [10.9198, 41.7598], [2.75977, 41.7598]], 9.0, 0.02),
    stroke(&[[96.2398, 22.9198], [104.64, 22.9198], [104.64, 41.7598], [96.2398, 41.7598]], 9.0, 0.02),
    stroke(&[[2.75977, 15.8398], [104.64, 15.8398], [104.64, 22.9198], [2.75977, 22.9198]], 9.0, 0.02),
    stroke(
        &[
            [66.3599, 84.6001],
            [73.9199, 80.6401],
            [77.24, 82.733],
            [80.64, 85.013],
            [84.12, 87.48],
            [87.64, 90.053],
            [91.0, 92.654],
            [94.2, 95.28],
            [97.133, 97.773],
            [99.693, 100.133],
            [101.88, 102.36],
            [93.8399, 106.68],
            [91.8, 104.44],
            [89.36, 102.04],
            [86.52, 99.48],
            [83.4, 96.907],
            [80.12, 94.307],
            [76.68, 91.68],
            [73.187, 89.133],
            [69.747, 86.773],
        ],
        -60.0,
        0.25,
    ),
];

const BARS: [Bar; 4] = [
    Bar { rest: [9.64014, 0.120117, 88.0, 7.0], folded: [10.00014, 25.000117, 88.0, 6.0], fades: false },
    Bar { rest: [2.64014, 16.1201, 102.0, 9.0], folded: [9.638441, 47.0001, 88.026, 6.0], fades: false },
    Bar { rest: [13.6401, 58.1201, 79.0, 6.0], folded: [11.555071, 47.0001, 88.006, 6.0], fades: true },
    Bar { rest: [0.640137, 74.1201, 106.0, 6.0], folded: [9.891314, 69.0001, 87.98, 6.0], fades: false },
];

/// How far one part is folded, moving as a CSS transition does when it turns around halfway.
#[derive(Clone, Copy)]
struct Fold {
    from: f32,
    to: f32,
    start: f64,
    seconds: f64,
    /// CSS shortens a transition that turns around, by the part of the way it had gone.
    share: f32,
}

impl Fold {
    const REST: Fold = Fold { from: 0.0, to: 0.0, start: 0.0, seconds: 0.0, share: 1.0 };

    fn progress(&self, clock: f64) -> f32 {
        if clock >= self.start + self.seconds {
            1.0
        } else if clock <= self.start {
            0.0
        } else {
            EASE.eval(((clock - self.start) / self.seconds) as f32)
        }
    }

    fn at(&self, clock: f64) -> f32 {
        self.from + (self.to - self.from) * self.progress(clock)
    }

    fn turn(&self, to: f32, delay: f64, clock: f64) -> Fold {
        let from = self.at(clock);
        if from == to {
            return Fold { from: to, to, ..Fold::REST };
        }
        let progress = self.progress(clock);
        let share = if progress < 1.0 { (progress * self.share + 1.0 - self.share).clamp(0.0, 1.0) } else { 1.0 };
        Fold { from, to, start: clock + delay, seconds: SECONDS * f64::from(share), share }
    }
}

/// The menu icon's motion. One icon shows at a time, so one of these is enough.
pub struct MenuIcon {
    live: LiveShape,
    folds: [Fold; STROKES.len() + BARS.len()],
    clock: f64,
    ink: Cell<Color>,
}

impl MenuIcon {
    pub fn new() -> MenuIcon {
        MenuIcon {
            live: LiveShape::new(Shape::new()),
            folds: [Fold::REST; STROKES.len() + BARS.len()],
            clock: 0.0,
            ink: Cell::new(Color::BLACK),
        }
    }

    /// Draws the next frame while the icon moves.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) {
        let moving = self.folds.iter().any(|fold| fold.from != fold.to && self.clock < fold.start + fold.seconds);
        if moving {
            self.clock = clock;
            self.live.set(self.shape());
            if self.folds.iter().any(|fold| fold.from != fold.to && clock < fold.start + fold.seconds) {
                tx.wake_at(clock);
            }
        }
    }

    /// The icon, 20 points wide.
    pub fn build(&self, ink: Color) -> El {
        self.ink.set(ink);
        self.live.set(self.shape());
        el().size(20.0, 20.0).a11y_hidden().live_shape(&self.live).on_hover_change(|s: &mut State, inside, tx| {
            let clock = tx.clock();
            s.menu_icon.hover(inside, clock);
            tx.wake_at(clock);
            tx.live_only();
        })
    }

    fn hover(&mut self, inside: bool, clock: f64) {
        let to = if inside { 1.0 } else { 0.0 };
        let delays = STROKES.iter().map(|stroke| stroke.delay).chain(BARS.iter().map(|_| 0.0));
        for (fold, delay) in self.folds.iter_mut().zip(delays) {
            *fold = fold.turn(to, delay, clock);
        }
        self.clock = clock;
    }

    fn shape(&self) -> Shape {
        let ink = self.ink.get();
        let faded = |gone: f32| ink.alpha(ink.a * (1.0 - gone));
        let mut shape = Shape::new();
        let (strokes, bars) = self.folds.split_at(STROKES.len());
        for (stroke, fold) in STROKES.iter().zip(strokes) {
            let t = fold.at(self.clock);
            let (squash, shift) = (1.0 + (stroke.squash - 1.0) * t, stroke.shift * t);
            let moved: Vec<[f32; 2]> = stroke.points.iter().map(|[x, y]| [*x, y * squash + shift]).collect();
            let outline = if stroke.clipped { below(&moved, CLIP_TOP) } else { moved };
            if outline.len() > 2 && squash > 0.0 {
                let ink = if stroke.fades { faded(t) } else { ink };
                shape = shape.fill_path(&Path::new().polygon(outline), ink);
            }
        }
        for (bar, fold) in BARS.iter().zip(bars) {
            let t = fold.at(self.clock);
            let [x, y, w, h] = std::array::from_fn(|i| bar.rest[i] + (bar.folded[i] - bar.rest[i]) * t);
            let outline = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
            shape = shape.fill_path(&Path::new().polygon(outline), if bar.fades { faded(t) } else { ink });
        }
        shape.view_box(VIEW, VIEW)
    }
}

/// The part of a polygon below the line `top`.
fn below(points: &[[f32; 2]], top: f32) -> Vec<[f32; 2]> {
    if let [a, b, c, d] = *points {
        return if c[1] <= top { Vec::new() } else { vec![[a[0], a[1].max(top)], [b[0], b[1].max(top)], c, d] };
    }
    let mut out = Vec::with_capacity(points.len() + 2);
    for (i, &b) in points.iter().enumerate() {
        let a = points[(i + points.len() - 1) % points.len()];
        if (a[1] < top) != (b[1] < top) {
            let t = (top - a[1]) / (b[1] - a[1]);
            out.push([a[0] + (b[0] - a[0]) * t, top]);
        }
        if b[1] >= top {
            out.push(b);
        }
    }
    out
}
