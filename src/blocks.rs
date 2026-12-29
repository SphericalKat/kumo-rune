use std::rc::Rc;

use rune::{Cursor, EditLens, El, IntoPressHandler, LiveRegion, TextEdit, TxHandler, col, el, rich, row};
use rune_headless::Lens;

use crate::base::{Size, focus_ring, glyph, press_surface, pressable_text, say, say_pretty, still};
use crate::type_::{BASE, MD, MONO, XXL, weight};
use crate::ui::lens;
use crate::{Breadcrumbs, Button, Dialog, DialogSize, Input, Tabs, Theme, Ui, icons};

/// The top of a page: where it is, what it is, and its tabs.
///
/// Your app keeps the breadcrumbs and open tab between frames.
///
/// ```
/// # use kumo_rune::{Breadcrumbs, PageHeader, Theme};
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// let crumbs = Breadcrumbs::new().page("Dashboard");
/// let _ = PageHeader::new(crumbs).title("Dashboard").description("Recent activity.").build(k, &mut layer);
/// ```
pub struct PageHeader<'a> {
    breadcrumbs: Breadcrumbs<'a>,
    title: Option<String>,
    description: Option<String>,
    tabs: Option<Tabs<'a>>,
    actions: Vec<El>,
    gap: f32,
}

impl<'a> PageHeader<'a> {
    /// Starts a header with `breadcrumbs` and no title, description or tabs.
    pub fn new(breadcrumbs: Breadcrumbs<'a>) -> PageHeader<'a> {
        PageHeader { breadcrumbs, title: None, description: None, tabs: None, actions: Vec::new(), gap: 8.0 }
    }

    /// Shows the title under the breadcrumbs as a level-1 heading.
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = Some(text.into());
        self
    }

    /// Shows a line of subtle text under the title.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Adds a tab bar under the title. Actions show only beside tabs.
    pub fn tabs(mut self, tabs: Tabs<'a>) -> Self {
        self.tabs = Some(tabs);
        self
    }

    /// A button at the end of the tabs. It shows only beside tabs.
    pub fn action(mut self, e: El) -> Self {
        self.actions.push(e);
        self
    }

    /// 4 points between the parts instead of 8.
    pub fn compact(mut self) -> Self {
        self.gap = 4.0;
        self
    }

    /// 16 points between the parts instead of 8.
    pub fn relaxed(mut self) -> Self {
        self.gap = 16.0;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let lined = |e: El| e.w_full().border_sides([0.0, 0.0, 1.0, 0.0], k.line).border_layout();
        let mut e = col().gap(self.gap).child(lined(row()).child(self.breadcrumbs.build(k, layer)));
        if self.title.is_some() || self.description.is_some() {
            let title = self.title.map(|t| heading(t, k).wrap());
            let text = self.description.map(|d| say(d, BASE, k.text_subtle).wrap().max_w(PROSE));
            e = e.child(col().w_full().gap(8.0).py(12.0).pl(12.0).children(title).children(text));
        }
        if let Some(tabs) = self.tabs {
            let bar = lined(row()).w_full().items_center().justify_between().pt(4.0).pb(12.0).pl(12.0);
            let actions = row().items_center().gap(8.0).children(self.actions);
            e = e.child(bar.child(tabs.build(k)).child(actions));
        }
        e
    }
}

/// CSS `65ch` in 14-point Inter.
const PROSE: f32 = 573.193;

fn heading(words: String, k: &Theme) -> El {
    say(words, weight(XXL, 600.0), k.text_default).role("heading").level(1)
}

/// A page that lists resources, with help beside the list in wide windows.
///
/// Your app keeps the page content and selection between frames.
///
/// ```
/// # use kumo_rune::{ResourceListPage, Text, Theme};
/// let k = Theme::light();
/// let content = Text::new("No Workers yet.").build(k);
/// let _ = ResourceListPage::new("Workers", content).description("Deploy a Worker to get started.").build(800.0, k);
/// ```
pub struct ResourceListPage {
    title: String,
    description: Option<String>,
    icon: Option<El>,
    usage: Option<El>,
    additional: Option<El>,
    content: El,
}

