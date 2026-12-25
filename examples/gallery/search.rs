//! The search of the sidebar, as on Kumo's site. It finds the pages of this gallery.

use std::cmp::Ordering;

use kumo_rune::{Badge, BadgeVariant, CommandPalette, ResultItem, Theme, icons, type_};
use rune::{Anim, Color, Cursor, El, Icon, TextHighlight, TextStyle, Tx, col, el, icon, row};

use crate::State;
use crate::shell::{COLORS, say};

const KEY: &str = "search";

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Component,
    Block,
    Guide,
}
use Kind::{Block, Component, Guide};

/// The group, the kind, the name, the page and the text of everything Kumo's site finds, in its order.
type Item = (&'static str, Kind, &'static str, &'static str, &'static str);

#[rustfmt::skip]
const ITEMS: &[Item] = &[
    ("Action", Component, "Button", "button", "Displays a button or a component that looks like a button."),
    ("Action", Component, "ButtonGroup", "button-group", "Joins a small set of tightly-coupled buttons into a single control — most commonly a **split button**: a primary action next to a dropdown trigger for related, secondary actions."),
    ("Action", Component, "ClipboardText", "clipboard-text", "A text component with a copy-to-clipboard button."),
    ("Action", Component, "InlineCopyText", "inline-copy-text", "A compact, borderless copy control for short inline values."),
    ("Action", Component, "Toolbar", "toolbar", "Toolbar component"),
    ("Charts", Guide, "Charts", "charts", "Charts built on ECharts."),
    ("Charts", Guide, "Maps", "maps", "Map chart components for visualizing geographic data with GeoJSON."),
    ("Charts", Guide, "Custom Chart", "custom", "Example charts using the Chart component."),
    ("Components", Component, "CodeHighlighted", "code-highlighted", "Syntax-highlighted code blocks powered by Shiki."),
    ("Components", Component, "Flow", "flow", "A diagram component for visualizing sequential and parallel workflows."),
    ("Data Visualization", Component, "BubbleMap", "maps", "BubbleMap component"),
    ("Data Visualization", Component, "ChoroplethMap", "maps", "ChoroplethMap component"),
    ("Data Visualization", Component, "GlobeMap", "maps", "GlobeMap — an SVG orthographic globe with hatched land and geographic markers. Rendering is SVG-only and does not use WebGL."),
    ("Data Visualization", Component, "SankeyChart", "sankey", "SankeyChart component"),
    ("Data Visualization", Component, "TimeseriesChart", "timeseries", "TimeseriesChart — a time-series line or bar chart."),
    ("Display", Component, "Badge", "badge", "Displays a small label for status, categorization, or metadata."),
    ("Display", Component, "Breadcrumbs", "breadcrumbs", "Shows the current page's location within a navigational hierarchy."),
    ("Display", Component, "CloudflareLogo", "cloudflare-logo", "Cloudflare logo component."),
    ("Display", Component, "Collapsible", "collapsible", "A vertically stacked set of interactive headings that each reveal content."),
    ("Display", Component, "Empty", "empty", "A placeholder component for empty states with illustration and actions."),
    ("Display", Component, "LayerCard", "layer-card", "A card with a layered visual effect for navigation or highlights."),
    ("Display", Component, "Meter", "meter", "A visual indicator showing a value within a known range."),
    ("Display", Component, "Table", "table", "A table component for displaying tabular data with selection support."),
    ("Display", Component, "Text", "text", "A typography component for various heading and copy styles."),
    ("Feedback", Component, "Banner", "banner", "Displays contextual inline messages for informational, alert, or error states."),
    ("Feedback", Component, "Loader", "loader", "A loading spinner to indicate loading state."),
    ("Feedback", Component, "SkeletonLine", "skeleton-line", "A skeleton loading placeholder for text content."),
    ("Feedback", Component, "Toasty", "toast", "Displays brief, non-intrusive notifications that appear temporarily."),
    ("Input", Component, "Autocomplete", "autocomplete", "Autocomplete — free-form text input with an optional filtered suggestion list."),
    ("Input", Component, "Checkbox", "checkbox", "A control that allows the user to toggle between checked and not checked."),
    ("Input", Component, "Combobox", "combobox", "A searchable select component for filtering and selecting from options."),
    ("Input", Component, "DatePicker", "date-picker", "DatePicker — a date selection calendar."),
    ("Input", Component, "Field", "field", "Wraps a form control with a label, helper text, and validation message."),
    ("Input", Component, "Input", "input", "A text input field with built-in label, description, and error support."),
    ("Input", Component, "InputGroup", "input-group", "InputGroup component"),
    ("Input", Component, "Label", "label", "A label component for form fields with required/optional indicators."),
    ("Input", Component, "Radio", "radio", "A control that allows selecting one option from a set."),
    ("Input", Component, "Select", "select", "Displays a list of options for the user to pick from."),
    ("Input", Component, "SensitiveInput", "sensitive-input", "A masked input for sensitive values like API keys and passwords."),
    ("Input", Component, "Slider", "slider", "Slider component"),
    ("Input", Component, "Switch", "switch", "A two-state toggle button that can be either on or off."),
    ("Input", Component, "TagInput", "tag-input", "TagInput component"),
    ("Input", Component, "InputArea", "input-area", "A multi-line text input for longer content with built-in label, description, and error support."),
    ("Navigation", Component, "CommandPalette", "command-palette", "A keyboard-driven command menu for searching and navigating."),
    ("Navigation", Component, "Link", "link", "Link component"),
    ("Navigation", Component, "Pagination", "pagination", "Navigation controls for paginated content."),
    ("Navigation", Component, "Sidebar", "sidebar", "Sidebar — responsive navigation panel with expand/collapse support."),
    ("Navigation", Component, "TableOfContents", "table-of-contents", "TableOfContents — presentational compound component for section navigation."),
    ("Navigation", Component, "Tabs", "tabs", "Layered sections of content displayed one at a time."),
    ("Overlay", Component, "Dialog", "dialog", "Deprecated: use LayerDialog. A modal window overlaid on the primary window or another dialog."),
    ("Overlay", Component, "DropdownMenu", "dropdown", "Displays a menu of actions or functions triggered by a button."),
    ("Overlay", Component, "LayerDialog", "layer-dialog", "LayerDialog component"),
    ("Overlay", Component, "Popover", "popover", "An accessible popup anchored to a trigger element."),
    ("Overlay", Component, "Tooltip", "tooltip", "A popup that displays information on hover or focus."),
    ("Layout", Component, "Grid", "grid", "Responsive CSS grid layout container with preset column configurations."),
    ("Blocks", Block, "Artifacts", "artifacts", "A repository browser for Cloudflare Artifacts: repositories, files, commits and clone."),
    ("Blocks", Block, "DeleteResource", "delete-resource", "A confirmation dialog for safely deleting resources, requiring users to type the resource name to confirm."),
    ("Blocks", Block, "PageHeader", "page-header", "Combines breadcrumbs and tabs for page navigation."),
    ("Blocks", Block, "ResourceListPage", "resource-list", "A layout for displaying resource lists with title and sidebar."),
];

