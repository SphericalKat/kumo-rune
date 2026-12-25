use super::*;

pub const MOVES: &[Move] = &[
    // collapsible.tsx:216, `transition-[height,opacity] duration-100 ease-out`
    control("fold*-panel", What::Height, 100.0, |f, i, on| open(f, i, on) * f.child(i).map_or(0.0, |c| c.goal[3])),
    control("fold*-panel", What::Opacity, 100.0, open),
    // collapsible.tsx:174, `transition-transform duration-100 ease-out`
    control("fold*-trigger/#1", What::HalfTurn, 100.0, |f, i, _| {
        f.parts[i].parent.map_or(0.0, |p| f32::from(f.parts[p].expanded == Some(true)))
    }),
    // tabs.tsx:313, `transition-all duration-200`
    timed("*-mark", What::X, 200.0, DEFAULT),
    timed("*-mark", What::Width, 200.0, DEFAULT),
    // tabs.tsx:313, `transition-all duration-200` covers the indicator's colours
    timed("*-mark", What::Fill, 200.0, DEFAULT),
    timed("*-mark", What::Border, 200.0, DEFAULT),
    // sidebar.tsx:1560, :1795, :2191 colour transitions
    timed("side-trigger", What::TextColor, 250.0, SIDEBAR),
    timed("side-trigger", What::Border, 250.0, SIDEBAR),
    timed("side-menu-label-*", What::TextColor, 150.0, DEFAULT),
    timed("side-menu-chevron-*", What::TextColor, 150.0, DEFAULT),
    timed("side-nav", What::Border, 250.0, SIDEBAR),
    // sidebar.tsx:972, :1133, `transition-[width] duration-(--sidebar-animation-duration)`, 250 ms
    timed("side-nav", What::X, 250.0, SIDEBAR),
    timed("side-nav", What::Width, 250.0, SIDEBAR),
    // sidebar.tsx:849
    timed("side-backdrop", What::Opacity, 250.0, SIDEBAR),
    // sidebar.tsx:1532
    timed("side-menu-content-*", What::X, 250.0, DEFAULT),
    // sidebar.tsx:1560, `transition-[color,box-shadow,outline] duration-(--sidebar-animation-duration)`
    timed("side-menu-label-*/#0", What::TextColor, 250.0, DEFAULT),
    timed("side-menu-chevron-icon-*", What::TextColor, 250.0, DEFAULT),
    // sidebar.tsx:1919
    timed("side-trigger-line", What::X, 250.0, SIDEBAR),
    // sidebar.tsx:2517
    timed("side-collapse-*-content/#0", What::Height, 250.0, SIDEBAR),
    // sidebar.tsx:2554, `transition-[transform,rotate,opacity] duration-200`
    timed("side-menu-chevron-icon-*", What::Opacity, 200.0, DEFAULT),
    timed("side-menu-chevron-icon-*", What::HalfTurn, 200.0, DEFAULT),
    // sidebar.tsx:1092, `transition-opacity duration-150`
    timed("side-scrollbar", What::Opacity, 150.0, DEFAULT),
];
