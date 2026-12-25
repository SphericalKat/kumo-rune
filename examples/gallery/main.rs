//! Every component, laid out as on Kumo's home page.
//! `cargo run --example gallery` opens the window.

mod cells;

use kumo_rune::{
    DatePickerState, DateValue, PageState, SelectState, SuggestState, TagInputState, Theme, Toast, ToastVariant, Ui,
    toasts, type_,
};
use rune::{App, AppSpec, Cx, El, GridTrack, ScrollSpec, TextEdit, Tx, col, el, text};

pub struct State {
    dark: Option<bool>,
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
    page: PageState,
    slider: (f32, f32),
    date: DatePickerState,
    palette: SuggestState,
    popover_open: bool,
}

fn init() -> State {
    State {
        dark: None,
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
        page: PageState::new(1),
        slider: (25.0, 75.0),
        date: DatePickerState::with_focus(None, DateValue::new(2026, 12, 25).unwrap()),
        palette: SuggestState::default(),
        popover_open: false,
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    while s.toast_pending > 0 {
        s.toast_pending -= 1;
        s.ui.toast(
            Toast::new("Toast created").description("This is a toast notification.").variant(ToastVariant::Warning),
            tx,
        );
        changed = true;
    }
    s.ui.poll(clock, tx) || changed
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(s.dark.unwrap_or(cx.system_dark()));
    let mut layer = Vec::new();
    let columns = match cx.window_width() {
        w if w >= 1400.0 => 4,
        w if w >= 900.0 => 3,
        w if w >= 600.0 => 2,
        _ => 1,
    };
    let side = (cx.window_width() - (columns - 1) as f32) / columns as f32;
    let grid = el().w_full().grid_columns(&vec![GridTrack::fr(1.0); columns]).gap(1.0).fill(k.hairline).children(
        cells::all(s, k, &mut layer).into_iter().map(|(name, body)| {
            let title = text(name).font(rune::TextStyle { weight: 500.0, ..type_::BASE }).color(k.text_subtle);
            el().w_full()
                .h(side)
                .fill(k.canvas)
                .child(title.absolute(16.0, 16.0))
                .child(el().w_full().h_full().padding(32.0).center().child(body))
        }),
    );
    let page = col().w_full().h_full().fill(k.canvas).scroll(ScrollSpec::default()).child(grid);
    toasts(&s.ui, k, &mut layer);
    kumo_rune::root(page, layer)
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
    s.palette.open();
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
    App::new(AppSpec::<State> {
        fonts: type_::FONTS,
        families: type_::FAMILIES,
        scenes: SCENES,
        poll: Some(poll),
        ..AppSpec::new("Kumo for Rune", (1088.0, 800.0), init, view)
    })
    .srgb_blend(true)
    .font_smoothing(rune::FontSmoothing::Off)
    .run();
}
