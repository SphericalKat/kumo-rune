use kumo_rune::type_::SM;
use kumo_rune::{Size, Tabs, Text, Theme};
use rune::{Cursor, El, TextStyle, col, el, row};

use super::Demos;

pub struct State {
    default_segmented: usize,
    default_underline: usize,
    segmented: usize,
    underline: usize,
    sm_segmented: usize,
    sm_underline: usize,
    controlled: usize,
    many: usize,
    overflow: usize,
    dynamic: usize,
    show_extra: bool,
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

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.tabs
}

const PRODUCTION: [&str; 7] = ["Overview", "Metrics", "Deployments", "Observability", "Domains", "Access", "Settings"];
const EXTRA: [&str; 3] = ["Analytics", "Logs", "Security"];
const MANY: [&str; 8] = [
    "Overview",
    "Analytics",
    "Reports",
    "Notifications",
    "Settings",
    "Billing",
    "Security",
    "Integrations",
];

const CODE: TextStyle = TextStyle::new(11.375, 500.0).lh(16.25).mono();

fn three<'a>(s: &'a crate::State, key: &str, label: &str, selected: usize) -> Tabs<'a> {
    Tabs::new(&s.ui, key, label, selected).tab("Tab 1").tab("Tab 2").tab("Tab 3")
}

fn many<'a>(s: &'a crate::State, key: &str, selected: usize) -> Tabs<'a> {
    MANY.iter().fold(Tabs::new(&s.ui, key, "Tabs", selected), |tabs, label| tabs.tab(*label))
}

fn caption(text: &str, k: &Theme) -> El {
    Text::new(text).size(Size::Sm).secondary().build(k).mb(8.0)
}

fn block(caption_text: &str, tabs: El, k: &Theme) -> El {
    col().items_start().child(caption(caption_text, k)).child(tabs)
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.tabs;
    let default = col()
        .items_start()
        .gap(24.0)
        .child(block(
            "Segmented (default)",
            three(s, "tabs-default-segmented", "Tabs", page.default_segmented)
                .on_change(|s: &mut crate::State, i| state(s).default_segmented = i)
                .build(k),
            k,
        ))
        .child(block(
            "Underline",
            three(s, "tabs-default-underline", "Tabs", page.default_underline)
                .underline()
                .on_change(|s: &mut crate::State, i| state(s).default_underline = i)
                .build(k),
            k,
        ));
    let segmented = three(s, "tabs-segmented", "Tabs", page.segmented)
        .on_change(|s: &mut crate::State, i| state(s).segmented = i)
        .build(k);
    let underline = three(s, "tabs-underline", "Tabs", page.underline)
        .underline()
        .on_change(|s: &mut crate::State, i| state(s).underline = i)
        .build(k);
    let sm = col()
        .items_start()
        .gap(24.0)
        .child(block(
            "Segmented sm",
            three(s, "tabs-sm-segmented", "Tabs", page.sm_segmented)
                .size(Size::Sm)
                .on_change(|s: &mut crate::State, i| state(s).sm_segmented = i)
                .build(k),
            k,
        ))
        .child(block(
            "Underline sm",
            three(s, "tabs-sm-underline", "Tabs", page.sm_underline)
                .size(Size::Sm)
                .underline()
                .on_change(|s: &mut crate::State, i| state(s).sm_underline = i)
                .build(k),
            k,
        ));
    let active = ["tab1", "tab2", "tab3"][page.controlled.min(2)];
    let code = row()
        .h(19.0)
        .mt(0.5)
        .items_center()
        .px(6.0)
        .radius(4.0)
        .fill(k.base)
        .border(1.0, k.hairline)
        .border_layout()
        .child(kumo_rune::say(active, CODE, k.text_subtle));
    let controlled = col()
        .items_start()
        .gap(16.0)
        .child(
            three(s, "tabs-controlled", "Tabs", page.controlled)
                .on_change(|s: &mut crate::State, i| state(s).controlled = i)
                .build(k),
        )
        .child(
            row()
                .h(SM.line_px())
                .items_start()
                .child(Text::new("Active tab: ").size(Size::Sm).secondary().build(k))
                .child(code),
        );
    let many_demo = el().w_full().max_w(448.0).child(
        many(s, "tabs-many", page.many)
            .on_change(|s: &mut crate::State, i| state(s).many = i)
            .build(k),
    );
    let overflow = el().w_full().max_w(320.0).child(
        many(s, "tabs-overflow", page.overflow)
            .on_change(|s: &mut crate::State, i| state(s).overflow = i)
            .build(k),
    );
    let labels: Vec<&str> =
        PRODUCTION.iter().chain(EXTRA.iter().take(if page.show_extra { 3 } else { 0 })).copied().collect();
    let dynamic_tabs = labels.iter().fold(Tabs::new(&s.ui, "tabs-dynamic", "Tabs", page.dynamic), |tabs, label| {
        tabs.tab(*label)
    });
    let dynamic_tabs = dynamic_tabs.on_change(|s: &mut crate::State, i| state(s).dynamic = i).build(k);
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
        .on_press(|s: &mut crate::State| state(s).show_extra = !state(s).show_extra)
        .child(Text::new("Toggle extra tabs").size(Size::Sm).build(k));
    let dynamic = col()
        .w_full()
        .max_w(588.0)
        .gap(12.0)
        .child(el().w_full().child(dynamic_tabs))
        .child(
            row()
                .items_center()
                .gap(12.0)
                .child(toggle)
                .child(Text::new(if page.show_extra { "10 tabs" } else { "7 tabs" }).size(Size::Sm).secondary().build(k)),
        );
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
