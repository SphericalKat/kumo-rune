use rune::{Color, Cursor, El, col, el, row};
use rune_headless::{self as headless, DatePickerState, DateRange, DateValue, Weekday};

use crate::base::{glyph, say, still};
use crate::type_::{BASE, XS, tabular, weight};
use crate::{Theme, icons};

const CELL: f32 = 32.0;

/// A calendar month where someone chooses a day, or a range of days.
///
/// The mode comes from the state: [`DatePickerState::new`] for one day, [`DatePickerState::new_range`] for a range.
pub struct DatePicker {
    picker: headless::DatePicker,
    weeks: usize,
}

impl DatePicker {
    /// `access` reaches the [`DatePickerState`] in your state.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &DatePickerState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut DatePickerState + 'static,
    ) -> DatePicker {
        let month = state.view_month();
        let before = month.first_day().weekday().num_days_from_sunday() as usize;
        let weeks = (before + month.last_day().day() as usize).div_ceil(7);
        let picker = headless::DatePicker::new(state)
            .key(key)
            .first_day_of_week(Weekday::Sunday)
            .year_navigation(false)
            .on_edit(access);
        DatePicker { picker, weeks }
    }

    /// Marks today.
    pub fn today(mut self, date: DateValue) -> Self {
        self.picker = self.picker.today(date);
        self
    }

    /// The first and last days someone can choose.
    pub fn between(mut self, first: DateValue, last: DateValue) -> Self {
        self.picker = self.picker.range(first..=last);
        self
    }

    /// Days that no one can choose.
    pub fn unavailable(mut self, f: impl Fn(DateValue) -> bool + 'static) -> Self {
        self.picker = self.picker.is_disabled(f);
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, DateValue) + 'static) -> Self {
        self.picker = self.picker.on_select(f);
        self
    }

    pub fn on_select_range<S: 'static>(mut self, f: impl Fn(&mut S, DateRange) + 'static) -> Self {
        self.picker = self.picker.on_select_range(f);
        self
    }

    pub fn build(self, k: &'static Theme) -> El {
        let weeks = self.weeks;
        self.picker
            .root_container(col().w(252.0).gap(12.0).radius(12.0).fill(k.base).unselectable())
            .header_container(row().w_full().h(CELL).items_center())
            .render_heading(move |month| row().px(2.0).child(say(month.title(), weight(BASE, 500.0), k.text_default)))
            .render_nav(move |nav| {
                let next = nav.action == headless::CalendarNavAction::NextMonth;
                let (icon, right) = if next { (&icons::CARET_RIGHT, 2.0) } else { (&icons::CARET_LEFT, 38.0) };
                let e = still(row()).pin(None, Some(0.0), Some(right), None).size(CELL, CELL).center().radius(6.0);
                let e = e.focus_ring(2.0, 0.0, k.brand).child(glyph(icon, 16.0, k.text_default));
                if nav.active {
                    e.cursor(Cursor::Pointer).hover_fill(k.tint)
                } else {
                    e.cursor(Cursor::NotAllowed).layer_opacity(0.5)
                }
            })
            .render_weekday(move |day| {
                let name = &day.weekday.full_name()[..2];
                row().w(36.0).h(20.0).center().child(say(name, XS, k.text_subtle).a11y_hidden())
            })
            .render_week_row(move |i| row().mt(8.0).hidden(i >= weeks))
            .render_day(move |day| cell(day, k))
            .build()
    }
}

fn cell(day: headless::CalendarDayState, k: &Theme) -> El {
    let (starts, ends) = (day.is_range_start(), day.is_range_end());
    let middle = day.in_range() && !starts && !ends;
    let filled = day.selected && !middle;
    let (first, last) = (day.column_index == 1, day.column_index == 7);
    let off = day.day_disabled || day.widget_disabled;
    let ink = match day {
        _ if filled => k.text_inverse,
        _ if off => k.text_inactive,
        _ if middle => k.text_default,
        d if !d.day.in_month => k.text_inactive,
        d if d.today => k.text_link,
        _ => k.text_default,
    };
    let bold = day.today && !filled && day.day.in_month;
    let square = |flat: bool| if flat { 0.0 } else { 6.0 };
    let (l, r) = (square(ends && !starts && !first), square(starts && !ends && !last));

    let font = weight(tabular(BASE), if bold { 600.0 } else { 400.0 });
    let button = still(row())
        .size(CELL, CELL)
        .center()
        .corners([l, r, r, l])
        .fill(if filled { k.contrast } else { Color::TRANSPARENT })
        .child(say(day.day.date.day().to_string(), font, ink).a11y_hidden());
    let button = match (off || filled, middle) {
        (true, _) => button,
        (false, true) => button.group_fill(k.interact),
        (false, false) => button.group_fill(k.tint),
    };
    // The band runs behind the days of a range, and meets the end squares at their inner half.
    let band = (day.in_range() && !(starts && ends)).then(|| {
        let left = if starts { 16.0 } else { -2.0 };
        let right = if ends { 16.0 } else { -2.0 };
        let (l, r) = (if first { 6.0 } else { 0.0 }, if last { 6.0 } else { 0.0 });
        let band = el().pin(Some(left), Some(0.0), Some(right), Some(0.0)).corners([l, r, r, l]);
        band.fill(if starts && last || ends && first { Color::TRANSPARENT } else { k.fill })
    });
    still(row())
        .size(CELL, CELL)
        .mx(2.0)
        .corners([l, r, r, l])
        .hover_group_pointer()
        .focus_ring(2.0, 0.0, k.brand)
        .cursor(if off { Cursor::NotAllowed } else { Cursor::Pointer })
        .children(band)
        .child(button)
}
