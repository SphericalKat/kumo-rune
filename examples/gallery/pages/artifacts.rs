//! The Artifacts block, with the demos of its documentation page in order.

use std::collections::BTreeMap;

use kumo_rune::artifacts::{
    ActionResult, CreateRepoInput, RepoTarget, TokenScope, find_readme, join_path, Artifacts, ArtifactsData, ArtifactsError, ArtifactsOptions, ArtifactsPreview, ArtifactsPreviewMatch,
    ArtifactsRepoParts, ArtifactsState, ChangeStatus, Commit, CommitDetail, ErrorCode, FileContents, FileData,
    FileStatusLabels, Labels, ListResource, Location, Page, Person, PreviewError, PreviewInput, RefEntry, Refs, Repo,
    RepoLocation, Resource, Tab, Timestamp, TreeEntry, builtins, now_millis, previews,
};
use kumo_rune::type_::BASE;
use kumo_rune::{Badge, BadgeVariant, ButtonVariant, CodeLang, Select, SelectState, Size, Text, Theme, highlight, say};
use rune::{El, FileDialogOptions, Icon, LayoutHandler, Link, LinkHandler, Span, SpanBox, StateAccess, TextStyle, Tx, col, el, rich, row};

use super::Demos;
use super::artifacts_data::{DEMO_NAMESPACES, DemoApi, DemoMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadMode {
    Ready,
    Loading,
    Error,
    Empty,
}

impl LoadMode {
    fn id(self) -> &'static str {
        match self {
            LoadMode::Ready => "ready",
            LoadMode::Loading => "loading",
            LoadMode::Error => "error",
            LoadMode::Empty => "empty",
        }
    }

    fn from_id(id: &str) -> LoadMode {
        match id {
            "loading" => LoadMode::Loading,
            "error" => LoadMode::Error,
            "empty" => LoadMode::Empty,
            _ => LoadMode::Ready,
        }
    }
}

pub struct LoadStates {
    select: SelectState,
    mode: LoadMode,
    artifacts: ArtifactsState,
}

struct DemoScene {
    api: DemoApi,
    artifacts: ArtifactsState,
    pages: usize,
    loads: BTreeMap<&'static str, Load>,
    replies: Vec<Reply>,
}

/// One request of the made-up API: the last thing it was asked for, and when the answer comes.
struct Load {
    key: String,
    generation: u64,
    due: Option<f64>,
    ready: bool,
}

/// Something you asked the made-up API to do, which it answers after a moment.
struct Reply {
    seconds: f64,
    due: Option<f64>,
    task: Task,
}

enum Task {
    Create(CreateRepoInput),
    Fork(String, RepoTarget),
    Delete(String, RepoTarget),
    CreateToken(TokenScope, RepoTarget),
    Revoke(String, RepoTarget),
    More,
}

// Kumo's made-up API waits a set time plus up to 180 ms; these are the averages.
const QUICK: f64 = 0.21;
const USUAL: f64 = 0.31;
const SLOW: f64 = 0.49;
const WRITE: f64 = 0.69;

impl DemoScene {
    fn new(api: DemoApi, location: RepoLocation) -> DemoScene {
        DemoScene {
            api,
            artifacts: ArtifactsState::at(Some(location.into())),
            pages: 1,
            loads: BTreeMap::new(),
            replies: Vec::new(),
        }
    }

    fn ask(&mut self, seconds: f64, task: Task) {
        self.replies.push(Reply { seconds, due: None, task });
    }

    /// What the current place reads: a name, what exactly, and how long the answer takes.
    fn wanted(&self) -> Vec<(&'static str, String, f64)> {
        let Some(Location::Repo(at)) = &self.artifacts.location else {
            let query = self.artifacts.filter.text.trim().to_lowercase();
            let mut wanted = vec![("repos", String::new(), USUAL)];
            if !query.is_empty() {
                // A search waits 100 ms for typing to stop.
                wanted.push(("search", query, 0.1 + USUAL));
            }
            return wanted;
        };
        let namespace = at.namespace.clone().unwrap_or_else(|| self.api.namespace().to_owned());
        let repo = format!("{namespace}/{}", at.repo);
        let revision = format!("{repo}@{}", at.git_ref);
        let mut wanted = vec![("repo", repo.clone(), QUICK), ("refs", repo.clone(), QUICK)];
        if self.artifacts.switcher_open {
            wanted.push(("switcher", String::new(), USUAL));
        }
        match at.tab {
            Tab::Files => {
                wanted.push(("paths", revision.clone(), SLOW));
                let folder = format!("{revision}:{}", at.path);
                let readme = || {
                    if !self.loads.get("tree").is_some_and(|load| load.ready && load.key == folder) {
                        return None;
                    }
                    let entries = self.api.tree(&namespace, &at.repo, &at.git_ref, &at.path).ok()?;
                    find_readme(&entries).map(|entry| join_path(&at.path, &entry.name))
                };
                if let Some(path) = at.file.clone().or_else(readme) {
                    wanted.push(("file", format!("{revision}:{path}"), USUAL));
                }
                if at.file.is_none() {
                    wanted.push(("tree", folder, USUAL));
                }
            }
            Tab::Commits => match &at.commit {
                Some(hash) => {
                    wanted.push(("commit", format!("{repo}#{hash}"), USUAL));
                    wanted.push(("commit_diff", format!("{repo}#{hash}"), SLOW));
                }
                None => wanted.push(("commits", revision, USUAL)),
            },
            Tab::Compare if at.base != at.head => {
                wanted.push(("compare", format!("{repo}:{}..{}", at.base, at.head), SLOW));
            }
            Tab::Compare => {}
            Tab::Tokens => wanted.push(("tokens", repo, USUAL)),
        }
        wanted
    }

