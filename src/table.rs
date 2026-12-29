use std::f32::consts::FRAC_PI_2;

use rune::{Color, Cursor, DragHandler, El, GridTrack, IntoPressHandler, Phase, TxHandler, el, row};
use rune_headless as headless;

use crate::base::{On, PRESS_DOWN, PRESS_UP, focus_ring, glyph, on, press_fill_feel, pressed_tone, ringed, say};
use crate::type_::{BASE, weight};
use crate::{Theme, icons};

/// How a table sizes its columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableLayout {
    /// Columns follow their content.
    #[default]
    Auto,
    /// Columns follow their declared widths; auto columns share what is left.
    Fixed,
}

/// The edge a column sticks to inside a horizontal scroll container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StickySide {
    Left,
    Right,
}

#[derive(Clone, Copy)]
enum ColWidth {
    Auto,
    Fixed(f32),
    Share(f32),
}

#[derive(Clone, Copy)]
enum Edge {
    Start,
    Center,
    End,
}

enum Head {
    Text(String),
    Own(El),
    Check(CheckHead),
}

/// One column of a [`Table`].
pub struct Column {
    head: Head,
    width: ColWidth,
    align: Edge,
    sticky: Option<StickySide>,
    resize: Option<ResizeHandle>,
}

impl Column {
    /// A column sized by its content.
    pub fn new(title: impl Into<String>) -> Column {
        Column { head: Head::Text(title.into()), width: ColWidth::Auto, align: Edge::Start, sticky: None, resize: None }
    }

    /// A column sized by its content, with your own element as the header, such as a label with a sort button.
    pub fn el(content: El) -> Column {
        Column { head: Head::Own(content), width: ColWidth::Auto, align: Edge::Start, sticky: None, resize: None }
    }

    /// A 40-point checkbox column. Rows put a [`CheckCell`] in this column.
    pub fn check(head: CheckHead) -> Column {
        Column { head: Head::Check(head), width: ColWidth::Fixed(40.0), align: Edge::Start, sticky: None, resize: None }
    }

    /// A fixed width in points.
    pub fn width(mut self, points: f32) -> Self {
        self.width = ColWidth::Fixed(points);
        self
    }

    /// How much of the free width it takes beside the other columns.
    pub fn share(mut self, share: f32) -> Self {
        self.width = ColWidth::Share(share);
        self
    }

    /// Centres the header and cells. It has no effect on a checkbox column.
    pub fn center(mut self) -> Self {
        self.align = Edge::Center;
        self
    }

    /// Aligns to the right edge, for numbers.
    pub fn end(mut self) -> Self {
        self.align = Edge::End;
        self
    }

    /// Pins this column to the left or right edge of the horizontal scroll container.
    pub fn sticky(mut self, side: StickySide) -> Self {
        self.sticky = Some(side);
        self
    }

    /// Shows a drag handle on the header's trailing edge.
    pub fn resize(mut self, handle: ResizeHandle) -> Self {
        self.resize = Some(handle);
        self
    }
}

/// The header checkbox of a checkbox column.
pub struct CheckHead {
    checked: bool,
    mixed: bool,
    disabled: bool,
    label: String,
    toggle: Option<On<bool>>,
}

impl CheckHead {
    /// Starts an enabled head checkbox with `checked` and the label "Select all rows".
    pub fn new(checked: bool) -> CheckHead {
        CheckHead { checked, mixed: false, disabled: false, label: "Select all rows".into(), toggle: None }
    }

    /// Shows a dash: some rows are selected.
    pub fn indeterminate(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    /// Dims the checkbox and stops it from toggling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Screen readers read `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Runs with the new checked state when someone toggles the checkbox.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }
}

/// A body checkbox cell. Put it in a [`Column::check`] column.
pub struct CheckCell {
    checked: bool,
    mixed: bool,
    disabled: bool,
    label: String,
    toggle: Option<On<bool>>,
}

impl CheckCell {
    /// Starts an enabled cell checkbox with `checked` and the label "Select row".
    pub fn new(checked: bool) -> CheckCell {
        CheckCell { checked, mixed: false, disabled: false, label: "Select row".into(), toggle: None }
    }

