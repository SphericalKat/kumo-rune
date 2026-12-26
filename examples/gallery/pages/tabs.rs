use kumo_rune::type_::SM;
use kumo_rune::{Size, Tabs, Text, Theme};
use rune::{Cursor, El, TextStyle, col, el, row};

use super::Demos;

pub struct State {
    // code: Default
    default_segmented: usize,
    default_underline: usize,
    // end
    // code: Segmented
    segmented: usize,
    // end
    // code: Underline
    underline: usize,
    // end
    // code: Small Size
    sm_segmented: usize,
    sm_underline: usize,
    // end
    // code: Controlled
    controlled: usize,
    // end
    // code: Many Tabs
    many: usize,
    // end
    // code: Horizontal Overflow
    overflow: usize,
    // end
    // code: Dynamic Tab Count
    dynamic: usize,
    show_extra: bool,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            default_segmented: 0,
            default_underline: 0,
            segmented: 0,
            underline: 0,
            sm_segmented: 0,
            sm_underline: 0,
            controlled: 0,
            many: 0,
            overflow: 0,
            dynamic: 6,
            show_extra: true,
        }
    }
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Default
    let default = col()
        .items_start()
        .gap(24.0)
        .child(
            col()
                .items_start()
                .child(Text::new("Segmented (default)").size(Size::Sm).secondary().build(k).mb(8.0))
                .child(
                    Tabs::new(&s.ui, "tabs-default-segmented", "Tabs", s.pages.tabs.default_segmented)
                        .tab("Tab 1")
                        .tab("Tab 2")
                        .tab("Tab 3")
                        .on_change(|s: &mut crate::State, i| s.pages.tabs.default_segmented = i)
                        .build(k),
                ),
        )
        .child(
            col().items_start().child(Text::new("Underline").size(Size::Sm).secondary().build(k).mb(8.0)).child(
                Tabs::new(&s.ui, "tabs-default-underline", "Tabs", s.pages.tabs.default_underline)
                    .tab("Tab 1")
                    .tab("Tab 2")
                    .tab("Tab 3")
                    .underline()
                    .on_change(|s: &mut crate::State, i| s.pages.tabs.default_underline = i)
                    .build(k),
            ),
        );
    // end

    // code: Segmented
    let segmented = Tabs::new(&s.ui, "tabs-segmented", "Tabs", s.pages.tabs.segmented)
        .tab("Tab 1")
        .tab("Tab 2")
        .tab("Tab 3")
        .on_change(|s: &mut crate::State, i| s.pages.tabs.segmented = i)
        .build(k);
    // end

    // code: Underline
    let underline = Tabs::new(&s.ui, "tabs-underline", "Tabs", s.pages.tabs.underline)
        .tab("Tab 1")
        .tab("Tab 2")
        .tab("Tab 3")
        .underline()
        .on_change(|s: &mut crate::State, i| s.pages.tabs.underline = i)
        .build(k);
    // end

    // code: Small Size
    let sm = col()
        .items_start()
        .gap(24.0)
        .child(
            col().items_start().child(Text::new("Segmented sm").size(Size::Sm).secondary().build(k).mb(8.0)).child(
                Tabs::new(&s.ui, "tabs-sm-segmented", "Tabs", s.pages.tabs.sm_segmented)
                    .tab("Tab 1")
                    .tab("Tab 2")
                    .tab("Tab 3")
                    .size(Size::Sm)
                    .on_change(|s: &mut crate::State, i| s.pages.tabs.sm_segmented = i)
                    .build(k),
            ),
        )
        .child(
            col().items_start().child(Text::new("Underline sm").size(Size::Sm).secondary().build(k).mb(8.0)).child(
                Tabs::new(&s.ui, "tabs-sm-underline", "Tabs", s.pages.tabs.sm_underline)
                    .tab("Tab 1")
                    .tab("Tab 2")
                    .tab("Tab 3")
                    .size(Size::Sm)
                    .underline()
                    .on_change(|s: &mut crate::State, i| s.pages.tabs.sm_underline = i)
                    .build(k),
            ),
        );
    // end

    // code: Controlled
    let active = ["tab1", "tab2", "tab3"][s.pages.tabs.controlled.min(2)];
    let code = row()
        .h(19.0)
        .mt(0.5)
        .items_center()
        .px(6.0)
        .radius(4.0)
        .fill(k.base)
        .border(1.0, k.hairline)
        .border_layout()
        .child(kumo_rune::say(active, TextStyle::new(11.375, 500.0).lh(16.25).mono(), k.text_subtle));
    let controlled = col()
        .items_start()
        .gap(16.0)
        .child(
            Tabs::new(&s.ui, "tabs-controlled", "Tabs", s.pages.tabs.controlled)
                .tab("Tab 1")
                .tab("Tab 2")
                .tab("Tab 3")
                .on_change(|s: &mut crate::State, i| s.pages.tabs.controlled = i)
                .build(k),
        )
        .child(
            row()
                .h(SM.line_px())
                .items_start()
                .child(Text::new("Active tab: ").size(Size::Sm).secondary().build(k))
                .child(code),
        );
    // end

    // code: Many Tabs
    let many_demo = el().w_full().max_w(448.0).child(
        Tabs::new(&s.ui, "tabs-many", "Tabs", s.pages.tabs.many)
            .tab("Overview")
            .tab("Analytics")
            .tab("Reports")
            .tab("Notifications")
            .tab("Settings")
            .tab("Billing")
            .tab("Security")
            .tab("Integrations")
            .on_change(|s: &mut crate::State, i| s.pages.tabs.many = i)
            .build(k),
    );
    // end

    // code: Horizontal Overflow
    let overflow = el().w_full().max_w(320.0).child(
        Tabs::new(&s.ui, "tabs-overflow", "Tabs", s.pages.tabs.overflow)
            .tab("Overview")
            .tab("Analytics")
            .tab("Reports")
            .tab("Notifications")
            .tab("Settings")
            .tab("Billing")
            .tab("Security")
            .tab("Integrations")
            .on_change(|s: &mut crate::State, i| s.pages.tabs.overflow = i)
            .build(k),
    );
    // end

    // code: Dynamic Tab Count
    let mut tabs = Tabs::new(&s.ui, "tabs-dynamic", "Tabs", s.pages.tabs.dynamic)
        .tab("Overview")
        .tab("Metrics")
        .tab("Deployments")
        .tab("Observability")
        .tab("Domains")
        .tab("Access")
        .tab("Settings");
    if s.pages.tabs.show_extra {
        tabs = tabs.tab("Analytics").tab("Logs").tab("Security");
    }
    let dynamic_tabs = tabs.on_change(|s: &mut crate::State, i| s.pages.tabs.dynamic = i).build(k);
    let toggle = row()
        .px(11.0)
        .py(5.0)
        .radius(6.0)
        .fill(k.base)
        .border(1.0, k.line)
        .hover_fill(k.tint)
        .focus_ring(2.0, 0.0, k.brand)
        .role("button")
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut crate::State| s.pages.tabs.show_extra = !s.pages.tabs.show_extra)
        .child(Text::new("Toggle extra tabs").size(Size::Sm).build(k));
    let dynamic = col().w_full().max_w(588.0).gap(12.0).child(el().w_full().child(dynamic_tabs)).child(
        row().items_center().gap(12.0).child(toggle).child(
            Text::new(if s.pages.tabs.show_extra { "10 tabs" } else { "7 tabs" }).size(Size::Sm).secondary().build(k),
        ),
    );
    // end

    vec![
        ("Default", default),
        ("Segmented", segmented),
        ("Underline", underline),
        ("Small Size", sm),
        ("Controlled", controlled),
        ("Many Tabs", many_demo),
        ("Horizontal Overflow", overflow),
        ("Dynamic Tab Count", dynamic),
    ]
}
