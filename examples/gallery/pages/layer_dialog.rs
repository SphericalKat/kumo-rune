use kumo_rune::{
    Button, ButtonVariant, DropdownItem, Field, Input, LayerDialog, LayerDialogAction, LayerDialogAlign, LayerDialogSize,
    Modality, SwipeDirection, Text, Theme, type_,
};
use rune::{El, Span, TextEdit, col, el, rich, row};

use super::{Demos, GERMAN};

pub struct State {
    open: [bool; 16],
    hostname: TextEdit,
    display: TextEdit,
    service: TextEdit,
    date: TextEdit,
    query: TextEdit,
    split_menus: [bool; 3],
    split_open: [bool; 3],
    email: TextEdit,
    profile_name: TextEdit,
    confirmation: TextEdit,
    nested: bool,
    pending: bool,
    cleanup: u32,
    size: LayerDialogSize,
    align: LayerDialogAlign,
    size_name: TextEdit,
    environment: TextEdit,
    size_host: TextEdit,
    size_date: TextEdit,
    complete_open: bool,
    complete_text: String,
    pointer_open: bool,
    nonmodal_open: bool,
    trap_open: bool,
    swipe_open: [bool; 3],
    focus_open: bool,
    confirm_count: u32,
    return_count: u32,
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

fn page(s: &mut crate::State) -> &mut State {
    &mut s.pages.layer_dialog
}

fn secondary(text: &str, k: &Theme) -> El {
    Text::new(text).secondary().pretty().build(k)
}

fn field(label: &str, input: El, k: &Theme) -> El {
    Field::new(label, input).build(k)
}

const WORKERS: [&str; 6] = [
    "production-api",
    "staging-api",
    "image-resizer",
    "auth-gateway",
    "email-router",
    "analytics-ingest",
];

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let (width, height) = s.window.get();
    let p = &s.pages.layer_dialog;
    let desktop = width >= 640.0;

    // 0 and 2: action dialog
    for idx in [0usize, 2] {
        let action = LayerDialogAction::new("Save hostname")
            .disabled(p.hostname.text.is_empty() || p.display.text.is_empty());
        let body = col()
            .w_full()
            .gap(20.0)
            .child(field(
                "Hostname",
                Input::new(&p.hostname)
                    .on_edit(|s: &mut crate::State| &mut page(s).hostname)
                    .build(k),
                k,
            ))
            .child(field(
                "Display name",
                Input::new(&p.display)
                    .on_edit(|s: &mut crate::State| &mut page(s).display)
                    .build(k),
                k,
            ));
        let key = format!("layer-action-{idx}");
        LayerDialog::new(&s.ui, key, "Configure custom hostname", body, p.open[idx])
            .description("Route requests for this hostname to your Worker.")
            .action(action)
            .viewport(width, height)
            .on_close(move |s: &mut crate::State| page(s).open[idx] = false)
            .build(k, layer);
    }

