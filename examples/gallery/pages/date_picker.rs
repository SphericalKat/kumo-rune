use kumo_rune::{
    Button, ButtonVariant, CaptionLayout, DateLabels, DatePicker, DatePickerState, DateRange, DateValue, Popover, Size,
    Text, Theme, icons,
};
use rune::{Color, Cursor, El, col, el, row};

use super::Demos;

/// The day Kumo's rendered documentation marks as today.
const TODAY: DateValue = match DateValue::new(2026, 12, 23) {
    Some(d) => d,
    None => unreachable!(),
};

pub struct State {
    // code: Single Date Selection
    single_a: DatePickerState,
    // end
    // code: Single Date Selection #2
    single_b: DatePickerState,
    // end
    // code: Multiple Date Selection
    multiple: DatePickerState,
    // end
    // code: Date Range Selection
    range: DatePickerState,
    // end
    // code: Range with Min/Max Constraints
    range_min_max: DatePickerState,
    // end
    // code: Month and Year Dropdowns
    dropdown: DatePickerState,
    // end
    // code: With Popover
    pop_single: DatePickerState,
    pop_single_open: bool,
    // end
    // code: Date Range with Popover
    pop_range: DatePickerState,
    pop_range_open: bool,
    // end
    // code: Date Range with Presets
    presets: DatePickerState,
    presets_open: bool,
    // end
    // code: Disabled Dates with Usage Limits
    disabled: DatePickerState,
    // end
    // code: Week Starts on Monday
    week: DatePickerState,
    // end
    // code: Hidden Weekday Names
    no_weekdays: DatePickerState,
    // end
    // code: Paged Navigation
    paged: DatePickerState,
    // end
    // code: Reversed Months
    reversed: DatePickerState,
    // end
    // code: Focus on Open
    focus: DatePickerState,
    // end
    // code: Labels in German
    german: DatePickerState,
    // end
    // code: Hidden Weekend Days
    hidden: DatePickerState,
    // end
    // code: Devanagari Day Numbers
    devanagari: DatePickerState,
    // end
    // code: Arabic Day Numbers
    arabic: DatePickerState,
    // end
    // code: No Month Buttons
    hide_nav: DatePickerState,
    // end
    // code: Locked Navigation
    disable_nav: DatePickerState,
    // end
    // code: Locked Navigation with Dropdowns
    disable_nav_dropdown: DatePickerState,
    // end
    // code: Years Newest First
    reverse_years: DatePickerState,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            single_a: DatePickerState::with_focus(None, TODAY),
            single_b: DatePickerState::with_focus(None, TODAY),
            multiple: DatePickerState::with_multiple_focus(Vec::new(), TODAY),
            range: DatePickerState::with_range_focus(None, TODAY),
            range_min_max: DatePickerState::with_range_focus(None, TODAY),
            dropdown: DatePickerState::with_focus(None, TODAY),
            pop_single: DatePickerState::with_focus(None, crate::today()),
            pop_single_open: false,
            pop_range: DatePickerState::with_range_focus(None, crate::today()),
            pop_range_open: false,
            presets: DatePickerState::with_range_focus(None, crate::today()),
            presets_open: false,
            disabled: DatePickerState::with_multiple_focus(Vec::new(), TODAY),
            week: DatePickerState::with_focus(None, TODAY),
            no_weekdays: DatePickerState::with_focus(None, TODAY),
            paged: DatePickerState::with_focus(None, TODAY),
            reversed: DatePickerState::with_focus(None, TODAY),
            focus: DatePickerState::with_focus(None, TODAY),
            german: DatePickerState::with_focus(None, TODAY),
            hidden: DatePickerState::with_focus(None, TODAY),
            devanagari: DatePickerState::with_focus(None, TODAY),
            arabic: DatePickerState::with_focus(None, TODAY),
            hide_nav: DatePickerState::with_focus(None, TODAY),
            disable_nav: DatePickerState::with_focus(None, TODAY),
            disable_nav_dropdown: DatePickerState::with_focus(None, TODAY),
            reverse_years: DatePickerState::with_focus(None, TODAY),
        }
    }
}

// code: Single Date Selection | Single Date Selection #2 | Date Range Selection | With Popover | Date Range with Popover | Date Range with Presets
fn fmt_date(d: DateValue) -> String {
    format!("{}/{}/{}", d.month(), d.day(), d.year())
}
// end

