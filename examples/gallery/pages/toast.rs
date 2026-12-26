use kumo_rune::{Button, Link, Size, Text, Theme, Toast, ToastAction, ToastVariant, icons, type_};
use rune::{El, Tx, row};

use super::Demos;

// code: Multiple Toasts | Functional Updates | Promise
enum Pending {
    Toast(Toast),
    Update(String, Toast),
}

struct Due {
    at: f64,
    action: Pending,
}
// end

#[derive(Default)]
pub struct State {
    // code: Multiple Toasts | Functional Updates | Promise
    due: Vec<Due>,
    // end
}

// code: Multiple Toasts | Functional Updates | Promise
fn soon(s: &mut crate::State, tx: &mut Tx, after: f64, action: Pending) {
    let at = tx.clock() + after;
    s.pages.toast.due.push(Due { at, action });
    tx.wake_at(at);
}
// end

pub fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    loop {
        let next = s
            .pages
            .toast
            .due
            .iter()
            .enumerate()
            .filter(|(_, d)| d.at <= clock)
            .min_by(|a, b| a.1.at.total_cmp(&b.1.at))
            .map(|(i, _)| i);
        let Some(i) = next else { break };
        let due = s.pages.toast.due.remove(i);
        match due.action {
            Pending::Toast(toast) => {
                s.ui.toast(toast, tx);
            }
            Pending::Update(id, toast) => {
                s.ui.update(&id, toast, tx);
            }
        }
        changed = true;
    }
    if let Some(next) = s.pages.toast.due.iter().map(|d| d.at).min_by(f64::total_cmp) {
        tx.wake_at(next);
    }
    changed | super::delete_resource::poll(s, clock, tx)
}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Title and Description | Title and Description #2
    let basic = || {
        Button::new("Show toast")
            .key("toast-button-show-toast")
            .on_press(|s: &mut crate::State, tx: &mut Tx| {
                s.ui.toast(Toast::new("Toast created").description("This is a toast notification."), tx);
            })
            .build(k)
    };
    // end

    // code: Title Only
    let title_only = Button::new("Title only")
        .key("toast-button-title-only")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            s.ui.toast(Toast::new("Settings saved"), tx);
        })
        .build(k);
    // end

    // code: Description Only
    let description_only = Button::new("Description only")
        .key("toast-button-description-only")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            s.ui.toast(Toast::note("Your changes have been saved successfully."), tx);
        })
        .build(k);
    // end

    // code: Success Variant
    let success = Button::new("Deploy Worker")
        .key("toast-button-deploy-worker")
        .primary()
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            s.ui.toast(
                Toast::new("Deployed successfully")
                    .description("Your Worker is now live.")
                    .variant(ToastVariant::Success),
                tx,
            );
        })
        .build(k);
    // end

    // code: Multiple Toasts
    let multiple = Button::new("Show multiple toasts")
        .key("toast-button-show-multiple-toasts")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            s.ui.toast(Toast::new("First toast").description("This is the first notification."), tx);
            soon(
                s,
                tx,
                0.5,
                Pending::Toast(Toast::new("Second toast").description("This is the second notification.")),
            );
            soon(s, tx, 1.0, Pending::Toast(Toast::new("Third toast").description("This is the third notification.")));
        })
        .build(k);
    // end

    // code: Deduplicated Toast
    let deduplicated = Button::new("Show same toast")
        .key("toast-button-show-same-toast")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            s.ui.toast(
                Toast::new("Connection lost")
                    .description("Click again: this toast bumps instead of stacking a copy.")
                    .id("deduplicated-toast"),
                tx,
            );
        })
        .build(k);
    // end

    // code: Functional Updates
    let functional = Button::new("Deploy Worker")
        .key("toast-button-deploy-worker")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            let id = s.ui.toast(
                Toast::new("Deploying Worker")
                    .description("Uploading your changes.")
                    .variant(ToastVariant::Info)
                    .id("functional-update"),
                tx,
            );
            soon(
                s,
                tx,
                1.2,
                Pending::Update(
                    id,
                    Toast::new("Worker deployed")
                        .description("Deployment was in progress.")
                        .variant(ToastVariant::Success),
                ),
            );
        })
        .build(k);
    // end

    // code: Error Variant
    let error = Button::new("Show error toast")
        .key("toast-button-show-error-toast")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            s.ui.toast(
                Toast::new("Deployment failed")
                    .description("Unable to connect to the server.")
                    .variant(ToastVariant::Error),
                tx,
            );
        })
        .build(k);
    // end

    // code: Warning Variant
    let warning = Button::new("Show warning toast")
        .key("toast-button-show-warning-toast")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            s.ui.toast(
                Toast::new("Rate limit warning")
                    .description("You're approaching your API quota.")
                    .variant(ToastVariant::Warning),
                tx,
            );
        })
        .build(k);
    // end

    // code: Info Variant
    let info = Button::new("Show info toast")
        .key("toast-button-show-info-toast")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            s.ui.toast(
                Toast::new("New version available")
                    .description("Kumo v4.2 includes performance improvements.")
                    .variant(ToastVariant::Info),
                tx,
            );
        })
        .build(k);
    // end

    // code: Custom Content
    let custom = Button::new("Show custom content")
        .key("toast-button-show-custom-content")
        .on_press(move |s: &mut crate::State, tx: &mut Tx| {
            let content = row()
                .items_center()
                .gap(8.0)
                .child(rune::icon(&icons::CHECK_CIRCLE, 16.0).color(k.text_default).a11y_hidden())
                .child(Link::new("my-first-worker", "/").font(type_::MD).build(k))
                .child(Text::new("created!").size(Size::Lg).build(k));
            s.ui.toast(Toast::custom(content), tx);
        })
        .build(k);
    // end

    // code: Action Buttons
    let actions = row().flex_wrap().gap(8.0).children([
        Button::new("Default with Actions")
            .key("toast-button-default-with-actions")
            .on_press(|s: &mut crate::State, tx: &mut Tx| {
                s.ui.toast(
                    Toast::new("Need help?")
                        .description("Get assistance with your deployment.")
                        .action_with(ToastAction::new("Support").on_press(|_: &mut crate::State, _: &mut Tx| {}))
                        .action_with(
                            ToastAction::new("Ask AI").primary().on_press(|_: &mut crate::State, _: &mut Tx| {}),
                        ),
                    tx,
                );
            })
            .build(k),
        Button::new("Error with Actions")
            .key("toast-button-error-with-actions")
            .on_press(|s: &mut crate::State, tx: &mut Tx| {
                s.ui.toast(
                    Toast::new("Deployment failed")
                        .description("Your Worker could not be deployed.")
                        .variant(ToastVariant::Error)
                        .action_with(ToastAction::new("View logs").on_press(|_: &mut crate::State, _: &mut Tx| {}))
                        .action_with(
                            ToastAction::new("Retry").primary().on_press(|_: &mut crate::State, _: &mut Tx| {}),
                        ),
                    tx,
                );
            })
            .build(k),
        Button::new("Warning with Actions")
            .key("toast-button-warning-with-actions")
            .on_press(|s: &mut crate::State, tx: &mut Tx| {
                s.ui.toast(
                    Toast::new("Rate limit warning")
                        .description("You're approaching your API quota.")
                        .variant(ToastVariant::Warning)
                        .action_with(ToastAction::new("View usage").on_press(|_: &mut crate::State, _: &mut Tx| {}))
                        .action_with(
                            ToastAction::new("Upgrade plan").primary().on_press(|_: &mut crate::State, _: &mut Tx| {}),
                        ),
                    tx,
                );
            })
            .build(k),
        Button::new("Info with Actions")
            .key("toast-button-info-with-actions")
            .on_press(|s: &mut crate::State, tx: &mut Tx| {
                s.ui.toast(
                    Toast::new("Update available")
                        .description("A new version of Wrangler is ready to install.")
                        .variant(ToastVariant::Info)
                        .action_with(ToastAction::new("Release notes").on_press(|_: &mut crate::State, _: &mut Tx| {}))
                        .action_with(
                            ToastAction::new("Update").primary().on_press(|_: &mut crate::State, _: &mut Tx| {}),
                        ),
                    tx,
                );
            })
            .build(k),
    ]);
    // end

    // code: Promise
    let promise = Button::new("Deploy with promise")
        .key("toast-button-deploy-with-promise")
        .on_press(|s: &mut crate::State, tx: &mut Tx| {
            let id = s.ui.toast(
                Toast::new("Deploying...")
                    .description("Please wait while we deploy your Worker.")
                    .id("promise-deploy")
                    .loading(true),
                tx,
            );
            soon(
                s,
                tx,
                2.0,
                Pending::Update(id, Toast::new("Deployed!").description("Worker \"my-worker\" is now live.")),
            );
        })
        .build(k);
    // end

    vec![
        ("Title and Description", basic()),
        ("Title and Description", basic()),
        ("Title Only", title_only),
        ("Description Only", description_only),
        ("Success Variant", success),
        ("Multiple Toasts", multiple),
        ("Deduplicated Toast", deduplicated),
        ("Functional Updates", functional),
        ("Error Variant", error),
        ("Warning Variant", warning),
        ("Info Variant", info),
        ("Custom Content", custom),
        ("Action Buttons", actions),
        ("Promise", promise),
    ]
}
