use kumo_rune::{
    Button, ButtonVariant, CaptionLayout, DateLabels, DatePicker, DatePickerState, DateRange, DateValue, Popover, Size, Text, Theme,
    icons,
};
use rune::{Color, Cursor, El, col, el, row};

use super::Demos;

/// The day Kumo's rendered documentation marks as today.
const TODAY: DateValue = match DateValue::new(2026, 12, 23) {
    Some(d) => d,
    None => unreachable!(),
};

/// The day a calendar mounted in the browser marks as today.
const NOW: DateValue = match DateValue::new(2026, 12, 25) {
    Some(d) => d,
    None => unreachable!(),
};

pub struct State {
    single_a: DatePickerState,
    single_b: DatePickerState,
    multiple: DatePickerState,
    range: DatePickerState,
    range_min_max: DatePickerState,
    dropdown: DatePickerState,
    pop_single: DatePickerState,
    pop_single_open: bool,
    pop_range: DatePickerState,
    pop_range_open: bool,
    presets: DatePickerState,
    presets_open: bool,
    disabled: DatePickerState,
    week: DatePickerState,
    no_weekdays: DatePickerState,
    paged: DatePickerState,
    reversed: DatePickerState,
    focus: DatePickerState,
    german: DatePickerState,
    hidden: DatePickerState,
    devanagari: DatePickerState,
    arabic: DatePickerState,
    hide_nav: DatePickerState,
    disable_nav: DatePickerState,
    disable_nav_dropdown: DatePickerState,
    reverse_years: DatePickerState,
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
            pop_single: DatePickerState::with_focus(None, NOW),
            pop_single_open: false,
            pop_range: DatePickerState::with_range_focus(None, NOW),
            pop_range_open: false,
            presets: DatePickerState::with_range_focus(None, NOW),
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

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.date_picker
}

fn day(year: i32, month: u8, day: u8) -> DateValue {
    DateValue::new(year, month, day).expect("valid date")
}

fn fmt_date(d: DateValue) -> String {
    format!("{}/{}/{}", d.month(), d.day(), d.year())
}

fn single_demo(
    key: &str,
    st: &DatePickerState,
    pick: fn(&mut State) -> &mut DatePickerState,
    k: &'static Theme,
) -> El {
    let words = match st.selected() {
        Some(d) => format!("Selected: {}", fmt_date(d)),
        None => "Selected: None".into(),
    };
    let picker = DatePicker::new(key, st, move |s: &mut crate::State| pick(state(s)))
        .today(TODAY)
        .pad(12.0)
        .on_select(move |s: &mut crate::State, d| {
            if let Some(d) = d {
                pick(state(s)).set_selected(Some(d));
            }
        })
        .build(k);
    col()
        .w_fit()
        .gap(16.0)
        .child(picker)
        .child(Text::new(words).size(Size::Sm).secondary().build(k).self_stretch())
}

fn preset_list(page: &State, today: DateValue, k: &'static Theme) -> El {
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
    let active = page.presets.selected_range();
    let mut list = col().w_fit().gap(4.0).pl(8.0).pr(9.0).py(8.0);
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
                let page = state(s);
                page.presets.set_selected_range(Some(range));
                page.presets.set_view_month(range.start.year(), range.start.month());
            })
            .child(
                Text::new(label)
                    .size(Size::Sm)
                    .color(if on { k.text_inverse } else { k.text_subtle })
                    .build(k),
            );
        if !on {
            item = item.hover_fill(k.control);
        }
        list = list.child(item);
    }
    row()
        .w_fit()
        .items_start()
        .child(list)
        .child(el().pin(None, Some(0.0), Some(0.0), Some(0.0)).w(1.0).fill(k.hairline).inert())
}

/// Writes a number with the ten digits that start at `zero`, such as `'०'`.
fn local_digits(n: i32, zero: u32) -> String {
    n.to_string().chars().map(|c| char::from_u32(zero + c.to_digit(10).unwrap_or(0)).unwrap_or(c)).collect()
}

/// The labels for day numbers in another script: the month title has their digits too.
fn local_digit_labels(zero: u32) -> DateLabels {
    DateLabels::new().format_month_title(move |month, labels| {
        format!("{} {}", labels.month_name(month.month), local_digits(month.year, zero))
    })
}

