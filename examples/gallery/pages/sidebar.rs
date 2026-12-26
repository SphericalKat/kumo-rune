use kumo_rune::{
    Breadcrumbs, Dropdown, DropdownItem, Sidebar, SidebarClose, SidebarConfig, SidebarContent, SidebarContext,
    SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarLoading, SidebarMenu, SidebarMenuBadge,
    SidebarMenuButton, SidebarMenuCollapsible, SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton,
    SidebarMenuSubItem, SidebarSlidingViews, SidebarState, SidebarStatus, SidebarTrigger, Size, Theme, Ui, icons, say,
    type_,
};
use rune::{Anim, Color, Cursor, Curve, Easing, El, IconSource, Shadow, TextStyle, TxHandler, col, el, icon, row};

use super::Demos;

// code: Full | Toggle & Collapsed State | Loading | Resizable | Peeking | Auto Scroll | Scroll to Item | Mobile | Peek API
const SIDEBAR_EASE: Easing = Easing::cubic(0.77, 0.0, 0.175, 1.0);
// end

// code: Full | Toggle & Collapsed State | Loading | Resizable | Peeking | Auto Scroll | Scroll to Item | Sliding Views | Mobile | Full-screen mobile | Peek API
fn glyph(source: impl Into<IconSource>, size: f32, color: Color) -> El {
    icon(source, size).color(color).a11y_hidden()
}
// end

// code: Full | Toggle & Collapsed State | Loading | Resizable | Peeking | Auto Scroll | Scroll to Item | Sliding Views | Mobile | Full-screen mobile | Peek API
fn weight(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}
// end

// code: Full | Full-screen mobile
fn ringed(e: El, width: f32, color: Color, shadows: &[Shadow]) -> El {
    let mut e = e.shadow_outside().box_shadow(Shadow { spread: width, color, ..Shadow::default() });
    for shadow in shadows {
        e = e.box_shadow(*shadow);
    }
    e
}
// end

// code: Full | Basic | Toggle & Collapsed State | Loading | Resizable | Right Side | Peeking | Auto Scroll | Transition Completion | Scroll to Item | Sliding Views | Mobile | Full-screen mobile | Peek API
fn group(ctx: &SidebarContext, k: &Theme, children: Vec<El>) -> El {
    SidebarGroup::new(ctx).children(children).build(k)
}
// end

// code: Full | Basic | Toggle & Collapsed State | Loading | Resizable | Right Side | Peeking | Auto Scroll | Transition Completion | Scroll to Item | Sliding Views | Mobile | Full-screen mobile | Peek API
fn label(ctx: &SidebarContext, k: &Theme, text: &str) -> El {
    SidebarGroupLabel::new(ctx, text).build(k)
}
// end

// code: Full | Basic | Toggle & Collapsed State | Loading | Resizable | Right Side | Peeking | Auto Scroll | Transition Completion | Scroll to Item | Sliding Views | Mobile | Full-screen mobile | Peek API
fn menu(ctx: &SidebarContext, k: &Theme, children: Vec<El>) -> El {
    SidebarMenu::new(ctx).children(children).build(k)
}
// end

// code: Full | Basic | Auto Scroll | Transition Completion | Full-screen mobile
fn sub(ctx: &SidebarContext, k: &Theme, children: Vec<El>) -> El {
    SidebarMenuSub::new(ctx).children(children).build(k)
}
// end

// code: Full | Basic | Auto Scroll | Transition Completion | Scroll to Item | Full-screen mobile
fn item(ctx: &SidebarContext, k: &Theme, child: El) -> El {
    SidebarMenuItem::new(ctx).child(child).build(k)
}
// end

// code: Full | Basic | Full-screen mobile
fn sub_item(ctx: &SidebarContext, k: &Theme, child: El) -> El {
    SidebarMenuSubItem::new(ctx).child(child).build(k)
}
// end

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// code: Full
enum Surface {
    Account,
    Domain,
}
// end

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// code: Sliding Views
enum ZoneSurface {
    Account,
    Zone,
}
// end

pub struct State {
    // code: Full
    full: SidebarState,
    full_surface: Surface,
    full_compute: bool,
    full_workers: bool,
    // end
    // code: Basic
    basic: SidebarState,
    basic_compute: bool,
    basic_workers: bool,
    // end
    // code: Toggle & Collapsed State
    toggle: SidebarState,
    // end
    // code: Loading
    loading: SidebarState,
    loading_on: bool,
    // end
    // code: Resizable
    resizable: SidebarState,
    // end
    // code: Right Side
    right: SidebarState,
    // end
    // code: Peeking
    peeking: SidebarState,
    // end
    // code: Peek API
    peek_api: SidebarState,
    // end
    // code: Auto Scroll
    auto_scroll: SidebarState,
    auto_workers: bool,
    // end
    // code: Transition Completion
    completion: SidebarState,
    completion_compute: bool,
    completion_text: String,
    // end
    // code: Scroll to Item
    scroll: SidebarState,
    // end
    // code: Sliding Views
    sliding: SidebarState,
    sliding_surface: ZoneSurface,
    // end
    // code: Mobile
    mobile: SidebarState,
    // end
    // code: Full-screen mobile
    full_mobile: SidebarState,
    full_mobile_width: f32,
    full_mobile_selected: Vec<String>,
    full_mobile_open: [bool; 5],
    // end
    // code: Full
    full_account: usize,
    full_account_open: bool,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            full: SidebarState::new(),
            full_surface: Surface::Account,
            full_compute: true,
            full_workers: false,
            basic: SidebarState::new(),
            basic_compute: true,
            basic_workers: false,
            toggle: SidebarState::new(),
            loading: SidebarState::new(),
            loading_on: true,
            resizable: SidebarState::new().with_width(240.0),
            right: SidebarState::new(),
            peeking: SidebarState::new(),
            peek_api: SidebarState::new(),
            auto_scroll: SidebarState::new(),
            auto_workers: false,
            completion: SidebarState::new(),
            completion_compute: false,
            completion_text: "No transition has completed yet.".into(),
            scroll: SidebarState::new(),
            sliding: SidebarState::new(),
            sliding_surface: ZoneSurface::Account,
            mobile: SidebarState::new(),
            full_mobile: SidebarState::new(),
            full_mobile_width: 390.0,
            full_mobile_selected: vec!["Analytics".into(), "Account analytics".into()],
            full_mobile_open: [false, true, false, false, false],
            full_account: 0,
            full_account_open: false,
        }
    }
}

// code: Full | Basic | Toggle & Collapsed State | Loading | Resizable | Right Side | Peeking | Auto Scroll | Transition Completion | Scroll to Item | Sliding Views | Mobile | Full-screen mobile | Peek API
fn config(s: &crate::State) -> SidebarConfig {
    SidebarConfig::new().viewport_width(s.window.get().0)
}
// end

