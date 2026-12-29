//! The Artifacts block, with the demos of its documentation page in order.

use std::collections::BTreeMap;

use kumo_rune::artifacts::{
    ActionResult, Artifacts, ArtifactsData, ArtifactsError, ArtifactsOptions, ArtifactsPreview, ArtifactsPreviewMatch,
    ArtifactsState, ChangeStatus, Commit, CommitDetail, CreateRepoInput, ErrorCode, FileContents,
    FileData, FileStatusLabels, Labels, ListResource, Location, Page, Person, PreviewError, PreviewInput, RefEntry,
    Refs, Repo, RepoLocation, RepoTarget, Resource, Tab, Timestamp, TokenScope, TreeEntry, builtins, find_readme,
    join_path, now_millis, previews,
};
use kumo_rune::type_::BASE;
use kumo_rune::{Badge, BadgeVariant, ButtonVariant, Select, SelectState, Size, Text, Theme, say};
use rune::{
    Color, El, FileDialogOptions, Icon, LayoutHandler, Span, SpanBox, StateAccess, TextStyle, Tx, col, el, rich, row,
};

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
    /// How many times the repository was asked again after a refresh.
    reloads: u32,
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
            reloads: 0,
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
                            if name == "repo" {
                                self.reloads += 1;
                            }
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
    // code: Load States
    load: LoadStates,
    // end
    // code: Hero
    hero: DemoScene,
    // end
    // code: Repository
    repository: ArtifactsState,
    // end
    // code: State
    state_demo: ArtifactsState,
    // end
    // code: Hash
    hash: HashScene,
    // end
    // code: Router Link
    router: ArtifactsState,
    // end
    // code: Composed
    composed: DemoScene,
    // end
    // code: Renderers
    renderers: DemoScene,
    // end
    // code: Links
    links: DemoScene,
    // end
    // code: Refresh
    refresh: DemoScene,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            width: 0.0,
            load: LoadStates { select: SelectState::new(), mode: LoadMode::Ready, artifacts: ArtifactsState::new() },
            hero: DemoScene::new(
                DemoApi::new(DEMO_NAMESPACES[0], DemoMode::Normal),
                RepoLocation::new("agent-checkout-app").namespace(DEMO_NAMESPACES[0]),
            ),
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
            composed: DemoScene::new(
                DemoApi::new("acme-agents", DemoMode::Normal),
                RepoLocation::new("agent-checkout-app").tab(Tab::Commits),
            ),
            renderers: DemoScene::new(
                DemoApi::new("acme-agents", DemoMode::Normal),
                RepoLocation::new("agent-checkout-app").file("data/orders.csv"),
            ),
            refresh: DemoScene::new(
                DemoApi::new("acme-agents", DemoMode::Normal),
                RepoLocation::new("agent-checkout-app"),
            ),
            links: DemoScene::new(
                DemoApi::new(DEMO_NAMESPACES[0], DemoMode::Normal),
                RepoLocation::new("agent-checkout-app").namespace(DEMO_NAMESPACES[0]),
            ),
        }
    }
}

/// Runs the made-up API's waits.
pub fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    let State { hero, composed, renderers, refresh, links, .. } = &mut s.pages.artifacts;
    hero.poll(clock, tx)
        | composed.poll(clock, tx)
        | renderers.poll(clock, tx)
        | refresh.poll(clock, tx)
        | links.poll(clock, tx)
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.artifacts
}

fn demo_options(namespaces: Vec<String>) -> ArtifactsOptions {
    ArtifactsOptions {
        namespaces,
        has_tokens: true,
        has_compare: true,
        has_commit_diff: true,
        can_clone: true,
        can_create: true,
        can_import: true,
        can_fork: true,
        can_delete: true,
        ..ArtifactsOptions::default()
    }
}

