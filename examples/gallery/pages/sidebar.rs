use kumo_rune::{
    Sidebar, SidebarConfig, SidebarContent, SidebarContext, SidebarFooter, SidebarGroup, SidebarGroupLabel,
    SidebarHeader, SidebarLoading, SidebarMenu, SidebarMenuBadge, SidebarMenuButton, SidebarMenuCollapsible,
    SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, SidebarSlidingViews, SidebarState,
    SidebarStatus, SidebarTrigger, Theme, icons, type_,
};
use rune::{Anim, Color, Cursor, Curve, Easing, El, IconSource, Shadow, TextStyle, TxHandler, col, el, icon, row, text};

use super::Demos;

const SIDEBAR_EASE: Easing = Easing::cubic(0.77, 0.0, 0.175, 1.0);

fn say(words: impl Into<String>, style: TextStyle, color: Color) -> El {
    let words: String = words.into();
    text(words).font(style).color(color).offset(0.0, browser_shift(style))
}

fn browser_shift(style: TextStyle) -> f32 {
    let (up, down) = (0.96875 * style.size, 0.2412 * style.size);
    let (up, down, line) = (up, down, style.line_px());
    let browser = up.round() + ((line - up.round() - down.round()) / 2.0).floor();
    browser - ((line - up - down) / 2.0 + up)
}

fn glyph(source: impl Into<IconSource>, size: f32, color: Color) -> El {
    icon(source, size).color(color).a11y_hidden()
}

fn weight(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}

fn ringed(e: El, width: f32, color: Color, shadows: &[Shadow]) -> El {
    let mut e = e.shadow_outside().box_shadow(Shadow { spread: width, color, ..Shadow::default() });
    for shadow in shadows {
        e = e.box_shadow(*shadow);
    }
    e
}

fn group<'a>(ctx: &'a SidebarContext, k: &Theme, children: Vec<El>) -> El {
    SidebarGroup::new(ctx).children(children).build(k)
}

fn label(ctx: &SidebarContext, k: &Theme, text: &str) -> El {
    SidebarGroupLabel::new(ctx, text).build(k)
}

fn label_first(ctx: &SidebarContext, k: &Theme, text: &str) -> El {
    SidebarGroupLabel::new(ctx, text).first().build(k)
}

fn menu(ctx: &SidebarContext, k: &Theme, children: Vec<El>) -> El {
    SidebarMenu::new(ctx).children(children).build(k)
}

fn sub(ctx: &SidebarContext, k: &Theme, children: Vec<El>) -> El {
    SidebarMenuSub::new(ctx).children(children).build(k)
}

fn item(ctx: &SidebarContext, k: &Theme, child: El) -> El {
    SidebarMenuItem::new(ctx).child(child).build(k)
}

fn sub_item(ctx: &SidebarContext, k: &Theme, child: El) -> El {
    SidebarMenuSubItem::new(ctx).child(child).build(k)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Surface {
    Account,
    Domain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZoneSurface {
    Account,
    Zone,
}

pub struct State {
    full: SidebarState,
    full_surface: Surface,
    full_compute: bool,
    full_workers: bool,
    basic: SidebarState,
    basic_compute: bool,
    basic_workers: bool,
    toggle: SidebarState,
    loading: SidebarState,
    loading_on: bool,
    resizable: SidebarState,
    right: SidebarState,
    peeking: SidebarState,
    auto_scroll: SidebarState,
    auto_workers: bool,
    completion: SidebarState,
    completion_compute: bool,
    completion_text: String,
    scroll: SidebarState,
    sliding: SidebarState,
    sliding_surface: ZoneSurface,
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
            auto_scroll: SidebarState::new(),
            auto_workers: false,
            completion: SidebarState::new(),
            completion_compute: false,
            completion_text: "No transition has completed yet.".into(),
            scroll: SidebarState::new(),
            sliding: SidebarState::new(),
            sliding_surface: ZoneSurface::Account,
        }
    }
}

fn page(s: &mut crate::State) -> &mut State {
    &mut s.pages.sidebar
}

fn container(child: El, k: &Theme) -> El {
    container_h(child, 540.0, k)
}

fn container_h(child: El, height: f32, k: &Theme) -> El {
    el()
        .w_full()
        .h(height)
        .clip_rounded(8.0)
        .radius(8.0)
        .border(1.0, k.line)
        .border_layout()
        .fill(k.base)
        .child(child)
}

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

fn default_main(k: &Theme) -> El {
    demo_main(vec![say("Main content area", type_::BASE, k.text_subtle)], k)
}

