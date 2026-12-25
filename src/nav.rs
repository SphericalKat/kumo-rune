use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Curve, EditLens, El, Key, KeyEvent, KeyHandler, StateAccess, TextEdit, TxHandler, col, el, row,
};
use rune_headless::{self as headless, Lens};

use crate::base::{EASE, EASE_OUT, FAST, On, SHADOW_SM, Size, fade, glyph, on, ringed, say, still};
use crate::input::bare;
use crate::type_::{BASE, SM, XS, weight};
use crate::ui::lens;
use crate::{Button, Theme, Ui, icons};

/// A row of pages, one of them open.
pub struct Tabs {
    key: String,
    label: String,
    selected: usize,
    tabs: Vec<(String, bool)>,
    size: Size,
    underline: bool,
    change: Option<On<usize>>,
}

impl Tabs {
    /// Screen readers read `label` as the row's name.
    pub fn new(key: impl Into<String>, label: impl Into<String>, selected: usize) -> Tabs {
        Tabs {
            key: key.into(),
            label: label.into(),
            selected,
            tabs: Vec::new(),
            size: Size::Base,
            underline: false,
            change: None,
        }
    }

    pub fn tab(mut self, label: impl Into<String>) -> Self {
        self.tabs.push((label.into(), false));
        self
    }

    /// Turns off the tab added last.
    pub fn disabled(mut self) -> Self {
        if let Some(tab) = self.tabs.last_mut() {
            tab.1 = true;
        }
        self
    }

    /// `Size::Sm` is the small row; every other size is the normal one.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Marks the open tab with a line instead of a raised surface.
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.change = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let small = matches!(self.size, Size::Xs | Size::Sm);
        let font = weight(if small { XS } else { BASE }, 500.0);
        let (h, pad, radius, gap) = match (self.underline, small) {
            (false, false) => (36.0, 10.0, 8.0, 0.0),
            (false, true) => (26.0, 8.0, 6.0, 0.0),
            (true, false) => (21.0, 8.0, 4.0, 16.0),
            (true, true) => (17.0, 6.0, 4.0, 16.0),
        };
        let slide = Curve::tween(0.2, EASE);
        // The mark slides under every label, so it lives in a copy of the row below the tabs.
        let mut marks = row().absolute(0.0, 0.0).h_full().gap(gap).inert().a11y_hidden();
        for (i, (label, _)) in self.tabs.iter().enumerate() {
            let mut slot = row().h_full().px(pad).child(say(label.clone(), font, Color::TRANSPARENT));
            if i == self.selected {
                let mark = if self.underline {
                    el().pin(Some(0.0), None, Some(0.0), Some(0.0)).h(2.0).fill(k.brand)
                } else {
                    let mark = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).fill(k.base);
                    ringed(mark, 1.0, k.line, SHADOW_SM)
                };
                slot = slot.child(mark.matched(format!("{}-mark", self.key)).matched_in_place().matched_motion(slide));
            }
            marks = marks.child(slot);
        }
        let items = self.tabs.into_iter().enumerate().map(|(i, (label, off))| {
            let ink = if i == self.selected { k.text_default } else { k.text_subtle };
            let mut e = still(row())
                .h(h)
                .items_center()
                .px(pad)
                .radius(radius)
                .unselectable()
                .cursor(if off { Cursor::NotAllowed } else { Cursor::Pointer })
                .child(say(label.clone(), font, ink).a11y_hidden().group_color(if off { ink } else { k.text_default }))
                .hover_group_pointer();
            e = if self.underline {
                e.focus_ring(2.0, 0.0, k.brand).hover_fill(if off { Color::TRANSPARENT } else { k.tint })
            } else {
                e.focus_ring(2.0, -2.0, k.brand)
            };
            let e = if off { e.layer_opacity(0.5) } else { e };
            headless::TabItem::new(i.to_string(), label).disabled(off).trigger(e)
        });
        let mut tabs = headless::Tabs::new(self.key)
            .label(self.label)
            .selected(self.selected)
            .activation(headless::TabActivation::Manual)
            .tabs(items)
            .tablist(row().gap(gap));
        if let Some(f) = self.change {
            tabs = tabs.on_select_handler(Rc::new(move |s, i, _, tx| f(i).call(s, tx)));
        }
        let list = tabs.build_tablist();
        if self.underline {
            let bar = row().w_full().h(if small { 26.0 } else { 30.0 });
            return bar.child(marks).child(list).border_sides([0.0, 0.0, 1.0, 0.0], k.hairline);
        }
        let bar = row().w_fit().h(h).radius(radius).fill(k.recessed);
        ringed(bar, 1.0, fade(k.hairline, 0.7), &[]).child(marks).child(list)
    }
}