impl ResourceListPage {
    /// Starts a page with `title` and `content`. Description, icon and usage are unset.
    pub fn new(title: impl Into<String>, content: El) -> ResourceListPage {
        ResourceListPage { title: title.into(), description: None, icon: None, usage: None, additional: None, content }
    }

    /// Shows in windows at least 768 points wide.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Shows `e` before the title.
    pub fn icon(mut self, e: El) -> Self {
        self.icon = Some(e);
        self
    }

    /// How to use the resource. It sits beside the list, or above it in narrow windows.
    pub fn usage(mut self, e: El) -> Self {
        self.usage = Some(e);
        self
    }

    /// More help. It sits under the usage, or under the list in narrow windows.
    pub fn additional(mut self, e: El) -> Self {
        self.additional = Some(e);
        self
    }

    /// `width` is the width to choose the layout by, usually `cx.window_width()`.
    pub fn build(self, width: f32, k: &Theme) -> El {
        let (md, lg, wide) = (width >= 768.0, width >= 1024.0, width >= 1280.0);
        let (px, py) = match (md, lg) {
            (_, true) => (40.0, 36.0),
            (true, false) => (32.0, 32.0),
            _ => (24.0, 24.0),
        };
        let gap = match (md, wide) {
            (_, true) => 24.0,
            (true, false) => 16.0,
            _ => 0.0,
        };
        let head = col()
            .child(
                row().mb(6.0).items_center().gap(6.0).children(self.icon).child(heading(self.title, k).wrap().shrink()),
            )
            .children(self.description.filter(|_| md).map(|d| say_pretty(d, MD, k.text_subtle).wrap()));
        let list = col().child(self.content);
        let (body, below) = if wide {
            let mut body = row().w_full().gap(32.0).items_start().child(list.grow(1.0).shrink().flex_basis(0.0));
            if self.usage.is_some() || self.additional.is_some() {
                let more = self.additional.map(|a| if self.usage.is_some() { a.mt(24.0) } else { a });
                let side = col().w(380.0).gap(16.0).sticky_top(88.0).children(self.usage).children(more);
                body = body.child(side);
            }
            (body, None)
        } else {
            (col().w_full().gap(24.0).children(self.usage).child(list.w_full()), self.additional)
        };
        let page = col()
            .w_full()
            .max_w(1400.0)
            .px(px)
            .py(py)
            .gap(gap)
            .child(head)
            .child(body)
            .child(el().w_full().mt(24.0).children(below));
        col().w_full().min_h_frac(1.0).items_center().fill(k.overlay).child(page)
    }
}

/// What someone typed into a [`DeleteResource`].
#[derive(Clone, Debug, Default)]
pub struct DeleteState {
    open: bool,
    typed: TextEdit,
}

impl DeleteState {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the dialog with an empty field.
    pub fn open(&mut self) {
        *self = DeleteState { open: true, typed: TextEdit::default() };
    }

    /// Closes the dialog and clears the typed text.
    pub fn close(&mut self) {
        *self = DeleteState::default();
    }
}

/// A dialog that asks for the name of a resource before it deletes it.
///
/// Your app keeps a `DeleteState` and its own deleting flag between frames.
///
/// ```
/// # use kumo_rune::{DeleteResource, DeleteState, Theme, Ui};
/// # use rune::Tx;
/// struct App { ui: Ui, delete: DeleteState, deleting: bool }
/// let mut app = App { ui: Ui::new(|s: &mut App| &mut s.ui), delete: DeleteState::default(), deleting: false };
/// let k = Theme::light();
/// let mut layer = Vec::new();
/// DeleteResource::new(&app.ui, "delete-worker", "Worker", "my-worker", &app.delete, |s: &mut App| &mut s.delete)
///     .on_delete(|s: &mut App, _tx: &mut Tx| s.deleting = true)
///     .on_close(|s: &mut App| s.delete.close())
///     .build(k, &mut layer);
/// ```
pub struct DeleteResource<'a> {
    ui: &'a Ui,
    key: String,
    kind: String,
    name: String,
    state: &'a DeleteState,
    lens: Lens<DeleteState>,
    deleting: bool,
    any_case: bool,
    size: DialogSize,
    button: Option<String>,
    error: Option<String>,
    delete: Option<TxHandler>,
    on_close: Option<TxHandler>,
    viewport: Option<(f32, f32)>,
}