    /// Starts and ends the waits.
    fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        if !matches!(self.artifacts.location, Some(Location::Repo(_))) {
            self.loads.retain(|name, _| matches!(*name, "repos" | "search"));
        } else {
            self.loads.retain(|name, _| !matches!(*name, "repos" | "search"));
        }
        // The root folder's answer names the README, which is then read.
        for _ in 0..2 {
            let generation = self.artifacts.generation;
            for (name, key, seconds) in self.wanted() {
                match self.loads.get_mut(name) {
                    Some(load) if load.key == key => {
                        if load.generation != generation {
                            load.generation = generation;
                            load.due = Some(clock + seconds);
                            changed = true;
                        }
                    }
                    _ => {
                        let load = Load { key, generation, due: Some(clock + seconds), ready: false };
                        self.loads.insert(name, load);
                    }
                }
            }
            for load in self.loads.values_mut() {
                if load.due.is_some_and(|due| due <= clock) {
                    load.due = None;
                    load.ready = true;
                    changed = true;
                }
            }
        }
        for reply in &mut self.replies {
            reply.due.get_or_insert(clock + reply.seconds);
        }
        while let Some(index) = self.replies.iter().position(|reply| reply.due.is_some_and(|due| due <= clock)) {
            let task = self.replies.remove(index).task;
            self.settle(task);
            changed = true;
        }
        let next = self.loads.values().filter_map(|load| load.due).chain(self.replies.iter().filter_map(|r| r.due));
        if let Some(due) = next.min_by(f64::total_cmp) {
            tx.wake_at(due);
        }
        changed
    }

    fn settle(&mut self, task: Task) {
        let result = match task {
            Task::Create(input) => self.api.create_repo(&input).map(ActionResult::Repo),
            Task::Fork(name, from) => self.api.fork_repo(&from.repo, &name, &from.namespace).map(ActionResult::Repo),
            Task::Delete(name, at) => self.api.delete_repo(&name, &at.namespace).map(|()| ActionResult::Done),
            Task::CreateToken(scope, at) => {
                self.api.create_token(&at.repo, scope, &at.namespace).map(ActionResult::Token)
            }
            Task::Revoke(id, at) => self.api.revoke_token(&at.repo, &id, &at.namespace).map(|()| ActionResult::Done),
            Task::More => {
                self.pages += 1;
                return;
            }
        };
        self.artifacts.finish(result);
    }

    /// Hides what has not been answered yet.
    fn hold_back(&self, data: &mut ArtifactsData) {
        if matches!(self.artifacts.location, Some(Location::Repo(_))) && !self.wanted().iter().any(|w| w.0 == "file") {
            data.file = Resource::loading();
        }
        for (name, key, _) in self.wanted() {
            let load = self.loads.get(name).filter(|load| load.key == key && load.ready);
            let busy = load.is_some_and(|load| load.due.is_some() || load.generation != self.artifacts.generation);
            macro_rules! hold {
                ($field:ident) => {
                    if load.is_some() {
                        data.$field.fetching |= busy;
                    } else {
                        data.$field = Default::default();
                    }
                };
            }
            match name {
                "repos" | "search" | "switcher" => hold!(repos),
                "repo" => hold!(repo),
                "refs" => hold!(refs),
                "paths" => hold!(paths),
                "file" => hold!(file),
                "tree" => hold!(tree),
                "commit" => hold!(commit),
                "commit_diff" => hold!(commit_diff),
                "commits" => hold!(commits),
                "compare" => hold!(compare),
                _ => hold!(tokens),
            }
        }
        data.repos.fetching |= self.replies.iter().any(|reply| matches!(reply.task, Task::More));
    }
}

struct HashScene {
    artifacts: ArtifactsState,
    repos: Vec<Repo>,
    message: String,
}

pub struct State {
    width: f32,
    load: LoadStates,
    hero: DemoScene,
    repository: ArtifactsState,
    state_demo: ArtifactsState,
    hash: HashScene,
    router: ArtifactsState,
    composed: DemoScene,
    renderers: DemoScene,
}

impl Default for State {
    fn default() -> State {
        State {
            width: 0.0,
            load: LoadStates { select: SelectState::new(), mode: LoadMode::Ready, artifacts: ArtifactsState::new() },
            hero: DemoScene::new(DemoApi::new(DEMO_NAMESPACES[0], match art_case().as_str() { "fails" => DemoMode::Fails, "older" => DemoMode::OlderFail, _ => DemoMode::Normal }), RepoLocation::new("agent-checkout-app").namespace(DEMO_NAMESPACES[0])),
            repository: ArtifactsState::at(Some(RepoLocation::new("docs").into())),
            state_demo: ArtifactsState::new(),
            hash: HashScene {
                artifacts: ArtifactsState::new(),
                repos: vec![
                    Repo { namespace: Some("alpha".into()), name: "guides".into(), ..Repo::default() },
                    Repo { namespace: Some("beta".into()), name: "docs".into(), ..Repo::default() },
                ],
                message: String::new(),
            },
            router: ArtifactsState::new(),
            composed: DemoScene::new(DemoApi::new("acme-agents", DemoMode::Normal), RepoLocation::new("agent-checkout-app").tab(Tab::Commits)),
            renderers: DemoScene::new(DemoApi::new("acme-agents", DemoMode::Normal), RepoLocation::new("agent-checkout-app").file("data/orders.csv")),
        }
    }
}

/// Runs the made-up API's waits.
pub fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    let State { hero, composed, renderers, .. } = &mut s.pages.artifacts;
    hero.poll(clock, tx) | composed.poll(clock, tx) | renderers.poll(clock, tx)
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.artifacts
}

fn hero_scene(s: &mut crate::State) -> &mut DemoScene {
    &mut state(s).hero
}

fn composed_scene(s: &mut crate::State) -> &mut DemoScene {
    &mut state(s).composed
}

fn renderers_scene(s: &mut crate::State) -> &mut DemoScene {
    &mut state(s).renderers
}

fn measure() -> LayoutHandler {
    LayoutHandler::from_erased(|s: StateAccess<'_>, rect: [f32; 4], _: &mut rune::Tx| {
        state(s.downcast::<crate::State>()).width = rect[2];
    })
}