/// The open page of a [`Pagination`] and the number being typed.
#[derive(Clone, Debug)]
pub struct PageState {
    page: usize,
    edit: TextEdit,
}

impl PageState {
    /// Pages count from 1.
    pub fn new(page: usize) -> PageState {
        PageState { page, edit: TextEdit::new(page.to_string()) }
    }

    pub fn page(&self) -> usize {
        self.page
    }
}

/// Buttons and a field that move between pages.
pub struct Pagination<'a> {
    key: String,
    state: &'a PageState,
    access: Lens<PageState>,
    pages: usize,
    info: Option<String>,
    simple: bool,
    change: Option<On<usize>>,
}

impl<'a> Pagination<'a> {
    /// `access` reaches the [`PageState`] in your state; `pages` is the number of the last page.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &'a PageState,
        pages: usize,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut PageState + 'static,
    ) -> Pagination<'a> {
        Pagination {
            key: key.into(),
            state,
            access: lens(access),
            pages: pages.max(1),
            info: None,
            simple: false,
            change: None,
        }
    }

    /// Quiet text at the start of the row, such as "Showing 1-10 of 100".
    pub fn info(mut self, text: impl Into<String>) -> Self {
        self.info = Some(text.into());
        self
    }

    /// Shows only the previous and next buttons.
    pub fn simple(mut self) -> Self {
        self.simple = true;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.change = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let (access, pages, change) = (Rc::clone(&self.access), self.pages, self.change);
        let go = Rc::new(move |mut s: StateAccess<'_>, page: Option<usize>, tx: &mut rune::Tx| {
            let state = access(s.reborrow());
            let page = page.unwrap_or(state.page).clamp(1, pages);
            let moved = page != state.page;
            state.page = page;
            state.edit.replace_text(page.to_string());
            if let Some(f) = change.as_ref().filter(|_| moved) {
                f(page).call(s, tx);
            }
        });
        let page = self.state.page;
        let button = |icon, name: &str, to: usize, off: bool, first: bool, last: bool| {
            let go = Rc::clone(&go);
            let line = k.line;
            let e = Button::icon_only(icon, name)
                .icon_size(16.0)
                .joined(!first, !last)
                .ringless()
                .disabled(off)
                .on_press(TxHandler::from_erased(move |s, tx| go(s, Some(to), tx)));
            let e = if off { e.ink(k.text_inactive) } else { e };
            let fill = if off { k.overlay } else { k.base };
            let e = e.with(move |e| e.w(42.0).fill(fill).border(1.0, line)).build(k);
            if first { e } else { e.ml(-1.0) }
        };
        let (at_start, at_end) = (page <= 1, page >= pages);
        let mut bar = row().role("navigation").label("Pagination").h(36.0).radius(8.0).fill(k.control);
        if !self.simple {
            bar = bar.child(button(&icons::CARET_DOUBLE_LEFT, "First page", 1, at_start, true, false));
        }
        bar = bar.child(button(
            &icons::CARET_LEFT,
            "Previous page",
            page.saturating_sub(1),
            at_start,
            self.simple,
            false,
        ));
        if !self.simple {
            let (edit, submit, blur) = (self.access, Rc::clone(&go), Rc::clone(&go));
            let typed = |s: &mut PageState| s.edit.text.trim().parse::<usize>().ok();
            let (submitted, left) = (Rc::clone(&edit), Rc::clone(&edit));
            let field = bare(&self.state.edit, BASE, k, "")
                .key(format!("{}-page", self.key))
                .label("Page number")
                .align(rune::Align::Center)
                .w(50.0)
                .h(36.0)
                .pt(7.5)
                .px(13.0)
                .border(1.0, if self.state.edit.focused { Color::TRANSPARENT } else { k.line })
                .ml(-1.0)
                .on_edit_handler(EditLens::from_erased(move |s| &mut edit(s).edit))
                .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                    if ev.key != Key::Enter {
                        return false;
                    }
                    let to = typed(submitted(s.reborrow()));
                    submit(s, to, tx);
                    true
                }))
                .on_focus_lost_handler(TxHandler::from_erased(move |mut s, tx| {
                    let to = typed(left(s.reborrow()));
                    blur(s, to, tx);
                }));
            bar = bar.child(field);
        }
        bar = bar.child(button(&icons::CARET_RIGHT, "Next page", page + 1, at_end, false, self.simple));
        if !self.simple {
            bar = bar.child(button(&icons::CARET_DOUBLE_RIGHT, "Last page", pages, at_end, false, true));
        }
        if self.state.edit.focused && !self.simple {
            // Over the buttons on both sides, which overlap the field by a point.
            bar = bar.child(el().absolute(82.0, 0.0).w(50.0).h(36.0).border(1.0, k.focus_soft()).inert());
        }
        match self.info {
            None => bar.key(self.key),
            Some(info) => {
                let info = say(info, SM, k.text_subtle).grow(1.0);
                row().key(self.key).w_full().items_center().gap(8.0).child(info).child(bar)
            }
        }
    }
}