    /// Shows a dash: some of what it stands for is on.
    pub fn indeterminate(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    /// Dims the checkbox and stops it from toggling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Screen readers read `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Runs with the new checked state when someone toggles the checkbox.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let control = check_control(self.checked, self.mixed, self.disabled, k);
        let clickable = check_target(control, self.disabled);
        checkbox(self.checked, self.mixed, self.disabled, self.label, self.toggle, clickable)
    }
}

fn checkbox(checked: bool, mixed: bool, disabled: bool, label: String, toggle: Option<On<bool>>, content: El) -> El {
    let mut e = headless::Checkbox::new(checked, content).indeterminate(mixed).label(label).disabled(disabled);
    if let Some(toggle) = toggle {
        e = e.on_toggle_handler(toggle(!checked));
    }
    let built = e.build();
    if disabled { built } else { built.press_group() }
}

fn check_target(control: El, disabled: bool) -> El {
    row()
        .w_full()
        .items_center()
        .padding(12.0)
        .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer })
        .child(control)
}

fn check_control(checked: bool, mixed: bool, disabled: bool, k: &Theme) -> El {
    let lit = checked || mixed;
    let fill = if lit { k.contrast } else { k.base };
    let icon = if mixed { &icons::MINUS_BOLD } else { &icons::CHECK_BOLD };
    let mut face =
        row().size(16.0, 16.0).center().radius(4.0).fill(fill).children(lit.then(|| glyph(icon, 12.0, k.text_inverse)));
    face = ringed(face, 1.0, if lit { k.contrast } else { k.hairline }, &[]);
    if !disabled {
        face = face.group_press().press_scale(0.92).press_fill(pressed_tone(fill)).press_motion(PRESS_DOWN, PRESS_UP);
    }
    let ring_overlay = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(4.0)
        .focus_ring(2.0, 0.0, if lit { k.contrast } else { k.brand })
        .inert()
        .a11y_hidden();
    let outer = row().size(16.0, 16.0).center().radius(4.0).child(face).child(ring_overlay);
    if disabled { outer.layer_opacity(0.5) } else { outer }
}

/// A handle that resizes a column while dragged.
#[derive(Default)]
pub struct ResizeHandle {
    drag: Option<DragHandler>,
}

impl ResizeHandle {
    /// Starts a handle that does nothing until you set [`ResizeHandle::on_resize`].
    pub fn new() -> ResizeHandle {
        ResizeHandle { drag: None }
    }

    /// Called with the horizontal drag distance since the last report.
    pub fn on_resize<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.drag = Some(DragHandler::new::<S>(move |s, drag, _| match drag.phase {
            Phase::Down => drag.data = 0.0,
            Phase::Move => {
                let delta = drag.dx - drag.data;
                drag.data = drag.dx;
                if delta != 0.0 {
                    f(s, delta);
                }
            }
            Phase::Up => {}
        }));
        self
    }

    fn build(&self, k: &Theme) -> El {
        let bar = el().size(2.0, 20.0).radius(4.0).fill(k.hairline);
        let mut e = el()
            .pin(None, Some(0.0), Some(0.0), Some(0.0))
            .w(10.0)
            .center()
            .fill(k.base)
            .cursor(Cursor::ResizeColumn)
            .unselectable()
            .role("button")
            .label("Resize column")
            .focusable(true)
            .focus_ring(2.0, 0.0, k.brand)
            .group_opacity(0.0, 1.0)
            .child(bar);
        if let Some(drag) = &self.drag {
            e = e.on_drag_handler(drag.clone());
        }
        e
    }
}

struct Row {
    cells: Vec<El>,
    selected: bool,
    press: Option<TxHandler>,
}

/// Rows and columns of data.
///
/// Keep the selected row in your app state and mark it with [`Table::selected`] on each frame.
///
/// ```
/// # use kumo_rune::{Column, Table, Text, Theme};
/// struct App { selected: usize }
/// let app = App { selected: 1 };
/// let k = Theme::light();
/// let text = |words: &str| Text::new(words).build(k);
/// let _ = Table::new("Workers", [Column::new("Name"), Column::new("Requests").end()])
///     .row([text("api"), text("120")])
///     .on_press(|s: &mut App| s.selected = 0)
///     .row([text("web"), text("80")])
///     .selected(app.selected == 1)
///     .on_press(|s: &mut App| s.selected = 1)
///     .build(k);
/// ```
pub struct Table {
    label: String,
    columns: Vec<Column>,
    rows: Vec<Row>,
    footer: Option<Vec<El>>,
    compact: bool,
    layout: TableLayout,
    sticky_header: bool,
}

