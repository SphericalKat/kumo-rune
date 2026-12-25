use kumo_rune::{Button, DeleteResource, DeleteState as DeleteFlow, Theme};
use rune::El;

use super::Demos;

pub struct State {
    basic: DeleteFlow,
    worker: DeleteFlow,
    error: DeleteFlow,
    deleting: [bool; 3],
    error_msg: String,
}

impl Default for State {
    fn default() -> State {
        State {
            basic: DeleteFlow::default(),
            worker: DeleteFlow::default(),
            error: DeleteFlow::default(),
            deleting: [false; 3],
            error_msg: String::new(),
        }
    }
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
    .on_delete(|s: &mut crate::State| page(s).deleting[0] = true)
    .on_close(|s: &mut crate::State| {
        page(s).basic.close();
        page(s).deleting[0] = false;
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
    .on_delete(|s: &mut crate::State| page(s).deleting[1] = true)
    .on_close(|s: &mut crate::State| {
        page(s).worker.close();
        page(s).deleting[1] = false;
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
    .on_delete(|s: &mut crate::State| {
        let p = page(s);
        p.deleting[2] = false;
        p.error_msg = "Something went wrong".into();
    })
    .on_close(|s: &mut crate::State| {
        page(s).error.close();
        page(s).deleting[2] = false;
        page(s).error_msg.clear();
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
    ]
}