pub fn debug_key(ev: &rune::KeyEvent, tx: &mut rune::Tx) -> bool {
    eprintln!("DBGKEY {:?} mods={:?} focused={:?} path={:?} text={} vis={}", ev.key, ev.mods, tx.focused(), tx.focused_path(), tx.text_focused(), tx.focus_visible());
    if ev.key == rune::Key::Function(7) { tx.focus("artifacts-hero-load-anchor", false); }
    if ev.key == rune::Key::Function(8) {
        eprintln!("DBGM begin focused={:?} path={:?} vis={}", tx.focused(), tx.focused_path().map(|p| p.rsplit('/').take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("/")), tx.focus_visible());
        const SCAN: &[&str] = &[
            "artifacts-hero-root", "artifacts-hero-load-anchor", "artifacts-hero-load-anchor-place", "artifacts-hero-load-anchor-control",
            "artifacts-hero-row-0", "artifacts-hero-row-1", "artifacts-hero-row-2", "artifacts-hero-row-3",
            "artifacts-hero-row-4", "artifacts-hero-row-5", "artifacts-hero-row-6", "artifacts-hero-row-7",
            "artifacts-hero-row-8", "artifacts-hero-row-9", "artifacts-hero-row-10", "artifacts-hero-row-11",
            "diff-file-0", "diff-file-1", "diff-file-2", "diff-gap-README.md-0", "diff-gap-README.md-0-place", "diff-gap-README.md-0-control",
            "diff-gap-README.md-1", "diff-gap-README.md-1-place", "diff-gap-README.md-1-control", "diff-gap-README.md-2", "diff-gap-README.md-2-place", "diff-gap-README.md-2-control",
        ];
        for key in SCAN {
            let key = *key;
            tx.read_layout(key, move |_: &mut crate::State, rect: Option<[f32; 4]>, _| eprintln!("DBGM layout {key} {:?}", rect.map(|r| r.map(|v| (v * 10.0).round() / 10.0))));
        }
        tx.read_scroll_offset("gallery-scroll-artifacts", |_: &mut crate::State, pos: Option<rune::ScrollPos>, _| match pos {
            Some(p) => eprintln!("DBGM scroll off={:.1} max={:.1} viewport={:.1} drawn={:.1}", p.offset[1], p.max[1], p.viewport[1], p.drawn[1]),
            None => eprintln!("DBGM scroll none"),
        });
        tx.read_scroll_offset("diff-file-0", |_: &mut crate::State, pos: Option<rune::ScrollPos>, _| match pos {
            Some(p) => eprintln!("DBGM listscroll off={:.1} max={:.1} viewport={:.1} drawn={:.1}", p.offset[1], p.max[1], p.viewport[1], p.drawn[1]),
            None => eprintln!("DBGM listscroll none"),
        });
        eprintln!("DBGM queued");
    }
    false
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.artifacts;
    let window = s.window.get();
    // The first frame comes before the first measure.
    let width = if page.width > 0.0 { page.width } else { (window.0 - 48.0).max(0.0) };
    let demo_options = |namespaces: Vec<String>| ArtifactsOptions {
        namespaces,
        has_tokens: true,
        has_compare: true,
        has_commit_diff: true,
        can_clone: true,
        can_create: true,
        can_import: true,
        can_fork: true,
        can_delete: true,
        ..base_options()
    };

    // 0. Hero: the whole block on the made-up API across two namespaces.
    let hero_options = demo_options(DEMO_NAMESPACES.iter().map(|ns| (*ns).to_owned()).collect());
    let hero_data = scene_data(&page.hero, &hero_options);
    let hero = demo_artifacts(&s.ui, &page.hero, &hero_options, &hero_data, hero_scene, "artifacts-hero", None, width, window)
        .build(k, layer)
        .min_h(560.0);
    let hero = col().w_full().on_layout_handler(measure()).child(hero);
    let hero = col().w_full().key("artifacts-hero-root").child(hero);

    // 1. Repository: the starter loaders inside one repository.
    let repo_options = base_options();
    let repo_data = starter_data(page.repository.location.as_ref(), "");
    let repository = Artifacts::new(&s.ui, &page.repository, &repo_data, &repo_options, |s: &mut crate::State| {
        &mut state(s).repository
    })
    .key("artifacts-repository")
    .width(width)
    .viewport_width(window.0)
    .viewport_height(window.1)
    .build(k, layer);
    let repository = col().w_full().on_layout_handler(measure()).child(repository);

    // 2. Load states: the repository list with ready, loading, failed and empty data.
    let load = load_states(page, &s.ui, width, window, k, layer);

    // 3. State: the starter loaders with the place in plain app state.
    let state_options = ArtifactsOptions { namespaces: vec!["acme-sites".into()], ..base_options() };
    let state_data = starter_data(page.state_demo.location.as_ref(), "");
    let state_demo = state_artifacts(&s.ui, page, width, window, &state_options, &state_data, k, layer);
    let state_demo = col().w_full().on_layout_handler(measure()).child(state_demo.min_h(520.0));

    // 4. Hash: two namespaces, a fork that adds a row, and a message.
    let hash_options = ArtifactsOptions {
        namespaces: vec!["alpha".into(), "beta".into()],
        can_fork: true,
        ..base_options()
    };
    let hash_data = hash_data(page);
    let hash = Artifacts::new(&s.ui, &page.hash.artifacts, &hash_data, &hash_options, |s: &mut crate::State| {
        &mut state(s).hash.artifacts
    })
    .key("artifacts-hash")
    .width(width)
    .viewport_width(window.0)
    .viewport_height(window.1)
    .on_fork_repo(|s: &mut crate::State, name, source| {
        let scene = &mut state(s).hash;
        scene.message = format!("Forked {} into {name}", source.repo);
        scene.repos.push(Repo { namespace: Some(source.namespace.clone()), name: name.to_owned(), ..Repo::default() });
        scene.artifacts.refresh();
        Ok(Some(Repo { name: name.to_owned(), ..Repo::default() }))
    })
    .build(k, layer);
    let mut hash_col = col().w_full().gap(0.0).on_layout_handler(measure());
    if !page.hash.message.is_empty() {
        hash_col = hash_col.child(Text::new(page.hash.message.clone()).build(k));
    }
    hash_col = hash_col.child(hash);
    let hash = hash_col;

    // 5. Router link: a URL shown above the block, parsed into its place.
    let router_options = ArtifactsOptions { namespaces: vec!["acme-sites".into()], ..base_options() };
    let router_data = starter_data(page.router.location.as_ref(), "");
    let router_url = match &page.router.location {
        None => "/repos".to_owned(),
        Some(location) => format!("/repos?{}", kumo_rune::artifacts::format_location(Some(location))),
    };
    let label = "Router URL: ";
    let router_words = rich(
        format!("{label}{router_url}"),
        vec![Span::new(label.len(), label.len() + router_url.len()).color(k.text_default)],
    )
    .font(kumo_rune::type_::SM)
    .color(k.text_subtle);
    let router =
        Artifacts::new(&s.ui, &page.router, &router_data, &router_options, |s: &mut crate::State| &mut state(s).router)
            .key("artifacts-router")
            .width(width)
            .viewport_width(window.0)
            .viewport_height(window.1)
            .build(k, layer)
            .min_h(520.0);
    let router = col().w_full().gap(12.0).on_layout_handler(measure()).child(router_words).child(router);

    // 6. Composed: French labels and a custom layout with a sidebar.
    let french = french_labels();
    let composed_options = demo_options(Vec::new());
    let composed_data = scene_data(&page.composed, &composed_options);
    let wide = window.0 >= 768.0;
    let composed = demo_artifacts(
        &s.ui,
        &page.composed,
        &composed_options,
        &composed_data,
        composed_scene,
        "artifacts-composed",
        Some(&french),
        width,
        window,
    )
    .repository(move |parts, k, layer| composed_layout(parts, page, width, wide, k, layer))
    .build(k, layer)
    .min_h(520.0);
    let composed = col().w_full().on_layout_handler(measure()).child(composed);

    // 7. Renderers: the built-in previews, HTML and one type of the app's own.
    let renderers_options = ArtifactsOptions { previews: demo_previews(), ..demo_options(Vec::new()) };
    let renderers_data = scene_data(&page.renderers, &renderers_options);
    let renderers = demo_artifacts(
        &s.ui,
        &page.renderers,
        &renderers_options,
        &renderers_data,
        renderers_scene,
        "artifacts-renderers",
        None,
        width,
        window,
    )
    .build(k, layer)
    .min_h(560.0);
    let renderers = col().w_full().on_layout_handler(measure()).child(renderers);

    vec![
        ("Hero", hero),
        ("Repository", repository),
        ("Load States", load),
        ("State", state_demo),
        ("Hash", hash),
        ("Router Link", router),
        ("Composed", composed),
        ("Renderers", renderers),
    ]
}

