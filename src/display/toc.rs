use rune::{Color, Cursor, El, IntersectionEntry, IntersectionSpec, IntoPressHandler, Tx, TxHandler, col, el, row};

use crate::Theme;
use crate::base::{press_ink_feel, say, still};
use crate::type_::{SM, XS, weight};

use super::browser_outline;

/// How long scrolling must be quiet before a section chosen from the list stops being pinned.
const SCROLL_SETTLE_SECONDS: f64 = 0.150;

/// Links to the headings of a page.
///
/// Keep the current section in your app state and mark its item `current`.
///
/// ```
/// # use kumo_rune::{TableOfContents, Theme};
/// struct App { section: &'static str }
/// let app = App { section: "install" };
/// let k = Theme::light();
/// let _ = TableOfContents::new("On this page")
///     .item("Install", app.section == "install", |s: &mut App| s.section = "install")
///     .item("Usage", app.section == "usage", |s: &mut App| s.section = "usage")
///     .build(k);
/// ```
pub struct TableOfContents {
    title: Option<String>,
    entries: Vec<TocEntry>,
}

struct TocItem {
    content: ItemContent,
    current: bool,
    press: Option<TxHandler>,
}

enum ItemContent {
    Text(String),
    Custom(El),
}

enum TocEntry {
    Item(TocItem),
    Group { label: String, link: Option<TocItem>, items: Vec<TocItem> },
}

/// The nested links of a [`TableOfContents`] group.
///
/// The app keeps the current section; pass the group to [`TableOfContents::group`].
///
/// ```
/// # use kumo_rune::{TableOfContents, Theme, TocGroup};
/// struct App { section: &'static str }
/// let app = App { section: "install" };
/// let k = Theme::light();
/// let guides = TocGroup::default()
///     .item("Install", app.section == "install", |s: &mut App| s.section = "install")
///     .item("Usage", app.section == "usage", |s: &mut App| s.section = "usage");
/// let _ = TableOfContents::new("On this page").group("Guides", move |_| guides).build(k);
/// ```
#[derive(Default)]
pub struct TocGroup {
    items: Vec<TocItem>,
}

impl TocGroup {
    /// Adds a link in this group. `current` marks the active section; pressing runs `press`.
    pub fn item<M>(mut self, label: impl Into<String>, current: bool, press: impl IntoPressHandler<M>) -> Self {
        self.items.push(TocItem {
            content: ItemContent::Text(label.into()),
            current,
            press: Some(press.into_tx_handler()),
        });
        self
    }

    /// An item that holds your own element. Screen readers read the element's own content.
    pub fn item_with<M>(mut self, content: El, current: bool, press: impl IntoPressHandler<M>) -> Self {
        self.items.push(TocItem {
            content: ItemContent::Custom(content),
            current,
            press: Some(press.into_tx_handler()),
        });
        self
    }

    /// An item that leads nowhere, like a link without an address. It takes no focus and no press.
    pub fn plain_item(mut self, label: impl Into<String>, current: bool) -> Self {
        self.items.push(TocItem { content: ItemContent::Text(label.into()), current, press: None });
        self
    }

    /// A plain item that holds your own element. It takes no focus and no press.
    pub fn plain_item_with(mut self, content: El, current: bool) -> Self {
        self.items.push(TocItem { content: ItemContent::Custom(content), current, press: None });
        self
    }
}

impl TableOfContents {
    /// A table of contents with `title` above the links.
    pub fn new(title: impl Into<String>) -> TableOfContents {
        TableOfContents { title: Some(title.into()), entries: Vec::new() }
    }

    /// A list with no title above it.
    pub fn without_title() -> TableOfContents {
        TableOfContents { title: None, entries: Vec::new() }
    }

    /// Adds a heading link. `current` marks the active section; pressing runs `press`.
    pub fn item<M>(mut self, label: impl Into<String>, current: bool, press: impl IntoPressHandler<M>) -> Self {
        self.entries.push(TocEntry::Item(TocItem {
            content: ItemContent::Text(label.into()),
            current,
            press: Some(press.into_tx_handler()),
        }));
        self
    }

