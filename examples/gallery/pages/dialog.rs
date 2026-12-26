use kumo_rune::{
    Button, Combobox, Dialog, DialogSize, Dropdown, DropdownItem, Modality, Select, SelectState, SuggestState, Theme, icons,
    type_,
};
use rune::{El, Span, TextStyle, TxHandler, col, el, rich, row};

use super::Demos;

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.";
const DELETE_ACCOUNT: &str = "This action cannot be undone. All your data will be permanently removed from our servers. Are you sure you want to proceed?";
const DELETE_PROJECT: &str = "This action cannot be undone. This will permanently delete the project and all associated data.";
const LONG_NAME: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
const SIZE_WIDTHS: [f32; 6] = [134.047, 84.844, 84.641, 74.609, 83.656, 114.141];
const SIZE_ROWS: [[&str; 6]; 2] = [
    ["api-gateway-prod", "us-east-1", "Healthy", "12ms", "1,234,567", "2026-06-23"],
    ["worker-analytics", "eu-west-1", "Degraded", "89ms", "456,789", "2026-06-22"],
];

pub struct State {
    // code: With Actions | With Actions #2 | Basic | Alert Dialog | Confirmation Dialog | Custom Max Width | With Select | With Combobox | With Dropdown
    open: [bool; 10],
    // end
    // code: Sizes
    sizes_open: Option<usize>,
    // end
    // code: With Select
    select: SelectState,
    region: Option<String>,
    // end
    // code: With Combobox
    combo: SuggestState,
    combo_region: Option<String>,
    // end
    // code: With Dropdown
    menu_open: bool,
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
    // code: Initial and Final Focus
    focus_open: bool,
    confirm_count: u32,
    return_count: u32,
    // end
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

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    // code: With Actions
    let (width, height) = s.window.get();
    let with_actions = Button::new("Save changes")
        .on_press(|s: &mut crate::State| s.pages.dialog.open[0] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[0] = false);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let save = Button::new("Save").primary().on_press(close.clone()).build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Save changes", type_::XL, close, k))
        .child(kumo_rune::say(LOREM.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel).child(save));
    Dialog::new("dialog-0", "Save changes", s.pages.dialog.open[0])
        .text(LOREM)
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.open[0] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: With Actions #2
    let (width, height) = s.window.get();
    let with_actions_alt = Button::new("Save changes")
        .on_press(|s: &mut crate::State| s.pages.dialog.open[5] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[5] = false);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let save = Button::new("Save").primary().on_press(close.clone()).build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Save changes", type_::XL, close, k))
        .child(kumo_rune::say(LOREM.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel).child(save));
    Dialog::new("dialog-5", "Save changes", s.pages.dialog.open[5])
        .text(LOREM)
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.open[5] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: Basic
    let (width, height) = s.window.get();
    let basic = Button::new("Click me")
        .on_press(|s: &mut crate::State| s.pages.dialog.open[1] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[1] = false);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Modal Title", type_::XL, close, k))
        .child(kumo_rune::say(LOREM.to_owned(), type_::MD, k.text_subtle).wrap());
    Dialog::new("dialog-1", "Modal Title", s.pages.dialog.open[1])
        .text(LOREM)
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.open[1] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: Sizes
    let (width, height) = s.window.get();
    let sizes = [
        (DialogSize::Sm, "Small", "sm", "288px"),
        (DialogSize::Base, "Base", "base", "384px"),
        (DialogSize::Lg, "Large", "lg", "512px"),
        (DialogSize::Xl, "Extra Large", "xl", "768px"),
    ];
    for (idx, &(size, label, key, px)) in sizes.iter().enumerate() {
        let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.sizes_open = None);
        Dialog::new(format!("dialog-size-{key}"), format!("{label} Dialog"), s.pages.dialog.sizes_open == Some(idx))
            .size(size)
            .text(format!("This size=\"{key}\" dialog should stay at {px} wide regardless of the content below."))
            .content(sizes_content(label, key, px, close.clone(), k))
            .on_close(|s: &mut crate::State| s.pages.dialog.sizes_open = None)
            .ui(&s.ui)
            .viewport(width, height)
            .build(k, layer);
    }
    let sizes_buttons = row().gap(8.0).children(sizes.iter().enumerate().map(|(idx, &(_, label, _, px))| {
        Button::new(format!("{label} ({px})"))
            .on_press(move |s: &mut crate::State| s.pages.dialog.sizes_open = Some(idx))
            .build(k)
    }));
    // end

    // code: Alert Dialog
    let (width, height) = s.window.get();
    let delete_account = Button::new("Delete Account")
        .destructive()
        .on_press(|s: &mut crate::State| s.pages.dialog.open[3] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[3] = false);
    Dialog::new("dialog-3", "Delete Account?", s.pages.dialog.open[3])
        .text(DELETE_ACCOUNT)
        .alert()
        .content(alert_dialog(&icons::WARNING_FILL, "Delete Account?", DELETE_ACCOUNT, "Delete Account", close, k))
        .on_close(|s: &mut crate::State| s.pages.dialog.open[3] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: Confirmation Dialog
    let (width, height) = s.window.get();
    let delete_project = Button::new("Delete Project")
        .destructive()
        .on_press(|s: &mut crate::State| s.pages.dialog.open[4] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[4] = false);
    Dialog::new("dialog-4", "Delete Project?", s.pages.dialog.open[4])
        .text(DELETE_PROJECT)
        .alert()
        .content(alert_dialog(&icons::WARNING, "Delete Project?", DELETE_PROJECT, "Delete", close, k))
        .on_close(|s: &mut crate::State| s.pages.dialog.open[4] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: Custom Max Width
    let (width, height) = s.window.get();
    let open_capped = Button::new("Open capped dialog")
        .on_press(|s: &mut crate::State| s.pages.dialog.open[6] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[6] = false);
    let before = "This dialog uses ";
    let code = ".max_width(512.0)";
    let text = format!("{before}{code} and should stay capped around 512px on desktop.");
    let desc = rich_text(&text, (before.len(), before.len() + code.len()), before.len() + code.len(), k);
    let long = row()
        .w_full()
        .mt(16.0)
        .radius(6.0)
        .border(1.0, k.line)
        .border_layout()
        .fill(k.recessed)
        .padding(12.0)
        .child(kumo_rune::say(LONG_NAME.to_owned(), type_::MONO, k.text_default).truncate());
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Max width override", type_::XL, close, k))
        .child(desc)
        .child(long);
    Dialog::new("dialog-6", "Max width override", s.pages.dialog.open[6])
        .text(text)
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.open[6] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: With Select
    let (width, height) = s.window.get();
    let open_select = Button::new("Open Form")
        .on_press(|s: &mut crate::State| s.pages.dialog.open[7] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[7] = false);
    let select = Select::new(&s.ui, "dialog-select", &s.pages.dialog.select, |s: &mut crate::State| &mut s.pages.dialog.select)
        .name("Region")
        .placeholder("Select region...")
        .width(320.0)
        .current(s.pages.dialog.region.as_deref())
        .on_change(|s: &mut crate::State, id| s.pages.dialog.region = Some(id.to_owned()))
        .option("us-east", "US East")
        .option("us-west", "US West")
        .option("eu-west", "EU West")
        .option("ap-south", "AP South")
        .build(k, layer);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let create = Button::new("Create").primary().on_press(close.clone()).build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Create Resource", type_::XL, close, k))
        .child(kumo_rune::say("Select a region for your new resource.", type_::MD, k.text_subtle).wrap().mb(16.0))
        .child(select)
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel).child(create));
    Dialog::new("dialog-7", "Create Resource", s.pages.dialog.open[7])
        .text("Select a region for your new resource.")
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.open[7] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: With Combobox
    let (width, height) = s.window.get();
    let open_combo = Button::new("Open Form")
        .on_press(|s: &mut crate::State| s.pages.dialog.open[8] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[8] = false);
    let combo = Combobox::new("dialog-combo", "Region", &s.pages.dialog.combo, |s: &mut crate::State| &mut s.pages.dialog.combo)
        .placeholder("Search regions...")
        .current(s.pages.dialog.combo_region.as_deref())
        .on_change(|s: &mut crate::State, id| s.pages.dialog.combo_region = id.map(str::to_owned))
        .option("us-east", "US East")
        .option("us-west", "US West")
        .option("eu-west", "EU West")
        .option("ap-south", "AP South")
        .build(k, layer);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let create = Button::new("Create").primary().on_press(close.clone()).build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Create Resource", type_::XL, close, k))
        .child(kumo_rune::say("Search and select a region for your new resource.", type_::MD, k.text_subtle).wrap().mb(16.0))
        .child(el().w_full().child(combo))
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel).child(create));
    Dialog::new("dialog-8", "Create Resource", s.pages.dialog.open[8])
        .text("Search and select a region for your new resource.")
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.open[8] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: With Dropdown
    let (width, height) = s.window.get();
    let open_dropdown = Button::new("Open Form")
        .on_press(|s: &mut crate::State| s.pages.dialog.open[9] = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.open[9] = false);
    let dropdown = Dropdown::new(&s.ui, "dialog-dropdown", "Actions", s.pages.dialog.menu_open)
        .align_offset(0.6)
        .item(DropdownItem::new("Edit"))
        .item(DropdownItem::new("Duplicate"))
        .separator()
        .item(DropdownItem::new("Delete").danger())
        .on_open_change(|s: &mut crate::State, open| s.pages.dialog.menu_open = open)
        .build(Button::new("Actions"), k, layer);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Resource Actions", type_::XL, close.clone(), k))
        .child(kumo_rune::say("Choose an action for the selected resource.", type_::MD, k.text_subtle).wrap().mb(16.0))
        .child(row().w_fit().child(dropdown))
        .child(
            row()
                .w_full()
                .justify_end()
                .mt(32.0)
                .child(Button::new("Close").on_press(close).build(k)),
        );
    Dialog::new("dialog-9", "Resource Actions", s.pages.dialog.open[9])
        .text("Choose an action for the selected resource.")
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.open[9] = false)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: Transition Completion
    let (width, height) = s.window.get();
    let open_complete = Button::new("Open dialog")
        .on_press(|s: &mut crate::State| s.pages.dialog.complete_open = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.complete_open = false);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let save = Button::new("Save").primary().on_press(close.clone()).build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Save changes", type_::XL, close.clone(), k))
        .child(kumo_rune::say(LOREM.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel).child(save));
    Dialog::new("dialog-complete", "Save changes", s.pages.dialog.complete_open)
        .text(LOREM)
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.complete_open = false)
        .on_open_change_complete(|s: &mut crate::State, open| {
            let word = if open { "opened" } else { "closed" };
            let text = &mut s.pages.dialog.complete_text;
            if !text.is_empty() {
                text.push_str(", ");
            }
            text.push_str(word);
        })
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    let status = if s.pages.dialog.complete_text.is_empty() {
        "No completion yet.".to_owned()
    } else {
        s.pages.dialog.complete_text.clone()
    };
    let completion = col()
        .items_start()
        .gap(8.0)
        .child(open_complete)
        .child(kumo_rune::say(status, type_::MD, k.text_subtle));
    // end

    // code: Pointer Dismissal Disabled
    let (width, height) = s.window.get();
    let open_pointer = Button::new("Open dialog")
        .on_press(|s: &mut crate::State| s.pages.dialog.pointer_open = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.pointer_open = false);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Keep open", type_::XL, close, k))
        .child(kumo_rune::say(LOREM.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel));
    Dialog::new("dialog-pointer", "Keep open", s.pages.dialog.pointer_open)
        .text("A press outside does not close this dialog. Escape and Cancel do.")
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.pointer_open = false)
        .disable_pointer_dismissal(true)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: Non-Modal
    let (width, height) = s.window.get();
    let open_nonmodal = Button::new("Open non-modal")
        .on_press(|s: &mut crate::State| s.pages.dialog.nonmodal_open = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.nonmodal_open = false);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Non-Modal", type_::XL, close, k))
        .child(kumo_rune::say(LOREM.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel));
    Dialog::new("dialog-nonmodal", "Non-modal", s.pages.dialog.nonmodal_open)
        .text("Tab leaves this dialog and closes it. The wheel scrolls the page. A press on the scrim closes it.")
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.nonmodal_open = false)
        .modal(Modality::NonModal)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: Trap Focus
    let (width, height) = s.window.get();
    let open_trap = Button::new("Open trap focus")
        .on_press(|s: &mut crate::State| s.pages.dialog.trap_open = true)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.trap_open = false);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Trap focus", type_::XL, close, k))
        .child(kumo_rune::say(LOREM.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel));
    Dialog::new("dialog-trap", "Trap focus", s.pages.dialog.trap_open)
        .text("Tab stays inside this dialog. The wheel scrolls the page behind it.")
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.trap_open = false)
        .modal(Modality::TrapFocus)
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    // end

    // code: Initial and Final Focus
    let (width, height) = s.window.get();
    let open_focus = Button::new("Open focus dialog")
        .on_press(|s: &mut crate::State| s.pages.dialog.focus_open = true)
        .build(k);
    let return_here = Button::new(format!("Return here ({})", s.pages.dialog.return_count))
        .key("dialog-return")
        .on_press(|s: &mut crate::State| s.pages.dialog.return_count += 1)
        .build(k);
    let close = TxHandler::new(|s: &mut crate::State, _| s.pages.dialog.focus_open = false);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let confirm = Button::new(format!("Confirm ({})", s.pages.dialog.confirm_count))
        .key("dialog-confirm")
        .on_press(|s: &mut crate::State| s.pages.dialog.confirm_count += 1)
        .build(k);
    let content = col()
        .w_full()
        .padding(32.0)
        .child(header("Focus", type_::XL, close, k))
        .child(kumo_rune::say(LOREM.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel).child(confirm));
    Dialog::new("dialog-focus", "Focus", s.pages.dialog.focus_open)
        .text("Focus starts on Confirm. Escape and Cancel close it, and focus returns to Return here.")
        .content(content)
        .on_close(|s: &mut crate::State| s.pages.dialog.focus_open = false)
        .initial_focus("dialog-confirm")
        .final_focus("dialog-return")
        .ui(&s.ui)
        .viewport(width, height)
        .build(k, layer);
    let focus_buttons = row().gap(8.0).child(open_focus).child(return_here);
    // end

    vec![
        ("With Actions", with_actions),
        ("Basic", basic),
        ("Sizes", sizes_buttons),
        ("Alert Dialog", delete_account),
        ("Confirmation Dialog", delete_project),
        ("With Actions", with_actions_alt),
        ("Custom Max Width", open_capped),
        ("With Select", open_select),
        ("With Combobox", open_combo),
        ("With Dropdown", open_dropdown),
        ("Transition Completion", completion),
        ("Pointer Dismissal Disabled", open_pointer),
        ("Non-Modal", open_nonmodal),
        ("Trap Focus", open_trap),
        ("Initial and Final Focus", focus_buttons),
    ]
}

