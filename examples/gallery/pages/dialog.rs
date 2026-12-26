use kumo_rune::{
    Button, Combobox, Dialog, DialogSize, Dropdown, DropdownItem, Modality, Select, SelectState, SuggestState, Theme, icons,
    type_,
};
use rune::{El, Span, TextStyle, TxHandler, col, el, rich, row};

use super::Demos;

pub struct State {
    open: [bool; 10],
    sizes_open: Option<usize>,
    select: SelectState,
    region: Option<String>,
    combo: SuggestState,
    combo_region: Option<String>,
    menu_open: bool,
    complete_open: bool,
    complete_text: String,
    pointer_open: bool,
    nonmodal_open: bool,
    trap_open: bool,
    focus_open: bool,
    confirm_count: u32,
    return_count: u32,
}

impl Default for State {
    fn default() -> State {
        State {
            open: [false; 10],
            sizes_open: None,
            select: SelectState::new(),
            region: None,
            combo: SuggestState::default(),
            combo_region: None,
            menu_open: false,
            complete_open: false,
            complete_text: String::new(),
            pointer_open: false,
            nonmodal_open: false,
            trap_open: false,
            focus_open: false,
            confirm_count: 0,
            return_count: 0,
        }
    }
}

fn page(s: &mut crate::State) -> &mut State {
    &mut s.pages.dialog
}

fn set_open(i: usize) -> impl Fn(&mut crate::State) + 'static {
    move |s: &mut crate::State| page(s).open[i] = true
}

fn set_closed(i: usize) -> impl Fn(&mut crate::State) + 'static {
    move |s: &mut crate::State| page(s).open[i] = false
}

fn close_handler(i: usize) -> TxHandler {
    TxHandler::new(move |s: &mut crate::State, _| page(s).open[i] = false)
}

fn title(text: &str, style: TextStyle, k: &Theme) -> El {
    kumo_rune::say_pretty(text.to_owned(), TextStyle { weight: 600.0, ..style }, k.text_default)
        .role("heading")
        .level(2)
        .wrap()
}

fn close_button(close: TxHandler, k: &Theme) -> El {
    Button::icon_only(&icons::X, "Close").ghost().on_press(close).build(k)
}

fn header(title_text: &str, style: TextStyle, close: TxHandler, k: &Theme) -> El {
    row()
        .w_full()
        .items_start()
        .justify_between()
        .gap(16.0)
        .mb(16.0)
        .child(title(title_text, style, k).shrink())
        .child(close_button(close, k))
}

fn actions(buttons: Vec<El>, k: &Theme) -> El {
    let _ = k;
    row().w_full().justify_end().gap(8.0).mt(32.0).children(buttons)
}

fn lorem() -> &'static str {
    "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore \
     magna aliqua."
}

fn simple_dialog(title_text: &str, text: &str, actions_el: Option<El>, close: TxHandler, k: &Theme) -> El {
    col()
        .w_full()
        .padding(32.0)
        .child(header(title_text, type_::XL, close, k))
        .child(kumo_rune::say(text.to_owned(), type_::MD, k.text_subtle).wrap())
        .children(actions_el)
}

fn rich_text(content: &str, mono_ranges: &[(usize, usize)], cut: usize, k: &Theme) -> El {
    let (head, tail) = content.split_at(cut);
    let tail = tail.trim_start();
    let lead = cut + content[cut..].len() - content[cut..].trim_start().len();
    let spans = |offset: usize, len: usize| -> Vec<Span> {
        mono_ranges
            .iter()
            .filter(|&&(s, e)| s >= offset && e <= offset + len)
            .map(|&(s, e)| Span::new(s - offset, e - offset).mono())
            .collect()
    };
    let first = rich(head.to_owned(), spans(0, head.len()))
        .font(type_::MD)
        .color(k.text_subtle)
        .wrap()
        .wrap_greedy();
    let rest = rich(tail.to_owned(), spans(lead, tail.len()))
        .font(type_::MD)
        .color(k.text_subtle)
        .wrap()
        .wrap_greedy();
    col().w_full().child(first).child(rest)
}

