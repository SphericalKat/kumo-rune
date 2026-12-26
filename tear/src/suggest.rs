use std::cell::Cell;

use kumo_rune::{Autocomplete, Button, Combobox, CommandPalette, SuggestState, Theme, root};
use rune::{Cx, El, col, el};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

#[derive(Default)]
pub struct State {
    fruit: SuggestState,
    issue: SuggestState,
    chosen: Option<String>,
    palette: SuggestState,
    ran: u32,
    highlight: Option<usize>,
    seen_ran: Cell<u32>,
    seen_highlight: Cell<Option<usize>>,
    seen_open: Cell<bool>,
}

const ISSUES: [(&str, &str); 3] = [("1", "bug"), ("2", "docs"), ("3", "help")];

fn fields(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    let fruit = Autocomplete::new("fruit", "Fruit", &s.fruit, |s: &mut State| &mut s.fruit)
        .options(["Apple", "Banana", "Bilberry"])
        .build(k, &mut layer);
    let issue = ISSUES
        .iter()
        .fold(Combobox::new("issue", "Issue", &s.issue, |s: &mut State| &mut s.issue), |c, (id, l)| c.option(*id, *l))
        .current(s.chosen.as_deref())
        .on_change(|s: &mut State, id| s.chosen = id.map(str::to_owned))
        .build(k, &mut layer);
    let page = col().w_full().h_full().padding(40.0).gap(200.0);
    root(page.child(el().w(240.0).child(fruit)).child(el().w(240.0).child(issue)), layer)
}

fn check_fields(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    for (key, state) in [("fruit", &s.fruit), ("issue", &s.issue)] {
        let (list, focused) = (app.at(&format!("{key}-list")), app.is_focused(&format!("{key}-field")));
        rule("list-needs-open", !list.is_some() || state.is_open(), || {
            format!("{key}: list is on screen while closed")
        })?;
        let query = state.edit.text.trim().to_lowercase();
        let matches = key != "fruit" || ["apple", "banana", "bilberry"].iter().any(|o| o.contains(&query));
        rule("open-shows-list-when-it-has-rows", !state.is_open() || list.is_some() || !matches, || {
            format!("{key}: open with no list on screen for {query:?}")
        })?;
        rule("closes-when-focus-leaves", focused || !state.is_open(), || format!("{key} is open without focus"))?;
    }
    let label = ISSUES.iter().find(|(id, _)| Some(*id) == s.chosen.as_deref()).map_or("", |(_, label)| *label);
    let text = &s.issue.edit.text;
    rule("text-shows-choice", app.is_focused("issue-field") || text == label, || {
        format!("the field shows {text:?}, the chosen option is {label:?}")
    })?;
    rule("empty-text-means-no-choice", !text.is_empty() || s.chosen.is_none(), || format!("still chosen: {label:?}"))?;
    if matches!(act, Act::Key(k) if k == "Down") && app.is_focused("issue-field") {
        rule("down-opens", s.issue.is_open(), || "Down did not open the list".into())?;
    }
    Ok(())
}

