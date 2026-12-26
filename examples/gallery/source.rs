//! The code under each demo. It is cut out of the page's own source, so it is the code that runs.
//!
//! In a page, `// code: Basic` starts a part and `// end` stops it. `// code: Basic | Sizes` gives a part to two demos.
//! Parts with the same name are joined, in the order of the file.
//! `// code: Basic #2` is for the second demo with the title "Basic".

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use kumo_rune::{Code, Token};
use rune::Tx;
use rune_highlights::{Highlighter, Lang};

use crate::pages;

type Snippets = HashMap<&'static str, String>;
type Tokens = Rc<[(Range<usize>, Token)]>;

thread_local! {
    static PAGES: RefCell<HashMap<&'static str, Rc<Snippets>>> = RefCell::default();
    static HIGHLIGHTER: RefCell<Highlighter> = RefCell::new(Highlighter::new());
    static COLORED: RefCell<HashMap<String, Tokens>> = RefCell::default();
    static WAITING: Cell<bool> = const { Cell::new(false) };
}

/// The code of every demo on the page `slug`, by the demo's title.
pub fn of(slug: &str) -> Rc<Snippets> {
    let Some((_, slug, _)) = pages::PAGES.iter().find(|page| page.1 == slug) else { return Rc::default() };
    PAGES.with_borrow_mut(|all| all.entry(slug).or_insert_with(|| Rc::new(cut(slug, pages::source(slug)))).clone())
}

/// A block of Rust code. `CodeLang` has no Rust, so the gallery finds the words to colour itself.
pub fn rust<'a>(code: &str) -> Code<'a> {
    tokens(code).iter().fold(Code::new(code), |block, (range, token)| block.token(range.clone(), *token))
}

/// Asks for a new picture when the highlighter has loaded, which takes a moment on the web.
pub fn poll(tx: &mut Tx) -> bool {
    if !WAITING.get() {
        return false;
    }
    let loading = HIGHLIGHTER.with_borrow_mut(|h| h.highlight_checked(rust_lang(), "x").1);
    if loading {
        tx.wake_after(Duration::from_millis(100));
    }
    WAITING.set(loading);
    !loading
}

fn rust_lang() -> Lang {
    Lang::from_name("rust").unwrap_or(Lang::PLAIN)
}

fn tokens(code: &str) -> Tokens {
    if let Some(tokens) = COLORED.with_borrow(|all| all.get(code).cloned()) {
        return tokens;
    }
    let (found, loading) = HIGHLIGHTER.with_borrow_mut(|h| h.highlight_checked(rust_lang(), code));
    if loading {
        WAITING.set(true);
        return Rc::default();
    }
    let tokens: Tokens = found.into_iter().filter_map(|(range, token)| Some((range, kind(token.name())?))).collect();
    COLORED.with_borrow_mut(|all| all.insert(code.to_owned(), tokens.clone()));
    tokens
}

/// The colour `Code` has for a token of the highlighter.
fn kind(name: &str) -> Option<Token> {
    match name.split('.').next()? {
        "keyword" | "operator" => Some(Token::Keyword),
        "function" | "macro" => Some(Token::Function),
        "string" | "number" | "boolean" | "constant" | "type" => Some(Token::Constant),
        _ => None,
    }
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

/// Stops when a demo has no code, or when code has no demo.
#[cfg(debug_assertions)]
pub fn check(s: &crate::State) {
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
        if let Some(shown) = std::env::var_os("GALLERY_CHECK").filter(|page| page == slug) {
            names.iter().for_each(|n| println!("--- {shown:?} {n}\n{}", code.get(n.as_str()).map_or("", |c| c)));
        }
    }
    if std::env::var_os("GALLERY_CHECK").is_some() {
        println!("{shown} demos with code\n{}", wrong.join("\n"));
        std::process::exit(!wrong.is_empty() as i32);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn cut(slug: &str, source: &'static str) -> Snippets {
    let mut parts: HashMap<&'static str, Vec<String>> = HashMap::new();
    let mut open: Option<(&'static str, Vec<&str>)> = None;
    let mut in_state = false;
    for line in source.lines() {
        let words = line.trim();
        if let Some(names) = words.strip_prefix("// code: ") {
            assert!(open.is_none(), "{slug}: \"{names}\" starts before the last part ends");
            open = Some((names, Vec::new()));
        } else if words == "// end" {
            let Some((names, lines)) = open.take() else { panic!("{slug}: an end without a start") };
            let part = if in_state { state(&lines) } else { unindent(&lines, 0) };
            for name in names.split(" | ") {
                let parts = parts.entry(name).or_default();
                match parts.last_mut() {
                    // Fields that follow each other in the file make one struct.
                    Some(last) if in_state && last.starts_with("struct State {") => {
                        last.truncate(last.len() - "}".len());
                        last.push_str(part.trim_start_matches("struct State {\n"));
                    }
                    _ => parts.push(part.clone()),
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
    let imports = imports(source);
    let own = format!("s.pages.{}", slug.replace('-', "_"));
    parts
        .into_iter()
        .map(|(name, parts)| {
            // A page keeps its state inside the gallery's. A reader has one `State`.
            let code = parts
                .join("\n\n")
                .replace(&own, "s")
                .replace("crate::State", "State")
                .replace("pub(crate) ", "")
                .replace("pub ", "");
            let used: String = imports.iter().filter_map(|(path, names)| import(path, names, &code)).collect();
            (name, if used.is_empty() { code } else { format!("{used}\n{code}") })
        })
        .collect()
}

/// Fields of the page's `State`, shown as a struct of their own.
fn state(lines: &[&str]) -> String {
    format!("struct State {{\n{}\n}}", unindent(lines, 4))
}

/// The lines moved left together, so that the first level has `indent` spaces.
fn unindent(lines: &[&str], indent: usize) -> String {
    let depth = |line: &&str| line.len() - line.trim_start().len();
    let least = lines.iter().filter(|line| !line.trim().is_empty()).map(depth).min().unwrap_or(0);
    let moved = lines.iter().map(|line| match line.get(least..) {
        Some(rest) if !rest.is_empty() => format!("{:indent$}{rest}", ""),
        _ => String::new(),
    });
    moved.collect::<Vec<_>>().join("\n")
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
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let used = |name: &&&str| {
        let name = name.rsplit([' ', ':']).next().unwrap_or(name);
        code.match_indices(name).any(|(at, _)| {
            let before = &code[..at];
            // A method or a path of the same name is something else.
            let own = !before.ends_with(word)
                && !before.ends_with("::")
                && (!before.ends_with('.') || before.ends_with(".."));
            own && !code[at + name.len()..].starts_with(word)
        })
    };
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
