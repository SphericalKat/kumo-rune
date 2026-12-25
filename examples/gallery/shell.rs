//! The documentation shell: the sidebar, the header and the theme switch around the gallery.

use std::f32::consts::FRAC_PI_2;

use kumo_rune::{
    Button, Dropdown, DropdownItem, Sidebar, SidebarCollapsible, SidebarConfig, SidebarContext, Text, Theme, icons,
    say, type_,
};
use rune::{Anim, Color, Cursor, Curve, Easing, El, GridTrack, Icon, ScrollSpec, TextStyle, col, el, icon, row};

use crate::State;
use crate::cells;
use crate::pages::{self, Demos};

/// The width where the sidebar becomes the phone drawer.
pub const LG: f32 = 1024.0;
/// The width where the page header pads like a desktop page.
pub const MD: f32 = 768.0;
/// The width where a component page leaves room for the table of contents.
pub const XL: f32 = 1280.0;
/// The width where the home grid has four columns.
pub const XXL: f32 = 1536.0;
/// The number of groups in [`pages::PAGES`].
pub const GROUPS: usize = 3;

const EASE: Easing = Easing::cubic(0.4, 0.0, 0.2, 1.0);

static KUMO_MENU: Icon = Icon::svg(
    "kumo_menu",
    r##"<svg viewBox="0 0 108 107" fill="none" xmlns="http://www.w3.org/2000/svg">
<defs><clipPath id="contentClip"><rect x="0" y="25" width="108" height="82"/></clipPath></defs>
<path d="M48.8398 2.75977H57.5998V52.9198H48.8398V2.75977Z" fill="currentColor"/>
<g clip-path="url(#contentClip)">
<path d="M13.7998 57.96H93.2398V65.04H13.7998V57.96Z" fill="currentColor"/>
<path d="M0 73.5601H107.28V80.7601H0V73.5601Z" fill="currentColor"/>
<path d="M33.0002 75.2402L43.5602 77.1602C41.0802 81.0802 38.3202 85.1202 35.2802 89.2802C32.3202 93.3602 29.5202 96.8802 26.8802 99.8402L19.2002 97.5602C20.8802 95.5602 22.5602 93.2402 24.2402 90.6002C26.0002 87.9602 27.6402 85.3202 29.1602 82.6802C30.6802 79.9602 31.9602 77.4802 33.0002 75.2402Z" fill="currentColor"/>
<path d="M6.6001 94.92C13.3201 94.76 21.2001 94.6 30.2401 94.44C39.3601 94.28 49.0401 94.08 59.2801 93.84C69.6001 93.52 79.8801 93.24 90.1201 93L89.7601 100.2C79.8401 100.52 69.8401 100.88 59.7601 101.28C49.6801 101.68 40.1601 102 31.2001 102.24C22.2401 102.48 14.3201 102.72 7.4401 102.96L6.6001 94.92Z" fill="currentColor"/>
<path d="M9.35986 0H97.7999V7.2H9.35986V0Z" fill="currentColor"/>
<path d="M17.1602 30.2402H42.6002V36.4802H17.1602V30.2402Z" fill="currentColor"/>
<path d="M14.6401 44.04H42.4801V50.28H14.6401V44.04Z" fill="currentColor"/>
<path d="M63.96 44.04H93V50.28H63.96V44.04Z" fill="currentColor"/>
<path d="M63.96 30.2402H89.76V36.4802H63.96V30.2402Z" fill="currentColor"/>
<path d="M2.75977 15.8398H104.64V41.7598H96.2398V22.9198H10.9198V41.7598H2.75977V15.8398Z" fill="currentColor"/>
<path d="M104.64 15.8398H2.75977V22.9198H10.9198H96.2398H104.64V15.8398Z" fill="currentColor"/>
<path d="M66.3599 84.6001L73.9199 80.6401C77.1999 82.6401 80.5999 84.9201 84.1199 87.4801C87.7199 90.0401 91.0799 92.6402 94.1999 95.2802C97.3199 97.8402 99.8799 100.2 101.88 102.36L93.8399 106.68C91.9999 104.52 89.5599 102.12 86.5199 99.4801C83.4799 96.9201 80.1999 94.3201 76.6799 91.6801C73.1599 89.0401 69.7199 86.6801 66.3599 84.6001Z" fill="currentColor"/>
</g>
<rect x="9.64014" y="0.120117" width="88" height="7" fill="currentColor"/>
<rect x="2.64014" y="16.1201" width="102" height="9" fill="currentColor"/>
<rect x="13.6401" y="58.1201" width="79" height="6" fill="currentColor"/>
<rect x="0.640137" y="74.1201" width="106" height="6" fill="currentColor"/>
</svg>"##,
);

