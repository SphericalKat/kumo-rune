//! The documentation shell: the sidebar, the header and the theme switch around the gallery.

use std::f32::consts::FRAC_PI_2;

use kumo_rune::{Button, Code, CodeLang, Dropdown, DropdownItem, Text, Theme, ThemeFamily, icons, type_};
use rune::{
    Anim, Color, Cursor, Curve, Easing, El, GridTrack, Icon, ScrollSpec, TextStyle, Tx, TxHandler, col, el, icon, row,
};

use crate::State;
use crate::cells;
use crate::pages::{self, Demos};
use crate::search;
use crate::source;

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
const EASE_OUT: Easing = Easing::cubic(0.0, 0.0, 0.2, 1.0);
/// CSS `transition-colors` in Kumo.
pub const COLORS: Anim = Curve::tween_proportional(0.1, EASE);
/// Shared press-down / press-up curves for gallery chrome controls.
pub const PRESS_DOWN: Anim = Curve::tween_proportional(0.06, EASE_OUT);
pub const PRESS_UP: Anim = Curve::tween_proportional(0.14, EASE_OUT);
const SLIDE: f32 = 0.3;
/// A link's height and margin. A browser cuts both to 64ths of a pixel.
const LINK: f32 = 34.5625;
const LINK_MARGIN: f32 = 0.796875;
const PANEL: f32 = 256.0;
const DRAWER: f32 = 288.0;

/// A picture for the button under the menu icon, which draws itself.
static NO_ICON: Icon = Icon::svg("kumo_no_icon", r#"<svg viewBox="0 0 20 20"></svg>"#);

fn weight(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}

/// The letter spacing that Kumo's site sets on its page. The library itself has none.
fn site_style(style: TextStyle) -> TextStyle {
    if style.tracking == 0.0 && style.family != type_::MONO.family { style.tracking(-0.16) } else { style }
}

/// Gives every text in `e` the site's letter spacing. Kumo's popups take it, because they sit outside the demos.
pub fn site_spacing(mut e: El) -> El {
    site_spacing_in_place(&mut e);
    e
}

fn site_spacing_in_place(e: &mut El) {
    if let Some(style) = e.text.as_ref().map(|t| t.style) {
        let moved = std::mem::replace(e, el());
        *e = moved.font(site_style(style));
    }
    for child in &mut e.children {
        site_spacing_in_place(child);
    }
}

/// A text of the page frame.
pub fn say(words: &str, style: TextStyle, color: Color) -> El {
    kumo_rune::say(words, site_style(style), color)
}

fn title_style() -> TextStyle {
    TextStyle { size: 36.0, weight: 600.0, ..type_::BASE }.lh(40.0)
}

/// The groups of [`pages::PAGES`], each with the pages in it.
pub fn groups() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let mut out: Vec<(&'static str, Vec<(&'static str, &'static str)>)> = Vec::new();
    for (group, slug, title) in pages::PAGES {
        if group.is_empty() {
            continue;
        }
        if let Some((_, items)) = out.iter_mut().find(|(name, _)| name == group) {
            items.push((slug, title));
        } else {
            out.push((group, vec![(slug, title)]));
        }
    }
    out
}

fn title_of(slug: &str) -> &'static str {
    pages::PAGES.iter().find(|(_, page, _)| *page == slug).map(|(_, _, title)| *title).unwrap_or("")
}

fn glyph_caret(open: bool, k: &Theme) -> El {
    icon(&icons::CARET_DOWN, 12.0)
        .color(k.text_subtle)
        .a11y_hidden()
        .shrink_by(0.0)
        .animated_changes()
        .rotate(if open { 0.0 } else { -FRAC_PI_2 })
        .rotate_motion(Curve::tween_proportional(0.2, EASE))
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
    let mode_items = options.into_iter().map(|(label, value, glyph)| {
        DropdownItem::new(label).icon(glyph).radio(selected == value).on_press(move |s: &mut State| {
            s.dark = value;
            s.theme_open = false;
        })
    });
    let family_items = ThemeFamily::all().iter().copied().map(|fam| {
        DropdownItem::new(fam.name()).radio(s.family == fam).on_press(move |s: &mut State| {
            s.family = fam;
            s.theme_open = false;
        })
    });
    Dropdown::new(&s.ui, "theme-toggle", "Theme", s.theme_open)
        .label("Mode")
        .radio_group(mode_items)
        .separator()
        .label("Color Scheme")
        .radio_group(family_items)
        .on_open_change(|s: &mut State, open| s.theme_open = open)
        .build(trigger, k, layer)
}