// code: Date Range with Presets
fn day(year: i32, month: u8, day: u8) -> DateValue {
    DateValue::new(year, month, day).expect("valid date")
}

fn preset_list(s: &crate::State, k: &'static Theme) -> El {
    let today = s.today;
    let last_of = |d: DateValue| day(d.year(), d.month(), DateValue::days_in_month(d.year(), d.month()));
    let prev = day(today.year(), today.month(), 1).add_months(-1).unwrap_or(today);
    let presets: Vec<(&'static str, DateRange)> = vec![
        ("Today", DateRange::single(today)),
        ("Last 7 days", DateRange::new(today.add_days(-6).unwrap_or(today), today)),
        ("Last 30 days", DateRange::new(today.add_days(-29).unwrap_or(today), today)),
        ("Last 90 days", DateRange::new(today.add_days(-89).unwrap_or(today), today)),
        ("This month", DateRange::new(day(today.year(), today.month(), 1), last_of(today))),
        ("Last month", DateRange::new(day(prev.year(), prev.month(), 1), last_of(prev))),
    ];
    let active = s.pages.date_picker.presets.selected_range();
    let mut list =
        col().w_fit().gap(4.0).pl(8.0).pr(8.0).py(8.0).border_sides([0.0, 1.0, 0.0, 0.0], k.hairline).border_layout();
    for (label, range) in presets {
        let on = active.is_some_and(|r| r.start == range.start && r.end == range.end);
        let mut item = row()
            .instant_changes()
            .px(12.0)
            .py(6.0)
            .radius(6.0)
            .unselectable()
            .cursor(Cursor::Pointer)
            .fill(if on { k.contrast } else { Color::TRANSPARENT })
            .role("button")
            .label(label)
            .focusable(true)
            .press_on_return()
            .on_press(move |s: &mut crate::State| {
                s.pages.date_picker.presets.set_selected_range(Some(range));
                s.pages.date_picker.presets.set_view_month(range.start.year(), range.start.month());
            })
            .child(Text::new(label).size(Size::Sm).color(if on { k.text_inverse } else { k.text_subtle }).build(k));
        if !on {
            item = item.hover_fill(k.control);
        }
        list = list.child(item);
    }
    list
}
// end

/// Writes a number with the ten digits that start at `zero`, such as `'०'`.
// code: Devanagari Day Numbers | Arabic Day Numbers
fn local_digits(n: i32, zero: u32) -> String {
    n.to_string().chars().map(|c| char::from_u32(zero + c.to_digit(10).unwrap_or(0)).unwrap_or(c)).collect()
}

fn local_digit_labels(zero: u32) -> DateLabels {
    DateLabels::new().format_month_title(move |month, labels| {
        format!("{} {}", labels.month_name(month.month), local_digits(month.year, zero))
    })
}
// end

