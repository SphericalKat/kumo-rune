//! Every component, laid out as on Kumo's home page.
//! `cargo run --example gallery` opens the window.

mod cells;
mod menu_icon;
mod pages;
#[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
mod scroll_physics;
mod search;
mod shell;
mod source;

use std::cell::Cell;

use kumo_rune::{
    DatePickerState, DateValue, Link, PageState, SelectState, SuggestState, TagInputState, Text, Theme, ThemeFamily,
    ThemePreset, Toast, ToastVariant, Ui, toasts, type_,
};
use rune::time::{UNIX_EPOCH, system_now};
use rune::{App, AppSpec, Cursor, Cx, El, GridTrack, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, el, row, text};

pub struct State {
    /// The open page, or nothing for the grid of every component.
    page: Option<String>,
    /// Only this demo, alone in the window, to compare it with the original.
    demo: Option<usize>,
    /// Show pages and the home grid without the documentation shell.
    bare: bool,
    /// The page the browser's address names.
    address: Option<String>,
    /// Whether the navigation panel of a wide window is open.
    panel: bool,
    /// Whether the navigation drawer of a narrow window is open.
    drawer: bool,
    menu_icon: menu_icon::MenuIcon,
    /// Which sidebar groups are open.
    groups: [bool; shell::GROUPS],
    /// Whether the page header has scrolled above the header.
    scrolled: bool,
    search: SuggestState,
    /// The frames until the search closes.
    search_closing: u8,
    /// The page to open in a tab.
    search_tab: Option<&'static str>,
    /// Whether the theme menu is open.
    theme_open: bool,
    pages: pages::States,
    dark: Option<bool>,
    family: ThemeFamily,
    text: TextEdit,
    invalid: TextEdit,
    record: TextEdit,
    area: TextEdit,
    domain: TextEdit,
    secret: TextEdit,
    tags: TagInputState,
    revealed: bool,
    switch: bool,
    checked: bool,
    radio: Option<usize>,
    ui: Ui,
    select: SelectState,
    version: Option<String>,
    autocomplete: SuggestState,
    combobox: SuggestState,
    issue: Option<String>,
    dialog_open: bool,
    dropdown_open: bool,
    collapsible_open: bool,
    layer_dialog_open: bool,
    toast_pending: u32,
    tab: usize,
    pager: PageState,
    slider: (f32, f32),
    today: DateValue,
    date: DatePickerState,
    palette: pages::command_palette::Basic,
    popover_open: bool,
    window: Cell<(f32, f32)>,
    /// Whether the system or the browser asks for less motion.
    reduced_motion: Cell<bool>,
    /// The pixels per point of the screen.
    scale: f32,
}

fn init() -> State {
    let page = std::env::var("GALLERY_PAGE").ok();
    let bare = page.is_some() || std::env::var("GALLERY_BARE").ok().as_deref() == Some("1");
    let demo = std::env::var("GALLERY_DEMO").ok().and_then(|d| d.parse().ok());
    let (family, dark) = match std::env::var("GALLERY_THEME").ok() {
        Some(slug) => {
            if let Some(preset) = ThemePreset::from_slug(&slug) {
                (preset.family(), Some(preset.polarity().is_dark()))
            } else if let Some(fam) = ThemeFamily::from_slug(&slug) {
                (fam, None)
            } else {
                (ThemeFamily::Kumo, None)
            }
        }
        None => (ThemeFamily::Kumo, None),
    };
    #[cfg(target_arch = "wasm32")]
    let (page, demo) = rune::web::current_url().map_or((page, demo), |url| route(&url));
    let today = today();
    State {
        address: page.clone(),
        page,
        demo,
        bare,
        panel: true,
        drawer: false,
        menu_icon: menu_icon::MenuIcon::new(),
        groups: [true; shell::GROUPS],
        scrolled: false,
        search: SuggestState::default(),
        search_closing: 0,
        search_tab: None,
        theme_open: false,
        pages: pages::States::default(),
        dark,
        family,
        text: TextEdit::default(),
        invalid: TextEdit::new("Invalid!"),
        record: TextEdit::default(),
        area: TextEdit::default(),
        domain: TextEdit::new("kumo"),
        secret: TextEdit::new("super-secret-api-key"),
        tags: TagInputState::new(["frontend", "priority"]),
        revealed: false,
        switch: true,
        checked: true,
        radio: Some(0),
        ui: Ui::new(|s: &mut State| &mut s.ui),
        select: SelectState::new(),
        version: None,
        autocomplete: SuggestState::default(),
        combobox: SuggestState::default(),
        issue: None,
        dialog_open: false,
        dropdown_open: false,
        collapsible_open: false,
        layer_dialog_open: false,
        toast_pending: 0,
        tab: 0,
        pager: PageState::new(1),
        slider: (25.0, 75.0),
        today,
        date: DatePickerState::with_focus(None, today),
        palette: Default::default(),
        popover_open: false,
        window: Cell::new((0.0, 0.0)),
        reduced_motion: Cell::new(false),
        scale: 2.0,
    }
}

