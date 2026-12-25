use rune::{Cursor, El, IntoPressHandler, TxHandler, col, el, row};

use crate::Theme;
use crate::base::{say, still};
use crate::type_::{SM, XS, weight};

use super::browser_outline;

/// Links to the headings of a page.
pub struct TableOfContents {
    title: Option<String>,
    entries: Vec<TocEntry>,
}

type TocItem = (String, bool, Option<TxHandler>);

enum TocEntry {
    Item(TocItem),
    Group { label: String, link: Option<(bool, TxHandler)>, items: Vec<TocItem> },
}

/// The nested links of a [`TableOfContents`] group.
#[derive(Default)]
pub struct TocGroup {
    items: Vec<TocItem>,
}

impl TocGroup {
    pub fn item<M>(mut self, label: impl Into<String>, current: bool, press: impl IntoPressHandler<M>) -> Self {
        self.items.push((label.into(), current, Some(press.into_tx_handler())));
        self
    }

    /// An item that leads nowhere, like a link without an address. It takes no focus and no press.
    pub fn plain_item(mut self, label: impl Into<String>, current: bool) -> Self {
        self.items.push((label.into(), current, None));
        self
    }
}

impl TableOfContents {
    pub fn new(title: impl Into<String>) -> TableOfContents {
        TableOfContents { title: Some(title.into()), entries: Vec::new() }
    }

    /// A list with no title above it.
    pub fn without_title() -> TableOfContents {
        TableOfContents { title: None, entries: Vec::new() }
    }

    pub fn item<M>(mut self, label: impl Into<String>, current: bool, press: impl IntoPressHandler<M>) -> Self {
        self.entries.push(TocEntry::Item((label.into(), current, Some(press.into_tx_handler()))));
        self
    }

    /// An item that leads nowhere, like a link without an address. It takes no focus and no press.
    pub fn plain_item(mut self, label: impl Into<String>, current: bool) -> Self {
        self.entries.push(TocEntry::Item((label.into(), current, None)));
        self
    }

    /// A titled group whose links sit in a nested list, indented by 28 points.
    pub fn group(mut self, label: impl Into<String>, f: impl FnOnce(TocGroup) -> TocGroup) -> Self {
        self.entries.push(TocEntry::Group { label: label.into(), link: None, items: f(TocGroup::default()).items });
        self
    }

    /// A group whose label is a link.
    pub fn group_link<M>(
        mut self,
        label: impl Into<String>,
        current: bool,
        press: impl IntoPressHandler<M>,
        f: impl FnOnce(TocGroup) -> TocGroup,
    ) -> Self {
        self.entries.push(TocEntry::Group {
            label: label.into(),
            link: Some((current, press.into_tx_handler())),
            items: f(TocGroup::default()).items,
        });
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let title = weight(XS, 600.0).tracking(0.3);
        let last = self.entries.len().saturating_sub(1);
        let mut list = col().w_full();
        for (i, entry) in self.entries.into_iter().enumerate() {
            match entry {
                TocEntry::Item((label, current, press)) => {
                    list = list.child(toc_item(label, current, press, 16.0, k));
                }
                TocEntry::Group { label, link, items } => {
                    let mut group = col().w_full();
                    match link {
                        Some((current, press)) => group = group.child(toc_item(label, current, Some(press), 16.0, k)),
                        None => group = group.child(toc_title(label, k)),
                    }
                    group = group.child(toc_gap(k));
                    for (j, (label, current, press)) in items.into_iter().enumerate() {
                        if j > 0 {
                            group = group.child(toc_gap(k));
                        }
                        group = group.child(toc_item(label, current, press, 28.0, k));
                    }
                    list = list.child(group);
                }
            }
            if i < last {
                list = list.child(toc_gap(k));
            }
        }
        let nav = col().role("navigation").label("Table of contents").w_full().gap(12.0);
        match self.title {
            Some(title_text) => nav.child(say(title_text.to_uppercase(), title, k.text_subtle)).child(list),
            None => nav.child(list),
        }
    }
}

fn toc_gap(k: &Theme) -> El {
    el().w(2.0).h(8.0).fill(k.hairline)
}

fn toc_title(label: String, k: &Theme) -> El {
    let font = weight(SM.lh(20.0), 500.0);
    row().w_full().child(el().absolute(0.0, 0.0).w(2.0).h(24.0).fill(k.hairline)).child(
        el().grow(1.0).min_w(0.0).py(2.0).pl(16.0).child(say(label, font, k.text_subtle).truncate().a11y_hidden()),
    )
}

fn toc_item(label: String, current: bool, press: Option<TxHandler>, indent: f32, k: &Theme) -> El {
    let bar = if current { k.brand } else { k.hairline };
    let ink = if current { k.text_default } else { k.text_subtle };
    let font = SM.lh(20.0);
    let words = if current {
        say(label.clone(), weight(font, 500.0), ink).truncate()
    } else {
        let hovered = say(label.clone(), weight(font, 500.0), k.text_default);
        el().w_full()
            .child(say(label.clone(), font, ink).truncate().group_opacity(1.0, 0.0))
            .child(hovered.absolute(0.0, 0.0).w_full().truncate().group_opacity(0.0, 1.0))
    };
    let mut line = el().w(2.0).h(24.0).fill(bar);
    if !current {
        line = line.group_fill(k.line);
    }
    let mut item = still(row())
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .w_full()
        .child(line)
        .child(el().grow(1.0).min_w(0.0).py(2.0).pl(indent).child(words.a11y_hidden()))
        .label(label);
    if let Some(press) = press {
        item = browser_outline(item, k).role("link").focusable(true).press_on_return().on_press(press);
    }
    if current { item.current(rune::Current::True) } else { item }
}