fn measure() -> LayoutHandler {
    LayoutHandler::from_erased(|s: StateAccess<'_>, rect: [f32; 4], tx: &mut rune::Tx| {
        let state = state(s.downcast::<crate::State>());
        if (state.width - rect[2]).abs() < 0.01 {
            tx.live_only();
        } else {
            state.width = rect[2];
        }
    })
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Hero | Repository | Load States | State | Hash | Router Link | Composed | Renderers | Links | Refresh
    let window = s.window.get();
    // The first frame comes before the first measure.
    let width = if s.pages.artifacts.width > 0.0 { s.pages.artifacts.width } else { (window.0 - 48.0).max(0.0) };
    // end

    // code: Hero | Composed | Renderers | Links | Refresh
    // `DemoApi`, `DemoMode` and `DEMO_NAMESPACES` are a made-up server:
    // examples/gallery/pages/artifacts_data.rs in the kumo-rune repository.
    // end

    // 0. Hero: the whole block on the made-up API across two namespaces.
    // code: Hero
    let hero_options = demo_options(DEMO_NAMESPACES.iter().map(|ns| (*ns).to_owned()).collect());
    let hero_data = scene_data(&s.pages.artifacts.hero, &hero_options);
    let hero =
        Artifacts::new(&s.ui, &s.pages.artifacts.hero.artifacts, &hero_data, &hero_options, |s: &mut crate::State| {
            &mut s.pages.artifacts.hero.artifacts
        })
        .key("artifacts-hero")
        .width(width)
        .viewport_width(window.0)
        .viewport_height(window.1)
        .on_create_repo(|s, input| {
            s.pages.artifacts.hero.ask(WRITE, Task::Create(input.clone()));
            Ok(None)
        })
        .on_import_repo(|s, input| {
            s.pages.artifacts.hero.ask(WRITE, Task::Create(input.clone()));
            Ok(None)
        })
        .on_fork_repo(|s, name, source| {
            s.pages.artifacts.hero.ask(WRITE, Task::Fork(name.to_owned(), source.clone()));
            Ok(None)
        })
        .on_delete_repo(|s, name, target| {
            s.pages.artifacts.hero.ask(WRITE, Task::Delete(name.to_owned(), target.clone()));
            Ok(None)
        })
        .on_create_token(|s, scope, target| {
            s.pages.artifacts.hero.ask(SLOW, Task::CreateToken(scope, target.clone()));
            Ok(None)
        })
        .on_revoke_token(|s, id, target| {
            // The write, then the tokens read again.
            s.pages.artifacts.hero.ask(0.39 + USUAL, Task::Revoke(id.to_owned(), target.clone()));
            Ok(None)
        })
        .on_download(|_, file, tx| download(file, tx))
        .on_load_more(|s: &mut crate::State| {
            let scene = &mut s.pages.artifacts.hero;
            if scene.replies.is_empty() {
                scene.ask(USUAL, Task::More);
            }
        })
        .build(k, layer)
        .min_h(560.0);
    let hero = col().w_full().on_layout_handler(measure()).child(hero);
    // end

    // 1. Repository: the starter loaders inside one repository.
    // code: Repository
    let repo_options = ArtifactsOptions::default();
    let repo_data = starter_data(s.pages.artifacts.repository.location.as_ref(), "");
    let repository =
        Artifacts::new(&s.ui, &s.pages.artifacts.repository, &repo_data, &repo_options, |s: &mut crate::State| {
            &mut s.pages.artifacts.repository
        })
        .key("artifacts-repository")
        .width(width)
        .viewport_width(window.0)
        .viewport_height(window.1)
        .build(k, layer);
    let repository = col().w_full().on_layout_handler(measure()).child(repository);
    // end

    // 2. Load states: the repository list with ready, loading, failed and empty data.
    // code: Load States
    let select = Select::new(&s.ui, "artifacts-load-select", &s.pages.artifacts.load.select, |s: &mut crate::State| {
        &mut s.pages.artifacts.load.select
    })
    .label("Repository list")
    .size(Size::Sm)
    .width(192.0)
    .option("ready", "Loaded")
    .option("loading", "Loading")
    .option("error", "Failed")
    .option("empty", "Empty")
    .current(Some(s.pages.artifacts.load.mode.id()))
    .on_change(|s: &mut crate::State, id| {
        let load = &mut s.pages.artifacts.load;
        load.mode = LoadMode::from_id(id);
        load.artifacts = ArtifactsState::new();
    })
    .build(k, layer);
    let data = load_data(&s.pages.artifacts);
    let options = ArtifactsOptions { can_create: true, ..ArtifactsOptions::default() };
    let artifacts =
        Artifacts::new(&s.ui, &s.pages.artifacts.load.artifacts, &data, &options, |s: &mut crate::State| {
            &mut s.pages.artifacts.load.artifacts
        })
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
    let load = col().w_full().gap(12.0).on_layout_handler(measure()).child(select).child(artifacts);
    // end

    // 3. State: the starter loaders with the place in plain app state.
    // code: State
    let state_options = ArtifactsOptions { namespaces: vec!["acme-sites".into()], ..ArtifactsOptions::default() };
    let state_data = starter_data(s.pages.artifacts.state_demo.location.as_ref(), "");
    let state_demo =
        Artifacts::new(&s.ui, &s.pages.artifacts.state_demo, &state_data, &state_options, |s: &mut crate::State| {
            &mut s.pages.artifacts.state_demo
        })
        .key("artifacts-state")
        .width(width)
        .viewport_width(window.0)
        .viewport_height(window.1)
        .build(k, layer);
    let state_demo = col().w_full().on_layout_handler(measure()).child(state_demo.min_h(520.0));
    // end

    // 4. Hash: two namespaces, a fork that adds a row, and a message.
    // code: Hash
    let hash_options = ArtifactsOptions {
        namespaces: vec!["alpha".into(), "beta".into()],
        can_fork: true,
        ..ArtifactsOptions::default()
    };
    let hash_data = hash_data(&s.pages.artifacts);
    let hash =
        Artifacts::new(&s.ui, &s.pages.artifacts.hash.artifacts, &hash_data, &hash_options, |s: &mut crate::State| {
            &mut s.pages.artifacts.hash.artifacts
        })
        .key("artifacts-hash")
        .width(width)
        .viewport_width(window.0)
        .viewport_height(window.1)
        .on_fork_repo(|s: &mut crate::State, name, source| {
            let scene = &mut s.pages.artifacts.hash;
            scene.message = format!("Forked {} into {name}", source.repo);
            scene.repos.push(Repo {
                namespace: Some(source.namespace.clone()),
                name: name.to_owned(),
                ..Repo::default()
            });
            scene.artifacts.refresh();
            Ok(Some(Repo { name: name.to_owned(), ..Repo::default() }))
        })
        .build(k, layer);
    let mut hash_col = col().w_full().gap(0.0).on_layout_handler(measure());
    if !s.pages.artifacts.hash.message.is_empty() {
        hash_col = hash_col.child(Text::new(s.pages.artifacts.hash.message.clone()).build(k));
    }
    hash_col = hash_col.child(hash);
    let hash = hash_col;
    // end

    // 5. Router link: a URL shown above the block, parsed into its place.
    // code: Router Link
    let router_options = ArtifactsOptions { namespaces: vec!["acme-sites".into()], ..ArtifactsOptions::default() };
    let router_data = starter_data(s.pages.artifacts.router.location.as_ref(), "");
    let router_url = match &s.pages.artifacts.router.location {
        None => "/repos".to_owned(),
        Some(location) => format!("/repos?{}", kumo_rune::artifacts::format_location(Some(location))),
    };
    let label = "Router URL: ";
    let router_words = rich(
        format!("{label}{router_url}"),
        vec![Span::new(label.len(), label.len() + router_url.len()).mono().color(k.text_default)],
    )
    .font(kumo_rune::type_::SM)
    .color(k.text_subtle);
    let router =
        Artifacts::new(&s.ui, &s.pages.artifacts.router, &router_data, &router_options, |s: &mut crate::State| {
            &mut s.pages.artifacts.router
        })
        .key("artifacts-router")
        .width(width)
        .viewport_width(window.0)
        .viewport_height(window.1)
        .build(k, layer)
        .min_h(520.0);
    let router = col().w_full().gap(12.0).on_layout_handler(measure()).child(router_words).child(router);
    // end

    // 6. Composed: French labels and a custom layout with a sidebar.
    // code: Composed
    let french = french_labels();
    let composed_options = demo_options(Vec::new());
    let composed_data = scene_data(&s.pages.artifacts.composed, &composed_options);
    let wide = window.0 >= 768.0;
    let composed = Artifacts::new(
        &s.ui,
        &s.pages.artifacts.composed.artifacts,
        &composed_data,
        &composed_options,
        |s: &mut crate::State| &mut s.pages.artifacts.composed.artifacts,
    )
    .key("artifacts-composed")
    .width(width)
    .viewport_width(window.0)
    .viewport_height(window.1)
    .on_create_repo(|s, input| {
        s.pages.artifacts.composed.ask(WRITE, Task::Create(input.clone()));
        Ok(None)
    })
    .on_import_repo(|s, input| {
        s.pages.artifacts.composed.ask(WRITE, Task::Create(input.clone()));
        Ok(None)
    })
    .on_fork_repo(|s, name, source| {
        s.pages.artifacts.composed.ask(WRITE, Task::Fork(name.to_owned(), source.clone()));
        Ok(None)
    })
    .on_delete_repo(|s, name, target| {
        s.pages.artifacts.composed.ask(WRITE, Task::Delete(name.to_owned(), target.clone()));
        Ok(None)
    })
    .on_create_token(|s, scope, target| {
        s.pages.artifacts.composed.ask(SLOW, Task::CreateToken(scope, target.clone()));
        Ok(None)
    })
    .on_revoke_token(|s, id, target| {
        // The write, then the tokens read again.
        s.pages.artifacts.composed.ask(0.39 + USUAL, Task::Revoke(id.to_owned(), target.clone()));
        Ok(None)
    })
    .on_download(|_, file, tx| download(file, tx))
    .on_load_more(|s: &mut crate::State| {
        let scene = &mut s.pages.artifacts.composed;
        if scene.replies.is_empty() {
            scene.ask(USUAL, Task::More);
        }
    })
    .labels(&french)
    .repository(move |parts, k, popups| {
        let action = if width < 640.0 {
            parts.menu(k, popups)
        } else {
            parts.clone_button(|button| button.variant(ButtonVariant::Primary).size(Size::Sm), k, popups)
        };
        let left = col()
            .w_full()
            .min_w(0.0)
            .radius(8.0)
            .clip_rounded(8.0)
            .fill(k.base)
            .border(1.0, k.hairline)
            .border_layout()
            .child(parts.header(Some(action), k, popups))
            .child(parts.tabs(k))
            .child(parts.path_bar(k, popups))
            .child(parts.content(k, popups));
        let tab = s
            .pages
            .artifacts
            .composed
            .artifacts
            .location
            .as_ref()
            .and_then(Location::repo)
            .map_or(Tab::Files, |location| location.tab);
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
                popups,
            ));
        if wide {
            row().w_full().items_stretch().gap(16.0).child(left.grow(1.0)).child(aside.w(256.0).shrink_by(0.0))
        } else {
            col().w_full().gap(16.0).child(left).child(aside)
        }
    })
    .build(k, layer)
    .min_h(520.0);
    let composed = col().w_full().on_layout_handler(measure()).child(composed);
    // end

    // 7. Renderers: the built-in previews, HTML and one type of the app's own.
    // code: Renderers
    let mut list: Vec<ArtifactsPreview> = previews().into_iter().filter(|preview| preview.id != "markdown").collect();
    let mut markdown = builtins().markdown;
    markdown.render = std::rc::Rc::new(|input| markdown_preview(input).map(Into::into));
    list.push(markdown);
    list.push(builtins().html);
    list.push(
        ArtifactsPreview::new("todo", ArtifactsPreviewMatch::new().extensions(["todo"]), todo_preview)
            .label("Checklist"),
    );
    let renderers_options = ArtifactsOptions { previews: list, ..demo_options(Vec::new()) };
    let renderers_data = scene_data(&s.pages.artifacts.renderers, &renderers_options);
    let renderers = Artifacts::new(
        &s.ui,
        &s.pages.artifacts.renderers.artifacts,
        &renderers_data,
        &renderers_options,
        |s: &mut crate::State| &mut s.pages.artifacts.renderers.artifacts,
    )
    .key("artifacts-renderers")
    .width(width)
    .viewport_width(window.0)
    .viewport_height(window.1)
    .on_create_repo(|s, input| {
        s.pages.artifacts.renderers.ask(WRITE, Task::Create(input.clone()));
        Ok(None)
    })
    .on_import_repo(|s, input| {
        s.pages.artifacts.renderers.ask(WRITE, Task::Create(input.clone()));
        Ok(None)
    })
    .on_fork_repo(|s, name, source| {
        s.pages.artifacts.renderers.ask(WRITE, Task::Fork(name.to_owned(), source.clone()));
        Ok(None)
    })
    .on_delete_repo(|s, name, target| {
        s.pages.artifacts.renderers.ask(WRITE, Task::Delete(name.to_owned(), target.clone()));
        Ok(None)
    })
    .on_create_token(|s, scope, target| {
        s.pages.artifacts.renderers.ask(SLOW, Task::CreateToken(scope, target.clone()));
        Ok(None)
    })
    .on_revoke_token(|s, id, target| {
        // The write, then the tokens read again.
        s.pages.artifacts.renderers.ask(0.39 + USUAL, Task::Revoke(id.to_owned(), target.clone()));
        Ok(None)
    })
    .on_download(|_, file, tx| download(file, tx))
    .on_load_more(|s: &mut crate::State| {
        let scene = &mut s.pages.artifacts.renderers;
        if scene.replies.is_empty() {
            scene.ask(USUAL, Task::More);
        }
    })
    .build(k, layer)
    .min_h(560.0);
    let renderers = col().w_full().on_layout_handler(measure()).child(renderers);
    // end

    // 8. Links: places get an address through `get_href`. Kept last so the other demo numbers stay.
    // code: Links
    let mut links_options = demo_options(DEMO_NAMESPACES.iter().map(|ns| (*ns).to_owned()).collect());
    links_options.get_href = Some(std::rc::Rc::new(|next| {
        let query = kumo_rune::artifacts::format_location(next);
        format!("/repos?{query}")
    }));
    let links_data = scene_data(&s.pages.artifacts.links, &links_options);
    let links = Artifacts::new(
        &s.ui,
        &s.pages.artifacts.links.artifacts,
        &links_data,
        &links_options,
        |s: &mut crate::State| &mut s.pages.artifacts.links.artifacts,
    )
    .key("artifacts-links")
    .width(width)
    .viewport_width(window.0)
    .viewport_height(window.1)
    .on_create_repo(|s, input| {
        s.pages.artifacts.links.ask(WRITE, Task::Create(input.clone()));
        Ok(None)
    })
    .on_import_repo(|s, input| {
        s.pages.artifacts.links.ask(WRITE, Task::Create(input.clone()));
        Ok(None)
    })
    .on_fork_repo(|s, name, source| {
        s.pages.artifacts.links.ask(WRITE, Task::Fork(name.to_owned(), source.clone()));
        Ok(None)
    })
    .on_delete_repo(|s, name, target| {
        s.pages.artifacts.links.ask(WRITE, Task::Delete(name.to_owned(), target.clone()));
        Ok(None)
    })
    .on_create_token(|s, scope, target| {
        s.pages.artifacts.links.ask(SLOW, Task::CreateToken(scope, target.clone()));
        Ok(None)
    })
    .on_revoke_token(|s, id, target| {
        // The write, then the tokens read again.
        s.pages.artifacts.links.ask(0.39 + USUAL, Task::Revoke(id.to_owned(), target.clone()));
        Ok(None)
    })
    .on_download(|_, file, tx| download(file, tx))
    .on_load_more(|s: &mut crate::State| {
        let scene = &mut s.pages.artifacts.links;
        if scene.replies.is_empty() {
            scene.ask(USUAL, Task::More);
        }
    })
    .build(k, layer)
    .min_h(560.0);
    let links = col().w_full().on_layout_handler(measure()).child(links);
    // end

    // 9. Refresh: the repository reloads every two seconds while the window is visible.
    // code: Refresh
    let refresh_options = demo_options(Vec::new());
    let refresh_data = scene_data(&s.pages.artifacts.refresh, &refresh_options);
    let refresh_block = Artifacts::new(
        &s.ui,
        &s.pages.artifacts.refresh.artifacts,
        &refresh_data,
        &refresh_options,
        |s: &mut crate::State| &mut s.pages.artifacts.refresh.artifacts,
    )
    .key("artifacts-refresh")
    .width(width)
    .viewport_width(window.0)
    .viewport_height(window.1)
    .on_create_repo(|s, input| {
        s.pages.artifacts.refresh.ask(WRITE, Task::Create(input.clone()));
        Ok(None)
    })
    .on_import_repo(|s, input| {
        s.pages.artifacts.refresh.ask(WRITE, Task::Create(input.clone()));
        Ok(None)
    })
    .on_fork_repo(|s, name, source| {
        s.pages.artifacts.refresh.ask(WRITE, Task::Fork(name.to_owned(), source.clone()));
        Ok(None)
    })
    .on_delete_repo(|s, name, target| {
        s.pages.artifacts.refresh.ask(WRITE, Task::Delete(name.to_owned(), target.clone()));
        Ok(None)
    })
    .on_create_token(|s, scope, target| {
        s.pages.artifacts.refresh.ask(SLOW, Task::CreateToken(scope, target.clone()));
        Ok(None)
    })
    .on_revoke_token(|s, id, target| {
        // The write, then the tokens read again.
        s.pages.artifacts.refresh.ask(0.39 + USUAL, Task::Revoke(id.to_owned(), target.clone()));
        Ok(None)
    })
    .on_download(|_, file, tx| download(file, tx))
    .on_load_more(|s: &mut crate::State| {
        let scene = &mut s.pages.artifacts.refresh;
        if scene.replies.is_empty() {
            scene.ask(USUAL, Task::More);
        }
    })
    .refresh_interval(2.0)
    .build(k, layer)
    .min_h(520.0);
    let reloads = Text::new(format!("Reloads: {}", s.pages.artifacts.refresh.reloads)).build(k);
    let refresh = col().w_full().gap(12.0).on_layout_handler(measure()).child(reloads).child(refresh_block);
    // end

    vec![
        ("Hero", hero),
        ("Repository", repository),
        ("Load States", load),
        ("State", state_demo),
        ("Hash", hash),
        ("Router Link", router),
        ("Composed", composed),
        ("Renderers", renderers),
        ("Links", links),
        ("Refresh", refresh),
    ]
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
        Ok(page) => ListResource::ready(page),
        Err(error) => ListResource::failed(error),
    };
    scene.hold_back(&mut data);
    data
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

