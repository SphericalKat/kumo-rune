use std::collections::HashSet;
use std::rc::Rc;

use rune::{
    Align, Anim, BoolHandler, Color, Cursor, Drag, DragHandler, El, HasPopup, Key, KeyEvent, KeyHandler, LayoutHandler,
    Mods, ScrollSpec, Side, StateAccess, Transition, Tx, TxHandler, col, el, row,
};
use rune_headless::{
    self as headless, Dismiss, FloatingPlacement, Lens, Placement, StrHandler, content_key, scrim_key, trigger_key,
};

use crate::base::Anchor;
use crate::base::{
    On, SHADOW_LG, SHADOW_XS, Size, browser_outline, close_on_outside_press, fade, glyph, on, press_fill_feel, ringed,
    row_fill, row_fill_press, say, still,
};
use crate::field::{FieldError, Label, is_click_release};
use crate::input::metrics;
use crate::loader::SkeletonLine;
use crate::place::{Request, Source, align_shift, frame, place_rect};
use crate::popup::Tooltip;
use crate::popup::inside;
use crate::type_::{BASE, SM, weight};
use crate::ui::{SelectMem, Ui, lens};
use crate::{Button, Theme, icons};

/// One choice of a [`Select`].
pub struct SelectOption {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) content: Option<El>,
    pub(crate) disabled: bool,
    pub(crate) group: Option<String>,
    pub(crate) separator_before: bool,
}

impl SelectOption {
    /// `id` is the value reported to callbacks; `label` is the text shown and searched.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> SelectOption {
        SelectOption {
            id: id.into(),
            label: label.into(),
            content: None,
            disabled: false,
            group: None,
            separator_before: false,
        }
    }

    /// Replaces the row's text with your own element.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Stops choosing this option.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Places this option under a group heading.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Draws a divider before this option.
    pub fn separator_before(mut self) -> Self {
        self.separator_before = true;
        self
    }
}

