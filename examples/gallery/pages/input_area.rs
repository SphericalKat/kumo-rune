use kumo_rune::type_::{BASE, SM};
use kumo_rune::{Field, InputArea, Label, Size, Theme};
use rune::{El, Span, TextEdit, col, rich, row};

use super::Demos;

// code: Element Label
fn weight(style: rune::TextStyle, weight: f32) -> rune::TextStyle {
    rune::TextStyle { weight, ..style }
}
// end

pub struct State {
    // code: Basic
    basic: TextEdit,
    // end
    // code: With Label
    with_label: TextEdit,
    // end
    // code: Rows
    row_two: TextEdit,
    row_four: TextEdit,
    row_eight: TextEdit,
    // end
    // code: Error String
    error_string: TextEdit,
    // end
    // code: Error Object
    error_object: TextEdit,
    // end
    // code: Sizes
    size_xs: TextEdit,
    size_sm: TextEdit,
    size_base: TextEdit,
    size_lg: TextEdit,
    // end
    // code: Disabled
    disabled: TextEdit,
    // end
    // code: Auto Resize
    auto: TextEdit,
    // end
    // code: Bare
    bare: TextEdit,
    // end
    // code: Optional Field
    optional: TextEdit,
    // end
    // code: Label Tooltip
    tooltip: TextEdit,
    // end
    // code: Element Label
    node_label: TextEdit,
    // end
    // code: Error Content
    error_content: TextEdit,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            basic: TextEdit::default(),
            with_label: TextEdit::default(),
            row_two: TextEdit::default(),
            row_four: TextEdit::default(),
            row_eight: TextEdit::default(),
            error_string: TextEdit::new("Hi"),
            error_object: TextEdit::new("Bad"),
            size_xs: TextEdit::default(),
            size_sm: TextEdit::default(),
            size_base: TextEdit::default(),
            size_lg: TextEdit::default(),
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

// code: Error Content
/// An error message with one word in bold, as the Kumo page writes it.
fn message(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let full = format!("{before}{strong}{after}");
    let start = before.len();
    rich(full, vec![Span::new(start, start + strong.len()).weight(700.0)])
        .font(SM.lh(13.0 * 1.375))
        .color(k.text_danger)
        .wrap()
}
// end

// code: Element Label
fn rich_label(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let start = before.len();
    let end = start + strong.len();
    let full = format!("{before}{strong}{after}");
    let style = weight(BASE, 500.0);
    rich(full, vec![Span::new(start, end).weight(700.0)])
        .font(style)
        .color(k.text_default)
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = Field::new(
        "Description",
        InputArea::new(&s.pages.input_area.basic)
            .placeholder("Enter a description...")
            .label("Description")
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.basic)
            .build(k),
    )
    .description("Provide details about your project")
    .build(k);
    // end

