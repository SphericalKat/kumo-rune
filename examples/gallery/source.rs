//! The code under each demo. It is cut out of the page's own source, so it is the code that runs.
//!
//! In a page, `// code: Basic` starts a part and `// end` stops it. `// code: Basic | Sizes` gives a part to two demos.
//! Parts with the same name are joined, in the order of the file.
//! `// code: Basic #2` is for the second demo with the title "Basic".
//!
//! The rest comes by itself: the imports, the fields of `State` with their first values, and the functions, types and
//! data of the page that the code names. A reader can paste it into a `view` function that has `s`, `k` and `layer`.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use crate::pages;

/// The code of one demo, in up to three blocks.
pub type Snippet = Vec<String>;
type Snippets = HashMap<&'static str, Snippet>;

/// More lines than this show in more than one block.
const LONG: usize = 70;

/// The fields that the gallery's own `State` gives to every page, with their first values.
const GALLERY_FIELDS: [(&str, &str, &str); 7] = [
    ("ui", "Ui", "Ui::new(|s: &mut State| &mut s.ui)"),
    ("window", "Cell<(f32, f32)>", "Cell::new((1280.0, 800.0)), set it to cx.window_size()"),
    ("today", "DateValue", "DateValue::new(2026, 12, 23).unwrap()"),
    ("reduced_motion", "Cell<bool>", "Cell::new(false), set it to cx.is_reduced_motion()"),
    ("scale", "f32", "2.0, set it to tx.scale()"),
    ("dark", "Option<bool>", "None"),
    ("family", "ThemeFamily", "ThemeFamily::Kumo"),
];
/// Where the types of those fields come from.
const GALLERY_IMPORTS: &str = "use std::cell::Cell;\nuse kumo_rune::{DateValue, ThemeFamily, Ui};\n";

const MAX_CACHED_PAGES: usize = 8;

