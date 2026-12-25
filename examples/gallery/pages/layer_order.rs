use kumo_rune::{Button, Dialog, Popover, Theme, Tooltip};
use rune::{El, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    open: bool,
}

fn page(s: &mut crate::State) -> &mut State {
    &mut s.pages.layer_order
}

fn variant() -> usize {
    std::env::var("GALLERY_DEMO").ok().and_then(|d| d.parse().ok()).unwrap_or(0)
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let (width, height) = s.window.get();
    let v = variant();
    let open = s.pages.layer_order.open;
    let trigger = Button::new("Open dialog").on_press(|s: &mut crate::State| page(s).open = true).build(k);
    let plain_dialog = |layer: &mut Vec<El>| {
        Dialog::new("proof-dialog", "Proof Dialog", open)
            .text("A tooltip on the page stays under this dialog and its scrim.")
            .on_close(|s: &mut crate::State| page(s).open = false)
            .ui(&s.ui)
            .viewport(width, height)
            .build(k, layer);
    };
    let body = match v {
        0 | 1 => {
            let target = Button::new("Tip target").build(k);
            let make_tip = |layer: &mut Vec<El>| {
                Tooltip::new(&s.ui, "page-tip", "Tooltip on the page").open(true).build(target.clone(), k, layer)
            };
            let tip_el = if v == 0 {
                let tip_el = make_tip(layer);
                plain_dialog(layer);
                tip_el
            } else {
                plain_dialog(layer);
                make_tip(layer)
            };
            row().gap(8.0).child(tip_el).child(trigger)
        }
        2 | 3 => {
            let target = Button::new("Pop target").build(k);
            let make_pop = |layer: &mut Vec<El>| {
                Popover::new(&s.ui, "page-pop", true).title("Popover Title").description("This is a popover.").build(
                    target.clone(),
                    k,
                    layer,
                )
            };
            let pop_el = if v == 2 {
                let pop_el = make_pop(layer);
                plain_dialog(layer);
                pop_el
            } else {
                plain_dialog(layer);
                make_pop(layer)
            };
            row().gap(8.0).child(pop_el).child(trigger)
        }
        _ => {
            let content = if open {
                let target = Button::new("Inside control").build(k);
                let tip = Tooltip::new(&s.ui, "inside-tip", "Inside tooltip").open(true).build(target, k, layer);
                Some(col().w_full().padding(32.0).child(tip))
            } else {
                None
            };
            let mut d = Dialog::new("proof-dialog", "Proof Dialog", open)
                .on_close(|s: &mut crate::State| page(s).open = false)
                .ui(&s.ui)
                .viewport(width, height);
            d = match content {
                Some(c) => d.content(c),
                None => d.text("A tooltip on the page stays under this dialog and its scrim."),
            };
            d.build(k, layer);
            row().gap(8.0).child(trigger)
        }
    };
    let root = el().w_full().h_full().fill(k.canvas).center().child(body);
    let mut list: Demos = (0..v).map(|_| ("Layer order", el())).collect();
    list.push(("Layer order", root));
    list
}
