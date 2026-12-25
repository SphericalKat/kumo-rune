use std::cell::{Cell, RefCell};

use kumo_rune::{TagInput, TagInputState, Theme};
use rune::{Cx, El, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

const MAX: usize = 3;

pub struct State {
    tags: TagInputState,
    seen: RefCell<Vec<String>>,
    seen_len: Cell<usize>,
}

fn init() -> State {
    State { tags: TagInputState::new(["a"]), seen: RefCell::new(vec!["a".into()]), seen_len: Cell::new(1) }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let field = TagInput::new("tags", &s.tags, |s: &mut State| &mut s.tags)
        .label("Labels")
        .width(300.0)
        .max_values(MAX)
        .validate_value(|value, _| value != "bad")
        .build(k);
    kumo_rune::root(col().w_full().h_full().padding(40.0).items_start().child(field), Vec::new())
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let before = s.seen.borrow().clone();
    let before_len = s.seen_len.replace(s.tags.tags.len());
    let tags = &s.tags.tags;
    let twice = tags.iter().enumerate().any(|(i, t)| tags[..i].contains(t));
    rule("tags-are-unique", !twice, || format!("{tags:?}"))?;
    rule(
        "tags-have-no-comma-or-spaces",
        !tags.iter().any(|t| t.contains(',') || t.trim() != t || t.is_empty()),
        || format!("{tags:?}"),
    )?;
    rule("tags-follow-the-limit", tags.len() <= MAX, || format!("{} tags, limit {MAX}", tags.len()))?;
    rule("invalid-tags-are-rejected", !tags.iter().any(|t| t == "bad"), || format!("{tags:?}"))?;
    if matches!(act, Act::Key(k) if k == "Backspace") && app.had_focus("tags-field") {
        let was = app.had_element("tags-field").and_then(|e| e.text).unwrap_or_default();
        if was.is_empty() && !before.is_empty() {
            rule("backspace-in-an-empty-field-removes-the-last-tag", s.tags.tags.len() == before.len() - 1, || {
                format!("before {before:?}, after {:?}", s.tags.tags)
            })?;
            rule("backspace-removes-from-the-end", s.tags.tags == before[..before.len() - 1], || {
                format!("before {before:?}, after {:?}", s.tags.tags)
            })?;
        }
    }
    if matches!(act, Act::Key(k) if k == "Enter" || k == "Tab") && app.had_focus("tags-field") {
        let was = app.had_element("tags-field").and_then(|e| e.text).unwrap_or_default();
        if !was.is_empty() {
            let entries: Vec<&str> = was.split([',', '\n']).map(str::trim).filter(|t| !t.is_empty()).collect();
            if entries.is_empty() {
                rule("enter-on-no-entries-changes-nothing", s.tags.tags == before, || {
                    format!("draft {was:?}, before {before:?}, after {:?}", s.tags.tags)
                })?;
            } else if entries.len() == 1 {
                let entry = entries[0];
                let valid = entry != "bad" && !before.contains(&entry.to_owned()) && before.len() < MAX;
                if valid {
                    rule(
                        "enter-or-tab-adds-the-draft",
                        s.tags.tags.len() == before.len() + 1 && s.tags.tags.contains(&entry.to_owned()),
                        || format!("draft {was:?}, before {before:?}, after {:?}", s.tags.tags),
                    )?;
                } else {
                    rule("enter-or-tab-keeps-an-uncommittable-draft", s.tags.tags == before, || {
                        format!("draft {was:?}, before {before:?}, after {:?}", s.tags.tags)
                    })?;
                }
            }
        }
    }
    if app.hit
        && matches!(act, Act::Click(_) | Act::SlowClick(_))
        && let Some(spot) = act.clicked()
        && let Some(tag) = spot.strip_prefix("Remove ")
    {
        let mut want = before.clone();
        if let Some(at) = want.iter().position(|t| t == tag) {
            want.remove(at);
        }
        rule("remove-button-removes-that-tag", s.tags.tags == want, || {
            format!("clicked {spot}, before {before:?}, after {:?}, want {want:?}", s.tags.tags)
        })?;
        rule("remove-button-keeps-the-other-tags", s.tags.tags.len() == before_len.saturating_sub(1), || {
            format!("before {before:?}, after {:?}", s.tags.tags)
        })?;
    }
    *s.seen.borrow_mut() = s.tags.tags.clone();
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "tag-input",
        steps: 14,
        init,
        view,
        poll: None,
        note: |_| {},
        drags: &[],
        spots: &["tags-field", "Remove a", "Remove b", "Remove c", "Remove d", "Remove e", "Remove f"],
        keys: &["Tab", "BackTab", "Enter", "Backspace"],
        texts: &["a", "b", "c", "d", "e", "f", ",", " "],
        pastes: &["d, e,d", "bad, f", "a,b,c,d"],
        waits: &[],
        wheels: &[],
        check,
    }
}