    /// An item that holds your own element, such as a label with an icon or a badge.
    pub fn item_with<M>(mut self, content: El, current: bool, press: impl IntoPressHandler<M>) -> Self {
        self.entries.push(TocEntry::Item(TocItem {
            content: ItemContent::Custom(content),
            current,
            press: Some(press.into_tx_handler()),
        }));
        self
    }

    /// An item that leads nowhere, like a link without an address. It takes no focus and no press.
    pub fn plain_item(mut self, label: impl Into<String>, current: bool) -> Self {
        self.entries.push(TocEntry::Item(TocItem { content: ItemContent::Text(label.into()), current, press: None }));
        self
    }

    /// A plain item that holds your own element. It takes no focus and no press.
    pub fn plain_item_with(mut self, content: El, current: bool) -> Self {
        self.entries.push(TocEntry::Item(TocItem { content: ItemContent::Custom(content), current, press: None }));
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
        let label = label.into();
        self.entries.push(TocEntry::Group {
            label: label.clone(),
            link: Some(TocItem { content: ItemContent::Text(label), current, press: Some(press.into_tx_handler()) }),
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
                TocEntry::Item(item) => {
                    list = list.child(toc_item(item.content, item.current, item.press, 16.0, k));
                }
                TocEntry::Group { label, link, items } => {
                    let mut group = col().w_full();
                    match link {
                        Some(item) => {
                            group = group.child(toc_item(item.content, item.current, item.press, 16.0, k));
                        }
                        None => group = group.child(toc_title(label, k)),
                    }
                    group = group.child(toc_gap(k));
                    for (j, item) in items.into_iter().enumerate() {
                        if j > 0 {
                            group = group.child(toc_gap(k));
                        }
                        group = group.child(toc_item(item.content, item.current, item.press, 28.0, k));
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

/// Follows which section of a page is in view, for marking the current [`TableOfContents`] item.
///
/// Keep one in your state. Give each section element to
/// [`track_section`](TableOfContentsActive::track_section), and call
/// [`scrolled`](TableOfContentsActive::scrolled) from the scroll container's scroll handler.
/// [`select_section`](TableOfContentsActive::select_section) pins the section chosen from the list until scrolling has
/// been quiet for 150 ms.
///
/// ```
/// # use kumo_rune::{TableOfContents, TableOfContentsActive, Text, Theme};
/// # use rune::{Tx, col};
/// struct App { active: TableOfContentsActive }
/// let app = App { active: TableOfContentsActive::new(["install", "usage"]) };
/// let k = Theme::light();
/// let toc = TableOfContents::new("On this page")
///     .item("Install", app.active.is_active("install"), |s: &mut App, tx: &mut Tx| {
///         s.active.select_section("install", tx);
///     })
///     .item("Usage", app.active.is_active("usage"), |s: &mut App, tx: &mut Tx| {
///         s.active.select_section("usage", tx);
///     });
/// let install = col().h(200.0).child(Text::new("Install").build(k));
/// let install = app.active.track_section("install", install, |s: &mut App| &mut s.active);
/// let _ = (toc.build(k), install);
/// ```
#[derive(Clone, Debug, Default)]
pub struct TableOfContentsActive {
    ids: Vec<String>,
    offset: f32,
    root: Option<String>,
    active: Option<String>,
    intersecting: Vec<bool>,
    pinned: bool,
    last_scroll: f64,
}

impl TableOfContentsActive {
    /// Tracks the sections named `ids`, in document order.
    pub fn new(ids: impl IntoIterator<Item = impl Into<String>>) -> TableOfContentsActive {
        let ids: Vec<String> = ids.into_iter().map(Into::into).collect();
        let intersecting = vec![false; ids.len()];
        TableOfContentsActive {
            ids,
            offset: 0.0,
            root: None,
            active: None,
            intersecting,
            pinned: false,
            last_scroll: 0.0,
        }
    }

    /// Distance in points from the top of the root to the line that activates a section. The default is 0.
    pub fn offset(mut self, points: f32) -> Self {
        self.offset = points;
        self
    }

    /// The key of the scroll container to track. Without one, the window is tracked.
    pub fn root(mut self, key: impl Into<String>) -> Self {
        self.root = Some(key.into());
        self
    }

    /// The ids of the tracked sections, in document order.
    pub fn ids(&self) -> &[String] {
        &self.ids
    }

    /// The id of the section in view or chosen from the list, if any.
    pub fn active_id(&self) -> Option<&str> {
        self.active.as_deref()
    }

    /// Whether `id` is the active section.
    pub fn is_active(&self, id: &str) -> bool {
        self.active.as_deref() == Some(id)
    }

    /// Pins `id` as the active section, as a press on its contents-list item does. Scrolling resumes tracking after
    /// 150 ms without movement.
    pub fn select_section(&mut self, id: impl Into<String>, tx: &Tx) {
        self.active = Some(id.into());
        self.pinned = true;
        self.last_scroll = tx.clock();
    }

    /// Reports that the root scrolled. Call it from the scroll container's scroll handler. Returns whether the pin is
    /// still waiting for scrolling to settle. False once the pin has ended, including the call that ends it.
    pub fn scrolled(&mut self, tx: &Tx) -> bool {
        if !self.pinned {
            return false;
        }
        let now = tx.clock();
        if now - self.last_scroll >= SCROLL_SETTLE_SECONDS {
            self.pinned = false;
        } else {
            self.last_scroll = now;
        }
        self.pinned
    }

    /// Watches the section element `section` for crossing the activation line. Attach it to each section named in
    /// [`ids`](Self::ids); other ids are left alone.
    pub fn track_section<S: 'static>(
        &self,
        id: impl Into<String>,
        section: El,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut TableOfContentsActive + 'static,
    ) -> El {
        let id = id.into();
        if !self.ids.contains(&id) {
            return section;
        }
        let mut spec = IntersectionSpec::new();
        if let Some(root) = &self.root {
            spec = spec.root(root.clone());
        }
        if self.offset != 0.0 {
            spec = spec.root_margin([-self.offset, 0.0, 0.0, 0.0]);
        }
        section.on_intersection::<S>(spec, move |s, entry: IntersectionEntry, tx| {
            access(s).report(&id, entry.is_intersecting, tx);
        })
    }

    fn report(&mut self, id: &str, in_view: bool, tx: &Tx) {
        let Some(index) = self.ids.iter().position(|known| known == id) else {
            return;
        };
        let now = tx.clock();
        if self.pinned && now - self.last_scroll >= SCROLL_SETTLE_SECONDS {
            self.pinned = false;
        }
        if self.pinned {
            self.last_scroll = now;
        }
        self.intersecting[index] = in_view;
        if !self.pinned
            && let Some(first) = self.intersecting.iter().position(|&shown| shown)
        {
            self.active = Some(self.ids[first].clone());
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

fn toc_item(content: ItemContent, current: bool, press: Option<TxHandler>, indent: f32, k: &Theme) -> El {
    let ink = if current { k.text_default } else { k.text_subtle };
    let font = SM.lh(20.0);
    let (label, body) = match content {
        ItemContent::Text(label) => {
            let words = if current {
                say(label.clone(), weight(font, 500.0), ink).truncate()
            } else {
                let hovered = say(label.clone(), weight(font, 500.0), k.text_default);
                el().w_full()
                    .child(say(label.clone(), font, ink).truncate().group_opacity(1.0, 0.0))
                    .child(hovered.absolute(0.0, 0.0).w_full().truncate().group_opacity(0.0, 1.0))
            };
            (Some(label), el().grow(1.0).min_w(0.0).py(2.0).pl(indent).child(words.a11y_hidden()))
        }
        ItemContent::Custom(content) => (None, el().grow(1.0).min_w(0.0).py(2.0).pl(indent).child(content)),
    };
    let line = if current {
        el().w(2.0).h(24.0).fill(k.brand)
    } else {
        // Kumo's hover border is see-through line colour laid over the list's hairline rule, not over the page.
        el().w(2.0)
            .h(24.0)
            .fill(k.hairline)
            .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).fill(Color::TRANSPARENT).group_fill(k.line))
    };
    let mut item = still(row()).cursor(Cursor::Pointer).hover_group_pointer().w_full().child(line).child(body);
    if let Some(label) = label {
        item = item.label(label);
    }
    if let Some(press) = press {
        item =
            browser_outline(press_ink_feel(item, k), k).role("link").focusable(true).press_on_return().on_press(press);
    }
    if current { item.current(rune::Current::True) } else { item }
}