// code: Full | Basic | Toggle & Collapsed State | Loading | Resizable | Right Side | Peeking | Transition Completion | Scroll to Item | Sliding Views | Mobile | Peek API
fn container(child: El, k: &Theme) -> El {
    container_h(child, 540.0, k)
}
// end

// code: Full | Basic | Toggle & Collapsed State | Loading | Resizable | Right Side | Peeking | Auto Scroll | Transition Completion | Scroll to Item | Sliding Views | Mobile | Peek API
fn container_h(child: El, height: f32, k: &Theme) -> El {
    el().w_full().h(height).clip_rounded(8.0).radius(8.0).border(1.0, k.line).border_layout().fill(k.base).child(child)
}
// end

// code: Full | Basic | Toggle & Collapsed State | Loading | Resizable | Right Side | Peeking | Auto Scroll | Transition Completion | Scroll to Item | Sliding Views | Mobile | Peek API
fn demo_main(children: Vec<El>, k: &Theme) -> El {
    let _ = k;
    col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .items_center()
        .justify_center()
        .gap(8.0)
        .padding(32.0)
        .children(children)
}
// end

// code: Full-screen mobile
fn demo_main_fill(children: Vec<El>, k: &Theme) -> El {
    let _ = k;
    col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .min_h(0.0)
        .items_center()
        .justify_center()
        .gap(8.0)
        .padding(32.0)
        .children(children)
}
// end

// code: Full | Basic | Right Side
fn default_main(k: &Theme) -> El {
    demo_main(vec![say("Main content area", type_::BASE, k.text_subtle)], k)
}
// end

// code: Full | Toggle & Collapsed State | Loading | Resizable | Peeking | Auto Scroll | Scroll to Item | Mobile | Peek API
fn side_motion(ctx: &SidebarContext) -> Anim {
    Curve::tween_proportional(ctx.animation(), SIDEBAR_EASE)
}
// end

// code: Toggle & Collapsed State | Loading | Resizable | Peeking | Auto Scroll | Scroll to Item | Mobile | Peek API
fn brand(ctx: &SidebarContext, k: &Theme) -> El {
    let collapsed = !ctx.is_mobile() && ctx.is_collapsed();
    let motion = side_motion(ctx);
    let pad = if collapsed { 8.0 } else { 12.0 };
    row()
        .key(format!("{}-{}", ctx.key(), "brand"))
        .w_full()
        .min_w(0.0)
        .items_center()
        .child(
            el().key(format!("{}-{}", ctx.key(), "brand-pad-left"))
                .shrink_by(0.0)
                .animated_changes()
                .animated_width(pad, motion),
        )
        .child(
            row()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .items_center()
                .gap(8.0)
                .child(
                    glyph(&icons::CUBE_DUOTONE, 16.0, Color::srgb(0xf6821f))
                        .key(format!("{}-{}", ctx.key(), "brand-icon"))
                        .shrink_by(0.0),
                )
                .child(
                    say("Company", weight(type_::SM, 600.0), k.text_strong)
                        .key(format!("{}-{}", ctx.key(), "brand-label"))
                        .grow(1.0)
                        .truncate()
                        .shrink(),
                ),
        )
        .child(
            el().key(format!("{}-{}", ctx.key(), "brand-pad-right"))
                .shrink_by(0.0)
                .animated_changes()
                .animated_width(pad, motion),
        )
}
// end

// code: Toggle & Collapsed State | Loading | Scroll to Item | Mobile | Peek API
fn action_button(key: impl Into<String>, label: impl Into<String>, press: TxHandler, k: &Theme) -> El {
    let colors = Curve::tween_proportional(0.1, Easing::cubic(0.4, 0.0, 0.2, 1.0));
    let outline = if k.dark { Color::srgb(0x99c8ff) } else { Color::srgb(0x005fcc) };
    row()
        .key(key.into())
        .px(12.0)
        .py(6.0)
        .radius(8.0)
        .border(1.0, k.line)
        .border_layout()
        .fill(k.base)
        .hover_fill(k.tint)
        .hover_motion(colors, colors)
        .cursor(Cursor::Pointer)
        .role("button")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -1.0, outline)
        .unselectable()
        .on_press(press)
        .child(say(label, type_::BASE, k.text_default))
}
// end

// code: Full | Toggle & Collapsed State | Loading | Resizable | Peeking | Auto Scroll | Transition Completion | Scroll to Item | Mobile | Peek API
fn footer(ctx: &SidebarContext, k: &Theme) -> El {
    SidebarFooter::new(ctx).padding_x(11.0).child(SidebarTrigger::new(ctx).build(k)).build(k)
}
// end

// code: Full | Sliding Views
fn account(index: usize) -> (&'static str, &'static rune::Icon) {
    match index {
        1 => ("Personal", &icons::STACK_DUOTONE),
        2 => ("Staging", &icons::STACK_SIMPLE_DUOTONE),
        _ => ("Company", &icons::CUBE_DUOTONE),
    }
}
// end

// code: Full
fn account_switcher(ctx: &SidebarContext, ui: &Ui, st: &State, k: &Theme, layer: &mut Vec<El>) -> El {
    let collapsed = !ctx.is_mobile() && ctx.is_collapsed();
    let motion = side_motion(ctx);
    let (name, account_icon) = account(st.full_account);
    let caret = el()
        .key(format!("{}-{}", ctx.key(), "account-caret"))
        .h(16.0)
        .shrink_by(0.0)
        .clip_rounded(0.0)
        .animated_changes()
        .animated_width(if collapsed { 0.0 } else { 16.0 }, motion)
        .child(glyph(&icons::CARET_UP_DOWN, 16.0, k.text_subtle));
    let trigger_width = (ctx.content_inner_width() - 24.0).max(0.0);
    let trigger = row()
        .key(format!("{}-{}", ctx.key(), "account-switcher"))
        .min_w(0.0)
        .animated_changes()
        .animated_width(trigger_width, motion)
        .items_center()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .radius(8.0)
        .cursor(Cursor::Pointer)
        .hover_fill(k.tint)
        .focus_ring(1.0, 0.0, k.line)
        .role("button")
        .focusable(true)
        .press_on_return()
        .child(
            glyph(account_icon, 16.0, Color::srgb(0xf6821f))
                .key(format!("{}-{}", ctx.key(), "account-icon"))
                .shrink_by(0.0),
        )
        .child(
            row().min_w(0.0).grow(1.0).shrink().items_center().clip_rounded(0.0).child(
                say(name, weight(type_::SM, 500.0), k.text_default)
                    .key(format!("{}-{}", ctx.key(), "account-label"))
                    .nowrap()
                    .shrink(),
            ),
        )
        .child(caret);
    let mut dropdown = Dropdown::new(ui, "account-switcher", "Switch account", st.full_account_open)
        .match_trigger_width()
        .on_open_change(|s: &mut crate::State, open| s.pages.sidebar.full_account_open = open);
    for index in 0..3 {
        let (name, icon) = account(index);
        let mut item = DropdownItem::new(name).leading(glyph(icon, 16.0, Color::srgb(0xf6821f)));
        if index == st.full_account {
            item = item.selected(true);
        }
        item = item.on_press(move |s: &mut crate::State| s.pages.sidebar.full_account = index);
        dropdown = dropdown.item(item);
    }
    dropdown.build(trigger, k, layer)
}
// end

