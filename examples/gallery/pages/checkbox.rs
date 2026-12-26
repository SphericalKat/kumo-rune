use kumo_rune::{Checkbox, CheckboxAppearance, CheckboxGroup, Theme, icons, say, type_};
use rune::{El, el, icon, row};

use super::Demos;

pub struct State {
    // code: Basic
    basic: bool,
    // end
    // code: Default
    default: bool,
    // end
    // code: Checked
    checked: bool,
    // end
    // code: Indeterminate
    indeterminate: bool,
    select_all: bool,
    // end
    // code: Label First Layout
    label_first: bool,
    // end
    // code: Error
    error: bool,
    // end
    // code: Checkbox Group
    group: [bool; 3],
    // end
    // code: Checkbox Card
    card: [bool; 4],
    // end
    // code: Checkbox Card (Horizontal)
    card_horizontal: [bool; 4],
    // end
    // code: Visually Hidden Legend
    sr_only: [bool; 3],
    // end
    // code: Custom Legend Styling
    custom: [bool; 3],
    // end
    // code: Legend Content
    own_legend: [bool; 3],
    // end
}

impl Default for State {
    fn default() -> State {
        State {
            basic: false,
            default: false,
            checked: true,
            indeterminate: true,
            select_all: false,
            error: false,
            label_first: false,
            group: [true, false, false],
            sr_only: [true, false, false],
            custom: [true, false, false],
            card: [true, false, false, false],
            card_horizontal: [true, false, false, false],
            own_legend: [true, false, false],
        }
    }
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = Checkbox::new("Accept terms and conditions", s.pages.checkbox.basic)
        .on_change(|s: &mut crate::State, on| s.pages.checkbox.basic = on)
        .build(k);
    // end

    // code: Default
    let default = Checkbox::new("Enable notifications", s.pages.checkbox.default)
        .on_change(|s: &mut crate::State, on| s.pages.checkbox.default = on)
        .build(k);
    // end

    // code: Checked
    let checked = Checkbox::new("I agree", s.pages.checkbox.checked)
        .on_change(|s: &mut crate::State, on| s.pages.checkbox.checked = on)
        .build(k);
    // end

    // code: Indeterminate
    let indeterminate = Checkbox::new("Select all", s.pages.checkbox.select_all)
        .indeterminate(s.pages.checkbox.indeterminate)
        .on_change(|s: &mut crate::State, on| {
            s.pages.checkbox.select_all = on;
            s.pages.checkbox.indeterminate = on;
        })
        .build(k);
    // end

    // code: Label First Layout
    let label_first = Checkbox::new("Remember me", s.pages.checkbox.label_first)
        .control_first(false)
        .on_change(|s: &mut crate::State, on| s.pages.checkbox.label_first = on)
        .build(k);
    // end

    // code: Disabled
    let disabled = Checkbox::new("Disabled option", false).disabled(true).build(k);
    // end

    // code: Error
    let error = Checkbox::new("Invalid option", s.pages.checkbox.error)
        .invalid(true)
        .on_change(|s: &mut crate::State, on| s.pages.checkbox.error = on)
        .build(k);
    // end

    // code: Checkbox Group
    let group = CheckboxGroup::new("Email preferences")
        .item("email", "Email notifications", s.pages.checkbox.group[0])
        .item("sms", "SMS notifications", s.pages.checkbox.group[1])
        .item("push", "Push notifications", s.pages.checkbox.group[2])
        .on_change(|s: &mut crate::State, value: String, checked: bool| match value.as_str() {
            "email" => s.pages.checkbox.group[0] = checked,
            "sms" => s.pages.checkbox.group[1] = checked,
            "push" => s.pages.checkbox.group[2] = checked,
            _ => {}
        })
        .description("Choose how you'd like to receive updates")
        .build(k);
    // end

    // code: Checkbox Group with Error
    let group_error = CheckboxGroup::new("Required preferences")
        .error(Some("Please select at least one notification method"))
        .item("email", "Email", false)
        .item_invalid()
        .item("sms", "SMS", false)
        .item_invalid()
        .build(k);
    // end

    // code: Checkbox Card
    let card = CheckboxGroup::new("Where should this profile scan?")
        .appearance(CheckboxAppearance::Card)
        .horizontal(false)
        .described_item(
            "gateway",
            "Web traffic",
            "Uploads and downloads through Gateway HTTP policies.",
            s.pages.checkbox.card[0],
        )
        .described_item(
            "ai",
            "AI prompts",
            "Prompts sent to AI apps, and the responses they return.",
            s.pages.checkbox.card[1],
        )
        .described_item(
            "casb",
            "SaaS and cloud storage",
            "Files stored in connected apps and cloud accounts.",
            s.pages.checkbox.card[2],
        )
        .described_item("email", "Outbound email", "Email leaving your organization.", s.pages.checkbox.card[3])
        .on_change(|s: &mut crate::State, value: String, checked: bool| match value.as_str() {
            "gateway" => s.pages.checkbox.card[0] = checked,
            "ai" => s.pages.checkbox.card[1] = checked,
            "casb" => s.pages.checkbox.card[2] = checked,
            "email" => s.pages.checkbox.card[3] = checked,
            _ => {}
        })
        .build(k);
    // end

