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

use rune::{BoolHandler, Color, Curve, El, Live, TextDecoration, el};

use crate::Theme;
use crate::base::{EASE, FAST};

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

thread_local! {
    /// How far the focus outline of the focused link has faded from its text colour to the browser's colour.
    static OUTLINE: Live<f32> = Live::new(0.0);
}

/// The browser's focus outline on a control whose colours have a CSS transition: it starts in `ink`, the text colour.
pub(crate) fn fading_outline(e: El, radius: f32, ink: Color, k: &Theme) -> El {
    let fade = OUTLINE.with(|o| o.smooth_with(Curve::tween_proportional(FAST, EASE)));
    let ring = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius);
    e.focus_ring(2.0, 0.0, ink)
        .chain_on_focus_change_handler(BoolHandler::any(|on, tx| {
            if on {
                OUTLINE.with(|o| o.snap(0.0));
                tx.after_presented_erased(|_, _, tx| {
                    tx.live_only();
                    OUTLINE.with(|o| o.set(1.0));
                });
            }
        }))
        .child(ring.focus_ring(2.0, 0.0, browser_focus(k)).live_opacity(fade).inert())
}

/// Outlines `e` on keyboard focus as Chrome does by itself: CSS `outline: auto`.
pub(crate) fn browser_outline(e: El, k: &Theme) -> El {
    e.focus_ring(2.0, -1.0, browser_focus(k)).focus_ring_radius(3.0)
}

/// The browser's own keyboard focus outline colour.
pub(crate) fn browser_focus(k: &Theme) -> Color {
    if k.dark { Color::srgb_u8(153, 200, 255) } else { Color::srgb_u8(0, 95, 204) }
}