    // code: With Label
    let with_label = Field::new(
        "Bio",
        InputArea::new(&s.pages.input_area.with_label)
            .placeholder("Tell us about yourself")
            .label("Bio")
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.with_label)
            .build(k),
    )
    .description("Max 500 characters")
    .build(k);
    // end

    // code: Rows
    let two_rows = Field::new(
        "2 rows",
        InputArea::new(&s.pages.input_area.row_two)
            .placeholder("Small area")
            .label("2 rows")
            .rows(2)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.row_two)
            .build(k),
    )
    .build(k);
    let four_rows = Field::new(
        "4 rows (default)",
        InputArea::new(&s.pages.input_area.row_four)
            .placeholder("Medium area")
            .label("4 rows (default)")
            .rows(4)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.row_four)
            .build(k),
    )
    .build(k);
    let eight_rows = Field::new(
        "8 rows",
        InputArea::new(&s.pages.input_area.row_eight)
            .placeholder("Large area")
            .label("8 rows")
            .rows(8)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.row_eight)
            .build(k),
    )
    .build(k);
    let rows = col().w_fit().gap(16.0).child(two_rows).child(four_rows).child(eight_rows);
    // end

    // code: Error String
    let error_string = Field::new(
        "Message",
        InputArea::new(&s.pages.input_area.error_string)
            .placeholder("Enter your message")
            .label("Message")
            .invalid(true)
            .read_only(true)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.error_string)
            .build(k),
    )
    .error("Message must be at least 10 characters")
    .build(k);
    // end

    // code: Error Object
    let error_object = Field::new(
        "Feedback",
        InputArea::new(&s.pages.input_area.error_object)
            .label("Feedback")
            .invalid(true)
            .read_only(true)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.error_object)
            .build(k),
    )
    .build(k);
    // end

    // code: Sizes
    let xs = InputArea::new(&s.pages.input_area.size_xs)
        .placeholder("Extra small textarea")
        .label("Extra Small")
        .size(Size::Xs)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_area.size_xs)
        .build(k);
    let sm = InputArea::new(&s.pages.input_area.size_sm)
        .placeholder("Small textarea")
        .label("Small")
        .size(Size::Sm)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_area.size_sm)
        .build(k);
    let base = InputArea::new(&s.pages.input_area.size_base)
        .placeholder("Base textarea (default)")
        .label("Base")
        .size(Size::Base)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_area.size_base)
        .build(k);
    let lg = InputArea::new(&s.pages.input_area.size_lg)
        .placeholder("Large textarea")
        .label("Large")
        .size(Size::Lg)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_area.size_lg)
        .build(k);
    let sizes = col()
        .w_fit()
        .gap(16.0)
        .child(Field::new("Extra Small", xs).build(k))
        .child(Field::new("Small", sm).build(k))
        .child(Field::new("Base", base).build(k))
        .child(Field::new("Large", lg).build(k));
    // end

    // code: Disabled
    let disabled = Field::new(
        "Disabled field",
        InputArea::new(&s.pages.input_area.disabled)
            .placeholder("Cannot edit")
            .label("Disabled field")
            .disabled(true)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.disabled)
            .build(k),
    )
    .build(k);
    // end

    // code: Auto Resize
    let auto_resize = Field::new(
        "Configuration value",
        InputArea::new(&s.pages.input_area.auto)
            .label("Configuration value")
            .auto_resize(true)
            .min_rows(2)
            .max_rows(8)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.auto)
            .build(k),
    )
    .description("Resizes vertically with content size, up to 8 rows")
    .build(k);
    // end

    // code: Bare
    let bare = InputArea::new(&s.pages.input_area.bare)
        .placeholder("Add notes...")
        .label("Notes")
        .rows(3)
        .ui(&s.ui)
        .on_edit(|s: &mut crate::State| &mut s.pages.input_area.bare)
        .build(k);
    // end

    // code: Optional Field
    let optional = Field::new(
        "Additional Notes",
        InputArea::new(&s.pages.input_area.optional)
            .placeholder("Any additional information...")
            .label("Additional Notes")
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.optional)
            .build(k),
    )
    .required(false)
    .build(k);
    // end

    // code: Label Tooltip
    let label_tooltip = Field::new(
        "Worker Script",
        InputArea::new(&s.pages.input_area.tooltip)
            .placeholder("export default { async fetch(request) { ... } }")
            .label("Worker Script")
            .rows(4)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.tooltip)
            .build(k),
    )
    .label_tooltip(&s.ui, layer, "area-label-tooltip", "Enter your Cloudflare Worker script code here")
    .build(k);
    // end

    // code: Element Label
    let label_content = row().items_center().gap(4.0).child(rich_label("Notes for ", "review", "", k));
    let element_label = Field::with_label(
        Label::new("").content(label_content),
        InputArea::new(&s.pages.input_area.node_label)
            .placeholder("Add notes for the reviewer...")
            .label("Notes for review")
            .rows(3)
            .ui(&s.ui)
            .on_edit(|s: &mut crate::State| &mut s.pages.input_area.node_label)
            .build(k),
    )
    .build(k);
    // end

    // code: Error Content
    let error_content = col().w(320.0).child(
        Field::new(
            "Notes",
            InputArea::new(&s.pages.input_area.error_content)
                .label("Notes")
                .placeholder("Write…")
                .error(message("Too ", "short", ".", k))
                .ui(&s.ui)
                .on_edit(|s: &mut crate::State| &mut s.pages.input_area.error_content)
                .build(k),
        )
        .build(k),
    );
    // end

    vec![
        ("Basic", col().w_fit().child(basic)),
        ("With Label", col().w_fit().child(with_label)),
        ("Rows", col().w_fit().child(rows)),
        ("Error String", col().w_fit().child(error_string)),
        ("Error Object", col().w_fit().child(error_object)),
        ("Sizes", col().w_fit().child(sizes)),
        ("Disabled", col().w_fit().child(disabled)),
        ("Auto Resize", col().w_fit().child(auto_resize)),
        ("Bare", bare),
        ("Optional Field", col().w_fit().child(optional)),
        ("Label Tooltip", col().w_fit().child(label_tooltip)),
        ("Element Label", col().w_fit().child(element_label)),
        ("Error Content", col().w_fit().child(error_content)),
    ]
}