impl<'a> DeleteResource<'a> {
    /// `kind` is what it is, such as "Zone". `name` is what someone must type.
    pub fn new<S: 'static>(
        ui: &'a Ui,
        key: impl Into<String>,
        kind: impl Into<String>,
        name: impl Into<String>,
        state: &'a DeleteState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut DeleteState + 'static,
    ) -> DeleteResource<'a> {
        DeleteResource {
            ui,
            key: key.into(),
            kind: kind.into(),
            name: name.into(),
            state,
            lens: lens(access),
            deleting: false,
            any_case: false,
            size: DialogSize::Base,
            button: None,
            error: None,
            delete: None,
            on_close: None,
            viewport: None,
        }
    }

    /// The size to fit the dialog to. The window's, unless you set it.
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = Some((width, height));
        self
    }

    /// Shows that the deletion runs, and turns off the field and the buttons.
    pub fn deleting(mut self, deleting: bool) -> Self {
        self.deleting = deleting;
        self
    }

    /// The dialog width: `Sm` is 288 points, `Base` (the default) is 384.
    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// Accepts the name in any mix of capitals and small letters.
    pub fn any_case(mut self) -> Self {
        self.any_case = true;
        self
    }

    /// Replaces "Delete" and the kind.
    pub fn button(mut self, label: impl Into<String>) -> Self {
        self.button = Some(label.into());
        self
    }

    /// Why the last try failed.
    pub fn error(mut self, message: Option<String>) -> Self {
        self.error = message;
        self
    }

    /// Runs when the name matches and someone presses the delete button. It doesn't close the dialog.
    pub fn on_delete<M>(mut self, delete: impl IntoPressHandler<M>) -> Self {
        self.delete = Some(delete.into_tx_handler());
        self
    }

    /// Runs after the dialog closes, for state kept outside it.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.on_close = Some(close.into_tx_handler());
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) {
        if !self.state.open {
            Dialog::new(self.key, "", false).ui(self.ui).build(k, layer);
            return;
        }
        let copy_key = format!("{}-name", self.key);
        let extra = self.on_close.clone();
        let close = {
            let lens = Rc::clone(&self.lens);
            let ui_lens = Rc::clone(&self.ui.lens);
            let copy_key = copy_key.clone();
            TxHandler::from_erased(move |mut s, tx| {
                lens(s.reborrow()).close();
                let ui = ui_lens(s.reborrow());
                ui.clear_copied(&copy_key);
                if let Some(extra) = &extra {
                    extra.call(s, tx);
                }
            })
        };
        let title = format!("Delete {}", self.name);
        let line = |e: El, sides| e.w_full().px(24.0).py(16.0).border_sides(sides, k.line).border_layout();
        let head = line(row(), [0.0, 0.0, 1.0, 0.0])
            .items_center()
            .justify_between()
            .child(
                say_pretty(title.clone(), weight(MD, 600.0), k.text_default).wrap().shrink().role("heading").level(2),
            )
            .child(
                Button::icon_only(&icons::X, "Close")
                    .ghost()
                    .size(Size::Sm)
                    .icon_size(18.0)
                    .disabled(self.deleting)
                    .on_press(close.clone())
                    .build(k),
            );
        let error = self.error.map(|e| {
            let ink = k.text_danger;
            row()
                .w_full()
                .items_start()
                .gap(12.0)
                .px(16.0)
                .py(12.0)
                .radius(8.0)
                .fill(k.danger_tint)
                .child(glyph(&icons::WARNING_CIRCLE, 14.0, ink))
                .child(say(e, BASE, ink).wrap())
        });
        let before = "This action cannot be undone. This will permanently delete the ";
        let name = before.len()..before.len() + self.name.len();
        let warning = rich(
            format!("{before}{} {}.", self.name, self.kind.to_lowercase()),
            vec![rune::Span::new(name.start, name.end).weight(500.0).color(k.text_default)],
        );
        let warning = warning.font(BASE).color(k.text_subtle).max_w(PROSE);
        let matches = if self.any_case {
            self.state.typed.text.to_lowercase() == self.name.to_lowercase()
        } else {
            self.state.typed.text == self.name
        };
        // In Kumo the words share the baseline of the name, which is 1 higher than its middle.
        let ask = row()
            .flex_wrap()
            .items_center()
            .gap(4.0)
            .child(say("Type", BASE, k.text_default).offset(0.0, -1.0))
            .child(name_button(self.ui, copy_key, &self.name, k))
            .child(say("to confirm:", BASE, k.text_default).offset(0.0, -1.0));
        let typed = Rc::clone(&self.lens);
        let field = Input::new(&self.state.typed)
            .key(format!("{}-field", self.key))
            .placeholder(self.name.clone())
            .label(format!("Type {} to confirm deletion", self.name))
            .disabled(self.deleting)
            .with(move |e| e.on_edit_handler(EditLens::from_erased(move |s| &mut typed(s).typed)))
            .build(k);
        let body = col()
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .child(col().w_full().gap(8.0).children(error).child(warning))
            .child(col().w_full().gap(8.0).child(ask).child(field));
        let mut delete = Button::new(self.button.unwrap_or_else(|| format!("Delete {}", self.kind)))
            .destructive()
            .disabled(!matches || self.deleting)
            .loading(self.deleting);
        if let Some(f) = self.delete {
            delete = delete.on_press(f);
        }
        let foot = line(row(), [1.0, 0.0, 0.0, 0.0])
            .justify_end()
            .gap(12.0)
            .child(Button::new("Cancel").disabled(self.deleting).on_press(close.clone()).build(k))
            .child(delete.build(k));
        let mut dialog = Dialog::new(self.key.clone(), title, true)
            .size(self.size)
            .content(col().w_full().child(head).child(body).child(foot))
            .on_close(close)
            .ui(self.ui);
        if let Some((width, height)) = self.viewport {
            dialog = dialog.viewport(width, height);
        }
        dialog.build(k, layer);
    }
}

