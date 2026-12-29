use std::rc::Rc;

use rune::live::Property;
use rune::{
    Anim, BoolHandler, Color, Cursor, Curve, Easing, El, Key, KeyEvent, KeyHandler, LiveRegion, ScrollSpec,
    StateAccess, Transition, Tx, TxHandler, col, el, row,
};
use rune_headless::{
    CalendarDay, CalendarMonth, CalendarNavAction, DateLabels, DateRange, DateSegment, DateValue, FloatingPlacement,
    Lens, MonthGrid, Placement, Weekday,
};

use crate::base::{
    EASE, FAST, PRESS_DOWN, PRESS_UP, SHADOW_LG, focus_ring, glyph, hover_wash, press_overlay_feel, press_surface,
    pressed_tone, recolor, ringed, say, still,
};
use crate::type_::{BASE, XS, tabular, weight};
use crate::ui::lens;
use crate::{Theme, icons};

const SLIDE_SECS: f32 = 0.2;
const CELL: f32 = 32.0;
const CELL_W: f32 = 36.0;
const MONTH_GAP: f32 = 16.0;
/// How far a focus ring reaches outside its day square.
const RING: f32 = 2.0;
/// The easing react-day-picker uses for its month and caption change: CSS `ease-out`.
const SLIDE_EASE: Easing = Easing::cubic(0.0, 0.0, 0.58, 1.0);

/// The week-number words that [`DateLabels`] does not hold. English by default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekNumberLabels {
    /// The header over the week-number column, such as `Week Number`.
    pub header: String,
    /// The word before a week number, such as `Week 51`.
    pub word: String,
}

impl Default for WeekNumberLabels {
    fn default() -> Self {
        WeekNumberLabels { header: "Week Number".to_owned(), word: "Week".to_owned() }
    }
}

/// The calendar's English words. They match Kumo's own button names.
fn default_labels() -> DateLabels {
    DateLabels::new()
        .prev_month("Go to the Previous Month")
        .next_month("Go to the Next Month")
        .month("Choose the Month")
        .year("Choose the Year")
        .format_day_label(english_day_label)
}

