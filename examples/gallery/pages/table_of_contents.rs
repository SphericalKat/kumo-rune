use kumo_rune::{Size, TableOfContents, Text, Theme};
use rune::{Easing, El, ScrollSource, ScrollSpec, Tx, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    interactive: usize,
    scrollspy: usize,
    clicked: Option<&'static str>,
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.table_of_contents
}

fn idle(_: &mut crate::State) {}

const HEADINGS: [&str; 5] = ["Introduction", "Installation", "Usage", "API Reference", "Examples"];
const SPY: [&str; 4] = ["Overview", "Installation", "Usage", "API"];
const SECTION: f32 = 161.94;
const SECTION_HEIGHT: f32 = 137.94;

const SPY_VIEW: &str = "toc-scrollspy-scroll";

/// Scrolls the Scrollspy demo as CSS `scroll-behavior: smooth` does in Chrome, for `sqrt(distance) / 60` seconds.
fn smooth_scroll(to: f32, tx: &mut Tx) {
    let start = tx.clock();
    tx.read_scroll_offset_erased(SPY_VIEW, move |_, pos, tx| {
        if let Some(pos) = pos {
            let to = to.round().min(pos.max[1].floor());
            scroll_frame(pos.offset[1], pos.offset[1], to, start, tx);
        }
    });
}

/// Moves one frame closer to `to`. It stops when something else moves the view away from `last`.
fn scroll_frame(from: f32, last: f32, to: f32, start: f64, tx: &mut Tx) {
    tx.after_presented_erased(move |_, _, tx| {
        tx.live_only();
        let now = tx.clock();
        tx.read_scroll_offset_erased(SPY_VIEW, move |_, pos, tx| {
            tx.live_only();
            let seconds = (to - from).abs().sqrt() / 60.0;
            if seconds == 0.0 || pos.is_none_or(|pos| (pos.offset[1] - last).abs() > 1.0) {
                return;
            }
            let part = ((now - start) as f32 / seconds).min(1.0);
            let at = from + (to - from) * Easing::cubic(0.4, 0.0, 0.0, 1.0).eval(part);
            tx.scroll_to_instant(SPY_VIEW, 0.0, at);
            if part < 1.0 {
                scroll_frame(from, at, to, start, tx);
            }
        });
    });
}

fn wrapper(e: El) -> El {
    el().w(192.0).child(e)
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
        toc.item(*title, i == page.scrollspy, move |s: &mut crate::State, tx: &mut Tx| {
            state(s).scrollspy = i;
            let target = (16.0 + SECTION * i as f32 - 8.0).max(0.0);
            smooth_scroll(target, tx);
        })
    });
    let sections = SPY.iter().map(|title| {
        let copy = format!("Scrollable placeholder copy for the {title} section. ").repeat(6);
        col()
            .w_full()
            .child(Text::new(*title).size(Size::Sm).semibold().build(k).mb(8.0))
            .child(Text::new(copy).size(Size::Sm).secondary().build(k).mb(24.0))
    });
    let spy_content = col()
        .key(SPY_VIEW)
        .grow(1.0)
        .h(256.0)
        .radius(8.0)
        .border(1.0, k.hairline)
        .padding(17.0)
        .scroll(ScrollSpec::default())
        .on_scroll_offset_state(|s: &mut crate::State, pos, tx| {
            // Like Kumo, keep the clicked entry marked while the page scrolls to it.
            if pos.source == ScrollSource::Programmatic {
                tx.live_only();
                return;
            }
            let offset = pos.offset[1];
            let mut active = SPY.len() - 1;
            for i in 0..SPY.len() {
                if 16.0 + SECTION * i as f32 + SECTION_HEIGHT > offset {
                    active = i;
                    break;
                }
            }
            let state = state(s);
            if state.scrollspy != active {
                state.scrollspy = active;
            } else {
                tx.live_only();
            }
        })
        .children(sections)
        .child(el().h(160.0));
    let scrollspy = row()
        .w_full()
        .max_w(576.0)
        .ml(0.5)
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
    vec![
        ("Basic", basic),
        ("Scrollspy", scrollspy),
        ("Interactive", interactive),
        ("No Active Item", no_active),
        ("Groups", group),
        ("Without Title", without_title),
        ("Custom Element", render),
    ]
}