fn sticky_title(s: &State, k: &Theme, desktop: bool) -> El {
    let title = s.page.as_deref().map(title_of).unwrap_or("");
    let show = s.scrolled && (!desktop || s.panel);
    row()
        .key("sticky-title")
        .items_center()
        .opacity(if show { 1.0 } else { 0.0 })
        .animated_changes()
        .opacity_motion(Curve::tween_proportional(0.2, EASE))
        .child(say(title, weight(type_::BASE, 500.0), k.text_default))
}

/// The package name and its version. It opens the repository.
fn repository(k: &Theme) -> El {
    row()
        .items_center()
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .press_color(k.text_default.alpha(0.65))
        .press_motion(PRESS_DOWN, PRESS_UP)
        .href(env!("CARGO_PKG_REPOSITORY"))
        .child(say("kumo-rune", type_::MONO, k.text_subtle).group_color(k.text_default).group_motion(COLORS, COLORS))
        .child(
            row().ml(11.8).px(6.0).py(2.0).radius(4.0).fill(k.control).child(
                say(
                    concat!("v", env!("CARGO_PKG_VERSION")),
                    TextStyle { size: 12.0, ..type_::MONO }.lh(16.0),
                    k.text_subtle,
                )
                .group_color(k.text_default)
                .group_motion(COLORS, COLORS),
            ),
        )
}

/// A ghost button that holds the animated menu icon.
fn menu_button(s: &State, label: &str, press: TxHandler, k: &Theme) -> El {
    Button::icon_only(&NO_ICON, label)
        .ghost()
        .icon_size(20.0)
        .on_press(press)
        .build(k)
        .child(s.menu_icon.build(k.text_default).absolute(8.0, 8.1))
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
            left = left.justify_between().child(sticky_title(s, k, true)).child(repository(k));
        } else {
            left = left.justify_end().child(repository(k));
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
                .child(repository(k)),
        )
    }
}

