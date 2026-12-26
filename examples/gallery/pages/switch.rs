use kumo_rune::{Size, Switch, SwitchGroup, Theme, type_};
use rune::{El, GridTrack, col, el};

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: Basic
    basic: bool,
    // end
    // code: Neutral Variant
    neutral: bool,
    // end
    // code: Custom ID
    custom_id: bool,
    // end
    // code: Switch Group
    group: [bool; 3],
    // end
    // code: Visually Hidden Legend
    sr_only: [bool; 3],
    // end
    // code: Custom Legend Styling
    custom: [bool; 3],
    // end
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = Switch::new("Switch", s.pages.switch.basic)
        .text()
        .on_change(|s: &mut crate::State, on| s.pages.switch.basic = on)
        .build(k);
    // end

    // code: Off State
    let off = Switch::new("Switch", false).text().build(k);
    // end

    // code: On State
    let on = Switch::new("Switch", true).text().build(k);
    // end

    // code: Disabled
    let disabled = Switch::new("Disabled", false).text().disabled(true).build(k);
    // end

    // code: Variants
    let variants = el()
        .grid_columns(&[GridTrack::fr(1.0), GridTrack::fr(1.0)])
        .gaps(16.0, 32.0)
        .child(Switch::new("Default off", false).text().build(k))
        .child(Switch::new("Default on", true).text().build(k))
        .child(Switch::new("Neutral off", false).text().neutral().build(k))
        .child(Switch::new("Neutral on", true).text().neutral().build(k));
    // end

    // code: Neutral Variant
    let neutral = Switch::new("Neutral switch", s.pages.switch.neutral)
        .text()
        .neutral()
        .on_change(|s: &mut crate::State, on| s.pages.switch.neutral = on)
        .build(k);
    // end

    // code: Neutral States
    let neutral_states = col()
        .gap(16.0)
        .child(Switch::new("Neutral off", false).text().neutral().build(k))
        .child(Switch::new("Neutral on", true).text().neutral().build(k))
        .child(Switch::new("Neutral disabled", false).text().neutral().disabled(true).build(k));
    // end

    // code: Sizes
    let sizes = col()
        .gap(16.0)
        .child(Switch::new("Small", true).text().size(Size::Sm).build(k))
        .child(Switch::new("Base (default)", true).text().size(Size::Base).build(k))
        .child(Switch::new("Large", true).text().size(Size::Lg).build(k));
    // end

    // code: Custom ID
    let custom_id = Switch::new("Custom ID", s.pages.switch.custom_id)
        .text()
        .on_change(|s: &mut crate::State, on| s.pages.switch.custom_id = on)
        .build(k);
    // end

    // code: Switch Group
    let grouped = SwitchGroup::new("Notification settings")
        .item("Email notifications", s.pages.switch.group[0])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.group[0] = on)
        .item("SMS notifications", s.pages.switch.group[1])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.group[1] = on)
        .item("Push notifications", s.pages.switch.group[2])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.group[2] = on)
        .build(k);
    // end

    // code: Visually Hidden Legend
    let sr_only = SwitchGroup::new("Notification settings")
        .item("Email notifications", s.pages.switch.sr_only[0])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.sr_only[0] = on)
        .item("SMS notifications", s.pages.switch.sr_only[1])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.sr_only[1] = on)
        .item("Push notifications", s.pages.switch.sr_only[2])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.sr_only[2] = on)
        .hide_legend()
        .build(k);
    // end

    // code: Custom Legend Styling
    let custom = SwitchGroup::new("Notification settings")
        .item("Email notifications", s.pages.switch.custom[0])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.custom[0] = on)
        .item("SMS notifications", s.pages.switch.custom[1])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.custom[1] = on)
        .item("Push notifications", s.pages.switch.custom[2])
        .item_on_change(|s: &mut crate::State, on| s.pages.switch.custom[2] = on)
        .legend_style(type_::SM, k.text_subtle)
        .build(k);
    // end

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
