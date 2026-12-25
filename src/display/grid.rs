use rune::{El, GridTrack, el};

use crate::Theme;

/// The column layouts of Kumo's grid. They follow the grid's own width, passed to [`Grid::build`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridVariant {
    /// Uses the two up style.
    TwoUp,
    /// Two columns at every width.
    SideBySide,
    /// Two thirds and one third.
    TwoOne,
    /// One third and two thirds.
    OneTwo,
    /// Uses the one three up style.
    OneThreeUp,
    /// Uses the three up style.
    ThreeUp,
    /// Uses the four up style.
    FourUp,
    /// Uses the six up style.
    SixUp,
    /// One column on mobile, two on medium, four on large.
    OneTwoFourUp,
}

/// Children in equal columns.
///
/// The grid keeps nothing between frames; pass the width of its parent to [`Grid::build`].
///
/// ```
/// # use kumo_rune::{Grid, GridVariant, Text, Theme};
/// let k = Theme::light();
/// let cards = ["One", "Two", "Three"].map(|word| Text::new(word).build(k));
/// let _ = Grid::new(GridVariant::ThreeUp).gap(24.0).children(cards).build(800.0, k);
/// ```
pub struct Grid {
    variant: GridVariant,
    gap: Option<f32>,
    mobile_divider: bool,
    items: Vec<El>,
}

impl Grid {
    /// Creates a new Grid.
    pub fn new(variant: GridVariant) -> Grid {
        Grid { variant, gap: None, mobile_divider: false, items: Vec::new() }
    }

    /// Kumo's gaps are 0, 12 and 32. The default is 8, 24 or 32, by width.
    pub fn gap(mut self, points: f32) -> Self {
        self.gap = Some(points);
        self
    }

    /// Adds a hairline and bottom padding under each item on narrow windows. Only [`GridVariant::FourUp`] shows it.
    pub fn mobile_divider(mut self, on: bool) -> Self {
        self.mobile_divider = on;
        self
    }

    /// Sets the child of the Grid.
    pub fn child(mut self, e: El) -> Self {
        self.items.push(e);
        self
    }

    /// Sets the children of the Grid.
    pub fn children(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.items.extend(items);
        self
    }

    /// `width` is the width to choose the columns by, usually `cx.window_width()`.
    pub fn build(self, width: f32, k: &Theme) -> El {
        let (md, lg, xl) = (width >= 768.0, width >= 1024.0, width >= 1280.0);
        let equal = |n: usize| vec![GridTrack::fr(1.0); n];
        let pick = |base: usize, m: usize, l: usize, x: usize| {
            equal(if xl {
                x
            } else if lg {
                l
            } else if md {
                m
            } else {
                base
            })
        };
        let tracks = match self.variant {
            GridVariant::TwoUp => pick(1, 2, 2, 2),
            GridVariant::SideBySide => equal(2),
            GridVariant::TwoOne if md => vec![GridTrack::fr(2.0), GridTrack::fr(1.0)],
            GridVariant::OneTwo if md => vec![GridTrack::fr(1.0), GridTrack::fr(2.0)],
            GridVariant::TwoOne | GridVariant::OneTwo => equal(1),
            GridVariant::OneThreeUp => pick(1, 1, 3, 3),
            GridVariant::ThreeUp => pick(1, 2, 3, 3),
            GridVariant::FourUp => pick(1, 2, 3, 4),
            GridVariant::SixUp => pick(2, 3, 4, 6),
            GridVariant::OneTwoFourUp => pick(1, 2, 4, 4),
        };
        let gap = self.gap.unwrap_or(if lg {
            32.0
        } else if md {
            24.0
        } else {
            8.0
        });
        let divider = self.mobile_divider && self.variant == GridVariant::FourUp && !md;
        let items = self.items.into_iter().map(|item| {
            if divider {
                el().w_full().border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout().pb(32.0).child(item)
            } else {
                item
            }
        });
        el().w_full().grid_columns(&tracks).gap(gap).children(items)
    }
}