#[expect(clippy::too_many_arguments, reason = "the demo page passes its parts on")]
fn state_artifacts(
    ui: &kumo_rune::Ui,
    page: &State,
    width: f32,
    window: (f32, f32),
    options: &ArtifactsOptions,
    data: &ArtifactsData,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    Artifacts::new(ui, &page.state_demo, data, options, |s: &mut crate::State| &mut state(s).state_demo)
        .key("artifacts-state")
        .width(width)
        .viewport_width(window.0)
        .viewport_height(window.1)
        .build(k, layer)
}

fn load_states(page: &State, ui: &kumo_rune::Ui, width: f32, window: (f32, f32), k: &Theme, layer: &mut Vec<El>) -> El {
    let select =
        Select::new(ui, "artifacts-load-select", &page.load.select, |s: &mut crate::State| &mut state(s).load.select)
            .label("Repository list")
            .size(Size::Sm)
            .width(192.0)
            .option("ready", "Loaded")
            .option("loading", "Loading")
            .option("error", "Failed")
            .option("empty", "Empty")
            .current(Some(page.load.mode.id()))
            .on_change(|s: &mut crate::State, id| {
                let load = &mut state(s).load;
                load.mode = LoadMode::from_id(id);
                load.artifacts = ArtifactsState::new();
            })
            .build(k, layer);
    let data = load_data(page);
    let options = ArtifactsOptions { can_create: true, ..base_options() };
    let artifacts =
        Artifacts::new(ui, &page.load.artifacts, &data, &options, |s: &mut crate::State| &mut state(s).load.artifacts)
            .key("artifacts-load")
            .width(width)
            .viewport_width(window.0)
            .viewport_height(window.1)
            .on_create_repo(|_s: &mut crate::State, input| {
                Ok(Some(Repo {
                    name: input.name.clone(),
                    namespace: (!input.namespace.is_empty()).then(|| input.namespace.clone()),
                    description: input.description.clone(),
                    ..Repo::default()
                }))
            })
            .build(k, layer)
            .min_h(280.0);
    col().w_full().gap(12.0).on_layout_handler(measure()).child(select).child(artifacts)
}

fn load_data(page: &State) -> ArtifactsData {
    let mut data = starter_data(page.load.artifacts.location.as_ref(), "");
    let query = page.load.artifacts.filter.text.trim().to_lowercase();
    data.repos = match page.load.mode {
        LoadMode::Loading => ListResource::loading().fetching(true),
        LoadMode::Error if page.load.artifacts.generation == 0 => {
            ListResource::failed(ArtifactsError::new("503 Service Unavailable"))
        }
        LoadMode::Empty => ListResource::ready(Page::new(Vec::new())),
        _ => {
            let now = now_millis();
            let repos: Vec<Repo> = [
                ("marketing-site", "The public marketing site", 7_200_000i64),
                ("blog", "Posts, one Markdown file each", 86_400_000i64),
            ]
            .into_iter()
            .filter(|(name, description, _)| {
                query.is_empty() || name.to_lowercase().contains(&query) || description.to_lowercase().contains(&query)
            })
            .map(|(name, description, ago)| Repo {
                name: name.into(),
                description: Some(description.into()),
                last_push_at: Some(kumo_rune::artifacts::iso_from_millis(now - ago)),
                ..Repo::default()
            })
            .collect();
            ListResource::ready(Page::new(repos))
        }
    };
    data
}

const STARTER_HASH: &str = "abc123456789";

fn starter_entries() -> Vec<TreeEntry> {
    vec![
        TreeEntry { name: "README.md".into(), ..TreeEntry::default() },
        TreeEntry { name: "config.json".into(), ..TreeEntry::default() },
    ]
}

fn starter_commit() -> Commit {
    Commit {
        hash: STARTER_HASH.into(),
        message: "Add example configuration".into(),
        author: Person { name: "Sam".into(), email: "sam@example.com".into() },
        committed_at: Timestamp::iso("2026-12-01T12:00:00Z"),
        ..Commit::default()
    }
}

fn starter_data(location: Option<&Location>, query: &str) -> ArtifactsData {
    let mut data = ArtifactsData::default();
    let term = query.trim().to_lowercase();
    let repos: Vec<Repo> = if term.is_empty() || "docs".contains(&term) {
        vec![Repo { name: "docs".into(), ..Repo::default() }]
    } else {
        Vec::new()
    };
    data.repos = ListResource::ready(Page::new(repos));
    let entries = starter_entries();
    data.commits = ListResource::ready(Page::new(vec![starter_commit()]));
    let Some(Location::Repo(location)) = location else {
        return data;
    };
    let repo = &location.repo;
    data.repo = Resource::ready(Repo { name: repo.clone(), default_branch: Some("main".into()), ..Repo::default() });
    data.refs = Resource::ready(Refs {
        default_branch: Some("main".into()),
        branches: vec![RefEntry { name: "main".into(), hash: STARTER_HASH.into() }],
        tags: Vec::new(),
    });
    data.tree = Resource::ready(if location.path.is_empty() { entries.clone() } else { Vec::new() });
    data.paths = Resource::ready(vec!["README.md".into(), "config.json".into()]);
    let files = [
        ("README.md", "# First repository\n\nOpen [config.json](config.json)."),
        ("config.json", "{\n  \"theme\": \"light\"\n}"),
    ];
    let path = location.file.clone().or_else(|| if location.path.is_empty() { Some("README.md".into()) } else { None });
    data.file = match path {
        Some(path) => match files.iter().find(|(name, _)| *name == path) {
            Some((_, contents)) => Resource::ready(FileData {
                path: path.clone(),
                file: FileContents { contents: (*contents).to_owned() },
                ..FileData::default()
            }),
            None => Resource::failed(ArtifactsError::new("File unavailable").code(ErrorCode::NotFound)),
        },
        None => Resource::loading(),
    };
    if let Some(hash) = &location.commit {
        data.commit = if hash == STARTER_HASH {
            Resource::ready(CommitDetail {
                commit: starter_commit(),
                files: Some(
                    entries
                        .iter()
                        .map(|entry| kumo_rune::artifacts::ChangedFile {
                            path: entry.name.clone(),
                            status: ChangeStatus::Added,
                            ..kumo_rune::artifacts::ChangedFile::default()
                        })
                        .collect(),
                ),
                ..CommitDetail::default()
            })
        } else {
            Resource::failed(ArtifactsError::new("Commit unavailable").code(ErrorCode::NotFound))
        };
    }
    data
}

