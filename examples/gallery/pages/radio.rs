use kumo_rune::{Badge, BadgeVariant, RadioAppearance, RadioControlPosition, RadioGroup, Text, Theme, type_};
use rune::{El, GridTrack, el, row};

use super::Demos;

pub struct State {
    basic: Option<usize>,
    default: Option<usize>,
    horizontal: Option<usize>,
    segmented: Option<usize>,
    compare_default: Option<usize>,
    compare_segmented: Option<usize>,
    seg_disabled_group: Option<usize>,
    seg_disabled_item: Option<usize>,
    seg_legend: Option<usize>,
    seg_long: Option<usize>,
    description: Option<usize>,
    control_position: Option<usize>,
    card: Option<usize>,
    card_start: Option<usize>,
    rich: Option<usize>,
    card_horizontal: Option<usize>,
    error_list: Option<usize>,
    error_card: Option<usize>,
    disabled_group: Option<usize>,
    disabled_item: Option<usize>,
    disabled_card_group: Option<usize>,
    disabled_card_item: Option<usize>,
    legend_sr_only: Option<usize>,
    legend_custom: Option<usize>,
    typed_page: Option<usize>,
    typed_theme: Option<usize>,
}

impl Default for State {
    fn default() -> State {
        State {
            basic: Some(0),
            default: Some(0),
            horizontal: Some(1),
            segmented: Some(0),
            compare_default: Some(0),
            compare_segmented: Some(0),
            seg_disabled_group: Some(1),
            seg_disabled_item: Some(0),
            seg_legend: Some(0),
            seg_long: Some(0),
            description: Some(0),
            control_position: Some(0),
            card: Some(0),
            card_start: Some(0),
            rich: Some(1),
            card_horizontal: Some(0),
            error_list: None,
            error_card: None,
            disabled_group: Some(0),
            disabled_item: Some(0),
            disabled_card_group: Some(0),
            disabled_card_item: Some(0),
            legend_sr_only: Some(0),
            legend_custom: Some(0),
            typed_page: Some(0),
            typed_theme: Some(2),
        }
    }
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.radio
}

const PLAN: [(&str, &str); 4] = [
    ("Free", "For personal or hobby projects that aren't business-critical."),
    ("Pro", "For professional websites that aren't business-critical."),
    ("Business", "For small businesses operating online."),
    ("Contract", "For mission-critical applications that are core to your business."),
];

fn plans(group: RadioGroup) -> RadioGroup {
    PLAN.iter()
        .fold(group, |group, (label, description)| group.described_option(*label, *description))
}