/// The calendar's words in German, as react-day-picker's `de` locale writes them.
fn german_labels() -> DateLabels {
    DateLabels::new()
        .months([
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ])
        .weekdays_full(["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"])
        .weekdays_short(["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"])
        .prev_month("Zum vorherigen Monat")
        .next_month("Zum nächsten Monat")
        .day_label_pattern("{weekday}, {day}. {month} {year}")
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Single Date Selection
    let single_a_words = match s.pages.date_picker.single_a.selected() {
        Some(d) => format!("Selected: {}", fmt_date(d)),
        None => "Selected: None".into(),
    };
    let single_a = col()
        .w_fit()
        .gap(16.0)
        .child(
            DatePicker::new("dp-single-a", &s.pages.date_picker.single_a, |s: &mut crate::State| {
                &mut s.pages.date_picker.single_a
            })
            .today(DateValue::new(2026, 12, 23).expect("valid date"))
            .pad(12.0)
            .on_select(|s: &mut crate::State, d| {
                if let Some(d) = d {
                    s.pages.date_picker.single_a.set_selected(Some(d));
                }
            })
            .build(k),
        )
        .child(Text::new(single_a_words).size(Size::Sm).secondary().build(k).self_stretch());
    // end

    // code: Single Date Selection #2
    let single_b_words = match s.pages.date_picker.single_b.selected() {
        Some(d) => format!("Selected: {}", fmt_date(d)),
        None => "Selected: None".into(),
    };
    let single_b = col()
        .w_fit()
        .gap(16.0)
        .child(
            DatePicker::new("dp-single-b", &s.pages.date_picker.single_b, |s: &mut crate::State| {
                &mut s.pages.date_picker.single_b
            })
            .today(DateValue::new(2026, 12, 23).expect("valid date"))
            .pad(12.0)
            .on_select(|s: &mut crate::State, d| {
                if let Some(d) = d {
                    s.pages.date_picker.single_b.set_selected(Some(d));
                }
            })
            .build(k),
        )
        .child(Text::new(single_b_words).size(Size::Sm).secondary().build(k).self_stretch());
    // end

    // code: Multiple Date Selection
    let multiple_words = format!("Selected: {} date(s)", s.pages.date_picker.multiple.selected_dates().len());
    let multiple = col()
        .w_fit()
        .gap(16.0)
        .child(
            DatePicker::new("dp-multiple", &s.pages.date_picker.multiple, |s: &mut crate::State| {
                &mut s.pages.date_picker.multiple
            })
            .today(DateValue::new(2026, 12, 23).expect("valid date"))
            .max(5)
            .pad(12.0)
            .on_select_many(|s: &mut crate::State, dates| s.pages.date_picker.multiple.set_selected_dates(dates))
            .build(k),
        )
        .child(Text::new(multiple_words).size(Size::Sm).secondary().build(k).self_stretch());
    // end

    // code: Date Range Selection
    let range_words = match s.pages.date_picker.range.selected_range() {
        Some(r) => format!("Range: {} - {}", fmt_date(r.start), fmt_date(r.end)),
        None => "Range: None".into(),
    };
    let range = col()
        .w_fit()
        .gap(16.0)
        .child(
            DatePicker::new("dp-range", &s.pages.date_picker.range, |s: &mut crate::State| {
                &mut s.pages.date_picker.range
            })
            .today(DateValue::new(2026, 12, 23).expect("valid date"))
            .months(2)
            .pad(12.0)
            .on_select_range(|s: &mut crate::State, r| s.pages.date_picker.range.set_selected_range(r))
            .build(k),
        )
        .child(Text::new(range_words).size(Size::Sm).secondary().build(k).self_stretch());
    // end

    // code: Range with Min/Max Constraints
    let range_min_max = DatePicker::new("dp-range-mm", &s.pages.date_picker.range_min_max, |s: &mut crate::State| {
        &mut s.pages.date_picker.range_min_max
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .min(3)
    .max(7)
    .pad(12.0)
    .on_select_range(|s: &mut crate::State, r| s.pages.date_picker.range_min_max.set_selected_range(r))
    .footer(row().h(18.5714).items_center().child(Text::new("Select 3-7 nights").size(Size::Xs).secondary().build(k)))
    .build(k);
    // end

    // code: Month and Year Dropdowns
    let dropdown = DatePicker::new("dp-dropdown", &s.pages.date_picker.dropdown, |s: &mut crate::State| {
        &mut s.pages.date_picker.dropdown
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .caption_layout(CaptionLayout::Dropdown)
    .start_month(DateValue::new(2020, 1, 1).expect("valid date"))
    .end_month(DateValue::new(2030, 12, 1).expect("valid date"))
    .pad(12.0)
    .build(k);
    // end

    // code: With Popover
    let single_label = s.pages.date_picker.pop_single.selected().map_or_else(|| "Pick a date".into(), fmt_date);
    let pop_single = Popover::new(&s.ui, "dp-pop-single", s.pages.date_picker.pop_single_open)
        .pad(12.0)
        .content(
            DatePicker::new("dp-pop-single-cal", &s.pages.date_picker.pop_single, |s: &mut crate::State| {
                &mut s.pages.date_picker.pop_single
            })
            .today(s.today)
            .on_select(|s: &mut crate::State, d| s.pages.date_picker.pop_single.set_selected(d))
            .build(k),
        )
        .on_open_change(|s: &mut crate::State, open| s.pages.date_picker.pop_single_open = open)
        .build(
            Button::new(single_label).variant(ButtonVariant::Outline).icon(&icons::CALENDAR_DOTS).build(k),
            k,
            layer,
        );
    // end

    // code: Date Range with Popover
    let range_label = match s.pages.date_picker.pop_range.selected_range() {
        Some(r) => format!("{} \u{2013} {}", fmt_date(r.start), fmt_date(r.end)),
        None => "Select dates".into(),
    };
    let pop_range = Popover::new(&s.ui, "dp-pop-range", s.pages.date_picker.pop_range_open)
        .pad(12.0)
        .content(
            DatePicker::new("dp-pop-range-cal", &s.pages.date_picker.pop_range, |s: &mut crate::State| {
                &mut s.pages.date_picker.pop_range
            })
            .today(s.today)
            .months(2)
            .on_select_range(|s: &mut crate::State, r| s.pages.date_picker.pop_range.set_selected_range(r))
            .build(k),
        )
        .on_open_change(|s: &mut crate::State, open| s.pages.date_picker.pop_range_open = open)
        .build(Button::new(range_label).variant(ButtonVariant::Outline).icon(&icons::CALENDAR_DOTS).build(k), k, layer);
    // end

    // code: Date Range with Presets
    let preset_label = match s.pages.date_picker.presets.selected_range() {
        Some(r) => format!("{} \u{2013} {}", fmt_date(r.start), fmt_date(r.end)),
        None => "Select dates".into(),
    };
    let presets_content = row().w_fit().items_stretch().child(preset_list(s, k)).child(
        el().padding(12.0).child(
            DatePicker::new("dp-presets-cal", &s.pages.date_picker.presets, |s: &mut crate::State| {
                &mut s.pages.date_picker.presets
            })
            .today(s.today)
            .months(2)
            .on_select_range(|s: &mut crate::State, r| s.pages.date_picker.presets.set_selected_range(r))
            .build(k),
        ),
    );
    let presets = Popover::new(&s.ui, "dp-presets", s.pages.date_picker.presets_open)
        .pad(0.0)
        .content(presets_content)
        .on_open_change(|s: &mut crate::State, open| s.pages.date_picker.presets_open = open)
        .build(
            Button::new(preset_label).variant(ButtonVariant::Outline).icon(&icons::CALENDAR_DOTS).build(k),
            k,
            layer,
        );
    // end

    // code: Disabled Dates with Usage Limits
    let disabled_words = format!(
        "{}/5 days selected. Grayed dates are unavailable.",
        s.pages.date_picker.disabled.selected_dates().len()
    );
    let disabled = DatePicker::new("dp-disabled", &s.pages.date_picker.disabled, |s: &mut crate::State| {
        &mut s.pages.date_picker.disabled
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .max(5)
    .unavailable(|d| d.year() == 2026 && d.month() == 12 && matches!(d.day(), 5 | 12 | 18 | 25))
    .fixed_weeks(true)
    .pad(12.0)
    .on_select_many(|s: &mut crate::State, dates| s.pages.date_picker.disabled.set_selected_dates(dates))
    .footer(col().w_full().pt(8.0).child(Text::new(disabled_words).size(Size::Xs).secondary().build(k)))
    .build(k);
    // end

    // code: Week Starts on Monday
    let week =
        DatePicker::new("dp-week", &s.pages.date_picker.week, |s: &mut crate::State| &mut s.pages.date_picker.week)
            .today(DateValue::new(2026, 12, 23).expect("valid date"))
            .week_starts_on(kumo_rune::Weekday::Monday)
            .pad(12.0)
            .build(k);
    // end

    // code: Hidden Weekday Names
    let no_weekdays = DatePicker::new("dp-no-weekdays", &s.pages.date_picker.no_weekdays, |s: &mut crate::State| {
        &mut s.pages.date_picker.no_weekdays
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .hide_weekdays(true)
    .pad(12.0)
    .build(k);
    // end

    // code: Paged Navigation
    let paged =
        DatePicker::new("dp-paged", &s.pages.date_picker.paged, |s: &mut crate::State| &mut s.pages.date_picker.paged)
            .today(DateValue::new(2026, 12, 23).expect("valid date"))
            .months(2)
            .paged_navigation(true)
            .pad(12.0)
            .build(k);
    // end

    // code: Reversed Months
    let reversed = DatePicker::new("dp-reversed", &s.pages.date_picker.reversed, |s: &mut crate::State| {
        &mut s.pages.date_picker.reversed
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .months(2)
    .reverse_months(true)
    .pad(12.0)
    .build(k);
    // end

    // code: Focus on Open
    let focus =
        DatePicker::new("dp-focus", &s.pages.date_picker.focus, |s: &mut crate::State| &mut s.pages.date_picker.focus)
            .today(DateValue::new(2026, 12, 23).expect("valid date"))
            .auto_focus(true)
            .pad(12.0)
            .build(k);
    // end

    // code: Labels in German
    let german = DatePicker::new("dp-german", &s.pages.date_picker.german, |s: &mut crate::State| {
        &mut s.pages.date_picker.german
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .week_starts_on(kumo_rune::Weekday::Monday)
    .labels(german_labels())
    .day_state_labels("Heute", "ausgewählt")
    .pad(12.0)
    .build(k);
    // end

    // code: Hidden Weekend Days
    let hidden = DatePicker::new("dp-hidden", &s.pages.date_picker.hidden, |s: &mut crate::State| {
        &mut s.pages.date_picker.hidden
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .hidden(|d| matches!(d.weekday(), kumo_rune::Weekday::Saturday | kumo_rune::Weekday::Sunday))
    .pad(12.0)
    .build(k);
    // end

    // code: Devanagari Day Numbers
    let devanagari = DatePicker::new("dp-devanagari", &s.pages.date_picker.devanagari, |s: &mut crate::State| {
        &mut s.pages.date_picker.devanagari
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .labels(local_digit_labels(0x0966))
    .day_text(|d| local_digits(i32::from(d.day()), 0x0966))
    .pad(12.0)
    .build(k);
    // end

    // code: Arabic Day Numbers
    let arabic = DatePicker::new("dp-arabic", &s.pages.date_picker.arabic, |s: &mut crate::State| {
        &mut s.pages.date_picker.arabic
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .labels(local_digit_labels(0x0660))
    .day_text(|d| local_digits(i32::from(d.day()), 0x0660))
    .pad(12.0)
    .build(k);
    // end

    // code: No Month Buttons
    let hide_nav = DatePicker::new("dp-hide-nav", &s.pages.date_picker.hide_nav, |s: &mut crate::State| {
        &mut s.pages.date_picker.hide_nav
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .hide_navigation(true)
    .pad(12.0)
    .build(k);
    // end

    // code: Locked Navigation
    let disable_nav = DatePicker::new("dp-disable-nav", &s.pages.date_picker.disable_nav, |s: &mut crate::State| {
        &mut s.pages.date_picker.disable_nav
    })
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .disable_navigation(true)
    .pad(12.0)
    .build(k);
    // end

    // code: Locked Navigation with Dropdowns
    let disable_nav_dropdown = DatePicker::new(
        "dp-disable-nav-dropdown",
        &s.pages.date_picker.disable_nav_dropdown,
        |s: &mut crate::State| &mut s.pages.date_picker.disable_nav_dropdown,
    )
    .today(DateValue::new(2026, 12, 23).expect("valid date"))
    .caption_layout(CaptionLayout::Dropdown)
    .start_month(DateValue::new(2020, 1, 1).expect("valid date"))
    .end_month(DateValue::new(2030, 12, 1).expect("valid date"))
    .disable_navigation(true)
    .pad(12.0)
    .build(k);
    // end

    // code: Years Newest First
    let reverse_years =
        DatePicker::new("dp-reverse-years", &s.pages.date_picker.reverse_years, |s: &mut crate::State| {
            &mut s.pages.date_picker.reverse_years
        })
        .today(DateValue::new(2026, 12, 23).expect("valid date"))
        .caption_layout(CaptionLayout::Dropdown)
        .start_month(DateValue::new(2020, 1, 1).expect("valid date"))
        .end_month(DateValue::new(2030, 12, 1).expect("valid date"))
        .reverse_years(true)
        .pad(12.0)
        .build(k);
    // end

    vec![
        ("Single Date Selection", single_a),
        ("Single Date Selection", single_b),
        ("Multiple Date Selection", multiple),
        ("Date Range Selection", range),
        ("Range with Min/Max Constraints", range_min_max),
        ("Month and Year Dropdowns", dropdown),
        ("With Popover", pop_single),
        ("Date Range with Popover", pop_range),
        ("Date Range with Presets", presets),
        ("Disabled Dates with Usage Limits", disabled),
        ("Week Starts on Monday", week),
        ("Hidden Weekday Names", no_weekdays),
        ("Paged Navigation", paged),
        ("Reversed Months", reversed),
        ("Focus on Open", focus),
        ("Labels in German", german),
        ("Hidden Weekend Days", hidden),
        ("Devanagari Day Numbers", devanagari),
        ("Arabic Day Numbers", arabic),
        ("No Month Buttons", hide_nav),
        ("Locked Navigation", disable_nav),
        ("Locked Navigation with Dropdowns", disable_nav_dropdown),
        ("Years Newest First", reverse_years),
    ]
}