type RenderValue = Rc<dyn Fn(&[String]) -> String>;
type Highlight = Rc<dyn Fn(StateAccess<'_>, Option<&str>)>;

#[derive(Clone)]
struct OptMeta {
    id: String,
    label: String,
    disabled: bool,
}

/// What the trigger, the options and the keyboard share.
#[derive(Clone)]
struct Wiring {
    key: String,
    state: Lens<headless::SelectState>,
    ui: Option<Lens<Ui>>,
    opts: Rc<Vec<OptMeta>>,
    selected: Rc<Vec<String>>,
    multiple: bool,
    choose: Option<StrHandler>,
    toggle: Option<StrHandler>,
    highlight_on_hover: bool,
    highlight: Option<Highlight>,
    read_only: bool,
    open_change_complete: Option<On<bool>>,
}

impl Wiring {
    fn option_key(&self, i: usize) -> String {
        format!("{}-option-{i}", self.key)
    }

    fn list_key(&self) -> String {
        format!("{}-list", self.key)
    }

    fn selected_index(&self) -> Option<usize> {
        self.opts.iter().position(|o| self.selected.contains(&o.id))
    }

    fn highlight(&self, mut s: StateAccess<'_>) -> Option<usize> {
        let remembered = self.ui.as_ref().and_then(|ui| (ui)(s.reborrow()).selects.get(&self.key).cloned());
        match remembered {
            Some(m) if m.active => m.highlight,
            _ => self.selected_index(),
        }
    }

    fn is_open(&self, s: StateAccess<'_>) -> bool {
        (self.state)(s).is_open()
    }

    fn set_mem(&self, mut s: StateAccess<'_>, f: impl FnOnce(&mut SelectMem)) {
        if let Some(ui) = &self.ui {
            let mem = (ui)(s.reborrow()).selects.entry(self.key.clone()).or_default();
            f(mem);
        }
    }

    /// Whether a point is on the trigger or on the open list.
    fn covers(&self, mut s: StateAccess<'_>, at: [f32; 2]) -> bool {
        let Some(ui) = &self.ui else { return false };
        let mem = (ui)(s.reborrow()).selects.get(&self.key);
        mem.is_some_and(|m| [m.anchor, m.list].into_iter().flatten().any(|r| inside(at, r)))
    }

    fn report(&self, s: StateAccess<'_>, old: Option<usize>, new: Option<usize>) {
        if old == new {
            return;
        }
        if let Some(cb) = &self.highlight {
            let id = new.and_then(|i| self.opts.get(i)).map(|o| o.id.as_str());
            cb(s, id);
        }
    }

    fn highlight_option(&self, mut s: StateAccess<'_>, i: usize) {
        let mut old = None;
        self.set_mem(s.reborrow(), |mem| {
            old = mem.highlight;
            mem.active = true;
            mem.highlight = Some(i);
            mem.typing.clear();
        });
        self.report(s, old, Some(i));
    }

    /// Closes the list when it is open, else opens it, as a press on the trigger does.
    fn press_trigger(&self, mut s: StateAccess<'_>) {
        if (self.state)(s.reborrow()).is_open() {
            self.close(s);
        } else {
            let hl = self.selected_index();
            let ring = self
                .ui
                .as_ref()
                .and_then(|ui| (ui)(s.reborrow()).selects.get(&self.key).map(|mem| mem.keyboard_focus))
                .unwrap_or(false);
            self.open_state(s, hl, ring);
        }
    }

    fn open_state(&self, mut s: StateAccess<'_>, highlight: Option<usize>, by_key: bool) {
        let mut old = None;
        (self.state)(s.reborrow()).open();
        self.set_mem(s.reborrow(), |mem| {
            old = mem.highlight;
            mem.active = true;
            mem.highlight = highlight;
            mem.by_key = by_key;
            mem.typing.clear();
            mem.force_ring = false;
            if !by_key {
                mem.over_trigger = true;
            }
        });
        self.report(s, old, highlight);
    }

    fn close(&self, mut s: StateAccess<'_>) {
        let mut old = None;
        (self.state)(s.reborrow()).close();
        self.set_mem(s.reborrow(), |mem| {
            old = mem.highlight;
            mem.active = false;
            mem.highlight = None;
            mem.list = None;
            mem.by_key = false;
            mem.typing.clear();
        });
        self.report(s, old, None);
    }

    /// Closes after an outside press on the scrim and returns focus to the trigger. The ring shows only when the
    /// keyboard opened or used the list, as in Kumo.
    fn close_outside(&self, mut s: StateAccess<'_>, tx: &mut Tx) {
        let ring = self.used_keys(s.reborrow());
        self.set_mem(s.reborrow(), |mem| mem.force_ring = ring);
        self.close(s);
        tx.focus(self.key.clone(), ring);
    }

    /// Whether the open list was opened with a key or used one. Read this before `close` clears it.
    fn used_keys(&self, mut s: StateAccess<'_>) -> bool {
        self.ui.as_ref().and_then(|ui| (ui)(s.reborrow()).selects.get(&self.key)).is_some_and(|mem| mem.by_key)
    }

    fn open_with_selection(&self, s: StateAccess<'_>, first: bool, last: bool) {
        let count = self.opts.len();
        let highlight = self.selected_index().or_else(|| {
            if count == 0 {
                None
            } else if last {
                Some(count - 1)
            } else if first {
                Some(0)
            } else {
                None
            }
        });
        self.open_state(s, highlight, true);
    }

    fn choose_option(&self, mut s: StateAccess<'_>, i: usize, tx: &mut Tx, by_key: bool) {
        let Some(opt) = self.opts.get(i) else { return };
        if opt.disabled || self.read_only {
            return;
        }
        let id = opt.id.clone();
        if self.multiple {
            self.highlight_option(s.reborrow(), i);
            if let Some(toggle) = &self.toggle {
                toggle(s, &id, tx);
            }
        } else {
            // A choice ends the list with the trigger's ring when the keyboard opened or used the list, as in Kumo.
            let ring = by_key || self.used_keys(s.reborrow());
            self.set_mem(s.reborrow(), |mem| mem.force_ring = ring);
            self.close(s.reborrow());
            if let Some(choose) = &self.choose {
                choose(s, &id, tx);
            }
        }
    }

    fn activate(&self, mut s: StateAccess<'_>, tx: &mut Tx, by_key: bool) {
        let current = self.highlight(s.reborrow());
        let target = current.or_else(|| self.opts.iter().position(|o| !o.disabled));
        if let Some(i) = target {
            self.choose_option(s, i, tx, by_key);
        }
    }

    fn move_to(&self, mut s: StateAccess<'_>, next: usize, tx: &mut Tx) {
        self.highlight_option(s.reborrow(), next);
        let key = self.option_key(next);
        tx.focus(key.clone(), true);
        tx.scroll_into_view_in(self.list_key(), key);
    }

    fn step(&self, mut s: StateAccess<'_>, key: &Key, tx: &mut Tx) -> bool {
        let count = self.opts.len();
        if count == 0 {
            return true;
        }
        let current = self.highlight(s.reborrow());
        let next = match key {
            Key::Down => match current {
                Some(i) if i + 1 < count => i + 1,
                Some(i) => i,
                None => 0,
            },
            Key::Up => match current {
                Some(i) if i > 0 => i - 1,
                Some(i) => i,
                None => count - 1,
            },
            Key::Home => 0,
            Key::End => count - 1,
            _ => return false,
        };
        self.move_to(s, next, tx);
        true
    }

    fn find_match(&self, prefix: &str, start: usize, skip_disabled: bool) -> Option<usize> {
        let count = self.opts.len();
        if count == 0 || prefix.is_empty() {
            return None;
        }
        let needle = prefix.to_lowercase();
        let start = start % count;
        (0..count).map(|k| (start + k) % count).find(|&i| {
            if skip_disabled && self.opts[i].disabled {
                return false;
            }
            self.opts[i].label.to_lowercase().starts_with(&needle)
        })
    }

    fn typing_prefix(&self, mut s: StateAccess<'_>, text: &str, now: f64) -> String {
        let lower = text.to_lowercase();
        let doubled_matches = self.find_match(&format!("{lower}{lower}"), 0, true).is_some();
        let mut prefix = String::new();
        self.set_mem(s.reborrow(), |mem| {
            if !now.is_finite() || !mem.typing_at.is_finite() || now < mem.typing_at || now - mem.typing_at > 0.75 {
                mem.typing.clear();
            }
            if mem.typing == lower && !doubled_matches {
                mem.typing.clear();
            }
            mem.typing.push_str(&lower);
            mem.typing_at = now;
            prefix.clone_from(&mem.typing);
        });
        prefix
    }

    fn open_typeahead(&self, mut s: StateAccess<'_>, text: &str, now: f64, tx: &mut Tx) -> bool {
        let prefix = self.typing_prefix(s.reborrow(), text, now);
        let count = self.opts.len();
        let start =
            self.highlight(s.reborrow()).or_else(|| self.selected_index()).map_or(0, |i| (i + 1) % count.max(1));
        match self.find_match(&prefix, start, true) {
            Some(i) => {
                self.move_to(s, i, tx);
                true
            }
            None => {
                self.set_mem(s, |mem| mem.typing.clear());
                true
            }
        }
    }

    fn closed_typeahead(&self, mut s: StateAccess<'_>, text: &str, now: f64, tx: &mut Tx) -> bool {
        if self.multiple || self.read_only {
            return false;
        }
        let prefix = self.typing_prefix(s.reborrow(), text, now);
        let count = self.opts.len();
        let start = self.selected_index().map_or(0, |i| (i + 1) % count.max(1));
        if let Some(i) = self.find_match(&prefix, start, true) {
            let id = self.opts[i].id.clone();
            if let Some(choose) = &self.choose {
                choose(s, &id, tx);
            }
        } else {
            self.set_mem(s, |mem| mem.typing.clear());
        }
        true
    }

    fn trigger_key(&self, mut s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = ev.mods;
        match &ev.key {
            Key::Enter => {
                self.open_with_selection(s, true, false);
                true
            }
            Key::Text(t) if t == " " => {
                self.open_with_selection(s, true, false);
                true
            }
            Key::Down => {
                self.open_with_selection(s, true, false);
                true
            }
            Key::Up => {
                self.open_with_selection(s, true, true);
                true
            }
            Key::Text(t) if single_char(t) && !mods.ctrl && !mods.alt && !mods.cmd && !mods.logo => {
                self.closed_typeahead(s, t, tx.clock(), tx)
            }
            // Shift+Tab closes an open list and keeps focus on the trigger, as in Kumo.
            Key::Tab if ev.mods.shift && (self.state)(s.reborrow()).is_open() => {
                self.set_mem(s.reborrow(), |mem| mem.force_ring = true);
                self.close(s);
                true
            }
            // Tab closes an open list and still moves focus, as in Kumo.
            Key::Tab => {
                if (self.state)(s.reborrow()).is_open() {
                    self.close(s);
                }
                false
            }
            _ => false,
        }
    }

    /// The focus ring shows from the first key on.
    fn list_key_pressed(&self, mut s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let taken = self.surface_key(s.reborrow(), ev, tx);
        self.set_mem(s, |mem| mem.by_key = true);
        taken
    }

    fn surface_key(&self, mut s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = ev.mods;
        match &ev.key {
            Key::Escape if mods == Mods::default() => {
                self.set_mem(s.reborrow(), |mem| mem.force_ring = true);
                self.close(s);
                true
            }
            Key::Tab if ev.mods.shift => {
                // Shift+Tab closes the list and returns focus to the trigger, as in Kumo.
                self.set_mem(s.reborrow(), |mem| mem.force_ring = true);
                self.close(s);
                tx.focus(self.key.clone(), true);
                true
            }
            Key::Tab => {
                self.set_mem(s.reborrow(), |mem| mem.force_ring = true);
                self.close(s);
                // Tab closes the list and still moves focus, as in Kumo.
                false
            }
            Key::Enter => {
                self.activate(s, tx, true);
                true
            }
            Key::Text(t) if t == " " => {
                self.activate(s, tx, true);
                true
            }
            // Taken, so that the list does not scroll.
            Key::PageUp | Key::PageDown => true,
            Key::Down | Key::Up | Key::Home | Key::End if mods == Mods::default() => self.step(s, &ev.key, tx),
            Key::Text(t) if single_char(t) && !mods.ctrl && !mods.alt && !mods.cmd && !mods.logo => {
                self.open_typeahead(s, t, tx.clock(), tx)
            }
            _ => false,
        }
    }
}

fn single_char(text: &str) -> bool {
    let mut chars = text.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if !c.is_control())
}