fn hash_data(page: &State) -> ArtifactsData {
    let query = page.hash.artifacts.filter.text.trim().to_lowercase();
    let mut data = starter_data(page.hash.artifacts.location.as_ref(), "");
    let repos: Vec<Repo> = page
        .hash
        .repos
        .iter()
        .filter(|repo| query.is_empty() || repo.name.to_lowercase().contains(&query))
        .cloned()
        .collect();
    data.repos = ListResource::ready(Page::new(repos));
    if let Some(Location::Repo(location)) = &page.hash.artifacts.location {
        data.repo = Resource::ready(Repo {
            name: location.repo.clone(),
            namespace: location.namespace.clone(),
            ..Repo::default()
        });
    }
    data
}

fn repos_page(
    api: &DemoApi,
    options: &ArtifactsOptions,
    query: &str,
    pages: usize,
) -> Result<Page<Repo>, ArtifactsError> {
    let first = api.repos(&options.namespaces, 0, query)?;
    let mut items = first.items.clone();
    let total = first.total_count;
    let mut has_more = first.has_more;
    let mut offset = items.len();
    let mut loaded = 1;
    while loaded < pages && has_more {
        let next = api.repos(&options.namespaces, offset, query)?;
        offset += next.items.len();
        has_more = next.has_more;
        items.extend(next.items);
        loaded += 1;
    }
    Ok(Page { items, cursor: None, has_more, partial: false, total_count: total })
}

fn scene_data(scene: &DemoScene, options: &ArtifactsOptions) -> ArtifactsData {
    let mut data = scene.api.load(scene.artifacts.location.as_ref(), options);
    let query = scene.artifacts.filter.text.trim().to_lowercase();
    data.repos = match repos_page(&scene.api, options, &query, scene.pages) {
        Ok(page) if art_case() == "morefail" && scene.artifacts.generation == 0 && scene.pages > 1 => {
            let first: Vec<Repo> = page.items.iter().take(4).cloned().collect();
            let failed = Page { items: first, cursor: page.cursor.clone(), has_more: true, partial: false, total_count: page.total_count };
            ListResource::stale(failed, ArtifactsError::new("503 Service Unavailable: the next page failed."), kumo_rune::artifacts::LoadFailure::More)
        }
        Ok(page) => ListResource::ready(page),
        Err(error) => ListResource::failed(error),
    };
    case_data(scene, &mut data);
    scene.hold_back(&mut data);
    data
}


fn art_case() -> String { std::env::var("ART_CASE").unwrap_or_default() }

fn case_data(scene: &DemoScene, data: &mut ArtifactsData) {
    use kumo_rune::artifacts::{FolderWalk, TreeEntryType};
    let case = art_case();
    let Some(Location::Repo(at)) = &scene.artifacts.location else { return };
    let ns = at.namespace.clone().unwrap_or_default();
    match case.as_str() {
        "walk" | "toast" => {
            data.paths = Resource::failed(ArtifactsError::new("501 Not Implemented"));
            let mut walk = FolderWalk { complete: scene.artifacts.finder_open, ..FolderWalk::default() };
            let read = |path: &str| scene.api.tree(&ns, &at.repo, &at.git_ref, path).ok();
            if let Some(entries) = read("") { walk.folders.set("", entries); }
            let mut want: Vec<String> = scene.artifacts.expanded.iter().cloned().collect();
            if scene.artifacts.finder_open { want.extend(["src".into(), "src/routes".into(), "src/lib".into(), "test".into(), "tests".into(), "docs".into(), "data".into(), "assets".into(), ".github".into(), ".github/workflows".into()]); }
            for path in want {
                if case == "toast" && scene.artifacts.generation == 0 && !scene.artifacts.finder_open {
                    walk.folder_error = Some((path, ArtifactsError::new("504 Gateway Timeout")));
                } else if let Some(entries) = read(&path) && !entries.is_empty() { walk.folders.set(path, entries); }
            }
            data.walk = walk;
        }
        "many" => {
            data.paths = Resource::failed(ArtifactsError::new("501 Not Implemented"));
            let entry = |name: String, kind| TreeEntry { name, kind, ..TreeEntry::default() };
            let mut root: Vec<TreeEntry> = (0..100).map(|i| entry(format!("dir-{i:03}"), TreeEntryType::Tree)).collect();
            root.push(entry("README.md".into(), TreeEntryType::Blob));
            data.tree = Resource::ready(root.clone());
            let mut walk = FolderWalk::default();
            walk.folders.set("", root);
            let all = scene.pages > 1;
            if scene.artifacts.finder_open {
                for i in 0..if all { 100 } else { 64 } { walk.folders.set(format!("dir-{i:03}"), vec![entry(format!("file-{i:03}.ts"), TreeEntryType::Blob)]); }
            }
            walk.complete = all;
            data.walk = walk;
        }
        "big" if at.file.as_deref().is_some_and(|f| f.ends_with(".ts")) => {
            data.file = Resource::ready(FileData { path: at.file.clone().unwrap_or_default(), file: FileContents { contents: (0..12000).map(|i| format!("const line{i} = {i};")).collect::<Vec<_>>().join("\n") }, size: Some(300_000), ..FileData::default() });
        }
        "stall" => {
            *data = ArtifactsData { repo: data.repo.clone(), refs: data.refs.clone(), ..ArtifactsData::default() };
        }
        "photos" => {
            let person = kumo_rune::artifacts::Person { name: String::new(), email: "maya@example.com".into(), ..Default::default() };
            data.authors.set_direct(&person, Some(kumo_rune::artifacts::Author { avatar_url: Some("x".into()), ..Default::default() }));
        }
        "md" => if at.tab == Tab::Files { data.file = Resource::ready(FileData { path: "README.md".into(), file: FileContents { contents: std::fs::read_to_string("/private/var/folders/54/tnzn8jvj6q5glgyn8lzr55_00000gn/T/opencode/hunt/w/artifacts/sample.md").unwrap_or_default() }, size: Some(900), ..FileData::default() }); }
        "deep" => {
            if let Some(paths) = data.paths.data.as_mut() { paths.push("one/two/three/four/x.ts".into()); }
            if at.file.as_deref() == Some("one/two/three/four/x.ts") {
                data.file = Resource::ready(FileData { path: "one/two/three/four/x.ts".into(), file: FileContents { contents: "const x = 1;".into() }, size: Some(12), ..FileData::default() });
            }
        }
        "toobig" => data.file = Resource::failed(ArtifactsError::new("File too large").status(413)),
        "stale" => {
            data.tokens.error = Some(ArtifactsError::new("503 Service Unavailable"));
        }
        _ => {}
    }
}