#[allow(clippy::too_many_arguments)]
// code: Full | Basic
fn compute_item(
    ui: &kumo_rune::Ui,
    ctx: &SidebarContext,
    k: &Theme,
    key: &str,
    workers_key: &str,
    open: bool,
    workers_open: bool,
    on_compute: fn(&mut crate::State, bool),
    on_workers: fn(&mut crate::State, bool),
    containers: bool,
) -> El {
    let inner = sub_item(
        ctx,
        k,
        SidebarMenuCollapsible::new(ui, ctx, workers_key, workers_open)
            .trigger_sub(SidebarMenuSubButton::new(ctx, "Workers & Pages").chevron(workers_open))
            .content(sub(
                ctx,
                k,
                vec![
                    SidebarMenuSubButton::new(ctx, "Overview").build(k),
                    SidebarMenuSubButton::new(ctx, "Workers").build(k),
                    SidebarMenuSubButton::new(ctx, "Pages").build(k),
                ],
            ))
            .on_toggle(move |s: &mut crate::State, open| on_workers(s, open))
            .build(k),
    );
    item(
        ctx,
        k,
        SidebarMenuCollapsible::new(ui, ctx, key, open)
            .trigger(SidebarMenuButton::new(ctx, "Compute").icon(&icons::CODE).chevron(open))
            .content(sub(ctx, k, {
                let mut rows = vec![inner, SidebarMenuSubButton::new(ctx, "Durable Objects").build(k)];
                if containers {
                    rows.push(
                        SidebarMenuSubButton::new(ctx, "Containers")
                            .child(SidebarMenuBadge::new(ctx, "Beta").build(k))
                            .build(k),
                    );
                }
                rows
            }))
            .on_toggle(move |s: &mut crate::State, open| on_compute(s, open))
            .build(k),
    )
}
// end