/// The day it is where the user is.
fn today() -> DateValue {
    let now = system_now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as i64);
    let day = rune::LocalTime::at(now);
    DateValue::new(day.year, day.month as u8, day.day as u8).unwrap()
}

/// The page and the demo an address names: `#switch` is a page, `#switch/0` its first demo alone.
fn route(url: &str) -> (Option<String>, Option<usize>) {
    let place = url.split_once('#').map_or("", |parts| parts.1);
    let (page, demo) = place.split_once('/').unwrap_or((place, ""));
    let page = pages::PAGES.iter().any(|known| known.1 == page).then(|| page.to_owned());
    (page, demo.parse().ok())
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    let mut changed = pages::poll(s, clock, tx) | search::poll(s, tx);
    if s.address != s.page {
        s.address.clone_from(&s.page);
        let _ = tx.push_url(&format!("#{}", s.page.as_deref().unwrap_or_default()));
    }
    s.menu_icon.poll(clock, tx);
    while s.toast_pending > 0 {
        s.toast_pending -= 1;
        s.ui.toast(
            Toast::new("Toast created").description("This is a toast notification.").variant(ToastVariant::Warning),
            tx,
        );
        changed = true;
    }
    s.scale = tx.scale();
    s.ui.poll(clock, tx) || changed
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    s.window.set(cx.window_size());
    s.reduced_motion.set(cx.is_reduced_motion());
    let dark = s.dark.unwrap_or(cx.system_dark());
    let k = s.family.theme(dark);
    let mut layer = Vec::new();
    if let Some(slug) = &s.page {
        let demos = pages::demos(slug, s, k, &mut layer);
        let page = match s.demo {
            Some(i) => el().w_full().h_full().padding(24.0).center().children(demos.into_iter().nth(i).map(|d| d.1)),
            None if s.bare => page(demos, k),
            None => shell::page(s, slug, demos, k, &mut layer),
        };
        if !s.bare {
            search::dialog(s, k, &mut layer);
        }
        toasts(&s.ui, k, &mut layer);
        let layer = if s.bare { layer } else { layer.into_iter().map(shell::site_spacing).collect() };
        return kumo_rune::root_themed(page.fill(k.canvas), layer, k);
    }
    if !s.bare {
        let home = shell::home(s, k, &mut layer);
        search::dialog(s, k, &mut layer);
        toasts(&s.ui, k, &mut layer);
        return kumo_rune::root_themed(home.fill(k.canvas), layer.into_iter().map(shell::site_spacing).collect(), k);
    }
    let columns = match cx.window_width() {
        w if w >= 1400.0 => 4,
        w if w >= 900.0 => 3,
        w if w >= 600.0 => 2,
        _ => 1,
    };
    let side = (cx.window_width() - (columns - 1) as f32) / columns as f32;
    let grid = el().w_full().grid_columns(&vec![GridTrack::fr(1.0); columns]).gap(1.0).fill(k.hairline).children(
        cells::all(s, k, &mut layer).into_iter().map(|(name, body)| {
            let slug = slug(name);
            let title = row()
                .absolute(16.0, 16.0)
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .role("link")
                .label(name)
                .focusable(true)
                .press_on_return()
                .on_press(move |s: &mut State| goto(s, Some(slug.clone())))
                .child(Text::new(name).bold().secondary().build(k).a11y_hidden().group_color(k.text_default));
            el().w_full()
                .h(side)
                .fill(k.canvas)
                .child(title)
                .child(el().w_full().h_full().padding(32.0).center().child(body))
        }),
    );
    let page = col().w_full().h_full().fill(k.canvas).scroll(ScrollSpec::default()).child(grid);
    toasts(&s.ui, k, &mut layer);
    kumo_rune::root_themed(page, layer, k)
}