#[expect(clippy::too_many_arguments, reason = "the demos share one builder")]
fn demo_artifacts<'a>(
    ui: &'a kumo_rune::Ui,
    scene: &'a DemoScene,
    options: &'a ArtifactsOptions,
    data: &'a ArtifactsData,
    field: fn(&mut crate::State) -> &mut DemoScene,
    key: &str,
    labels: Option<&'a Labels>,
    width: f32,
    window: (f32, f32),
) -> Artifacts<'a, crate::State> {
    let mut artifacts =
        Artifacts::new(ui, &scene.artifacts, data, options, move |s: &mut crate::State| &mut field(s).artifacts)
            .key(key)
            .width(width)
            .viewport_width(window.0)
            .viewport_height(window.1)
            .on_create_repo(move |s, input| {
                field(s).ask(WRITE, Task::Create(input.clone()));
                Ok(None)
            })
            .on_import_repo(move |s, input| {
                field(s).ask(WRITE, Task::Create(input.clone()));
                Ok(None)
            })
            .on_fork_repo(move |s, name, source| {
                field(s).ask(WRITE, Task::Fork(name.to_owned(), source.clone()));
                Ok(None)
            })
            .on_delete_repo(move |s, name, target| {
                field(s).ask(WRITE, Task::Delete(name.to_owned(), target.clone()));
                Ok(None)
            })
            .on_create_token(move |s, scope, target| {
                field(s).ask(SLOW, Task::CreateToken(scope, target.clone()));
                Ok(None)
            })
            .on_revoke_token(move |s, id, target| {
                // The write, then the tokens read again.
                field(s).ask(0.39 + USUAL, Task::Revoke(id.to_owned(), target.clone()));
                Ok(None)
            })
            .on_download(|_, file, tx| download(file, tx))
            .on_keep_searching(move |s: &mut crate::State| field(s).pages = 2)
            .on_load_more(move |s: &mut crate::State| {
                let scene = field(s);
                if scene.replies.is_empty() {
                    scene.ask(if art_case() == "moreslow" { 2.2 } else { USUAL }, Task::More);
                }
            });
    if let Some(labels) = labels {
        artifacts = artifacts.labels(labels);
    }
    artifacts
}

fn french_labels() -> Labels {
    Labels {
        files: "Fichiers".into(),
        delete_confirm_label: "Saisissez le nom complet pour confirmer".into(),
        commits: "Commits".into(),
        tokens: "Jetons".into(),
        clone: "Cloner".into(),
        fork: "Dupliquer".into(),
        find_file: "Trouver un fichier".into(),
        file_actions: "Actions du fichier".into(),
        repository_actions: "Actions du dépôt".into(),
        view: "Affichage".into(),
        preview: "Aperçu".into(),
        show_preview: "Afficher l’aperçu".into(),
        show_code: "Afficher le code".into(),
        lines: |count| format!("{count} ligne{}", if count > 1 { "s" } else { "" }),
        copy_path: "Copier le chemin".into(),
        download: "Télécharger".into(),
        back_to_repositories: "Retour aux dépôts".into(),
        load_more: "Charger plus".into(),
        browse_files: "Parcourir les fichiers".into(),
        browse_files_at: |hash| format!("Parcourir les fichiers à {hash}"),
        all_commits: "Retour".into(),
        agent: "agent".into(),
        no_commits: "Aucun commit".into(),
        files_changed: |count| {
            format!("{count} fichier{} modifié{}", if count > 1 { "s" } else { "" }, if count > 1 { "s" } else { "" })
        },
        file_status: FileStatusLabels {
            added: "Ajouté".into(),
            modified: "Modifié".into(),
            deleted: "Supprimé".into(),
            renamed: "Renommé".into(),
        },
        time_ago: french_time_ago,
        committed: |ago| format!("commit {ago}"),
        ..Labels::default()
    }
}

fn french_time_ago(ms: i64) -> String {
    let minutes = ((now_millis() - ms) as f64 / 60_000.0).round() as i64;
    if minutes < 60 {
        return format!("il y a {minutes} min");
    }
    let hours = (minutes as f64 / 60.0).round() as i64;
    if hours < 48 { format!("il y a {hours} h") } else { format!("il y a {} j", (hours as f64 / 24.0).round() as i64) }
}

fn composed_layout(
    parts: &ArtifactsRepoParts<'_, crate::State>,
    page: &State,
    width: f32,
    wide: bool,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let action = if width < 640.0 {
        parts.menu(k, layer)
    } else {
        parts.clone_button(|button| button.variant(ButtonVariant::Primary).size(Size::Sm), k, layer)
    };
    let left = col()
        .w_full()
        .min_w(0.0)
        .radius(8.0)
        .clip_rounded(8.0)
        .fill(k.base)
        .border(1.0, k.hairline)
        .border_layout()
        .child(parts.header(Some(action), k, layer))
        .child(parts.tabs(k))
        .child(parts.path_bar(k, layer))
        .child(parts.content(k, layer));
    let tab =
        page.composed.artifacts.location.as_ref().and_then(Location::repo).map_or(Tab::Files, |location| location.tab);
    let aside = col()
        .w_full()
        .gap(8.0)
        .radius(8.0)
        .fill(k.elevated)
        .border(1.0, k.hairline)
        .border_layout()
        .padding(16.0)
        .child(Text::new("À propos").bold().build(k))
        .child(Text::new("Une barre latérale à vous, dans le même contexte.").secondary().size(Size::Sm).build(k))
        .child(row().flex_wrap().gap(8.0).child(Badge::new(tab.as_str(), BadgeVariant::Secondary).build(k)))
        .child(parts.fork_button(
            |button| button.variant(ButtonVariant::Outline).label("Dupliquer ce dépôt"),
            k,
            layer,
        ));
    if wide {
        row().w_full().items_stretch().gap(16.0).child(left.grow(1.0)).child(aside.w(256.0).shrink_by(0.0))
    } else {
        col().w_full().gap(16.0).child(left).child(aside)
    }
}