/// A dropdown that picks one value, or several, from a list.
/// Your app keeps the open `SelectState` and the chosen ids between frames.
///
/// ```
/// # use kumo_rune::{Select, SelectOption, SelectState, Theme, Ui};
/// struct App { ui: Ui, open: SelectState, chosen: String }
/// let app = App {
///     ui: Ui::new(|s: &mut App| &mut s.ui),
///     open: SelectState::new(),
///     chosen: "dev".into(),
/// };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let _ = Select::new(&app.ui, "env", &app.open, |s: &mut App| &mut s.open)
///     .label("Environment")
///     .options([SelectOption::new("dev", "Development"), SelectOption::new("prod", "Production")])
///     .selected(["dev"])
///     .on_change(|s: &mut App, id| s.chosen = id.to_string())
///     .build(k, &mut layer);
/// ```
pub struct Select<'a> {
    key: String,
    ui: Option<&'a Ui>,
    state: &'a headless::SelectState,
    lens: Lens<headless::SelectState>,
    name: Option<String>,
    label: Option<String>,
    optional: bool,
    label_tooltip: Option<String>,
    placeholder: String,
    size: Size,
    width: Option<f32>,
    loading: bool,
    disabled: bool,
    read_only: bool,
    modal: bool,
    open_change_complete: Option<On<bool>>,
    error: Option<FieldError>,
    description: Option<String>,
    options: Vec<SelectOption>,
    selected: Vec<String>,
    multiple: bool,
    render_value: Option<RenderValue>,
    choose: Option<StrHandler>,
    toggle: Option<StrHandler>,
    highlight_on_hover: bool,
    highlight: Option<Highlight>,
    side: Side,
    align: Align,
    side_offset: f32,
    align_offset: f32,
    anchor: Option<Anchor>,
    align_item_with_trigger: bool,
    bare: bool,
    flat: bool,
    menu_min: Option<f32>,
}

