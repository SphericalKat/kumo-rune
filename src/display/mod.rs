//! Display components: text, links, badges, banners, cards, breadcrumbs, empty states, grids and tables of contents.

mod badge;
mod banner;
mod breadcrumbs;
mod empty;
mod grid;
mod kbd;
mod layer_card;
mod link;
mod meter;
mod text;
mod toc;

pub use badge::{Badge, BadgeVariant, StatusDot};
pub use banner::{Banner, BannerAction, BannerActionVariant, BannerVariant};
pub use breadcrumbs::Breadcrumbs;
pub use empty::Empty;
pub use grid::{Grid, GridVariant};
pub use kbd::kbd;
pub use layer_card::{LayerCard, surface};
pub use link::{Link, LinkVariant};
pub use meter::Meter;
pub use text::Text;
pub use toc::{TableOfContents, TocGroup};

use rune::{Color, TextDecoration};

use crate::Theme;

/// Kumo's underline: an offset of 0.15 em and a thickness of 0.0625 em, which a browser rounds to whole pixels.
///
/// Rune shifts an underline from Inter's own underline position, 348/2048 em below the baseline, and rounds its top
/// to a device pixel. Browsers measure the offset from the baseline and keep the fraction. The 0.15 points make
/// Rune's rounded row agree with the browser's.
fn underline(range: std::ops::Range<usize>, em: f32) -> TextDecoration {
    TextDecoration::underline(range)
        .thickness(crate::base::whole_pixels(em * 0.0625))
        .offset(em * (0.15 - 348.0 / 2048.0) + 0.15)
}

/// The browser's own keyboard focus outline colour for links.
fn browser_focus(k: &Theme) -> Color {
    if k.dark { Color::srgb_u8(153, 200, 255) } else { Color::srgb_u8(0, 95, 204) }
}