fn capture_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    s.ui.key_capture(event, tx)
}

/// The keys that work everywhere: Cmd+K or Ctrl+K opens the search, D changes the theme.
fn app_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    let command = event.mods.cmd || event.mods.ctrl;
    let k = matches!(&event.key, Key::Command('k')) || matches!(&event.key, Key::Text(t) if t == "k");
    if command && k && !s.bare {
        search::open(s);
        return true;
    }
    theme_key(s, event, tx)
}

/// D goes from the light theme to the dark one, to the system's, as on Kumo's site.
fn theme_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    let plain = !(event.mods.cmd || event.mods.ctrl || event.mods.alt);
    if !plain || tx.text_focused() || !matches!(&event.key, Key::Text(t) if t.eq_ignore_ascii_case("d")) {
        return false;
    }
    s.dark = match s.dark {
        Some(false) => Some(true),
        Some(true) => None,
        None => Some(false),
    };
    true
}

/// Opens a page, or the home grid when `page` is `None`.
pub(crate) fn goto(s: &mut State, page: Option<String>) {
    // Kumo's site loads a new page on every link, so its drawer shuts; the same holds here.
    s.drawer = false;
    s.scrolled = false;
    s.page = page;
    s.demo = None;
}

/// Opens the home grid and scrolls it to the top. A press on home runs this even when the page is already home.
pub(crate) fn go_home(s: &mut State, tx: &mut Tx) {
    goto(s, None);
    tx.scroll_to_instant("gallery-scroll-home", 0.0, 0.0);
}

/// The demos of one component, one under the other.
fn page(demos: pages::Demos, k: &Theme) -> El {
    let back = Link::action("All components", |s: &mut State| s.page = None).font(type_::SM).build(k);
    let demos = demos.into_iter().map(|(name, demo)| {
        let title = text(name).font(rune::TextStyle { weight: 500.0, ..type_::BASE }).color(k.text_subtle);
        let stage = el().w_full().min_h(120.0).padding(24.0).center().child(demo);
        col().w_full().gap(8.0).child(title).child(stage.radius(8.0).border(1.0, k.hairline).border_layout())
    });
    let list = col().w_full().max_w(736.0).gap(32.0).px(24.0).py(48.0).child(back).children(demos);
    col().w_full().h_full().items_center().scroll(ScrollSpec::default()).child(list)
}

fn slug(name: &str) -> String {
    let mut slug = String::new();
    for (i, c) in name.chars().enumerate() {
        if c == ' ' {
            slug.push('-');
        } else if c.is_ascii_uppercase() {
            if i > 0 {
                slug.push('-');
            }
            slug.push(c.to_ascii_lowercase());
        } else {
            slug.push(c);
        }
    }
    slug
}

fn open_select(s: &mut State) {
    s.select.open();
}

fn open_autocomplete(s: &mut State) {
    s.autocomplete.open();
    s.autocomplete.edit = TextEdit::new("a");
}

fn open_combobox(s: &mut State) {
    s.combobox.open();
}

fn open_dropdown(s: &mut State) {
    s.dropdown_open = true;
}

fn open_popover(s: &mut State) {
    s.popover_open = true;
}

fn open_dialog(s: &mut State) {
    s.dialog_open = true;
}

fn open_layer_dialog(s: &mut State) {
    s.layer_dialog_open = true;
}

fn open_command_palette(s: &mut State) {
    s.palette.palette.open();
}

fn open_toast(s: &mut State) {
    s.toast_pending = 1;
}

fn open_toast3(s: &mut State) {
    s.toast_pending = 3;
}

fn open_collapsible(s: &mut State) {
    s.collapsible_open = true;
}

macro_rules! popup_scenes {
    ($($name:literal => $open:ident),* $(,)?) => {
        &[
            ("light", |s: &mut State| s.dark = Some(false)),
            ("dark", |s: &mut State| s.dark = Some(true)),
            $(
                (concat!($name, "-light"), |s: &mut State| {
                    s.dark = Some(false);
                    $open(s);
                }),
                (concat!($name, "-dark"), |s: &mut State| {
                    s.dark = Some(true);
                    $open(s);
                }),
            )*
        ]
    };
}

