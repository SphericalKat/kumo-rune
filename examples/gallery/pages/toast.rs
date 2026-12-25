use kumo_rune::{Button, Link, Size, Text, Theme, Toast, ToastAction, ToastVariant, icons, type_};
use rune::{El, Tx, row};

use super::Demos;

enum Pending {
    Toast(Toast),
    Update(String, Toast),
}

struct Due {
    at: f64,
    action: Pending,
}

#[derive(Default)]
pub struct State {
    due: Vec<Due>,
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.toast
}

fn soon(s: &mut crate::State, tx: &mut Tx, after: f64, action: Pending) {
    let at = tx.clock() + after;
    state(s).due.push(Due { at, action });
    tx.wake_at(at);
}

pub fn poll(s: &mut crate::State, clock: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    loop {
        let next = state(s)
            .due
            .iter()
            .enumerate()
            .filter(|(_, d)| d.at <= clock)
            .min_by(|a, b| a.1.at.total_cmp(&b.1.at))
            .map(|(i, _)| i);
        let Some(i) = next else { break };
        let due = state(s).due.remove(i);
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
    if let Some(next) = state(s).due.iter().map(|d| d.at).min_by(f64::total_cmp) {
        tx.wake_at(next);
    }
    changed | super::delete_resource::poll(s, clock, tx)
}

fn click<F>(label: &str, k: &'static Theme, f: F) -> El
where
    F: Fn(&mut crate::State, &mut Tx) + 'static,
{
    let key = format!("toast-button-{}", label.to_lowercase().replace(' ', "-"));
    Button::new(label).key(key).on_press(f).build(k)
}

fn simple(label: &str, toast: Toast, k: &'static Theme) -> El {
    click(label, k, move |s, tx| {
        s.ui.toast(toast.clone(), tx);
    })
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let _ = &s.pages.toast;
    let basic = || {
        simple(
            "Show toast",
            Toast::new("Toast created").description("This is a toast notification."),
            k,
        )
    };
    let title_only = simple("Title only", Toast::new("Settings saved"), k);
    let description_only = simple(
        "Description only",
        Toast::note("Your changes have been saved successfully."),
        k,
    );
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
    let multiple = click("Show multiple toasts", k, |s, tx| {
        s.ui.toast(
            Toast::new("First toast").description("This is the first notification."),
            tx,
        );
        soon(
            s,
            tx,
            0.5,
            Pending::Toast(Toast::new("Second toast").description("This is the second notification.")),
        );
        soon(
            s,
            tx,
            1.0,
            Pending::Toast(Toast::new("Third toast").description("This is the third notification.")),
        );
    });
    let deduplicated = simple(
        "Show same toast",
        Toast::new("Connection lost")
            .description("Click again: this toast bumps instead of stacking a copy.")
            .id("deduplicated-toast"),
        k,
    );
    let functional = click("Deploy Worker", k, |s, tx| {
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
    });
    let error = simple(
        "Show error toast",
        Toast::new("Deployment failed")
            .description("Unable to connect to the server.")
            .variant(ToastVariant::Error),
        k,
    );
    let warning = simple(
        "Show warning toast",
        Toast::new("Rate limit warning")
            .description("You're approaching your API quota.")
            .variant(ToastVariant::Warning),
        k,
    );
    let info = simple(
        "Show info toast",
        Toast::new("New version available")
            .description("Kumo v4.2 includes performance improvements.")
            .variant(ToastVariant::Info),
        k,
    );
    let custom_content = row()
        .items_center()
        .gap(8.0)
        .child(rune::icon(&icons::CHECK_CIRCLE, 16.0).color(k.text_default).a11y_hidden())
        .child(Link::new("my-first-worker", "/").font(type_::MD).build(k))
        .child(Text::new("created!").size(Size::Lg).build(k));
    let custom = simple("Show custom content", Toast::custom(custom_content), k);
    let actions_button = |label: &'static str, toast: Toast| -> El {
        click(label, k, move |s, tx| {
            s.ui.toast(toast.clone(), tx);
        })
    };
    let actions = row().flex_wrap().gap(8.0).children([
        actions_button(
            "Default with Actions",
            Toast::new("Need help?")
                .description("Get assistance with your deployment.")
                .action_with(ToastAction::new("Support").on_press(|_: &mut crate::State, _: &mut Tx| {}))
                .action_with(ToastAction::new("Ask AI").primary().on_press(|_: &mut crate::State, _: &mut Tx| {})),
        ),
        actions_button(
            "Error with Actions",
            Toast::new("Deployment failed")
                .description("Your Worker could not be deployed.")
                .variant(ToastVariant::Error)
                .action_with(ToastAction::new("View logs").on_press(|_: &mut crate::State, _: &mut Tx| {}))
                .action_with(ToastAction::new("Retry").primary().on_press(|_: &mut crate::State, _: &mut Tx| {})),
        ),
        actions_button(
            "Warning with Actions",
            Toast::new("Rate limit warning")
                .description("You're approaching your API quota.")
                .variant(ToastVariant::Warning)
                .action_with(ToastAction::new("View usage").on_press(|_: &mut crate::State, _: &mut Tx| {}))
                .action_with(ToastAction::new("Upgrade plan").primary().on_press(|_: &mut crate::State, _: &mut Tx| {})),
        ),
        actions_button(
            "Info with Actions",
            Toast::new("Update available")
                .description("A new version of Wrangler is ready to install.")
                .variant(ToastVariant::Info)
                .action_with(ToastAction::new("Release notes").on_press(|_: &mut crate::State, _: &mut Tx| {}))
                .action_with(ToastAction::new("Update").primary().on_press(|_: &mut crate::State, _: &mut Tx| {})),
        ),
    ]);
    let promise = click("Deploy with promise", k, |s, tx| {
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
            Pending::Update(
                id,
                Toast::new("Deployed!").description("Worker \"my-worker\" is now live."),
            ),
        );
    });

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
