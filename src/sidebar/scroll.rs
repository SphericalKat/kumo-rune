//! Smooth scrolling of a sidebar viewport to a tagged item.

use rune::{Spring, Tx};

use super::SidebarScrollAlign;

/// Scrolls the viewport so `target` lands at `align`, easing like the browser's smooth scroll.
pub(crate) fn glide_to(tx: &mut Tx, viewport: String, target: String, align: SidebarScrollAlign) {
    tx.read_scroll_offset_erased(viewport.clone(), move |_s, pos, tx| {
        let Some(pos) = pos else { return };
        let (offset, max) = (pos.offset[1], pos.max[1]);
        let (vp, target) = (viewport.clone(), target.clone());
        tx.read_layout_erased(viewport, move |_s, vr, tx| {
            let Some(vr) = vr else { return };
            let vp = vp.clone();
            tx.read_layout_erased(target, move |_s, ir, tx| {
                let Some(ir) = ir else { return };
                let item_top = offset + (ir[1] - vr[1]);
                let (item_h, vp_h) = (ir[3], vr[3]);
                let desired = match align {
                    SidebarScrollAlign::Center => item_top - ((vp_h - item_h) / 2.0).max(0.0),
                    SidebarScrollAlign::Start => item_top,
                    SidebarScrollAlign::End => item_top + item_h - vp_h,
                    SidebarScrollAlign::Auto => {
                        if item_top >= offset && item_top + item_h <= offset + vp_h {
                            return;
                        }
                        if item_top < offset { item_top } else { item_top + item_h - vp_h }
                    }
                };
                let to = desired.clamp(0.0, max);
                let distance = (to - offset).abs();
                if distance < 0.01 {
                    return;
                }
                // Chrome's smooth scroll eases out over about 0.3 s for 500 pt. Rune glides scroll
                // views on a spring only, so an overdamped spring approximates it: 0.05 bounce under
                // critical, checked against Chrome's frame trace for 23, 373 and 501 pt.
                let duration = (0.00055 * distance + 0.005).clamp(0.015, 0.45);
                tx.animated();
                tx.scroll_to_with(vp, 0.0, to, Spring::new(duration, -0.05));
            });
        });
    });
}