fn full_demo(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    // code: Full
    let st = &s.pages.sidebar.full;
    let surface = s.pages.sidebar.full_surface;
    let compute_open = s.pages.sidebar.full_compute;
    let workers_open = s.pages.sidebar.full_workers;
    let cfg = config(s).peekable(true);
    let sb = Sidebar::new("full", st, |s: &mut crate::State| &mut s.pages.sidebar.full, cfg);
    let ctx = sb.context();
    let collapsed = !ctx.is_mobile() && ctx.is_collapsed();
    let search_motion = Curve::tween_proportional(ctx.animation(), Easing::cubic(0.4, 0.0, 0.2, 1.0));

    let search = SidebarMenuButton::new(&ctx, "Quick search\u{2026}")
        .icon(&icons::MAGNIFYING_GLASS)
        .tooltip("Search")
        .with(move |e| if collapsed { e } else { ringed(e, 1.0, k.line, &[]) })
        .build_with(k, &s.ui, layer);
    let search_group = group(
        &ctx,
        k,
        vec![menu(
            &ctx,
            k,
            vec![
                col().w_full().child(search).child(
                    el().w_full()
                        .h(0.0)
                        .shrink_by(0.0)
                        .animated_changes()
                        .animated_height(if collapsed { 0.0 } else { 12.0 }, search_motion),
                ),
            ],
        )],
    );

    let account_content = SidebarContent::new(&ctx)
        .child(search_group)
        .child(group(
            &ctx,
            k,
            vec![menu(
                &ctx,
                k,
                vec![
                    SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k),
                    SidebarMenuButton::new(&ctx, "Analytics & Logs").icon(&icons::CHART_BAR).build(k),
                    SidebarMenuButton::new(&ctx, "Domains")
                        .icon(&icons::GLOBE)
                        .on_press(|s: &mut crate::State| s.pages.sidebar.full_surface = Surface::Domain)
                        .build(k),
                ],
            )],
        ))
        .child(group(
            &ctx,
            k,
            vec![
                label(&ctx, k, "Build"),
                menu(
                    &ctx,
                    k,
                    vec![
                        compute_item(
                            &s.ui,
                            &ctx,
                            k,
                            "full-compute",
                            "full-workers",
                            compute_open,
                            workers_open,
                            |s, open| s.pages.sidebar.full_compute = open,
                            |s, open| s.pages.sidebar.full_workers = open,
                            true,
                        ),
                        SidebarMenuButton::new(&ctx, "Storage").icon(&icons::DATABASE).build(k),
                    ],
                ),
            ],
        ))
        .child(group(
            &ctx,
            k,
            vec![
                label(&ctx, k, "Protect & Connect"),
                menu(
                    &ctx,
                    k,
                    vec![
                        SidebarMenuButton::new(&ctx, "Security").icon(&icons::SHIELD_CHECK).build(k),
                        SidebarMenuButton::new(&ctx, "Zero Trust")
                            .icon(&icons::LOCK)
                            .child(SidebarMenuBadge::new(&ctx, "Beta").build(k))
                            .build(k),
                    ],
                ),
            ],
        ))
        .build(k);

    let domain_content = SidebarContent::new(&ctx)
        .view("domain")
        .child(group(
            &ctx,
            k,
            vec![menu(
                &ctx,
                k,
                vec![
                    SidebarMenuButton::new(&ctx, "Back")
                        .icon(&icons::ARROW_LEFT)
                        .on_press(|s: &mut crate::State| s.pages.sidebar.full_surface = Surface::Account)
                        .build(k),
                ],
            )],
        ))
        .child(group(
            &ctx,
            k,
            vec![
                label(&ctx, k, "example.com"),
                menu(
                    &ctx,
                    k,
                    vec![
                        SidebarMenuButton::new(&ctx, "Overview").icon(&icons::GLOBE).active(true).build(k),
                        SidebarMenuButton::new(&ctx, "Security").icon(&icons::SHIELD_CHECK).build(k),
                        SidebarMenuButton::new(&ctx, "SSL/TLS").icon(&icons::LOCK).build(k),
                        SidebarMenuButton::new(&ctx, "Analytics").icon(&icons::CHART_BAR).build(k),
                        SidebarMenuButton::new(&ctx, "Caching").icon(&icons::DATABASE).build(k),
                    ],
                ),
            ],
        ))
        .build(k);

    let views = SidebarSlidingViews::new(
        &ctx,
        match surface {
            Surface::Account => "account",
            Surface::Domain => "domain",
        },
    )
    .view("account", account_content)
    .view("domain", domain_content)
    .build(k);

    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(account_switcher(&ctx, &s.ui, &s.pages.sidebar, k, layer)).build(k))
        .body(views)
        .footer(footer(&ctx, k))
        .main(default_main(k))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn basic_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Basic
    let st = &s.pages.sidebar.basic;
    let compute_open = s.pages.sidebar.basic_compute;
    let workers_open = s.pages.sidebar.basic_workers;
    let cfg = config(s);
    let sb = Sidebar::new("basic", st, |s: &mut crate::State| &mut s.pages.sidebar.basic, cfg);
    let ctx = sb.context();
    let sidebar = sb
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Overview"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k),
                                SidebarMenuButton::new(&ctx, "Analytics").icon(&icons::CHART_BAR).build(k),
                                SidebarMenuButton::new(&ctx, "Domains").icon(&icons::GLOBE).build(k),
                            ],
                        ),
                    ],
                ))
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Build"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                compute_item(
                                    &s.ui,
                                    &ctx,
                                    k,
                                    "basic-compute",
                                    "basic-workers",
                                    compute_open,
                                    workers_open,
                                    |s, open| s.pages.sidebar.basic_compute = open,
                                    |s, open| s.pages.sidebar.basic_workers = open,
                                    false,
                                ),
                                SidebarMenuButton::new(&ctx, "Storage").icon(&icons::DATABASE).build(k),
                            ],
                        ),
                    ],
                ))
                .build(k),
        )
        .main(default_main(k))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn toggle_demo(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    // code: Toggle & Collapsed State
    let st = &s.pages.sidebar.toggle;
    let expanded = matches!(st.status(), SidebarStatus::Expanded);
    let cfg = config(s);
    let sb = Sidebar::new("toggle", st, |s: &mut crate::State| &mut s.pages.sidebar.toggle, cfg);
    let ctx = sb.context();
    let content = SidebarContent::new(&ctx)
        .child(group(
            &ctx,
            k,
            vec![menu(
                &ctx,
                k,
                vec![
                    SidebarMenuButton::new(&ctx, "Home")
                        .icon(&icons::HOUSE)
                        .tooltip("Home")
                        .active(true)
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Analytics")
                        .icon(&icons::CHART_BAR)
                        .tooltip("Analytics")
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Compute")
                        .icon(&icons::CODE)
                        .tooltip("Compute")
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Storage")
                        .icon(&icons::DATABASE)
                        .tooltip("Storage")
                        .build_with(k, &s.ui, layer),
                ],
            )],
        ))
        .build(k);
    let toggle = action_button(
        "toggle-button",
        if expanded { "Collapse" } else { "Expand" },
        TxHandler::new(|s: &mut crate::State, _| {
            let open = s.pages.sidebar.toggle.open();
            s.pages.sidebar.toggle.set_open(!open);
        }),
        k,
    );
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(content)
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![
                toggle,
                say("Click the button or the sidebar trigger to toggle", type_::BASE, k.text_subtle)
                    .max_w_full()
                    .wrap(),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn loading_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Loading
    let st = &s.pages.sidebar.loading;
    let loading = s.pages.sidebar.loading_on;
    let cfg = config(s);
    let sb = Sidebar::new("loading", st, |s: &mut crate::State| &mut s.pages.sidebar.loading, cfg);
    let ctx = sb.context();
    let body = if loading {
        SidebarLoading::new(&ctx).build(k)
    } else {
        SidebarContent::new(&ctx)
            .child(group(
                &ctx,
                k,
                vec![menu(
                    &ctx,
                    k,
                    vec![
                        SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k),
                        SidebarMenuButton::new(&ctx, "Analytics").icon(&icons::CHART_BAR).build(k),
                        SidebarMenuButton::new(&ctx, "Compute").icon(&icons::CODE).build(k),
                        SidebarMenuButton::new(&ctx, "Storage").icon(&icons::DATABASE).build(k),
                    ],
                )],
            ))
            .build(k)
    };
    let toggle = action_button(
        "loading-button",
        if loading { "Show loaded nav" } else { "Show loading" },
        TxHandler::new(|s: &mut crate::State, _| {
            let next = !s.pages.sidebar.loading_on;
            s.pages.sidebar.loading_on = next;
        }),
        k,
    );
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(body)
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![
                toggle,
                say("Toggle to compare the loading state with the loaded nav", type_::BASE, k.text_subtle)
                    .w_fit()
                    .wrap(),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn resizable_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Resizable
    let st = &s.pages.sidebar.resizable;
    let cfg = config(s).resizable(true).min_width(180.0).max_width(400.0);
    let sb = Sidebar::new("resizable", st, |s: &mut crate::State| &mut s.pages.sidebar.resizable, cfg);
    let ctx = sb.context();
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![menu(
                        &ctx,
                        k,
                        vec![
                            SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k),
                            SidebarMenuButton::new(&ctx, "Analytics").icon(&icons::CHART_BAR).build(k),
                            SidebarMenuButton::new(&ctx, "Storage").icon(&icons::DATABASE).build(k),
                        ],
                    )],
                ))
                .build(k),
        )
        .footer(footer(&ctx, k))
        .resize_handle()
        .main(demo_main(
            vec![say("Drag the sidebar edge to resize", type_::BASE, k.text_subtle).max_w_full().wrap()],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn right_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Right Side
    let st = &s.pages.sidebar.right;
    let cfg = config(s).side(kumo_rune::SidebarSide::Right);
    let sb = Sidebar::new("right", st, |s: &mut crate::State| &mut s.pages.sidebar.right, cfg);
    let ctx = sb.context();
    let sidebar = sb
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Details"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Properties").icon(&icons::GEAR).active(true).build(k),
                                SidebarMenuButton::new(&ctx, "Metrics").icon(&icons::CHART_BAR).build(k),
                                SidebarMenuButton::new(&ctx, "Alerts").icon(&icons::BELL).build(k),
                            ],
                        ),
                    ],
                ))
                .build(k),
        )
        .main(default_main(k))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn peeking_demo(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    // code: Peeking
    let st = &s.pages.sidebar.peeking;
    let status = st.status();
    let label = match status {
        SidebarStatus::Expanded => "Expanded",
        SidebarStatus::Collapsed => "Collapsed",
        SidebarStatus::Peeking => "Peeking",
    };
    let cfg = config(s).peekable(true);
    let sb = Sidebar::new("peeking", st, |s: &mut crate::State| &mut s.pages.sidebar.peeking, cfg);
    let ctx = sb.context();
    let content = SidebarContent::new(&ctx)
        .child(group(
            &ctx,
            k,
            vec![menu(
                &ctx,
                k,
                vec![
                    SidebarMenuButton::new(&ctx, "Home")
                        .icon(&icons::HOUSE)
                        .tooltip("Home")
                        .active(true)
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Analytics")
                        .icon(&icons::CHART_BAR)
                        .tooltip("Analytics")
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Compute")
                        .icon(&icons::CODE)
                        .tooltip("Compute")
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Storage")
                        .icon(&icons::DATABASE)
                        .tooltip("Storage")
                        .build_with(k, &s.ui, layer),
                ],
            )],
        ))
        .build(k);
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(content)
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![
                say(format!("State: {label}"), weight(type_::BASE, 500.0), k.text_default),
                say("Collapse, then hover the sidebar to peek", type_::BASE, k.text_subtle).max_w_full().wrap(),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn peek_api_demo(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    // code: Peek API
    let st = &s.pages.sidebar.peek_api;
    let label = match st.status() {
        SidebarStatus::Expanded => "Expanded",
        SidebarStatus::Collapsed => "Collapsed",
        SidebarStatus::Peeking => "Peeking",
    };
    let cfg = config(s).peekable(true);
    let sb = Sidebar::new("peek-api", st, |s: &mut crate::State| &mut s.pages.sidebar.peek_api, cfg);
    let ctx = sb.context();
    let content = SidebarContent::new(&ctx)
        .child(group(
            &ctx,
            k,
            vec![menu(
                &ctx,
                k,
                vec![
                    SidebarMenuButton::new(&ctx, "Home")
                        .icon(&icons::HOUSE)
                        .tooltip("Home")
                        .active(true)
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Analytics")
                        .icon(&icons::CHART_BAR)
                        .tooltip("Analytics")
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Compute")
                        .icon(&icons::CODE)
                        .tooltip("Compute")
                        .build_with(k, &s.ui, layer),
                    SidebarMenuButton::new(&ctx, "Storage")
                        .icon(&icons::DATABASE)
                        .tooltip("Storage")
                        .build_with(k, &s.ui, layer),
                ],
            )],
        ))
        .build(k);
    let controls = row()
        .gap(8.0)
        .child(action_button("peek-start", "Start peek", ctx.start_peek_handler(), k))
        .child(action_button("peek-stop", "Stop peek", ctx.stop_peek_handler(), k))
        .child(action_button("peek-toggle", "Toggle", ctx.toggle_handler(), k));
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(content)
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![
                say(format!("State: {label}"), weight(type_::BASE, 500.0), k.text_default),
                controls,
                say("Press Toggle, then Start peek", type_::BASE, k.text_subtle).max_w_full().wrap(),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn auto_scroll_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Auto Scroll
    let st = &s.pages.sidebar.auto_scroll;
    let workers_open = s.pages.sidebar.auto_workers;
    let cfg = config(s);
    let sb = Sidebar::new("auto-scroll", st, |s: &mut crate::State| &mut s.pages.sidebar.auto_scroll, cfg);
    let ctx = sb.context();
    let workers = item(
        &ctx,
        k,
        SidebarMenuCollapsible::new(&s.ui, &ctx, "auto-workers", workers_open)
            .auto_scroll_on_open()
            .trigger(SidebarMenuButton::new(&ctx, "Workers").icon(&icons::CODE).chevron(workers_open))
            .content(sub(
                &ctx,
                k,
                vec![
                    SidebarMenuSubButton::new(&ctx, "Overview").build(k),
                    SidebarMenuSubButton::new(&ctx, "Deployments").build(k),
                    SidebarMenuSubButton::new(&ctx, "Observability").build(k),
                    SidebarMenuSubButton::new(&ctx, "Settings").build(k),
                ],
            ))
            .on_toggle(|s: &mut crate::State, open| s.pages.sidebar.auto_workers = open)
            .build(k),
    );
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Overview"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k),
                                SidebarMenuButton::new(&ctx, "Analytics").icon(&icons::CHART_BAR).build(k),
                                SidebarMenuButton::new(&ctx, "Domains").icon(&icons::GLOBE).build(k),
                            ],
                        ),
                    ],
                ))
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Platform"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Storage").icon(&icons::DATABASE).build(k),
                                SidebarMenuButton::new(&ctx, "Security").icon(&icons::SHIELD_CHECK).build(k),
                                SidebarMenuButton::new(&ctx, "Zero Trust").icon(&icons::LOCK).build(k),
                                SidebarMenuButton::new(&ctx, "Settings").icon(&icons::GEAR).build(k),
                            ],
                        ),
                    ],
                ))
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Build"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                workers,
                                SidebarMenuButton::new(&ctx, "Containers")
                                    .icon(&icons::CUBE)
                                    .child(SidebarMenuBadge::new(&ctx, "Beta").build(k))
                                    .build(k),
                            ],
                        ),
                    ],
                ))
                .build(k),
        )
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![say("Open Workers near the bottom of the list", type_::BASE, k.text_subtle).max_w_full().wrap()],
            k,
        ))
        .build(k)
        .h_full();
    container_h(sidebar, 420.0, k)
    // end
}