fn name_button(ui: &Ui, key: String, name: &str, k: &Theme) -> El {
    let done = ui.is_copied(&key);
    let icon = if done {
        glyph(&icons::CHECK_BOLD, 12.0, k.text_default)
    } else {
        glyph(&icons::COPY_BOLD, 12.0, k.text_subtle).group_color(k.text_default)
    };
    let icon = icon.offset(0.0, 0.5);
    let (lens, id, text) = (Rc::clone(&ui.lens), key.clone(), name.to_owned());
    let e = focus_ring(still(row()), k)
        .key(key)
        .role("button")
        .label(if done { "Copied".to_owned() } else { format!("Copy {name} to clipboard") })
        .live_region(LiveRegion::Polite)
        .focusable(true)
        .press_on_return()
        .items_center()
        .gap(6.0)
        .px(8.0)
        .py(4.0)
        .radius(6.0)
        .fill(k.tint)
        .hover_fill(k.fill)
        .hover_group()
        .cursor(Cursor::Pointer)
        .on_press(TxHandler::from_erased(move |s, tx| lens(s).copy_for(&id, &text, 1.5, tx)))
        .child(pressable_text(say(name, weight(MONO, 600.0), k.text_default).a11y_hidden(), k))
        .child(icon);
    press_surface(e, k.interact, false)
}
