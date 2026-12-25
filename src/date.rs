use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, Curve, Easing, El, Key, KeyEvent, KeyHandler, StateAccess, Transition, Tx,
    TxHandler, col, el, row,
};
use rune_headless::{CalendarDay, CalendarMonth, DateRange, DateValue, Lens, MonthGrid, Weekday};

use crate::base::{SHADOW_LG, focus_ring, glyph, ringed, say, still};
use crate::type_::{BASE, XS, tabular, weight};
use crate::ui::lens;
use crate::{Theme, icons};

const CELL: f32 = 32.0;
const CELL_W: f32 = 36.0;
const MONTH_GAP: f32 = 16.0;
/// The easing react-day-picker uses for its month and caption change: CSS `ease-out`.
const SLIDE_EASE: Easing = Easing::cubic(0.0, 0.0, 0.58, 1.0);

/// How many dates someone chooses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateMode {
    #[default]
    Single,
    Multiple,
    Range,
}

/// What the calendar header shows: a month title, or dropdowns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaptionLayout {
    #[default]
    Label,
    Dropdown,
    DropdownMonths,
    DropdownYears,
}

/// Where the previous and next buttons sit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavLayout {
    #[default]
    After,
    Around,
}

#[derive(Clone, Debug, PartialEq)]
struct Slide {
    stamp: u64,
    months: Vec<CalendarMonth>,
    dir: i8,
}

/// The selected dates and displayed month of a [`DatePicker`].
#[derive(Clone, Debug, PartialEq)]
pub struct DatePickerState {
    mode: DateMode,
    view: CalendarMonth,
    focused: DateValue,
    selected: Option<DateValue>,
    many: Vec<DateValue>,
    range: Option<DateRange>,
    anchor: Option<DateValue>,
    stamp: u64,
    slide: Option<Slide>,
    menu: Option<(usize, u8)>,
}

impl Default for DatePickerState {
    fn default() -> DatePickerState {
        DatePickerState::new(None)
    }
}

const ANCHOR: DateValue = match DateValue::new(2026, 1, 1) {
    Some(d) => d,
    None => unreachable!(),
};

impl DatePickerState {
    /// A single-date picker with `selected`, opening on its month.
    pub fn new(selected: Option<DateValue>) -> DatePickerState {
        DatePickerState::with_focus(selected, selected.unwrap_or(ANCHOR))
    }

    /// A single-date picker showing `year`/`month`.
    pub fn for_month(year: i32, month: u8) -> DatePickerState {
        DatePickerState::with_focus(None, month_start(year, month))
    }

    /// A single-date picker with a separate focused day.
    pub fn with_focus(selected: Option<DateValue>, focused: DateValue) -> DatePickerState {
        DatePickerState {
            mode: DateMode::Single,
            view: CalendarMonth::from_date(focused),
            focused,
            selected,
            many: Vec::new(),
            range: None,
            anchor: None,
            stamp: 0,
            slide: None,
            menu: None,
        }
    }

    /// A range picker, opening on the first selected day.
    pub fn new_range(selected: Option<DateRange>) -> DatePickerState {
        let normalized = selected.map(DateRange::normalized);
        DatePickerState::with_range_focus(normalized, normalized.map_or(ANCHOR, |r| r.start))
    }

    /// A range picker showing `year`/`month`.
    pub fn for_month_range(year: i32, month: u8) -> DatePickerState {
        DatePickerState::with_range_focus(None, month_start(year, month))
    }

    /// A range picker with a separate focused day.
    pub fn with_range_focus(selected: Option<DateRange>, focused: DateValue) -> DatePickerState {
        DatePickerState {
            mode: DateMode::Range,
            view: CalendarMonth::from_date(focused),
            focused,
            selected: None,
            many: Vec::new(),
            range: selected.map(DateRange::normalized),
            anchor: None,
            stamp: 0,
            slide: None,
            menu: None,
        }
    }

    /// A multiple-date picker with the given dates chosen.
    pub fn new_multiple(selected: Vec<DateValue>) -> DatePickerState {
        let focused = selected.first().copied().unwrap_or(ANCHOR);
        DatePickerState::with_multiple_focus(selected, focused)
    }

    /// A multiple-date picker showing `year`/`month`.
    pub fn for_month_multiple(year: i32, month: u8) -> DatePickerState {
        DatePickerState::with_multiple_focus(Vec::new(), month_start(year, month))
    }

    /// A multiple-date picker with a separate focused day.
    pub fn with_multiple_focus(selected: Vec<DateValue>, focused: DateValue) -> DatePickerState {
        DatePickerState {
            mode: DateMode::Multiple,
            view: CalendarMonth::from_date(focused),
            focused,
            selected: None,
            many: selected,
            range: None,
            anchor: None,
            stamp: 0,
            slide: None,
            menu: None,
        }
    }

    pub fn mode(&self) -> DateMode {
        self.mode
    }

