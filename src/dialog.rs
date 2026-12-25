use rune::{Curve, El, IntoPressHandler, ScrollSpec, Transition, TxHandler, col, el, row};
use rune_headless as headless;

use crate::base::{EASE, POPUP, SHADOW_DIALOG, Size, ringed, say};
use crate::type_::{BASE, MD, XL, weight};
use crate::{Button, Theme, icons};

/// How wide a [`Dialog`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSize {
    /// 288 points.
    Sm,
    /// 384 points.
    #[default]
    Base,
    /// 512 points.
    Lg,
    /// 768 points.
    Xl,
}

/// A question or a form over the window.
pub struct Dialog {
    key: String,
    open: bool,
    size: DialogSize,
    title: String,
    text: Option<String>,
    body: Option<El>,
    actions: Vec<Button>,
    alert: bool,
    close: Option<TxHandler>,
}

impl Dialog {
    pub fn new(key: impl Into<String>, title: impl Into<String>, open: bool) -> Dialog {
        Dialog {
            key: key.into(),
            open,
            size: DialogSize::Base,
            title: title.into(),
            text: None,
            body: None,
            actions: Vec::new(),
            alert: false,
            close: None,
        }
    }

    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// Quiet text under the title.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// An element under the text.
    pub fn body(mut self, e: El) -> Self {
        self.body = Some(e);
        self
    }

    /// A button at the bottom. The last one is at the right edge.
    pub fn action(mut self, button: Button) -> Self {
        self.actions.push(button);
        self
    }

    /// Makes someone answer: a press outside doesn't close it.
    pub fn alert(mut self) -> Self {
        self.alert = true;
        self
    }

    /// Runs on Escape, on the close button and on a press outside.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) {
        if !self.open {
            return;
        }
        let mut close = Button::icon_only(&icons::X, "Close");
        if let Some(f) = &self.close {
            close = close.on_press(f.clone());
        }
        let title = say(self.title.clone(), weight(XL, 600.0), k.text_default).wrap().role("heading").level(2);
        let head = row().w_full().items_start().justify_between().gap(16.0).mb(16.0);
        let mut content = col().w_full().padding(32.0).child(head.child(title.shrink()).child(close.build(k)));
        let has_text = self.text.is_some();
        content = content.children(self.text.clone().map(|t| say(t, MD, k.text_subtle).wrap()));
        content = content.children(self.body.map(|b| if has_text { b.mt(16.0) } else { b }));
        if !self.actions.is_empty() {
            let actions = self.actions.into_iter().map(|b| b.build(k));
            content = content.child(row().w_full().justify_end().gap(8.0).mt(32.0).children(actions));
        }
        let mut dialog = headless::Dialog::new(self.key).label(self.title).open(true);
        if self.alert {
            dialog = dialog.role("alertdialog").click_outside(false);
        }
        if let Some(text) = self.text {
            dialog = dialog.description(text);
        }
        mount(dialog, panel(self.size, content, k), self.close, k, layer);
    }
}

/// A dialog with a raised page inside a tinted frame.
pub struct LayerDialog {
    key: String,
    open: bool,
    title: String,
    description: Option<String>,
    body: El,
    close: Option<TxHandler>,
}

impl LayerDialog {
    pub fn new(key: impl Into<String>, title: impl Into<String>, body: El, open: bool) -> LayerDialog {
        LayerDialog { key: key.into(), open, title: title.into(), description: None, body, close: None }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Runs on Escape, on the close button and on a press outside.
    pub fn on_close<M>(mut self, close: impl IntoPressHandler<M>) -> Self {
        self.close = Some(close.into_tx_handler());
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) {
        if !self.open {
            return;
        }
        let mut close = Button::icon_only(&icons::X, "Close").ghost().size(Size::Sm).icon_size(15.0);
        if let Some(f) = &self.close {
            close = close.on_press(f.clone());
        }
        let words = col()
            .shrink()
            .child(say(self.title.clone(), weight(MD, 500.0), k.text_default).wrap().role("heading").level(2))
            .children(self.description.map(|d| say(d, BASE, k.text_subtle).wrap().mt(4.0)));
        let head = row().w_full().items_start().justify_between().gap(16.0).px(18.0).py(16.0).child(words);
        let head = head.child(close.build(k).radius(8.0).mt(-6.0).mr(-6.0));
        let body = col().w_full().shrink().pt(2.0).px(18.0).pb(18.0).scroll(ScrollSpec::default()).child(self.body);
        let page = col().w_full().shrink().radius(8.0).fill(k.base).child(head).child(body);
        let panel = col().w_full().max_w(448.0).shrink().padding(6.0).radius(12.0).fill(k.elevated);
        let panel = ringed(panel, 1.0, k.line, SHADOW_DIALOG).child(ringed(page, 1.0, k.fill, &[]));
        let place = col().center().px(16.0).py(48.0);
        let dialog = headless::Dialog::new(self.key).label(self.title).open(true);
        let from = Transition::offset(0.0, 8.0).combined(Transition::opacity());
        mount_with(dialog, panel, from, Curve::tween(POPUP, EASE), place, self.close, k, layer);
    }
}

/// The surface of a dialog. Tall content scrolls inside it.
pub(crate) fn panel(size: DialogSize, content: El, k: &Theme) -> El {
    let view = col().w_full().shrink().radius(12.0).clip_rounded(12.0).scroll(ScrollSpec::default()).child(content);
    let width = match size {
        DialogSize::Sm => 288.0,
        DialogSize::Base => 384.0,
        DialogSize::Lg => 512.0,
        DialogSize::Xl => 768.0,
    };
    ringed(col().w_full().max_w(width).shrink().radius(12.0).fill(k.base).child(view), 1.0, k.line, SHADOW_DIALOG)
}

/// Puts a [`panel`] over the window, 64 points from the top.
pub(crate) fn mount(dialog: headless::Dialog, panel: El, close: Option<TxHandler>, k: &Theme, layer: &mut Vec<El>) {
    let place = col().items_center().px(16.0).pt(64.0).pb(32.0);
    mount_with(dialog, panel, Transition::scale(0.9), Curve::tween(POPUP, EASE), place, close, k, layer);
}

#[expect(clippy::too_many_arguments, reason = "two callers with their own motion and place")]
fn mount_with(
    mut dialog: headless::Dialog,
    panel: El,
    from: Transition,
    curve: Curve,
    place: El,
    close: Option<TxHandler>,
    k: &Theme,
    layer: &mut Vec<El>,
) {
    let scrim = el().fill(k.recessed.alpha(0.8)).transition(Transition::opacity()).transition_motion(curve, curve);
    if let Some(close) = close {
        dialog = dialog.on_close_handler(close);
    }
    dialog.content(panel.transition(from).transition_motion(curve, curve)).scrim(scrim).layer_box(place).build(layer);
}