/// The app's own Markdown preview: plain text, for the README's shapes only.
fn markdown_preview(input: &PreviewInput) -> Result<El, PreviewError> {
    let (k, body, ink) = (input.theme, BASE.lh(24.0), input.theme.text_default);
    let mut lines = input.text.lines().peekable();
    let (mut blocks, mut rows) = (Vec::new(), Vec::new());
    let starts = |line: &str| line.starts_with(['#', '>', '|', '`', '-']);
    while let Some(raw) = lines.find(|l| !l.trim().is_empty()) {
        let line = raw.trim_start();
        if line.starts_with("```") {
            let mono = TextStyle { size: 14.0, ..body }.mono();
            let code = lines.by_ref().take_while(|l| !l.trim_start().starts_with("```")).map(|l| say(l, mono, ink));
            blocks.push(col().w_full().min_w(0.0).children(code));
        } else if let Some(text) =
            line.strip_prefix("## ").or_else(|| line.strip_prefix("# ")).or_else(|| line.strip_prefix("> "))
        {
            blocks.push(md_inline(text, body, ink, k));
        } else if line.starts_with("- [") {
            rows.clear();
            let mut item = line;
            loop {
                let done = item.strip_prefix("- [x] ").or_else(|| item.strip_prefix("- [X] "));
                let (done, label) = if let Some(l) = done {
                    (true, l)
                } else if let Some(l) = item.strip_prefix("- [ ] ") {
                    (false, l)
                } else {
                    blocks.push(say(item, body, ink).wrap());
                    break;
                };
                let (fill, border, tick) = [
                    (0xf8f8f8, 0xd2d2d2, 0),
                    (0xd2d2d2, 0xd2d2d2, 0xededed),
                    (0x2c2c2c, 0x626262, 0),
                    (0x757575, 0x757575, 0x525252),
                ][(k.dark as usize) * 2 + done as usize];
                let mut check = el()
                    .size(13.0, 13.0)
                    .shrink()
                    .mt(4.0)
                    .radius(3.0)
                    .fill(Color::srgb(fill))
                    .border(1.0, Color::srgb(border))
                    .border_layout();
                if tick != 0 {
                    check = check.center().child(rune::icon(&NATIVE_CHECK, 13.0).color(Color::srgb(tick)));
                }
                rows.push(row().h(24.0).gap(3.94).items_start().child(check).child(say(label, body, ink).wrap()));
                let Some(next) = lines.next_if(|l| l.trim_start().starts_with("- [")) else { break };
                item = next.trim_start();
            }
            blocks.push(col().w_full().min_w(0.0).children(rows.clone()));
        } else if line.starts_with('|') && lines.peek().is_some_and(|l| l.contains("---")) {
            let mut table = vec![line.trim().trim_matches('|').split('|').map(str::trim).collect::<Vec<_>>()];
            lines.next();
            while let Some(next) = lines.next_if(|l| l.trim_start().starts_with('|')) {
                table.push(next.trim().trim_matches('|').split('|').map(str::trim).collect::<Vec<_>>());
            }
            blocks.push(md_table(&table, (input.width - 48.0).max(0.0), body, ink, k));
        } else {
            let mut words = vec![line.trim()];
            while let Some(next) = lines.next_if(|l| !l.trim().is_empty() && !starts(l.trim_start())) {
                words.push(next.trim());
            }
            blocks.push(md_inline(&words.join(" "), body, ink, k));
        }
    }
    Ok(el().w_full().min_w(0.0).px(24.0).py(20.0).child(col().w_full().min_w(0.0).children(blocks)))
}
fn md_segments(text: &str) -> Vec<(String, bool)> {
    let (mut out, mut rest) = (Vec::new(), text);
    while let Some(c) = rest.chars().next() {
        if c == '`'
            && let Some(end) = rest[1..].find('`')
        {
            out.push((rest[1..1 + end].to_owned(), true));
            rest = &rest[end + 2..];
        } else if c == '['
            && let Some(mid) = rest.find("](")
            && let Some(end) = rest[mid + 2..].find(')')
        {
            out.extend(md_segments(&rest[1..mid]));
            rest = &rest[mid + 3 + end..];
        } else {
            let next = rest[c.len_utf8()..].find(['`', '[']).map_or(rest.len(), |n| n + c.len_utf8());
            match out.last_mut() {
                Some((last, false)) => last.push_str(&rest[..next]),
                _ => out.push((rest[..next].to_owned(), false)),
            }
            rest = &rest[next..];
        }
    }
    out
}
fn md_inline(text: &str, font: TextStyle, ink: Color, k: &Theme) -> El {
    if !text.contains(['`', '[']) {
        return say(text, font, ink).wrap();
    }
    let (mut content, mut spans, mut boxes) = (String::new(), Vec::new(), Vec::new());
    for (part, code) in md_segments(text) {
        let (start, end) = (content.len(), content.len() + part.len());
        content.push_str(&part);
        if code {
            spans.push(Span::new(start, end).mono().size(font.size * 0.875).weight(500.0).color(ink));
            boxes.push((
                start..end,
                SpanBox::new().bg(k.base).radius(4.0).pad_x(7.0, 7.0).pad_y(3.0, 3.25).border(k.hairline, 1.0),
            ));
        }
    }
    let out = rich(content, spans).font(font).color(ink).wrap();
    if boxes.is_empty() { out } else { out.span_boxes(boxes) }
}
fn md_table(rows: &[Vec<&str>], available: f32, body: TextStyle, ink: Color, k: &Theme) -> El {
    let bold = TextStyle { weight: 700.0, ..body };
    let measure = |text: &str, style: TextStyle| {
        rune::text::measure(&md_segments(text).iter().map(|s| s.0.as_str()).collect::<String>(), &[], style, None).0
    };
    let mut widths = [0.0f32; 2];
    for (row, cells) in rows.iter().enumerate() {
        for (i, cell) in cells.iter().enumerate().take(2) {
            widths[i] = widths[i].max(measure(cell, if row == 0 { bold } else { body }));
        }
    }
    let total = (widths[0] + widths[1]).min(available);
    let columns = [widths[0].min(total), (total - widths[0].min(total)).max(0.0)];
    col().w(total).min_w(0.0).children(rows.iter().enumerate().map(|(index, cells)| {
        let style = if index == 0 { bold } else { body };
        row().w(total).items_center().children(cells.iter().take(2).enumerate().map(|(i, cell)| {
            let text = md_inline(cell, style, ink, k);
            if index == 0 {
                col().w(columns[i]).items_center().child(text)
            } else {
                col().w(columns[i]).min_w(0.0).child(text)
            }
        }))
    }))
}
const NATIVE_CHECK: Icon = Icon::svg(
    "native_check",
    r##"<svg viewBox="0 0 13 13" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M2.9 6.6 5.4 9.1 10.2 3.5"/></svg>"##,
);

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
        row().items_center().gap(8.0).child(rune::icon(mark, 16.0).color(ink).label(name)).child(if done {
            words.strike(0, label.len(), None)
        } else {
            words
        })
    })))
}