/// What every demo shares: code coloured by the library's own small highlighter.
fn base_options() -> ArtifactsOptions {
    ArtifactsOptions {
        photos: (art_case() == "photos").then(|| {
            let pixels = rune::Pixels::from_rgba(1, 1, vec![249, 115, 22, 255]);
            std::rc::Rc::new(move |_: &str| Some(pixels.clone())) as _
        }),
        highlighter: Some(std::rc::Rc::new(|code, language| {
            CodeLang::from_name(language).map_or_else(Vec::new, |lang| highlight(code, lang))
        })),
        ..ArtifactsOptions::default()
    }
}

fn download(file: &FileData, tx: &mut Tx) {
    if let Some(url) = &file.url {
        let _ = tx.open_url(url);
        return;
    }
    let contents = file.file.contents.clone();
    let name = file.path.rsplit('/').next().unwrap_or(&file.path).to_owned();
    let options = FileDialogOptions { file_name: Some(name), ..FileDialogOptions::new() };
    tx.save_file(options, move |_: &mut crate::State, answer, _| {
        if let Ok(Some(path)) = answer {
            let _ = std::fs::write(path, contents);
        }
    });
}

/// The built-in previews, with Markdown replaced by the app's renderer, HTML,
/// which is off by default, and a checklist for `.todo` files.
fn demo_previews() -> Vec<ArtifactsPreview> {
    let mut list: Vec<ArtifactsPreview> = previews().into_iter().filter(|preview| preview.id != "markdown").collect();
    let mut markdown = builtins().markdown;
    markdown.render = markdown_preview;
    list.push(markdown);
    list.push(builtins().html);
    list.push(
        ArtifactsPreview::new("todo", ArtifactsPreviewMatch::new().extensions(["todo"]), todo_preview)
            .label("Checklist"),
    );
    list
}

/// The app's own Markdown preview: plain text, as the demo shows it, for the README's shapes only.
fn markdown_preview(input: &PreviewInput) -> Result<El, PreviewError> {
    let k = input.theme;
    let body = BASE.lh(24.0);
    let ink = k.text_default;
    let lines: Vec<&str> = input.text.lines().collect();
    let available = (input.width - 48.0).max(0.0);
    let mut blocks: Vec<El> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim_start();
        if line.trim().is_empty() {
            i += 1;
        } else if line.starts_with("```") {
            let mut code: Vec<&str> = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                code.push(lines[i]);
                i += 1;
            }
            i += 1;
            let mono = TextStyle { size: 14.0, ..body }.mono();
            blocks.push(col().w_full().min_w(0.0).children(code.into_iter().map(|l| say(l, mono, ink))));
        } else if let Some(heading) = line.strip_prefix("## ").or_else(|| line.strip_prefix("# ")) {
            blocks.push(md_inline(heading, body, ink, k, input.link));
            i += 1;
        } else if let Some(quote) = line.strip_prefix("> ") {
            blocks.push(md_inline(quote, body, ink, k, input.link));
            i += 1;
        } else if line.starts_with("- [") {
            let mut items: Vec<El> = Vec::new();
            while i < lines.len() {
                let item = lines[i].trim_start();
                let (done, label) = if let Some(label) = item.strip_prefix("- [x] ").or_else(|| item.strip_prefix("- [X] ")) {
                    (true, label)
                } else if let Some(label) = item.strip_prefix("- [ ] ") {
                    (false, label)
                } else {
                    break;
                };
                items.push(native_check(done, k).ml(0.0));
                items.push(say(label, body, ink));
                i += 1;
            }
            blocks.push(col().w_full().min_w(0.0).children(items.chunks(2).map(|pair| {
                row().h(24.0).gap(3.94).items_start().child(pair[0].clone()).child(pair[1].clone())
            })));
        } else if line.starts_with('|') && i + 1 < lines.len() && lines[i + 1].contains("---") {
            let mut rows: Vec<Vec<&str>> = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with('|') {
                let trimmed = lines[i].trim().trim_matches('|');
                rows.push(trimmed.split('|').map(str::trim).collect());
                i += 1;
            }
            rows.remove(1);
            blocks.push(md_table(&rows, available, body, ink, k, input.link));
        } else {
            let mut words: Vec<&str> = vec![lines[i].trim()];
            i += 1;
            while i < lines.len() {
                let next = lines[i].trim_start();
                if next.trim().is_empty()
                    || next.starts_with("```")
                    || next.starts_with("# ")
                    || next.starts_with("## ")
                    || next.starts_with("> ")
                    || next.starts_with("- [")
                    || next.starts_with('|')
                {
                    break;
                }
                words.push(lines[i].trim());
                i += 1;
            }
            blocks.push(md_inline(&words.join(" "), body, ink, k, input.link));
        }
    }
    Ok(el().w_full().min_w(0.0).px(24.0).py(20.0).child(col().w_full().min_w(0.0).children(blocks)))
}

struct MdSeg {
    text: String,
    code: bool,
    href: Option<String>,
}

fn md_segments(text: &str) -> Vec<MdSeg> {
    let mut out: Vec<MdSeg> = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        if let Some(inner) = rest.strip_prefix('`')
            && let Some(end) = inner.find('`')
        {
            out.push(MdSeg { text: inner[..end].to_owned(), code: true, href: None });
            at += end + 2;
        } else if let Some(inner) = rest.strip_prefix('[')
            && let Some(mid) = inner.find("](")
            && let Some(end) = inner[mid + 2..].find(')')
        {
            let href = inner[mid + 2..mid + 2 + end].to_owned();
            for part in md_segments(&inner[..mid]) {
                out.push(MdSeg { href: Some(href.clone()), ..part });
            }
            at += mid + 2 + end + 2;
        } else {
            let next = rest[1..].find(['`', '[']).map(|n| n + 1).unwrap_or(rest.len());
            let plain = &rest[..next];
            if let Some(last) = out.last_mut().filter(|seg| !seg.code && seg.href.is_none()) {
                last.text.push_str(plain);
            } else {
                out.push(MdSeg { text: plain.to_owned(), code: false, href: None });
            }
            at += next;
        }
    }
    out
}

