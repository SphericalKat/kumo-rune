use kumo_rune::{Button, DeleteResource, DeleteState as DeleteFlow, DialogSize, Theme};
use rune::{El, Tx};

use super::Demos;

#[derive(Default)]
pub struct State {
    basic: DeleteFlow,
    worker: DeleteFlow,
    error: DeleteFlow,
    small: DeleteFlow,
    deleting: [bool; 4],
    due: [Option<f64>; 4],
    error_msg: String,
}

fn page(s: &mut crate::State) -> &mut State {
    &mut s.pages.delete_resource
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let (width, height) = s.window.get();
    let p = &s.pages.delete_resource;
    DeleteResource::new(
        &s.ui,
        "delete-zone-basic",
        "Zone",
        "example.com",
        &p.basic,
        |s: &mut crate::State| &mut page(s).basic,
    )
    .deleting(p.deleting[0])
    .viewport(width, height)
    .on_delete(|s: &mut crate::State, tx: &mut Tx| {
        let p = page(s);
        p.deleting[0] = true;
        p.due[0] = Some(tx.clock() + 2.0);
    })
    .on_close(|s: &mut crate::State| {
        let p = page(s);
        p.basic.close();
        p.deleting[0] = false;
        p.due[0] = None;
    })
    .build(k, layer);
    DeleteResource::new(
        &s.ui,
        "delete-worker",
        "Worker",
        "api-gateway-worker",
        &p.worker,
        |s: &mut crate::State| &mut page(s).worker,
    )
    .deleting(p.deleting[1])
    .viewport(width, height)
    .on_delete(|s: &mut crate::State, tx: &mut Tx| {
        let p = page(s);
        p.deleting[1] = true;
        p.due[1] = Some(tx.clock() + 2.0);
    })
    .on_close(|s: &mut crate::State| {
        let p = page(s);
        p.worker.close();
        p.deleting[1] = false;
        p.due[1] = None;
    })
    .build(k, layer);
    DeleteResource::new(
        &s.ui,
        "delete-error",
        "Zone",
        "example.com",
        &p.error,
        |s: &mut crate::State| &mut page(s).error,
    )
    .deleting(p.deleting[2])
    .error((!p.error_msg.is_empty()).then(|| p.error_msg.clone()))
    .viewport(width, height)
    .on_delete(|s: &mut crate::State, tx: &mut Tx| {
        let p = page(s);
        p.deleting[2] = true;
        p.due[2] = Some(tx.clock() + 2.0);
    })
    .on_close(|s: &mut crate::State| {
        let p = page(s);
        p.error.close();
        p.deleting[2] = false;
        p.due[2] = None;
        p.error_msg.clear();
    })
    .build(k, layer);
    DeleteResource::new(
        &s.ui,
        "delete-small",
        "Zone",
        "example.com",
        &p.small,
        |s: &mut crate::State| &mut page(s).small,
    )
    .size(DialogSize::Sm)
    .deleting(p.deleting[3])
    .viewport(width, height)
    .on_delete(|s: &mut crate::State, tx: &mut Tx| {
        let p = page(s);
        p.deleting[3] = true;
        p.due[3] = Some(tx.clock() + 2.0);
    })
    .on_close(|s: &mut crate::State| {
        let p = page(s);
        p.small.close();
        p.deleting[3] = false;
        p.due[3] = None;
    })
    .build(k, layer);
    vec![
        (
            "Basic",
            Button::new("Delete Zone")
                .destructive()
                .on_press(|s: &mut crate::State| page(s).basic.open())
                .build(k),
        ),
        (
            "Worker Deletion",
            Button::new("Delete Worker")
                .destructive()
                .on_press(|s: &mut crate::State| page(s).worker.open())
                .build(k),
        ),
        (
            "Error State",
            Button::new("Delete Zone")
                .destructive()
                .on_press(|s: &mut crate::State| page(s).error.open())
                .build(k),
        ),
        (
            "Small",
            Button::new("Delete Zone")
                .destructive()
                .on_press(|s: &mut crate::State| page(s).small.open())
                .build(k),
        ),
    ]
}

pub(crate) fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    let p = page(s);
    let mut changed = false;
    for i in 0..4 {
        let Some(at) = p.due[i] else { continue };
        if clock < at {
            tx.wake_at(at);
            continue;
        }
        p.due[i] = None;
        p.deleting[i] = false;
        match i {
            0 => p.basic.close(),
            1 => p.worker.close(),
            2 => p.error_msg = "Something went wrong".into(),
            _ => p.small.close(),
        }
        changed = true;
    }
    changed
}