    /// The displayed month.
    pub fn view_month(&self) -> CalendarMonth {
        self.view
    }

    /// The roving day that holds the Tab stop.
    pub fn focused(&self) -> DateValue {
        self.focused
    }

    /// The chosen day in single mode.
    pub fn selected(&self) -> Option<DateValue> {
        self.selected
    }

    /// The chosen days in multiple mode.
    pub fn selected_dates(&self) -> &[DateValue] {
        &self.many
    }

    /// The chosen range in range mode.
    pub fn selected_range(&self) -> Option<DateRange> {
        self.range
    }

    /// The first click of a range waiting for its second day.
    pub fn range_anchor(&self) -> Option<DateValue> {
        self.anchor
    }

    pub fn is_range_mode(&self) -> bool {
        self.mode == DateMode::Range
    }

    /// Replaces the chosen day and moves to its month.
    pub fn set_selected(&mut self, date: Option<DateValue>) {
        self.selected = date;
        if let Some(d) = date {
            self.focus_date(d);
        }
    }

    /// Replaces the chosen days.
    pub fn set_selected_dates(&mut self, dates: Vec<DateValue>) {
        self.many = dates;
    }

    /// Replaces the chosen range and moves to its first day.
    pub fn set_selected_range(&mut self, range: Option<DateRange>) {
        self.range = range.map(DateRange::normalized);
        self.anchor = None;
        if let Some(r) = self.range {
            self.focus_date(r.start);
        }
    }

    /// Shows `year`/`month`, keeping the focused day of the month where it fits.
    pub fn set_view_month(&mut self, year: i32, month: u8) {
        let y = year.clamp(1, 9999);
        let m = month.clamp(1, 12);
        let day = self.focused.day().min(DateValue::days_in_month(y, m));
        self.view = CalendarMonth { year: y, month: m };
        if let Some(d) = DateValue::new(y, m, day) {
            self.focused = d;
        }
        self.stamp += 1;
        self.slide = None;
        self.menu = None;
    }

    /// Moves the roving focus to `date`, showing its month.
    pub fn focus_date(&mut self, date: DateValue) {
        self.view = CalendarMonth::from_date(date);
        self.focused = date;
    }

    fn navigate(&mut self, delta: i32, months: usize, start: Option<CalendarMonth>, end: Option<CalendarMonth>) {
        let Some(raw) = self.view.add_months(delta) else { return };
        let target = clamp_month(raw, start, end);
        if target == self.view {
            return;
        }
        self.turn_to(target, months, start, end);
    }

    fn show(&mut self, target: CalendarMonth, months: usize, start: Option<CalendarMonth>, end: Option<CalendarMonth>) {
        let target = clamp_month(target, start, end);
        if target == self.view {
            self.menu = None;
            return;
        }
        self.turn_to(target, months, start, end);
    }

    fn turn_to(&mut self, target: CalendarMonth, months: usize, _start: Option<CalendarMonth>, _end: Option<CalendarMonth>) {
        self.slide = Some(Slide {
            stamp: self.stamp,
            months: visible_months(self.view, months),
            dir: if target > self.view { 1 } else { -1 },
        });
        self.stamp += 1;
        self.view = target;
        self.menu = None;
        let shown = visible_months(self.view, months);
        if !shown.iter().any(|m| m.year == self.focused.year() && m.month == self.focused.month()) {
            let day = self.focused.day().min(DateValue::days_in_month(target.year, target.month));
            self.focused = DateValue::new(target.year, target.month, day).unwrap_or_else(|| target.first_day());
        }
    }

    fn show_date(&mut self, date: DateValue, months: usize) {
        let shown = visible_months(self.view, months);
        if shown.iter().any(|m| m.year == date.year() && m.month == date.month()) {
            return;
        }
        self.view = CalendarMonth::from_date(date);
        self.menu = None;
        self.slide = None;
    }
}

fn month_start(year: i32, month: u8) -> DateValue {
    DateValue::new(year, month, 1).unwrap_or(ANCHOR_FALLBACK)
}

const ANCHOR_FALLBACK: DateValue = ANCHOR;

fn clamp_month(m: CalendarMonth, start: Option<CalendarMonth>, end: Option<CalendarMonth>) -> CalendarMonth {
    match (start, end) {
        (Some(s), _) if m < s => s,
        (_, Some(e)) if m > e => e,
        _ => m,
    }
}

fn visible_months(view: CalendarMonth, count: usize) -> Vec<CalendarMonth> {
    (0..count.clamp(1, 12)).filter_map(|i| view.add_months(i as i32)).collect()
}

fn rows_for(month: CalendarMonth, fixed_weeks: bool) -> usize {
    if fixed_weeks {
        return 6;
    }
    let grid = MonthGrid::build(month, Weekday::Sunday);
    let rows = grid.weeks.iter().filter(|week| week.iter().flatten().any(|d| d.in_month)).count();
    rows.max(1)
}

