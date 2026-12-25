use kumo_rune::{Size, Switch, SwitchGroup, Theme, type_};
use rune::{El, GridTrack, col, el};

use super::Demos;

pub struct State {
    basic: bool,
    neutral: bool,
    custom_id: bool,
    group: [bool; 3],
    sr_only: [bool; 3],
    custom: [bool; 3],
}

impl Default for State {
    fn default() -> State {
        State {
            basic: false,
            neutral: false,
            custom_id: false,
            group: [false; 3],
            sr_only: [false; 3],
            custom: [false; 3],
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.switch
}

const LABELS: [&str; 3] = ["Email notifications", "SMS notifications", "Push notifications"];

fn group(legend: &str, flags: [bool; 3], pick: fn(&mut crate::State) -> &mut [bool; 3]) -> SwitchGroup {
    let mut group = SwitchGroup::new(legend);
    for (i, label) in LABELS.iter().enumerate() {
        group = group.item(*label, flags[i]).item_on_change(move |s: &mut crate::State, on| pick(s)[i] = on);
    }
    group
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.switch;
    let basic = Switch::new("Switch", page.basic)
        .text()
        .on_change(|s: &mut crate::State, on| state(s).basic = on)
        .build(k);
    let off = Switch::new("Switch", false).text().build(k);
    let on = Switch::new("Switch", true).text().build(k);
    let disabled = Switch::new("Disabled", false).text().disabled(true).build(k);
    let variants = el()
        .grid_columns(&[GridTrack::fr(1.0), GridTrack::fr(1.0)])
        .gaps(16.0, 32.0)
        .child(Switch::new("Default off", false).text().build(k))
        .child(Switch::new("Default on", true).text().build(k))
        .child(Switch::new("Neutral off", false).text().neutral().build(k))
        .child(Switch::new("Neutral on", true).text().neutral().build(k));
    let neutral = Switch::new("Neutral switch", page.neutral)
        .text()
        .neutral()
        .on_change(|s: &mut crate::State, on| state(s).neutral = on)
        .build(k);
    let neutral_states = col()
        .gap(16.0)
        .child(Switch::new("Neutral off", false).text().neutral().build(k))
        .child(Switch::new("Neutral on", true).text().neutral().build(k))
        .child(Switch::new("Neutral disabled", false).text().neutral().disabled(true).build(k));
    let sizes = col()
        .gap(16.0)
        .child(Switch::new("Small", true).text().size(Size::Sm).build(k))
        .child(Switch::new("Base (default)", true).text().size(Size::Base).build(k))
        .child(Switch::new("Large", true).text().size(Size::Lg).build(k));
    let custom_id = Switch::new("Custom ID", page.custom_id)
        .text()
        .on_change(|s: &mut crate::State, on| state(s).custom_id = on)
        .build(k);
    let grouped = group("Notification settings", page.group, |s| &mut state(s).group).build(k);
    let sr_only = group("Notification settings", page.sr_only, |s| &mut state(s).sr_only)
        .hide_legend()
        .build(k);
    let custom = group("Notification settings", page.custom, |s| &mut state(s).custom)
        .legend_style(type_::SM, k.text_subtle)
        .build(k);

    vec![
        ("Basic", basic),
        ("Off State", off),
        ("On State", on),
        ("Disabled", disabled),
        ("Variants", variants),
        ("Neutral Variant", neutral),
        ("Neutral States", neutral_states),
        ("Sizes", sizes),
        ("Custom ID", custom_id),
        ("Switch Group", grouped),
        ("Visually Hidden Legend", sr_only),
        ("Custom Legend Styling", custom),
    ]
}