    // code: Checkbox Card (Horizontal)
    let card_horizontal = el().w_full().child(
        CheckboxGroup::new("Where should this profile scan?")
            .appearance(CheckboxAppearance::Card)
            .horizontal(true)
            .described_item(
                "gateway",
                "Web traffic",
                "Uploads and downloads through Gateway HTTP policies.",
                s.pages.checkbox.card_horizontal[0],
            )
            .described_item(
                "ai",
                "AI prompts",
                "Prompts sent to AI apps, and the responses they return.",
                s.pages.checkbox.card_horizontal[1],
            )
            .described_item(
                "casb",
                "SaaS and cloud storage",
                "Files stored in connected apps and cloud accounts.",
                s.pages.checkbox.card_horizontal[2],
            )
            .described_item(
                "email",
                "Outbound email",
                "Email leaving your organization.",
                s.pages.checkbox.card_horizontal[3],
            )
            .on_change(|s: &mut crate::State, value: String, checked: bool| match value.as_str() {
                "gateway" => s.pages.checkbox.card_horizontal[0] = checked,
                "ai" => s.pages.checkbox.card_horizontal[1] = checked,
                "casb" => s.pages.checkbox.card_horizontal[2] = checked,
                "email" => s.pages.checkbox.card_horizontal[3] = checked,
                _ => {}
            })
            .build(k),
    );
    // end

    // code: Visually Hidden Legend
    let sr_only = CheckboxGroup::new("Notification preferences")
        .hide_legend()
        .item("email", "Email notifications", s.pages.checkbox.sr_only[0])
        .item("sms", "SMS notifications", s.pages.checkbox.sr_only[1])
        .item("push", "Push notifications", s.pages.checkbox.sr_only[2])
        .on_change(|s: &mut crate::State, value: String, checked: bool| match value.as_str() {
            "email" => s.pages.checkbox.sr_only[0] = checked,
            "sms" => s.pages.checkbox.sr_only[1] = checked,
            "push" => s.pages.checkbox.sr_only[2] = checked,
            _ => {}
        })
        .build(k);
    // end

    // code: Custom Legend Styling
    let custom = CheckboxGroup::new("Notification preferences")
        .legend_style(type_::SM, k.text_subtle)
        .item("email", "Email notifications", s.pages.checkbox.custom[0])
        .item("sms", "SMS notifications", s.pages.checkbox.custom[1])
        .item("push", "Push notifications", s.pages.checkbox.custom[2])
        .on_change(|s: &mut crate::State, value: String, checked: bool| match value.as_str() {
            "email" => s.pages.checkbox.custom[0] = checked,
            "sms" => s.pages.checkbox.custom[1] = checked,
            "push" => s.pages.checkbox.custom[2] = checked,
            _ => {}
        })
        .build(k);
    // end

    // code: Legend Content
    let own_legend = CheckboxGroup::new("Notification preferences")
        .legend_content(
            row()
                .gap(6.0)
                .items_center()
                .child(icon(&icons::ENVELOPE, 16.0).color(k.text_subtle).a11y_hidden())
                .child(say("Notification preferences", type_::SM, k.text_subtle)),
        )
        .item("email", "Email notifications", s.pages.checkbox.own_legend[0])
        .item("sms", "SMS notifications", s.pages.checkbox.own_legend[1])
        .item("push", "Push notifications", s.pages.checkbox.own_legend[2])
        .on_change(|s: &mut crate::State, value: String, checked: bool| match value.as_str() {
            "email" => s.pages.checkbox.own_legend[0] = checked,
            "sms" => s.pages.checkbox.own_legend[1] = checked,
            "push" => s.pages.checkbox.own_legend[2] = checked,
            _ => {}
        })
        .build(k);
    // end

    vec![
        ("Basic", basic),
        ("Default", default),
        ("Checked", checked),
        ("Indeterminate", indeterminate),
        ("Label First Layout", label_first),
        ("Disabled", disabled),
        ("Error", error),
        ("Checkbox Group", group),
        ("Checkbox Group with Error", group_error),
        ("Checkbox Card", card),
        ("Checkbox Card (Horizontal)", card_horizontal),
        ("Visually Hidden Legend", sr_only),
        ("Custom Legend Styling", custom),
        ("Legend Content", own_legend),
    ]
}