fn two_columns() -> El {
    el().grid_columns(&[GridTrack::new(0.0, 1.0), GridTrack::new(0.0, 1.0)])
        .gaps(24.0, 24.0)
        .max_w_full()
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let page = &s.pages.radio;

    let basic = RadioGroup::new("radio-basic", "Notification preference", page.basic)
        .option("Email")
        .option("SMS")
        .option("Push notification")
        .on_change(|s: &mut crate::State, i| state(s).basic = Some(i))
        .build(k);
    let default = RadioGroup::new("radio-default", "Account type", page.default)
        .option("Personal")
        .option("Business")
        .option("Enterprise")
        .on_change(|s: &mut crate::State, i| state(s).default = Some(i))
        .build(k);
    let horizontal = RadioGroup::new("radio-horizontal", "Size", page.horizontal)
        .horizontal(true)
        .option("Small")
        .option("Medium")
        .option("Large")
        .on_change(|s: &mut crate::State, i| state(s).horizontal = Some(i))
        .build(k);
    let segmented = RadioGroup::new("radio-segmented", "Duration preset", page.segmented)
        .appearance(RadioAppearance::Segmented)
        .option("1h")
        .option("12h")
        .option("24h")
        .on_change(|s: &mut crate::State, i| state(s).segmented = Some(i))
        .build(k);

    let compare = row()
        .flex_wrap()
        .gap(32.0)
        .child(
            RadioGroup::new("radio-compare-default", "Default appearance", page.compare_default)
                .horizontal(true)
                .option("1h")
                .option("12h")
                .option("24h")
                .on_change(|s: &mut crate::State, i| state(s).compare_default = Some(i))
                .build(k),
        )
        .child(
            RadioGroup::new("radio-compare-segmented", "Segmented appearance", page.compare_segmented)
                .appearance(RadioAppearance::Segmented)
                .option("1h")
                .option("12h")
                .option("24h")
                .on_change(|s: &mut crate::State, i| state(s).compare_segmented = Some(i))
                .build(k),
        );

    let segmented_disabled = row()
        .flex_wrap()
        .gap(32.0)
        .child(
            RadioGroup::new("radio-seg-group", "Disabled group", page.seg_disabled_group)
                .appearance(RadioAppearance::Segmented)
                .disable_group(true)
                .option("1h")
                .option("12h")
                .option("24h")
                .on_change(|s: &mut crate::State, i| state(s).seg_disabled_group = Some(i))
                .build(k),
        )
        .child(
            RadioGroup::new("radio-seg-item", "Disabled item", page.seg_disabled_item)
                .appearance(RadioAppearance::Segmented)
                .option("1h")
                .option("12h")
                .disabled()
                .option("24h")
                .on_change(|s: &mut crate::State, i| state(s).seg_disabled_item = Some(i))
                .build(k),
        );

    let seg_legend = RadioGroup::new("radio-seg-legend", "Configuration mode", page.seg_legend)
        .appearance(RadioAppearance::Segmented)
        .legend_style(type_::SM, k.text_subtle)
        .option("Automatic")
        .option("Manual")
        .on_change(|s: &mut crate::State, i| state(s).seg_legend = Some(i))
        .build(k);
    let seg_long = el().w(192.0).max_w_full().child(
        RadioGroup::new("radio-seg-long", "Processing preference", page.seg_long)
            .appearance(RadioAppearance::Segmented)
            .option("Automatic processing")
            .option("Manual configuration")
            .on_change(|s: &mut crate::State, i| state(s).seg_long = Some(i))
            .build(k),
    );

    let description = RadioGroup::new("radio-description", "Shipping method", page.description)
        .description("Choose how you'd like to receive your order")
        .option("Standard (5-7 days)")
        .option("Express (2-3 days)")
        .option("Overnight")
        .on_change(|s: &mut crate::State, i| state(s).description = Some(i))
        .build(k);
    let control_position = RadioGroup::new("radio-control-position", "Preferences", page.control_position)
        .control_position(RadioControlPosition::End)
        .option("Label before radio")
        .option("Another option")
        .on_change(|s: &mut crate::State, i| state(s).control_position = Some(i))
        .build(k);

    let card = plans(RadioGroup::new("radio-card", "Choose a plan", page.card).appearance(RadioAppearance::Card))
    .on_change(|s: &mut crate::State, i| state(s).card = Some(i))
    .build(k);
    let card_start = RadioGroup::new("radio-card-start", "Choose a plan", page.card_start)
        .appearance(RadioAppearance::Card)
        .control_position(RadioControlPosition::Start)
        .described_option("Free", "For personal or hobby projects that aren't business-critical.")
        .described_option("Pro", "For professional websites that aren't business-critical.")
        .on_change(|s: &mut crate::State, i| state(s).card_start = Some(i))
        .build(k);
    let rich_free = row()
        .items_center()
        .gap(8.0)
        .child(Text::new("Free").medium().build(k))
        .child(Badge::new("$0", BadgeVariant::Neutral).build(k));
    let rich_pro = row()
        .items_center()
        .gap(8.0)
        .child(Text::new("Pro").medium().build(k))
        .child(Badge::new("Popular", BadgeVariant::Inverted).build(k));
    let rich = RadioGroup::new("radio-rich", "Choose a plan", page.rich)
        .appearance(RadioAppearance::Card)
        .rich_described_option(rich_free, "Free", "For personal or hobby projects.")
        .rich_described_option(rich_pro, "Pro", "For professional websites.")
        .on_change(|s: &mut crate::State, i| state(s).rich = Some(i))
        .build(k);
    let card_horizontal = plans(
        RadioGroup::new("radio-card-horizontal", "Choose a plan", page.card_horizontal)
            .appearance(RadioAppearance::Card)
            .horizontal(true),
    )
    .on_change(|s: &mut crate::State, i| state(s).card_horizontal = Some(i))
    .build(k);

    let error = two_columns()
        .child(
            RadioGroup::new("radio-error-list", "Payment method", page.error_list)
                .error(Some("Please select a payment method to continue"))
                .option("Credit Card")
                .error_item()
                .option("PayPal")
                .error_item()
                .on_change(|s: &mut crate::State, i| state(s).error_list = Some(i))
                .build(k),
        )
        .child(
            RadioGroup::new("radio-error-card", "Payment method", page.error_card)
                .appearance(RadioAppearance::Card)
                .error(Some("Please select a payment method to continue"))
                .described_option("Credit Card", "Pay with Visa, Mastercard, American Express, or Elo.")
                .error_item()
                .described_option("PayPal", "Pay with your PayPal account.")
                .error_item()
                .on_change(|s: &mut crate::State, i| state(s).error_card = Some(i))
                .build(k),
        );

    let disabled = two_columns()
        .child(
            RadioGroup::new("radio-dis-group", "Disabled group", page.disabled_group)
                .disable_group(true)
                .option("Option A")
                .option("Option B")
                .on_change(|s: &mut crate::State, i| state(s).disabled_group = Some(i))
                .build(k),
        )
        .child(
            RadioGroup::new("radio-dis-item", "Individual disabled", page.disabled_item)
                .option("Available")
                .option("Unavailable")
                .disabled()
                .on_change(|s: &mut crate::State, i| state(s).disabled_item = Some(i))
                .build(k),
        )
        .child(
            RadioGroup::new("radio-dis-card-group", "Disabled card group", page.disabled_card_group)
                .appearance(RadioAppearance::Card)
                .disable_group(true)
                .described_option("Option A", "This option is disabled.")
                .described_option("Option B", "This option is disabled.")
                .on_change(|s: &mut crate::State, i| state(s).disabled_card_group = Some(i))
                .build(k),
        )
        .child(
            RadioGroup::new("radio-dis-card-item", "Individual disabled card", page.disabled_card_item)
                .appearance(RadioAppearance::Card)
                .described_option("Available", "This option can be selected.")
                .described_option("Unavailable", "This option is not available.")
                .disabled()
                .on_change(|s: &mut crate::State, i| state(s).disabled_card_item = Some(i))
                .build(k),
        );

    let legend_sr_only = RadioGroup::new("radio-legend-sr", "Paths", page.legend_sr_only)
        .hide_legend()
        .option("Allow all paths")
        .option("Restrict to specific paths")
        .on_change(|s: &mut crate::State, i| state(s).legend_sr_only = Some(i))
        .build(k);
    let legend_custom = RadioGroup::new("radio-legend-custom", "Notification preference", page.legend_custom)
        .legend_style(type_::SM, k.text_subtle)
        .option("Email")
        .option("SMS")
        .option("Push notification")
        .on_change(|s: &mut crate::State, i| state(s).legend_custom = Some(i))
        .build(k);
    let typed = two_columns()
        .child(
            RadioGroup::new("radio-typed-page", "Items per page", page.typed_page)
                .option("10")
                .option("25")
                .option("50")
                .on_change(|s: &mut crate::State, i| state(s).typed_page = Some(i))
                .build(k),
        )
        .child(
            RadioGroup::new("radio-typed-theme", "Theme", page.typed_theme)
                .option("Light")
                .option("Dark")
                .option("System")
                .on_change(|s: &mut crate::State, i| state(s).typed_theme = Some(i))
                .build(k),
        );

    vec![
        ("Basic", basic),
        ("Default (Vertical)", default),
        ("Horizontal", horizontal),
        ("Segmented", segmented),
        ("Default and segmented", compare),
        ("Disabled segmented controls", segmented_disabled),
        ("Segmented with a custom legend", seg_legend),
        ("Long labels and narrow layouts", seg_long),
        ("With Description", description),
        ("Control Position", control_position),
        ("Radio Card", card),
        ("Radio Card (Control on the Left)", card_start),
        ("Rich Label Content", rich),
        ("Radio Card (Horizontal)", card_horizontal),
        ("With Error", error),
        ("Disabled", disabled),
        ("Visually Hidden Legend", legend_sr_only),
        ("Custom Legend Styling", legend_custom),
        ("Typed Values", typed),
    ]
}
