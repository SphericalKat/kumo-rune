use kumo_rune::type_::{BASE, SM};
use kumo_rune::{Field, InputArea, Label, Size, Theme};
use rune::{El, Span, TextEdit, col, rich, row};

use super::Demos;

fn weight(style: rune::TextStyle, weight: f32) -> rune::TextStyle {
    rune::TextStyle { weight, ..style }
}

pub struct State {
    basic: TextEdit,
    with_label: TextEdit,
    rows: [TextEdit; 3],
    error_string: TextEdit,
    error_object: TextEdit,
    sizes: [TextEdit; 4],
    disabled: TextEdit,
    auto: TextEdit,
    bare: TextEdit,
    optional: TextEdit,
    tooltip: TextEdit,
    node_label: TextEdit,
    error_content: TextEdit,
}

impl Default for State {
    fn default() -> State {
        State {
            basic: TextEdit::default(),
            with_label: TextEdit::default(),
            rows: Default::default(),
            error_string: TextEdit::new("Hi"),
            error_object: TextEdit::new("Bad"),
            sizes: Default::default(),
            disabled: TextEdit::default(),
            auto: TextEdit::new("Review the configuration changes.\n\nAdd follow-up notes here.\n\n"),
            bare: TextEdit::default(),
            optional: TextEdit::default(),
            tooltip: TextEdit::default(),
            node_label: TextEdit::default(),
            error_content: TextEdit::default(),
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.input_area
}

/// An error message with one word in bold, as the Kumo page writes it.
fn message(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let full = format!("{before}{strong}{after}");
    let start = before.len();
    rich(full, vec![Span::new(start, start + strong.len()).weight(700.0)])
        .font(SM.lh(13.0 * 1.375))
        .color(k.text_danger)
        .wrap()
}

fn rich_label(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let start = before.len();
    let end = start + strong.len();
    let full = format!("{before}{strong}{after}");
    let style = weight(BASE, 500.0);
    rich(full, vec![Span::new(start, end).weight(700.0)])
        .font(style)
        .color(k.text_default)
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.input_area;
    let mut out: Demos = Vec::new();

    // 0 Basic
    let control = InputArea::new(&page.basic)
        .placeholder("Enter a description...")
        .label("Description")
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).basic)
        .build(k);
    out.push(("Basic", Field::new("Description", control).description("Provide details about your project").build(k)));