static CUBE: Icon = Icon::svg(
    "search_cube",
    r#"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M128,129.09V232a8,8,0,0,1-3.84-1l-88-48.16a8,8,0,0,1-4.16-7V80.2a8,8,0,0,1,.7-3.27Z" opacity="0.2"/><path d="M223.68,66.15,135.68,18h0a15.88,15.88,0,0,0-15.36,0l-88,48.17a16,16,0,0,0-8.32,14v95.64a16,16,0,0,0,8.32,14l88,48.17a15.88,15.88,0,0,0,15.36,0l88-48.17a16,16,0,0,0,8.32-14V80.18A16,16,0,0,0,223.68,66.15ZM128,32h0l80.34,44L128,120,47.66,76ZM40,90l80,43.78v85.79L40,175.82Zm96,129.57V133.82L216,90v85.78Z"/></svg>"#,
);
static STACK: Icon = Icon::svg(
    "search_stack",
    r#"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M224,80l-96,56L32,80l96-56Z" opacity="0.2"/><path d="M230.91,172A8,8,0,0,1,228,182.91l-96,56a8,8,0,0,1-8.06,0l-96-56A8,8,0,0,1,36,169.09l92,53.65,92-53.65A8,8,0,0,1,230.91,172ZM220,121.09l-92,53.65L36,121.09A8,8,0,0,0,28,134.91l96,56a8,8,0,0,0,8.06,0l96-56A8,8,0,1,0,220,121.09ZM24,80a8,8,0,0,1,4-6.91l96-56a8,8,0,0,1,8.06,0l96,56a8,8,0,0,1,0,13.82l-96,56a8,8,0,0,1-8.06,0l-96-56A8,8,0,0,1,24,80Zm23.88,0L128,126.74,208.12,80,128,33.26Z"/></svg>"#,
);
static BOOK: Icon = Icon::svg(
    "search_book",
    r#"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M232,56V200H160a32,32,0,0,0-32,32,32,32,0,0,0-32-32H24V56H96a32,32,0,0,1,32,32,32,32,0,0,1,32-32Z" opacity="0.2"/><path d="M232,48H160a40,40,0,0,0-32,16A40,40,0,0,0,96,48H24a8,8,0,0,0-8,8V200a8,8,0,0,0,8,8H96a24,24,0,0,1,24,24,8,8,0,0,0,16,0,24,24,0,0,1,24-24h72a8,8,0,0,0,8-8V56A8,8,0,0,0,232,48ZM96,192H32V64H96a24,24,0,0,1,24,24V200A39.81,39.81,0,0,0,96,192Zm128,0H160a39.81,39.81,0,0,0-24,8V88a24,24,0,0,1,24-24h64Z"/></svg>"#,
);