fn completion_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Transition Completion
    let st = &s.pages.sidebar.completion;
    let open = s.pages.sidebar.completion_compute;
    let text = s.pages.sidebar.completion_text.clone();
    let cfg = config(s);
    let sb = Sidebar::new("completion", st, |s: &mut crate::State| &mut s.pages.sidebar.completion, cfg)
        .on_open_complete(|s: &mut crate::State, open| {
            s.pages.sidebar.completion_text = format!("Sidebar {}.", if open { "opened" } else { "collapsed" });
        });
    let ctx = sb.context();
    let sidebar = sb
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Overview"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k),
                                item(
                                    &ctx,
                                    k,
                                    SidebarMenuCollapsible::new(&s.ui, &ctx, "completion-compute", open)
                                        .trigger(
                                            SidebarMenuButton::new(&ctx, "Compute").icon(&icons::CODE).chevron(open),
                                        )
                                        .content(sub(
                                            &ctx,
                                            k,
                                            vec![
                                                SidebarMenuSubButton::new(&ctx, "Workers").build(k),
                                                SidebarMenuSubButton::new(&ctx, "Pages").build(k),
                                            ],
                                        ))
                                        .on_toggle(|s: &mut crate::State, open| {
                                            s.pages.sidebar.completion_compute = open
                                        })
                                        .on_open_complete(|s: &mut crate::State, open| {
                                            s.pages.sidebar.completion_text = format!(
                                                "Compute section {}.",
                                                if open { "opened" } else { "collapsed" }
                                            );
                                        })
                                        .build(k),
                                ),
                            ],
                        ),
                    ],
                ))
                .build(k),
        )
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![say(text, type_::BASE, k.text_subtle).live_region(rune::LiveRegion::Polite), {
                let hint = say(
                    "Toggle the sidebar or open Compute to see the completion callback.",
                    type_::BASE,
                    k.text_subtle,
                );
                if s.window.get().0 >= 768.0 && st.open() { hint.w_full().wrap() } else { hint }
            }],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

const NAMES: [&str; 26] = [
    "Home",
    "Analytics",
    "Domains",
    "SSL/TLS",
    "Firewall",
    "Caching",
    "Workers",
    "Pages",
    "R2",
    "KV",
    "D1",
    "AI Gateway",
    "Queues",
    "Zaraz",
    "Turnstile",
    "Load Balancing",
    "Zero Trust",
    "Access",
    "Gateway",
    "Tunnels",
    "Logs",
    "Notifications",
    "Members",
    "API tokens",
    "Billing",
    "Settings",
];