fn weight(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}

fn title_style() -> TextStyle {
    TextStyle { size: 36.0, weight: 600.0, ..type_::BASE }.lh(40.0)
}

/// The sidebar width at a window width. The phone drawer is wider than the desktop panel.
pub fn sidebar_width(window_width: f32) -> f32 {
    if window_width > 0.0 && window_width < LG { 288.0 } else { 256.0 }
}

/// The groups of [`pages::PAGES`], each with the pages in it.
pub fn groups() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let mut out: Vec<(&'static str, Vec<(&'static str, &'static str)>)> = Vec::new();
    for (group, slug, title) in pages::PAGES {
        if let Some((_, items)) = out.iter_mut().find(|(name, _)| name == group) {
            items.push((slug, title));
        } else {
            out.push((group, vec![(slug, title)]));
        }
    }
    out
}

/// The index of the group that holds a page.
pub fn group_of(slug: &str) -> Option<usize> {
    groups().iter().position(|(_, items)| items.iter().any(|(page, _)| *page == slug))
}

fn title_of(slug: &str) -> &'static str {
    pages::PAGES.iter().find(|(_, page, _)| *page == slug).map(|(_, _, title)| *title).unwrap_or("")
}

fn active_id(s: &State) -> String {
    s.page.clone().unwrap_or_else(|| "home".to_owned())
}

fn glyph_caret(open: bool, k: &Theme) -> El {
    icon(&icons::CARET_DOWN, 12.0)
        .color(k.text_subtle)
        .a11y_hidden()
        .shrink_by(0.0)
        .animated_changes()
        .rotate(if open { 0.0 } else { -FRAC_PI_2 })
        .rotate_motion(Curve::tween(0.2, EASE))
}