/// The button above the links.
pub fn button(k: &Theme) -> El {
    // The ring is a shadow in Kumo, so it lies outside the box. Rune does not run a group motion on an inert element.
    let ring = el()
        .pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
        .radius(9.0)
        .border(1.0, k.line)
        .group_border(k.hairline)
        .group_motion(COLORS, COLORS);
    row()
        .key("search-button")
        .w_full()
        .items_center()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .mb(12.0)
        .radius(8.0)
        .fill(k.control)
        .hover_group_pointer()
        .cursor(Cursor::Pointer)
        .role("button")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, k.brand)
        .unselectable()
        .on_press(open)
        .child(ring)
        .child(icon(&icons::MAGNIFYING_GLASS, 16.0).color(k.text_subtle).a11y_hidden().shrink_by(0.0))
        .child(say("Search...", type_::SM, k.text_subtle))
}

pub fn open(s: &mut State) {
    if !s.search.is_open() {
        s.search.show();
    }
}

/// Empties the field first: Kumo's dialog shows the whole list again while it fades out.
fn close(s: &mut State) {
    s.search.edit.clear();
    s.search_closing = 2;
}

/// Closes the dialog once a frame has shown the field that [`close`] emptied, and opens the page someone wants in a tab.
pub fn poll(s: &mut State, tx: &mut Tx) -> bool {
    if let Some(slug) = s.search_tab.take() {
        #[cfg(target_arch = "wasm32")]
        if let Some(url) = rune::web::current_url() {
            let _ = tx.open_url(&format!("{}#{slug}", url.split('#').next().unwrap_or_default()));
        }
        // A window has no tabs.
        #[cfg(not(target_arch = "wasm32"))]
        visit(s, slug);
    }
    if s.search_closing > 0 {
        s.search_closing -= 1;
        if s.search_closing == 0 {
            s.search.close();
            tx.animated();
        }
        tx.wake_at(tx.clock());
        return true;
    }
    false
}

/// Kumo's site loads the page anew, so the drawer is shut there.
fn visit(s: &mut State, slug: &str) {
    s.drawer = false;
    crate::goto(s, Some(slug.to_owned()));
}