thread_local! {
    static PAGES: RefCell<VecDeque<(&'static str, Rc<Snippets>)>> = RefCell::default();
}

/// The code of every demo on the page `slug`, by the demo's title.
pub fn of(slug: &str) -> Rc<Snippets> {
    let Some((_, slug, _)) = pages::PAGES.iter().find(|page| page.1 == slug) else { return Rc::default() };
    PAGES.with_borrow_mut(|all| {
        if let Some(pos) = all.iter().position(|(k, _)| *k == *slug) {
            let entry = all.remove(pos).unwrap();
            let rc = Rc::clone(&entry.1);
            all.push_back(entry);
            return rc;
        }
        let rc = Rc::new(cut(slug, pages::source(slug)));
        if all.len() >= MAX_CACHED_PAGES {
            all.pop_front();
        }
        all.push_back((slug, Rc::clone(&rc)));
        rc
    })
}

/// The names that the parts use for a page's demos: the titles, with a number after one that comes again.
pub fn names(titles: impl IntoIterator<Item = &'static str>) -> Vec<String> {
    let mut seen: HashMap<&str, usize> = HashMap::new();
    let number = |title| {
        let count = seen.entry(title).or_default();
        *count += 1;
        if *count == 1 { title.to_owned() } else { format!("{title} #{count}") }
    };
    titles.into_iter().map(number).collect()
}

/// Stops when a demo has no code, or when code has no demo. `GALLERY_CHECK=1` prints the result and leaves,
/// `GALLERY_CHECK=all` prints every snippet too.
#[cfg(any(debug_assertions, test))]
pub fn check(s: &crate::State) {
    let asked = std::env::var("GALLERY_CHECK").ok();
    let (mut shown, mut wrong) = (0, Vec::new());
    for (_, slug, _) in pages::PAGES {
        let demos = pages::demos(slug, s, kumo_rune::Theme::light(), &mut Vec::new());
        let names = names(demos.iter().map(|demo| demo.0));
        let code = of(slug);
        shown += names.iter().filter(|name| code.contains_key(name.as_str())).count();
        wrong.extend(
            names.iter().filter(|n| !code.contains_key(n.as_str())).map(|n| format!("{slug}: no code for \"{n}\"")),
        );
        wrong.extend(
            code.keys().filter(|n| !names.iter().any(|m| m == *n)).map(|n| format!("{slug}: no demo for \"{n}\"")),
        );
        if asked.as_deref() == Some("all") {
            for name in &names {
                let blocks = code.get(name.as_str()).map(|blocks| blocks.join("\n\n--- more\n")).unwrap_or_default();
                println!("--- {slug} / {name}\n{blocks}\n");
            }
        }
    }
    if !cfg!(test) && asked.is_some() {
        println!("--- result\n{shown} demos with code\n{}", wrong.join("\n"));
        std::process::exit(!wrong.is_empty() as i32);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A field of the page's `State`: its name, its line and its first value.
struct Field {
    name: &'static str,
    line: String,
    first: String,
}

/// A function, a type or data of a page. A type's `impl` blocks have the name of the type.
struct Item {
    name: &'static str,
    text: String,
}

/// The parts of one demo.
#[derive(Default)]
struct Parts {
    demo: Vec<String>,
    items: Vec<String>,
    fields: Vec<&'static str>,
}

fn cut(slug: &str, source: &'static str) -> Snippets {
    let own = format!("s.pages.{}", slug.replace('-', "_"));
    // A page keeps its state inside the gallery's. A reader has one `State`.
    let plain = |text: &str| {
        // Inside a function that gets `s: &mut State`, the page's part of it is `s` itself.
        let mut text = text.to_owned();
        // rustfmt breaks a long path into lines.
        while let Some(at) = text.find(".pages\n") {
            let start = text[..at].trim_end().len();
            let rest = text[at + ".pages".len()..].trim_start().to_owned();
            text = format!("{}.pages{rest}", &text[..start]);
        }
        let text = text.replace(&format!("&mut {own}\n"), "s\n").replace(&format!("&mut {own};"), "s;");
        let text = text.replace(&format!("&{own};"), "s;").replace(&format!("&{own},"), "s,");
        let text = text.replace(&format!("&{own})"), "s)").replace(&own, "s").replace("super::", "");
        let text =
            text.replace("crate::State", "State").replace("crate::today()", "DateValue::new(2026, 12, 23).unwrap()");
        text.replace("pub(crate) ", "").replace("pub ", "")
    };
    let fields = fields(source, &plain);
    let items: Vec<Item> = items(source, &plain).into_iter().chain(items(pages::SHARED, &plain)).collect();
    let imports: Vec<_> = [source, pages::SHARED, GALLERY_IMPORTS].into_iter().flat_map(imports).collect();
    parts(slug, source, &plain)
        .into_iter()
        .map(|(name, parts)| (name, snippet(&parts, &fields, &items, &imports)))
        .collect()
}

/// The marked parts of a page, by the demo's name.
fn parts(slug: &str, source: &'static str, plain: &impl Fn(&str) -> String) -> HashMap<&'static str, Parts> {
    let mut parts: HashMap<&'static str, Parts> = HashMap::new();
    let mut open: Option<(&'static str, Vec<&'static str>)> = None;
    let mut in_state = false;
    for line in source.lines() {
        let words = line.trim();
        if let Some(names) = words.strip_prefix("// code: ") {
            assert!(open.is_none(), "{slug}: \"{names}\" starts before the last part ends");
            open = Some((names, Vec::new()));
        } else if words == "// end" {
            let Some((names, lines)) = open.take() else { panic!("{slug}: an end without a start") };
            let text = plain(&unindent(&lines));
            let top = lines.iter().any(|line| line.starts_with(|c: char| c.is_alphabetic() || c == '#'));
            for name in names.split(" | ") {
                let parts = parts.entry(name).or_default();
                match () {
                    _ if in_state => parts.fields.extend(lines.iter().filter_map(|line| field_name(line))),
                    _ if top => parts.items.push(text.clone()),
                    _ => parts.demo.push(text.clone()),
                }
            }
        } else if let Some((_, lines)) = &mut open {
            lines.push(line);
        } else if line == "pub struct State {" {
            in_state = true;
        } else if line == "}" {
            in_state = false;
        }
    }
    assert!(open.is_none(), "{slug}: a part without an end");
    for (name, parts) in &parts {
        let empty = parts.demo.iter().chain(&parts.items).all(|text| blank(text).trim().is_empty());
        assert!(!empty, "{slug}: \"{name}\" shows no code of the demo");
    }
    parts
}

/// Puts a demo's code together with everything it names.
fn snippet(parts: &Parts, fields: &[Field], items: &[Item], imports: &[(&str, Vec<&str>)]) -> Snippet {
    // The gallery has `layer: &mut Vec<El>`, and a reader's `view` has the list itself.
    let demo = parts.demo.join("\n\n");
    let demo = demo
        .replace(", layer)", ", &mut layer)")
        .replace("(layer", "(&mut layer")
        .replace(" layer,\n", " &mut layer,\n");
    let demo = demo.replace(", layer,", ", &mut layer,").replace("&mut *layer", "&mut layer");
    let mut helpers = parts.items.clone();
    let mut state: Vec<String> = Vec::new();
    let mut used: Vec<&str> = parts.fields.clone();
    // Data can name more data, so this goes on until nothing is new.
    loop {
        let firsts: Vec<&str> = state.iter().filter_map(|line| first(line)).collect();
        let texts = [&demo, &helpers.join("\n"), &state.join("\n"), &firsts.join("\n")];
        let all = blank(&texts.map(|text| text.as_str()).join("\n"));
        let is_used = |name: &str| ["s", "p", "state", "page"].iter().any(|s| finds(&all, &format!("{s}.{name}")));
        used.extend(fields.iter().map(|field| field.name).filter(|name| is_used(name)));
        let own = fields.iter().filter(|field| used.contains(&field.name));
        let own: Vec<String> = own.map(|field| format!("{}, // starts as {}", field.line, field.first)).collect();
        let gallery = GALLERY_FIELDS.iter().filter(|(name, ..)| fields.iter().all(|field| field.name != *name));
        let gallery = gallery.filter(|(name, ..)| is_used(name));
        let next: Vec<String> =
            gallery.map(|(name, kind, first)| format!("{name}: {kind}, // starts as {first}")).chain(own).collect();
        let new: Vec<String> = items
            .iter()
            .filter(|item| finds(&all, item.name) && !helpers.iter().any(|helper| helper.contains(&item.text)))
            .map(|item| item.text.clone())
            .collect();
        if new.is_empty() && next == state {
            break;
        }
        state = next;
        helpers.extend(new);
    }
    let state = match state[..] {
        [] => None,
        _ => Some(format!("struct State {{\n    {}\n}}", state.join("\n    "))),
    };
    let more = helpers.join("\n\n");
    let main = state.iter().chain([&demo]).cloned().collect::<Vec<_>>().join("\n\n");
    let used = blank(&format!("{main}\n{more}"));
    // The first values are comments, and they need their names too.
    let firsts: String = main.lines().filter_map(first).collect::<Vec<_>>().join("\n");
    let used = format!("{used}\n{}", blank(&firsts));
    let mut merged: Vec<(&str, Vec<&str>)> = Vec::new();
    for (path, names) in imports {
        let at = merged.iter().position(|(known, _)| known == path).unwrap_or_else(|| {
            merged.push((path, Vec::new()));
            merged.len() - 1
        });
        for name in names {
            if !merged[at].1.contains(name) {
                merged[at].1.push(name);
            }
        }
    }
    let uses: String = merged.iter().filter_map(|(path, names)| import(path, names, &used)).collect();
    let top = [uses.trim_end().to_owned(), state.unwrap_or_default()];
    let top = top.into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>().join("\n\n");
    // Short code stays together. Long code is one block for the demo and one for its helpers, and a long demo
    // has its `State` in a block of its own.
    let lines = |texts: &[&String]| texts.iter().map(|text| text.lines().count()).sum::<usize>();
    let blocks = match () {
        _ if lines(&[&top, &demo, &more]) <= LONG => vec![vec![top, demo, more]],
        _ if lines(&[&top, &demo]) <= LONG => vec![vec![top, demo], vec![more]],
        _ => vec![vec![top], vec![demo], vec![more]],
    };
    let join = |texts: Vec<String>| texts.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n\n");
    blocks.into_iter().map(join).filter(|text| !text.is_empty()).collect()
}

/// The first value that a line of the shown `State` names.
fn first(line: &str) -> Option<&str> {
    line.split_once("// starts as ").map(|(_, value)| value.split(", set it to").next().unwrap_or(value))
}

fn field_name(line: &'static str) -> Option<&'static str> {
    let line = line.trim().trim_start_matches("pub(crate) ").trim_start_matches("pub ");
    let (name, _) = line.split_once(": ")?;
    name.chars().all(|c| c.is_alphanumeric() || c == '_').then_some(name)
}

/// The fields of the page's `State`, with their values in `impl Default`.
fn fields(source: &'static str, plain: &impl Fn(&str) -> String) -> Vec<Field> {
    let Some((_, body)) = source.split_once("pub struct State {\n") else { return Vec::new() };
    let body = body.split("\n}").next().unwrap_or_default();
    let default = source.split_once("impl Default for State {").map_or("", |parts| parts.1);
    let default = default.split("\n}").next().unwrap_or_default();
    let code = blank(default);
    let start = |name: &str| {
        let label = format!("            {name}: ");
        let at = code.find(&label)? + label.len();
        let mut depth = 0;
        let end = code[at..].find(|c| {
            depth += matches!(c, '(' | '[' | '{') as i32 - matches!(c, ')' | ']' | '}') as i32;
            depth < 0 || (c == ',' && depth == 0)
        })?;
        Some(default[at..at + end].split_whitespace().collect::<Vec<_>>().join(" "))
    };
    body.lines()
        .filter_map(|line| Some((field_name(line)?, line)))
        .map(|(name, line)| Field {
            name,
            line: plain(line.trim().trim_end_matches(',')),
            first: plain(&start(name).unwrap_or_else(|| "Default::default()".to_owned())),
        })
        .collect()
}

/// The functions, types and data at the top level of a source file.
fn items(source: &'static str, plain: &impl Fn(&str) -> String) -> Vec<Item> {
    const KINDS: [&str; 8] = ["fn ", "const fn ", "const ", "static ", "struct ", "enum ", "type ", "impl "];
    const OWN: [&str; 7] = ["State", "Demos", "demos", "poll", "PAGES", "SHARED", "States"];
    let mut items = Vec::new();
    let mut lines = source.lines().peekable();
    let mut above: Vec<&str> = Vec::new();
    while let Some(line) = lines.next() {
        let code = line.trim_start_matches("pub(crate) ").trim_start_matches("pub ");
        let Some(kind) = KINDS.iter().find(|kind| code.starts_with(**kind)) else {
            // Attributes and doc comments belong to the item under them.
            if line.starts_with("#[") || line.starts_with("///") {
                above.push(line)
            } else {
                above.clear()
            }
            continue;
        };
        let mut rest = &code[kind.len()..];
        if *kind == "impl " {
            rest = rest.trim_start_matches(|c| c != ' ').trim_start().strip_prefix("for ").unwrap_or(rest);
        }
        let name = rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or_default();
        let mut text = std::mem::take(&mut above);
        text.push(line);
        while !is_whole(&text.join("\n")) {
            let Some(next) = lines.next() else { break };
            text.push(next);
        }
        if !OWN.contains(&name) {
            let text: Vec<&str> = text.into_iter().filter(|line| !is_marker(line)).collect();
            items.push(Item { name, text: plain(&text.join("\n")) });
        }
    }
    items
}

fn is_marker(line: &str) -> bool {
    line.trim() == "// end" || line.trim().starts_with("// code: ")
}

/// Whether the text is a whole item: every bracket is closed, and it ends as an item does.
fn is_whole(text: &str) -> bool {
    let code = blank(text);
    let count = |all: [char; 3]| code.matches(all).count();
    count(['(', '[', '{']) == count([')', ']', '}']) && code.trim_end().ends_with([';', '}'])
}

/// The lines moved left together.
fn unindent(lines: &[&str]) -> String {
    let depth = |line: &&str| line.len() - line.trim_start().len();
    let least = lines.iter().filter(|line| !line.trim().is_empty()).map(depth).min().unwrap_or(0);
    lines.iter().map(|line| line.get(least..).unwrap_or_default()).collect::<Vec<_>>().join("\n")
}

/// The code with spaces for the text of its strings and comments, so that only names are left. The length stays.
fn blank(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(c) = rest.chars().next() {
        let hidden = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if let Some(text) = rest.strip_prefix("r##\"") {
            text.find("\"##").map_or(rest.len(), |end| end + 7)
        } else if let Some(text) = rest.strip_prefix("r#\"") {
            text.find("\"#").map_or(rest.len(), |end| end + 5)
        } else if c == '"' {
            let mut escaped = false;
            let end = rest[1..].find(|c| {
                let end = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                end
            });
            end.map_or(rest.len(), |end| end + 2)
        } else if c == '\'' && rest.chars().nth(2) == Some('\'') {
            rest.char_indices().nth(3).map_or(rest.len(), |(end, _)| end)
        } else {
            0
        };
        if hidden == 0 {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        } else {
            out.extend(rest[..hidden].bytes().map(|b| if matches!(b, b'\n') { '\n' } else { ' ' }));
            rest = &rest[hidden..];
        }
    }
    out
}

/// Whether `code` uses `name`. A method or a path of the same name is something else.
fn finds(code: &str, name: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        let before = &code[..at];
        let after = &code[at + name.len()..];
        let own = !before.ends_with(word)
            && !before.ends_with("::")
            && (!before.ends_with('.') || before.ends_with(".."))
            && !after.starts_with(word);
        // A field or a variable with the name of a function is not a use of it.
        own && !(after.starts_with(": ") && !name.contains('.'))
    })
}

/// The paths a page imports from the libraries, each with its names.
fn imports(source: &'static str) -> Vec<(&'static str, Vec<&'static str>)> {
    let lines = source.split("\nuse ").flat_map(|part| part.strip_prefix("use ").or(Some(part)));
    lines
        .filter(|part| ["kumo_rune::", "rune::", "std::"].iter().any(|library| part.starts_with(library)))
        .filter_map(|part| part.split_once(';').map(|parts| parts.0))
        .filter_map(|item| match item.split_once("::{") {
            Some((path, names)) => {
                let names = names.trim_end_matches('}').split(',').map(str::trim);
                Some((path, names.filter(|name| !name.is_empty()).collect()))
            }
            None => item.rsplit_once("::").map(|(path, name)| (path, vec![name])),
        })
        .collect()
}

/// The `use` line with the names that `code` needs.
fn import(path: &str, names: &[&str], code: &str) -> Option<String> {
    let used = |name: &&&str| finds(code, name.rsplit(' ').next().unwrap_or(name));
    let used: Vec<&str> = names.iter().filter(used).copied().collect();
    let line = match used[..] {
        [] => return None,
        [name] => format!("use {path}::{name};\n"),
        _ => format!("use {path}::{{{}}};\n", used.join(", ")),
    };
    // rustfmt breaks a long line of names the same way.
    if line.len() <= 101 { Some(line) } else { Some(wrap(path, &used)) }
}

fn wrap(path: &str, names: &[&str]) -> String {
    let mut out = format!("use {path}::{{\n   ");
    let mut width = 3;
    for name in names {
        if width + name.len() + 2 > 80 {
            out.push_str("\n   ");
            width = 3;
        }
        out.push_str(&format!(" {name},"));
        width += name.len() + 2;
    }
    out + "\n};\n"
}
