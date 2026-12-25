//! Chart legend items, copied from Kumo's `Legend.tsx`.

use rune::{BoolHandler, Color, Cursor, Easing, El, LoopSpec, StateAccess, TextStyle, TxHandler, col, el, row};

use crate::Theme;
use crate::base::say;
use crate::type_::{XS, weight};

const VALUE: TextStyle = TextStyle::new(16.0, 500.0).lh(16.0);
const LEADING_XS: TextStyle = TextStyle::new(12.0, 400.0).lh(12.0);

/// The shimmer sweep on a skeleton bar.
const SHINE: [(f32, f32); 3] = [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)];

/// A compact bar with a sliding highlight.
pub(crate) fn skeleton(width: f32, height: f32, k: &Theme) -> El {
    let ink = if k.dark { Color::WHITE } else { Color::BLACK };
    let peak = if k.dark { 0.05 } else { 0.08 };
    let sweep = LoopSpec::slide(1.5, [-1.0, 0.0], [1.0, 0.0]).easing(Easing::EASE_IN_OUT);
    let shine = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .linear_gradient(std::f32::consts::FRAC_PI_2, SHINE.map(|(at, a)| (at, ink.alpha(a * peak))))
        .looping(sweep);
    el().w(width).h(height).radius(2.0).clip_rounded(2.0).fill(k.skeleton).a11y_hidden().child(shine)
}

/// Kumo's chart legend: large stacked items and small inline items.
///
/// A legend is built from values you already have; the app keeps nothing for it between frames.
///
/// ```
/// # use kumo_rune::{ChartLegend, ChartPalette, Semantic, Theme};
/// let k = Theme::light();
/// let requests = ChartLegend::large("Requests", ChartPalette::semantic(Semantic::Neutral, k), "1,234").unit("req/s");
/// let errors = ChartLegend::small("Errors", ChartPalette::semantic(Semantic::Attention, k), "12");
/// # let _ = (requests.build(k), errors.build(k));
/// ```
pub struct ChartLegend;

impl ChartLegend {
    /// A large item: a dot and name over a large value. `value` is already formatted.
    pub fn large(name: impl Into<String>, color: Color, value: impl Into<String>) -> LegendItem {
        LegendItem::large(name, color, value)
    }

    /// A compact item on one row.
    pub fn small(name: impl Into<String>, color: Color, value: impl Into<String>) -> LegendItem {
        LegendItem::small(name, color, value)
    }
}

/// A legend item, either stacked with a large value or inline and compact.
///
/// The app keeps its own selection flag; the item only reports presses and hovers.
///
/// ```
/// # use kumo_rune::{ChartPalette, LegendItem, Semantic, Theme};
/// # struct App { hidden: bool }
/// let k = Theme::light();
/// let item = LegendItem::large("Requests", ChartPalette::semantic(Semantic::Neutral, k), "1,234")
///     .unit("req/s")
///     .on_press(|s: &mut App| s.hidden = !s.hidden);
/// # let _ = item.build(k);
/// ```
pub struct LegendItem {
    large: bool,
    name: String,
    color: Color,
    value: String,
    unit: Option<String>,
    inactive: bool,
    loading: bool,
    hover: Option<BoolHandler>,
    press: Option<TxHandler>,
}

impl LegendItem {
    /// A large item: a dot and name over a large value. `value` is already formatted.
    pub fn large(name: impl Into<String>, color: Color, value: impl Into<String>) -> LegendItem {
        LegendItem {
            large: true,
            name: name.into(),
            color,
            value: value.into(),
            unit: None,
            inactive: false,
            loading: false,
            hover: None,
            press: None,
        }
    }

    /// A compact item on one row.
    pub fn small(name: impl Into<String>, color: Color, value: impl Into<String>) -> LegendItem {
        LegendItem { large: false, ..LegendItem::large(name, color, value) }
    }

    /// A unit after a large value, such as "ms".
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Draws the item at half opacity.
    pub fn inactive(mut self, inactive: bool) -> Self {
        self.inactive = inactive;
        self
    }

    /// Shows skeleton bars instead of content.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Runs with whether the pointer is over the item.
    pub fn on_hover_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.hover =
            Some(BoolHandler::from_erased(move |mut s: StateAccess<'_>, on, _| f(s.reborrow().downcast::<S>(), on)));
        self
    }

    /// Runs when the item is clicked or activated from the keyboard.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Builds the LegendItem element for the theme.
    pub fn build(self, k: &Theme) -> El {
        let dim = |e: El| if self.inactive { e.opacity(0.5) } else { e };
        let mut root = if self.loading {
            if self.large {
                let dot = el().size(8.0, 8.0).radius(4.0).fill(k.fill);
                let top = row().items_center().gap(8.0).child(dot).child(skeleton(48.0, 12.0, k));
                col().min_w(168.0).gap(8.0).py(8.0).a11y_hidden().child(top).child(skeleton(30.0, 20.0, k))
            } else {
                let dot = el().size(8.0, 8.0).radius(4.0).fill(k.fill);
                row()
                    .h(16.0)
                    .items_center()
                    .gap(8.0)
                    .a11y_hidden()
                    .child(dot)
                    .child(skeleton(30.0, 12.0, k))
                    .child(skeleton(18.0, 12.0, k))
            }
        } else if self.large {
            let dot = dim(el().size(8.0, 8.0).radius(4.0).fill(self.color));
            let name = dim(say(self.name.clone(), XS, k.text_default));
            let top = row().items_center().gap(8.0).child(dot).child(name);
            let value = dim(say(self.value.clone(), VALUE, k.text_default));
            let mut bottom = row().items_baseline().gap(2.0).child(value);
            if let Some(unit) = self.unit {
                bottom = bottom.child(dim(say(unit, LEADING_XS, k.text_subtle)));
            }
            col().min_w(168.0).gap(8.0).py(8.0).child(top).child(bottom)
        } else {
            let dot = dim(el().size(8.0, 8.0).radius(4.0).fill(self.color));
            let name = dim(say(self.name.clone(), XS, k.text_default));
            let value = dim(say(self.value.clone(), weight(XS, 500.0), k.text_default));
            row().h(16.0).items_center().gap(8.0).child(dot).child(name).child(value)
        };
        if self.loading {
            return root;
        }
        if !self.name.is_empty() {
            root = root.key(format!("legend-{}", self.name));
        }
        let interactive = self.press.is_some();
        if interactive {
            root = root.role("button").focusable(true).cursor(Cursor::Pointer);
            if let Some(press) = self.press {
                root = root.on_press(press);
            }
        }
        if let Some(hover) = self.hover {
            root = root.on_hover_change_handler(hover);
        }
        root
    }
}