pub fn dialog(s: &State, k: &Theme, layer: &mut Vec<El>) {
    let query = s.search.edit.text.as_str();
    let searching = !query.trim().is_empty();
    let found = find(query);
    let slugs: Vec<&'static str> = found.iter().map(|item| item.3).collect();
    let count = match found.len() {
        0 => String::new(),
        1 => "1 result".to_owned(),
        n => format!("{n} results"),
    };
    let mut palette = CommandPalette::new(KEY, &s.search, |s: &mut State| &mut s.search)
        .placeholder("Search docs...")
        .empty(format!("No results found for \"{query}\""))
        .footer(footer(&count, k))
        .on_new_tab(move |s: &mut State, index| {
            s.search_tab = slugs.get(index).copied();
            close(s);
        })
        .on_close(close);
    let mut group = "";
    for &(label, _, name, slug, _) in &found {
        let label = if searching { "Results" } else { label };
        if label != group {
            palette = palette.group(label);
            group = label;
        }
        palette =
            palette.result_item(ResultItem::new(name).show_arrow(false).on_press(move |s: &mut State, tx: &mut Tx| {
                close(s);
                let mods = tx.mods();
                if mods.cmd || mods.ctrl { s.search_tab = Some(slug) } else { visit(s, slug) }
            }));
    }
    palette.build(k, layer);
    // The library's rows hold one line. These have two, and a badge.
    if let Some(host) = layer.last_mut() {
        fill_rows(host, &found, query, searching, k);
        // The panel takes the height of a new list at once.
        host.children = std::mem::take(&mut host.children).into_iter().map(|e| e.frame_motion(Anim::INSTANT)).collect();
    }
}

fn fill_rows(e: &mut El, found: &[Item], query: &str, searching: bool, k: &Theme) {
    let prefix = format!("{KEY}-option-");
    if let Some(index) =
        e.key.as_deref().and_then(|key| key.strip_prefix(&prefix)).and_then(|i| i.parse::<usize>().ok())
    {
        if let Some(item) = found.get(index) {
            e.children.truncate(1);
            e.children.extend(row_content(item, query, searching, k));
        }
        return;
    }
    for child in &mut e.children {
        fill_rows(child, found, query, searching, k);
    }
}

fn row_content(&(_, kind, name, _, about): &Item, query: &str, searching: bool, k: &Theme) -> [El; 2] {
    let (picture, badge) = match kind {
        Component => (&CUBE, None),
        Block => (&STACK, Some("Block")),
        Guide => (&BOOK, Some("Guide")),
    };
    let text = |words: &str, style: TextStyle, color: Color| {
        say(words, style, color).text_highlights(marks(words, query, k)).a11y_hidden()
    };
    let name = text(name, TextStyle { weight: 500.0, ..type_::BASE }, k.text_default);
    let badge = badge.filter(|_| searching).map(|label| Badge::new(label, BadgeVariant::Neutral).build(k));
    let lines = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(row().h(21.0).items_center().gap(8.0).child(name).children(badge))
        .child(text(about, type_::SM, k.text_subtle).w_full().truncate());
    [icon(picture, 16.0).color(k.text_subtle).a11y_hidden().shrink_by(0.0), lines]
}

fn footer(count: &str, k: &Theme) -> El {
    let small = TextStyle { size: 12.0, ..type_::MONO }.lh(16.0);
    let hint = |keys: &[&str], label: &str| {
        let caps = keys.iter().map(|key| {
            row().px(6.0).py(2.0).radius(4.0).fill(k.base).border(1.0, k.hairline).border_layout().child(say(
                key,
                small,
                k.text_subtle,
            ))
        });
        row().items_center().gap(4.0).children(caps).child(say(label, type_::XS, k.text_subtle))
    };
    let hints = row().items_center().gap(16.0).children([
        hint(&["↑", "↓"], "navigate"),
        hint(&["↵"], "open"),
        hint(&["⌘↵"], "new tab"),
        hint(&["esc"], "close"),
    ]);
    row().w_full().items_center().justify_between().child(say(count, type_::XS, k.text_subtle)).child(hints)
}