fn theme_toggle(s: &State, k: &Theme, layer: &mut Vec<El>) -> El {
    let (icon_source, name) = match s.dark {
        Some(false) => (&icons::SUN, "light"),
        Some(true) => (&icons::MOON, "dark"),
        None => (&icons::DESKTOP, "system"),
    };
    let trigger =
        Button::icon_only(icon_source, format!("Select theme, current theme is {name}")).ghost().icon_size(20.0);
    let selected = s.dark;
    let options: [(&str, Option<bool>, &'static Icon); 3] =
        [("Light", Some(false), &icons::SUN), ("Dark", Some(true), &icons::MOON), ("System", None, &icons::DESKTOP)];
    let items = options.into_iter().map(|(label, value, glyph)| {
        DropdownItem::new(label).icon(glyph).radio(selected == value).on_press(move |s: &mut State| {
            s.dark = value;
            s.theme_open = false;
        })
    });
    Dropdown::new(&s.ui, "theme-toggle", "Theme", s.theme_open)
        .label("Theme")
        .radio_group(items)
        .on_open_change(|s: &mut State, open| s.theme_open = open)
        .build(trigger, k, layer)
}

fn sticky_title(s: &State, k: &Theme, desktop: bool) -> El {
    let title = s.page.as_deref().map(title_of).unwrap_or("");
    let show = s.scrolled && (!desktop || s.sidebar.open());
    row()
        .key("sticky-title")
        .items_center()
        .opacity(if show { 1.0 } else { 0.0 })
        .animated_changes()
        .opacity_motion(Curve::tween(0.2, EASE))
        .child(say(title, weight(type_::BASE, 500.0), k.text_default))
}

fn github_text(k: &Theme) -> El {
    say(concat!("kumo-rune v", env!("CARGO_PKG_VERSION")), type_::MONO, k.text_subtle)
}

fn docs_bar(s: &State, k: &Theme, layer: &mut Vec<El>) -> El {
    let w = s.window.get().0;
    let desktop = w >= LG;
    let bar = row()
        .key("shell-header")
        .w_full()
        .h(48.0)
        .shrink_by(0.0)
        .fill(k.canvas)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
        .border_layout();
    if desktop {
        let mut left = row()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .h_full()
            .items_center()
            .px(16.0)
            .border_sides([0.0, 1.0, 0.0, 0.0], k.hairline)
            .border_layout();
        if s.page.is_some() {
            left = left.justify_between().child(sticky_title(s, k, true)).child(github_text(k));
        } else {
            left = left.justify_end().child(github_text(k));
        }
        let right =
            row().w(48.0).shrink_by(0.0).h_full().items_center().justify_center().child(theme_toggle(s, k, layer));
        bar.child(left).child(right)
    } else {
        let pad = if w >= MD { 24.0 } else { 16.0 };
        bar.child(
            row()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h_full()
                .items_center()
                .justify_between()
                .px(pad)
                .child(sticky_title(s, k, false))
                .child(github_text(k)),
        )
    }
}

fn top_bar(s: &State, k: &Theme, layer: &mut Vec<El>) -> El {
    let w = s.window.get().0;
    let pad = if w >= MD { 24.0 } else { 12.0 };
    let menu = Button::icon_only(&KUMO_MENU, "Open menu")
        .ghost()
        .icon_size(20.0)
        .on_press(|s: &mut State| {
            s.sidebar.set_open_mobile(true);
            let id = active_id(s);
            s.sidebar.scroll_item_into_view(id);
        })
        .build(k);
    row()
        .key("top-bar")
        .w_full()
        .h(48.0)
        .shrink_by(0.0)
        .items_center()
        .justify_between()
        .px(pad)
        .fill(k.canvas)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
        .border_layout()
        .child(menu)
        .child(say("Kumo", weight(type_::BASE, 500.0), k.text_default))
        .child(theme_toggle(s, k, layer))
}

fn nav_link(slug: &'static str, title: &'static str, indented: bool, active: bool, k: &Theme) -> El {
    let ink = if active { k.text_default } else { k.text_subtle };
    let style = if active { weight(type_::SM, 500.0) } else { type_::SM };
    row()
        .key(format!("nav-item-{slug}"))
        .w_full()
        .items_center()
        .py(8.0)
        .pl(if indented { 16.0 } else { 8.0 })
        .pr(8.0)
        .my(0.8)
        .radius(8.0)
        .fill(if active { k.tint } else { Color::TRANSPARENT })
        .hover_fill(k.tint)
        .hover_group()
        .cursor(Cursor::Pointer)
        .role("link")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, k.brand)
        .on_press(move |s: &mut State| crate::goto(s, Some(slug.to_owned())))
        .child(say(title, style, ink).grow(1.0).nowrap().truncate().group_color(k.text_default))
}

fn group_button(index: usize, label: &'static str, open: bool, k: &Theme) -> El {
    row()
        .w_full()
        .items_center()
        .justify_between()
        .px(8.0)
        .py(8.0)
        .radius(8.0)
        .fill(Color::TRANSPARENT)
        .hover_fill(k.tint)
        .cursor(Cursor::Pointer)
        .role("button")
        .expanded(open)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, k.brand)
        .unselectable()
        .on_press(move |s: &mut State| s.groups[index] = !s.groups[index])
        .child(say(label, weight(type_::SM, 500.0), k.text_default).grow(1.0))
        .child(glyph_caret(open, k))
}