    // 1 With Label
    let control = InputArea::new(&page.with_label)
        .placeholder("Tell us about yourself")
        .label("Bio")
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).with_label)
        .build(k);
    out.push(("With Label", Field::new("Bio", control).description("Max 500 characters").build(k)));

    // 2 Rows
    let specs = [("2 rows", "Small area", 2usize), ("4 rows (default)", "Medium area", 4), ("8 rows", "Large area", 8)];
    let rows: Vec<El> = specs
        .iter()
        .enumerate()
        .map(|(i, (name, ph, n))| {
            let edit = &page.rows[i];
            let area = match i {
                0 => InputArea::new(edit).on_edit(|s| &mut state(s).rows[0]),
                1 => InputArea::new(edit).on_edit(|s| &mut state(s).rows[1]),
                _ => InputArea::new(edit).on_edit(|s| &mut state(s).rows[2]),
            };
            let c = area.placeholder(*ph).label(*name).rows(*n).ui(&s.ui).build(k);
            Field::new(*name, c).build(k)
        })
        .collect();
    out.push(("Rows", col().w_fit().gap(16.0).children(rows)));

    // 3 Error String
    let control = InputArea::new(&page.error_string)
        .placeholder("Enter your message")
        .label("Message")
        .invalid(true)
        .read_only(true)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).error_string)
        .build(k);
    out.push(("Error String", Field::new("Message", control).error("Message must be at least 10 characters").build(k)));

    // 4 Error Object
    let control = InputArea::new(&page.error_object)
        .label("Feedback")
        .invalid(true)
        .read_only(true)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).error_object)
        .build(k);
    out.push(("Error Object", Field::new("Feedback", control).build(k)));

    // 5 Sizes
    let names = ["Extra Small", "Small", "Base", "Large"];
    let placeholders = ["Extra small textarea", "Small textarea", "Base textarea (default)", "Large textarea"];
    let sizes = [Size::Xs, Size::Sm, Size::Base, Size::Lg];
    let size_fields: Vec<El> = sizes
        .iter()
        .enumerate()
        .map(|(i, &size)| {
            let edit = &page.sizes[i];
            let area = match i {
                0 => InputArea::new(edit).on_edit(|s| &mut state(s).sizes[0]),
                1 => InputArea::new(edit).on_edit(|s| &mut state(s).sizes[1]),
                2 => InputArea::new(edit).on_edit(|s| &mut state(s).sizes[2]),
                _ => InputArea::new(edit).on_edit(|s| &mut state(s).sizes[3]),
            };
            let c = area.placeholder(placeholders[i]).label(names[i]).size(size).ui(&s.ui).build(k);
            Field::new(names[i], c).build(k)
        })
        .collect();
    out.push(("Sizes", col().w_fit().gap(16.0).children(size_fields)));

    // 6 Disabled
    let control = InputArea::new(&page.disabled)
        .placeholder("Cannot edit")
        .label("Disabled field")
        .disabled(true)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).disabled)
        .build(k);
    out.push(("Disabled", Field::new("Disabled field", control).build(k)));

    // 7 Auto Resize
    let control = InputArea::new(&page.auto)
        .label("Configuration value")
        .auto_resize(true)
        .min_rows(2)
        .max_rows(8)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).auto)
        .build(k);
    out.push((
        "Auto Resize",
        Field::new("Configuration value", control)
            .description("Resizes vertically with content size, up to 8 rows")
            .build(k),
    ));

    // 8 Bare
    let control = InputArea::new(&page.bare)
        .placeholder("Add notes...")
        .label("Notes")
        .rows(3)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).bare)
        .build(k);
    out.push(("Bare", control));

    // 9 Optional Field
    let control = InputArea::new(&page.optional)
        .placeholder("Any additional information...")
        .label("Additional Notes")
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).optional)
        .build(k);
    out.push(("Optional Field", Field::new("Additional Notes", control).required(false).build(k)));

    // 10 Label Tooltip
    let control = InputArea::new(&page.tooltip)
        .placeholder("export default { async fetch(request) { ... } }")
        .label("Worker Script")
        .rows(4)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).tooltip)
        .build(k);
    out.push((
        "Label Tooltip",
        Field::new("Worker Script", control)
            .label_tooltip(&s.ui, layer, "area-label-tooltip", "Enter your Cloudflare Worker script code here")
            .build(k),
    ));

    // 11 React Node Label
    let control = InputArea::new(&page.node_label)
        .placeholder("Add notes for the reviewer...")
        .label("Notes for review")
        .rows(3)
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).node_label)
        .build(k);
    let l = row().items_center().gap(4.0).child(rich_label("Notes for ", "review", "", k));
    out.push(("React Node Label", Field::with_label(Label::new("").content(l), control).build(k)));

    // 12 Error Content
    let control = InputArea::new(&page.error_content)
        .label("Notes")
        .placeholder("Write…")
        .error(message("Too ", "short", ".", k))
        .ui(&s.ui)
        .on_edit(|s| &mut state(s).error_content)
        .build(k);
    let control = Field::new("Notes", control).build(k);
    out.push(("Error Content", col().w(320.0).child(control)));

    // A field fills its parent, so each field demo hugs its content, as the stage did before. The bare area keeps its width.
    out.into_iter().map(|(name, demo)| (name, if name == "Bare" { demo } else { col().w_fit().child(demo) })).collect()
}