fn scroll_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Scroll to Item
    let anchor = |label: &str| match label {
        "Home" => Some("home"),
        "Workers" => Some("workers"),
        "Zero Trust" => Some("zero-trust"),
        "Settings" => Some("settings"),
        _ => None,
    };
    let st = &s.pages.sidebar.scroll;
    let cfg = config(s);
    let sb = Sidebar::new("scroll", st, |s: &mut crate::State| &mut s.pages.sidebar.scroll, cfg);
    let ctx = sb.context();
    let rows: Vec<El> = NAMES
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let mut button = SidebarMenuButton::new(&ctx, *name)
                .icon(if i == 0 { &icons::HOUSE } else { &icons::GLOBE })
                .active(i == 0);
            if let Some(id) = anchor(name) {
                button = button.item_id(id);
            }
            button.build(k)
        })
        .collect();
    let ids = ["home", "workers", "zero-trust", "settings"];
    let buttons: Vec<El> = ids
        .iter()
        .map(|id| {
            let id = (*id).to_owned();
            let target = id.clone();
            let press = TxHandler::new(move |s: &mut crate::State, _| {
                s.pages.sidebar.scroll.scroll_to_item(target.clone());
            });
            action_button(format!("scroll-to-{id}"), format!("Scroll to {id}"), press, k)
        })
        .collect();
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(SidebarContent::new(&ctx).child(group(&ctx, k, vec![menu(&ctx, k, rows)])).build(k))
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![
                say("Jump to any tagged item.", type_::BASE, k.text_subtle).max_w_full().wrap(),
                row().flex_wrap().justify_center().gap(8.0).children(buttons),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn sliding_views_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Sliding Views
    let st = &s.pages.sidebar.sliding;
    let surface = s.pages.sidebar.sliding_surface;
    let cfg = config(s);
    let sb = Sidebar::new("sliding", st, |s: &mut crate::State| &mut s.pages.sidebar.sliding, cfg);
    let ctx = sb.context();
    let header_label = match surface {
        ZoneSurface::Account => "Account Nav",
        ZoneSurface::Zone => "Zone Nav",
    };
    let header_button = row()
        .w_full()
        .min_w(0.0)
        .items_center()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .radius(8.0)
        .cursor(Cursor::Pointer)
        .hover_fill(k.tint)
        .role("button")
        .focusable(true)
        .press_on_return()
        .on_press(TxHandler::new(|s: &mut crate::State, _| {
            let next = match s.pages.sidebar.sliding_surface {
                ZoneSurface::Account => ZoneSurface::Zone,
                ZoneSurface::Zone => ZoneSurface::Account,
            };
            s.pages.sidebar.sliding_surface = next;
        }))
        .child(glyph(&icons::ARROWS_LEFT_RIGHT, 16.0, Color::srgb(0xf6821f)).shrink_by(0.0))
        .child(say(header_label, weight(type_::SM, 600.0), k.text_strong).grow(1.0).truncate().shrink());
    let account = SidebarContent::new(&ctx)
        .child(group(
            &ctx,
            k,
            vec![
                label(&ctx, k, "Account"),
                menu(
                    &ctx,
                    k,
                    vec![
                        SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k),
                        SidebarMenuButton::new(&ctx, "Members").icon(&icons::USER).build(k),
                        SidebarMenuButton::new(&ctx, "Analytics").icon(&icons::CHART_BAR).build(k),
                        SidebarMenuButton::new(&ctx, "Settings").icon(&icons::GEAR).build(k),
                    ],
                ),
            ],
        ))
        .build(k);
    let zone = SidebarContent::new(&ctx)
        .view("zone")
        .child(group(
            &ctx,
            k,
            vec![
                label(&ctx, k, "Zone"),
                menu(
                    &ctx,
                    k,
                    vec![
                        SidebarMenuButton::new(&ctx, "Overview").icon(&icons::GLOBE).active(true).build(k),
                        SidebarMenuButton::new(&ctx, "Security").icon(&icons::SHIELD_CHECK).build(k),
                        SidebarMenuButton::new(&ctx, "SSL/TLS").icon(&icons::LOCK).build(k),
                        SidebarMenuButton::new(&ctx, "Caching").icon(&icons::DATABASE).build(k),
                    ],
                ),
            ],
        ))
        .build(k);
    let views = SidebarSlidingViews::new(
        &ctx,
        match surface {
            ZoneSurface::Account => "account",
            ZoneSurface::Zone => "zone",
        },
    )
    .view("account", account)
    .view("zone", zone)
    .build(k);
    let active = match surface {
        ZoneSurface::Account => "Account",
        ZoneSurface::Zone => "Zone",
    };
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(header_button).build(k))
        .body(views)
        .main(demo_main(
            vec![
                say(format!("Active: {active} surface"), weight(type_::BASE, 500.0), k.text_default),
                say("Click the header button to slide between views", type_::BASE, k.text_subtle).max_w_full().wrap(),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

fn mobile_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Mobile
    let st = &s.pages.sidebar.mobile;
    let open = st.is_open_mobile();
    let cfg = config(s).mobile_breakpoint(9999.0);
    let sb = Sidebar::new("mobile", st, |s: &mut crate::State| &mut s.pages.sidebar.mobile, cfg);
    let ctx = sb.context();
    let toggle = action_button(
        "mobile-button",
        if open { "Close sidebar" } else { "Open sidebar" },
        TxHandler::new(|s: &mut crate::State, _| {
            let open = s.pages.sidebar.mobile.is_open_mobile();
            s.pages.sidebar.mobile.set_open_mobile(!open);
        }),
        k,
    );
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Overview"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Home").icon(&icons::HOUSE).active(true).build(k),
                                SidebarMenuButton::new(&ctx, "Analytics").icon(&icons::CHART_BAR).build(k),
                                SidebarMenuButton::new(&ctx, "Domains").icon(&icons::GLOBE).build(k),
                            ],
                        ),
                    ],
                ))
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label(&ctx, k, "Build"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Compute").icon(&icons::CODE).build(k),
                                SidebarMenuButton::new(&ctx, "Storage").icon(&icons::DATABASE).build(k),
                            ],
                        ),
                    ],
                ))
                .build(k),
        )
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![
                toggle,
                say("Click the button to open the mobile sidebar", type_::BASE, k.text_subtle).max_w_full().wrap(),
                say("Press Escape or click the backdrop to close", type_::SM, k.text_subtle).max_w_full().wrap(),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
    // end
}

// code: Full-screen mobile
fn nav_badge(text: &str, k: &Theme) -> El {
    let font = TextStyle { size: 10.0, weight: 500.0, ..type_::SM }.lh(15.0);
    row()
        .w_fit()
        .shrink_by(0.0)
        .items_center()
        .ml(6.0)
        .px(6.0)
        .py(1.0)
        .radius(999.0)
        .border(1.0, k.line)
        .border_dash(3.0, 2.0)
        .border_layout()
        .unselectable()
        .child(say(text, font, k.text_subtle))
}
// end