type Scene = (&'static str, fn(&mut State));

const SCENES: &[Scene] = popup_scenes!(
    "select" => open_select,
    "autocomplete" => open_autocomplete,
    "combobox" => open_combobox,
    "dropdown" => open_dropdown,
    "popover" => open_popover,
    "dialog" => open_dialog,
    "layer-dialog" => open_layer_dialog,
    "command-palette" => open_command_palette,
    "toast" => open_toast,
    "toast3" => open_toast3,
    "collapsible" => open_collapsible,
);

fn main() {
    #[cfg(debug_assertions)]
    if std::env::var_os("GALLERY_CHECK").is_some() {
        source::check(&init());
    }
    use_browser_svg_font();
    let app = App::new(AppSpec::<State> {
        fonts: type_::FONTS,
        families: type_::FAMILIES,
        scenes: SCENES,
        poll: Some(poll),
        on_key: Some(app_key),
        ..AppSpec::new("Kumo for Rune", (1088.0, 800.0), init, view)
    })
    .on_key_capture(capture_key)
    .on_url_change(|s: &mut State, url, _| {
        let (page, demo) = route(url);
        goto(s, page);
        s.demo = demo;
        s.address.clone_from(&s.page);
    })
    .srgb_blend(true)
    .trackpad_momentum(true)
    .web_trackpad_bounce(true)
    .font_smoothing(rune::FontSmoothing::Off);
    #[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
    let app = app.scroll_physics(scroll_physics::AcceleratedTrackpadPhysics::new());
    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive_home_poll(rt: &mut rune::Runtime<State>, dt: f64) {
        rt.frame(dt);
        let clock = rt.clock();
        rt.update_if(|s, tx| poll(s, clock, tx));
        rt.frame(0.0);
    }

    #[test]
    fn all_gallery_demos_have_matching_code() {
        source::check(&init());
    }

    #[test]
    fn home_gallery_fractional_scroll_commits_zero_times() {
        const DT: f64 = 1.0 / 60.0;
        let mut s = init();
        s.page = None;
        s.bare = false;
        s.demo = None;
        let mut rt = rune::Runtime::new(s, view, (1280.0, 800.0), rune::Env::new(true, 2.0));
        rt.check_live_only(false);
        for _ in 0..12 {
            drive_home_poll(&mut rt, DT);
        }
        rt.pointer_move(640.0, 400.0);
        for _ in 0..2 {
            drive_home_poll(&mut rt, DT);
        }
        // Phase 1: tip-add visibly on screen, staying on Side::Top.
        rt.update(|_, tx| tx.scroll_to_instant("gallery-scroll-home", 0.0, 600.0));
        for _ in 0..6 {
            drive_home_poll(&mut rt, DT);
        }
        let commits0 = rt.stats.commits;
        for _ in 0..10 {
            rt.wheel(640.0, 400.0, -11.37);
            drive_home_poll(&mut rt, DT);
        }
        assert_eq!(
            rt.stats.commits, commits0,
            "fractional scrolling home gallery while tip-add is in view must not commit (commits {} -> {})",
            commits0, rt.stats.commits
        );

        // Phase 2: tip-add completely past the top edge, already settled on Side::Bottom.
        rt.update(|_, tx| tx.scroll_to_instant("gallery-scroll-home", 0.0, 1500.0));
        for _ in 0..6 {
            drive_home_poll(&mut rt, DT);
        }
        let commits1 = rt.stats.commits;
        for _ in 0..10 {
            rt.wheel(640.0, 400.0, -17.63);
            drive_home_poll(&mut rt, DT);
        }
        assert_eq!(
            rt.stats.commits, commits1,
            "fractional scrolling home gallery past tip-add must not commit (commits {} -> {})",
            commits1, rt.stats.commits
        );
    }
}

/// SVG text without a named font is Arial in a browser. Keeps Rune's default when Arial is not installed.
fn use_browser_svg_font() {
    let mut options = rune::SvgRasterOptions::new(4096);
    let mut found = false;
    for path in rune::text::fonts::system_fonts::system_font_files(&["arial"]) {
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("").to_ascii_lowercase();
        if matches!(name.as_str(), "arial.ttf" | "arial bold.ttf" | "arialbd.ttf")
            && let Ok(bytes) = std::fs::read(&path)
        {
            options = options.font_bytes(bytes);
            found = true;
        }
    }
    if found && let Err(error) = rune::ImageCache::set_default_svg_fonts(&options.fallback_family("Arial")) {
        eprintln!("gallery: {error}");
    }
}