impl Table {
    /// Screen readers read `label` as the table's name.
    pub fn new(label: impl Into<String>, columns: impl IntoIterator<Item = Column>) -> Table {
        Table {
            label: label.into(),
            columns: columns.into_iter().collect(),
            rows: Vec::new(),
            footer: None,
            compact: false,
            layout: TableLayout::Auto,
            sticky_header: false,
        }
    }

    /// A shorter, tinted header.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Equal-width auto columns, controlled by [`Column::width`].
    pub fn layout(mut self, layout: TableLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Keeps the header row at the top of a vertical scroll container.
    pub fn sticky_header(mut self) -> Self {
        self.sticky_header = true;
        self
    }

    /// One row, with a cell for each column.
    pub fn row(mut self, cells: impl IntoIterator<Item = El>) -> Self {
        self.rows.push(Row { cells: cells.into_iter().collect(), selected: false, press: None });
        self
    }

    /// Tints the row added last.
    pub fn selected(mut self, selected: bool) -> Self {
        if let Some(row) = self.rows.last_mut() {
            row.selected = selected;
        }
        self
    }

    /// Runs when someone presses the row added last.
    pub fn on_press<M>(mut self, press: impl IntoPressHandler<M>) -> Self {
        if let Some(row) = self.rows.last_mut() {
            row.press = Some(press.into_tx_handler());
        }
        self
    }

    /// A final row of cells, with no row tint.
    pub fn footer(mut self, cells: impl IntoIterator<Item = El>) -> Self {
        self.footer = Some(cells.into_iter().collect());
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let Table { label, columns, rows, footer, compact, layout, sticky_header } = self;
        let tracks: Vec<GridTrack> = columns
            .iter()
            .map(|c| match c.width {
                ColWidth::Fixed(w) => GridTrack::fixed(w),
                ColWidth::Share(share) => GridTrack::fr(share),
                ColWidth::Auto if layout == TableLayout::Fixed => GridTrack::new(0.0, 1.0),
                ColWidth::Auto => GridTrack::auto(),
            })
            .collect();
        let body_rows = rows.len();
        let mut grid = el().role("table").label(label).w_full().grid_columns(&tracks);
        let head_bg = if compact { k.elevated } else { k.base };
        let head_ink = if compact { k.text_strong } else { k.text_default };
        let head_py = if compact { 8.0 } else { 12.0 };
        let head_font = weight(BASE, 600.0);
        for (c, column) in columns.iter().enumerate() {
            let mut cell = match &column.head {
                Head::Check(check) => {
                    let control = check_control(check.checked, check.mixed, check.disabled, k);
                    let clickable = check_target(control, check.disabled);
                    let cb = checkbox(
                        check.checked,
                        check.mixed,
                        check.disabled,
                        check.label.clone(),
                        check.toggle.clone(),
                        clickable,
                    );
                    el().role("columnheader")
                        .fill(head_bg)
                        .border_sides([0.0, 0.0, 1.0, 0.0], k.fill)
                        .border_layout()
                        .items_center()
                        .child(cb.w_full())
                }
                Head::Text(title) => {
                    let words = say(title.clone(), head_font, head_ink);
                    let mut cell = row()
                        .items_center()
                        .px(12.0)
                        .py(head_py)
                        .fill(head_bg)
                        .border_sides([0.0, 0.0, 1.0, 0.0], k.fill)
                        .border_layout()
                        .role("columnheader")
                        .child(words);
                    cell = match column.align {
                        Edge::Start => cell,
                        Edge::Center => cell.justify_center(),
                        Edge::End => cell.justify_end(),
                    };
                    if column.resize.is_some() {
                        cell = cell.hover_group_pointer();
                    }
                    cell
                }
                Head::Own(content) => {
                    let mut cell = row()
                        .items_center()
                        .px(12.0)
                        .py(head_py)
                        .fill(head_bg)
                        .border_sides([0.0, 0.0, 1.0, 0.0], k.fill)
                        .border_layout()
                        .role("columnheader")
                        .child(content.clone());
                    cell = match column.align {
                        Edge::Start => cell,
                        Edge::Center => cell.justify_center(),
                        Edge::End => cell.justify_end(),
                    };
                    if column.resize.is_some() {
                        cell = cell.hover_group_pointer();
                    }
                    cell
                }
            };
            if let Some(side) = column.sticky {
                cell = sticky_shell(cell, side, head_bg, if column.resize.is_some() { 3 } else { 2 });
                if sticky_header {
                    cell = cell.sticky_top(0.0);
                }
            } else if sticky_header {
                cell = cell.sticky_top(0.0).paint_order(1);
            }
            if let Some(handle) = &column.resize {
                cell = cell.paint_order(if column.sticky.is_some() { 3 } else { 1 }).child(handle.build(k));
            }
            grid = grid.child(cell.grid_place(c, 1, 0, 1));
        }
        for (i, line) in rows.into_iter().enumerate() {
            let Row { cells, selected, press } = line;
            let r = i + 1;
            let bg = if selected {
                k.tint
            } else if i % 2 == 1 {
                k.elevated
            } else {
                k.base
            };
            if let Some(press) = &press {
                let row_hit = focus_ring(press_fill_feel(el().fill(bg), k.interact), k)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .press_on_return()
                    .on_press(TxHandler(press.0.clone()))
                    .grid_place(0, columns.len(), r, 1);
                grid = grid.child(row_hit);
            }
            let cell_bg = if press.is_some() { Color::TRANSPARENT } else { bg };
            let mut cells = cells.into_iter();
            for (c, column) in columns.iter().enumerate() {
                let Some(content) = cells.next() else { break };
                let cell = match &column.head {
                    Head::Check(_) => el().role("cell").fill(cell_bg).items_center().child(content.w_full()),
                    Head::Text(_) | Head::Own(_) => {
                        let mut cell = row().items_center().padding(12.0).fill(cell_bg).role("cell").child(content);
                        if press.is_some() {
                            cell = cell.unselectable();
                        }
                        cell = match column.align {
                            Edge::Start => cell,
                            Edge::Center => cell.justify_center(),
                            Edge::End => cell.justify_end(),
                        };
                        cell
                    }
                };
                let cell = match column.sticky {
                    Some(side) => sticky_shell(cell, side, bg, 1),
                    None => cell,
                };
                grid = grid.child(cell.grid_place(c, 1, r, 1));
            }
        }
        if let Some(cells) = footer {
            let r = body_rows + 1;
            let mut cells = cells.into_iter();
            for (c, column) in columns.iter().enumerate() {
                let Some(content) = cells.next() else { break };
                let mut cell = row().items_center().padding(12.0).fill(Color::TRANSPARENT).role("cell").child(content);
                cell = match column.align {
                    Edge::Start => cell,
                    Edge::Center => cell.justify_center(),
                    Edge::End => cell.justify_end(),
                };
                grid = grid.child(cell.grid_place(c, 1, r, 1));
            }
        }
        grid
    }
}

fn sticky_shell(mut cell: El, side: StickySide, bg: Color, order: i16) -> El {
    let fade = match side {
        StickySide::Right => row()
            .pin(Some(-24.0), Some(0.0), None, Some(0.0))
            .w(24.0)
            .linear_gradient(FRAC_PI_2, [(0.0, bg.alpha(0.0)), (1.0, bg)])
            .inert(),
        StickySide::Left => row()
            .pin(None, Some(0.0), Some(-24.0), Some(0.0))
            .w(24.0)
            .linear_gradient(-FRAC_PI_2, [(0.0, bg.alpha(0.0)), (1.0, bg)])
            .inert(),
    };
    cell = match side {
        StickySide::Left => cell.sticky_left(0.0),
        StickySide::Right => cell.sticky_right(0.0),
    };
    cell.paint_order(order).fill(bg).child(fade)
}