// Kumo's site puts a box around every `kbd` on its pages.
// code: Full-screen mobile
fn quick_search(k: &Theme) -> El {
    let shadow =
        Shadow { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Color::BLACK.alpha(13.0 / 255.0), inset: false };
    let e = row()
        .w_full()
        .h(32.0)
        .shrink_by(0.0)
        .items_center()
        .gap(8.0)
        .px(12.0)
        .radius(8.0)
        .fill(k.base)
        .hover_fill(k.tint)
        .cursor(Cursor::Pointer)
        .role("button")
        .focusable(true)
        .press_on_return()
        .child(glyph(&icons::MAGNIFYING_GLASS, 16.0, k.text_default).shrink_by(0.0))
        .child(say("Quick search...", type_::SM, k.text_default).grow(1.0).truncate().shrink())
        .child(
            row()
                .shrink_by(0.0)
                .px(6.0)
                .py(2.0)
                .radius(4.0)
                .border(1.0, k.hairline)
                .border_layout()
                .fill(k.base)
                .child(say("\u{2318}K", rune::TextStyle::new(11.375, 400.0).lh(15.1667), k.text_subtle)),
        );
    ringed(e, 1.0, k.line, &[shadow])
}
// end

// code: Full-screen mobile
fn viewport_range(width: f32, k: &Theme) -> El {
    let track_w = 255.72;
    let at = ((width - 280.0) / 440.0).clamp(0.0, 1.0) * (track_w - 16.0);
    let (fill, border, blue) = if k.dark {
        (Color::srgb(0x3b3b3b), Color::srgb(0x858585), Color::srgb(0x99c8ff))
    } else {
        (Color::srgb(0xefefef), Color::srgb(0xb2b2b2), Color::srgb(0x0075ff))
    };
    let thumb_blue = if k.dark { blue } else { Color::srgb(0x0a7aff) };
    let track = el()
        .pin(Some(0.0), Some(4.0), Some(0.0), None)
        .h(8.0)
        .radius(4.0)
        .clip_rounded(4.0)
        .fill(fill)
        .border(1.0, border)
        .border_layout()
        .child(el().pin(Some(0.0), Some(0.0), None, Some(0.0)).w(at + 8.0).fill(blue));
    let thumb = el().pin(Some(at), Some(0.0), None, None).size(16.0, 16.0).radius(8.0).fill(thumb_blue);
    row().grow(1.0).shrink().min_w(0.0).h(16.0).child(track).child(thumb)
}
// end

// code: Full-screen mobile
fn compact_account(k: &Theme) -> El {
    let font = TextStyle { size: 11.2, weight: 600.0, ..type_::SM }.lh(11.2).tracking(-0.28);
    let shadow =
        Shadow { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Color::BLACK.alpha(13.0 / 255.0), inset: false };
    let avatar = row().size(28.0, 28.0).center().radius(8.4).fill(k.control).child(say("CO", font, k.text_default));
    let avatar = ringed(avatar, 1.0, k.line, &[shadow]);
    let curve = Curve::tween(0.1, Easing::EASE);
    el().shrink_by(0.0)
        .radius(14.0)
        .cursor(Cursor::Pointer)
        .role("button")
        .label("Account: Company")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, 0.0, k.line)
        .hover_group_pointer()
        .child(avatar.animated_changes().group_opacity(0.8, 1.0).group_motion(curve, curve))
}
// end

// code: Full-screen mobile
fn trail(selected: &[String], k: &Theme) -> El {
    let ancestors = &selected[..selected.len().saturating_sub(1)];
    let current = selected.last().map(String::as_str).unwrap_or("");
    let mut crumbs = Breadcrumbs::new().size(Size::Sm);
    for label in ancestors {
        crumbs = crumbs.link(label.clone(), |_: &mut crate::State| {});
    }
    crumbs.page(current).build(k, &mut Vec::new())
}
// end

// code: Full-screen mobile
fn is_selected(selected: &[String], path: &[&str]) -> bool {
    selected.len() == path.len() && path.iter().zip(selected).all(|(want, got)| *want == got.as_str())
}
// end

// code: Full-screen mobile
fn select_path(path: &[&str]) -> TxHandler {
    let path: Vec<String> = path.iter().map(|s| (*s).to_owned()).collect();
    TxHandler::new(move |s: &mut crate::State, _| {
        s.pages.sidebar.full_mobile_selected = path.clone();
        s.pages.sidebar.full_mobile.set_open_mobile(false);
    })
}
// end

// code: Full-screen mobile
fn branch_idx(branch: &str) -> usize {
    match branch {
        "Investigate" => 0,
        "Analytics" => 1,
        "Compute" => 2,
        "Storage & Databases" => 3,
        _ => 4,
    }
}
// end

// code: Full-screen mobile
fn nav_subtree(
    ctx: &SidebarContext,
    k: &Theme,
    selected: &[String],
    branch: &'static str,
    leaves: &[(&'static str, Option<&'static str>)],
) -> El {
    let rows: Vec<El> = leaves
        .iter()
        .map(|(label, badge)| {
            let active = is_selected(selected, &[branch, label]);
            let mut button =
                SidebarMenuSubButton::new(ctx, *label).active(active).on_press(select_path(&[branch, label]));
            if let Some(badge) = badge {
                button = button.child(nav_badge(badge, k));
            }
            sub_item(ctx, k, button.build(k))
        })
        .collect();
    sub(ctx, k, rows)
}
// end

#[allow(clippy::too_many_arguments)]
// code: Full-screen mobile
fn nav_branch(
    ui: &Ui,
    ctx: &SidebarContext,
    k: &Theme,
    branch: &'static str,
    icon: &'static rune::Icon,
    leaves: &[(&'static str, Option<&'static str>)],
    selected: &[String],
    open_flags: [bool; 5],
) -> El {
    let idx = branch_idx(branch);
    let open = open_flags[idx];
    let content = nav_subtree(ctx, k, selected, branch, leaves);
    let collapsible = SidebarMenuCollapsible::new(ui, ctx, format!("fm-{branch}"), open)
        .trigger(SidebarMenuButton::new(ctx, branch).icon(icon).chevron(open))
        .content(content)
        .on_toggle(move |s: &mut crate::State, open| s.pages.sidebar.full_mobile_open[idx] = open)
        .build(k);
    item(ctx, k, collapsible)
}
// end