pub fn fields_model() -> Model<State> {
    Model {
        id: "suggest-fields",
        steps: 10,
        init: State::default,
        view: fields,
        poll: None,
        key_capture: None,
        keep: None,
        note: |_| {},
        drags: &[],
        spots: &["fruit-field", "issue-field", "Show options", "Clear selection", "Apple", "Banana", "bug", "docs"],
        keys: &["Tab", "Enter", "Escape", "Up", "Down", "Backspace"],
        texts: &["b", "z"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check: check_fields,
    }
}

fn palette(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let mut layer = Vec::new();
    CommandPalette::new("cmd", &s.palette, |s: &mut State| &mut s.palette)
        .group("Commands")
        .item(None, "Build", |s: &mut State| {
            s.ran += 1;
            s.palette.close();
        })
        .item(None, "Archive", |s: &mut State| {
            s.ran += 1;
            s.palette.close();
        })
        .item_disabled()
        .item(None, "Deploy", |s: &mut State| {
            s.ran += 1;
            s.palette.close();
        })
        .group("Pages")
        .item(None, "Home", |s: &mut State| {
            s.ran += 1;
            s.palette.close();
        })
        .on_highlight(|s: &mut State, at| s.highlight = at)
        .filter(|label, query| label.to_lowercase().contains(&query.to_lowercase()))
        .build(k, &mut layer);
    let open = Button::new("Open")
        .on_press(|s: &mut State| {
            s.palette.open();
            s.highlight = None;
        })
        .build(k);
    root(col().w_full().h_full().padding(40.0).items_start().child(open), layer)
}

fn note_palette(s: &State) {
    s.seen_ran.set(s.ran);
    s.seen_highlight.set(s.highlight);
    s.seen_open.set(s.palette.is_open());
}

fn check_palette(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let before_ran = s.seen_ran.get();
    let before_hl = s.seen_highlight.get();
    let open = s.palette.is_open();
    let before_open = s.seen_open.get();
    let (rows, focus) = (app.count("option"), app.focus());
    let query = s.palette.edit.text.trim().to_string();
    let focus_name = focus.as_ref().and_then(|e| e.accessible_name.clone().or(e.label.clone()));
    if open {
        rule("palette-has-focus", focus.as_ref().is_some_and(|e| e.path.contains("cmd")), || {
            format!("focus is on {:?}", focus.as_ref().map(|e| &e.path))
        })?;
        rule("highlight-never-rests-on-a-disabled-command", s.highlight != Some(1), || {
            format!("highlight is {:?}", s.highlight)
        })?;
        if query.is_empty() {
            rule("empty-palette-shows-every-command", rows == 4, || format!("{rows} rows"))?;
        }
        if query == "z" {
            rule("unmatched-query-shows-no-rows", rows == 0, || format!("{rows} rows"))?;
            rule("unmatched-query-has-no-highlight", s.highlight.is_none(), || {
                format!("highlight is {:?}", s.highlight)
            })?;
        }
        if matches!(act, Act::Key(k) if k == "Down" || k == "Up") && app.had_focus("cmd-field") && query.is_empty() {
            rule("arrows-move-between-enabled-commands", s.highlight.is_some() && s.highlight != before_hl, || {
                format!("highlight went {before_hl:?} to {:?}", s.highlight)
            })?;
        }
        if matches!(act, Act::Key(k) if k == "Enter") && app.had_focus("cmd-field") && rows > 0 {
            rule("enter-runs-a-shown-command", s.ran == before_ran + 1 && !open, || {
                format!("ran went {before_ran} to {}, open is {open}", s.ran)
            })?;
        }
        if matches!(act, Act::Key(k) if k == "Enter") && app.had_focus("cmd-field") && rows == 0 {
            rule("enter-with-no-rows-does-nothing", s.ran == before_ran && open, || {
                format!("ran went {before_ran} to {}", s.ran)
            })?;
        }
    } else {
        rule("palette-closed-leaves-no-rows", rows == 0, || format!("{rows} rows stay"))?;
        rule("palette-returns-focus", s.ran == 0 && s.highlight.is_none() || focus.is_some(), || {
            "nothing has focus after a command".into()
        })?;
    }
    if before_open
        && matches!(act, Act::Click(_) | Act::SlowClick(_))
        && let Some(spot) = act.clicked()
    {
        match spot {
            "Archive" => rule("clicking-a-disabled-command-does-nothing", s.ran == before_ran && open, || {
                format!("ran went {before_ran} to {}, open is {open}", s.ran)
            })?,
            "Build" | "Deploy" | "Home" if app.hit => {
                rule("clicking-a-command-runs-it-and-closes", s.ran == before_ran + 1 && !open, || {
                    format!("clicked {spot}, ran went {before_ran} to {}, open is {open}", s.ran)
                })?;
            }
            _ => {}
        }
    }
    if matches!(act, Act::Key(k) if k == "Escape") && before_open {
        rule("escape-closes-the-palette", !open, || "the palette stays open".into())?;
        if !open {
            rule("escape-returns-focus-to-the-opener", focus_name.as_deref() == Some("Open"), || {
                format!("focus went to {focus_name:?}")
            })?;
        }
    }
    Ok(())
}
pub fn palette_model() -> Model<State> {
    Model {
        id: "command-palette",
        steps: 10,
        init: State::default,
        view: palette,
        poll: None,
        key_capture: None,
        keep: None,
        note: note_palette,
        drags: &[],
        spots: &["Open", "Build", "Archive", "Deploy", "Home"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Up", "Down", "Backspace"],
        texts: &["o", "z"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check: check_palette,
    }
}