fn side_motion(ctx: &SidebarContext) -> Anim {
    Curve::tween_proportional(ctx.animation(), SIDEBAR_EASE)
}

fn brand(ctx: &SidebarContext, k: &Theme) -> El {
    let collapsed = !ctx.is_mobile() && ctx.is_collapsed();
    let motion = side_motion(ctx);
    let pad = if collapsed { 8.0 } else { 12.0 };
    row()
        .w_full()
        .min_w(0.0)
        .items_center()
        .child(el().shrink_by(0.0).animated_changes().animated_width(pad, motion))
        .child(
            row()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .items_center()
                .gap(8.0)
                .child(glyph(&icons::CUBE_DUOTONE, 16.0, k.brand).shrink_by(0.0))
                .child(say("Company", weight(type_::SM, 600.0), k.text_strong).truncate().shrink()),
        )
        .child(el().shrink_by(0.0).animated_changes().animated_width(pad, motion))
}

fn action_button(label: impl Into<String>, press: TxHandler, k: &Theme) -> El {
    row()
        .px(12.0)
        .py(6.0)
        .radius(8.0)
        .border(1.0, k.line)
        .border_layout()
        .fill(k.base)
        .hover_fill(k.tint)
        .cursor(Cursor::Pointer)
        .role("button")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, 0.0, k.brand)
        .unselectable()
        .on_press(press)
        .child(say(label, type_::BASE, k.text_default))
}

fn footer(ctx: &SidebarContext, k: &Theme) -> El {
    SidebarFooter::new(ctx).padding_x(11.0).child(SidebarTrigger::new(ctx).build(k)).build(k)
}

fn account_switcher(ctx: &SidebarContext, k: &Theme) -> El {
    let collapsed = !ctx.is_mobile() && ctx.is_collapsed();
    let motion = side_motion(ctx);
    let caret = el()
        .h(16.0)
        .shrink_by(0.0)
        .clip_rounded(0.0)
        .animated_changes()
        .animated_width(if collapsed { 0.0 } else { 16.0 }, motion)
        .child(glyph(&icons::CARET_UP_DOWN, 16.0, k.text_subtle));
    row()
        .w_full()
        .min_w(0.0)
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
        .child(glyph(&icons::CUBE_DUOTONE, 16.0, k.brand).shrink_by(0.0))
        .child(
            row()
                .min_w(0.0)
                .grow(1.0)
                .shrink()
                .items_center()
                .clip_rounded(0.0)
                .child(say("Company", weight(type_::SM, 500.0), k.text_default).nowrap().shrink()),
        )
        .child(caret)
}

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
            .content(sub(
                ctx,
                k,
                {
                    let mut rows = vec![inner, SidebarMenuSubButton::new(ctx, "Durable Objects").build(k)];
                    if containers {
                        rows.push(
                            SidebarMenuSubButton::new(ctx, "Containers")
                                .child(SidebarMenuBadge::new(ctx, "Beta").build(k))
                                .build(k),
                        );
                    }
                    rows
                },
            ))
            .on_toggle(move |s: &mut crate::State, open| on_compute(s, open))
            .build(k),
    )
}