fn alert_dialog(
    title_text: &str,
    text: &str,
    filled: bool,
    destructive_label: &str,
    close: TxHandler,
    k: &Theme,
) -> El {
    let mark = if filled { &icons::WARNING_FILL } else { &icons::WARNING };
    let badge = row()
        .size(40.0, 40.0)
        .center()
        .radius(20.0)
        .fill(k.danger.alpha(k.danger.a * 0.2))
        .child(kumo_rune_icon(mark, 20.0, k.text_danger));
    let head = row()
        .w_full()
        .items_center()
        .gap(12.0)
        .mb(16.0)
        .child(badge)
        .child(title(title_text, type_::LG, k));
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let delete = Button::new(destructive_label).destructive().on_press(close).build(k);
    col()
        .w_full()
        .padding(32.0)
        .child(head)
        .child(kumo_rune::say(text.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(actions(vec![cancel, delete], k))
}

fn kumo_rune_icon(icon: &'static rune::Icon, size: f32, color: rune::Color) -> El {
    rune::icon(icon, size).color(color).a11y_hidden()
}

fn sizes_content(label: &str, size: &str, width: &str, close: TxHandler, k: &Theme) -> El {
    let before = "This ";
    let code = format!("size=\"{size}\"");
    let content = format!("This {code} dialog should stay at {width} wide regardless of the content below.");
    let range = (before.len(), before.len() + code.len());
    let cut = before.len() + code.len() + " dialog".len();
    let desc = rich_text(&content, &[range], cut, k);
    let widths = [134.047, 84.844, 84.641, 74.609, 83.656, 114.141];
    let th = |text: &str, i: usize| {
        row()
            .w(widths[i])
            .px(12.0)
            .py(8.0)
            .child(kumo_rune::say(text.to_owned(), TextStyle { weight: 700.0, ..type_::SM }, k.text_default))
    };
    let td = |text: &str, i: usize, ink: rune::Color| {
        row()
            .w(widths[i])
            .px(12.0)
            .py(8.0)
            .child(kumo_rune::say(text.to_owned(), type_::SM, ink))
    };
    let head = row()
        .w_fit()
        .fill(k.elevated)
        .children(
            ["Resource", "Region", "Status", "Latency", "Requests", "Last Deployed"]
                .iter()
                .enumerate()
                .map(|(i, t)| th(t, i)),
        );
    let rows_data = [
        ["api-gateway-prod", "us-east-1", "Healthy", "12ms", "1,234,567", "2026-06-23"],
        ["worker-analytics", "eu-west-1", "Degraded", "89ms", "456,789", "2026-06-22"],
    ];
    let rows: Vec<El> = rows_data
        .iter()
        .enumerate()
        .map(|(r, cells)| {
            let line = row().w_fit().h(35.0625);
            let line = if r > 0 { line.border_sides([0.5, 0.0, 0.0, 0.0], k.hairline).border_layout() } else { line };
            line.children(cells.iter().enumerate().map(|(i, text)| {
                let ink = match (r, i) {
                    (0, 2) => k.text_success,
                    (1, 2) => k.text_warning,
                    _ => k.text_default,
                };
                td(text, i, ink)
            }))
        })
        .collect();
    let table = col().w_fit().child(head).child(col().w_fit().children(rows));
    let table_box = col()
        .w_full()
        .scroll_x()
        .radius(6.0)
        .clip_rounded(6.0)
        .border(1.0, k.line)
        .border_layout()
        .mt(16.0)
        .child(table);
    col()
        .w_full()
        .padding(32.0)
        .child(header(&format!("{label} Dialog"), type_::XL, close.clone(), k))
        .child(desc)
        .child(table_box)
        .child(
            row()
                        .w_full()
                .justify_end()
                .gap(8.0)
                .mt(24.0)
                .child(Button::new("Close").on_press(close).build(k)),
        )
}

fn regions() -> [(&'static str, &'static str); 4] {
    [
        ("us-east", "US East"),
        ("us-west", "US West"),
        ("eu-west", "EU West"),
        ("ap-south", "AP South"),
    ]
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let (width, height) = s.window.get();
    let p = &s.pages.dialog;
    for i in [0usize, 5] {
        let close = close_handler(i);
        let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
        let save = Button::new("Save").primary().on_press(close.clone()).build(k);
        Dialog::new(format!("dialog-{i}"), "Save changes", p.open[i])
            .text(lorem())
            .content(simple_dialog("Save changes", lorem(), Some(actions(vec![cancel, save], k)), close, k))
            .on_close(set_closed(i))
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(1);
        Dialog::new("dialog-1", "Modal Title", p.open[1])
            .text(lorem())
            .content(simple_dialog("Modal Title", lorem(), None, close, k))
            .on_close(set_closed(1))
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    let size_meta = [
        (DialogSize::Sm, "Small", "sm", "288px"),
        (DialogSize::Base, "Base", "base", "384px"),
        (DialogSize::Lg, "Large", "lg", "512px"),
        (DialogSize::Xl, "Extra Large", "xl", "768px"),
    ];
    for (idx, &(size, label, key, px)) in size_meta.iter().enumerate() {
        let close = TxHandler::new(move |s: &mut crate::State, _| page(s).sizes_open = None);
        Dialog::new(format!("dialog-size-{key}"), format!("{label} Dialog"), p.sizes_open == Some(idx))
            .size(size)
            .text(format!(
                "This size=\"{key}\" dialog should stay at {px} wide regardless of the content below."
            ))
            .content(sizes_content(label, key, px, close.clone(), k))
            .on_close(move |s: &mut crate::State| page(s).sizes_open = None)
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(3);
        Dialog::new("dialog-3", "Delete Account?", p.open[3])
            .text("This action cannot be undone. All your data will be permanently removed from our servers. Are you sure \
                 you want to proceed?")
            .alert()
            .content(alert_dialog(
                "Delete Account?",
                "This action cannot be undone. All your data will be permanently removed from our servers. Are you sure \
                 you want to proceed?",
                true,
                "Delete Account",
                close.clone(),
                k,
            ))
            .on_close(set_closed(3))
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(4);
        Dialog::new("dialog-4", "Delete Project?", p.open[4])
            .text("This action cannot be undone. This will permanently delete the project and all associated data.")
            .alert()
            .content(alert_dialog(
                "Delete Project?",
                "This action cannot be undone. This will permanently delete the project and all associated data.",
                false,
                "Delete",
                close.clone(),
                k,
            ))
            .on_close(set_closed(4))
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(6);
        let before = "This dialog uses ";
        let code = "className=\"max-w-lg\"";
        let content = format!(
            "{before}{code} and should stay capped around 512px on desktop."
        );
        let range = (before.len(), before.len() + code.len());
        let desc = rich_text(&content, &[range], before.len() + code.len(), k);
        let long = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let box_el = row()
            .w_full()
            .mt(16.0)
            .radius(6.0)
            .border(1.0, k.line)
            .border_layout()
            .fill(k.recessed)
            .padding(12.0)
            .child(kumo_rune::say(long.to_owned(), type_::MONO, k.text_default).truncate());
        let content_el = col()
            .w_full()
            .padding(32.0)
            .child(header("Max width override", type_::XL, close.clone(), k))
            .child(desc)
            .child(box_el);
        Dialog::new("dialog-6", "Max width override", p.open[6])
            .text(content)
            .content(content_el)
            .on_close(set_closed(6))
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(7);
        let mut select = Select::new(&s.ui, "dialog-select", &p.select, |s: &mut crate::State| &mut page(s).select)
            .name("Region")
            .placeholder("Select region...")
            .width(320.0)
            .current(p.region.as_deref())
            .on_change(|s: &mut crate::State, id| page(s).region = Some(id.to_owned()));
        for (id, label) in regions() {
            select = select.option(id, label);
        }
        let select_el = select.build(k, layer);
        let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
        let create = Button::new("Create").primary().on_press(close.clone()).build(k);
        let content = col()
            .w_full()
            .padding(32.0)
            .child(header("Create Resource", type_::XL, close.clone(), k))
            .child(
                kumo_rune::say("Select a region for your new resource.", type_::MD, k.text_subtle).wrap()
                    .mb(16.0),
            )
            .child(select_el)
            .child(actions(vec![cancel, create], k));
        Dialog::new("dialog-7", "Create Resource", p.open[7])
            .text("Select a region for your new resource.")
            .content(content)
            .on_close(set_closed(7))
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(8);
        let mut combo = Combobox::new("dialog-combo", "Region", &p.combo, |s: &mut crate::State| {
            &mut page(s).combo
        })
        .placeholder("Search regions...")
        .current(p.combo_region.as_deref())
        .on_change(|s: &mut crate::State, id| page(s).combo_region = id.map(str::to_owned));
        for (id, label) in regions() {
            combo = combo.option(id, label);
        }
        let combo_el = combo.build(k, layer);
        let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
        let create = Button::new("Create").primary().on_press(close.clone()).build(k);
        let content = col()
            .w_full()
            .padding(32.0)
            .child(header("Create Resource", type_::XL, close.clone(), k))
            .child(
                kumo_rune::say("Search and select a region for your new resource.", type_::MD, k.text_subtle).wrap()
                    .mb(16.0),
            )
            .child(el().w_full().child(combo_el))
            .child(actions(vec![cancel, create], k));
        Dialog::new("dialog-8", "Create Resource", p.open[8])
            .text("Search and select a region for your new resource.")
            .content(content)
            .on_close(set_closed(8))
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(9);
        let dropdown = Dropdown::new(&s.ui, "dialog-dropdown", "Actions", p.menu_open)
            .align_offset(0.6)
            .item(DropdownItem::new("Edit"))
            .item(DropdownItem::new("Duplicate"))
            .separator()
            .item(DropdownItem::new("Delete").danger())
            .on_open_change(|s: &mut crate::State, open| page(s).menu_open = open)
            .build(Button::new("Actions"), k, layer);
        let content = col()
            .w_full()
            .padding(32.0)
            .child(header("Resource Actions", type_::XL, close.clone(), k))
            .child(
                kumo_rune::say("Choose an action for the selected resource.", type_::MD, k.text_subtle).wrap()
                    .mb(16.0),
            )
            .child(row().w_fit().child(dropdown))
            .child(
                row()
                    .w_full()
                    .justify_end()
                    .mt(32.0)
                    .child(Button::new("Close").on_press(close.clone()).build(k)),
            );
        Dialog::new("dialog-9", "Resource Actions", p.open[9])
            .text("Choose an action for the selected resource.")
            .content(content)
            .on_close(set_closed(9))
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(10);
        let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
        let save = Button::new("Save").primary().on_press(close.clone()).build(k);
        Dialog::new("dialog-complete", "Save changes", p.complete_open)
            .text(lorem())
            .content(simple_dialog("Save changes", lorem(), Some(actions(vec![cancel, save], k)), close, k))
            .on_close(|s: &mut crate::State| page(s).complete_open = false)
            .on_open_change_complete(|s: &mut crate::State, open| {
                let word = if open { "opened" } else { "closed" }; let st = page(s); let old = st.complete_text.clone(); st.complete_text = if old.is_empty() { word.into() } else { format!("{old}, {word}") };
            })
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = close_handler(11);
        let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
        Dialog::new("dialog-pointer", "Keep open", p.pointer_open)
            .text("A press outside does not close this dialog. Escape and Cancel do.")
            .content(simple_dialog("Keep open", lorem(), Some(actions(vec![cancel], k)), close, k))
            .on_close(|s: &mut crate::State| page(s).pointer_open = false)
            .disable_pointer_dismissal(true)
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = TxHandler::new(|s: &mut crate::State, _| page(s).nonmodal_open = false);
        let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
        Dialog::new("dialog-nonmodal", "Non-modal", p.nonmodal_open)
            .text("Tab leaves this dialog and closes it. The wheel scrolls the page. A press on the scrim closes it.")
            .content(simple_dialog("Non-modal", lorem(), Some(actions(vec![cancel], k)), close, k))
            .on_close(|s: &mut crate::State| page(s).nonmodal_open = false)
            .modal(Modality::NonModal)
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    {
        let close = TxHandler::new(|s: &mut crate::State, _| page(s).trap_open = false);
        let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
        Dialog::new("dialog-trap", "Trap focus", p.trap_open)
            .text("Tab stays inside this dialog. The wheel scrolls the page behind it.")
            .content(simple_dialog("Trap focus", lorem(), Some(actions(vec![cancel], k)), close, k))
            .on_close(|s: &mut crate::State| page(s).trap_open = false)
            .modal(Modality::TrapFocus)
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }

    {
        let close = TxHandler::new(|s: &mut crate::State, _| page(s).focus_open = false);
        let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
        let confirm = Button::new(format!("Confirm ({})", p.confirm_count))
            .key("dialog-confirm")
            .on_press(|s: &mut crate::State| page(s).confirm_count += 1)
            .build(k);
        Dialog::new("dialog-focus", "Focus", p.focus_open)
            .text("Focus starts on Confirm. Escape and Cancel close it, and focus returns to Return here.")
            .content(simple_dialog("Focus", lorem(), Some(actions(vec![cancel, confirm], k)), close, k))
            .on_close(|s: &mut crate::State| page(s).focus_open = false)
            .initial_focus("dialog-confirm")
            .final_focus("dialog-return")
            .ui(&s.ui).viewport(width, height)
            .build(k, layer);
    }
    let size_buttons = row().gap(8.0).children(size_meta.iter().enumerate().map(|(idx, &(_, label, _, px))| {
        Button::new(format!("{label} ({px})"))
            .on_press(move |s: &mut crate::State| page(s).sizes_open = Some(idx))
            .build(k)
    }));
    vec![
        (
            "With Actions",
            Button::new("Save changes").on_press(set_open(0)).build(k),
        ),
        ("Basic", Button::new("Click me").on_press(set_open(1)).build(k)),
        ("Sizes", size_buttons),
        (
            "Alert Dialog",
            Button::new("Delete Account").destructive().on_press(set_open(3)).build(k),
        ),
        (
            "Confirmation Dialog",
            Button::new("Delete Project").destructive().on_press(set_open(4)).build(k),
        ),
        (
            "With Actions",
            Button::new("Save changes").on_press(set_open(5)).build(k),
        ),
        (
            "Custom Max Width",
            Button::new("Open capped dialog").on_press(set_open(6)).build(k),
        ),
        ("With Select", Button::new("Open Form").on_press(set_open(7)).build(k)),
        ("With Combobox", Button::new("Open Form").on_press(set_open(8)).build(k)),
        ("With Dropdown", Button::new("Open Form").on_press(set_open(9)).build(k)),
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
            "Initial and Final Focus",
            row().gap(8.0)
                .child(Button::new("Open focus dialog").on_press(|s: &mut crate::State| page(s).focus_open = true).build(k))
                .child(
                    Button::new(format!("Return here ({})", p.return_count))
                        .key("dialog-return")
                        .on_press(|s: &mut crate::State| page(s).return_count += 1)
                        .build(k),
                ),
        ),
    ]
}