// code: Alert Dialog | Confirmation Dialog
fn alert_dialog(mark: &'static rune::Icon, title_text: &str, text: &str, destructive_label: &str, close: TxHandler, k: &Theme) -> El {
    let badge = row()
        .size(40.0, 40.0)
        .center()
        .radius(20.0)
        .fill(k.danger.alpha(k.danger.a * 0.2))
        .child(rune::icon(mark, 20.0).color(k.text_danger).a11y_hidden());
    let heading = kumo_rune::say_pretty(title_text.to_owned(), TextStyle { weight: 600.0, ..type_::LG }, k.text_default)
        .role("heading")
        .level(2)
        .wrap();
    let head = row().w_full().items_center().gap(12.0).mb(16.0).child(badge).child(heading);
    let cancel = Button::new("Cancel").on_press(close.clone()).build(k);
    let delete = Button::new(destructive_label).destructive().on_press(close).build(k);
    col()
        .w_full()
        .padding(32.0)
        .child(head)
        .child(kumo_rune::say(text.to_owned(), type_::MD, k.text_subtle).wrap())
        .child(row().w_full().justify_end().gap(8.0).mt(32.0).child(cancel).child(delete))
}
// end

// code: With Actions | With Actions #2 | Basic | Sizes | Custom Max Width | With Select | With Combobox | With Dropdown | Transition Completion | Pointer Dismissal Disabled | Non-Modal | Trap Focus | Initial and Final Focus
fn header(title_text: &str, style: TextStyle, close: TxHandler, k: &Theme) -> El {
    let heading = kumo_rune::say_pretty(title_text.to_owned(), TextStyle { weight: 600.0, ..style }, k.text_default)
        .role("heading")
        .level(2)
        .wrap();
    row()
        .w_full()
        .items_start()
        .justify_between()
        .gap(16.0)
        .mb(16.0)
        .child(heading.shrink())
        .child(Button::icon_only(&icons::X, "Close").ghost().on_press(close).build(k))
}
// end

