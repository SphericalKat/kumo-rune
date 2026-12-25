use super::*;

pub const MOVES: &[Move] = &[
    // popover.tsx:194, `transition-[transform,scale,opacity] duration-150`, `scale-90`, `data-instant:duration-0`
    popup("pop-content", What::Opacity, Keys::Either, shown),
    popup("pop-content", What::Scale, Keys::Either, scale_90),
    popup("hover-content", What::Opacity, Keys::Either, shown),
    popup("hover-content", What::Scale, Keys::Either, scale_90),
    // tooltip.tsx:58, the same
    popup("*-tooltip", What::Opacity, Keys::Either, shown),
    popup("*-tooltip", What::Scale, Keys::Either, scale_90),
    // dropdown.tsx:235, the same with `scale-95`
    popup("menu-content", What::Opacity, Keys::Either, shown),
    popup("menu-content", What::Scale, Keys::Either, scale_95),
    popup("kit-root/menu-sub-*", What::Opacity, Keys::Either, shown),
    popup("kit-root/menu-sub-*", What::Scale, Keys::Either, scale_95),
    // dropdown.tsx:518, the highlight of a checkbox item, `transition-colors`
    timed("menu-content-item-*/#0", What::Opacity, 100.0, DEFAULT),
    timed("menu-content-item-6", What::Fill, 100.0, DEFAULT),
    // command-palette.tsx:373, :514, the items, `transition-colors`
    timed("cmd-option-*", What::Fill, 100.0, DEFAULT),
    timed("cmd-option-*", What::Border, 100.0, DEFAULT),
    timed("cmd-option-*", What::TextColor, 100.0, DEFAULT),
    timed("cmd-option-*/#0", What::TextColor, 100.0, DEFAULT),
    // dialog.tsx:255 and command-palette.tsx:178, `transition-all duration-150` of the backdrop
    timed("dialog-scrim", What::Fill, 150.0, DEFAULT),
    timed("cmd-scrim", What::Fill, 150.0, DEFAULT),
    // dialog.tsx:149, `duration-150`, `scale-90`, and dialog.tsx:255 for the backdrop
    popup("dialog-dialog", What::Opacity, Keys::Same, shown),
    popup("dialog-dialog", What::Scale, Keys::Same, scale_90),
    popup("dialog-scrim", What::Opacity, Keys::Same, shown),
    popup("inner-dialog", What::Opacity, Keys::Same, shown),
    popup("inner-dialog", What::Scale, Keys::Same, scale_90),
    popup("inner-scrim", What::Opacity, Keys::Same, shown),
    // delete-resource.tsx:131 renders Dialog, dialog.tsx:149 and :255 for panel and backdrop
    popup("del-dialog", What::Opacity, Keys::Same, shown),
    popup("del-dialog", What::Scale, Keys::Same, scale_90),
    popup("del-scrim", What::Opacity, Keys::Same, shown),
    // command-palette.tsx:178, :186
    popup("cmd-dialog", What::Opacity, Keys::Same, shown),
    popup("cmd-dialog", What::Scale, Keys::Same, scale_90),
    popup("cmd-scrim", What::Opacity, Keys::Same, |_, _, there| if there { 0.8 } else { 0.0 }),
    // command-palette.tsx:373, :514 row `transition-colors`, :559 arrow `transition-opacity`; default 100 ms
    timed("cmd-option-*/*", What::Opacity, 100.0, DEFAULT),
    // layer-dialog.tsx:310, :332. The window is under 640 points wide, so this is the phone sheet.
    Move {
        at: "outer-scrim",
        what: What::Opacity,
        ms: 450.0,
        out: 400.0,
        ease: DRAWER,
        keys: Keys::Same,
        goal: Goal::At(shown),
        enters: true,
    },
    Move {
        at: "outer-dialog",
        what: What::Y,
        ms: 450.0,
        out: 400.0,
        ease: DRAWER,
        keys: Keys::Same,
        goal: Goal::At(|f, i, there| {
            let (part, up) = (&f.parts[i], f.parts[i].parent.map_or(0.0, |p| f.parts[p].goal[1]));
            part.goal[1] - up + if there { 0.0 } else { part.goal[3] }
        }),
        enters: true,
    },
    // toast.tsx:415, `transform_0.5s_cubic-bezier(0.22,1,0.36,1),opacity_0.5s,height_0.15s`
    timed("toast-*", What::Top, 500.0, TOAST),
    timed("toast-*", What::Scale, 500.0, TOAST),
    timed("toast-*", What::Opacity, 500.0, Ease(0.25, 0.1, 0.25, 1.0)),
    // toast.tsx:436, `transition-opacity [transition-duration:250ms]`
    timed("surface/pad", What::Opacity, 250.0, DEFAULT),
];