/// The items for a query, best first, or all of them when it is empty. Kumo sorts with `match-sorter`.
fn find(query: &str) -> Vec<Item> {
    let query = query.trim();
    if query.is_empty() {
        return ITEMS.to_vec();
    }
    let found = sorted(ITEMS.to_vec(), query);
    if !found.is_empty() || !query.contains(char::is_whitespace) {
        return found;
    }
    query.split_whitespace().fold(ITEMS.to_vec(), sorted)
}

fn sorted(items: Vec<Item>, query: &str) -> Vec<Item> {
    let mut ranked: Vec<(u8, usize, String, Item)> = items
        .into_iter()
        .filter_map(|item| {
            let (group, _, name, slug, about) = item;
            let mut best = (0, 0, String::new());
            for (at, text) in
                [name.to_owned(), search_terms(name, slug), about.to_owned(), group.to_owned()].into_iter().enumerate()
            {
                let rank = rank(&text, query);
                if rank > best.0 {
                    best = (rank, at, text);
                }
            }
            (best.0 > 0).then_some((best.0, best.1, best.2, item))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then_with(|| compare(&a.2, &b.2)));
    ranked.into_iter().map(|found| found.3).collect()
}

/// How well a text matches, from 6 for the same text to 2 for a part of it, or 0.
fn rank(text: &str, query: &str) -> u8 {
    if text == query {
        return 6;
    }
    let (text, query) = (text.to_lowercase(), query.to_lowercase());
    if text == query {
        5
    } else if text.starts_with(&query) {
        4
    } else if text.contains(&format!(" {query}")) {
        3
    } else {
        u8::from(text.contains(&query)) * 2
    }
}

/// The name in words, and the words of its page when they differ.
fn search_terms(name: &str, slug: &str) -> String {
    let mut words = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() && words.ends_with(|last: char| last.is_ascii_lowercase()) {
            words.push(' ');
        }
        words.push(c);
    }
    match slug {
        "dropdown" | "resource-list" | "toast" => format!("{words} {}", slug.replace('-', " ")),
        _ => words,
    }
}

/// The order of JavaScript's `localeCompare` for these texts: signs come before letters, and case decides last.
fn compare(a: &str, b: &str) -> Ordering {
    let weights = |text: &str| -> Vec<(bool, char)> {
        text.chars().map(|c| (c.is_alphanumeric(), c.to_ascii_lowercase())).collect()
    };
    weights(a).cmp(&weights(b)).then_with(|| b.cmp(a))
}

/// The bytes of a text that a query matches.
fn matches(text: &str, query: &str) -> Vec<bool> {
    let text = text.to_ascii_lowercase();
    let mark = |term: &str| {
        let term = term.to_ascii_lowercase();
        let mut marked = vec![false; text.len()];
        for (start, _) in text.char_indices().filter(|&(at, _)| !term.is_empty() && text[at..].starts_with(&term)) {
            marked[start..start + term.len()].fill(true);
        }
        marked
    };
    let whole = mark(query.trim());
    if whole.contains(&true) {
        return whole;
    }
    query.split_whitespace().fold(whole, |all, term| all.iter().zip(mark(term)).map(|(a, b)| *a || b).collect())
}

/// Marks what the query matches, as Kumo's `HighlightedText` does.
fn marks(text: &str, query: &str, k: &Theme) -> Vec<TextHighlight> {
    let mut start = 0;
    let marked = matches(text, query);
    let mut marks = Vec::new();
    for part in marked.chunk_by(|a, b| a == b) {
        let end = start + part.len();
        if part[0] {
            let fill = k.warning.alpha(k.warning.a * 0.5);
            marks.push(TextHighlight::new(start..end, fill).color(k.text_default).pad(0.0).vpad(0.0).radius(4.0));
        }
        start = end;
    }
    marks
}