fn group_panel(index: usize, open: bool, rows: Vec<El>, _k: &Theme) -> El {
    let curve = Curve::tween_proportional(0.3, EASE);
    let list = col().w_full().gap(1.0).children(rows).frame_motion(Anim::INSTANT);
    let mut panel = col()
        .key(format!("nav-group-{index}"))
        .w_full()
        .min_w(0.0)
        .mt(4.0)
        .animated_changes()
        .animated_height_auto(open, curve)
        .opacity(if open { 1.0 } else { 0.0 })
        .opacity_motion(curve)
        .child(list);
    if !open {
        panel = panel.inert().a11y_hidden();
    }
    panel
}

fn nav_body(s: &State, k: &Theme) -> El {
    let active = s.page.as_deref();
    let mut content = col()
        .w_full()
        .child(col().w_full().gap(1.0).child(nav_link("home", "Home", false, active.is_none(), k)))
        .child(el().w_full().h(1.0).my(16.0).fill(k.hairline));
    let all = groups();
    let last = all.len().saturating_sub(1);
    for (index, (label, items)) in all.into_iter().enumerate() {
        let open = s.groups.get(index).copied().unwrap_or(true);
        let rows: Vec<El> =
            items.into_iter().map(|(slug, title)| nav_link(slug, title, true, active == Some(slug), k)).collect();
        let section =
            col().w_full().child(group_button(index, label, open, k)).child(group_panel(index, open, rows, k));
        content = content.child(if index != last { section.mb(16.0) } else { section });
    }
    col()
        .key("nav-viewport")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .px(12.0)
        .py(16.0)
        .fill(k.canvas)
        .scroll(ScrollSpec::default())
        .child(content)
}

fn nav_header(ctx: &SidebarContext, k: &Theme) -> El {
    if ctx.is_mobile() {
        let close = Button::icon_only(&icons::X, "Close menu")
            .ghost()
            .icon_size(20.0)
            .on_press(|s: &mut State| s.sidebar.set_open_mobile(false))
            .build(k);
        row()
            .key("nav-head")
            .w_full()
            .h(48.0)
            .shrink_by(0.0)
            .items_center()
            .justify_between()
            .px(12.0)
            .fill(k.canvas)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
            .border_layout()
            .child(say("Kumo", weight(type_::BASE, 500.0), k.text_default))
            .child(close)
    } else {
        el().key("nav-head")
            .w_full()
            .h(48.0)
            .shrink_by(0.0)
            .fill(k.canvas)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
            .border_layout()
    }
}

fn brand(s: &State, k: &Theme) -> El {
    let mut mark =
        row().absolute(60.0, 0.0).h(48.0).w_fit().items_center().gap(8.0).unselectable().paint_order(60).child(say(
            "Kumo",
            weight(type_::BASE, 500.0),
            k.text_default,
        ));
    if s.page.is_some() && s.scrolled && !s.sidebar.open() {
        let title = s.page.as_deref().map(title_of).unwrap_or("");
        mark = mark.child(say("/", type_::BASE, k.text_subtle)).child(say(
            title,
            weight(type_::BASE, 600.0),
            k.text_default,
        ));
    }
    mark
}

fn rail(_s: &State, k: &Theme) -> El {
    let toggle = Button::icon_only(&KUMO_MENU, "Toggle sidebar")
        .ghost()
        .icon_size(20.0)
        .on_press(|s: &mut State| {
            let open = s.sidebar.open();
            s.sidebar.set_open(!open);
        })
        .build(k);
    col()
        .w(48.0)
        .h_full()
        .shrink_by(0.0)
        .fill(k.canvas)
        .border_sides([0.0, 1.0, 0.0, 0.0], k.hairline)
        .border_layout()
        .paint_order(50)
        .child(
            row()
                .w_full()
                .h(48.0)
                .shrink_by(0.0)
                .items_center()
                .justify_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
                .border_layout()
                .child(toggle),
        )
}