fn top_bar(s: &State, k: &Theme, layer: &mut Vec<El>) -> El {
    let w = s.window.get().0;
    let pad = if w >= MD { 24.0 } else { 12.0 };
    let menu = menu_button(s, "Open menu", TxHandler::new(|s: &mut State, _| s.drawer = true), k);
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

/// A sidebar link. `target` is the page slug; `None` is the home grid.
fn nav_link(
    key: &'static str,
    target: Option<&'static str>,
    title: &'static str,
    indented: bool,
    active: bool,
    k: &Theme,
) -> El {
    let ink = if active { k.text_default } else { k.text_subtle };
    let style = if active { weight(type_::SM, 500.0) } else { type_::SM };
    row()
        .key(format!("nav-item-{key}"))
        .w_full()
        .items_center()
        .py(8.0)
        .pl(if indented { 16.0 } else { 8.0 })
        .pr(8.0)
        .my(LINK_MARGIN)
        .h(LINK)
        .radius(8.0)
        .fill(if active { k.tint } else { Color::TRANSPARENT })
        .hover_fill(k.tint)
        .hover_group_pointer()
        .hover_motion(COLORS, COLORS)
        .press_fill(k.interact)
        .press_motion(PRESS_DOWN, PRESS_UP)
        .cursor(Cursor::Pointer)
        .role("link")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, k.brand)
        .on_press(move |s: &mut State, tx: &mut Tx| match target {
            Some(slug) => crate::goto(s, Some(slug.to_owned())),
            None => crate::go_home(s, tx),
        })
        .child(
            say(title, style, ink)
                .grow(1.0)
                .nowrap()
                .truncate()
                .group_color(k.text_default)
                .group_motion(COLORS, COLORS),
        )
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
        .hover_motion(COLORS, COLORS)
        .press_fill(k.interact)
        .press_motion(PRESS_DOWN, PRESS_UP)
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

/// The links of a group. As in Kumo, their `max-height` moves, so a short list starts to close late.
fn group_panel(index: usize, open: bool, rows: Vec<El>) -> El {
    let curve = Curve::tween_proportional(0.3, EASE);
    let count = rows.len() as f32;
    let height = count * (LINK + 2.0 * LINK_MARGIN) + count - 1.0;
    let limit = if index == 0 { 2000.0 } else { 500.0 };
    let list = col().w_full().h(height).shrink_by(0.0).gap(1.0).children(rows);
    // A parent gives an animated height its full space, also past `max_h`, so the limit sits on a box around it.
    let sliding = col()
        .w_full()
        .min_w(0.0)
        .shrink_by(0.0)
        .clip_y()
        .animated_changes()
        .animated_height(if open { limit } else { 0.0 }, curve)
        .frame_motion(Anim::INSTANT)
        .child(list.frame_motion(Anim::INSTANT));
    let panel = col()
        .key(format!("nav-group-{index}"))
        .w_full()
        .min_w(0.0)
        .mt(4.0)
        .max_h(height)
        .clip_y()
        .frame_motion(Anim::INSTANT)
        .opacity(if open { 1.0 } else { 0.0 })
        .opacity_motion(curve)
        .child(sliding);
    if open { panel } else { panel.inert().a11y_hidden() }
}

fn nav_body(s: &State, k: &Theme) -> El {
    let active = s.page.as_deref();
    let top_links = pages::PAGES
        .iter()
        .filter(|(group, ..)| group.is_empty())
        .map(|(_, slug, title)| nav_link(slug, Some(slug), title, false, active == Some(*slug), k));
    let mut content = col()
        .w_full()
        .child(search::button(k))
        .child(
            col()
                .w_full()
                .gap(1.0)
                .child(nav_link("home", None, "Home", false, active.is_none(), k))
                .children(top_links),
        )
        .child(el().w_full().h(1.0).my(16.0).fill(k.hairline));
    let all = groups();
    let last = all.len().saturating_sub(1);
    for (index, (label, items)) in all.into_iter().enumerate() {
        let open = s.groups.get(index).copied().unwrap_or(true);
        let rows: Vec<El> = items
            .into_iter()
            .map(|(slug, title)| nav_link(slug, Some(slug), title, true, active == Some(slug), k))
            .collect();
        let section = col().w_full().child(group_button(index, label, open, k)).child(group_panel(index, open, rows));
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

/// The bar above the links: the name and a close button in the drawer, empty in the panel.
fn nav_header(desktop: bool, k: &Theme) -> El {
    let bar = row()
        .key("nav-head")
        .w_full()
        .h(48.0)
        .shrink_by(0.0)
        .items_center()
        .justify_between()
        .px(12.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
        .border_layout();
    if desktop {
        return bar;
    }
    let close = Button::icon_only(&icons::X, "Close menu")
        .ghost()
        .icon_size(20.0)
        .on_press(|s: &mut State| s.drawer = false)
        .build(k);
    bar.child(say("Kumo", weight(type_::BASE, 500.0), k.text_default)).child(close)
}

fn brand(s: &State, k: &Theme) -> El {
    let mut mark =
        row().absolute(60.0, 0.0).h(48.0).w_fit().items_center().gap(8.0).unselectable().paint_order(60).child(say(
            "Kumo",
            weight(type_::BASE, 500.0),
            k.text_default,
        ));
    if s.page.is_some() && s.scrolled && !s.panel {
        let title = s.page.as_deref().map(title_of).unwrap_or("");
        mark = mark.child(say("/", type_::BASE, k.text_subtle)).child(say(
            title,
            weight(type_::BASE, 600.0),
            k.text_default,
        ));
    }
    mark
}

fn rail(s: &State, k: &Theme) -> El {
    let toggle = menu_button(s, "Toggle sidebar", TxHandler::new(|s: &mut State, _| s.panel = !s.panel), k);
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

/// The links in a surface that slides in from the left: the panel beside the rail, or the drawer over the page.
fn sliding(s: &State, k: &Theme, desktop: bool) -> El {
    let (left, width, open, ease) =
        if desktop { (48.0, PANEL, s.panel, EASE_OUT) } else { (0.0, DRAWER, s.drawer, EASE) };
    let aside = col()
        .key(if desktop { "nav-panel" } else { "nav-drawer" })
        .role("navigation")
        .label("Navigation")
        .pin(Some(left), Some(0.0), None, Some(0.0))
        .w(width)
        .fill(k.canvas)
        .paint_order(if desktop { 40 } else { 50 })
        .animated_changes()
        .frame_motion(Anim::INSTANT)
        .offset(if open { 0.0 } else { -width }, 0.0)
        .offset_motion(Curve::tween_proportional(SLIDE, ease));
    // Kumo's panel loses its border as soon as it starts to close.
    let edge = if desktop && !open { 0.0 } else { 1.0 };
    let aside = aside
        .border_sides([0.0, edge, 0.0, 0.0], k.hairline)
        .border_layout()
        .child(nav_header(desktop, k).instant_changes())
        .child(nav_body(s, k));
    if open { aside } else { aside.inert().a11y_hidden() }
}

fn frame(s: &State, k: &Theme, main: El) -> El {
    let root = row().w_full().h_full().fill(k.canvas);
    if s.window.get().0 < LG {
        return root.child(main).child(sliding(s, k, false));
    }
    // The page makes room on another curve than the panel slides on.
    let room = el()
        .key("nav-room")
        .h_full()
        .shrink_by(0.0)
        .animated_changes()
        .animated_width(if s.panel { 48.0 + PANEL } else { 48.0 }, Curve::tween_proportional(SLIDE, EASE))
        .frame_motion(Anim::INSTANT);
    root.child(room)
        .child(main)
        .child(sliding(s, k, true))
        .child(rail(s, k).pin(Some(0.0), Some(0.0), None, Some(0.0)))
        .child(brand(s, k))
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

fn demo_column(s: &State, slug: &str, demos: Demos, k: &Theme) -> El {
    let code = source::of(slug);
    let mut list = col().w_full().gap(32.0);
    let names = source::names(demos.iter().map(|demo| demo.0));
    for ((title, demo), name) in demos.into_iter().zip(names) {
        let title = rune::text(title).font(site_style(TextStyle { weight: 500.0, ..type_::BASE })).color(k.text_subtle);
        let mut stage =
            el().w_full().min_h(120.0).padding(24.0).center().child(demo).radius(8.0).border(1.0, k.hairline);
        let code = code.get(name.as_str()).map(|code| demo_code(s, &format!("code-{slug}-{name}"), code, k));
        if code.is_some() {
            stage = stage.corners([8.0, 8.0, 0.0, 0.0]);
        }
        let framed = col().w_full().child(stage.border_layout()).children(code);
        list = list.child(col().w_full().gap(8.0).child(title).child(framed));
    }
    list
}

/// The code under a demo's box, in one block or more. The box draws the line above them.
fn demo_code(s: &State, key: &str, snippet: &source::Snippet, k: &Theme) -> El {
    let last = snippet.len() - 1;
    let blocks = snippet.iter().enumerate().map(|(i, code)| {
        let key = format!("{key}-{i}");
        let mut block =
            Code::new(code.as_str()).lang(CodeLang::Rust).show_copy_button(true).copies(&s.ui, key).build(k);
        // A finger cannot hover, so the button always shows where the window is narrow.
        if s.window.get().0 < LG
            && let Some(mut copy) = block.children.pop()
        {
            always_show_group_opacity(&mut copy);
            block = block.child(copy);
        }
        let round = if i == last { 8.0 } else { 0.0 };
        block.corners([0.0, 0.0, round, round]).border_sides([0.0, 1.0, 1.0, 1.0], k.hairline).border_layout()
    });
    col().w_full().children(blocks)
}

fn always_show_group_opacity(e: &mut El) {
    if e.vis.cold.get().is_some_and(|c| c.group_opacity.is_some()) {
        e.vis.cold_mut().group_opacity = Some([1.0, 1.0]);
    }
    for child in &mut e.children {
        always_show_group_opacity(child);
    }
}

fn page_body(s: &State, slug: &str, demos: Demos, k: &Theme) -> El {
    let w = s.window.get().0;
    let desktop = w >= LG;
    let (top, bottom, left, right) = if desktop {
        (48.0, 112.0, 48.0, 40.0)
    } else if w >= MD {
        (24.0, 24.0, 24.0, 24.0)
    } else {
        (24.0, 24.0, 16.0, 16.0)
    };
    let list = demo_column(s, slug, demos, k);
    // Three quarters for the demos, one for the table of contents Kumo shows there.
    let list = if w >= XL {
        let track = |share| GridTrack::minmax(GridTrack::fixed(0.0), GridTrack::fr(share));
        el().w_full().grid_columns(&[track(3.0), track(1.0)]).gap(80.0).child(list).child(el())
    } else {
        list
    };
    let inner = col().w_full().max_w(1152.0).pt(top).pb(bottom).pl(left).pr(right).child(list);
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
        .child(page_body(s, slug, demos, k));
    let main = main_column(s, k, layer, scroll);
    frame(s, k, main)
}

/// The colour of the browser's own focus ring.
fn browser_focus(k: &Theme) -> Color {
    k.focus_outline
}

fn home_cells(s: &State, k: &'static Theme, layer: &mut Vec<El>) -> Vec<El> {
    cells::all(s, k, layer)
        .into_iter()
        .map(|(name, body)| {
            let slug = crate::slug(name);
            let cell_key = format!("gallery-cell-{slug}");
            let title = row()
                .absolute(16.0, 16.0)
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .role("link")
                .label(name)
                .focusable(true)
                .press_on_return()
                .focus_ring(2.0, 0.0, browser_focus(k))
                .focus_ring_radius(3.5)
                .press_color(k.text_default.alpha(0.65))
                .press_motion(PRESS_DOWN, PRESS_UP)
                .on_press(move |s: &mut State| crate::goto(s, Some(slug.clone())))
                .child(
                    site_spacing(Text::new(name).bold().secondary().build(k)).a11y_hidden().group_color(k.text_default),
                );
            el().key(cell_key)
                .w_full()
                .aspect_ratio(1.0)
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
    let grid = el()
        .key("gallery-home-grid")
        .w_full()
        // Equal columns, also when a cell cannot get that narrow.
        .grid_columns(&vec![GridTrack::minmax(GridTrack::fixed(0.0), GridTrack::fr(1.0)); columns])
        .gap(1.0)
        .fill(k.hairline)
        .children(home_cells(s, k, layer));
    let content: El = if desktop {
        row()
            .key("gallery-home-desktop")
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
    frame(s, k, main)
}