    // 1: informational
    {
        let body = col()
            .w_full()
            .gap(20.0)
            .child(
                row()
                    .w_full()
                    .radius(8.0)
                    .border(1.0, k.line)
                    .border_layout()
                    .padding(16.0)
                    .child(kumo_rune::say("Navigation and command shortcuts", type_::MD, k.text_subtle)),
            )
            .child(secondary(
                "The title frame stays visible and receives a divider once content scrolls.",
                k,
            ))
            .child(el().h(384.0));
        LayerDialog::new(&s.ui, "layer-info", "Keyboard shortcuts", body, p.open[1])
            .description("Browse available shortcuts without changing a setting.")
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[1] = false)
            .build(k, layer);
    }

    // 3: form
    {
        let body = col()
            .w_full()
            .gap(20.0)
            .child(field(
                "Service name",
                Input::new(&p.service)
                    .placeholder("production-api")
                    .on_edit(|s: &mut crate::State| &mut page(s).service)
                    .build(k),
                k,
            ))
            .child(field(
                "Compatibility date",
                Input::new(&p.date)
                    .placeholder("mm/dd/yyyy")
                    .on_edit(|s: &mut crate::State| &mut page(s).date)
                    .build(k),
                k,
            ));
        LayerDialog::new(&s.ui, "layer-form", "Create deployment", body, p.open[3])
            .description("The browser owns the form’s native validation and submission state.")
            .dismiss_label("Cancel")
            .action(LayerDialogAction::new("Create deployment"))
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[3] = false)
            .build(k, layer);
    }

    // 4: search
    {
        let query = p.query.text.trim().to_lowercase();
        let matches: Vec<&str> = WORKERS.iter().copied().filter(|w| w.contains(&query)).collect();
        let mut list = col().w_full().radius(8.0).clip_rounded(8.0).border(1.0, k.hairline).border_layout();
        if matches.is_empty() {
            list = list.child(secondary(&format!("No Workers match “{}”.", p.query.text), k));
        } else {
            for (i, worker) in matches.iter().enumerate() {
                let mut line = row().w_full().px(12.0).py(8.0).child(
                    kumo_rune::say((*worker).to_owned(), type_::MD, k.text_default),
                );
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
                Input::new(&p.query)
                    .placeholder("Search Workers")
                    .label("Search Workers")
                    .on_edit(|s: &mut crate::State| &mut page(s).query)
                    .build(k),
            )
            .child(list);
        LayerDialog::new(&s.ui, "layer-search", "Choose a Worker", body, p.open[4])
            .description("Select the Worker that handles requests for this route.")
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[4] = false)
            .build(k, layer);
    }

    // 5: separator
    {
        let body = col()
            .w_full()
            .child(secondary("production-api will deploy to the global network.", k))
            .child(LayerDialog::separator(k, desktop))
            .child(secondary("The deployment uses compatibility date 2026-10-26.", k));
        LayerDialog::new(&s.ui, "layer-separator", "Deployment summary", body, p.open[5])
            .description("Review the configuration before deploying.")
            .action(LayerDialogAction::new("Deploy"))
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[5] = false)
            .build(k, layer);
    }

    // 6: split actions
    {
        let menu_a = DropdownItem::new("Save as draft");
        let body_a = secondary(
            "The alternate save outcome is related to the primary action, so it lives in its split-button menu rather \
             than as an unrelated footer button.",
            k,
        );
        let action_a = LayerDialogAction::new("Save and deploy")
            .menu("Save options", p.split_menus[0], [menu_a])
            .on_menu_open(|s: &mut crate::State, open| page(s).split_menus[0] = open);
        LayerDialog::new(&s.ui, "layer-split-a", "Save deployment", body_a, p.split_open[0])
            .description("Deploy these changes now, or keep them as a draft.")
            .action(action_a)
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).split_open[0] = false)
            .build(k, layer);
        let body_b = secondary(
            "The destructive split button keeps every part of the action, including the menu trigger, visually \
             consistent.",
            k,
        );
        let action_b = LayerDialogAction::new("Delete deployment")
            .destructive()
            .menu("Delete options", p.split_menus[1], [DropdownItem::new("Delete and revoke tokens")])
            .on_menu_open(|s: &mut crate::State, open| page(s).split_menus[1] = open);
        LayerDialog::new(&s.ui, "layer-split-b", "Delete deployment", body_b, p.split_open[1])
            .description("This permanently removes the deployment and cannot be undone.")
            .alert(true)
            .action(action_b)
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).split_open[1] = false)
            .build(k, layer);
        let body_c = secondary(
            "When the action and every menu item are disabled, the menu trigger is disabled too, so the whole split \
             button reads as unavailable.",
            k,
        );
        let action_c = LayerDialogAction::new("Publish now")
            .disabled(true)
            .menu(
                "Publish options",
                p.split_menus[2],
                [
                    DropdownItem::new("Save as draft").disabled(true),
                    DropdownItem::new("Schedule publish").disabled(true),
                ],
            )
            .on_menu_open(|s: &mut crate::State, open| page(s).split_menus[2] = open);
        LayerDialog::new(&s.ui, "layer-split-c", "Publish deployment", body_c, p.split_open[2])
            .description("This deployment is locked while a review is in progress.")
            .action(action_c)
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).split_open[2] = false)
            .build(k, layer);
    }

    // 7: cancel
    {
        let body = col()
            .w_full()
            .gap(20.0)
            .child(field(
                "Display name",
                Input::new(&p.profile_name)
                    .on_edit(|s: &mut crate::State| &mut page(s).profile_name)
                    .build(k),
                k,
            ))
            .child(field(
                "Email address",
                Input::new(&p.email)
                    .on_edit(|s: &mut crate::State| &mut page(s).email)
                    .build(k),
                k,
            ));
        let action = LayerDialogAction::new("Save changes")
            .disabled(p.email.text.is_empty() || p.profile_name.text.is_empty());
        LayerDialog::new(&s.ui, "layer-cancel", "Edit profile", body, p.open[7])
            .description(
                "Update the profile information shown to your teammates. Changes are not saved until you confirm.",
            )
            .dismiss_label("Cancel")
            .action(action)
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[7] = false)
            .build(k, layer);
    }

    // 8: alert
    {
        let name = "example-worker";
        let before = "Deleting ";
        let content = format!("Deleting {name} is permanent.");
        let desc = rich(
            content,
            vec![Span::new(before.len(), before.len() + name.len()).weight(500.0).color(k.text_default)],
        )
        .font(type_::BASE)
        .color(k.text_subtle)
        .wrap();
        let label = rune::text(format!("Type {name} to confirm")).font(rune::TextStyle { weight: 500.0, ..type_::BASE }).color(k.text_default);
        let input_el = Input::new(&p.confirmation)
            .placeholder(name)
            .label(format!("Type {name} to confirm"))
            .on_edit(|s: &mut crate::State| &mut page(s).confirmation)
            .build(k);
        let body = col()
            .w_full()
            .gap(20.0)
            .child(secondary(
                "This deletes the Worker, deployments, and configuration. If this Worker consumes Queues, those \
                 connections are removed first. Queues, D1 databases, and messages stay in your account.",
                k,
            ))
            .child(col().w_full().gap(8.0).child(label).child(input_el));
        let action = LayerDialogAction::new("Delete Worker")
            .destructive()
            .disabled(p.confirmation.text != name);
        LayerDialog::new(&s.ui, "layer-alert", "Delete Worker", body, p.open[8])
            .description_el(desc)
            .alert(true)
            .action(action)
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[8] = false)
            .build(k, layer);
    }

    // 9: nested
    {
        let inner_body = secondary(
            "This nested alert is independently portaled and should dismiss back to the edit dialog.",
            k,
        );
        LayerDialog::new(&s.ui, "layer-nested-inner", "Discard unsaved changes?", inner_body, p.nested)
            .description("Your deployment edits will be permanently lost.")
            .size(LayerDialogSize::Sm)
            .alert(true)
            .trigger_key("discard-trigger")
            .action(LayerDialogAction::new("Discard changes").destructive())
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).nested = false)
            .build(k, layer);
        let body = col()
            .w_full()
            .gap(16.0)
            .child(secondary(
                "Opening a second dialog from this body should keep the first dialog beneath it and restore focus \
                 when it closes.",
                k,
            ))
            .child(
                Button::new("Discard changes")
                    .variant(ButtonVariant::SecondaryDestructive)
                    .with(El::w_fit)
                    .key("discard-trigger")
                    .on_press(|s: &mut crate::State| page(s).nested = true)
                    .build(k),
            );
        LayerDialog::new(&s.ui, "layer-nested", "Edit deployment", body, p.open[9])
            .description("Review the deployment settings before saving.")
            .action(LayerDialogAction::new("Save changes"))
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[9] = false)
            .build(k, layer);
    }

    // 10: pending
    {
        let body = secondary(
            "Programmatic closes still work, so a successful save can dismiss the dialog through `actionsRef` or a \
             controlled `open` prop.",
            k,
        );
        let action = LayerDialogAction::new("Save changes")
            .loading(p.pending)
            .on_press(|s: &mut crate::State| page(s).pending = true);
        LayerDialog::new(&s.ui, "layer-pending", "Save a setting", body, p.open[10])
            .description("While saving, Close, Escape, backdrop, and mobile swipe dismissals are blocked together.")
            .dismiss_disabled(p.pending)
            .action(action)
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[10] = false)
            .build(k, layer);
    }

    // 11: cleanup
    {
        let times = if p.cleanup == 1 { "time" } else { "times" };
        let body = secondary(&format!("Cleanup has run {} {times}.", p.cleanup), k);
        LayerDialog::new(&s.ui, "layer-cleanup", "Draft settings", body, p.open[11])
            .viewport(width, height)
            .on_close(|s: &mut crate::State| {
                let p = page(s);
                if p.open[11] {
                    p.cleanup += 1;
                }
                p.open[11] = false;
            })
            .build(k, layer);
    }

    // 12: size
    {
        let fields = if desktop {
            row()
                .w_full()
                .gap(20.0)
                .child(
                    el().grow(1.0).shrink().child(field(
                        "Service name",
                        Input::new(&p.size_name)
                            .on_edit(|s: &mut crate::State| &mut page(s).size_name)
                            .build(k),
                        k,
                    )),
                )
                .child(
                    el().grow(1.0).shrink().child(field(
                        "Environment",
                        Input::new(&p.environment)
                            .on_edit(|s: &mut crate::State| &mut page(s).environment)
                            .build(k),
                        k,
                    )),
                )
        } else {
            col()
                .w_full()
                .gap(20.0)
                .child(field(
                    "Service name",
                    Input::new(&p.size_name)
                        .on_edit(|s: &mut crate::State| &mut page(s).size_name)
                        .build(k),
                    k,
                ))
                .child(field(
                    "Environment",
                    Input::new(&p.environment)
                        .on_edit(|s: &mut crate::State| &mut page(s).environment)
                        .build(k),
                    k,
                ))
        };
        let second = if desktop {
            row()
                .w_full()
                .gap(20.0)
                .child(
                    el().grow(1.0).shrink().child(field(
                        "Hostname",
                        Input::new(&p.size_host)
                            .on_edit(|s: &mut crate::State| &mut page(s).size_host)
                            .build(k),
                        k,
                    )),
                )
                .child(
                    el().grow(1.0).shrink().child(field(
                        "Compatibility date",
                        Input::new(&p.size_date)
                            .on_edit(|s: &mut crate::State| &mut page(s).size_date)
                            .build(k),
                        k,
                    )),
                )
        } else {
            col()
                .w_full()
                .gap(20.0)
                .child(field(
                    "Hostname",
                    Input::new(&p.size_host)
                        .on_edit(|s: &mut crate::State| &mut page(s).size_host)
                        .build(k),
                    k,
                ))
                .child(field(
                    "Compatibility date",
                    Input::new(&p.size_date)
                        .on_edit(|s: &mut crate::State| &mut page(s).size_date)
                        .build(k),
                    k,
                ))
        };
        let body = col().w_full().gap(20.0).child(fields).child(second);
        LayerDialog::new(&s.ui, "layer-size", "Review deployment configuration", body, p.open[12])
            .description("Confirm the service details and routing configuration before this deployment is created.")
            .size(p.size)
            .action(LayerDialogAction::new("Create deployment"))
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[12] = false)
            .build(k, layer);
    }

    // 13: top align
    {
        let body = secondary("Mobile dialogs remain bottom sheets.", k);
        LayerDialog::new(&s.ui, "layer-top", "Top-aligned dialog", body, p.open[13])
            .align(LayerDialogAlign::Top)
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[13] = false)
            .build(k, layer);
    }

    // 14: max height
    {
        let mut list = col().w_full().gap(8.0);
        for i in 1..=40 {
            list = list.child(
                row()
                    .w_full()
                    .radius(8.0)
                    .border(1.0, k.line)
                    .border_layout()
                    .px(12.0)
                    .py(8.0)
                    .child(kumo_rune::say(format!("Entry {i}"), type_::MD, k.text_subtle)),
            );
        }
        LayerDialog::new(&s.ui, "layer-tall", "Audit log", list, p.open[14])
            .description("The dialog grows with its content until it reaches the viewport cap, then only the body scrolls.")
            .align(p.align)
            .action(LayerDialogAction::new("Export log"))
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[14] = false)
            .build(k, layer);
    }

    // 15: alert with German words
    {
        let de = Theme { words: &GERMAN, ..*k };
        let body = col().w_full().child(secondary("Der Eintrag wird dauerhaft entfernt.", &de));
        LayerDialog::new(&s.ui, "layer-german", "Eintrag löschen", body, p.open[15])
            .alert(true)
            .action(LayerDialogAction::new("Löschen"))
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).open[15] = false)
            .build(&de, layer);
    }

    {
        let body = secondary("The title and body stay in the raised card.", k);
        LayerDialog::new(&s.ui, "layer-complete", "Edit settings", body, p.complete_open)
            .description("Open or close the dialog to see when each motion ends.")
            .viewport(width, height)
            .on_close(|s: &mut crate::State| page(s).complete_open = false)
            .on_open_change_complete(|s: &mut crate::State, open| {
                let word = if open { "opened" } else { "closed" }; let st = page(s); let old = st.complete_text.clone(); st.complete_text = if old.is_empty() { word.into() } else { format!("{old}, {word}") };
            })
            .build(k, layer);
    }

    {
        let body = secondary("A press outside does not close this dialog. Escape and the close button do.", k);
        LayerDialog::new(&s.ui, "layer-pointer", "Keep open", body, p.pointer_open)
            .viewport(width, height)
            .disable_pointer_dismissal(true)
            .on_close(|s: &mut crate::State| page(s).pointer_open = false)
            .build(k, layer);
    }

    {
        let body = secondary("Tab leaves this dialog. A press on the scrim closes it.", k);
        LayerDialog::new(&s.ui, "layer-nonmodal", "Non-modal", body, p.nonmodal_open)
            .viewport(width, height)
            .modal(Modality::NonModal)
            .on_close(|s: &mut crate::State| page(s).nonmodal_open = false)
            .build(k, layer);
    }
    {
        let body = secondary("Tab stays inside this dialog. A press outside closes it.", k);
        LayerDialog::new(&s.ui, "layer-trap", "Trap focus", body, p.trap_open)
            .viewport(width, height)
            .modal(Modality::TrapFocus)
            .on_close(|s: &mut crate::State| page(s).trap_open = false)
            .build(k, layer);
    }

    {
        let body = secondary("Swipe the sheet left to close it. Phone width shows the sheet.", k);
        LayerDialog::new(&s.ui, "layer-swipe-left", "Swipe Left", body, p.swipe_open[0])
            .viewport(width, height)
            .swipe_direction(SwipeDirection::Left)
            .on_close(|s: &mut crate::State| page(s).swipe_open[0] = false)
            .build(k, layer);
    }
    {
        let body = secondary("Swipe the sheet right to close it. Phone width shows the sheet.", k);
        LayerDialog::new(&s.ui, "layer-swipe-right", "Swipe Right", body, p.swipe_open[1])
            .viewport(width, height)
            .swipe_direction(SwipeDirection::Right)
            .on_close(|s: &mut crate::State| page(s).swipe_open[1] = false)
            .build(k, layer);
    }
    {
        let body = secondary("Swipe the sheet up to close it. Phone width shows the sheet.", k);
        LayerDialog::new(&s.ui, "layer-swipe-up", "Swipe Up", body, p.swipe_open[2])
            .viewport(width, height)
            .swipe_direction(SwipeDirection::Up)
            .on_close(|s: &mut crate::State| page(s).swipe_open[2] = false)
            .build(k, layer);
    }
    {
        let body = col()
            .gap(8.0)
            .child(secondary(&format!("Focus starts on Confirm. Confirm pressed {} times.", p.confirm_count), k))
            .child(
                Button::new(format!("Confirm ({})", p.confirm_count))
                    .key("layer-confirm")
                    .on_press(|s: &mut crate::State| page(s).confirm_count += 1)
                    .build(k),
            );
        LayerDialog::new(&s.ui, "layer-focus", "Focus", body, p.focus_open)
            .viewport(width, height)
            .initial_focus("layer-confirm")
            .final_focus("layer-return")
            .on_close(|s: &mut crate::State| page(s).focus_open = false)
            .build(k, layer);
    }

    vec![
        (
            "Action",
            Button::new("Open settings")
                .on_press(|s: &mut crate::State| page(s).open[0] = true)
                .build(k),
        ),
        (
            "Informational",
            Button::new("Open keyboard shortcuts")
                .on_press(|s: &mut crate::State| page(s).open[1] = true)
                .build(k),
        ),
        (
            "Action",
            Button::new("Open settings")
                .on_press(|s: &mut crate::State| page(s).open[2] = true)
                .build(k),
        ),
        (
            "Form",
            Button::new("Create deployment")
                .on_press(|s: &mut crate::State| page(s).open[3] = true)
                .build(k),
        ),
        (
            "Search",
            Button::new("Choose a Worker")
                .on_press(|s: &mut crate::State| page(s).open[4] = true)
                .build(k),
        ),
        (
            "Separator",
            Button::new("Review deployment")
                .on_press(|s: &mut crate::State| page(s).open[5] = true)
                .build(k),
        ),
        (
            "Split Action",
            row()
                .w_full()
                .flex_wrap()
                .justify_center()
                .gap(12.0)
                .child(
                    Button::new("Edit deployment")
                        .on_press(|s: &mut crate::State| page(s).split_open[0] = true)
                        .build(k),
                )
                .child(
                    Button::new("Delete deployment")
                        .on_press(|s: &mut crate::State| page(s).split_open[1] = true)
                        .build(k),
                )
                .child(
                    Button::new("Publish locked deployment")
                        .on_press(|s: &mut crate::State| page(s).split_open[2] = true)
                        .build(k),
                ),
        ),
        (
            "Cancel",
            Button::new("Edit profile")
                .on_press(|s: &mut crate::State| page(s).open[7] = true)
                .build(k),
        ),
        (
            "Alert",
            Button::new("Delete Worker")
                .variant(ButtonVariant::SecondaryDestructive)
                .on_press(|s: &mut crate::State| page(s).open[8] = true)
                .build(k),
        ),
        (
            "Nested",
            Button::new("Edit deployment")
                .on_press(|s: &mut crate::State| page(s).open[9] = true)
                .build(k),
        ),
        (
            "Pending",
            Button::new("Save a setting")
                .on_press(|s: &mut crate::State| {
                    let p = page(s);
                    p.pending = false;
                    p.open[10] = true;
                })
                .build(k),
        ),
        (
            "Cleanup",
            Button::new("Open draft")
                .on_press(|s: &mut crate::State| page(s).open[11] = true)
                .build(k),
        ),
        (
            "Size",
            row()
                .flex_wrap()
                .gap(8.0)
                .children([
                    (LayerDialogSize::Sm, "Small"),
                    (LayerDialogSize::Base, "Default"),
                    (LayerDialogSize::Lg, "Large"),
                    (LayerDialogSize::Xl, "Extra large"),
                ]
                .map(|(size, label)| {
                    Button::new(label)
                        .on_press(move |s: &mut crate::State| {
                            let p = page(s);
                            p.size = size;
                            p.open[12] = true;
                        })
                        .build(k)
                })),
        ),
        (
            "Top Align",
            Button::new("Open top-aligned dialog")
                .on_press(|s: &mut crate::State| page(s).open[13] = true)
                .build(k),
        ),
        (
            "Max Height",
            row()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new("Centered, tall content")
                        .on_press(|s: &mut crate::State| {
                            let p = page(s);
                            p.align = LayerDialogAlign::Center;
                            p.open[14] = true;
                        })
                        .build(k),
                )
                .child(
                    Button::new("Top-aligned, tall content")
                        .on_press(|s: &mut crate::State| {
                            let p = page(s);
                            p.align = LayerDialogAlign::Top;
                            p.open[14] = true;
                        })
                        .build(k),
                ),
        ),
        (
            "German words",
            Button::new("Open German alert")
                .on_press(|s: &mut crate::State| page(s).open[15] = true)
                .build(k),
        ),
        (
            "Transition Completion",
            col().items_start().gap(8.0)
                .child(Button::new("Open dialog").on_press(|s: &mut crate::State| page(s).complete_open = true).build(k))
                .child(kumo_rune::say(
                    if p.complete_text.is_empty() { "No completion yet.".into() } else { p.complete_text.clone() },
                    type_::MD,
                    k.text_subtle,
                )),
        ),
        (
            "Pointer Dismissal Disabled",
            Button::new("Open dialog").on_press(|s: &mut crate::State| page(s).pointer_open = true).build(k),
        ),

        (
            "Non-Modal",
            Button::new("Open non-modal").on_press(|s: &mut crate::State| page(s).nonmodal_open = true).build(k),
        ),
        (
            "Trap Focus",
            Button::new("Open trap focus").on_press(|s: &mut crate::State| page(s).trap_open = true).build(k),
        ),
        (
            "Swipe Left",
            Button::new("Open swipe left").on_press(|s: &mut crate::State| page(s).swipe_open[0] = true).build(k),
        ),
        (
            "Swipe Right",
            Button::new("Open swipe right").on_press(|s: &mut crate::State| page(s).swipe_open[1] = true).build(k),
        ),
        (
            "Swipe Up",
            Button::new("Open swipe up").on_press(|s: &mut crate::State| page(s).swipe_open[2] = true).build(k),
        ),
        (
            "Initial and Final Focus",
            row().gap(8.0)
                .child(Button::new("Open focus layer").on_press(|s: &mut crate::State| page(s).focus_open = true).build(k))
                .child(
                    Button::new(format!("Return here ({})", p.return_count))
                        .key("layer-return")
                        .on_press(|s: &mut crate::State| page(s).return_count += 1)
                        .build(k),
                ),
        ),
    ]
}
