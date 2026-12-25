//! The Artifacts block, with the demos of its documentation page in order.

use kumo_rune::artifacts::{
    Artifacts, ArtifactsData, ArtifactsError, ArtifactsOptions, ArtifactsState, ListResource, Page, Repo,
};
use kumo_rune::{Field, Select, SelectState, Size, Theme};
use rune::{El, LayoutHandler, StateAccess, col};

use super::Demos;
use super::artifacts_data::DemoApi;
use super::artifacts_data::DEMO_NAMESPACES;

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

pub struct State {
    width: f32,
    load_select: SelectState,
    load_mode: LoadMode,
    load: ArtifactsState,
    hero: ArtifactsState,
    hero_api: DemoApi,
    repository: ArtifactsState,
    state_demo: ArtifactsState,
    hash: ArtifactsState,
    router: ArtifactsState,
    composed: ArtifactsState,
    composed_api: DemoApi,
    renderers: ArtifactsState,
    renderers_api: DemoApi,
}

impl Default for State {
    fn default() -> State {
        State {
            width: 1024.0,
            load_select: SelectState::new(),
            load_mode: LoadMode::Ready,
            load: ArtifactsState::new(),
            hero: ArtifactsState::at(Some(
                kumo_rune::artifacts::RepoLocation::new("agent-checkout-app")
                    .namespace(DEMO_NAMESPACES[0])
                    .into(),
            )),
            hero_api: DemoApi::new(DEMO_NAMESPACES[0], super::artifacts_data::DemoMode::Normal),
            repository: ArtifactsState::at(Some(
                kumo_rune::artifacts::RepoLocation::new("docs").into(),
            )),
            state_demo: ArtifactsState::new(),
            hash: ArtifactsState::new(),
            router: ArtifactsState::new(),
            composed: ArtifactsState::at(Some(
                kumo_rune::artifacts::RepoLocation::new("agent-checkout-app")
                    .tab(kumo_rune::artifacts::Tab::Commits)
                    .into(),
            )),
            composed_api: DemoApi::new("acme-agents", super::artifacts_data::DemoMode::Normal),
            renderers: ArtifactsState::at(Some(
                kumo_rune::artifacts::RepoLocation::new("agent-checkout-app")
                    .file("data/orders.csv")
                    .into(),
            )),
            renderers_api: DemoApi::new("acme-agents", super::artifacts_data::DemoMode::Normal),
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.artifacts
}

fn load_data(page: &State) -> ArtifactsData {
    let query = page.load.filter.text.trim().to_lowercase();
    let mut data = ArtifactsData::default();
    data.repos = match page.load_mode {
        LoadMode::Loading => ListResource::loading().fetching(true),
        LoadMode::Error if page.load.generation == 0 => {
            ListResource::failed(ArtifactsError::new("503 Service Unavailable"))
        }
        LoadMode::Empty => ListResource::ready(Page::new(Vec::new())),
        _ => {
            let now = kumo_rune::artifacts::now_millis();
            let repos: Vec<Repo> = [
                ("marketing-site", "The public marketing site", 7_200_000i64),
                ("blog", "Posts, one Markdown file each", 86_400_000i64),
            ]
            .into_iter()
            .filter(|(name, description, _)| {
                query.is_empty()
                    || name.to_lowercase().contains(&query)
                    || description.to_lowercase().contains(&query)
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

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.artifacts;
    vec![
        ("Hero", col()),
        ("Repository", col()),
        ("Load States", load_states(page, &s.ui, k, layer)),
        ("State", col()),
        ("Hash", col()),
        ("Router Link", col()),
        ("Composed", col()),
        ("Renderers", col()),
    ]
}

fn load_states(page: &State, ui: &kumo_rune::Ui, k: &Theme, layer: &mut Vec<El>) -> El {
    let select = Select::new("artifacts-load-select", "Repository list", &page.load_select, |s: &mut crate::State| {
        &mut state(s).load_select
    })
    .size(Size::Sm)
    .width(192.0)
    .option("ready", "Loaded")
    .option("loading", "Loading")
    .option("error", "Failed")
    .option("empty", "Empty")
    .current(Some(page.load_mode.id()))
    .on_change(|s: &mut crate::State, id| {
        let page = state(s);
        page.load_mode = LoadMode::from_id(id);
        page.load = ArtifactsState::new();
    })
    .build(k, layer);
    let field = Field::new("Repository list", select).build(k);
    let data = load_data(page);
    let options = ArtifactsOptions { can_create: true, ..ArtifactsOptions::default() };
    let artifacts = Artifacts::new(ui, &page.load, &data, &options, |s: &mut crate::State| {
        &mut state(s).load
    })
    .key("artifacts-load")
    .width(page.width)
    .on_create_repo(|_s: &mut crate::State, input| {
        Ok(Repo {
            name: input.name.clone(),
            namespace: (!input.namespace.is_empty()).then(|| input.namespace.clone()),
            description: input.description.clone(),
            ..Repo::default()
        })
    })
    .build(k, layer)
    .min_h(280.0);
    let measure = |s: StateAccess<'_>, rect: [f32; 4], _: &mut rune::Tx| {
        let width = rect[2];
        state(s.downcast::<crate::State>()).width = width;
    };
    col()
        .w_full()
        .gap(12.0)
        .on_layout_handler(LayoutHandler::from_erased(measure))
        .child(field)
        .child(artifacts)
}
