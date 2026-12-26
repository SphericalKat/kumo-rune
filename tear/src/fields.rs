use std::cell::Cell;

use kumo_rune::{
    DatePicker, DatePickerState, DateValue, Input, PageState, Pagination, RadioGroup, Slider, Tabs, TagInput,
    TagInputState, Theme,
};
use rune::{Cx, El, TextEdit, col, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

const PAGES: usize = 12;

pub struct State {
    tags: TagInputState,
    page: PageState,
    ui: kumo_rune::Ui,
    told: usize,
    page_before: Cell<usize>,
    other: TextEdit,
    range: (f32, f32),
    date: DatePickerState,
    tab: usize,
    radio: Option<usize>,
}

fn day(d: u8) -> DateValue {
    DateValue::new(2026, 12, d).unwrap()
}

fn init() -> State {
    State {
        tags: TagInputState::new(["a"]),
        page: PageState::new(1),
        ui: kumo_rune::Ui::new(|s: &mut State| &mut s.ui),
        told: 1,
        page_before: Cell::new(1),
        other: TextEdit::default(),
        range: (20.0, 60.0),
        date: DatePickerState::with_focus(None, day(15)),
        tab: 0,
        radio: Some(0),
    }
}

fn typing(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let tags = TagInput::new("tags", &s.tags, |s: &mut State| &mut s.tags).label("New tag").width(280.0).build(k);
    let page = Pagination::new("pages", &s.page, PAGES, |s: &mut State| &mut s.page)
        .on_change(|s: &mut State, page| s.told = page)
        .build(k);
    let other = Input::new(&s.other).label("Other").on_edit(|s: &mut State| &mut s.other).build(k);
    let page = col()
        .w_full()
        .h_full()
        .padding(40.0)
        .gap(40.0)
        .items_start()
        .child(tags)
        .child(page)
        .child(row().w(200.0).child(other));
    kumo_rune::root(page, Vec::new())
}

fn check_typing(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let tags = &s.tags.tags;
    let twice = tags.iter().enumerate().any(|(i, t)| tags[..i].contains(t));
    rule("tags-are-unique", !twice, || format!("{tags:?}"))?;
    rule("tags-have-no-comma", !tags.iter().any(|t| t.contains(',') || t.trim() != t || t.is_empty()), || {
        format!("{tags:?}")
    })?;
    let draft = &s.tags.edit.text;
    rule("draft-becomes-a-tag-when-focus-leaves", app.is_focused("tags-field") || draft.is_empty(), || {
        format!("{draft:?} stays as plain text")
    })?;
    let page = s.page.page();
    rule("page-in-range", (1..=PAGES).contains(&page), || format!("page {page} of {PAGES}"))?;
    rule("page-change-is-reported", s.told == page, || format!("shows {page}, the app was told {}", s.told))?;
    let text = app.at("Page number").and_then(|e| e.text).unwrap_or_default();
    rule("page-field-shows-page", app.is_focused("Page number") || text == page.to_string(), || {
        format!("the field shows {text:?} on page {page}")
    })?;
    if app.hit && matches!(act.clicked(), Some("Next page" | "First page" | "Last page")) {
        let want = match act.clicked() {
            Some("First page") => 1,
            Some("Last page") => PAGES,
            _ => (s.page_before.get() + 1).min(PAGES),
        };
        rule("page-button-goes-there", page == want, || format!("on page {page}, want {want}"))?;
    }
    Ok(())
}

pub fn typing_model() -> Model<State> {
    Model {
        id: "typing-fields",
        steps: 10,
        init,
        view: typing,
        poll: None,
        key_capture: None,
        keep: None,
        note: |s| s.page_before.set(s.page.page()),
        drags: &[],
        spots: &["tags-field", "Remove a", "Page number", "Next page", "First page", "Last page", "Other"],
        keys: &["Tab", "Enter", "Backspace"],
        texts: &["a", "b", "3", "0", ",", " "],
        pastes: &["b, c,b"],
        waits: &[],
        wheels: &[],
        check: check_typing,
    }
}

fn picking(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let slider = Slider::range("range", "Range", s.range.0, s.range.1)
        .step(20.0)
        .on_range_change(|s: &mut State, low, high| s.range = (low, high))
        .build(k);
    let date =
        DatePicker::new("date", &s.date, |s: &mut State| &mut s.date).today(day(25)).between(day(10), day(20)).build(k);
    let tabs = Tabs::new(&s.ui, "tabs", "Tabs", s.tab)
        .tab("Home")
        .tab("Off")
        .disabled()
        .tab("Last")
        .on_change(|s: &mut State, i| s.tab = i)
        .build(k);
    let radio = RadioGroup::new("radio", "Pick", s.radio)
        .option("Red")
        .option("Green")
        .disabled()
        .option("Blue")
        .on_change(|s: &mut State, i| s.radio = Some(i))
        .build(k);
    let left = col().gap(40.0).items_start().child(slider).child(tabs).child(radio);
    kumo_rune::root(row().w_full().h_full().padding(40.0).gap(40.0).items_start().child(left).child(date), Vec::new())
}

fn check_picking(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let (low, high) = s.range;
    rule("range-is-ordered", 0.0 <= low && low <= high && high <= 100.0, || format!("{low} to {high}"))?;
    rule("range-is-on-steps", low % 20.0 == 0.0 && high % 20.0 == 0.0, || format!("{low} to {high}"))?;
    rule("disabled-tab-stays-off", s.tab != 1, || "the disabled tab is selected".into())?;
    rule("disabled-option-stays-off", s.radio != Some(1), || "the disabled option is selected".into())?;
    rule("date-in-limits", s.date.selected().is_none_or(|d| d >= day(10) && d <= day(20)), || {
        format!("{:?}", s.date.selected())
    })?;
    if let (true, Some(spot)) = (app.hit, act.clicked()) {
        let want = [("Home", 0), ("Last", 2)].into_iter().find(|t| t.0 == spot);
        rule("tab-click-selects", want.is_none_or(|t| t.1 == s.tab), || format!("clicked {spot}, tab is {}", s.tab))?;
        let want = [("Red", 0), ("Blue", 2)].into_iter().find(|t| t.0 == spot);
        rule("radio-click-selects", want.is_none_or(|t| Some(t.1) == s.radio), || {
            format!("clicked {spot}, got {:?}", s.radio)
        })?;
    }
    Ok(())
}

pub fn picking_model() -> Model<State> {
    Model {
        id: "picking",
        steps: 12,
        init,
        view: picking,
        poll: None,
        key_capture: None,
        keep: None,
        note: |_| {},
        drags: &[],
        spots: &["Minimum", "Maximum", "Home", "Off", "Last", "Red", "Green", "Blue", "Next month", "Previous month"],
        keys: &["Tab", "BackTab", "Enter", "Space", "Left", "Right", "Up", "Down", "Home", "End"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check: check_picking,
    }
}