/// The calendar's words in German. Every other word keeps Rune's English default.
fn german_labels() -> DateLabels {
    DateLabels::new()
        .months([
            "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November",
            "Dezember",
        ])
        .weekdays_full(["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"])
        .weekdays_short(["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"])
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.date_picker;
    let single_a = single_demo("dp-single-a", &page.single_a, |p| &mut p.single_a, k);
    let single_b = single_demo("dp-single-b", &page.single_b, |p| &mut p.single_b, k);

    let many_words = format!("Selected: {} date(s)", page.multiple.selected_dates().len());
    let multiple = col()
        .w_fit()
        .gap(16.0)
        .child(
            DatePicker::new("dp-multiple", &page.multiple, |s: &mut crate::State| &mut state(s).multiple)
                .today(TODAY)
                .max(5)
                .pad(12.0)
                .on_select_many(|s: &mut crate::State, dates| state(s).multiple.set_selected_dates(dates))
                .build(k),
        )
        .child(Text::new(many_words).size(Size::Sm).secondary().build(k).self_stretch());

    let range_words = match page.range.selected_range() {
        Some(r) => format!("Range: {} - {}", fmt_date(r.start), fmt_date(r.end)),
        None => "Range: None".into(),
    };
    let range = col()
        .w_fit()
        .gap(16.0)
        .child(
            DatePicker::new("dp-range", &page.range, |s: &mut crate::State| &mut state(s).range)
                .today(TODAY)
                .months(2)
                .pad(12.0)
                .on_select_range(|s: &mut crate::State, r| state(s).range.set_selected_range(r))
                .build(k),
        )
        .child(Text::new(range_words).size(Size::Sm).secondary().build(k).self_stretch());

    let range_min_max = DatePicker::new("dp-range-mm", &page.range_min_max, |s: &mut crate::State| {
        &mut state(s).range_min_max
    })
    .today(TODAY)
    .min(3)
    .max(7)
    .pad(12.0)
    .on_select_range(|s: &mut crate::State, r| state(s).range_min_max.set_selected_range(r))
    .footer(
        row()
            .h(18.5714)
            .items_center()
            .child(Text::new("Select 3-7 nights").size(Size::Xs).secondary().build(k)),
    )
    .build(k);

    let dropdown = DatePicker::new("dp-dropdown", &page.dropdown, |s: &mut crate::State| &mut state(s).dropdown)
        .today(TODAY)
        .caption_layout(CaptionLayout::Dropdown)
        .start_month(day(2020, 1, 1))
        .end_month(day(2030, 12, 1))
        .pad(12.0)
        .build(k);

    let single_label = page.pop_single.selected().map_or_else(|| "Pick a date".into(), fmt_date);
    let pop_single = Popover::new(&s.ui, "dp-pop-single", page.pop_single_open)
        .pad(12.0)
        .content(
            DatePicker::new("dp-pop-single-cal", &page.pop_single, |s: &mut crate::State| &mut state(s).pop_single)
                .today(NOW)
                .on_select(|s: &mut crate::State, d| state(s).pop_single.set_selected(d))
                .build(k),
        )
        .on_open_change(|s: &mut crate::State, open| state(s).pop_single_open = open)
        .build(
            Button::new(single_label)
                .variant(ButtonVariant::Outline)
                .icon(&icons::CALENDAR_DOTS)
                .build(k),
            k,
            layer,
        );

    let range_label = match page.pop_range.selected_range() {
        Some(r) => format!("{} \u{2013} {}", fmt_date(r.start), fmt_date(r.end)),
        None => "Select dates".into(),
    };
    let pop_range = Popover::new(&s.ui, "dp-pop-range", page.pop_range_open)
        .pad(12.0)
        .content(
            DatePicker::new("dp-pop-range-cal", &page.pop_range, |s: &mut crate::State| &mut state(s).pop_range)
                .today(NOW)
                .months(2)
                .on_select_range(|s: &mut crate::State, r| state(s).pop_range.set_selected_range(r))
                .build(k),
        )
        .on_open_change(|s: &mut crate::State, open| state(s).pop_range_open = open)
        .build(
            Button::new(range_label)
                .variant(ButtonVariant::Outline)
                .icon(&icons::CALENDAR_DOTS)
                .build(k),
            k,
            layer,
        );

    let preset_label = match page.presets.selected_range() {
        Some(r) => format!("{} \u{2013} {}", fmt_date(r.start), fmt_date(r.end)),
        None => "Select dates".into(),
    };
    let presets_content = row().w_fit().items_start().child(preset_list(page, NOW, k)).child(
        el().padding(12.0).child(
            DatePicker::new("dp-presets-cal", &page.presets, |s: &mut crate::State| &mut state(s).presets)
                .today(NOW)
                .months(2)
                .on_select_range(|s: &mut crate::State, r| state(s).presets.set_selected_range(r))
                .build(k),
        ),
    );
    let presets = Popover::new(&s.ui, "dp-presets", page.presets_open)
        .pad(0.0)
        .content(presets_content)
        .on_open_change(|s: &mut crate::State, open| state(s).presets_open = open)
        .build(
            Button::new(preset_label)
                .variant(ButtonVariant::Outline)
                .icon(&icons::CALENDAR_DOTS)
                .build(k),
            k,
            layer,
        );

    let disabled_words = format!(
        "{}/5 days selected. Grayed dates are unavailable.",
        page.disabled.selected_dates().len()
    );
    let disabled = DatePicker::new("dp-disabled", &page.disabled, |s: &mut crate::State| &mut state(s).disabled)
        .today(TODAY)
        .max(5)
        .unavailable(|d| d.year() == 2026 && d.month() == 12 && matches!(d.day(), 5 | 12 | 18 | 25))
        .fixed_weeks(true)
        .pad(12.0)
        .on_select_many(|s: &mut crate::State, dates| state(s).disabled.set_selected_dates(dates))
        .footer(
            col()
                .w_full()
                .pt(8.0)
                .child(Text::new(disabled_words).size(Size::Xs).secondary().build(k)),
        )
        .build(k);

    let week = DatePicker::new("dp-week", &page.week, |s: &mut crate::State| &mut state(s).week)
        .today(TODAY)
        .week_starts_on(kumo_rune::Weekday::Monday)
        .pad(12.0)
        .build(k);

    let no_weekdays = DatePicker::new("dp-no-weekdays", &page.no_weekdays, |s: &mut crate::State| {
        &mut state(s).no_weekdays
    })
    .today(TODAY)
    .hide_weekdays(true)
    .pad(12.0)
    .build(k);

    let paged = DatePicker::new("dp-paged", &page.paged, |s: &mut crate::State| &mut state(s).paged)
        .today(TODAY)
        .months(2)
        .paged_navigation(true)
        .pad(12.0)
        .build(k);

    let reversed = DatePicker::new("dp-reversed", &page.reversed, |s: &mut crate::State| &mut state(s).reversed)
        .today(TODAY)
        .months(2)
        .reverse_months(true)
        .pad(12.0)
        .build(k);

    let focus = DatePicker::new("dp-focus", &page.focus, |s: &mut crate::State| &mut state(s).focus)
        .today(TODAY)
        .auto_focus(true)
        .pad(12.0)
        .build(k);

    let german = DatePicker::new("dp-german", &page.german, |s: &mut crate::State| &mut state(s).german)
        .today(TODAY)
        .week_starts_on(kumo_rune::Weekday::Monday)
        .labels(german_labels())
        .pad(12.0)
        .build(k);

    let hidden = DatePicker::new("dp-hidden", &page.hidden, |s: &mut crate::State| &mut state(s).hidden)
        .today(TODAY)
        .hidden(|d| matches!(d.weekday(), kumo_rune::Weekday::Saturday | kumo_rune::Weekday::Sunday))
        .pad(12.0)
        .build(k);

    let devanagari = DatePicker::new("dp-devanagari", &page.devanagari, |s: &mut crate::State| {
        &mut state(s).devanagari
    })
    .today(TODAY)
    .labels(local_digit_labels(0x0966))
    .day_text(|d| local_digits(i32::from(d.day()), 0x0966))
    .pad(12.0)
    .build(k);

    let arabic = DatePicker::new("dp-arabic", &page.arabic, |s: &mut crate::State| &mut state(s).arabic)
        .today(TODAY)
        .labels(local_digit_labels(0x0660))
        .day_text(|d| local_digits(i32::from(d.day()), 0x0660))
        .pad(12.0)
        .build(k);

    let hide_nav = DatePicker::new("dp-hide-nav", &page.hide_nav, |s: &mut crate::State| &mut state(s).hide_nav)
        .today(TODAY)
        .hide_navigation(true)
        .pad(12.0)
        .build(k);

    let disable_nav = DatePicker::new("dp-disable-nav", &page.disable_nav, |s: &mut crate::State| {
        &mut state(s).disable_nav
    })
    .today(TODAY)
    .disable_navigation(true)
    .pad(12.0)
    .build(k);

    let disable_nav_dropdown = DatePicker::new("dp-disable-nav-dropdown", &page.disable_nav_dropdown, |s: &mut crate::State| {
        &mut state(s).disable_nav_dropdown
    })
    .today(TODAY)
    .caption_layout(CaptionLayout::Dropdown)
    .start_month(day(2020, 1, 1))
    .end_month(day(2030, 12, 1))
    .disable_navigation(true)
    .pad(12.0)
    .build(k);

    let reverse_years = DatePicker::new("dp-reverse-years", &page.reverse_years, |s: &mut crate::State| {
        &mut state(s).reverse_years
    })
    .today(TODAY)
    .caption_layout(CaptionLayout::Dropdown)
    .start_month(day(2020, 1, 1))
    .end_month(day(2030, 12, 1))
    .reverse_years(true)
    .pad(12.0)
    .build(k);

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
