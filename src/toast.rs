use std::rc::Rc;

use rune::{
    Align, Beat, BoolHandler, Color, Curve, Easing, Edge, El, IntoPressHandler, LiveRegion, Sequence, Transition,
    TxHandler, col, el, row,
};

use crate::base::{SHADOW_LG, Size, fade, glyph, ringed, say};
use crate::type_::{BASE, MD, XS, weight};
use crate::{Button, Theme, Ui, icons};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastVariant {
    #[default]
    Default,
    Info,
    Success,
    Warning,
    Error,
}

/// A short message in the corner of the window. Show it with [`Ui::toast`].
#[derive(Clone)]
pub struct Toast {
    title: String,
    description: Option<String>,
    variant: ToastVariant,
    action: Option<(String, TxHandler)>,
    pub(crate) seconds: Option<f64>,
}

pub(crate) struct ToastItem {
    pub id: u64,
    pub due: Option<f64>,
    pub toast: Toast,
}

impl Toast {
    pub fn new(title: impl Into<String>) -> Toast {
        Toast {
            title: title.into(),
            description: None,
            variant: ToastVariant::Default,
            action: None,
            seconds: Some(5.0),
        }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// A button under the text.
    pub fn action<M>(mut self, label: impl Into<String>, press: impl IntoPressHandler<M>) -> Self {
        self.action = Some((label.into(), press.into_tx_handler()));
        self
    }

    /// How long it stays. The default is 5 seconds; `None` keeps it until someone closes it.
    pub fn seconds(mut self, seconds: Option<f64>) -> Self {
        self.seconds = seconds;
        self
    }
}

const GAP: f32 = 12.0;
const BUMP_EASE: Easing = Easing::cubic(0.34, 1.56, 0.64, 1.0);
const BUMP: &[Beat] = &[
    Beat::new(0.0),
    Beat::new(0.1225).scale(1.04).easing(BUMP_EASE),
    Beat::new(0.35).scale(1.0).easing(BUMP_EASE),
];

/// Draws the toasts of `ui` over the window, in the bottom right corner.
pub fn toasts(ui: &Ui, k: &Theme, layer: &mut Vec<El>) {
    let curve = Curve::tween(0.5, Easing::cubic(0.22, 1.0, 0.36, 1.0));
    let count = ui.toasts.len();
    let mut stack = col().key("stack").w_full().max_w(340.0);
    if ui.toasts_open {
        stack = stack.gap(GAP);
    }
    for (i, item) in ui.toasts.iter().enumerate() {
        let behind = count - 1 - i;
        let folded = behind > 0 && !ui.toasts_open;
        let steps = behind as f32;
        let mut e = card(item, ui, folded, k)
            .key(format!("toast-{}", item.id))
            .animated_changes()
            .frame_motion(curve)
            .origin(0.5, 0.0)
            .scale(if folded { 1.0 - 0.1 * steps } else { 1.0 })
            .scale_motion(curve)
            .offset(0.0, if folded { -GAP * steps } else { 0.0 })
            .offset_motion(curve)
            .transition(Transition::move_edge(Edge::Bottom).combined(Transition::opacity()))
            .transition_motion(curve, curve);
        if folded {
            e = e.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
        }
        stack = stack.child(e);
    }
    if count > 0 {
        let (hover, focus) = (Rc::clone(&ui.lens), Rc::clone(&ui.lens));
        stack = stack
            .on_hover_change_handler(BoolHandler::from_erased(move |s, on, tx| hover(s).hold_toasts(on, tx)))
            .on_focus_within_change_handler(BoolHandler::from_erased(move |s, on, tx| focus(s).hold_toasts(on, tx)));
    }
    let view = col()
        .key("kumo-toasts")
        .role("region")
        .label("Notifications")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .padding(32.0)
        .justify_end()
        .items_end()
        .child(stack);
    layer.push(view);
    for toast in &ui.clipboard {
        let mut panel = ringed(
            row()
                .items_center()
                .px(12.0)
                .py(6.0)
                .radius(6.0)
                .fill(k.base)
                .child(say(toast.text.clone(), XS, k.text_default))
                .transition(Transition::none()),
            1.0,
            k.line,
            SHADOW_LG,
        );
        if toast.bumps > 0 {
            panel = panel.sequence(Sequence::new(BUMP));
        }
        layer.push(
            panel
                .key(format!("clipboard-toast-{}-{}", toast.anchor, toast.bumps))
                .anchored(toast.anchor.clone(), toast.side, Align::Center, 8.0)
                .inert(),
        );
    }
}

fn card(item: &ToastItem, ui: &Ui, folded: bool, k: &Theme) -> El {
    let toast = &item.toast;
    let (ink, ring, tint, icon) = match toast.variant {
        ToastVariant::Default => (None, k.hairline, Color::TRANSPARENT, None),
        ToastVariant::Info => (Some(k.text_info), k.info, fade(k.info_tint, 0.5), Some(&icons::INFO_FILL)),
        ToastVariant::Success => {
            (Some(k.text_success), k.success, fade(k.success_tint, 0.2), Some(&icons::CHECK_CIRCLE_FILL))
        }
        ToastVariant::Warning => {
            (Some(k.text_warning), k.warning, fade(k.warning_tint, 0.5), Some(&icons::WARNING_FILL))
        }
        ToastVariant::Error => {
            (Some(k.text_danger), k.danger, fade(k.danger_tint, 0.5), Some(&icons::WARNING_OCTAGON_FILL))
        }
    };
    let (lens, id) = (Rc::clone(&ui.lens), item.id);
    let close = Button::icon_only(&icons::X, "Close")
        .toast_close(ink.unwrap_or(k.text_default))
        .on_press(TxHandler::from_erased(move |s, _| lens(s).dismiss(id)))
        .build(k);
    let mut words = col()
        .grow(1.0)
        .shrink()
        .gap(4.0)
        .child(say(toast.title.clone(), weight(MD, 600.0), ink.unwrap_or(k.text_default)).wrap())
        .children(toast.description.clone().map(|d| say(d, BASE, ink.unwrap_or(k.text_subtle)).wrap()));
    if let Some((label, press)) = &toast.action {
        let press = press.clone();
        words = words.child(row().pt(4.0).child(Button::new(label.clone()).size(Size::Sm).on_press(press).build(k)));
    }
    let content = row()
        .w_full()
        .items_start()
        .gap(8.0)
        .pt(12.0)
        .pr(40.0)
        .pb(12.0)
        .pl(16.0)
        .children(icon.map(|i| glyph(i, 16.0, ink.unwrap_or(k.text_default)).mt(4.0).ml(-2.0)))
        .child(words)
        .child(close.pin(None, Some(8.0), Some(8.0), None))
        .layer_opacity(if folded { 0.0 } else { 1.0 });
    ringed(el().w_full().radius(12.0).fill(k.base), 0.3, ring, SHADOW_LG)
        .role("status")
        .label(toast.title.clone())
        .live_region(LiveRegion::Polite)
        .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(12.0).fill(tint).inert())
        .child(content)
}
