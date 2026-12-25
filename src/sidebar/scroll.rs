//! Smooth scrolling of a sidebar viewport to a tagged item.

use std::cell::Cell;
use std::rc::Rc;

use rune::Tx;

use crate::base::glide_from;

use super::SidebarScrollAlign;

/// Scrolls the viewport so `target` lands at `align`, easing like the browser's smooth scroll.
pub(crate) fn glide_to(tx: &mut Tx, viewport: String, target: String, align: SidebarScrollAlign) {
    let start = tx.clock();
    let scale = tx.scale();
    // Each read inside the callback of another costs a frame, so ask for all three at once.
    let (view, item) = (Rc::new(Cell::new(None)), Rc::new(Cell::new(None)));
    for (key, rect) in [(viewport.clone(), &view), (target, &item)] {
        let rect = Rc::clone(rect);
        tx.read_layout_erased(key, move |_, found, _| rect.set(found));
    }
    tx.read_scroll_offset_erased(viewport.clone(), move |_, pos, tx| {
        let (Some(pos), Some(view), Some(item)) = (pos, view.get(), item.get()) else { return };
        let offset = pos.offset[1];
        let item_top = offset + (item[1] - view[1]);
        let (item_h, view_h) = (item[3], view[3]);
        let desired = match align {
            SidebarScrollAlign::Center => item_top - ((view_h - item_h) / 2.0).max(0.0),
            SidebarScrollAlign::Start => item_top,
            SidebarScrollAlign::End => item_top + item_h - view_h,
            SidebarScrollAlign::Auto => {
                if item_top >= offset && item_top + item_h <= offset + view_h {
                    return;
                }
                if item_top < offset { item_top } else { item_top + item_h - view_h }
            }
        };
        if (desired.clamp(0.0, pos.max[1]) - offset).abs() >= 0.01 {
            glide_from(viewport, 1, &pos, desired, start, scale, tx);
        }
    });
}