fn full_demo(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    let st = &s.pages.sidebar.full;
    let surface = s.pages.sidebar.full_surface;
    let compute_open = s.pages.sidebar.full_compute;
    let workers_open = s.pages.sidebar.full_workers;
    let cfg = SidebarConfig::new().contained(true).peekable(true);
    let sb = Sidebar::new("full", st, |s: &mut crate::State| &mut page(s).full, cfg);
    let ctx = sb.context();
    let collapsed = !ctx.is_mobile() && ctx.is_collapsed();
    let search_motion = Curve::tween_proportional(ctx.animation(), SIDEBAR_EASE);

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
            vec![col().w_full().child(search).child(
                el()
                    .w_full()
                    .h(0.0)
                    .shrink_by(0.0)
                    .animated_changes()
                    .animated_height(if collapsed { 0.0 } else { 12.0 }, search_motion),
            )],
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
                    SidebarMenuButton::new(&ctx, "Home")
                        .icon(&icons::HOUSE)
                        .active(true)
                        .build(k),
                    SidebarMenuButton::new(&ctx, "Analytics & Logs")
                        .icon(&icons::CHART_BAR)
                        .build(k),
                    SidebarMenuButton::new(&ctx, "Domains")
                        .icon(&icons::GLOBE)
                        .on_press(|s: &mut crate::State| page(s).full_surface = Surface::Domain)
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
                            |s, open| page(s).full_compute = open,
                            |s, open| page(s).full_workers = open,
                            true,
                        ),
                        SidebarMenuButton::new(&ctx, "Storage")
                            .icon(&icons::DATABASE)
                            .build(k),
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
                        SidebarMenuButton::new(&ctx, "Security")
                            .icon(&icons::SHIELD_CHECK)
                            .build(k),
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
        .child(group(
            &ctx,
            k,
            vec![menu(
                &ctx,
                k,
                vec![SidebarMenuButton::new(&ctx, "Back")
                    .icon(&icons::ARROW_LEFT)
                    .on_press(|s: &mut crate::State| page(s).full_surface = Surface::Account)
                    .build(k)],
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
                        SidebarMenuButton::new(&ctx, "Overview")
                            .icon(&icons::GLOBE)
                            .active(true)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Security")
                            .icon(&icons::SHIELD_CHECK)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "SSL/TLS")
                            .icon(&icons::LOCK)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Analytics")
                            .icon(&icons::CHART_BAR)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Caching")
                            .icon(&icons::DATABASE)
                            .build(k),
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
        .header(SidebarHeader::new(&ctx).child(account_switcher(&ctx, k)).build(k))
        .body(views)
        .footer(footer(&ctx, k))
        .main(default_main(k))
        .build(k)
        .h_full();
    container(sidebar, k)
}

fn basic_demo(s: &crate::State, k: &'static Theme) -> El {
    let st = &s.pages.sidebar.basic;
    let compute_open = s.pages.sidebar.basic_compute;
    let workers_open = s.pages.sidebar.basic_workers;
    let cfg = SidebarConfig::new().contained(true);
    let sb = Sidebar::new("basic", st, |s: &mut crate::State| &mut page(s).basic, cfg);
    let ctx = sb.context();
    let sidebar = sb
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label_first(&ctx, k, "Overview"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Home")
                                    .icon(&icons::HOUSE)
                                    .active(true)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Analytics")
                                    .icon(&icons::CHART_BAR)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Domains")
                                    .icon(&icons::GLOBE)
                                    .build(k),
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
                                    |s, open| page(s).basic_compute = open,
                                    |s, open| page(s).basic_workers = open,
                                    false,
                                ),
                                SidebarMenuButton::new(&ctx, "Storage")
                                    .icon(&icons::DATABASE)
                                    .build(k),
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
}

fn toggle_demo(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    let st = &s.pages.sidebar.toggle;
    let expanded = matches!(st.status(), SidebarStatus::Expanded);
    let cfg = SidebarConfig::new().contained(true);
    let sb = Sidebar::new("toggle", st, |s: &mut crate::State| &mut page(s).toggle, cfg);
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
        if expanded { "Collapse" } else { "Expand" },
        TxHandler::new(|s: &mut crate::State, _| {
            let open = page(s).toggle.open();
            page(s).toggle.set_open(!open);
        }),
        k,
    );
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(content)
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![toggle, say("Click the button or the sidebar trigger to toggle", type_::BASE, k.text_subtle)],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
}

fn loading_demo(s: &crate::State, k: &'static Theme) -> El {
    let st = &s.pages.sidebar.loading;
    let loading = s.pages.sidebar.loading_on;
    let cfg = SidebarConfig::new().contained(true);
    let sb = Sidebar::new("loading", st, |s: &mut crate::State| &mut page(s).loading, cfg);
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
                        SidebarMenuButton::new(&ctx, "Home")
                            .icon(&icons::HOUSE)
                            .active(true)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Analytics")
                            .icon(&icons::CHART_BAR)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Compute")
                            .icon(&icons::CODE)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Storage")
                            .icon(&icons::DATABASE)
                            .build(k),
                    ],
                )],
            ))
            .build(k)
    };
    let toggle = action_button(
        if loading { "Show loaded nav" } else { "Show loading" },
        TxHandler::new(|s: &mut crate::State, _| {
            let next = !page(s).loading_on;
            page(s).loading_on = next;
        }),
        k,
    );
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(body)
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![toggle, say("Toggle to compare the loading state with the loaded nav", type_::BASE, k.text_subtle)],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
}