fn frame(s: &State, k: &Theme, _layer: &mut Vec<El>, main: El) -> El {
    let w = s.window.get().0;
    let desktop = w >= LG;
    let cfg = SidebarConfig::new()
        .collapsible(SidebarCollapsible::Offcanvas)
        .resizable(true)
        .viewport_width(w)
        .mobile_breakpoint(LG)
        .animation_ms(300.0);
    let sb = Sidebar::new("nav", &s.sidebar, |s: &mut State| &mut s.sidebar, cfg);
    let ctx = sb.context();
    let header = nav_header(&ctx, k);
    let body = nav_body(s, k);
    let chrome = Theme { base: k.canvas, line: k.hairline, recessed: Color::TRANSPARENT, ..*k };
    let built = sb.header(header).body(body).main(main.instant_changes()).build(&chrome).animated_changes();
    if desktop {
        row()
            .w_full()
            .h_full()
            .fill(k.canvas)
            .child(rail(s, k))
            .child(col().grow(1.0).shrink().min_w(0.0).h_full().child(built))
            .child(brand(s, k))
    } else {
        built
    }
}

fn main_column(s: &State, k: &Theme, layer: &mut Vec<El>, scroll: El) -> El {
    let w = s.window.get().0;
    let mut main = col().key("shell-main").grow(1.0).shrink().min_w(0.0).h_full().min_h(0.0).fill(k.canvas);
    if w >= LG {
        main = main.child(docs_bar(s, k, layer));
    } else {
        main = main.child(top_bar(s, k, layer));
        if s.page.is_some() {
            main = main.child(docs_bar(s, k, layer));
        }
    }
    main.child(scroll)
}

fn page_header_height(w: f32) -> f32 {
    if w >= LG { 48.0 + 40.0 + 48.0 + 1.0 } else { 24.0 + 40.0 + 24.0 + 1.0 }
}

fn page_header(title: &str, k: &Theme, w: f32) -> El {
    let desktop = w >= LG;
    let (top, bottom, left, right) = if desktop {
        (48.0, 48.0, 48.0, 48.0)
    } else if w >= MD {
        (24.0, 24.0, 24.0, 24.0)
    } else {
        (24.0, 24.0, 16.0, 16.0)
    };
    let inner = col().w_full().max_w(1152.0).pt(top).pb(bottom).pl(left).pr(right).child(say(
        title,
        title_style(),
        k.text_default,
    ));
    let region: El = if desktop {
        row()
            .w_full()
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .items_center()
                    .border_sides([0.0, 1.0, 0.0, 0.0], k.hairline)
                    .border_layout()
                    .child(inner),
            )
            .child(el().w(48.0).shrink_by(0.0))
    } else {
        row().w_full().justify_center().child(inner)
    };
    col().w_full().border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout().child(region)
}

fn demo_column(demos: Demos, demo_width: Option<f32>, k: &Theme) -> El {
    let mut list = col().w_full().gap(32.0);
    if let Some(width) = demo_width {
        list = list.max_w(width);
    }
    for (name, demo) in demos {
        let title = rune::text(name).font(TextStyle { weight: 500.0, ..type_::BASE }).color(k.text_subtle);
        let stage = el().w_full().min_h(120.0).padding(24.0).center().child(demo);
        list = list.child(
            col().w_full().gap(8.0).child(title).child(stage.radius(8.0).border(1.0, k.hairline).border_layout()),
        );
    }
    list
}