/// A title that folds its content away.
pub struct Collapsible<'a> {
    ui: &'a Ui,
    key: String,
    title: String,
    open: bool,
    content: El,
    trigger: Option<El>,
    toggle: Option<On<bool>>,
}

impl<'a> Collapsible<'a> {
    /// `key` must be unique in the window.
    pub fn new(
        ui: &'a Ui,
        key: impl Into<String>,
        title: impl Into<String>,
        content: El,
        open: bool,
    ) -> Collapsible<'a> {
        Collapsible { ui, key: key.into(), title: title.into(), open, content, trigger: None, toggle: None }
    }

    /// Replaces the title and its caret with an element of your own. The content then opens at once and has no line
    /// beside it.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(on(f));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let curve = Curve::tween(FAST, EASE_OUT);
        let custom = self.trigger.is_some();
        let trigger = self.trigger.unwrap_or_else(|| {
            let caret = glyph(&icons::CARET_DOWN_BOLD, 12.0, k.text_default)
                .mx(2.0)
                .animated_changes()
                .rotate(if self.open { std::f32::consts::PI } else { 0.0 })
                .rotate_motion(curve);
            row()
                .items_center()
                .gap(4.0)
                .unselectable()
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 0.0, k.brand)
                .child(say(self.title.clone(), weight(BASE, 500.0), k.text_default).a11y_hidden())
                .child(caret)
        });
        let mut fold = headless::Disclosure::new(self.key.clone(), self.open).label(self.title).trigger(trigger);
        if let Some(toggle) = self.toggle {
            let (lens, key, open) = (Rc::clone(&self.ui.lens), self.key.clone(), !self.open);
            let toggle = toggle(open);
            fold = fold.on_toggle_handler(TxHandler::from_erased(move |mut s, tx| {
                if !custom {
                    lens(s.reborrow()).fold(&key, open, FAST, tx);
                }
                toggle.call(s, tx);
            }));
        }
        if custom {
            let content = self.open.then_some(self.content);
            return col().w_full().items_start().child(fold.build()).children(content);
        }
        let line = el().pin(Some(0.0), Some(0.0), None, Some(0.0)).w(2.0).fill(k.fill);
        let body = col().w_full().gap(16.0).pt(4.0).pr(4.0).pb(4.0).pl(18.0).child(line).child(self.content);
        let mut panel = col()
            .key(format!("{}-panel", self.key))
            .animated_changes()
            .animated_height_auto(self.open, curve)
            .opacity(if self.open { 1.0 } else { 0.0 })
            .opacity_motion(curve)
            .self_stretch()
            .child(col().w_full().py(8.0).child(body).frame_motion(Anim::INSTANT));
        if !self.open {
            panel = panel.inert().a11y_hidden();
            // A shut panel takes no width, as if it were not there.
            if !self.ui.is_folding(&self.key) {
                panel = panel.w(0.0);
            }
        }
        col().items_start().child(fold.build()).child(panel)
    }
}