fn resizable_demo(s: &crate::State, k: &'static Theme) -> El {
    let st = &s.pages.sidebar.resizable;
    let cfg = SidebarConfig::new()
        .contained(true)
        .resizable(true)
        .min_width(180.0)
        .max_width(400.0);
    let sb = Sidebar::new("resizable", st, |s: &mut crate::State| &mut page(s).resizable, cfg);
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
                            SidebarMenuButton::new(&ctx, "Home")
                                .icon(&icons::HOUSE)
                                .active(true)
                                .build(k),
                            SidebarMenuButton::new(&ctx, "Analytics")
                                .icon(&icons::CHART_BAR)
                                .build(k),
                            SidebarMenuButton::new(&ctx, "Storage")
                                .icon(&icons::DATABASE)
                                .build(k),
                        ],
                    )],
                ))
                .build(k),
        )
        .footer(footer(&ctx, k))
        .resize_handle()
        .main(demo_main(
            vec![say("Drag the sidebar edge to resize", type_::BASE, k.text_subtle)],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
}

fn right_demo(s: &crate::State, k: &'static Theme) -> El {
    let st = &s.pages.sidebar.right;
    let cfg = SidebarConfig::new().contained(true).side(kumo_rune::SidebarSide::Right);
    let sb = Sidebar::new("right", st, |s: &mut crate::State| &mut page(s).right, cfg);
    let ctx = sb.context();
    let sidebar = sb
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label_first(&ctx, k, "Details"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Properties")
                                    .icon(&icons::GEAR)
                                    .active(true)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Metrics")
                                    .icon(&icons::CHART_BAR)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Alerts")
                                    .icon(&icons::BELL)
                                    .build(k),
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
}

fn peeking_demo(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    let st = &s.pages.sidebar.peeking;
    let status = st.status();
    let label = match status {
        SidebarStatus::Expanded => "Expanded",
        SidebarStatus::Collapsed => "Collapsed",
        SidebarStatus::Peeking => "Peeking",
    };
    let cfg = SidebarConfig::new().contained(true).peekable(true);
    let sb = Sidebar::new("peeking", st, |s: &mut crate::State| &mut page(s).peeking, cfg);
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
                say("Collapse, then hover the sidebar to peek", type_::BASE, k.text_subtle),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
}

fn auto_scroll_demo(s: &crate::State, k: &'static Theme) -> El {
    let st = &s.pages.sidebar.auto_scroll;
    let workers_open = s.pages.sidebar.auto_workers;
    let cfg = SidebarConfig::new().contained(true);
    let sb = Sidebar::new("auto-scroll", st, |s: &mut crate::State| &mut page(s).auto_scroll, cfg);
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
            .on_toggle(|s: &mut crate::State, open| page(s).auto_workers = open)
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
                        label_first(&ctx, k, "Overview"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Home")
                                    .icon(&icons::HOUSE)
                                    .active(true)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Analytics")
                                    .icon(&icons::CHART_BAR)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Domains")
                                    .icon(&icons::GLOBE)
                                    .build(k),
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
                                SidebarMenuButton::new(&ctx, "Storage")
                                    .icon(&icons::DATABASE)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Security")
                                    .icon(&icons::SHIELD_CHECK)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Zero Trust")
                                    .icon(&icons::LOCK)
                                    .build(k),
                                SidebarMenuButton::new(&ctx, "Settings")
                                    .icon(&icons::GEAR)
                                    .build(k),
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
            vec![say("Open Workers near the bottom of the list", type_::BASE, k.text_subtle)],
            k,
        ))
        .build(k)
        .h_full();
    container_h(sidebar, 420.0, k)
}

fn completion_demo(s: &crate::State, k: &'static Theme) -> El {
    let st = &s.pages.sidebar.completion;
    let open = s.pages.sidebar.completion_compute;
    let text = s.pages.sidebar.completion_text.clone();
    let cfg = SidebarConfig::new().contained(true);
    let sb = Sidebar::new("completion", st, |s: &mut crate::State| &mut page(s).completion, cfg)
        .on_open_complete(|s: &mut crate::State, open| {
            page(s).completion_text = format!("Sidebar {}.", if open { "opened" } else { "collapsed" });
        });
    let ctx = sb.context();
    let sidebar = sb
        .body(
            SidebarContent::new(&ctx)
                .child(group(
                    &ctx,
                    k,
                    vec![
                        label_first(&ctx, k, "Overview"),
                        menu(
                            &ctx,
                            k,
                            vec![
                                SidebarMenuButton::new(&ctx, "Home")
                                    .icon(&icons::HOUSE)
                                    .active(true)
                                    .build(k),
                                item(
                                    &ctx,
                                    k,
                                    SidebarMenuCollapsible::new(&s.ui, &ctx, "completion-compute", open)
                                        .trigger(
                                            SidebarMenuButton::new(&ctx, "Compute")
                                                .icon(&icons::CODE)
                                                .chevron(open),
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
                                            page(s).completion_compute = open
                                        })
                                        .on_open_complete(|s: &mut crate::State, open| {
                                            page(s).completion_text = format!(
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
            vec![
                say(text, type_::BASE, k.text_subtle).live_region(rune::LiveRegion::Polite),
                say(
                    "Toggle the sidebar or open Compute to see the completion callback.",
                    type_::BASE,
                    k.text_subtle,
                ),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
}

fn scroll_demo(s: &crate::State, k: &'static Theme) -> El {
    const NAMES: [&str; 26] = [
        "Home", "Analytics", "Domains", "SSL/TLS", "Firewall", "Caching", "Workers", "Pages", "R2", "KV", "D1",
        "AI Gateway", "Queues", "Zaraz", "Turnstile", "Load Balancing", "Zero Trust", "Access", "Gateway", "Tunnels",
        "Logs", "Notifications", "Members", "API tokens", "Billing", "Settings",
    ];
    let anchor = |label: &str| match label {
        "Home" => Some("home"),
        "Workers" => Some("workers"),
        "Zero Trust" => Some("zero-trust"),
        "Settings" => Some("settings"),
        _ => None,
    };
    let st = &s.pages.sidebar.scroll;
    let cfg = SidebarConfig::new().contained(true);
    let sb = Sidebar::new("scroll", st, |s: &mut crate::State| &mut page(s).scroll, cfg);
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
                page(s).scroll.scroll_to_item(target.clone());
            });
            action_button(format!("Scroll to {id}"), press, k)
        })
        .collect();
    let sidebar = sb
        .header(SidebarHeader::new(&ctx).child(brand(&ctx, k)).build(k))
        .body(SidebarContent::new(&ctx).child(group(&ctx, k, vec![menu(&ctx, k, rows)])).build(k))
        .footer(footer(&ctx, k))
        .main(demo_main(
            vec![
                say("Jump to any tagged item.", type_::BASE, k.text_subtle),
                row().flex_wrap().justify_center().gap(8.0).children(buttons),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
}

fn sliding_views_demo(s: &crate::State, k: &'static Theme) -> El {
    let st = &s.pages.sidebar.sliding;
    let surface = s.pages.sidebar.sliding_surface;
    let cfg = SidebarConfig::new().contained(true);
    let sb = Sidebar::new("sliding", st, |s: &mut crate::State| &mut page(s).sliding, cfg);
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
            let next = match page(s).sliding_surface {
                ZoneSurface::Account => ZoneSurface::Zone,
                ZoneSurface::Zone => ZoneSurface::Account,
            };
            page(s).sliding_surface = next;
        }))
        .child(glyph(&icons::ARROWS_LEFT_RIGHT, 16.0, k.brand).shrink_by(0.0))
        .child(
            say(header_label, weight(type_::SM, 600.0), k.text_strong)
                .grow(1.0)
                .truncate()
                .shrink(),
        );
    let account = SidebarContent::new(&ctx)
        .child(group(
            &ctx,
            k,
            vec![
                label_first(&ctx, k, "Account"),
                menu(
                    &ctx,
                    k,
                    vec![
                        SidebarMenuButton::new(&ctx, "Home")
                            .icon(&icons::HOUSE)
                            .active(true)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Members")
                            .icon(&icons::USER)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Analytics")
                            .icon(&icons::CHART_BAR)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Settings")
                            .icon(&icons::GEAR)
                            .build(k),
                    ],
                ),
            ],
        ))
        .build(k);
    let zone = SidebarContent::new(&ctx)
        .child(group(
            &ctx,
            k,
            vec![
                label_first(&ctx, k, "Zone"),
                menu(
                    &ctx,
                    k,
                    vec![
                        SidebarMenuButton::new(&ctx, "Overview")
                            .icon(&icons::GLOBE)
                            .active(true)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Security")
                            .icon(&icons::SHIELD_CHECK)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "SSL/TLS")
                            .icon(&icons::LOCK)
                            .build(k),
                        SidebarMenuButton::new(&ctx, "Caching")
                            .icon(&icons::DATABASE)
                            .build(k),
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
                say("Click the header button to slide between views", type_::BASE, k.text_subtle),
            ],
            k,
        ))
        .build(k)
        .h_full();
    container(sidebar, k)
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    vec![
        ("Full", full_demo(s, k, layer)),
        ("Basic", basic_demo(s, k)),
        ("Toggle & Collapsed State", toggle_demo(s, k, layer)),
        ("Loading", loading_demo(s, k)),
        ("Resizable", resizable_demo(s, k)),
        ("Right Side", right_demo(s, k)),
        ("Peeking", peeking_demo(s, k, layer)),
        ("Auto Scroll", auto_scroll_demo(s, k)),
        ("Transition Completion", completion_demo(s, k)),
        ("Scroll to Item", scroll_demo(s, k)),
        ("Sliding Views", sliding_views_demo(s, k)),
    ]
}