impl<'a> Select<'a> {
    /// `access` reaches the open state in your state. Pass `label` for a visible name, or `name` for a hidden one.
    pub fn new<S: 'static>(
        ui: &'a Ui,
        key: impl Into<String>,
        state: &'a headless::SelectState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut headless::SelectState + 'static,
    ) -> Select<'a> {
        Select {
            key: key.into(),
            ui: Some(ui),
            state,
            lens: lens(access),
            name: None,
            label: None,
            optional: false,
            label_tooltip: None,
            placeholder: String::new(),
            size: Size::Base,
            width: None,
            loading: false,
            disabled: false,
            read_only: false,
            modal: true,
            open_change_complete: None,
            error: None,
            description: None,
            options: Vec::new(),
            selected: Vec::new(),
            multiple: false,
            render_value: None,
            choose: None,
            toggle: None,
            highlight_on_hover: true,
            highlight: None,
            side: Side::Bottom,
            align: Align::Start,
            side_offset: 4.0,
            align_offset: 0.0,
            anchor: None,
            align_item_with_trigger: false,
            bare: false,
            flat: false,
            menu_min: None,
        }
    }

    /// A select whose open state is reached through a type-erased lens.
    pub(crate) fn lensed(
        key: impl Into<String>,
        label: impl Into<String>,
        state: &'a headless::SelectState,
        lens: Lens<headless::SelectState>,
    ) -> Select<'a> {
        Select {
            key: key.into(),
            ui: None,
            state,
            lens,
            name: Some(label.into()),
            label: None,
            optional: false,
            label_tooltip: None,
            placeholder: String::new(),
            size: Size::Base,
            width: None,
            loading: false,
            disabled: false,
            read_only: false,
            modal: true,
            open_change_complete: None,
            error: None,
            description: None,
            options: Vec::new(),
            selected: Vec::new(),
            multiple: false,
            render_value: None,
            choose: None,
            toggle: None,
            highlight_on_hover: true,
            highlight: None,
            side: Side::Bottom,
            align: Align::Start,
            side_offset: 4.0,
            align_offset: 0.0,
            anchor: None,
            align_item_with_trigger: false,
            bare: false,
            flat: false,
            menu_min: None,
        }
    }

    /// The visible name above the trigger. Also names the control for screen readers.
    /// A press on the name focuses the trigger and opens or closes the list.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        if self.name.is_none() {
            self.name = Some(label.clone());
        }
        self.label = Some(label);
        self
    }

    /// The name screen readers read when there is no visible label.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Adds "(optional)" after the label.
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// Shows a tooltip beside the label.
    pub fn label_tooltip(mut self, text: impl Into<String>) -> Self {
        self.label_tooltip = Some(text.into());
        self
    }

    /// Text shown when nothing is selected.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// The trigger height.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The trigger's width. Without it, the trigger fits its text.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// Shows a skeleton and stops input.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Stops opening and choosing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lets people open the list and look through it, but not change the value. Choosing an option does
    /// nothing and the list stays open.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Keeps the rest of the page inert and blocks the pointer while the list is open. Pass `false` to
    /// keep the page usable. The default is `true`, as in Kumo.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Runs with `true` after the list has opened and with `false` after it has closed. The list has no
    /// motion, so this runs once the change has been drawn.
    pub fn on_open_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.open_change_complete = Some(on(f));
        self
    }

    /// Shows an error below the trigger and turns its ring red. Pass text, an [`El`] for rich content, or an
    /// `Option` of either. An empty message shows nothing and does not mark the field invalid.
    pub fn error(mut self, error: impl Into<FieldError>) -> Self {
        self.error = error.into().present();
        self
    }

    /// Helper text below the trigger.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Adds one choice.
    pub fn option(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.options.push(SelectOption::new(id, label));
        self
    }

    /// Adds several choices.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// The id of the chosen option.
    pub fn current(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(|id| vec![id.to_owned()]).unwrap_or_default();
        self
    }

    /// The ids of the chosen options, in the order your data lists them.
    pub fn selected<S: Into<String>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.selected = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Lets people choose more than one option.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Formats the selected ids for the trigger, as Kumo's `renderValue`.
    pub fn render_value(mut self, f: impl Fn(&[String]) -> String + 'static) -> Self {
        self.render_value = Some(Rc::new(f));
        self
    }

    /// Preferred side of the trigger.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// How the list lines up with the trigger.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Distance between the trigger and the list.
    pub fn side_offset(mut self, points: f32) -> Self {
        self.side_offset = points;
        self
    }

    /// Moves the list along the trigger's edge, in points. Positive values move it toward the end.
    pub fn align_offset(mut self, points: f32) -> Self {
        self.align_offset = points;
        self
    }

    /// Places the list against another element, given by its key, or against a rectangle in window points
    /// `[x, y, width, height]`. The trigger still opens and closes the list.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = Some(anchor.into());
        self
    }

    /// Puts the selected option over the trigger, as a native select does.
    pub fn align_item_with_trigger(mut self, on: bool) -> Self {
        self.align_item_with_trigger = on;
        self
    }

    /// Renders the trigger as a quiet toolbar control: no surface, ring or shadow.
    pub fn in_toolbar(mut self) -> Self {
        self.bare = true;
        self
    }

    /// Square corners and a hairline ring, for a select joined to other controls.
    pub(crate) fn flat(mut self) -> Self {
        self.flat = true;
        self
    }

    /// The least width of the list, in place of the trigger's width.
    pub(crate) fn menu_min(mut self, points: f32) -> Self {
        self.menu_min = Some(points);
        self
    }

    /// Runs with the id of the option someone chooses, for a caller that erases the app's state itself.
    pub(crate) fn on_choose_handler(mut self, handler: StrHandler) -> Self {
        self.choose = Some(handler);
        self
    }

    /// Runs with the id of the option someone chooses.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, id, _| f(s.downcast::<S>(), id)));
        self
    }

    /// Runs with the id of the option someone toggles in a multiple select.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.toggle = Some(Rc::new(move |s, id, _| f(s.downcast::<S>(), id)));
        self
    }

    /// Highlights options under the pointer. On by default.
    pub fn highlight_item_on_hover(mut self, on: bool) -> Self {
        self.highlight_on_hover = on;
        self
    }

    /// Runs with the id of the highlighted option, or `None` when no option is highlighted.
    pub fn on_item_highlighted<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.highlight = Some(Rc::new(move |s: StateAccess<'_>, item| f(s.downcast::<S>(), item)));
        self
    }

    /// Draws the select; an open list goes into `layer`.
    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let key = self.key.clone();
        let selected: Rc<Vec<String>> = Rc::new(self.selected.clone());
        let opts: Rc<Vec<OptMeta>> = Rc::new(
            self.options
                .iter()
                .map(|o| OptMeta { id: o.id.clone(), label: o.label.clone(), disabled: o.disabled })
                .collect(),
        );
        let selected_set: Option<HashSet<&str>> =
            (selected.len() > 1).then(|| selected.iter().map(String::as_str).collect());
        let is_id_selected = |id: &str| match &selected_set {
            Some(set) => set.contains(id),
            None => selected.first().is_some_and(|s| s == id),
        };
        let selected_index = opts.iter().position(|o| is_id_selected(&o.id));
        let off = self.disabled || self.loading;
        let open = self.state.is_open() && !off;
        let ui_handle = self.ui;
        let remembered = ui_handle.and_then(|ui| ui.selects.get(&key));
        let pointer_focus = remembered.is_some_and(|m| m.pointer_focus) && !off;
        let keyboard_focus = remembered.is_some_and(|m| m.keyboard_focus) && !off;
        let initial_ring = remembered.is_some_and(|m| m.keyboard_focus || m.by_key);
        let highlight = if open {
            match remembered {
                Some(m) if m.active => m.highlight,
                _ => selected_index,
            }
        } else {
            None
        };
        let anchor_rect = remembered.and_then(|m| m.anchor);
        // Kumo's list is at least as wide as its anchor. The width of an anchor by key is read from the layout.
        let anchor_width = match &self.anchor {
            Some(Anchor::Rect(rect)) => Some(rect[2]),
            Some(Anchor::Key(_)) => remembered.and_then(|m| m.element).map(|r| r[2]).or(self.width),
            None => anchor_rect.map(|r| r[2]).or(self.width),
        };
        let name = self.name.clone().or_else(|| self.label.clone()).unwrap_or_else(|| self.placeholder.clone());
        let wiring = Wiring {
            open_change_complete: self.open_change_complete.clone(),
            key: key.clone(),
            state: self.lens.clone(),
            ui: ui_handle.map(|ui| Rc::clone(&ui.lens)),
            opts: opts.clone(),
            selected: selected.clone(),
            multiple: self.multiple,
            read_only: self.read_only,
            choose: self.choose.clone(),
            toggle: self.toggle.clone(),
            highlight_on_hover: self.highlight_on_hover,
            highlight: self.highlight.clone(),
        };

        let (h, pad, _, radius, font) = metrics(self.size);
        let font = if h > 30.0 { font.lh(20.0) } else { font };
        let (gap, chevron) = match self.size {
            Size::Xs => (4.0, 12.0),
            Size::Sm => (4.0, 14.0),
            Size::Base => (6.0, 16.0),
            Size::Lg => (8.0, 18.0),
        };
        let has_selection = !selected.is_empty();
        let is_placeholder = !has_selection && (self.render_value.is_none() || !self.multiple);
        let words = if let Some(render) = &self.render_value {
            if !has_selection && !self.multiple { self.placeholder.clone() } else { render(&selected) }
        } else if has_selection {
            if self.multiple {
                opts.iter().filter(|o| is_id_selected(&o.id)).map(|o| o.label.clone()).collect::<Vec<_>>().join(", ")
            } else {
                opts.iter().find(|o| is_id_selected(&o.id)).map(|o| o.label.clone()).unwrap_or_default()
            }
        } else {
            self.placeholder.clone()
        };
        let ink = if off {
            fade(k.text_default, 0.7)
        } else if is_placeholder {
            k.text_placeholder
        } else {
            k.text_default
        };
        let invalid = self.error.is_some();
        let ring_color = if invalid {
            k.danger
        } else if pointer_focus {
            k.focus_soft()
        } else {
            k.line
        };

        let mut trigger = still(row())
            .h(h)
            .items_center()
            .justify_between()
            .gap(gap)
            .px(pad)
            .unselectable()
            .cursor(if off { Cursor::NotAllowed } else { Cursor::Pointer })
            .role("combobox")
            .label(name.clone())
            .expanded(open)
            .has_popup(HasPopup::Listbox);
        if open {
            trigger = trigger.controls(content_key(&key));
        }
        if self.loading {
            trigger = trigger.child(row().w(128.0).shrink().child(SkeletonLine::new().key(&self.key).build(k)));
        } else {
            trigger = trigger.child(say(words, font, ink).truncate().shrink());
        }
        trigger = trigger.child(glyph(&icons::CARET_UP_DOWN, chevron, k.text_subtle));
        trigger = trigger.focus_ring(2.0, -2.0, if invalid { k.danger } else { k.brand });
        if keyboard_focus {
            trigger = trigger.focus_ring_always();
        }
        // The scrim takes the pointer from the trigger while the list is open.
        let hovered = open && remembered.is_some_and(|m| m.over_trigger);
        if self.bare {
            trigger = if self.disabled { trigger.layer_opacity(0.5) } else { trigger };
            trigger = if off { trigger } else { press_fill_feel(trigger.hover_fill(k.tint), k.interact) };
        } else {
            let edge = if self.flat { k.hairline } else { ring_color };
            let corner = if self.flat { 0.0 } else { radius };
            trigger = trigger.radius(corner).fill(if off { fade(k.control, 0.5) } else { k.control });
            trigger = SHADOW_XS.iter().fold(trigger.shadow_outside(), |e, shadow| e.box_shadow(*shadow));
            // The keyboard's ring takes the place of the border.
            trigger = trigger.child(
                el().pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
                    .radius(if self.flat { 0.0 } else { corner + 1.0 })
                    .border(1.0, if keyboard_focus { Color::TRANSPARENT } else { edge })
                    .focus_border(Color::TRANSPARENT)
                    .inert(),
            );
            trigger = if self.disabled { trigger.layer_opacity(0.5) } else { trigger };
            trigger = if off { trigger } else { press_fill_feel(trigger.hover_fill(k.tint), k.interact) };
        }
        if hovered {
            trigger = trigger.fill(k.tint);
        }
        let over = wiring.clone();
        trigger = trigger.on_hover_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
            let mut changed = false;
            let mut active = false;
            over.set_mem(s.reborrow(), |mem| {
                active = mem.active;
                if !mem.active && mem.over_trigger != on {
                    mem.over_trigger = on;
                    changed = true;
                }
            });
            if !open || active || !changed {
                tx.live_only();
            }
        }));
        if off {
            trigger = trigger.focusable(false).disabled(true);
        } else {
            trigger = trigger.focusable(true).press_on_down();
            let press = wiring.clone();
            trigger = trigger.on_press(TxHandler::from_erased(move |s, _tx| press.press_trigger(s)));
            let keys = wiring.clone();
            trigger = trigger.on_key_handler(KeyHandler::from_erased(move |s, ev, tx| keys.trigger_key(s, ev, tx)));
            let focus = wiring.clone();
            trigger = trigger.on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
                let force = focus
                    .ui
                    .as_ref()
                    .is_some_and(|ui| (ui)(s.reborrow()).selects.get(&focus.key).is_some_and(|mem| mem.force_ring));
                let keyboard = on && (tx.focus_visible() || force);
                let pointer = on && !keyboard;
                focus.set_mem(s.reborrow(), |mem| {
                    mem.pointer_focus = pointer;
                    mem.keyboard_focus = keyboard;
                    if on {
                        mem.force_ring = false;
                    }
                });
            }));
        }
        if self.ui.is_some() {
            let measure = wiring.clone();
            let is_open = open;
            trigger = trigger.on_layout_handler(LayoutHandler::from_erased(move |mut s, rect, tx| {
                let mut changed = false;
                if let Some(ui) = &measure.ui {
                    let mem = (ui)(s.reborrow()).selects.entry(measure.key.clone()).or_default();
                    if mem.anchor != Some(rect) {
                        mem.anchor = Some(rect);
                        changed = true;
                    }
                }
                if !is_open || !changed {
                    tx.live_only();
                }
            }));
        }
        if let Some(width) = self.width {
            trigger = trigger.w(width);
        }

        let trigger = trigger.read_only(self.read_only);
        let anchor_key = trigger_key(&key);
        let mut anchor = row().key(anchor_key.clone()).child(trigger);
        if let (Some(Anchor::Key(element)), Some(ui)) = (&self.anchor, wiring.ui.clone()) {
            let (element, key) = (element.clone(), wiring.key.clone());
            let is_open = open;
            anchor = anchor.on_layout_any(move |_, tx| {
                let (ui, key) = (Rc::clone(&ui), key.clone());
                tx.read_layout_erased(element.clone(), move |mut s, rect, tx| {
                    let mut changed = false;
                    if let Some(r) = rect {
                        let mem = (ui)(s.reborrow()).selects.entry(key.clone()).or_default();
                        if mem.element != Some(r) {
                            mem.element = Some(r);
                            changed = true;
                        }
                    }
                    if !is_open || !changed {
                        tx.live_only();
                    }
                });
                tx.live_only();
            });
        }

        let mut body = col().w_fit().gap(8.0);
        if let Some(text) = &self.label {
            let mut label = Label::new(text.clone());
            if self.optional {
                label = label.optional();
            }
            if let Some(tip) = &self.label_tooltip {
                let info = Button::icon_only(&icons::INFO, k.words.label_tooltip)
                    .size(Size::Xs)
                    .ghost()
                    .icon_size(14.0)
                    .build(k);
                if let Some(ui) = ui_handle {
                    let tip_key = format!("{key}-label-tooltip");
                    let trigger = Tooltip::new(ui, tip_key, tip.clone()).build(info, k, layer);
                    label = label.trailing(trigger);
                }
            }
            let label = label.build(k).unselectable();
            let label = if off {
                label
            } else {
                let press = wiring.clone();
                let anchor_key = anchor_key.clone();
                label.role("label").w_fit().touch_drag_axis(true).on_drag_handler(DragHandler::from_erased(
                    move |s, d: &mut Drag, tx| {
                        if is_click_release(d) {
                            tx.focus(anchor_key.clone(), false);
                            press.press_trigger(s);
                        } else {
                            tx.live_only();
                        }
                    },
                ))
            };
            body = body.child(label);
        }
        body = body.child(anchor);
        let small = SM.lh(13.0 * 1.375);
        if let Some(error) = self.error {
            body = body.child(match error {
                FieldError::Content(content) => content.role("alert"),
                FieldError::Text(text) => say(text, small, k.text_danger).role("alert").wrap(),
                FieldError::Empty => unreachable!("present() drops empty errors"),
            });
        } else if let Some(description) = &self.description {
            body = body.child(say(description.clone(), small, k.text_subtle).wrap());
        }

        if !open {
            return body;
        }

        let panel_key = content_key(&key);
        let list_key = wiring.list_key();
        let count = self.options.len();
        let mut rows = col().w_full();
        let mut group_name: Option<String> = None;
        let mut group_el: Option<El> = None;
        for (i, opt) in self.options.into_iter().enumerate() {
            if opt.group != group_name {
                if let Some(el) = group_el.take() {
                    rows = rows.child(el);
                }
                group_name = opt.group.clone();
                if opt.separator_before {
                    rows = rows.child(separator(k));
                }
                if let Some(name) = &group_name {
                    let heading =
                        row().px(14.0).py(6.0).child(say(name.clone(), weight(SM, 600.0), k.text_subtle).a11y_hidden());
                    group_el = Some(col().w_full().role("group").child(heading));
                }
            } else if opt.separator_before {
                let sep = separator(k);
                if let Some(el) = group_el.take() {
                    group_el = Some(el.child(sep));
                } else {
                    rows = rows.child(sep);
                }
            }

            let is_selected = is_id_selected(&opt.id);
            let is_highlighted = highlight == Some(i);
            let disabled = opt.disabled;
            let base = row()
                .mx(6.0)
                .px(8.0)
                .py(6.0)
                .radius(4.0)
                .gap(8.0)
                .items_center()
                .justify_between()
                .unselectable()
                .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer });
            let mut line = if disabled {
                row_fill(base, is_highlighted, k.tint, Anim::INSTANT)
            } else {
                row_fill_press(base, is_highlighted, k.tint, k.interact, Anim::INSTANT)
            };
            let content = match opt.content {
                Some(content) => content.a11y_hidden(),
                None => say(opt.label.clone(), BASE, k.text_default).a11y_hidden(),
            };
            line = line.child(content);
            if is_selected {
                line = line.child(glyph(&icons::CHECK, 14.0, k.text_default));
            }
            if disabled {
                line = line.layer_opacity(0.5);
            }
            line = line
                .key(wiring.option_key(i))
                .role("option")
                .label(opt.label)
                .checked(is_selected)
                .aria_disabled(disabled)
                .position_in_set(i + 1, count)
                .focusable(true)
                .tab_index(-1)
                .focus_ring(2.0, -2.0, k.brand);
            if disabled {
                line = line.keyboard_focus_only().on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
            } else {
                let press = wiring.clone();
                line = line.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if !press.highlight_on_hover && press.highlight(s.reborrow()) != Some(i) {
                        press.highlight_option(s.reborrow(), i);
                    }
                    press.choose_option(s.reborrow(), i, tx, false);
                }));
                let hover = wiring.clone();
                let row_key = wiring.option_key(i);
                let list_panel = panel_key.clone();
                line = line.on_hover_change_handler(BoolHandler::from_erased(move |mut s, inside, tx| {
                    let mut ring = false;
                    if inside {
                        if hover.highlight_on_hover {
                            hover.highlight_option(s.reborrow(), i);
                            hover.set_mem(s.reborrow(), |mem| ring = mem.by_key);
                            tx.focus(row_key.clone(), ring);
                        } else {
                            tx.live_only();
                        }
                    } else if hover.highlight_on_hover
                        && hover.is_open(s.reborrow())
                        && hover.highlight(s.reborrow()) == Some(i)
                    {
                        let over_other =
                            tx.hovered().is_some_and(|k| k.contains("-option-") && !k.ends_with(row_key.as_str()));
                        if !over_other {
                            let mut old = None;
                            hover.set_mem(s.reborrow(), |mem| {
                                old = mem.highlight;
                                mem.highlight = None;
                                ring = mem.by_key;
                            });
                            hover.report(s.reborrow(), old, None);
                            tx.focus(list_panel.clone(), ring);
                        } else {
                            tx.live_only();
                        }
                    } else {
                        tx.live_only();
                    }
                }));
            }
            let focus = wiring.clone();
            line = line.on_focus_change_handler(BoolHandler::from_erased(move |mut s, on, tx| {
                if on {
                    focus.highlight_option(s.reborrow(), i);
                } else {
                    tx.live_only();
                }
            }));
            if highlight == Some(i) && open {
                line = line.autofocus();
                if initial_ring {
                    line = line.focus_ring_always();
                }
            }
            if let Some(el) = group_el.take() {
                group_el = Some(el.child(line));
            } else {
                rows = rows.child(line);
            }
        }
        if let Some(el) = group_el.take() {
            rows = rows.child(el);
        }

        let list = col()
            .w_full()
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .scroll_margin(8.0)
            .key(list_key.clone())
            .child(rows);
        let mut surface = ringed(col().shrink().min_h(0.0).radius(8.0).fill(k.base).py(6.0), 1.0, k.line, SHADOW_LG)
            .key(panel_key)
            .role("listbox")
            .label(name)
            .focus_return(&anchor_key)
            .focusable(true)
            .no_focus_ring()
            .multiselectable(self.multiple)
            .read_only(self.read_only)
            .instant_entrances()
            .child_exit(Transition::none())
            .transition(Transition::none())
            .on_hover_change_any(|_, tx| tx.live_only())
            .child(list);
        let min_width = match self.menu_min {
            Some(points) => Some(points),
            None => anchor_width.or_else(|| Some(self.width.unwrap_or(0.0).max(144.0))),
        };
        if let Some(width) = min_width {
            surface = surface.min_w(width);
        }
        if highlight.is_none() {
            surface = surface.autofocus();
            if remembered.is_some_and(|m| m.by_key) {
                surface = browser_outline(surface, 8.0, true, k);
            }
        }
        if let Some(i) = highlight {
            let scope = list_key;
            let target = wiring.option_key(i);
            surface = surface.child(
                el().key("reveal")
                    .role("none")
                    .size(0.0, 0.0)
                    .pin(Some(0.0), None, None, Some(0.0))
                    .transition(Transition::none())
                    .inert()
                    .a11y_hidden()
                    .on_mount_handler(TxHandler::any(move |tx| {
                        tx.scroll_into_view_in(scope.clone(), target.clone());
                        tx.live_only();
                    })),
            );
        }
        let list_rect = wiring.clone();
        surface = surface.on_layout_handler(LayoutHandler::from_erased(move |s, rect, tx| {
            let mut changed = false;
            list_rect.set_mem(s, |mem| {
                if mem.list != Some(rect) {
                    mem.list = Some(rect);
                    changed = true;
                }
            });
            if !changed {
                tx.live_only();
            }
        }));
        // Focus that leaves the list, such as by Tab, closes it. Focus that moves between its rows does not.
        let (left, panel, rows) = (wiring.clone(), content_key(&key), format!("{}-option-", wiring.key));
        let left_panel = panel.clone();
        surface = surface.on_focus_lost_handler(TxHandler::from_erased(move |s, tx| {
            let inside = tx.focused().is_some_and(|f| f == left_panel || f.starts_with(rows.as_str()));
            if !inside {
                left.close(s);
            } else {
                tx.live_only();
            }
        }));
        let keys = wiring.clone();
        surface = surface.on_key_handler(KeyHandler::from_erased(move |s, ev, tx| keys.list_key_pressed(s, ev, tx)));

        let close = wiring.clone();
        let on_dismiss = TxHandler::from_erased(move |mut s, _| close.close(s.reborrow()));
        let outside_press = {
            let outside = wiring.clone();
            TxHandler::from_erased(move |s, tx| outside.close_outside(s, tx))
        };
        let place = ListPlace {
            side: self.side,
            align: self.align,
            gap: self.side_offset,
            align_offset: self.align_offset,
            margin: 5.0,
            anchor: self.anchor.clone(),
        };
        // The surface exists only while the list is open, so its mount and unmount are the open and close changes.
        // A modal list takes focus on open, so the trigger shows no ring. The highlighted row gets it, with its ring after
        // a key, and the list itself only when no row is highlighted.
        // Without a `Ui`, no memory says how the list opened, so the ring of the trigger decides.
        let opened_by_key = remembered.map(|m| m.by_key);
        let has_row = highlight.is_some();
        let (modal, focus) = (self.modal, highlight.map_or_else(|| panel.clone(), |i| wiring.option_key(i)));
        let (open, shut) = (wiring.open_change_complete.clone(), wiring.open_change_complete.clone());
        surface = surface
            .on_mount_handler(TxHandler::from_erased(move |s, tx| {
                if modal {
                    let ring = has_row && opened_by_key.unwrap_or_else(|| tx.focus_visible());
                    tx.focus(focus.clone(), ring);
                }
                if let Some(done) = &open {
                    done(true).call(s, tx);
                }
            }))
            .on_unmount_handler(TxHandler::from_erased(move |s, tx| {
                if let Some(done) = &shut {
                    done(false).call(s, tx);
                }
            }));
        let mut surface = if self.modal {
            // Focus starts in the list, so the trigger shows no ring. The scrim takes outside presses.
            Dismiss::outside_only_handler(scrim_key(&key), outside_press).mount_anchored(
                surface,
                place.key(&anchor_key),
                layer,
            )
        } else {
            // A non-modal list closes on an outside press but does not stop it, so the page under it gets the press.
            let (covers, close) = (wiring.clone(), wiring.clone());
            let surface =
                close_on_outside_press(surface, move |s, at| !covers.covers(s, at), move |s, _| close.close(s));
            Dismiss::escape_only_handler(on_dismiss).mount_anchored(surface, place.key(&anchor_key), layer)
        };
        let room = |y: f32, h: f32| {
            let window = rune::memo::window_size().map_or(f32::INFINITY, |(_, h)| h);
            (window - y - h).max(y) - self.side_offset - 5.0
        };
        if self.align_item_with_trigger
            && let Some(rect) = anchor_rect
        {
            let [ax, ay, _, ah] = rect;
            let row_height = 33.0;
            let index = selected_index.or(highlight).unwrap_or(0);
            let x = ax + pad - 14.0;
            let y = ay + ah / 2.0 - 6.0 - index as f32 * row_height - row_height / 2.0;
            // Kumo caps the list at the room under the trigger, though it lies over the trigger.
            let room = room(ay, ah);
            surface = surface
                .max_h(room.max(0.0))
                .anchored_rect([x, y, 0.0, 0.0], Side::Bottom, Align::Start, 0.0)
                .anchored_margin(0.0)
                .anchored_flip(false)
                .anchored_flip_align(false)
                .anchored_margin(5.0);
        } else {
            // Rune rounds the room for a list that does not fit down to whole points, so the exact room is set here.
            if let Some([_, y, _, h]) = anchor_rect.filter(|_| matches!(self.side, Side::Top | Side::Bottom)) {
                surface = surface.max_h((room(y, h) - 0.01).max(0.0));
            }
            surface = place.apply(surface, &anchor_key, &content_key(&key), |p| p);
        }
        layer.push(surface);
        // The open list is modal and takes the pointer from the page. Kumo's backdrop has a hole over the trigger.
        if let Some([x, y, w, h]) = anchor_rect.filter(|_| self.modal && !self.align_item_with_trigger) {
            let (over, close) = (wiring.clone(), wiring.clone());
            layer.push(
                el().key(format!("{key}-over"))
                    .size(w, h)
                    .anchored_rect([x, y, w, 0.0], Side::Bottom, Align::Start, 0.0)
                    .anchored_margin(0.0)
                    .anchored_scope(content_key(&key))
                    .cursor(Cursor::Pointer)
                    .a11y_hidden()
                    .on_hover_change_handler(BoolHandler::from_erased(move |s, on, _| {
                        over.set_mem(s, |mem| mem.over_trigger = on);
                    }))
                    .press_on_down()
                    .on_press(TxHandler::from_erased(move |s, _| close.close(s))),
            );
        }
        body
    }
}