fn page_body(demos: Demos, k: &Theme, w: f32, sidebar_open: bool) -> El {
    let desktop = w >= LG;
    let (top, bottom, left, right) = if desktop {
        (48.0, 112.0, 48.0, 40.0)
    } else if w >= MD {
        (24.0, 24.0, 24.0, 24.0)
    } else {
        (24.0, 24.0, 16.0, 16.0)
    };
    let demo_width = if w >= XL {
        let main_w = w - 48.0 - if sidebar_open { 256.0 } else { 0.0 };
        let region_w = main_w - 48.0;
        let content_w = (region_w - 1.0).min(1152.0);
        let inner_w = content_w - left - right;
        Some(((inner_w - 80.0) * 0.75).max(0.0))
    } else {
        None
    };
    let inner =
        col().w_full().max_w(1152.0).pt(top).pb(bottom).pl(left).pr(right).child(demo_column(demos, demo_width, k));
    if desktop {
        row()
            .w_full()
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .items_center()
                    .border_sides([0.0, 1.0, 0.0, 0.0], k.hairline)
                    .border_layout()
                    .child(inner),
            )
            .child(el().w(48.0).shrink_by(0.0))
    } else {
        row().w_full().justify_center().child(inner)
    }
}

/// A component page inside the shell.
pub fn page(s: &State, slug: &str, demos: Demos, k: &Theme, layer: &mut Vec<El>) -> El {
    let w = s.window.get().0;
    let threshold = page_header_height(w);
    let scroll = col()
        .key(format!("gallery-scroll-{slug}"))
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .fill(k.canvas)
        .scroll(ScrollSpec::default())
        .on_scroll_offset_state(move |s: &mut State, pos, tx| {
            let show = pos.offset[1] > threshold;
            if s.scrolled != show {
                s.scrolled = show;
            } else {
                tx.live_only();
            }
        })
        .child(page_header(title_of(slug), k, w))
        .child(page_body(demos, k, w, s.sidebar.open()));
    let main = main_column(s, k, layer, scroll);
    frame(s, k, layer, main)
}

fn home_cells(s: &State, k: &'static Theme, layer: &mut Vec<El>, side: f32) -> Vec<El> {
    cells::all(s, k, layer)
        .into_iter()
        .map(|(name, body)| {
            let slug = crate::slug(name);
            let title = row()
                .absolute(16.0, 16.0)
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .role("link")
                .label(name)
                .focusable(true)
                .press_on_return()
                .on_press(move |s: &mut State| crate::goto(s, Some(slug.clone())))
                .child(Text::new(name).bold().secondary().build(k).a11y_hidden().group_color(k.text_default));
            el().w_full()
                .h(side)
                .fill(k.canvas)
                .child(title)
                .child(el().w_full().h_full().padding(32.0).center().child(body))
        })
        .collect()
}

fn home_scroll(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    let w = s.window.get().0;
    let desktop = w >= LG;
    let columns = if w >= XXL {
        4
    } else if w >= XL {
        3
    } else if w >= MD {
        2
    } else {
        1
    };
    let main_w = if desktop { w - 48.0 - if s.sidebar.open() { 256.0 } else { 0.0 } } else { w };
    let grid_w = if desktop { main_w - 49.0 } else { w };
    let side = (((grid_w - (columns as f32 - 1.0)) / columns as f32) * 64.0).round() / 64.0;
    let grid = el()
        .w_full()
        .grid_columns(&vec![GridTrack::fixed(side); columns])
        .gap(1.0)
        .fill(k.hairline)
        .children(home_cells(s, k, layer, side));
    let content: El = if desktop {
        row()
            .w_full()
            .child(col().grow(1.0).shrink().min_w(0.0).fill(k.canvas).child(grid))
            .child(el().w(1.0).shrink_by(0.0).self_stretch().fill(k.hairline))
            .child(el().w(48.0).shrink_by(0.0))
    } else {
        grid
    };
    col()
        .key("gallery-scroll-home")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .fill(k.canvas)
        .scroll(ScrollSpec::default())
        .child(content)
}

/// The home grid inside the shell.
pub fn home(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> El {
    let scroll = home_scroll(s, k, layer);
    let main = main_column(s, k, layer, scroll);
    frame(s, k, layer, main)
}