// code: Sizes
fn sizes_content(label: &str, size: &str, width: &str, close: TxHandler, k: &Theme) -> El {
    let code = format!("size=\"{size}\"");
    let content = format!("This {code} dialog should stay at {width} wide regardless of the content below.");
    let lead = "This ".len();
    let cut = lead + code.len() + " dialog".len();
    let desc = rich_text(&content, (lead, lead + code.len()), cut, k);
    let head = row().w_fit().fill(k.elevated).children(
        ["Resource", "Region", "Status", "Latency", "Requests", "Last Deployed"]
            .iter()
            .enumerate()
            .map(|(i, text)| cell(text, SIZE_WIDTHS[i], TextStyle { weight: 700.0, ..type_::SM }, k.text_default)),
    );
    let rows: Vec<El> = SIZE_ROWS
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
                cell(text, SIZE_WIDTHS[i], type_::SM, ink)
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
        .child(row().w_full().justify_end().gap(8.0).mt(24.0).child(Button::new("Close").on_press(close).build(k)))
}

fn cell(text: &str, width: f32, style: TextStyle, ink: rune::Color) -> El {
    row().w(width).px(12.0).py(8.0).child(kumo_rune::say(text.to_owned(), style, ink))
}
// end

// code: Sizes | Custom Max Width
/// Text whose first part has one monospace range. The first part ends at `cut`.
fn rich_text(content: &str, mono: (usize, usize), cut: usize, k: &Theme) -> El {
    let (head, tail) = content.split_at(cut);
    let first = rich(head.to_owned(), vec![Span::new(mono.0, mono.1).mono()])
        .font(type_::MD)
        .color(k.text_subtle)
        .wrap()
        .wrap_greedy();
    let rest = rich(tail.trim_start().to_owned(), vec![])
        .font(type_::MD)
        .color(k.text_subtle)
        .wrap()
        .wrap_greedy();
    col().w_full().child(first).child(rest)
}
// end
