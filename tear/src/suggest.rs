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
}

const ISSUES: [(&str, &str); 3] = [("1", "bug"), ("2", "docs"), ("3", "help")];

fn fields(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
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
        rule("open-shows-list-when-it-has-rows", !state.is_open() || list.is_some() || key == "fruit", || {
            format!("{key}: open with no list on screen")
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
        spots: &["fruit-field", "issue-field", "Show options", "Clear selection", "Apple", "Banana", "bug", "docs"],
        keys: &["Tab", "Enter", "Escape", "Up", "Down", "Backspace"],
        texts: &["b", "z"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check: check_fields,
    }
}

fn palette(s: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let mut layer = Vec::new();
    CommandPalette::new("cmd", &s.palette, |s: &mut State| &mut s.palette)
        .group("Commands")
        .item(None, "Build", |s: &mut State| {
            s.ran += 1;
            s.palette.close();
        })
        .item(None, "Deploy", |s: &mut State| {
            s.ran += 1;
            s.palette.close();
        })
        .group("Pages")
        .item(None, "Home", |s: &mut State| {
            s.ran += 1;
            s.palette.close();
        })
        .build(k, &mut layer);
    let open = Button::new("Open").on_press(|s: &mut State| s.palette.open()).build(k);
    root(col().w_full().h_full().padding(40.0).items_start().child(open), layer)
}

fn check_palette(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let (rows, focus) = (app.count("option"), app.focus());
    if s.palette.is_open() {
        rule("palette-has-focus", focus.as_ref().is_some_and(|e| e.path.contains("cmd")), || {
            format!("focus is on {:?}", focus.as_ref().map(|e| &e.path))
        })?;
        let entered = matches!(act, Act::Key(k) if k == "Enter") && app.had_focus("cmd-field");
        rule("enter-runs-a-shown-command", !entered || rows == 0, || format!("{rows} rows, still open"))?;
    } else {
        rule("palette-closed-leaves-no-rows", rows == 0, || format!("{rows} rows stay"))?;
        rule("palette-returns-focus", s.ran == 0 || focus.is_some(), || "nothing has focus after a command".into())?;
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
        spots: &["Open", "Build", "Home"],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Up", "Down", "Backspace"],
        texts: &["o", "z"],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check: check_palette,
    }
}