/// Places a list beside its anchor with Kumo's side, align, gap and cross-axis offset.
#[derive(Clone)]
pub(crate) struct ListPlace {
    pub(crate) side: Side,
    pub(crate) align: Align,
    pub(crate) gap: f32,
    pub(crate) align_offset: f32,
    pub(crate) margin: f32,
    pub(crate) anchor: Option<Anchor>,
}

impl Default for ListPlace {
    fn default() -> ListPlace {
        ListPlace { side: Side::Bottom, align: Align::Start, gap: 4.0, align_offset: 0.0, margin: 5.0, anchor: None }
    }
}

impl ListPlace {
    /// The element the list is attached to: the anchor element if one is set, else `trigger`.
    pub(crate) fn key<'a>(&'a self, trigger: &'a str) -> &'a str {
        match &self.anchor {
            Some(Anchor::Key(key)) => key,
            _ => trigger,
        }
    }

    fn request(&self) -> Request {
        Request {
            side: self.side,
            align: self.align,
            gap: self.gap,
            margin: self.margin,
            align_offset: self.align_offset,
            contain: true,
            beside: false,
            arrow: false,
        }
    }

    /// Places the list with the same placement as popups. `content` is the list's key and `tune` adds options such
    /// as `fit`. Before the first layout, Rune places the list and only the align offset moves it.
    pub(crate) fn apply(
        &self,
        surface: El,
        trigger: &str,
        content: &str,
        tune: impl FnOnce(FloatingPlacement) -> FloatingPlacement,
    ) -> El {
        let source = match &self.anchor {
            Some(Anchor::Rect(rect)) => Source::Rect(*rect),
            _ => Source::Key(self.key(trigger)),
        };
        // Once the layouts exist, this placement chooses the side, align and shift, so Rune must not flip or shift again.
        let (side, align, shift, placed_here) = match frame(&source, content) {
            Some(frame) => {
                let landing = place_rect(self.request(), frame, None);
                (landing.side, landing.align, landing.shift, true)
            }
            None => {
                let (dx, dy) = align_shift(self.side, self.align, self.align_offset);
                (self.side, self.align, [dx, dy], false)
            }
        };
        let placed = match &self.anchor {
            Some(Anchor::Rect(rect)) => surface
                .anchored_rect(*rect, side, align, self.gap)
                .anchored_margin(self.margin)
                .anchored_flip(!placed_here)
                .anchored_flip_align(!placed_here),
            _ => {
                let fp = FloatingPlacement::new(Placement::from_parts(side, align)).gap(self.gap).margin(self.margin);
                let fp = tune(fp);
                let fp = if placed_here { fp.flip(false).flip_align(false).shift(false) } else { fp };
                fp.apply(surface, self.key(trigger))
            }
        };
        if shift[0] != 0.0 || shift[1] != 0.0 { placed.offset(shift[0], shift[1]) } else { placed }
    }
}

fn separator(k: &Theme) -> El {
    el().h(1.0).my(4.0).fill(k.hairline).role("separator")
}