fn grid_height(rows: usize) -> f32 {
    20.0 + rows as f32 * 40.0
}

fn pane_height(rows: usize) -> f32 {
    44.0 + grid_height(rows)
}

fn week_number(date: DateValue) -> u32 {
    let year = date.year();
    let jan1 = DateValue::new(year, 1, 1).unwrap_or(date);
    let start = jan1.add_days(-(jan1.weekday().num_days_from_sunday() as i32)).unwrap_or(jan1);
    let days = start.days_until(date);
    (days.div_euclid(7) + 1) as u32
}

type Cb<T> = Rc<dyn Fn(StateAccess<'_>, T)>;

fn erase<S: 'static, T: 'static>(f: impl Fn(&mut S, T) + 'static) -> Cb<T> {
    Rc::new(move |s, value| f(s.downcast::<S>(), value))
}

#[derive(Clone)]
struct Ctx {
    lens: Lens<DatePickerState>,
    on_select: Option<Cb<DateValue>>,
    on_range: Option<Cb<DateRange>>,
    on_many: Option<Cb<Vec<DateValue>>>,
    unavailable: Option<Rc<dyn Fn(DateValue) -> bool>>,
    min_date: Option<DateValue>,
    max_date: Option<DateValue>,
    min_count: Option<u32>,
    max_count: Option<u32>,
    months: usize,
    start_month: Option<CalendarMonth>,
    end_month: Option<CalendarMonth>,
    today: Option<DateValue>,
    key: String,
}

impl Ctx {
    fn disabled(&self, date: DateValue) -> bool {
        self.min_date.is_some_and(|min| date < min)
            || self.max_date.is_some_and(|max| date > max)
            || self.unavailable.as_ref().is_some_and(|f| f(date))
    }

    fn select(&self, mut s: StateAccess<'_>, date: DateValue) {
        if self.disabled(date) {
            return;
        }
        let st = (self.lens)(s.reborrow());
        st.focused = date;
        st.menu = None;
        match st.mode {
            DateMode::Single => {
                st.selected = Some(date);
                st.show_date(date, self.months);
                if let Some(cb) = &self.on_select {
                    cb(s, date);
                }
            }
            DateMode::Multiple => {
                if let Some(at) = st.many.iter().position(|d| *d == date) {
                    st.many.remove(at);
                } else if self.max_count.is_none_or(|max| st.many.len() < max as usize) {
                    st.many.push(date);
                } else {
                    return;
                }
                let dates = st.many.clone();
                if let Some(cb) = &self.on_many {
                    cb(s, dates);
                }
            }
            DateMode::Range => {
                let range = if let Some(anchor) = st.anchor.take() {
                    let nights = anchor.days_until(date).abs();
                    let ok = self.min_count.is_none_or(|min| nights >= i64::from(min))
                        && self.max_count.is_none_or(|max| nights <= i64::from(max));
                    if ok {
                        DateRange::new(anchor, date)
                    } else {
                        st.anchor = Some(date);
                        DateRange::single(date)
                    }
                } else {
                    st.anchor = Some(date);
                    DateRange::single(date)
                };
                st.range = Some(range);
                st.show_date(date, self.months);
                if let Some(cb) = &self.on_range {
                    cb(s, range);
                }
            }
        }
    }

    fn focus_day(&self, s: StateAccess<'_>, tx: &mut Tx, date: DateValue, moved: bool) {
        let st = (self.lens)(s);
        st.focused = date;
        if moved {
            self.ensure_visible(st, date);
        }
        tx.focus(self.day_key(date), true);
    }

    fn ensure_visible(&self, st: &mut DatePickerState, date: DateValue) {
        let target = CalendarMonth::from_date(date);
        let shown = visible_months(st.view, self.months);
        if shown.iter().any(|m| *m == target) {
            return;
        }
        let raw = if target < st.view {
            target
        } else {
            target.add_months(-((self.months.max(1) - 1) as i32)).unwrap_or(target)
        };
        let next = clamp_month(raw, self.start_month, self.end_month);
        if next != st.view {
            st.slide = Some(Slide {
                stamp: st.stamp,
                months: shown,
                dir: if next > st.view { 1 } else { -1 },
            });
            st.stamp += 1;
            st.view = next;
        }
    }

    fn day_key(&self, date: DateValue) -> String {
        format!("{}-day-{:04}-{:02}-{:02}", self.key, date.year(), date.month(), date.day())
    }

    fn key_next(&self, s: StateAccess<'_>, delta: i32) {
        let st = (self.lens)(s);
        st.navigate(delta, self.months, self.start_month, self.end_month);
    }

    fn can_prev(&self, view: CalendarMonth) -> bool {
        view.add_months(-1).is_some_and(|m| self.start_month.is_none_or(|start| m >= start))
    }

    fn can_next(&self, view: CalendarMonth) -> bool {
        view.add_months(1).is_some_and(|m| {
            let last = m.add_months((self.months.max(1) - 1) as i32);
            last.is_some_and(|last| self.end_month.is_none_or(|end| last <= end))
        })
    }

    fn key_move(&self, s: StateAccess<'_>, tx: &mut Tx, from: DateValue, ev: &KeyEvent) -> bool {
        let date = match ev.key {
            Key::Left => step_day(from, -1, self),
            Key::Right => step_day(from, 1, self),
            Key::Up => step_day(from, -7, self),
            Key::Down => step_day(from, 7, self),
            Key::Home => week_edge(from, false, self),
            Key::End => week_edge(from, true, self),
            Key::PageUp | Key::PageDown => {
                let delta = if ev.key == Key::PageUp { -1 } else { 1 };
                let years = if ev.mods.shift { 12 } else { 1 };
                let base = from.add_months(delta * years);
                let (y, m) = base.map_or((from.year(), from.month()), |d| (d.year(), d.month()));
                let day = from.day().min(DateValue::days_in_month(y, m));
                base.and_then(|d| DateValue::new(d.year(), d.month(), day)).map(|d| clamp_date(d, self))
            }
            _ => None,
        };
        let Some(date) = date else { return false };
        self.focus_day(s, tx, date, true);
        true
    }
}

fn clamp_date(date: DateValue, ctx: &Ctx) -> DateValue {
    let mut d = date;
    if let Some(min) = ctx.min_date {
        if d < min {
            d = min;
        }
    }
    if let Some(max) = ctx.max_date {
        if d > max {
            d = max;
        }
    }
    d
}

fn step_day(from: DateValue, delta: i32, ctx: &Ctx) -> Option<DateValue> {
    let mut date = clamp_date(from.add_days(delta)?, ctx);
    for _ in 0..400 {
        if !ctx.disabled(date) {
            return Some(date);
        }
        let next = date.add_days(delta.signum())?;
        let clamped = clamp_date(next, ctx);
        if clamped == date {
            break;
        }
        date = clamped;
    }
    Some(date)
}

fn week_edge(from: DateValue, end: bool, ctx: &Ctx) -> Option<DateValue> {
    let wd = from.weekday().num_days_from_sunday() as i32;
    let delta = if end { 6 - wd } else { -wd };
    Some(clamp_date(from.add_days(delta)?, ctx))
}

/// A calendar month where someone chooses a day, days, or a range of days.
///
/// The mode comes from the state: [`DatePickerState::new`] for one day, [`DatePickerState::new_multiple`] for several,
/// [`DatePickerState::new_range`] for a range.
pub struct DatePicker {
    ctx: Ctx,
    state: DatePickerState,
    footer: Option<El>,
    caption_layout: CaptionLayout,
    nav_layout: NavLayout,
    show_outside_days: Option<bool>,
    fixed_weeks: bool,
    week_numbers: bool,
    pad: f32,
}

impl DatePicker {
    /// `access` reaches the [`DatePickerState`] in your state.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &DatePickerState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut DatePickerState + 'static,
    ) -> DatePicker {
        let key = key.into();
        DatePicker {
            ctx: Ctx {
                lens: lens(access),
                on_select: None,
                on_range: None,
                on_many: None,
                unavailable: None,
                min_date: None,
                max_date: None,
                min_count: None,
                max_count: None,
                months: 1,
                start_month: None,
                end_month: None,
                today: None,
                key,
            },
            state: state.clone(),
            footer: None,
            caption_layout: CaptionLayout::Label,
            nav_layout: NavLayout::After,
            show_outside_days: None,
            fixed_weeks: false,
            week_numbers: false,
            pad: 0.0,
        }
    }

    /// Marks today.
    pub fn today(mut self, date: DateValue) -> Self {
        self.ctx.today = Some(date);
        self
    }

    /// The first and last days someone can choose.
    pub fn between(mut self, first: DateValue, last: DateValue) -> Self {
        self.ctx.min_date = Some(first);
        self.ctx.max_date = Some(last);
        self
    }

    /// Days that no one can choose.
    pub fn unavailable(mut self, f: impl Fn(DateValue) -> bool + 'static) -> Self {
        self.ctx.unavailable = Some(Rc::new(f));
        self
    }

    /// The fewest nights of a range, or the fewest days of a multiple selection.
    pub fn min(mut self, count: u32) -> Self {
        self.ctx.min_count = Some(count);
        self
    }

    /// The most nights of a range, or the most days of a multiple selection.
    pub fn max(mut self, count: u32) -> Self {
        self.ctx.max_count = Some(count);
        self
    }

    /// Months shown side by side.
    pub fn months(mut self, count: usize) -> Self {
        self.ctx.months = count.clamp(1, 12);
        self
    }

    /// The earliest month the calendar shows.
    pub fn start_month(mut self, date: DateValue) -> Self {
        self.ctx.start_month = Some(CalendarMonth::from_date(date));
        self
    }

    /// The latest month the calendar shows.
    pub fn end_month(mut self, date: DateValue) -> Self {
        self.ctx.end_month = Some(CalendarMonth::from_date(date));
        self
    }

    pub fn caption_layout(mut self, layout: CaptionLayout) -> Self {
        self.caption_layout = layout;
        self
    }

    pub fn nav_layout(mut self, layout: NavLayout) -> Self {
        self.nav_layout = layout;
        self
    }

    /// Shows days from the months either side. On by default for one month.
    pub fn show_outside_days(mut self, show: bool) -> Self {
        self.show_outside_days = Some(show);
        self
    }

    /// Keeps every month six weeks tall.
    pub fn fixed_weeks(mut self, fixed: bool) -> Self {
        self.fixed_weeks = fixed;
        self
    }

    /// Adds a week-number column.
    pub fn week_numbers(mut self, show: bool) -> Self {
        self.week_numbers = show;
        self
    }

    /// Content under the calendar.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Padding inside the rounded surface. None unless you set it.
    pub fn pad(mut self, points: f32) -> Self {
        self.pad = points;
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, DateValue) + 'static) -> Self {
        self.ctx.on_select = Some(erase(f));
        self
    }

    pub fn on_select_range<S: 'static>(mut self, f: impl Fn(&mut S, DateRange) + 'static) -> Self {
        self.ctx.on_range = Some(erase(f));
        self
    }

    /// Runs with every chosen day in multiple mode.
    pub fn on_select_many<S: 'static>(mut self, f: impl Fn(&mut S, Vec<DateValue>) + 'static) -> Self {
        self.ctx.on_many = Some(erase(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let ctx = self.ctx.clone();
        let st = self.state.clone();
        let count = ctx.months;
        let view = st.view;
        let visible = visible_months(view, count);
        let stacked = rune::memo::window_width().unwrap_or(1088.0) < 640.0;
        let show_outside = self.show_outside_days.unwrap_or(count == 1);
        let week_cols = if self.week_numbers { 8.0 } else { 7.0 };
        let pane_w = week_cols * CELL_W;
        let months_w = visible.len() as f32 * pane_w + (visible.len().saturating_sub(1)) as f32 * MONTH_GAP;
        let curve = Curve::tween(0.2, SLIDE_EASE);

        let mut months = if stacked { col().gap(MONTH_GAP) } else { row().gap(MONTH_GAP) };
        months = months.key(format!("{}-months", ctx.key));

        let slide = st.slide.clone();
        let enter_dx = slide.as_ref().map_or(0.0, |s| if s.dir > 0 { pane_w } else { -pane_w });
        let exit_dx = -enter_dx;

        for (i, month) in visible.iter().copied().enumerate() {
            let rows = rows_for(month, self.fixed_weeks);
            let table_h = grid_height(rows);
            let mut pane = col().key(format!("{}-pane-{}", ctx.key, i)).w(pane_w).h(pane_height(rows));

            let cap_key = format!("{}-cap-{}-{}", ctx.key, st.stamp, i);
            let mut caption = el()
                .key(cap_key)
                .absolute(0.0, 0.0)
                .w(pane_w)
                .h(CELL)
                .transition(Transition::opacity())
                .transition_motion(curve, curve)
                .animated_changes()
                .frame_motion(Anim::INSTANT)
                .child(self.caption(&ctx, &st, month, i, k));
            if st.slide.is_none() {
                caption = caption.transition(Transition::none());
            }
            pane = pane.child(caption);

            if let Some(slide) = &slide {
                if let Some(old) = slide.months.get(i).copied() {
                    pane = pane.child(
                        el()
                            .key(format!("{}-cap-{}-{}", ctx.key, slide.stamp, i))
                            .absolute(0.0, 0.0)
                            .w(pane_w)
                            .h(CELL)
                            .opacity(0.0)
                            .opacity_motion(curve)
                            .transition(Transition::none())
                            .animated_changes()
                            .frame_motion(Anim::INSTANT)
                            .inert()
                            .paint_order(3)
                            .child(self.caption(&ctx, &st, old, i, k)),
                    );
                }
            }

            let mut clip = el()
                .key(format!("{}-gridclip-{}", ctx.key, i))
                .absolute(0.0, 44.0)
                .w(pane_w)
                .h(table_h + 2.0)
                .clip_corners([0.0; 4]);
            let mut table = el()
                .key(format!("{}-tab-{}-{}", ctx.key, st.stamp, i))
                .absolute(0.0, 0.0)
                .w(pane_w)
                .h(table_h + 2.0)
                .animated_changes()
                .frame_motion(Anim::INSTANT);
            if slide.is_some() {
                table = table
                    .transition(Transition::offset(enter_dx, 0.0))
                    .transition_motion(curve, curve);
            } else {
                table = table.transition(Transition::none());
            }
            table = table.child(self.grid(&ctx, &st, month, rows, show_outside, self.week_numbers, k));
            clip = clip.child(table);

            if let Some(slide) = &slide {
                if let Some(old) = slide.months.get(i).copied() {
                    let old_rows = rows_for(old, self.fixed_weeks);
                    let clip_h = grid_height(old_rows).min(table_h) + 2.0;
                    clip = clip.child(
                        el()
                            .key(format!("{}-tab-{}-{}", ctx.key, slide.stamp, i))
                            .absolute(0.0, 0.0)
                            .w(pane_w)
                            .h(clip_h)
                            .offset(exit_dx, 0.0)
                            .offset_motion(curve)
                            .transition(Transition::none())
                            .animated_changes()
                            .frame_motion(Anim::INSTANT)
                            .inert()
                            .paint_order(3)
                            .child(self.grid(&ctx, &st, old, old_rows, show_outside, self.week_numbers, k)),
                    );
                }
            }
            pane = pane.child(clip);
            months = months.child(pane);
        }

        if let Some((pane, kind)) = st.menu {
            months = months.child(self.menu(&ctx, &st, pane, kind, stacked, pane_w, k));
        }

        match self.nav_layout {
            NavLayout::After => {
                let nav = row()
                    .key(format!("{}-nav", ctx.key))
                    .pin(None, Some(0.0), Some(2.0), None)
                    .gap(4.0)
                    .paint_order(2)
                    .child(nav_button(&ctx, view, false, k))
                    .child(nav_button(&ctx, view, true, k));
                months = months.child(nav);
            }
            NavLayout::Around => {
                months = months
                    .child(
                        nav_button(&ctx, view, false, k)
                            .key(format!("{}-prev", ctx.key))
                            .pin(Some(2.0), Some(0.0), None, None)
                            .paint_order(2),
                    )
                    .child(
                        nav_button(&ctx, view, true, k)
                            .key(format!("{}-next", ctx.key))
                            .pin(None, Some(0.0), Some(2.0), None)
                            .paint_order(2),
                    );
            }
        }

        let mut root = col()
            .key(ctx.key.clone())
            .w_fit()
            .radius(12.0)
            .fill(k.base)
            .unselectable()
            .instant_changes();
        if self.pad > 0.0 {
            root = root.padding(self.pad);
        }
        root = root.child(months);
        if let Some(footer) = self.footer {
            root = root.child(el().key(format!("{}-footer", ctx.key)).w(months_w).pt(12.0).child(footer));
        }
        root.on_escape_handler(TxHandler::from_erased(move |mut s, _| {
            let st = (ctx.lens)(s.reborrow());
            st.menu = None;
        }))
    }

    fn caption(&self, ctx: &Ctx, st: &DatePickerState, month: CalendarMonth, pane: usize, k: &Theme) -> El {
        let around = self.nav_layout == NavLayout::Around;
        let dropdowns = self.caption_layout != CaptionLayout::Label;
        let mut line = row().w_full().h_full().items_center();
        line = if around { line.justify_center().px(CELL) } else { line.px(2.0) };
        if !dropdowns {
            return line.child(say(month.title(), weight(BASE, 500.0), k.text_default));
        }
        let show_month = matches!(self.caption_layout, CaptionLayout::Dropdown | CaptionLayout::DropdownMonths);
        let show_year = matches!(self.caption_layout, CaptionLayout::Dropdown | CaptionLayout::DropdownYears);
        let mut group = row().items_center().gap(6.0);
        if show_month {
            group = group.child(dropdown_root(ctx, st, pane, 0, DateValue::month_name(month.month), k));
        } else {
            group = group.child(say(DateValue::month_name(month.month), weight(BASE, 500.0), k.text_default));
        }
        if show_year {
            group = group.child(dropdown_root(ctx, st, pane, 1, &month.year.to_string(), k));
        } else {
            group = group.child(say(month.year.to_string(), weight(BASE, 500.0), k.text_default));
        }
        line.child(group)
    }

    fn grid(
        &self,
        ctx: &Ctx,
        st: &DatePickerState,
        month: CalendarMonth,
        rows: usize,
        show_outside: bool,
        week_numbers: bool,
        k: &Theme,
    ) -> El {
        let grid = MonthGrid::build(month, Weekday::Sunday);
        let mut weekdays = row().w_full().h(20.0).role("row").row_index(1);
        if week_numbers {
            weekdays = weekdays.child(el().w(CELL_W).h(20.0).role("columnheader").row_index(1).column_index(1).label("Week Number"));
        }
        for (col, wd) in grid.weekdays.into_iter().enumerate() {
            let name = &wd.full_name()[..2];
            weekdays = weekdays.child(
                el().w(CELL_W)
                    .h(20.0)
                    .center()
                    .role("columnheader")
                    .row_index(1)
                    .column_index(col + 2 + usize::from(week_numbers))
                    .label(wd.full_name())
                    .child(say(name, XS, k.text_subtle).a11y_hidden()),
            );
        }
        let mut table = col()
            .w_full()
            .role("grid")
            .label(month.title())
            .multiselectable(st.mode != DateMode::Single)
            .row_count(rows + 1)
            .column_count(7 + usize::from(week_numbers))
            .child(weekdays);
        for (w, week) in grid.weeks.into_iter().take(rows).enumerate() {
            let mut line = row().mt(8.0).h(CELL).w_full().role("row").row_index(w + 2);
            if week_numbers {
                let first = week.iter().flatten().next().map_or(month.first_day(), |d| d.date);
                line = line.child(
                    el().w(CELL_W)
                        .h(CELL)
                        .center()
                        .role("rowheader")
                        .row_index(w + 2)
                        .column_index(1)
                        .child(say(week_number(first).to_string(), XS, k.text_subtle)),
                );
            }
            for (col, cell) in week.into_iter().enumerate() {
                let cell = match cell {
                    Some(day) if day.in_month || show_outside => {
                        day_cell(ctx, st, day, col, w, week_numbers, k)
                    }
                    _ => el().w(CELL_W).h(CELL).inert().a11y_hidden(),
                };
                line = line.child(cell);
            }
            table = table.child(line);
        }
        table
    }

    fn menu(
        &self,
        ctx: &Ctx,
        st: &DatePickerState,
        pane: usize,
        kind: u8,
        stacked: bool,
        pane_w: f32,
        k: &Theme,
    ) -> El {
        let pane_x = if stacked { 0.0 } else { pane as f32 * (pane_w + MONTH_GAP) };
        let mut list = col()
            .key(format!("{}-menu-{}-{}", ctx.key, pane, kind))
            .absolute(pane_x + 2.0, 36.0)
            .min_w(120.0)
            .padding(4.0)
            .radius(8.0)
            .fill(k.base)
            .paint_order(20);
        list = ringed(list, 1.0, k.line, SHADOW_LG);
        let view = st.view;
        let (start_month, end_month, months) = (ctx.start_month, ctx.end_month, ctx.months);
        if kind == 0 {
            for m in 1..=12u8 {
                let target = CalendarMonth { year: view.year, month: m };
                let allowed = start_month.is_none_or(|s| target >= s) && end_month.is_none_or(|e| target <= e);
                let label = DateValue::month_name(m).to_owned();
                list = list.child(menu_item(ctx, label, target, allowed, months, start_month, end_month, k));
            }
        } else {
            let first = start_month.map_or(view.year - 100, |m| m.year);
            let last = end_month.map_or(view.year + 100, |m| m.year);
            for year in first..=last {
                let target = CalendarMonth { year, month: view.month };
                let allowed = start_month.is_none_or(|s| target >= s) && end_month.is_none_or(|e| target <= e);
                list = list.child(menu_item(ctx, year.to_string(), target, allowed, months, start_month, end_month, k));
            }
        }
        list
    }
}

fn menu_item(
    ctx: &Ctx,
    label: String,
    target: CalendarMonth,
    allowed: bool,
    months: usize,
    start: Option<CalendarMonth>,
    end: Option<CalendarMonth>,
    k: &Theme,
) -> El {
    let mut item = still(row())
        .w_full()
        .items_center()
        .px(8.0)
        .py(6.0)
        .radius(4.0)
        .child(say(label, BASE, if allowed { k.text_default } else { k.text_inactive }).grow(1.0));
    if allowed {
        let ctx2 = ctx.clone();
        item = item
            .cursor(Cursor::Pointer)
            .hover_fill(k.tint)
            .role("menuitem")
            .focusable(true)
            .press_on_return()
            .on_press(TxHandler::from_erased(move |mut s, _| {
                let st = (ctx2.lens)(s.reborrow());
                st.show(target, months, start, end);
            }));
    } else {
        item = item.inert().layer_opacity(0.5);
    }
    item
}

fn dropdown_root(ctx: &Ctx, st: &DatePickerState, pane: usize, kind: u8, label: &str, k: &Theme) -> El {
    let open = st.menu == Some((pane, kind));
    let ctx2 = ctx.clone();
    let root = still(row())
        .h(28.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(4.0)
        .radius(6.0)
        .role("button")
        .label(format!("Choose the {}", if kind == 0 { "Month" } else { "Year" }))
        .focusable(true)
        .focus_ring(2.0, 0.0, k.brand)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .on_press(TxHandler::from_erased(move |mut s, _| {
            let st = (ctx2.lens)(s.reborrow());
            st.menu = if st.menu == Some((pane, kind)) { None } else { Some((pane, kind)) };
        }))
        .child(say(label.to_owned(), weight(BASE, 500.0), k.text_default))
        .child(glyph(&icons::CARET_DOWN, 16.0, k.text_subtle));
    let root = ringed(root, 1.0, k.line, &[]);
    if open {
        root.box_shadow(rune::Shadow { spread: 2.0, color: k.brand, ..rune::Shadow::default() })
    } else {
        root
    }
}

fn nav_button(ctx: &Ctx, view: CalendarMonth, next: bool, k: &Theme) -> El {
    let enabled = if next { ctx.can_next(view) } else { ctx.can_prev(view) };
    let delta = if next { 1 } else { -1 };
    let label = if next { "Go to the Next Month" } else { "Go to the Previous Month" };
    let mut b = still(row())
        .size(CELL, CELL)
        .center()
        .radius(6.0)
        .role("button")
        .label(label)
        .child(glyph(if next { &icons::CARET_RIGHT } else { &icons::CARET_LEFT }, 16.0, k.text_default));
    if enabled {
        let ctx2 = ctx.clone();
        b = focus_ring(b, k)
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .hover_fill(k.tint)
            .on_press(TxHandler::from_erased(move |mut s, _| {
                ctx2.key_next(s.reborrow(), delta);
            }));
    } else {
        b = b.aria_disabled(true).cursor(Cursor::NotAllowed).layer_opacity(0.5);
    }
    b
}

fn day_cell(
    ctx: &Ctx,
    st: &DatePickerState,
    day: CalendarDay,
    col: usize,
    week: usize,
    week_numbers: bool,
    k: &Theme,
) -> El {
    let date = day.date;
    let (selected, start, end, middle) = match st.mode {
        DateMode::Single => (st.selected == Some(date), false, false, false),
        DateMode::Multiple => (st.many.contains(&date), false, false, false),
        DateMode::Range => match st.range {
            Some(range) if range.contains(date) => {
                let role = range.role(date);
                (true, role.is_start(), role.is_end(), !role.is_start() && !role.is_end())
            }
            _ => (false, false, false, false),
        },
    };
    let off = ctx.disabled(date);
    let outside = !day.in_month;
    let today = ctx.today == Some(date);
    let filled = selected && !middle;
    let bold = today && !selected && !outside;
    let ink = if filled {
        k.text_inverse
    } else if off {
        k.text_inactive
    } else if middle {
        k.text_default
    } else if outside {
        k.text_inactive
    } else if today {
        k.text_link
    } else {
        k.text_default
    };
    let font = weight(tabular(BASE), if bold { 600.0 } else { 400.0 });
    let btn_corners = if start && !end && col != 6 {
        [6.0, 0.0, 0.0, 6.0]
    } else if end && !start && col != 0 {
        [0.0, 6.0, 6.0, 0.0]
    } else {
        [6.0; 4]
    };
    let mut button = still(row())
        .size(CELL, CELL)
        .center()
        .corners(btn_corners)
        .fill(if filled { k.contrast } else { Color::TRANSPARENT })
        .child(say(date.day().to_string(), font, ink).a11y_hidden());
    let hover = if filled {
        Some(k.contrast)
    } else if off {
        None
    } else if middle {
        Some(k.interact)
    } else {
        Some(k.tint)
    };
    if let Some(hover) = hover {
        button = button.hover_fill(hover);
    }
    let label = date.full_label();
    if off {
        button = button.role("button").label(label).aria_disabled(true).disabled(true).cursor(Cursor::NotAllowed);
    } else {
        let press = ctx.clone();
        let focus = ctx.clone();
        let keys = ctx.clone();
        button = focus_ring(button.key(ctx.day_key(date)), k)
            .role("button")
            .label(label)
            .focusable(true)
            .tab_index(if st.focused == date { 0 } else { -1 })
            .press_on_return()
            .cursor(Cursor::Pointer)
            .on_press(TxHandler::from_erased(move |mut s, _| {
                press.select(s.reborrow(), date);
            }))
            .on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, _tx| {
                if on {
                    let st = (focus.lens)(s.reborrow());
                    st.focused = date;
                }
            }))
            .on_key_handler(KeyHandler::from_erased(move |mut s, ev, tx| {
                keys.key_move(s.reborrow(), tx, date, ev)
            }));
    }

    let (left, right) = (
        if selected && col == 0 { 6.0 } else { 0.0 },
        if selected && col == 6 { 6.0 } else { 0.0 },
    );
    let mut cell = still(row())
        .w(CELL_W)
        .h(CELL)
        .justify_center()
        .role("gridcell")
        .row_index(week + 2)
        .column_index(col + 2 + usize::from(week_numbers))
        .a11y_selected(selected)
        .corners([left, right, right, left]);
    if selected && middle {
        cell = cell.fill(k.fill);
    }
    if selected && start && !end && col != 6 {
        cell = cell.child(
            el().pin(Some(18.0), Some(0.0), Some(0.0), Some(0.0)).fill(k.fill).inert(),
        );
    }
    if selected && end && !start && col != 0 {
        cell = cell.child(
            el().pin(Some(0.0), Some(0.0), Some(18.0), Some(0.0)).fill(k.fill).inert(),
        );
    }
    cell.child(button)
}
