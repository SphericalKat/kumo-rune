use kumo_rune::{Button, DeleteResource, DeleteState as DeleteFlow, DialogSize, Theme};
use rune::{El, Tx};

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: Basic
    basic: DeleteFlow,
    // end
    // code: Worker Deletion
    worker: DeleteFlow,
    // end
    // code: Error State
    error: DeleteFlow,
    error_msg: String,
    // end
    // code: Small
    small: DeleteFlow,
    // end
    // code: Basic | Worker Deletion | Error State | Small
    deleting: [bool; 4],
    due: [Option<f64>; 4],
    // end
}

// code: Basic | Worker Deletion | Error State | Small
fn page(s: &mut crate::State) -> &mut State {
    &mut s.pages.delete_resource
}
// end

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Basic | Worker Deletion | Error State | Small
    let (width, height) = s.window.get();
    // end

    // code: Basic
    DeleteResource::new(
        &s.ui,
        "delete-zone-basic",
        "Zone",
        "example.com",
        &s.pages.delete_resource.basic,
        |s: &mut crate::State| &mut page(s).basic,
    )
    .deleting(s.pages.delete_resource.deleting[0])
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
    let basic = Button::new("Delete Zone")
        .destructive()
        .on_press(|s: &mut crate::State| page(s).basic.open())
        .build(k);
    // end

    // code: Worker Deletion
    DeleteResource::new(
        &s.ui,
        "delete-worker",
        "Worker",
        "api-gateway-worker",
        &s.pages.delete_resource.worker,
        |s: &mut crate::State| &mut page(s).worker,
    )
    .deleting(s.pages.delete_resource.deleting[1])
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
    let worker = Button::new("Delete Worker")
        .destructive()
        .on_press(|s: &mut crate::State| page(s).worker.open())
        .build(k);
    // end

    // code: Error State
    DeleteResource::new(
        &s.ui,
        "delete-error",
        "Zone",
        "example.com",
        &s.pages.delete_resource.error,
        |s: &mut crate::State| &mut page(s).error,
    )
    .deleting(s.pages.delete_resource.deleting[2])
    .error((!s.pages.delete_resource.error_msg.is_empty()).then(|| s.pages.delete_resource.error_msg.clone()))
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
    let error = Button::new("Delete Zone")
        .destructive()
        .on_press(|s: &mut crate::State| page(s).error.open())
        .build(k);
    // end

    // code: Small
    DeleteResource::new(
        &s.ui,
        "delete-small",
        "Zone",
        "example.com",
        &s.pages.delete_resource.small,
        |s: &mut crate::State| &mut page(s).small,
    )
    .size(DialogSize::Sm)
    .deleting(s.pages.delete_resource.deleting[3])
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
    let small = Button::new("Delete Zone")
        .destructive()
        .on_press(|s: &mut crate::State| page(s).small.open())
        .build(k);
    // end

    vec![("Basic", basic), ("Worker Deletion", worker), ("Error State", error), ("Small", small)]
}

// code: Basic | Worker Deletion | Error State | Small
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
// end
