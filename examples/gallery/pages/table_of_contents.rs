use kumo_rune::{Size, TableOfContents, TableOfContentsActive, Text, Theme, icons, smooth_scroll, type_};
use rune::{El, ScrollSpec, TextStyle, Tx, col, el, row};

use super::Demos;

pub struct State {
    // code: Interactive
    interactive: usize,
    // end
    // code: Scrollspy
    spy: TableOfContentsActive,
    // end
    // code: Active Helper
    helper0: TableOfContentsActive,
    // end
    // code: Active Helper 64
    helper64: TableOfContentsActive,
    // end
    // code: Custom Element
    clicked: Option<&'static str>,
    // end
}

fn helper() -> TableOfContentsActive {
    TableOfContentsActive::new(["a", "b", "last", "missing"])
}

impl Default for State {
    fn default() -> State {
        State {
            interactive: 0,
            spy: TableOfContentsActive::new(SPY).root("toc-scrollspy-scroll"),
            helper0: helper().root("toc-helper-0-scroll"),
            helper64: helper().offset(64.0).root("toc-helper-64-scroll"),
            clicked: None,
        }
    }
}

const HEADINGS: [&str; 5] = ["Introduction", "Installation", "Usage", "API Reference", "Examples"];
const SPY: [&str; 4] = ["Overview", "Installation", "Usage", "API"];

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = el().w(192.0).child(
        HEADINGS
            .iter()
            .fold(TableOfContents::new("On this page"), |toc, heading| toc.plain_item(*heading, *heading == "Usage"))
            .build(k),
    );
    // end

    // code: Scrollspy
    let scrollspy = {
        let spy = TableOfContents::new("On this page");
        let spy = SPY.iter().enumerate().fold(spy, |toc, (i, title)| {
            toc.item(
                *title,
                s.pages.table_of_contents.spy.is_active(title),
                move |s: &mut crate::State, tx: &mut Tx| {
                    s.pages.table_of_contents.spy.select_section(*title, tx);
                    let target = (16.0 + 161.94 * i as f32 - 8.0).max(0.0);
                    smooth_scroll("toc-scrollspy-scroll", target, tx);
                },
            )
        });
        let sections = SPY.iter().map(|title| {
            let copy = format!("Scrollable placeholder copy for the {title} section. ").repeat(6);
            let section = col()
                .w_full()
                .child(Text::new(*title).size(Size::Sm).semibold().build(k).mb(8.0))
                .child(Text::new(copy).size(Size::Sm).secondary().build(k).mb(24.0));
            s.pages
                .table_of_contents
                .spy
                .track_section(*title, section, |s: &mut crate::State| &mut s.pages.table_of_contents.spy)
        });
        let spy_content = col()
            .key("toc-scrollspy-scroll")
            .grow(1.0)
            .h(256.0)
            .radius(8.0)
            .border(1.0, k.hairline)
            .padding(17.0)
            .clip_rounded(8.0)
            .scroll(ScrollSpec::default())
            .on_scroll_offset_state(|s: &mut crate::State, _pos, tx| {
                if !s.pages.table_of_contents.spy.scrolled(tx) {
                    tx.live_only();
                }
            })
            .children(sections)
            .child(el().h(160.0));
        row().w_full().max_w(576.0).gap(24.0).items_start().child(el().w(160.0).child(spy.build(k))).child(spy_content)
    };
    // end

    // code: Interactive
    let interactive = el().w(192.0).child(
        HEADINGS
            .iter()
            .enumerate()
            .fold(TableOfContents::new("On this page"), |toc, (i, heading)| {
                toc.item(*heading, i == s.pages.table_of_contents.interactive, move |s: &mut crate::State| {
                    s.pages.table_of_contents.interactive = i
                })
            })
            .build(k),
    );
    // end

    // code: No Active Item
    let no_active = el().w(192.0).child(
        HEADINGS
            .iter()
            .fold(TableOfContents::new("On this page"), |toc, heading| toc.plain_item(*heading, false))
            .build(k),
    );
    // end

    // code: Groups
    let group = el().w(192.0).child(
        TableOfContents::new("On this page")
            .plain_item("Overview", true)
            .group_link(
                "Examples",
                false,
                |_: &mut crate::State| {},
                |g| g.plain_item("Basic example", false).plain_item("Advanced example", false),
            )
            .group("Getting Started", |g| g.plain_item("Installation", false).plain_item("Configuration", false))
            .group_link(
                "API",
                false,
                |_: &mut crate::State| {},
                |g| g.plain_item("Props", false).plain_item("Events", false),
            )
            .build(k),
    );
    // end

    // code: Without Title
    let without_title = el().w(192.0).child(
        HEADINGS
            .iter()
            .take(3)
            .fold(TableOfContents::without_title(), |toc, heading| toc.plain_item(*heading, *heading == "Introduction"))
            .build(k),
    );
    // end

    // code: Custom Element
    let render_toc =
        ["Introduction", "Installation", "Usage"].iter().fold(TableOfContents::without_title(), |toc, label| {
            toc.item(*label, *label == "Introduction", move |s: &mut crate::State| {
                s.pages.table_of_contents.clicked = Some(label)
            })
        });
    let mut render = col().w(192.0).gap(12.0).child(render_toc.build(k));
    if let Some(clicked) = s.pages.table_of_contents.clicked {
        render = render.child(Text::new(format!("Clicked: {clicked}")).size(Size::Xs).secondary().build(k));
    }
    // end

    // code: Item Content
    let font = type_::SM.lh(20.0);
    let item_content =
        el().w(192.0).child(
            TableOfContents::new("On this page")
                .item_with(
                    row().items_center().gap(6.0).child(rune::icon(&icons::HOUSE, 16.0).color(k.text_default)).child(
                        rune::text("Introduction").font(TextStyle { weight: 500.0, ..font }).color(k.text_default),
                    ),
                    true,
                    |_: &mut crate::State| {},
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
    // end

    // code: Active Helper
    let active_helper = {
        let spy = &s.pages.table_of_contents.helper0;
        let items = [("a", "A", 0.0), ("b", "B", 240.0), ("last", "Last", 480.0)];
        let toc = items.iter().fold(TableOfContents::new("On this page"), |toc, (id, label, target)| {
            let id = *id;
            let target = *target;
            toc.item(*label, spy.is_active(id), move |s: &mut crate::State, tx: &mut Tx| {
                s.pages.table_of_contents.helper0.select_section(id, tx);
                smooth_scroll("toc-helper-0-scroll", target, tx);
            })
        });
        let active_index = spy.ids().iter().position(|id| Some(id.as_str()) == spy.active_id()).unwrap_or(5) as f32;
        let dot =
            el().key("helper-dot-0").absolute(0.0, 0.0).size(2.0, 2.0).offset(active_index * 10.0, 0.0).fill(k.brand);
        let active = format!("active: {}", spy.active_id().unwrap_or("none"));
        let sections = [("a", 240.0), ("b", 240.0), ("last", 120.0)].into_iter().map(|(id, height)| {
            let section =
                row().w_full().h(height).items_center().padding(12.0).child(Text::new(id).size(Size::Sm).build(k));
            spy.track_section(id, section, |s: &mut crate::State| &mut s.pages.table_of_contents.helper0)
        });
        let view = col()
            .key("toc-helper-0-scroll")
            .w(300.0)
            .h(180.0)
            .radius(8.0)
            .border(1.0, k.hairline)
            .clip_rounded(8.0)
            .scroll(ScrollSpec::default())
            .on_scroll_offset_state(|s: &mut crate::State, _pos, tx| {
                if !s.pages.table_of_contents.helper0.scrolled(tx) {
                    tx.live_only();
                }
            })
            .children(sections);
        col()
            .gap(8.0)
            .child(row().w(60.0).h(2.0).child(dot))
            .child(Text::new(active).size(Size::Sm).secondary().build(k))
            .child(toc.build(k))
            .child(view)
    };
    // end

    // code: Active Helper 64
    let active_helper_64 = {
        let spy = &s.pages.table_of_contents.helper64;
        let items = [("a", "A", 0.0), ("b", "B", 240.0), ("last", "Last", 480.0)];
        let toc = items.iter().fold(TableOfContents::new("On this page"), |toc, (id, label, target)| {
            let id = *id;
            let target = *target;
            toc.item(*label, spy.is_active(id), move |s: &mut crate::State, tx: &mut Tx| {
                s.pages.table_of_contents.helper64.select_section(id, tx);
                smooth_scroll("toc-helper-64-scroll", target, tx);
            })
        });
        let active_index = spy.ids().iter().position(|id| Some(id.as_str()) == spy.active_id()).unwrap_or(5) as f32;
        let dot =
            el().key("helper-dot-64").absolute(0.0, 0.0).size(2.0, 2.0).offset(active_index * 10.0, 0.0).fill(k.brand);
        let active = format!("active: {}", spy.active_id().unwrap_or("none"));
        let sections = [("a", 240.0), ("b", 240.0), ("last", 120.0)].into_iter().map(|(id, height)| {
            let section =
                row().w_full().h(height).items_center().padding(12.0).child(Text::new(id).size(Size::Sm).build(k));
            spy.track_section(id, section, |s: &mut crate::State| &mut s.pages.table_of_contents.helper64)
        });
        let view = col()
            .key("toc-helper-64-scroll")
            .w(300.0)
            .h(180.0)
            .radius(8.0)
            .border(1.0, k.hairline)
            .clip_rounded(8.0)
            .scroll(ScrollSpec::default())
            .on_scroll_offset_state(|s: &mut crate::State, _pos, tx| {
                if !s.pages.table_of_contents.helper64.scrolled(tx) {
                    tx.live_only();
                }
            })
            .children(sections);
        col()
            .gap(8.0)
            .child(row().w(60.0).h(2.0).child(dot))
            .child(Text::new(active).size(Size::Sm).secondary().build(k))
            .child(toc.build(k))
            .child(view)
    };
    // end

    vec![
        ("Basic", basic),
        ("Scrollspy", scrollspy),
        ("Interactive", interactive),
        ("No Active Item", no_active),
        ("Groups", group),
        ("Without Title", without_title),
        ("Custom Element", render),
        ("Item Content", item_content),
        ("Active Helper", active_helper),
        ("Active Helper 64", active_helper_64),
    ]
}
