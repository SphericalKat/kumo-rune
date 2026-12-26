//! Artifacts: the file tree and code view, then the block's menus and tabs.

use std::cell::Cell;

use kumo_rune::artifacts::{
    Artifacts, ArtifactsData, ArtifactsOptions, ArtifactsState, FileContents, FileData, ListResource, Page, RefEntry,
    Refs, Repo, RepoLocation, Resource, Tab, TreeEntry, TreeEntryType,
};
use kumo_rune::{Theme, Ui};
use rune::{Cx, El, Tx, col};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

const HASH: &str = "abc123456789";
const SIDE: &str = "artifacts-tree-row-src";
const MAIN: &str = "artifacts-tree-row-src\u{1f}main.rs";
const LIB: &str = "artifacts-tree-row-src\u{1f}lib.rs";
const DOCS: &str = "artifacts-tree-row-docs";
const GUIDE: &str = "artifacts-tree-row-docs\u{1f}guide.md";
const LONG: &str = "artifacts-tree-row-long.rs";

pub struct State {
    ui: Ui,
    artifacts: ArtifactsState,
    before_tab: Cell<Option<Tab>>,
    before_dropdown: Cell<bool>,
    before_file: Cell<Option<String>>,
}

fn init_tree() -> State {
    let at = RepoLocation::new("docs").namespace("acme").file("src/main.rs");
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        artifacts: ArtifactsState::at(Some(at.into())),
        before_tab: Cell::new(None),
        before_dropdown: Cell::new(false),
        before_file: Cell::new(None),
    }
}

