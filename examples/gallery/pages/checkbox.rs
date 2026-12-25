use kumo_rune::{Checkbox, CheckboxAppearance, CheckboxGroup, Theme, icons, say, type_};
use rune::{El, el, icon, row};

use super::Demos;

pub struct State {
    basic: bool,
    default: bool,
    checked: bool,
    indeterminate: bool,
    select_all: bool,
    error: bool,
    label_first: bool,
    group: [bool; 3],
    sr_only: [bool; 3],
    custom: [bool; 3],
    card: [bool; 4],
    card_horizontal: [bool; 4],
    own_legend: [bool; 3],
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

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.checkbox
}

const TRIO: [&str; 3] = ["email", "sms", "push"];
const CARD: [&str; 4] = ["gateway", "ai", "casb", "email"];

fn toggle(flags: &mut [bool], values: &[&str], value: &str, checked: bool) {
    if let Some(i) = values.iter().position(|v| *v == value) {
        flags[i] = checked;
    }
}

fn group3(legend: &str, flags: [bool; 3], pick: fn(&mut crate::State) -> &mut [bool; 3]) -> CheckboxGroup {
    CheckboxGroup::new(legend)
        .item("email", "Email notifications", flags[0])
        .item("sms", "SMS notifications", flags[1])
        .item("push", "Push notifications", flags[2])
        .on_change(move |s: &mut crate::State, value: String, checked: bool| {
            toggle(&mut pick(s)[..], &TRIO, &value, checked);
        })
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.checkbox;
    let basic = Checkbox::new("Accept terms and conditions", page.basic)
        .on_change(|s: &mut crate::State, on| state(s).basic = on)
        .build(k);
    let default = Checkbox::new("Enable notifications", page.default)
        .on_change(|s: &mut crate::State, on| state(s).default = on)
        .build(k);
    let checked = Checkbox::new("I agree", page.checked)
        .on_change(|s: &mut crate::State, on| state(s).checked = on)
        .build(k);
    let indeterminate = Checkbox::new("Select all", page.select_all)
        .indeterminate(page.indeterminate)
        .on_change(|s: &mut crate::State, on| {
            let page = state(s);
            page.select_all = on;
            page.indeterminate = on;
        })
        .build(k);
    let label_first = Checkbox::new("Remember me", page.label_first)
        .control_first(false)
        .on_change(|s: &mut crate::State, on| state(s).label_first = on)
        .build(k);
    let disabled = Checkbox::new("Disabled option", false).disabled(true).build(k);
    let error = Checkbox::new("Invalid option", page.error)
        .invalid(true)
        .on_change(|s: &mut crate::State, on| state(s).error = on)
        .build(k);

    let group = group3("Email preferences", page.group, |s| &mut state(s).group)
        .description("Choose how you'd like to receive updates")
        .build(k);
    let group_error = CheckboxGroup::new("Required preferences")
        .error(Some("Please select at least one notification method"))
        .item("email", "Email", false)
        .item_invalid()
        .item("sms", "SMS", false)
        .item_invalid()
        .build(k);

    let cards = [
        ("gateway", "Web traffic", "Uploads and downloads through Gateway HTTP policies."),
        ("ai", "AI prompts", "Prompts sent to AI apps, and the responses they return."),
        ("casb", "SaaS and cloud storage", "Files stored in connected apps and cloud accounts."),
        ("email", "Outbound email", "Email leaving your organization."),
    ];
    let card_group = |flags: [bool; 4], horizontal: bool, pick: fn(&mut crate::State) -> &mut [bool; 4]| {
        let mut group = CheckboxGroup::new("Where should this profile scan?")
            .appearance(CheckboxAppearance::Card)
            .horizontal(horizontal);
        for (i, (value, label, description)) in cards.iter().enumerate() {
            group = group.described_item(*value, *label, *description, flags[i]);
        }
        group
            .on_change(move |s: &mut crate::State, value: String, checked: bool| {
                toggle(&mut pick(s)[..], &CARD, &value, checked);
            })
            .build(k)
    };
    let card = card_group(page.card, false, |s| &mut state(s).card);
    let card_horizontal = el().w_full().child(card_group(page.card_horizontal, true, |s| &mut state(s).card_horizontal));

    let sr_only = group3("Notification preferences", page.sr_only, |s| &mut state(s).sr_only)
        .hide_legend()
        .build(k);
    let custom = group3("Notification preferences", page.custom, |s| &mut state(s).custom)
        .legend_style(type_::SM, k.text_subtle)
        .build(k);

    let own_legend = group3("Notification preferences", page.own_legend, |s| &mut state(s).own_legend)
        .legend_content(
            row()
                .gap(6.0)
                .items_center()
                .child(icon(&icons::ENVELOPE, 16.0).color(k.text_subtle).a11y_hidden())
                .child(say("Notification preferences", type_::SM, k.text_subtle)),
        )
        .build(k);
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