fn md_visible(text: &str) -> String {
    md_segments(text).iter().map(|seg| seg.text.as_str()).collect()
}

fn md_inline(text: &str, font: TextStyle, ink: rune::Color, k: &Theme, link: Option<&LinkHandler>) -> El {
    let segments = md_segments(text);
    let plain = segments.iter().all(|seg| !seg.code && seg.href.is_none());
    if plain {
        let content: String = segments.iter().map(|seg| seg.text.as_str()).collect();
        return say(content, font, ink).wrap();
    }
    let mut content = String::new();
    let mut spans: Vec<Span> = Vec::new();
    let mut boxes: Vec<(std::ops::Range<usize>, SpanBox)> = Vec::new();
    let mut links: Vec<Link> = Vec::new();
    for seg in &segments {
        let start = content.len();
        content.push_str(&seg.text);
        let end = content.len();
        if seg.code {
            spans.push(
                Span::new(start, end)
                    .mono()
                    .size(font.size * 0.875)
                    .weight(500.0)
                    .color(ink),
            );
            boxes.push((
                start..end,
                SpanBox::new()
                    .bg(k.base)
                    .radius(4.0)
                    .pad_x(7.0, 7.0)
                    .pad_y(3.0, 3.25)
                    .border(k.hairline, 1.0),
            ));
        }
        if let Some(href) = &seg.href
            && link.is_some()
        {
            links.push(Link::new(start..end, href.clone()));
        }
    }
    let mut text = rich(content, spans).font(font).color(ink).wrap();
    if !boxes.is_empty() {
        text = text.span_boxes(boxes);
    }
    if !links.is_empty()
        && let Some(handler) = link
    {
        text = text.on_link_handler(handler.clone());
        for item in links {
            text = text.link(item);
        }
    }
    text
}

fn md_table(rows: &[Vec<&str>], available: f32, body: TextStyle, ink: rune::Color, k: &Theme, link: Option<&LinkHandler>) -> El {
    let bold = TextStyle { weight: 700.0, ..body };
    let mut widths = [0.0f32; 2];
    for (index, row) in rows.iter().enumerate() {
        for (column, cell) in row.iter().enumerate().take(2) {
            let visible = md_visible(cell);
            let style = if index == 0 { bold } else { body };
            let width = rune::text::measure(&visible, &[], style, None).0;
            widths[column] = widths[column].max(width);
        }
    }
    let total = (widths[0] + widths[1]).min(available);
    let first = widths[0].min(total);
    let second = (total - first).max(0.0);
    let columns = [first, second];
    let mut out = col().w(total).min_w(0.0);
    for (index, line) in rows.iter().enumerate() {
        let style = if index == 0 { bold } else { body };
        let mut cells = Vec::new();
        for (column, cell) in line.iter().enumerate().take(2) {
            let text = md_inline(cell, style, ink, k, link);
            if index == 0 {
                cells.push(col().w(columns[column]).items_center().child(text));
            } else {
                cells.push(col().w(columns[column]).min_w(0.0).child(text));
            }
        }
        out = out.child(row().w(total).items_center().children(cells));
    }
    out
}

const NATIVE_CHECK: Icon = Icon::svg(
    "native_check",
    r##"<svg viewBox="0 0 13 13" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M2.9 6.6 5.4 9.1 10.2 3.5"/></svg>"##,
);

fn native_check(done: bool, k: &Theme) -> El {
    let (fill, border, tick) = match (k.dark, done) {
        (false, true) => (0xd2d2d2, 0xd2d2d2, Some(0xededed)),
        (false, false) => (0xf8f8f8, 0xd2d2d2, None),
        (true, true) => (0x757575, 0x757575, Some(0x525252)),
        (true, false) => (0x2c2c2c, 0x626262, None),
    };
    let mut box_el = el().size(13.0, 13.0).shrink().mt(4.0).radius(3.0).fill(rune::Color::srgb(fill)).border(1.0, rune::Color::srgb(border)).border_layout();
    if let Some(tick) = tick {
        box_el = box_el.center().child(rune::icon(&NATIVE_CHECK, 13.0).color(rune::Color::srgb(tick)));
    }
    box_el
}

const CHECK_SQUARE_FILL: Icon = Icon::svg(
    "check_square_fill",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M208,32H48A16,16,0,0,0,32,48V208a16,16,0,0,0,16,16H208a16,16,0,0,0,16-16V48A16,16,0,0,0,208,32Zm-34.34,77.66-56,56a8,8,0,0,1-11.32,0l-24-24a8,8,0,0,1,11.32-11.32L112,148.69l50.34-50.35a8,8,0,0,1,11.32,11.32Z"/></svg>"##,
);
const SQUARE: Icon = Icon::svg(
    "square",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M208,32H48A16,16,0,0,0,32,48V208a16,16,0,0,0,16,16H208a16,16,0,0,0,16-16V48A16,16,0,0,0,208,32Zm0,176H48V48H208V208Z"/></svg>"##,
);

/// `[x] done` and `[ ] open` lines as a checklist.
fn todo_preview(input: &PreviewInput) -> Result<El, PreviewError> {
    let k = input.theme;
    let items = input.text.lines().filter_map(|line| {
        let rest = line.trim_start().strip_prefix('[')?;
        let mark = rest.chars().next()?;
        let label = rest.get(1..)?.strip_prefix(']')?;
        let label = label.strip_prefix(char::is_whitespace)?.trim_start();
        matches!(mark, 'x' | 'X' | ' ').then_some((mark != ' ', label))
    });
    Ok(col().w_full().gap(8.0).px(16.0).py(12.0).children(items.map(|(done, label)| {
        let (mark, ink, name) =
            if done { (&CHECK_SQUARE_FILL, k.text_success, "Done") } else { (&SQUARE, k.text_subtle, "Open") };
        let words = say(label, kumo_rune::type_::SM, if done { k.text_subtle } else { k.text_default });
        row()
            .items_center()
            .gap(8.0)
            .child(rune::icon(mark, 16.0).color(ink).label(name))
            .child(if done { words.strike(0, label.len(), None) } else { words })
    })))
}
