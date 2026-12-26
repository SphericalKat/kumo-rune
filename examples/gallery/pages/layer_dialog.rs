use kumo_rune::{
    Button, ButtonVariant, DropdownItem, Field, Input, LayerDialog, LayerDialogAction, LayerDialogAlign,
    LayerDialogSize, Modality, SwipeDirection, Text, Theme, type_,
};
use rune::{El, Span, TextEdit, col, el, rich, row};

use super::{Demos, GERMAN};

pub struct State {
    // code: Action | Action #2 | Informational | Form | Search | Separator | Cancel | Alert | Nested | Pending | Cleanup | Size | Top Align | Max Height | German words
    open: [bool; 16],
    // end
    // code: Action
    hostname: TextEdit,
    display: TextEdit,
    // end
    // code: Form
    service: TextEdit,
    date: TextEdit,
    // end
    // code: Search
    query: TextEdit,
    // end
    // code: Split Action
    split_menus: [bool; 3],
    split_open: [bool; 3],
    // end
    // code: Cancel
    email: TextEdit,
    profile_name: TextEdit,
    // end
    // code: Alert
    confirmation: TextEdit,
    // end
    // code: Nested
    nested: bool,
    // end
    // code: Pending
    pending: bool,
    // end
    // code: Cleanup
    cleanup: u32,
    // end
    // code: Size
    size: LayerDialogSize,
    size_name: TextEdit,
    environment: TextEdit,
    size_host: TextEdit,
    size_date: TextEdit,
    // end
    // code: Max Height
    align: LayerDialogAlign,
    // end
    // code: Transition Completion
    complete_open: bool,
    complete_text: String,
    // end
    // code: Pointer Dismissal Disabled
    pointer_open: bool,
    // end
    // code: Non-Modal
    nonmodal_open: bool,
    // end
    // code: Trap Focus
    trap_open: bool,
    // end
    // code: Swipe Left | Swipe Right | Swipe Up
    swipe_open: [bool; 3],
    // end
    // code: Initial and Final Focus
    focus_open: bool,
    confirm_count: u32,
    return_count: u32,
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            open: [false; 16],
            hostname: TextEdit::new("api.example.com"),
            display: TextEdit::new("Production API"),
            service: TextEdit::default(),
            date: TextEdit::default(),
            query: TextEdit::default(),
            split_menus: [false; 3],
            split_open: [false; 3],
            email: TextEdit::new("alex@example.com"),
            profile_name: TextEdit::new("Alex Morgan"),
            confirmation: TextEdit::default(),
            nested: false,
            pending: false,
            cleanup: 0,
            size: LayerDialogSize::Base,
            align: LayerDialogAlign::Center,
            size_name: TextEdit::new("production-api"),
            environment: TextEdit::new("Production"),
            size_host: TextEdit::new("api.example.com"),
            size_date: TextEdit::new("2026-09-09"),
            complete_open: false,
            complete_text: String::new(),
            pointer_open: false,
            nonmodal_open: false,
            trap_open: false,
            swipe_open: [false; 3],
            focus_open: false,
            confirm_count: 0,
            return_count: 0,
        }
    }
}

