use kumo_rune::{Size, TableOfContents, TableOfContentsActive, Text, Theme, icons, type_};
use rune::{Easing, El, ScrollSpec, TextStyle, Tx, col, el, row};

use super::Demos;

fn weight(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}

pub struct State {
    interactive: usize,
    spy: TableOfContentsActive,
    helper0: TableOfContentsActive,
    helper64: TableOfContentsActive,
    clicked: Option<&'static str>,
}

impl Default for State {
    fn default() -> State {
        let helper = || TableOfContentsActive::new(HELPER_IDS);
        State {
            interactive: 0,
            spy: TableOfContentsActive::new(SPY).root(SPY_VIEW),
            helper0: helper().root(HELPER_VIEW0),
            helper64: helper().offset(64.0).root(HELPER_VIEW64),
            clicked: None,
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.table_of_contents
}

fn idle(_: &mut crate::State) {}

const HEADINGS: [&str; 5] = ["Introduction", "Installation", "Usage", "API Reference", "Examples"];
const SPY: [&str; 4] = ["Overview", "Installation", "Usage", "API"];
const SECTION: f32 = 161.94;

const SPY_VIEW: &str = "toc-scrollspy-scroll";
const HELPER_IDS: [&str; 4] = ["a", "b", "last", "missing"];
const HELPER_VIEW0: &str = "toc-helper-0-scroll";
const HELPER_VIEW64: &str = "toc-helper-64-scroll";

/// Scrolls the Scrollspy demo as CSS `scroll-behavior: smooth` does in Chrome, for `sqrt(distance) / 60` seconds.
fn smooth_scroll(to: f32, tx: &mut Tx) {
    smooth_scroll_in(SPY_VIEW.to_owned(), to, tx);
}

fn smooth_scroll_in(view: String, to: f32, tx: &mut Tx) {
    let start = tx.clock();
    tx.read_scroll_offset_erased(view.clone(), move |_, pos, tx| {
        if let Some(pos) = pos {
            let to = to.round().min(pos.max[1].floor());
            scroll_frame(view, pos.offset[1], pos.offset[1], to, start, tx);
        }
    });
}

/// Moves one frame closer to `to`. It stops when something else moves the view away from `last`.
fn scroll_frame(view: String, from: f32, last: f32, to: f32, start: f64, tx: &mut Tx) {
    tx.after_presented_erased(move |_, _, tx| {
        tx.live_only();
        let now = tx.clock();
        let inner = view.clone();
        tx.read_scroll_offset_erased(view.clone(), move |_, pos, tx| {
            tx.live_only();
            let seconds = (to - from).abs().sqrt() / 60.0;
            if seconds == 0.0 || pos.is_none_or(|pos| (pos.offset[1] - last).abs() > 1.0) {
                return;
            }
            let part = ((now - start) as f32 / seconds).min(1.0);
            let at = from + (to - from) * Easing::cubic(0.4, 0.0, 0.0, 1.0).eval(part);
            tx.scroll_to_instant(view.clone(), 0.0, at);
            if part < 1.0 {
                scroll_frame(inner, from, at, to, start, tx);
            }
        });
    });
}

fn wrapper(e: El) -> El {
    el().w(192.0).child(e)
}

fn helper_demo(page: &State, offset: f32, k: &Theme) -> El {
    let (spy, view) = if offset == 0.0 { (&page.helper0, HELPER_VIEW0) } else { (&page.helper64, HELPER_VIEW64) };
    let items = [("a", "A", 0.0), ("b", "B", 240.0), ("last", "Last", 480.0)];
    let view_name = view.to_owned();
    let toc = items.iter().fold(TableOfContents::new("On this page"), |toc, (id, label, target)| {
        let id = *id;
        let target = *target;
        let view_name = view_name.clone();
        toc.item(*label, spy.is_active(id), move |s: &mut crate::State, tx: &mut Tx| {
            let spy = if offset == 0.0 { &mut state(s).helper0 } else { &mut state(s).helper64 };
            spy.select_section(id, tx);
            smooth_scroll_in(view_name.clone(), target, tx);
        })
    });
    let active_index = spy.ids().iter().position(|id| Some(id.as_str()) == spy.active_id()).unwrap_or(5) as f32;
    let dot = el()
        .key(format!("helper-dot-{offset}"))
        .absolute(0.0, 0.0)
        .size(2.0, 2.0)
        .offset(active_index * 10.0, 0.0)
        .fill(k.brand);
    let active = format!("active: {}", spy.active_id().unwrap_or("none"));
    let sections = [("a", 240.0), ("b", 240.0), ("last", 120.0)].into_iter().map(|(id, height)| {
        let section = row()
            .w_full()
            .h(height)
            .items_center()
            .padding(12.0)
            .child(Text::new(id).size(Size::Sm).build(k));
        spy.track_section(id, section, move |s: &mut crate::State| {
            if offset == 0.0 { &mut state(s).helper0 } else { &mut state(s).helper64 }
        })
    });
    let view_el = col()
        .key(view)
        .w(300.0)
        .h(180.0)
        .radius(8.0)
        .border(1.0, k.hairline)
        .clip_rounded(8.0)
        .scroll(ScrollSpec::default())
        .on_scroll_offset_state(move |s: &mut crate::State, _pos, tx| {
            let spy = if offset == 0.0 { &mut state(s).helper0 } else { &mut state(s).helper64 };
            if !spy.scrolled(tx) {
                tx.live_only();
            }
        })
        .children(sections);
    col()
        .gap(8.0)
        .child(row().w(60.0).h(2.0).child(dot))
        .child(Text::new(active).size(Size::Sm).secondary().build(k))
        .child(toc.build(k))
        .child(view_el)
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.table_of_contents;
    let basic = wrapper(
        HEADINGS
            .iter()
            .fold(TableOfContents::new("On this page"), |toc, heading| {
                toc.plain_item(*heading, *heading == "Usage")
            })
            .build(k),
    );
    let spy = TableOfContents::new("On this page");
    let spy = SPY.iter().enumerate().fold(spy, |toc, (i, title)| {
        toc.item(*title, page.spy.is_active(title), move |s: &mut crate::State, tx: &mut Tx| {
            state(s).spy.select_section(*title, tx);
            let target = (16.0 + SECTION * i as f32 - 8.0).max(0.0);
            smooth_scroll(target, tx);
        })
    });
    let sections = SPY.iter().map(|title| {
        let copy = format!("Scrollable placeholder copy for the {title} section. ").repeat(6);
        let section = col()
            .w_full()
            .child(Text::new(*title).size(Size::Sm).semibold().build(k).mb(8.0))
            .child(Text::new(copy).size(Size::Sm).secondary().build(k).mb(24.0));
        page.spy.track_section(*title, section, |s: &mut crate::State| &mut state(s).spy)
    });
    let spy_content = col()
        .key(SPY_VIEW)
        .grow(1.0)
        .h(256.0)
        .radius(8.0)
        .border(1.0, k.hairline)
        .padding(17.0)
        .clip_rounded(8.0)
        .scroll(ScrollSpec::default())
        .on_scroll_offset_state(|s: &mut crate::State, _pos, tx| {
            if !state(s).spy.scrolled(tx) {
                tx.live_only();
            }
        })
        .children(sections)
        .child(el().h(160.0));
    let scrollspy = row()
        .w_full()
        .max_w(576.0)
        .gap(24.0)
        .items_start()
        .child(el().w(160.0).child(spy.build(k)))
        .child(spy_content);
    let interactive = wrapper(
        HEADINGS
            .iter()
            .enumerate()
            .fold(TableOfContents::new("On this page"), |toc, (i, heading)| {
                toc.item(*heading, i == page.interactive, move |s: &mut crate::State| state(s).interactive = i)
            })
            .build(k),
    );
    let no_active = wrapper(
        HEADINGS
            .iter()
            .fold(TableOfContents::new("On this page"), |toc, heading| toc.plain_item(*heading, false))
            .build(k),
    );
    let group = wrapper(
        TableOfContents::new("On this page")
            .plain_item("Overview", true)
            .group_link("Examples", false, idle, |g| {
                g.plain_item("Basic example", false).plain_item("Advanced example", false)
            })
            .group("Getting Started", |g| {
                g.plain_item("Installation", false).plain_item("Configuration", false)
            })
            .group_link("API", false, idle, |g| g.plain_item("Props", false).plain_item("Events", false))
            .build(k),
    );
    let without_title = wrapper(
        HEADINGS
            .iter()
            .take(3)
            .fold(TableOfContents::without_title(), |toc, heading| {
                toc.plain_item(*heading, *heading == "Introduction")
            })
            .build(k),
    );
    let render_toc = ["Introduction", "Installation", "Usage"].iter().fold(
        TableOfContents::without_title(),
        |toc, label| {
            toc.item(*label, *label == "Introduction", move |s: &mut crate::State| {
                state(s).clicked = Some(label)
            })
        },
    );
    let mut render = col().w(192.0).gap(12.0).child(render_toc.build(k));
    if let Some(clicked) = page.clicked {
        render = render.child(Text::new(format!("Clicked: {clicked}")).size(Size::Xs).secondary().build(k));
    }
    let font = type_::SM.lh(20.0);
    let item_content = wrapper(
        TableOfContents::new("On this page")
            .item_with(
                row()
                    .items_center()
                    .gap(6.0)
                    .child(rune::icon(&icons::HOUSE, 16.0).color(k.text_default))
                    .child(rune::text("Introduction").font(weight(font, 500.0)).color(k.text_default)),
                true,
                idle,
            )
            .plain_item_with(
                row()
                    .items_center()
                    .gap(6.0)
                    .child(rune::icon(&icons::DOWNLOAD_SIMPLE, 16.0).color(k.text_subtle))
                    .child(rune::text("Installation").font(font).color(k.text_subtle)),
                false,
            )
            .plain_item("Usage", false)
            .plain_item("API Reference", false)
            .plain_item("Examples", false)
            .build(k),
    );
    vec![
        ("Basic", basic),
        ("Scrollspy", scrollspy),
        ("Interactive", interactive),
        ("No Active Item", no_active),
        ("Groups", group),
        ("Without Title", without_title),
        ("Custom Element", render),
        ("Item Content", item_content),
        ("Active Helper", helper_demo(page, 0.0, k)),
        ("Active Helper 64", helper_demo(page, 64.0, k)),
    ]
}