// code: Full-screen mobile
fn nav_tree(ui: &Ui, ctx: &SidebarContext, k: &Theme, selected: &[String], open_flags: [bool; 5]) -> Vec<El> {
    let root = group(
        ctx,
        k,
        vec![menu(
            ctx,
            k,
            vec![
                SidebarMenuButton::new(ctx, "Account home")
                    .icon(&icons::HOUSE)
                    .active(is_selected(selected, &["Account home"]))
                    .on_press(select_path(&["Account home"]))
                    .build(k),
                SidebarMenuButton::new(ctx, "Recents")
                    .icon(&icons::CLOCK_COUNTER_CLOCKWISE)
                    .active(is_selected(selected, &["Recents"]))
                    .on_press(select_path(&["Recents"]))
                    .build(k),
                SidebarMenuButton::new(ctx, "Domains")
                    .icon(&icons::GLOBE)
                    .active(is_selected(selected, &["Domains"]))
                    .on_press(select_path(&["Domains"]))
                    .build(k),
            ],
        )],
    );
    let observe = group(
        ctx,
        k,
        vec![
            label(ctx, k, "Observe"),
            menu(
                ctx,
                k,
                vec![
                    nav_branch(
                        ui,
                        ctx,
                        k,
                        "Investigate",
                        &icons::FILE_MAGNIFYING_GLASS,
                        &[("Log Explorer", None), ("Trace", Some("Beta")), ("Logpush", None)],
                        selected,
                        open_flags,
                    ),
                    nav_branch(
                        ui,
                        ctx,
                        k,
                        "Analytics",
                        &icons::CHART_PIE,
                        &[("Dashboards", Some("New")), ("Account analytics", None), ("Web analytics", None)],
                        selected,
                        open_flags,
                    ),
                ],
            ),
        ],
    );
    let build = group(
        ctx,
        k,
        vec![
            label(ctx, k, "Build"),
            menu(
                ctx,
                k,
                vec![
                    nav_branch(
                        ui,
                        ctx,
                        k,
                        "Compute",
                        &icons::CODE,
                        &[
                            ("Workers & Pages", None),
                            ("Observability", None),
                            ("Workers for Platforms", None),
                            ("Containers", None),
                            ("Durable Objects", None),
                            ("Queues", None),
                            ("Workflows", None),
                            ("Browser Run", None),
                            ("VPC", Some("Beta")),
                        ],
                        selected,
                        open_flags,
                    ),
                    nav_branch(
                        ui,
                        ctx,
                        k,
                        "Storage & Databases",
                        &icons::DATABASE,
                        &[("R2 Object Storage", None), ("KV", None), ("D1 SQL Database", None), ("Hyperdrive", None)],
                        selected,
                        open_flags,
                    ),
                ],
            ),
        ],
    );
    let secure = group(
        ctx,
        k,
        vec![
            label(ctx, k, "Secure"),
            menu(
                ctx,
                k,
                vec![
                    nav_branch(
                        ui,
                        ctx,
                        k,
                        "Access",
                        &icons::LOCK,
                        &[("Applications", None), ("Service Auth", None)],
                        selected,
                        open_flags,
                    ),
                    SidebarMenuButton::new(ctx, "WAF")
                        .icon(&icons::SHIELD_CHECK)
                        .active(is_selected(selected, &["WAF"]))
                        .on_press(select_path(&["WAF"]))
                        .build(k),
                ],
            ),
        ],
    );
    vec![root, observe, build, secure]
}
// end

fn full_screen_mobile_demo(s: &crate::State, k: &'static Theme) -> El {
    // code: Full-screen mobile
    let st = &s.pages.sidebar.full_mobile;
    let width = s.pages.sidebar.full_mobile_width;
    let selected = &s.pages.sidebar.full_mobile_selected;
    let open_flags = s.pages.sidebar.full_mobile_open;
    let current = selected.last().map(String::as_str).unwrap_or("");
    let cfg = config(s).mobile_breakpoint(9999.0).full_screen_on_mobile(true).container_width(width);
    let sb = Sidebar::new("full-mobile", st, |s: &mut crate::State| &mut s.pages.sidebar.full_mobile, cfg);
    let ctx = sb.context();
    let header = SidebarHeader::new(&ctx)
        .gap(8.0)
        .px(14.0)
        .child(compact_account(k))
        .child(row().min_w(0.0).grow(1.0).shrink().child(trail(selected, k)))
        .child(SidebarClose::new(&ctx).build(k))
        .build(k);
    let content = SidebarContent::new(&ctx)
        .child(col().w_full().pt(4.0).pb(8.0).child(quick_search(k)))
        .children(nav_tree(&s.ui, &ctx, k, selected, open_flags))
        .build(k);
    let main_header = row()
        .w_full()
        .h(48.0)
        .shrink_by(0.0)
        .items_center()
        .gap(8.0)
        .px(12.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.line)
        .border_layout()
        .child(SidebarTrigger::new(&ctx).build(k))
        .child(row().min_w(0.0).grow(1.0).shrink().child(trail(selected, k)));
    let main = col().h_full().min_w(0.0).grow(1.0).shrink().child(main_header).child(demo_main_fill(
        vec![
            say(current, type_::BASE, k.text_default),
            say(
                "Drill into the nav \u{2014} the trail is derived from the tree, so it always matches where you are.",
                type_::SM,
                k.text_subtle,
            )
            .w_full()
            .wrap(),
        ],
        k,
    ));
    let sidebar = sb.header(header).body(content).main(main).build(k).h_full();
    let inner = el()
        .w(width)
        .h(540.0)
        .clip_rounded(8.0)
        .radius(8.0)
        .border(1.0, k.line)
        .border_layout()
        .fill(k.base)
        .child(sidebar);
    let label = row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(say("Viewport", type_::SM, k.text_subtle).shrink_by(0.0))
        .child(viewport_range(width, k))
        .child(say(format!("{width:.0}px"), type_::SM, k.text_subtle).w(56.0).shrink_by(0.0).align(rune::Align::End));
    col().w(width).gap(12.0).child(label).child(inner)
    // end
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let full = full_demo(s, k, layer);
    let basic = basic_demo(s, k);
    let toggle = toggle_demo(s, k, layer);
    let loading = loading_demo(s, k);
    let resizable = resizable_demo(s, k);
    let right = right_demo(s, k);
    let peeking = peeking_demo(s, k, layer);
    let auto_scroll = auto_scroll_demo(s, k);
    let completion = completion_demo(s, k);
    let scroll = scroll_demo(s, k);
    let sliding = sliding_views_demo(s, k);
    let mobile = mobile_demo(s, k);
    let full_mobile = full_screen_mobile_demo(s, k);
    let peek_api = peek_api_demo(s, k, layer);
    vec![
        ("Full", full),
        ("Basic", basic),
        ("Toggle & Collapsed State", toggle),
        ("Loading", loading),
        ("Resizable", resizable),
        ("Right Side", right),
        ("Peeking", peeking),
        ("Auto Scroll", auto_scroll),
        ("Transition Completion", completion),
        ("Scroll to Item", scroll),
        ("Sliding Views", sliding),
        ("Mobile", mobile),
        ("Full-screen mobile", full_mobile),
        ("Peek API", peek_api),
    ]
}