const WORKERS: [&str; 6] =
    ["production-api", "staging-api", "image-resizer", "auth-gateway", "email-router", "analytics-ingest"];

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: Action
    let (width, height) = s.window.get();
    let action_trigger =
        Button::new("Open settings").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[0] = true).build(k);
    let body = col()
        .w_full()
        .gap(20.0)
        .child(
            Field::new(
                "Hostname",
                Input::new(&s.pages.layer_dialog.hostname)
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.hostname)
                    .build(k),
            )
            .build(k),
        )
        .child(
            Field::new(
                "Display name",
                Input::new(&s.pages.layer_dialog.display)
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.display)
                    .build(k),
            )
            .build(k),
        );
    LayerDialog::new(&s.ui, "layer-action-0", "Configure custom hostname", body, s.pages.layer_dialog.open[0])
        .description("Route requests for this hostname to your Worker.")
        .action(
            LayerDialogAction::new("Save hostname").disabled(
                s.pages.layer_dialog.hostname.text.is_empty() || s.pages.layer_dialog.display.text.is_empty(),
            ),
        )
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[0] = false)
        .build(k, layer);
    // end

    // The second action dialog uses the same code as the first, with index 2.

    // code: Action #2
    let (width, height) = s.window.get();
    let action_trigger_2 =
        Button::new("Open settings").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[2] = true).build(k);
    let body = col()
        .w_full()
        .gap(20.0)
        .child(
            Field::new(
                "Hostname",
                Input::new(&s.pages.layer_dialog.hostname)
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.hostname)
                    .build(k),
            )
            .build(k),
        )
        .child(
            Field::new(
                "Display name",
                Input::new(&s.pages.layer_dialog.display)
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.display)
                    .build(k),
            )
            .build(k),
        );
    LayerDialog::new(&s.ui, "layer-action-2", "Configure custom hostname", body, s.pages.layer_dialog.open[2])
        .description("Route requests for this hostname to your Worker.")
        .action(
            LayerDialogAction::new("Save hostname").disabled(
                s.pages.layer_dialog.hostname.text.is_empty() || s.pages.layer_dialog.display.text.is_empty(),
            ),
        )
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[2] = false)
        .build(k, layer);
    // end

    // code: Informational
    let (width, height) = s.window.get();
    let info_trigger = Button::new("Open keyboard shortcuts")
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.open[1] = true)
        .build(k);
    let body = col()
        .w_full()
        .gap(20.0)
        .child(row().w_full().radius(8.0).border(1.0, k.line).border_layout().padding(16.0).child(kumo_rune::say(
            "Navigation and command shortcuts",
            type_::MD,
            k.text_subtle,
        )))
        .child(
            Text::new("The title frame stays visible and receives a divider once content scrolls.")
                .secondary()
                .pretty()
                .build(k),
        )
        .child(el().h(384.0));
    LayerDialog::new(&s.ui, "layer-info", "Keyboard shortcuts", body, s.pages.layer_dialog.open[1])
        .description("Browse available shortcuts without changing a setting.")
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[1] = false)
        .build(k, layer);
    // end

    // code: Form
    let (width, height) = s.window.get();
    let form_trigger =
        Button::new("Create deployment").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[3] = true).build(k);
    let body = col()
        .w_full()
        .gap(20.0)
        .child(
            Field::new(
                "Service name",
                Input::new(&s.pages.layer_dialog.service)
                    .placeholder("production-api")
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.service)
                    .build(k),
            )
            .build(k),
        )
        .child(
            Field::new(
                "Compatibility date",
                Input::new(&s.pages.layer_dialog.date)
                    .placeholder("mm/dd/yyyy")
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.date)
                    .build(k),
            )
            .build(k),
        );
    LayerDialog::new(&s.ui, "layer-form", "Create deployment", body, s.pages.layer_dialog.open[3])
        .description("The browser owns the form’s native validation and submission state.")
        .dismiss_label("Cancel")
        .action(LayerDialogAction::new("Create deployment"))
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[3] = false)
        .build(k, layer);
    // end

    // code: Search
    let (width, height) = s.window.get();
    let search_trigger =
        Button::new("Choose a Worker").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[4] = true).build(k);
    let query = s.pages.layer_dialog.query.text.trim().to_lowercase();
    let matches: Vec<&str> = WORKERS.iter().copied().filter(|w| w.contains(&query)).collect();
    let mut list = col().w_full().radius(8.0).clip_rounded(8.0).border(1.0, k.hairline).border_layout();
    if matches.is_empty() {
        let text = format!("No Workers match “{}”.", s.pages.layer_dialog.query.text);
        list = list.child(Text::new(text).secondary().pretty().build(k));
    } else {
        for (i, worker) in matches.iter().enumerate() {
            let mut line =
                row().w_full().px(12.0).py(8.0).child(kumo_rune::say((*worker).to_owned(), type_::MD, k.text_default));
            if i > 0 {
                line = line.border_sides([1.0, 0.0, 0.0, 0.0], k.hairline).border_layout();
            }
            list = list.child(line);
        }
    }
    let body = col()
        .w_full()
        .gap(12.0)
        .child(
            Input::new(&s.pages.layer_dialog.query)
                .placeholder("Search Workers")
                .label("Search Workers")
                .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.query)
                .build(k),
        )
        .child(list);
    LayerDialog::new(&s.ui, "layer-search", "Choose a Worker", body, s.pages.layer_dialog.open[4])
        .description("Select the Worker that handles requests for this route.")
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[4] = false)
        .build(k, layer);
    // end

    // code: Separator
    let (width, height) = s.window.get();
    let desktop = width >= 640.0;
    let separator_trigger =
        Button::new("Review deployment").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[5] = true).build(k);
    let body = col()
        .w_full()
        .child(Text::new("production-api will deploy to the global network.").secondary().pretty().build(k))
        .child(LayerDialog::separator(k, desktop))
        .child(Text::new("The deployment uses compatibility date 2026-10-26.").secondary().pretty().build(k));
    LayerDialog::new(&s.ui, "layer-separator", "Deployment summary", body, s.pages.layer_dialog.open[5])
        .description("Review the configuration before deploying.")
        .action(LayerDialogAction::new("Deploy"))
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[5] = false)
        .build(k, layer);
    // end

    // code: Split Action
    let split_triggers = row()
        .w_full()
        .flex_wrap()
        .justify_center()
        .gap(12.0)
        .child(
            Button::new("Edit deployment")
                .on_press(|s: &mut crate::State| s.pages.layer_dialog.split_open[0] = true)
                .build(k),
        )
        .child(
            Button::new("Delete deployment")
                .on_press(|s: &mut crate::State| s.pages.layer_dialog.split_open[1] = true)
                .build(k),
        )
        .child(
            Button::new("Publish locked deployment")
                .on_press(|s: &mut crate::State| s.pages.layer_dialog.split_open[2] = true)
                .build(k),
        );
    // end
    // code: Split Action
    let (width, height) = s.window.get();
    let menu_a = DropdownItem::new("Save as draft");
    let body = Text::new(
        "The alternate save outcome is related to the primary action, so it lives in its split-button menu rather \
         than as an unrelated footer button.",
    )
    .secondary()
    .pretty()
    .build(k);
    let action_a = LayerDialogAction::new("Save and deploy")
        .menu("Save options", s.pages.layer_dialog.split_menus[0], [menu_a])
        .on_menu_open(|s: &mut crate::State, open| s.pages.layer_dialog.split_menus[0] = open);
    LayerDialog::new(&s.ui, "layer-split-a", "Save deployment", body, s.pages.layer_dialog.split_open[0])
        .description("Deploy these changes now, or keep them as a draft.")
        .action(action_a)
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.split_open[0] = false)
        .build(k, layer);
    // end
    // code: Split Action
    let (width, height) = s.window.get();
    let body = Text::new(
        "The destructive split button keeps every part of the action, including the menu trigger, visually \
         consistent.",
    )
    .secondary()
    .pretty()
    .build(k);
    let action_b = LayerDialogAction::new("Delete deployment")
        .destructive()
        .menu("Delete options", s.pages.layer_dialog.split_menus[1], [DropdownItem::new("Delete and revoke tokens")])
        .on_menu_open(|s: &mut crate::State, open| s.pages.layer_dialog.split_menus[1] = open);
    LayerDialog::new(&s.ui, "layer-split-b", "Delete deployment", body, s.pages.layer_dialog.split_open[1])
        .description("This permanently removes the deployment and cannot be undone.")
        .alert(true)
        .action(action_b)
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.split_open[1] = false)
        .build(k, layer);
    // end
    // code: Split Action
    let (width, height) = s.window.get();
    let body = Text::new(
        "When the action and every menu item are disabled, the menu trigger is disabled too, so the whole split \
         button reads as unavailable.",
    )
    .secondary()
    .pretty()
    .build(k);
    let action_c = LayerDialogAction::new("Publish now")
        .disabled(true)
        .menu(
            "Publish options",
            s.pages.layer_dialog.split_menus[2],
            [DropdownItem::new("Save as draft").disabled(true), DropdownItem::new("Schedule publish").disabled(true)],
        )
        .on_menu_open(|s: &mut crate::State, open| s.pages.layer_dialog.split_menus[2] = open);
    LayerDialog::new(&s.ui, "layer-split-c", "Publish deployment", body, s.pages.layer_dialog.split_open[2])
        .description("This deployment is locked while a review is in progress.")
        .action(action_c)
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.split_open[2] = false)
        .build(k, layer);
    // end

    // code: Cancel
    let (width, height) = s.window.get();
    let cancel_trigger =
        Button::new("Edit profile").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[7] = true).build(k);
    let body = col()
        .w_full()
        .gap(20.0)
        .child(
            Field::new(
                "Display name",
                Input::new(&s.pages.layer_dialog.profile_name)
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.profile_name)
                    .build(k),
            )
            .build(k),
        )
        .child(
            Field::new(
                "Email address",
                Input::new(&s.pages.layer_dialog.email)
                    .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.email)
                    .build(k),
            )
            .build(k),
        );
    LayerDialog::new(&s.ui, "layer-cancel", "Edit profile", body, s.pages.layer_dialog.open[7])
        .description("Update the profile information shown to your teammates. Changes are not saved until you confirm.")
        .dismiss_label("Cancel")
        .action(
            LayerDialogAction::new("Save changes").disabled(
                s.pages.layer_dialog.email.text.is_empty() || s.pages.layer_dialog.profile_name.text.is_empty(),
            ),
        )
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[7] = false)
        .build(k, layer);
    // end

    // code: Alert
    let (width, height) = s.window.get();
    let alert_trigger = Button::new("Delete Worker")
        .variant(ButtonVariant::SecondaryDestructive)
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.open[8] = true)
        .build(k);
    let name = "example-worker";
    let before = "Deleting ";
    let content = format!("Deleting {name} is permanent.");
    let desc =
        rich(content, vec![Span::new(before.len(), before.len() + name.len()).weight(500.0).color(k.text_default)])
            .font(type_::BASE)
            .color(k.text_subtle)
            .wrap();
    let label = rune::text(format!("Type {name} to confirm"))
        .font(rune::TextStyle { weight: 500.0, ..type_::BASE })
        .color(k.text_default);
    let input = Input::new(&s.pages.layer_dialog.confirmation)
        .placeholder(name)
        .label(format!("Type {name} to confirm"))
        .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.confirmation)
        .build(k);
    let body = col()
        .w_full()
        .gap(20.0)
        .child(
            Text::new(
                "This deletes the Worker, deployments, and configuration. If this Worker consumes Queues, those \
                 connections are removed first. Queues, D1 databases, and messages stay in your account.",
            )
            .secondary()
            .pretty()
            .build(k),
        )
        .child(col().w_full().gap(8.0).child(label).child(input));
    LayerDialog::new(&s.ui, "layer-alert", "Delete Worker", body, s.pages.layer_dialog.open[8])
        .description_el(desc)
        .alert(true)
        .action(
            LayerDialogAction::new("Delete Worker")
                .destructive()
                .disabled(s.pages.layer_dialog.confirmation.text != name),
        )
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[8] = false)
        .build(k, layer);
    // end

    // code: Nested
    let (width, height) = s.window.get();
    let nested_trigger =
        Button::new("Edit deployment").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[9] = true).build(k);
    let inner_body =
        Text::new("This nested alert is independently portaled and should dismiss back to the edit dialog.")
            .secondary()
            .pretty()
            .build(k);
    LayerDialog::new(&s.ui, "layer-nested-inner", "Discard unsaved changes?", inner_body, s.pages.layer_dialog.nested)
        .description("Your deployment edits will be permanently lost.")
        .size(LayerDialogSize::Sm)
        .alert(true)
        .trigger_key("discard-trigger")
        .action(LayerDialogAction::new("Discard changes").destructive())
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.nested = false)
        .build(k, layer);
    let body = col()
        .w_full()
        .gap(16.0)
        .child(
            Text::new(
                "Opening a second dialog from this body should keep the first dialog beneath it and restore focus \
                 when it closes.",
            )
            .secondary()
            .pretty()
            .build(k),
        )
        .child(
            Button::new("Discard changes")
                .variant(ButtonVariant::SecondaryDestructive)
                .with(El::w_fit)
                .key("discard-trigger")
                .on_press(|s: &mut crate::State| s.pages.layer_dialog.nested = true)
                .build(k),
        );
    LayerDialog::new(&s.ui, "layer-nested", "Edit deployment", body, s.pages.layer_dialog.open[9])
        .description("Review the deployment settings before saving.")
        .action(LayerDialogAction::new("Save changes"))
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[9] = false)
        .build(k, layer);
    // end

    // code: Pending
    let (width, height) = s.window.get();
    let pending_trigger = Button::new("Save a setting")
        .on_press(|s: &mut crate::State| {
            s.pages.layer_dialog.pending = false;
            s.pages.layer_dialog.open[10] = true;
        })
        .build(k);
    let body = Text::new(
        "Programmatic closes still work, so a successful save can dismiss the dialog through `actionsRef` or a \
         controlled `open` prop.",
    )
    .secondary()
    .pretty()
    .build(k);
    let action = LayerDialogAction::new("Save changes")
        .loading(s.pages.layer_dialog.pending)
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.pending = true);
    LayerDialog::new(&s.ui, "layer-pending", "Save a setting", body, s.pages.layer_dialog.open[10])
        .description("While saving, Close, Escape, backdrop, and mobile swipe dismissals are blocked together.")
        .dismiss_disabled(s.pages.layer_dialog.pending)
        .action(action)
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[10] = false)
        .build(k, layer);
    // end

    // code: Cleanup
    let (width, height) = s.window.get();
    let cleanup_trigger =
        Button::new("Open draft").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[11] = true).build(k);
    let times = if s.pages.layer_dialog.cleanup == 1 { "time" } else { "times" };
    let body =
        Text::new(format!("Cleanup has run {} {times}.", s.pages.layer_dialog.cleanup)).secondary().pretty().build(k);
    LayerDialog::new(&s.ui, "layer-cleanup", "Draft settings", body, s.pages.layer_dialog.open[11])
        .viewport(width, height)
        .on_close(|s: &mut crate::State| {
            if s.pages.layer_dialog.open[11] {
                s.pages.layer_dialog.cleanup += 1;
            }
            s.pages.layer_dialog.open[11] = false;
        })
        .build(k, layer);
    // end

    // code: Size
    let (width, height) = s.window.get();
    let desktop = width >= 640.0;
    let size_trigger = row().flex_wrap().gap(8.0).children(
        [
            (LayerDialogSize::Sm, "Small"),
            (LayerDialogSize::Base, "Default"),
            (LayerDialogSize::Lg, "Large"),
            (LayerDialogSize::Xl, "Extra large"),
        ]
        .map(|(size, label)| {
            Button::new(label)
                .on_press(move |s: &mut crate::State| {
                    s.pages.layer_dialog.size = size;
                    s.pages.layer_dialog.open[12] = true;
                })
                .build(k)
        }),
    );
    let service_name = Field::new(
        "Service name",
        Input::new(&s.pages.layer_dialog.size_name)
            .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.size_name)
            .build(k),
    )
    .build(k);
    let environment = Field::new(
        "Environment",
        Input::new(&s.pages.layer_dialog.environment)
            .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.environment)
            .build(k),
    )
    .build(k);
    let hostname = Field::new(
        "Hostname",
        Input::new(&s.pages.layer_dialog.size_host)
            .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.size_host)
            .build(k),
    )
    .build(k);
    let compatibility = Field::new(
        "Compatibility date",
        Input::new(&s.pages.layer_dialog.size_date)
            .on_edit(|s: &mut crate::State| &mut s.pages.layer_dialog.size_date)
            .build(k),
    )
    .build(k);
    let first = if desktop {
        row()
            .w_full()
            .gap(20.0)
            .child(el().grow(1.0).shrink().child(service_name))
            .child(el().grow(1.0).shrink().child(environment))
    } else {
        col().w_full().gap(20.0).child(service_name).child(environment)
    };
    let second = if desktop {
        row()
            .w_full()
            .gap(20.0)
            .child(el().grow(1.0).shrink().child(hostname))
            .child(el().grow(1.0).shrink().child(compatibility))
    } else {
        col().w_full().gap(20.0).child(hostname).child(compatibility)
    };
    let body = col().w_full().gap(20.0).child(first).child(second);
    LayerDialog::new(&s.ui, "layer-size", "Review deployment configuration", body, s.pages.layer_dialog.open[12])
        .description("Confirm the service details and routing configuration before this deployment is created.")
        .size(s.pages.layer_dialog.size)
        .action(LayerDialogAction::new("Create deployment"))
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[12] = false)
        .build(k, layer);
    // end

    // code: Top Align
    let (width, height) = s.window.get();
    let top_trigger = Button::new("Open top-aligned dialog")
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.open[13] = true)
        .build(k);
    let body = Text::new("Mobile dialogs remain bottom sheets.").secondary().pretty().build(k);
    LayerDialog::new(&s.ui, "layer-top", "Top-aligned dialog", body, s.pages.layer_dialog.open[13])
        .align(LayerDialogAlign::Top)
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[13] = false)
        .build(k, layer);
    // end

    // code: Max Height
    let (width, height) = s.window.get();
    let max_height_triggers = row()
        .flex_wrap()
        .gap(8.0)
        .child(
            Button::new("Centered, tall content")
                .on_press(|s: &mut crate::State| {
                    s.pages.layer_dialog.align = LayerDialogAlign::Center;
                    s.pages.layer_dialog.open[14] = true;
                })
                .build(k),
        )
        .child(
            Button::new("Top-aligned, tall content")
                .on_press(|s: &mut crate::State| {
                    s.pages.layer_dialog.align = LayerDialogAlign::Top;
                    s.pages.layer_dialog.open[14] = true;
                })
                .build(k),
        );
    let mut list = col().w_full().gap(8.0);
    for i in 1..=40 {
        list = list.child(
            row().w_full().radius(8.0).border(1.0, k.line).border_layout().px(12.0).py(8.0).child(kumo_rune::say(
                format!("Entry {i}"),
                type_::MD,
                k.text_subtle,
            )),
        );
    }
    LayerDialog::new(&s.ui, "layer-tall", "Audit log", list, s.pages.layer_dialog.open[14])
        .description("The dialog grows with its content until it reaches the viewport cap, then only the body scrolls.")
        .align(s.pages.layer_dialog.align)
        .action(LayerDialogAction::new("Export log"))
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[14] = false)
        .build(k, layer);
    // end

    // code: German words
    let (width, height) = s.window.get();
    let german_trigger =
        Button::new("Open German alert").on_press(|s: &mut crate::State| s.pages.layer_dialog.open[15] = true).build(k);
    let de = Theme { words: &GERMAN, ..*k };
    let body = col().w_full().child(Text::new("Der Eintrag wird dauerhaft entfernt.").secondary().pretty().build(&de));
    LayerDialog::new(&s.ui, "layer-german", "Eintrag löschen", body, s.pages.layer_dialog.open[15])
        .alert(true)
        .action(LayerDialogAction::new("Löschen"))
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.open[15] = false)
        .build(&de, layer);
    // end

    // code: Transition Completion
    let (width, height) = s.window.get();
    let complete_trigger =
        Button::new("Open dialog").on_press(|s: &mut crate::State| s.pages.layer_dialog.complete_open = true).build(k);
    let status = if s.pages.layer_dialog.complete_text.is_empty() {
        "No completion yet.".to_owned()
    } else {
        s.pages.layer_dialog.complete_text.clone()
    };
    let complete_panel =
        col().items_start().gap(8.0).child(complete_trigger).child(kumo_rune::say(status, type_::MD, k.text_subtle));
    let body = Text::new("The title and body stay in the raised card.").secondary().pretty().build(k);
    LayerDialog::new(&s.ui, "layer-complete", "Edit settings", body, s.pages.layer_dialog.complete_open)
        .description("Open or close the dialog to see when each motion ends.")
        .viewport(width, height)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.complete_open = false)
        .on_open_change_complete(|s: &mut crate::State, open| {
            let word = if open { "opened" } else { "closed" };
            let old = s.pages.layer_dialog.complete_text.clone();
            s.pages.layer_dialog.complete_text = if old.is_empty() { word.into() } else { format!("{old}, {word}") };
        })
        .build(k, layer);
    // end

    // code: Pointer Dismissal Disabled
    let (width, height) = s.window.get();
    let pointer_trigger =
        Button::new("Open dialog").on_press(|s: &mut crate::State| s.pages.layer_dialog.pointer_open = true).build(k);
    let body = Text::new("A press outside does not close this dialog. Escape and the close button do.")
        .secondary()
        .pretty()
        .build(k);
    LayerDialog::new(&s.ui, "layer-pointer", "Keep open", body, s.pages.layer_dialog.pointer_open)
        .viewport(width, height)
        .disable_pointer_dismissal(true)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.pointer_open = false)
        .build(k, layer);
    // end

    // code: Non-Modal
    let (width, height) = s.window.get();
    let nonmodal_trigger = Button::new("Open non-modal")
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.nonmodal_open = true)
        .build(k);
    let body = Text::new("Tab leaves this dialog. A press on the scrim closes it.").secondary().pretty().build(k);
    LayerDialog::new(&s.ui, "layer-nonmodal", "Non-modal", body, s.pages.layer_dialog.nonmodal_open)
        .viewport(width, height)
        .modal(Modality::NonModal)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.nonmodal_open = false)
        .build(k, layer);
    // end

    // code: Trap Focus
    let (width, height) = s.window.get();
    let trap_trigger =
        Button::new("Open trap focus").on_press(|s: &mut crate::State| s.pages.layer_dialog.trap_open = true).build(k);
    let body = Text::new("Tab stays inside this dialog. A press outside closes it.").secondary().pretty().build(k);
    LayerDialog::new(&s.ui, "layer-trap", "Trap focus", body, s.pages.layer_dialog.trap_open)
        .viewport(width, height)
        .modal(Modality::TrapFocus)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.trap_open = false)
        .build(k, layer);
    // end

    // code: Swipe Left
    let (width, height) = s.window.get();
    let swipe_left_trigger = Button::new("Open swipe left")
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.swipe_open[0] = true)
        .build(k);
    let body =
        Text::new("Swipe the sheet left to close it. Phone width shows the sheet.").secondary().pretty().build(k);
    LayerDialog::new(&s.ui, "layer-swipe-left", "Swipe Left", body, s.pages.layer_dialog.swipe_open[0])
        .viewport(width, height)
        .swipe_direction(SwipeDirection::Left)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.swipe_open[0] = false)
        .build(k, layer);
    // end

    // code: Swipe Right
    let (width, height) = s.window.get();
    let swipe_right_trigger = Button::new("Open swipe right")
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.swipe_open[1] = true)
        .build(k);
    let body =
        Text::new("Swipe the sheet right to close it. Phone width shows the sheet.").secondary().pretty().build(k);
    LayerDialog::new(&s.ui, "layer-swipe-right", "Swipe Right", body, s.pages.layer_dialog.swipe_open[1])
        .viewport(width, height)
        .swipe_direction(SwipeDirection::Right)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.swipe_open[1] = false)
        .build(k, layer);
    // end

    // code: Swipe Up
    let (width, height) = s.window.get();
    let swipe_up_trigger = Button::new("Open swipe up")
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.swipe_open[2] = true)
        .build(k);
    let body = Text::new("Swipe the sheet up to close it. Phone width shows the sheet.").secondary().pretty().build(k);
    LayerDialog::new(&s.ui, "layer-swipe-up", "Swipe Up", body, s.pages.layer_dialog.swipe_open[2])
        .viewport(width, height)
        .swipe_direction(SwipeDirection::Up)
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.swipe_open[2] = false)
        .build(k, layer);
    // end

    // code: Initial and Final Focus
    let (width, height) = s.window.get();
    let focus_trigger = Button::new("Open focus layer")
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.focus_open = true)
        .build(k);
    let return_trigger = Button::new(format!("Return here ({})", s.pages.layer_dialog.return_count))
        .key("layer-return")
        .on_press(|s: &mut crate::State| s.pages.layer_dialog.return_count += 1)
        .build(k);
    let focus_row = row().gap(8.0).child(focus_trigger).child(return_trigger);
    let body = col()
        .gap(8.0)
        .child(
            Text::new(format!(
                "Focus starts on Confirm. Confirm pressed {} times.",
                s.pages.layer_dialog.confirm_count
            ))
            .secondary()
            .pretty()
            .build(k),
        )
        .child(
            Button::new(format!("Confirm ({})", s.pages.layer_dialog.confirm_count))
                .key("layer-confirm")
                .on_press(|s: &mut crate::State| s.pages.layer_dialog.confirm_count += 1)
                .build(k),
        );
    LayerDialog::new(&s.ui, "layer-focus", "Focus", body, s.pages.layer_dialog.focus_open)
        .viewport(width, height)
        .initial_focus("layer-confirm")
        .final_focus("layer-return")
        .on_close(|s: &mut crate::State| s.pages.layer_dialog.focus_open = false)
        .build(k, layer);
    // end

    vec![
        ("Action", action_trigger),
        ("Informational", info_trigger),
        ("Action", action_trigger_2),
        ("Form", form_trigger),
        ("Search", search_trigger),
        ("Separator", separator_trigger),
        ("Split Action", split_triggers),
        ("Cancel", cancel_trigger),
        ("Alert", alert_trigger),
        ("Nested", nested_trigger),
        ("Pending", pending_trigger),
        ("Cleanup", cleanup_trigger),
        ("Size", size_trigger),
        ("Top Align", top_trigger),
        ("Max Height", max_height_triggers),
        ("German words", german_trigger),
        ("Transition Completion", complete_panel),
        ("Pointer Dismissal Disabled", pointer_trigger),
        ("Non-Modal", nonmodal_trigger),
        ("Trap Focus", trap_trigger),
        ("Swipe Left", swipe_left_trigger),
        ("Swipe Right", swipe_right_trigger),
        ("Swipe Up", swipe_up_trigger),
        ("Initial and Final Focus", focus_row),
    ]
}