fn init_tabs() -> State {
    let at = RepoLocation::new("docs").namespace("acme").file("src/main.rs");
    let mut artifacts = ArtifactsState::at(Some(at.into()));
    artifacts.sidebar_open = false;
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        artifacts,
        before_tab: Cell::new(None),
        before_dropdown: Cell::new(false),
        before_file: Cell::new(None),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn note(s: &State) {
    s.before_tab.set(s.artifacts.repo_location().map(|l| l.tab));
    s.before_dropdown
        .set(s.artifacts.repo_dialog == Some(kumo_rune::artifacts::RepoDialog::Actions) || s.artifacts.file_menu_open);
    s.before_file.set(s.artifacts.repo_location().and_then(|l| l.file.clone()));
}

fn entries(path: &str) -> Vec<TreeEntry> {
    let entry = |name: &str, kind: TreeEntryType| TreeEntry { name: name.into(), kind };
    match path {
        "" => vec![
            entry("src", TreeEntryType::Tree),
            entry("docs", TreeEntryType::Tree),
            entry("long.rs", TreeEntryType::Blob),
            entry("README.md", TreeEntryType::Blob),
            entry("config.json", TreeEntryType::Blob),
        ],
        "src" => vec![entry("lib.rs", TreeEntryType::Blob), entry("main.rs", TreeEntryType::Blob)],
        "docs" => vec![entry("guide.md", TreeEntryType::Blob)],
        _ => Vec::new(),
    }
}

fn contents(path: &str) -> String {
    match path {
        "README.md" => "# Docs\n\nOpen [src/main.rs](src/main.rs).\n".into(),
        "config.json" => "{\n  \"theme\": \"light\",\n  \"columns\": 4\n}\n".into(),
        "docs/guide.md" => "# Guide\n\nSome words.\n".into(),
        "src/lib.rs" => "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n".into(),
        "src/main.rs" => {
            let mut text = String::from("use crate::add;\n\nfn main() {\n");
            for i in 1..=8 {
                text.push_str(&format!("    let value_{i} = add({i}, {i});\n"));
            }
            text.push_str("}\n");
            text
        }
        _ => {
            let mut text = String::new();
            for i in 1..=35 {
                text.push_str(&format!("line {i}: the quick brown fox jumps over the lazy dog\n"));
            }
            text
        }
    }
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn data(state: &ArtifactsState) -> ArtifactsData {
    let mut data = ArtifactsData::default();
    let root = entries("");
    data.repo = Resource::ready(Repo { name: "docs".into(), default_branch: Some("main".into()), ..Repo::default() });
    data.refs = Resource::ready(Refs {
        default_branch: Some("main".into()),
        branches: vec![RefEntry { name: "main".into(), hash: HASH.into() }],
        tags: Vec::new(),
    });
    data.tree = Resource::ready(entries(state.repo_location().map_or("", |l| l.path.as_str())));
    data.paths = Resource::ready(vec![
        "README.md".into(),
        "config.json".into(),
        "long.rs".into(),
        "src/lib.rs".into(),
        "src/main.rs".into(),
        "docs/guide.md".into(),
    ]);
    data.commits = ListResource::ready(Page::new(Vec::new()));
    data.tokens = ListResource::ready(Page::new(Vec::new()));
    data.tree.data = Some(root.clone());
    if let Some(path) = state.repo_location().and_then(|l| l.file.clone()) {
        data.file = Resource::ready(FileData {
            path: path.clone(),
            file: FileContents { contents: contents(&path) },
            line_count: Some(contents(&path).lines().count()),
            ..FileData::default()
        });
    }
    if let Some(path) = state.repo_location().map(|l| l.path.clone()).filter(|p| !p.is_empty()) {
        data.tree = Resource::ready(entries(&path));
    }
    data
}

fn options() -> ArtifactsOptions {
    ArtifactsOptions {
        namespaces: vec!["acme".into()],
        can_fork: true,
        has_tokens: true,
        ..ArtifactsOptions::default()
    }
}

fn page(state: &State, _: &mut Cx<State>) -> El {
    let k = Theme::of(false);
    let mut layer = Vec::new();
    let data = data(&state.artifacts);
    let opts = options();
    let view = Artifacts::new(&state.ui, &state.artifacts, &data, &opts, |s: &mut State| &mut s.artifacts)
        .key("artifacts")
        .width(768.0)
        .viewport_width(768.0)
        .viewport_height(640.0)
        .on_fork_repo(|_, name, _| Ok(Some(Repo { name: name.to_owned(), ..Repo::default() })))
        .build(k, &mut layer);
    let page = col().w_full().h_full().padding(8.0).items_start().child(view.h(460.0));
    kumo_rune::root(page, layer)
}

fn tree_view(s: &State, cx: &mut Cx<State>) -> El {
    page(s, cx)
}

fn tabs_view(s: &State, cx: &mut Cx<State>) -> El {
    page(s, cx)
}

fn check_tree(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    if s.artifacts.repo_location().is_none() {
        return Ok(());
    }
    for (folder, child, name) in [(SIDE, MAIN, "src"), (DOCS, GUIDE, "docs")] {
        let Some(row) = app.at(folder) else {
            return Err(Failure::assert("folder-row-is-shown", format!("{name} is not on screen")));
        };
        let expanded = row.expanded.unwrap_or(false);
        let shown = app.at(child).is_some();
        rule("a-folder-shows-its-children-only-when-open", expanded == shown, || {
            format!("{name} expanded is {expanded}, its child on screen is {shown}")
        })?;
    }
    if let Some(spot) = act.clicked()
        && app.hit
    {
        match spot {
            SIDE | DOCS if !app.lately_modal() => {
                let before = app.had_element(spot).and_then(|e| e.expanded);
                let now = app.at(spot).and_then(|e| e.expanded);
                rule("clicking-a-folder-toggles-it", before.is_some() && before != now, || {
                    format!("{spot} expanded went {before:?} to {now:?}")
                })?;
            }
            MAIN | LIB | GUIDE | LONG | "artifacts-tree-row-README.md" | "artifacts-tree-row-config.json" => {
                let want = match spot {
                    MAIN => "src/main.rs",
                    LIB => "src/lib.rs",
                    GUIDE => "docs/guide.md",
                    LONG => "long.rs",
                    "artifacts-tree-row-README.md" => "README.md",
                    _ => "config.json",
                };
                let open = s.artifacts.repo_location().and_then(|l| l.file.as_deref());
                if s.before_dropdown.get() {
                    // Base UI DropdownMenu is modal: the press closes the menu and does not reach the row
                    // (live Kumo, blocks/artifacts, 26 Dec: the menu closes and README.md stays closed).
                    let before = s.before_file.take();
                    rule("clicking-a-file-under-an-open-menu-does-not-open-it", open == before.as_deref(), || {
                        format!("clicked {spot} under an open menu, the file went {before:?} to {open:?}")
                    })?;
                } else {
                    rule("clicking-a-file-opens-it", open == Some(want), || {
                        format!("clicked {spot}, open file is {open:?}")
                    })?;
                }
            }
            _ => {}
        }
    }
    if let Some(path) = s.artifacts.repo_location().and_then(|l| l.file.as_deref())
        && path.ends_with(".rs")
    {
        let label = format!("Contents of {}", base_name(path));
        let section = app.at(&label);
        rule("an-open-code-file-shows-its-contents", section.is_some(), || format!("no {label} on screen for {path}"))?;
        rule(
            "an-open-code-file-has-a-scroll-view",
            section.is_some_and(|e| e.scroll_axes[0] && e.scroll_axes[1]),
            || format!("{label} does not scroll both ways"),
        )?;
    }
    Ok(())
}

fn check_tabs(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let tab = s.artifacts.repo_location().map(|l| l.tab).unwrap_or(Tab::Files);
    if let Some(spot) = act.clicked()
        && app.hit
    {
        let want = match spot {
            "artifacts-tabs-tab-0" => Some(Tab::Files),
            "artifacts-tabs-tab-1" => Some(Tab::Commits),
            "artifacts-tabs-tab-2" => Some(Tab::Tokens),
            _ => None,
        };
        if let Some(want) = want {
            if s.before_dropdown.get() {
                // Base UI DropdownMenu is modal: its outside press closes the menu and does not
                // reach the control under the pointer (live Kumo, blocks/artifacts, 25 Dec).
                rule("clicking-a-tab-under-an-open-menu-keeps-the-tab", Some(tab) == s.before_tab.get(), || {
                    format!("clicked {spot} under an open menu; tab went {:?} to {tab:?}", s.before_tab.get())
                })?;
            } else if !app.lately_modal() {
                rule("clicking-a-tab-selects-it", tab == want, || format!("clicked {spot}, tab is {tab:?}"))?;
            }
        }
    }
    let menu = app.at("Fork").is_some();
    rule(
        "the-repository-menu-shows-when-open",
        menu == (s.artifacts.repo_dialog == Some(kumo_rune::artifacts::RepoDialog::Actions)),
        || format!("menu on screen is {menu}, dialog is {:?}", s.artifacts.repo_dialog),
    )?;
    rule("the-file-menu-shows-when-open", app.at("Copy path").is_some() == s.artifacts.file_menu_open, || {
        format!(
            "file menu open is {}, Copy path on screen is {}",
            s.artifacts.file_menu_open,
            app.at("Copy path").is_some()
        )
    })?;
    if tab == Tab::Files {
        let controls_shown = app.at("artifacts-path-bar-controls-content").is_none_or(|e| e.opacity > 0.5);
        rule("the-finder-replaces-the-file-controls", s.artifacts.finder_open != controls_shown, || {
            format!("finder open is {}, file controls on screen is {controls_shown}", s.artifacts.finder_open)
        })?;
        if let Some(button) = app.at("artifacts-path-bar-finder-trigger") {
            rule(
                "the-finder-button-says-whether-it-is-open",
                button.expanded == Some(s.artifacts.finder_open),
                || format!("finder open is {}, button expanded is {:?}", s.artifacts.finder_open, button.expanded),
            )?;
        }
    }
    if matches!(act, Act::Key(k) if k == "Escape") {
        if app.had("Fork") {
            rule("escape-closes-the-repository-menu", app.at("Fork").is_none(), || "the menu stays open".into())?;
        }
        if app.had("Copy path") {
            rule("escape-closes-the-file-menu", app.at("Copy path").is_none(), || "the menu stays open".into())?;
        }
    }
    Ok(())
}

pub fn tree_model() -> Model<State> {
    Model {
        id: "artifacts-tree",
        steps: 14,
        init: init_tree,
        view: tree_view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note,
        spots: &[SIDE, DOCS, MAIN, LIB, GUIDE, LONG, "artifacts-tree-row-README.md", "artifacts-tree-row-config.json"],
        keys: &["Tab", "BackTab", "Enter", "Space", "Up", "Down", "Left", "Right"],
        texts: &[],
        pastes: &[],
        waits: &[],
        drags: &[],
        wheels: &[120.0, -120.0, 480.0],
        check: check_tree,
    }
}

pub fn tabs_model() -> Model<State> {
    Model {
        id: "artifacts-tabs",
        steps: 12,
        init: init_tabs,
        view: tabs_view,
        poll: Some(poll),
        key_capture: None,
        keep: None,
        note,
        spots: &[
            "artifacts-tabs-tab-0",
            "artifacts-tabs-tab-1",
            "artifacts-tabs-tab-2",
            "artifacts-repo-menu-trigger",
            "artifacts-path-bar-controls-file-menu-trigger",
            "artifacts-path-bar-ref-trigger",
            "artifacts-path-bar-finder-trigger",
            "Cancel search",
            "artifacts-path-bar-sidebar-divider",
        ],
        keys: &["Tab", "BackTab", "Enter", "Escape", "Down", "Up", "Left", "Right"],
        texts: &[],
        pastes: &[],
        waits: &[],
        drags: &[],
        wheels: &[],
        check: check_tabs,
    }
}