/// A day name such as `Friday, December 25th, 2026`, as react-day-picker writes it in English.
fn english_day_label(date: DateValue, labels: &DateLabels) -> String {
    let day = date.day();
    let suffix = match (day % 100, day % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!(
        "{}, {} {day}{suffix}, {}",
        labels.weekday_full(date.weekday()),
        labels.month_name(date.month()),
        date.year()
    )
}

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
    started: f64,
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
    stamp: u64,
    slide: Option<Slide>,
    menu: Option<(usize, u8)>,
    typed: String,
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
            stamp: 0,
            slide: None,
            menu: None,
            typed: String::new(),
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
            stamp: 0,
            slide: None,
            menu: None,
            typed: String::new(),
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
            stamp: 0,
            slide: None,
            menu: None,
            typed: String::new(),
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

    pub fn is_range_mode(&self) -> bool {
        self.mode == DateMode::Range
    }

    /// Replaces the chosen day.
    pub fn set_selected(&mut self, date: Option<DateValue>) {
        self.selected = date;
    }

    /// Replaces the chosen days.
    pub fn set_selected_dates(&mut self, dates: Vec<DateValue>) {
        self.many = dates;
    }

    /// Replaces the chosen range.
    pub fn set_selected_range(&mut self, range: Option<DateRange>) {
        self.range = range.map(DateRange::normalized);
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

    fn navigate(
        &mut self,
        delta: i32,
        months: usize,
        start: Option<CalendarMonth>,
        end: Option<CalendarMonth>,
        clock: f64,
    ) {
        let Some(raw) = self.view.add_months(delta) else { return };
        let target = clamp_month(raw, start, end);
        if target != self.view {
            self.turn_to(target, months, clock);
        }
    }

    fn show(
        &mut self,
        target: CalendarMonth,
        months: usize,
        start: Option<CalendarMonth>,
        end: Option<CalendarMonth>,
        clock: f64,
    ) {
        let target = clamp_month(target, start, end);
        if target == self.view {
            self.menu = None;
            self.typed.clear();
            return;
        }
        self.turn_to(target, months, clock);
    }

    fn turn_to(&mut self, target: CalendarMonth, months: usize, clock: f64) {
        // A slide that still runs goes on and shows the new month in the pane that moves in, as in Kumo.
        if !self.slide.as_ref().is_some_and(|slide| clock < slide.started + f64::from(SLIDE_SECS)) {
            self.slide = Some(Slide {
                started: clock,
                stamp: self.stamp,
                months: visible_months(self.view, months),
                dir: if target > self.view { 1 } else { -1 },
            });
            self.stamp += 1;
        }
        self.view = target;
        self.menu = None;
        let shown = visible_months(self.view, months);
        if !shown.iter().any(|m| m.year == self.focused.year() && m.month == self.focused.month()) {
            let day = self.focused.day().min(DateValue::days_in_month(target.year, target.month));
            self.focused = DateValue::new(target.year, target.month, day).unwrap_or_else(|| target.first_day());
        }
    }
}

fn month_start(year: i32, month: u8) -> DateValue {
    DateValue::new(year, month, 1).unwrap_or(ANCHOR)
}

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

fn rows_for(month: CalendarMonth, fixed_weeks: bool, week_start: Weekday) -> usize {
    if fixed_weeks {
        return 6;
    }
    let grid = MonthGrid::build(month, week_start);
    let rows = grid.weeks.iter().filter(|week| week.iter().flatten().any(|d| d.in_month)).count();
    rows.max(1)
}

/// Where the day rows start, below the caption and, when shown, the weekday names.
fn grid_top(weekdays: bool) -> f32 {
    if weekdays { 64.0 } else { 44.0 }
}

fn pane_height(rows: usize, weekdays: bool) -> f32 {
    grid_top(weekdays) + rows as f32 * 40.0
}

fn start_of_week(date: DateValue, week_start: Weekday) -> DateValue {
    let offset = (date.weekday().num_days_from_sunday() + 7 - week_start.num_days_from_sunday()) % 7;
    date.add_days(-i32::from(offset)).unwrap_or(date)
}

/// ISO 8601 when the calendar uses ISO weeks, otherwise week 1 holds 1 January.
fn week_number(date: DateValue, iso: bool, week_start: Weekday) -> u32 {
    if iso {
        let thursday = date.add_days(3 - i32::from(date.weekday().num_days_from_monday())).unwrap_or(date);
        let jan1 = DateValue::new(thursday.year(), 1, 1).unwrap_or(thursday);
        return (jan1.days_until(thursday).div_euclid(7) + 1) as u32;
    }
    let year = date.year();
    let jan1 = DateValue::new(year, 1, 1).unwrap_or(date);
    let this_start = start_of_week(jan1, week_start);
    let next_start = DateValue::new(year + 1, 1, 1).map(|d| start_of_week(d, week_start));
    let week_year = if next_start.is_some_and(|s| date >= s) {
        year + 1
    } else if date >= this_start {
        year
    } else {
        year - 1
    };
    let first = DateValue::new(week_year, 1, 1).unwrap_or(date);
    let start = start_of_week(first, week_start);
    let days = start.days_until(date).max(0);
    (days.div_euclid(7) + 1) as u32
}

type Cb<T> = Rc<dyn Fn(StateAccess<'_>, T)>;

fn erase<S: 'static, T: 'static>(f: impl Fn(&mut S, T) + 'static) -> Cb<T> {
    Rc::new(move |s, value| f(s.downcast::<S>(), value))
}

#[derive(Clone)]
struct Ctx {
    lens: Lens<DatePickerState>,
    on_select: Option<Cb<Option<DateValue>>>,
    on_range: Option<Cb<Option<DateRange>>>,
    on_many: Option<Cb<Vec<DateValue>>>,
    unavailable: Option<Rc<dyn Fn(DateValue) -> bool>>,
    hidden: Option<Rc<dyn Fn(DateValue) -> bool>>,
    min_date: Option<DateValue>,
    max_date: Option<DateValue>,
    min_count: Option<u32>,
    max_count: Option<u32>,
    required: bool,
    months: usize,
    paged: bool,
    disable_navigation: bool,
    reverse_years: bool,
    start_month: Option<CalendarMonth>,
    end_month: Option<CalendarMonth>,
    today: Option<DateValue>,
    week_start: Weekday,
    iso_weeks: bool,
    labels: DateLabels,
    today_word: String,
    selected_word: String,
    week_labels: WeekNumberLabels,
    day_text: Option<Rc<dyn Fn(DateValue) -> String>>,
    key: String,
}

impl Ctx {
    fn disabled(&self, date: DateValue) -> bool {
        self.min_date.is_some_and(|min| date < min)
            || self.max_date.is_some_and(|max| date > max)
            || self.unavailable.as_ref().is_some_and(|f| f(date))
    }

    fn is_hidden(&self, date: DateValue) -> bool {
        self.hidden.as_ref().is_some_and(|f| f(date))
    }

    /// The weekday that starts each row: Monday with ISO weeks, otherwise `week_start`.
    fn first_weekday(&self) -> Weekday {
        if self.iso_weeks { Weekday::Monday } else { self.week_start }
    }

    /// The accessible name of a day, with the words for today and for the selected day.
    fn day_name(&self, date: DateValue, today: bool, selected: bool) -> String {
        let name = self.labels.day_label(date);
        let name = if today { format!("{}, {name}", self.today_word) } else { name };
        if selected { format!("{name}, {}", self.selected_word) } else { name }
    }

    fn select(&self, mut s: StateAccess<'_>, date: DateValue) {
        if self.disabled(date) {
            return;
        }
        let st = (self.lens)(s.reborrow());
        st.focused = date;
        st.menu = None;
        st.typed.clear();
        match st.mode {
            DateMode::Single => {
                let next = if !self.required && st.selected == Some(date) { None } else { Some(date) };
                if let Some(cb) = &self.on_select {
                    cb(s, next);
                } else {
                    st.selected = next;
                }
            }
            DateMode::Multiple => {
                let mut dates = st.many.clone();
                if let Some(at) = dates.iter().position(|d| *d == date) {
                    if self.required && dates.len() == 1 {
                        return;
                    }
                    if self.min_count.is_some_and(|min| dates.len() <= min as usize) {
                        return;
                    }
                    dates.remove(at);
                } else if self.max_count.is_some_and(|max| dates.len() >= max as usize) {
                    dates = vec![date];
                } else {
                    dates.push(date);
                }
                if let Some(cb) = &self.on_many {
                    cb(s, dates);
                } else {
                    st.many = dates;
                }
            }
            DateMode::Range => {
                let next = add_to_range(st.range, date, self.min_count, self.max_count, self.required);
                if let Some(cb) = &self.on_range {
                    cb(s, next);
                } else {
                    st.range = next;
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
        if shown.contains(&target) {
            return;
        }
        let next = clamp_month(target, self.start_month, self.end_month);
        if next != st.view {
            st.stamp += 1;
            st.view = next;
            st.slide = None;
            st.menu = None;
        }
    }

    fn day_key(&self, date: DateValue) -> String {
        format!("{}-day-{:04}-{:02}-{:02}", self.key, date.year(), date.month(), date.day())
    }

    fn key_next(&self, s: StateAccess<'_>, delta: i32, clock: f64) {
        let st = (self.lens)(s);
        st.navigate(delta, self.months, self.start_month, self.end_month, clock);
    }

    fn can_prev(&self, view: CalendarMonth) -> bool {
        !self.disable_navigation && view.add_months(-1).is_some_and(|m| self.start_month.is_none_or(|start| m >= start))
    }

    fn can_next(&self, view: CalendarMonth) -> bool {
        !self.disable_navigation
            && view.add_months(1).is_some_and(|m| {
                let last = m.add_months((self.months.max(1) - 1) as i32);
                last.is_some_and(|last| self.end_month.is_none_or(|end| last <= end))
            })
    }

    fn key_move(&self, mut s: StateAccess<'_>, tx: &mut Tx, from: DateValue, ev: &KeyEvent) -> bool {
        let shift = ev.mods.shift;
        let (step, delta): (Move, i32) = match ev.key {
            Key::Left if shift => (Move::Month, -1),
            Key::Right if shift => (Move::Month, 1),
            Key::Left => (Move::Day, -1),
            Key::Right => (Move::Day, 1),
            Key::Up if shift => (Move::Year, -1),
            Key::Down if shift => (Move::Year, 1),
            Key::Up => (Move::Day, -7),
            Key::Down => (Move::Day, 7),
            Key::Home => (Move::WeekStart, 0),
            Key::End => (Move::WeekEnd, 0),
            Key::PageUp if shift => (Move::Year, -1),
            Key::PageDown if shift => (Move::Year, 1),
            Key::PageUp => (Move::Month, -1),
            Key::PageDown => (Move::Month, 1),
            _ => return false,
        };
        let after = matches!(ev.key, Key::Right | Key::Down | Key::End | Key::PageDown);
        let view = (self.lens)(s.reborrow()).view;
        match self.step_focus(view, from, step, delta, after) {
            Some(date) => self.focus_day(s, tx, date, true),
            None => self.focus_day(s, tx, from, false),
        }
        true
    }

    fn step_focus(
        &self,
        view: CalendarMonth,
        from: DateValue,
        step: Move,
        delta: i32,
        after: bool,
    ) -> Option<DateValue> {
        let (start, end) =
            (self.start_month.map(CalendarMonth::first_day), self.end_month.map(CalendarMonth::last_day));
        let mut date = from;
        for _ in 0..=365 {
            let mut next = match step {
                Move::Day => date.add_days(delta)?,
                Move::Month => date.add_months(delta)?,
                Move::Year => date.add_months(delta * 12)?,
                Move::WeekStart => start_of_week(date, self.first_weekday()),
                Move::WeekEnd => start_of_week(date, self.first_weekday()).add_days(6)?,
            };
            if after {
                if let Some(limit) = end {
                    next = next.min(limit);
                }
            } else if let Some(limit) = start {
                next = next.max(limit);
            }
            if next == date {
                return None;
            }
            if self.disable_navigation && !visible_months(view, self.months).contains(&CalendarMonth::from_date(next)) {
                return None;
            }
            if !self.disabled(next) && !self.is_hidden(next) {
                return Some(next);
            }
            date = next;
        }
        None
    }
}

#[derive(Clone, Copy)]
enum Move {
    Day,
    Month,
    Year,
    WeekStart,
    WeekEnd,
}

fn add_to_range(
    range: Option<DateRange>,
    date: DateValue,
    min: Option<u32>,
    max: Option<u32>,
    required: bool,
) -> Option<DateRange> {
    let (min, max) = (min.unwrap_or(0), max.unwrap_or(0));
    let (from, to) = range.map_or((None, None), |r| (Some(r.start), Some(r.end)));
    let next = if from.is_none() && to.is_none() {
        Some(DateRange::single(date))
    } else if let Some(from) = from.filter(|_| to.is_none()) {
        if from == date {
            if min == 0 || required { Some(DateRange::single(from)) } else { None }
        } else if date < from {
            Some(DateRange::new(date, from))
        } else {
            Some(DateRange::new(from, date))
        }
    } else if let (Some(from), Some(to)) = (from, to) {
        if from == date && to == date {
            required.then(|| DateRange::single(date))
        } else if from == date || to == date {
            Some(DateRange::single(date))
        } else if date < from {
            Some(DateRange::new(date, to))
        } else {
            Some(DateRange::new(from, date))
        }
    } else {
        None
    };
    next.map(|range| {
        let nights = range.start.days_until(range.end);
        let out_of_bounds = (max > 0 && nights > i64::from(max)) || (min > 1 && nights < i64::from(min));
        if out_of_bounds { DateRange::single(date) } else { range }
    })
}

/// A calendar month where someone chooses a day, days, or a range of days.
///
/// The mode comes from the state: [`DatePickerState::new`] for one day, [`DatePickerState::new_multiple`] for several,
/// [`DatePickerState::new_range`] for a range.
/// Your app keeps a `DatePickerState` between frames.
///
/// ```
/// # use kumo_rune::{DatePicker, DatePickerState, Theme};
/// struct App { picker: DatePickerState }
/// let mut app = App { picker: DatePickerState::new(None) };
/// let k = Theme::light();
/// let _ = DatePicker::new("start-date", &app.picker, |s: &mut App| &mut s.picker)
///     .on_select(|s: &mut App, day| {
///         if let Some(day) = day { s.picker.set_selected(Some(day)); }
///     })
///     .build(k);
/// ```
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
    hide_weekdays: bool,
    hide_navigation: bool,
    reverse_months: bool,
    auto_focus: bool,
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
                hidden: None,
                min_date: None,
                max_date: None,
                min_count: None,
                max_count: None,
                required: false,
                months: 1,
                paged: false,
                disable_navigation: false,
                reverse_years: false,
                start_month: None,
                end_month: None,
                today: None,
                week_start: Weekday::Sunday,
                iso_weeks: false,
                labels: default_labels(),
                today_word: "Today".to_owned(),
                selected_word: "selected".to_owned(),
                week_labels: WeekNumberLabels::default(),
                day_text: None,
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
            hide_weekdays: false,
            hide_navigation: false,
            reverse_months: false,
            auto_focus: false,
        }
    }

    /// Marks today.
    pub fn today(mut self, date: DateValue) -> Self {
        self.ctx.today = Some(date);
        self
    }

    /// Days that keep their place in the grid but show no number and cannot take the focus.
    pub fn hidden(mut self, f: impl Fn(DateValue) -> bool + 'static) -> Self {
        self.ctx.hidden = Some(Rc::new(f));
        self
    }

    /// The calendar's words: month and weekday names, the month title, the day labels, and the
    /// names of the buttons and dropdowns. English by default, as Kumo names them.
    pub fn labels(mut self, labels: DateLabels) -> Self {
        self.ctx.labels = labels;
        self
    }

    /// The words that a day name adds for today and for the selected day. English by default.
    pub fn day_state_labels(mut self, today: impl Into<String>, selected: impl Into<String>) -> Self {
        self.ctx.today_word = today.into();
        self.ctx.selected_word = selected.into();
        self
    }

    /// The header over the week-number column and the word before each week number.
    pub fn week_number_labels(mut self, labels: WeekNumberLabels) -> Self {
        self.ctx.week_labels = labels;
        self
    }

    /// The text in each day's square, such as a day number in another script. The day number by default.
    pub fn day_text(mut self, f: impl Fn(DateValue) -> String + 'static) -> Self {
        self.ctx.day_text = Some(Rc::new(f));
        self
    }

    /// The weekday shown first in each week. Sunday by default.
    pub fn week_starts_on(mut self, day: Weekday) -> Self {
        self.ctx.week_start = day;
        self
    }

    /// Uses ISO 8601 weeks: each week starts on Monday, and week numbers follow ISO 8601 (week 1 holds
    /// the first Thursday). `week_starts_on` has no effect then. Off by default.
    pub fn iso_weeks(mut self, on: bool) -> Self {
        self.ctx.iso_weeks = on;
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

    /// What the header shows. A month title by default; `Dropdown` adds menus for month and year.
    pub fn caption_layout(mut self, layout: CaptionLayout) -> Self {
        self.caption_layout = layout;
        self
    }

    /// Where the previous and next buttons sit. At the top right by default; `Around` puts them at
    /// the left of the first month and the right of the last.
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

    /// The arrow buttons turn by as many months as are shown, not by one.
    pub fn paged_navigation(mut self, paged: bool) -> Self {
        self.ctx.paged = paged;
        self
    }

    /// Hides the buttons that turn the month. The keyboard still turns the months.
    pub fn hide_navigation(mut self, hide: bool) -> Self {
        self.hide_navigation = hide;
        self
    }

    /// Stops the calendar turning to another month: the buttons are disabled and the month and year
    /// menus cannot open. The arrow keys keep to the days of the months shown.
    pub fn disable_navigation(mut self, disable: bool) -> Self {
        self.ctx.disable_navigation = disable;
        self
    }

    /// Lists the years in the year menu from the last to the first.
    pub fn reverse_years(mut self, reverse: bool) -> Self {
        self.ctx.reverse_years = reverse;
        self
    }

    /// Moves the keyboard focus into the calendar when it appears. It goes to the first chosen day, else today,
    /// else the first day that can be chosen.
    pub fn auto_focus(mut self, on: bool) -> Self {
        self.auto_focus = on;
        self
    }

    /// Shows the months from last to first, left to right. Navigation keeps its order.
    pub fn reverse_months(mut self, reverse: bool) -> Self {
        self.reverse_months = reverse;
        self
    }

    /// Hides the weekday names above the days.
    pub fn hide_weekdays(mut self, hide: bool) -> Self {
        self.hide_weekdays = hide;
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

    /// Keeps a chosen day or range instead of clearing it when picked again.
    pub fn required(mut self, required: bool) -> Self {
        self.ctx.required = required;
        self
    }

    /// Runs with the chosen day, or nothing when a single date is cleared.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, Option<DateValue>) + 'static) -> Self {
        self.ctx.on_select = Some(erase(f));
        self
    }

    /// Runs with the chosen range, or nothing when it is cleared.
    pub fn on_select_range<S: 'static>(mut self, f: impl Fn(&mut S, Option<DateRange>) + 'static) -> Self {
        self.ctx.on_range = Some(erase(f));
        self
    }

    /// Runs with every chosen day in multiple mode.
    pub fn on_select_many<S: 'static>(mut self, f: impl Fn(&mut S, Vec<DateValue>) + 'static) -> Self {
        self.ctx.on_many = Some(erase(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let mut ctx = self.ctx.clone();
        if matches!(self.caption_layout, CaptionLayout::Dropdown | CaptionLayout::DropdownYears) {
            let today = ctx.today.unwrap_or(ANCHOR);
            ctx.start_month.get_or_insert(CalendarMonth { year: (today.year() - 100).max(1), month: 1 });
            ctx.end_month.get_or_insert(CalendarMonth { year: today.year(), month: 12 });
        }
        let st = self.state.clone();
        let count = ctx.months;
        let view = st.view;
        let mut visible = visible_months(view, count);
        if self.reverse_months {
            visible.reverse();
        }
        let focus_on_mount = self.auto_focus.then(|| self.auto_focus_day(&ctx, &st, &visible)).flatten();
        let stacked = rune::memo::window_width().unwrap_or(1088.0) < 640.0;
        let show_outside = self.show_outside_days.unwrap_or(count == 1);
        let week_cols = if self.week_numbers { 8.0 } else { 7.0 };
        let pane_w = week_cols * CELL_W;
        let months_w = visible.len() as f32 * pane_w + (visible.len().saturating_sub(1)) as f32 * MONTH_GAP;
        let curve = Curve::tween(SLIDE_SECS, SLIDE_EASE);

        let mut months = if stacked { col().gap(MONTH_GAP) } else { row().gap(MONTH_GAP) };
        months = months.key(format!("{}-months", ctx.key));
        if self.nav_layout == NavLayout::After && !self.hide_navigation {
            let nav = row()
                .key(format!("{}-nav", ctx.key))
                .pin(None, Some(0.0), Some(2.0), None)
                .gap(4.0)
                .paint_order(2)
                .child(nav_button(&ctx, view, false, k))
                .child(nav_button(&ctx, view, true, k));
            months = months.child(nav);
        }

        let slide = st.slide.clone();
        let old_months: Vec<CalendarMonth> = slide.as_ref().map_or_else(Vec::new, |slide| {
            let mut months = slide.months.clone();
            if self.reverse_months {
                months.reverse();
            }
            months
        });
        let enter_dx = slide.as_ref().map_or(0.0, |s| if s.dir > 0 { pane_w } else { -pane_w });
        let exit_dx = -enter_dx;

        for (i, month) in visible.iter().copied().enumerate() {
            let rows = rows_for(month, self.fixed_weeks, ctx.first_weekday());
            let mut pane =
                col().key(format!("{}-pane-{}", ctx.key, i)).w(pane_w).h(pane_height(rows, !self.hide_weekdays));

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

            if let Some(slide) = &slide
                && let Some(old) = old_months.get(i).copied()
            {
                pane = pane.child(
                    el().key(format!("{}-cap-{}-{}", ctx.key, slide.stamp, i))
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

            let last = i + 1 == visible.len();
            if self.nav_layout == NavLayout::Around && !self.hide_navigation {
                if i == 0 {
                    pane = pane.child(
                        nav_button(&ctx, view, false, k)
                            .key(format!("{}-prev", ctx.key))
                            .pin(Some(2.0), Some(0.0), None, None)
                            .paint_order(2),
                    );
                }
                if last {
                    pane = pane.child(
                        nav_button(&ctx, view, true, k)
                            .key(format!("{}-next", ctx.key))
                            .pin(None, Some(0.0), Some(2.0), None)
                            .paint_order(2),
                    );
                }
            }
            if !self.hide_weekdays {
                pane = pane.child(
                    el().key(format!("{}-weekdays-{}", ctx.key, i))
                        .absolute(0.0, 44.0)
                        .w(pane_w)
                        .h(20.0)
                        .child(self.weekdays(self.week_numbers, k)),
                );
            }
            let body_h = rows as f32 * 40.0;
            let mut area = el()
                .key(format!("{}-gridarea-{}", ctx.key, i))
                .absolute(0.0, grid_top(!self.hide_weekdays))
                .w(pane_w)
                .h(body_h + RING)
                .clip_y();
            let mut clip = el().key(format!("{}-gridclip-{}", ctx.key, i)).w(pane_w).h(body_h).clip_x();
            let mut table = el()
                .key(format!("{}-tab-{}-{}", ctx.key, st.stamp, i))
                .absolute(0.0, 0.0)
                .w(pane_w)
                .h(body_h)
                .animated_changes()
                .frame_motion(Anim::INSTANT);
            if slide.is_some() {
                table = table.transition(Transition::offset(enter_dx, 0.0)).transition_motion(curve, curve);
            } else {
                table = table.transition(Transition::none());
            }
            table = table.child(self.grid(&ctx, &st, month, rows, show_outside, k));
            clip = clip.child(table);

            if let Some(slide) = &slide
                && let Some(old) = old_months.get(i).copied()
            {
                let old_rows = rows_for(old, self.fixed_weeks, ctx.first_weekday());
                let old_h = old_rows as f32 * 40.0;
                clip = clip.child(
                    el().key(format!("{}-tab-{}-{}", ctx.key, slide.stamp, i))
                        .absolute(0.0, 0.0)
                        .w(pane_w)
                        .h(old_h)
                        .offset(exit_dx, 0.0)
                        .offset_motion(curve)
                        .transition(Transition::none())
                        .animated_changes()
                        .frame_motion(Anim::INSTANT)
                        .inert()
                        .paint_order(3)
                        .child(self.grid(&ctx, &st, old, old_rows, show_outside, k)),
                );
            }
            area = area.child(clip);
            pane = pane.child(area);
            months = months.child(pane);
        }

        if let Some((pane, kind)) = st.menu {
            let (anchor, menu) = self.menu(&ctx, &st, pane, kind, k);
            months = months.child(anchor).child(menu);
        }

        let mut root = col().key(ctx.key.clone()).w_fit().radius(12.0).fill(k.base).unselectable().instant_changes();
        if self.pad > 0.0 {
            root = root.padding(self.pad);
        }
        if let Some(date) = focus_on_mount {
            let key = ctx.day_key(date);
            root = root.on_mount_handler(TxHandler::any(move |tx| tx.focus(key.clone(), true)));
        }
        root = root.child(months);
        if let Some(footer) = self.footer {
            root = root.child(
                el().key(format!("{}-footer", ctx.key))
                    .w(months_w)
                    .pt(12.0)
                    .role("status")
                    .live_region(LiveRegion::Polite)
                    .child(footer),
            );
        }
        // With no menu open Escape goes on to the popup around the calendar.
        if st.menu.is_none() {
            return root;
        }
        root.on_escape_handler(TxHandler::from_erased(move |mut s, _| {
            let st = (ctx.lens)(s.reborrow());
            st.menu = None;
        }))
    }

    /// The day that takes the focus on open: the first chosen day, else today, else the first day that can be chosen.
    fn auto_focus_day(&self, ctx: &Ctx, st: &DatePickerState, visible: &[CalendarMonth]) -> Option<DateValue> {
        let days: Vec<DateValue> = visible
            .iter()
            .flat_map(|month| {
                MonthGrid::build(*month, ctx.first_weekday())
                    .weeks
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|day| day.in_month)
                    .map(|day| day.date)
            })
            .filter(|date| !ctx.disabled(*date) && !ctx.is_hidden(*date))
            .collect();
        let chosen = |date: DateValue| match st.mode {
            DateMode::Single => st.selected == Some(date),
            DateMode::Multiple => st.many.contains(&date),
            DateMode::Range => st.range.is_some_and(|range| range.contains(date)),
        };
        days.iter()
            .copied()
            .find(|date| chosen(*date))
            .or_else(|| days.iter().copied().find(|date| ctx.today == Some(*date)))
            .or_else(|| days.first().copied())
    }

    fn caption(&self, ctx: &Ctx, st: &DatePickerState, month: CalendarMonth, pane: usize, k: &Theme) -> El {
        let around = self.nav_layout == NavLayout::Around;
        let dropdowns = self.caption_layout != CaptionLayout::Label;
        let mut line = row().w_full().h_full().items_center();
        line = if around { line.justify_center().px(CELL) } else { line.px(2.0) };
        if !dropdowns {
            return line.child(
                say(ctx.labels.month_title(month), weight(BASE, 500.0), k.text_default)
                    .role("status")
                    .live_region(LiveRegion::Polite),
            );
        }
        let show_month = matches!(self.caption_layout, CaptionLayout::Dropdown | CaptionLayout::DropdownMonths);
        let show_year = matches!(self.caption_layout, CaptionLayout::Dropdown | CaptionLayout::DropdownYears);
        let mut group = row().items_center().gap(6.0);
        if show_month {
            group = group.child(dropdown_root(ctx, st, pane, 0, ctx.labels.month_name(month.month), k));
        } else {
            group =
                group.child(say(ctx.labels.month_name(month.month).to_owned(), weight(BASE, 500.0), k.text_default));
        }
        if show_year {
            group = group.child(dropdown_root(ctx, st, pane, 1, &month.year.to_string(), k));
        } else {
            group = group.child(say(month.year.to_string(), weight(BASE, 500.0), k.text_default));
        }
        line.child(group)
    }

    fn weekdays(&self, week_numbers: bool, k: &Theme) -> El {
        let grid = MonthGrid::build(CalendarMonth { year: 2026, month: 1 }, self.ctx.first_weekday());
        let mut weekdays = row().w_full().h(20.0).role("row").row_index(1);
        if week_numbers {
            weekdays = weekdays.child(
                el().w(CELL_W)
                    .h(20.0)
                    .role("columnheader")
                    .row_index(1)
                    .column_index(1)
                    .label(self.ctx.week_labels.header.clone()),
            );
        }
        for (col, wd) in grid.weekdays.into_iter().enumerate() {
            let name = self.ctx.labels.weekday_short(wd);
            weekdays = weekdays.child(
                el().w(CELL_W)
                    .h(20.0)
                    .center()
                    .role("columnheader")
                    .row_index(1)
                    .column_index(col + 2 + usize::from(week_numbers))
                    .label(self.ctx.labels.weekday_full(wd).to_owned())
                    .child(say(name, XS, k.text_subtle).a11y_hidden()),
            );
        }
        weekdays
    }

    fn grid(
        &self,
        ctx: &Ctx,
        st: &DatePickerState,
        month: CalendarMonth,
        rows: usize,
        show_outside: bool,
        k: &Theme,
    ) -> El {
        let week_numbers = self.week_numbers;
        let grid = MonthGrid::build(month, self.ctx.first_weekday());
        let mut table = col()
            .w_full()
            .role("grid")
            .label(self.ctx.labels.month_title(month))
            .multiselectable(st.mode != DateMode::Single)
            .row_count(rows + 1)
            .column_count(7 + usize::from(week_numbers))
            // A row that the next month drops leaves at once, as in Kumo. The default exit would fade it.
            .child_exit(Transition::none());
        for (w, week) in grid.weeks.into_iter().take(rows).enumerate() {
            let mut line = row().mt(8.0).h(CELL).w_full().role("row").row_index(w + 2);
            if week_numbers {
                let first = week.iter().flatten().next().map_or(month.first_day(), |d| d.date);
                let number = week_number(first, self.ctx.iso_weeks, self.ctx.week_start);
                line = line.child(
                    el().w(CELL_W)
                        .h(CELL)
                        .center()
                        .role("rowheader")
                        .label(format!("{} {number}", self.ctx.week_labels.word))
                        .row_index(w + 2)
                        .column_index(1)
                        .child(say(format!("{number:02}"), XS, k.text_subtle)),
                );
            }
            for (col, cell) in week.into_iter().enumerate() {
                let cell = match cell {
                    Some(day) if ctx.is_hidden(day.date) => el().w(CELL_W).h(CELL).inert().a11y_hidden(),
                    Some(day) if day.in_month || show_outside => day_cell(ctx, st, day, col, w, week_numbers, k),
                    _ => el().w(CELL_W).h(CELL).inert().a11y_hidden(),
                };
                line = line.child(cell);
            }
            table = table.child(line);
        }
        table
    }

    fn menu(&self, ctx: &Ctx, st: &DatePickerState, pane: usize, kind: u8, k: &Theme) -> (El, El) {
        let stacked = rune::memo::window_width().unwrap_or(1088.0) < 640.0;
        let pane_w = if self.week_numbers { 8.0 } else { 7.0 } * CELL_W;
        let pane_x = if stacked { 0.0 } else { pane as f32 * (pane_w + MONTH_GAP) };
        let menu_key = format!("{}-menu-{}-{}", ctx.key, pane, kind);
        let anchor_key = format!("{}-menu-anchor-{}-{}", ctx.key, pane, kind);
        let list_key = format!("{}-menu-list-{}-{}", ctx.key, pane, kind);
        let sel_key = format!("{}-menu-sel-{}-{}", ctx.key, pane, kind);
        let anchor = el().key(anchor_key.clone()).absolute(pane_x + 2.0, 36.0).size(0.0, 0.0).inert().a11y_hidden();
        let view = st.view;
        let (start_month, end_month) = (ctx.start_month, ctx.end_month);
        let mut rows = col().w_full();
        if kind == 0 {
            for m in 1..=12u8 {
                let target = CalendarMonth { year: view.year, month: m };
                let label = ctx.labels.month_name(m).to_owned();
                let item = menu_item(ctx, root_key(pane, kind), label, target, k);
                rows = rows.child(if m == view.month { item.key(sel_key.clone()) } else { item });
            }
        } else {
            let first = start_month.map_or(view.year - 100, |m| m.year);
            let last = end_month.map_or(view.year + 100, |m| m.year);
            let mut years: Vec<i32> = (first..=last).collect();
            if ctx.reverse_years {
                years.reverse();
            }
            for year in years {
                let target = CalendarMonth { year, month: view.month };
                let item = menu_item(ctx, root_key(pane, kind), year.to_string(), target, k);
                rows = rows.child(if year == view.year { item.key(sel_key.clone()) } else { item });
            }
        }
        let list = col().key(list_key.clone()).w_full().shrink().min_h(0.0).scroll(ScrollSpec::default()).child(rows);
        let mut surface = ringed(
            col().w_fit().min_w(144.0).shrink().min_h(0.0).padding(6.0).radius(8.0).fill(k.control).paint_order(20),
            1.0,
            k.line,
            SHADOW_LG,
        )
        .key(menu_key)
        .child(list);
        let list_scope = list_key.clone();
        let target = sel_key.clone();
        surface = surface.child(
            el().key("reveal")
                .role("none")
                .size(0.0, 0.0)
                .inert()
                .a11y_hidden()
                .transition(Transition::none())
                .on_mount_handler(TxHandler::any(move |tx| {
                    tx.scroll_into_view_in(list_scope.clone(), target.clone());
                    tx.live_only();
                })),
        );
        let menu = FloatingPlacement::new(Placement::BottomStart).gap(0.0).margin(5.0).apply(surface, &anchor_key);
        (anchor, menu)
    }
}

fn root_key(pane: usize, kind: u8) -> String {
    format!("dd-{pane}-{kind}")
}

fn menu_item(ctx: &Ctx, back: String, label: String, target: CalendarMonth, k: &Theme) -> El {
    let allowed = ctx.start_month.is_none_or(|s| target >= s) && ctx.end_month.is_none_or(|e| target <= e);
    let months = ctx.months;
    let (start, end) = (ctx.start_month, ctx.end_month);
    let mut item = still(row())
        .w_full()
        .items_center()
        .px(8.0)
        .py(6.0)
        .radius(6.0)
        .child(say(label, BASE, if allowed { k.text_default } else { k.text_inactive }).grow(1.0));
    if allowed {
        let ctx2 = ctx.clone();
        let root = format!("{}-{}", ctx.key, back);
        item = press_overlay_feel(item, k.interact)
            .cursor(Cursor::Pointer)
            .focus_highlight(k.tint)
            .no_focus_ring()
            .role("menuitem")
            .focusable(true)
            .press_on_return()
            .on_press(TxHandler::from_erased(move |mut s, tx| {
                let st = (ctx2.lens)(s.reborrow());
                st.show(target, months, start, end, tx.clock());
                tx.focus(root.clone(), true);
            }));
    } else {
        item = item.inert().layer_opacity(0.5);
    }
    item
}

fn options_for(
    kind: u8,
    view: CalendarMonth,
    start: Option<CalendarMonth>,
    end: Option<CalendarMonth>,
    labels: &DateLabels,
) -> Vec<(String, CalendarMonth)> {
    let mut all = Vec::new();
    if kind == 0 {
        for m in 1..=12u8 {
            let target = CalendarMonth { year: view.year, month: m };
            if start.is_none_or(|s| target >= s) && end.is_none_or(|e| target <= e) {
                all.push((labels.month_name(m).to_lowercase(), target));
            }
        }
    } else {
        let first = start.map_or(view.year - 100, |m| m.year);
        let last = end.map_or(view.year + 100, |m| m.year);
        for year in first..=last {
            all.push((year.to_string(), CalendarMonth { year, month: view.month }));
        }
    }
    all
}

fn choose_typed(ctx: &Ctx, mut s: StateAccess<'_>, kind: u8, text: &str, clock: f64) {
    let st = (ctx.lens)(s.reborrow());
    let view = st.view;
    let all = options_for(kind, view, ctx.start_month, ctx.end_month, &ctx.labels);
    let lower = text.to_lowercase();
    let prefix = if kind == 1 { format!("{}{}", st.typed, lower) } else { lower.clone() };
    let mut matches: Vec<_> = all.iter().filter(|(label, _)| label.starts_with(&prefix)).cloned().collect();
    if matches.is_empty() {
        matches = all.iter().filter(|(label, _)| label.starts_with(&lower)).cloned().collect();
    }
    if matches.is_empty() {
        st.typed.clear();
        return;
    }
    let first = matches[0].1;
    if kind == 1 {
        st.typed = prefix;
        if matches.len() == 1 || st.typed.len() >= 4 {
            st.show(first, ctx.months, ctx.start_month, ctx.end_month, clock);
            st.typed.clear();
        }
    } else {
        st.typed.clear();
        st.show(first, ctx.months, ctx.start_month, ctx.end_month, clock);
    }
}

fn dropdown_root(ctx: &Ctx, st: &DatePickerState, pane: usize, kind: u8, label: &str, k: &Theme) -> El {
    let open = st.menu == Some((pane, kind));
    let name = ctx.labels.date_segment_label(if kind == 0 { DateSegment::Month } else { DateSegment::Year }).to_owned();
    let mut root = still(row())
        .key(format!("{}-{}", ctx.key, root_key(pane, kind)))
        .h(28.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(4.0)
        .radius(6.0)
        .role("button")
        .label(name)
        .child(say(label.to_owned(), weight(BASE, 500.0), k.text_default))
        .child(glyph(&icons::CARET_DOWN, 16.0, k.text_subtle));
    if ctx.disable_navigation {
        root = root.aria_disabled(true).cursor(Cursor::NotAllowed);
    } else {
        let ctx2 = ctx.clone();
        let ctx3 = ctx.clone();
        root = press_surface(root, k.interact, false)
            .focusable(true)
            .focus_ring(2.0, 0.0, k.brand)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .on_press(TxHandler::from_erased(move |mut s, _| {
                let st = (ctx2.lens)(s.reborrow());
                st.typed.clear();
                st.menu = if st.menu == Some((pane, kind)) { None } else { Some((pane, kind)) };
            }))
            .on_key_handler(KeyHandler::from_erased(move |mut s, ev, tx| match &ev.key {
                Key::Text(text) => {
                    choose_typed(&ctx3, s.reborrow(), kind, text, tx.clock());
                    tx.focus(format!("{}-{}", ctx3.key, root_key(pane, kind)), true);
                    true
                }
                Key::Escape => {
                    let st = (ctx3.lens)(s.reborrow());
                    st.typed.clear();
                    st.menu.take().is_some()
                }
                _ => false,
            }));
    }
    let root = ringed(root, 1.0, k.line, &[]);
    if open { root.box_shadow(rune::Shadow { spread: 2.0, color: k.brand, ..rune::Shadow::default() }) } else { root }
}

fn nav_button(ctx: &Ctx, view: CalendarMonth, next: bool, k: &Theme) -> El {
    let enabled = if next { ctx.can_next(view) } else { ctx.can_prev(view) };
    let step = if ctx.paged { ctx.months as i32 } else { 1 };
    let delta = if next { step } else { -step };
    let action = if next { CalendarNavAction::NextMonth } else { CalendarNavAction::PrevMonth };
    let label = ctx.labels.nav_label(action).to_owned();
    let mut b = still(row()).size(CELL, CELL).center().radius(6.0).role("button").label(label).child(glyph(
        if next { &icons::CARET_RIGHT } else { &icons::CARET_LEFT },
        16.0,
        k.text_default,
    ));
    if enabled {
        let ctx2 = ctx.clone();
        b = press_surface(focus_ring(b, k), k.interact, false)
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .hover_fill(k.tint)
            .on_press(TxHandler::from_erased(move |mut s, tx| {
                ctx2.key_next(s.reborrow(), delta, tx.clock());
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
    } else if off || (outside && !middle) {
        k.text_inactive
    } else if today && !middle {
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
    let fade = Curve::tween_proportional(FAST, EASE);
    let hover = if off {
        None
    } else if filled {
        Some(k.contrast)
    } else if middle {
        Some(k.interact)
    } else {
        Some(k.tint)
    };
    let press_day_fill = if filled {
        pressed_tone(k.contrast)
    } else if middle {
        pressed_tone(k.interact)
    } else {
        k.interact
    };
    let hover_fill = hover.map(|color| {
        hover_wash(btn_corners, color, fade).group_press().press_fill(press_day_fill).press_motion(PRESS_DOWN, PRESS_UP)
    });
    let fill = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(btn_corners)
        .fill(k.contrast)
        .animated_changes()
        .opacity(if filled { 1.0 } else { 0.0 })
        .opacity_motion(fade);
    let fill = if off {
        fill.inert()
    } else {
        fill.group_press().press_fill(pressed_tone(k.contrast)).press_motion(PRESS_DOWN, PRESS_UP).a11y_hidden()
    };
    let fill = recolor(fill, Property::Fill, k.contrast, fade);
    let mut button = still(row())
        .size(CELL, CELL)
        .center()
        .corners(btn_corners)
        .fill(Color::TRANSPARENT)
        .hover_motion(fade, fade)
        .child(fill)
        // Under the pointer this one covers `fill`, so that its colour goes straight to the next, as in CSS.
        .children(hover_fill)
        .child(
            recolor(
                say(ctx.day_text.as_ref().map_or_else(|| date.day().to_string(), |f| f(date)), font, ink),
                Property::TextColor,
                ink,
                fade,
            )
            .a11y_hidden(),
        );
    if hover.is_some() {
        button = button.hover_group_pointer();
    }
    let label = ctx.day_name(date, today, selected);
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
            .press_group()
            .press_motion(PRESS_DOWN, PRESS_UP);
        if !filled {
            button = button.press_fill(press_day_fill);
        }
        button = button
            .on_press(TxHandler::from_erased(move |mut s, _| {
                press.select(s.reborrow(), date);
            }))
            .on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
                if on {
                    let st = (focus.lens)(s.reborrow());
                    if st.focused != date {
                        st.focused = date;
                    } else {
                        tx.live_only();
                    }
                } else {
                    tx.live_only();
                }
            }))
            .on_key_handler(KeyHandler::from_erased(move |mut s, ev, tx| keys.key_move(s.reborrow(), tx, date, ev)));
    }

    let (left, right) = (if selected && col == 0 { 6.0 } else { 0.0 }, if selected && col == 6 { 6.0 } else { 0.0 });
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
        cell = cell.child(el().pin(Some(18.0), Some(0.0), Some(0.0), Some(0.0)).fill(k.fill).inert());
    }
    if selected && end && !start && col != 0 {
        cell = cell.child(el().pin(Some(0.0), Some(0.0), Some(18.0), Some(0.0)).fill(k.fill).inert());
    }
    cell.child(button)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_menu_item_uses_press_overlay() {
        let mut st = DatePickerState::new(None);
        st.menu = Some((0, 0));
        let k = Theme::light();
        let ctx = Ctx {
            lens: Rc::new(|s: StateAccess<'_>| s.downcast::<DatePickerState>()),
            on_select: None,
            on_range: None,
            on_many: None,
            unavailable: None,
            hidden: None,
            min_date: None,
            max_date: None,
            min_count: None,
            max_count: None,
            required: false,
            months: 1,
            paged: false,
            disable_navigation: false,
            reverse_years: false,
            start_month: None,
            end_month: None,
            today: None,
            week_start: Weekday::Sunday,
            iso_weeks: false,
            labels: DateLabels::default(),
            today_word: "Today".to_owned(),
            selected_word: "Selected".to_owned(),
            week_labels: WeekNumberLabels::default(),
            day_text: None,
            key: "dp".to_owned(),
        };
        let item = menu_item(
            &ctx,
            "dp-month".to_owned(),
            "January".to_owned(),
            CalendarMonth::new(2026, 1).expect("valid calendar month"),
            k,
        );
        assert!(item.vis.press().a > 0.0, "date menu_item must use overlay .press() so focus_highlight cannot hide it");
    }
}
