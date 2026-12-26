use kumo_rune::{Badge, BadgeVariant, RadioAppearance, RadioControlPosition, RadioGroup, Text, Theme, type_};
use rune::{El, GridTrack, el, row};

use super::Demos;

pub struct State {
    // code: Basic
    basic: Option<usize>,
    // end
    // code: Default (Vertical)
    default: Option<usize>,
    // end
    // code: Horizontal
    horizontal: Option<usize>,
    // end
    // code: Segmented
    segmented: Option<usize>,
    // end
    // code: Default and segmented
    compare_default: Option<usize>,
    compare_segmented: Option<usize>,
    // end
    // code: Disabled segmented controls
    seg_disabled_group: Option<usize>,
    seg_disabled_item: Option<usize>,
    // end
    // code: Segmented with a custom legend
    seg_legend: Option<usize>,
    // end
    // code: Long labels and narrow layouts
    seg_long: Option<usize>,
    // end
    // code: With Description
    description: Option<usize>,
    // end
    // code: Control Position
    control_position: Option<usize>,
    // end
    // code: Radio Card
    card: Option<usize>,
    // end
    // code: Radio Card (Control on the Left)
    card_start: Option<usize>,
    // end
    // code: Rich Label Content
    rich: Option<usize>,
    // end
    // code: Radio Card (Horizontal)
    card_horizontal: Option<usize>,
    // end
    // code: With Error
    error_list: Option<usize>,
    error_card: Option<usize>,
    // end
    // code: Disabled
    disabled_group: Option<usize>,
    disabled_item: Option<usize>,
    disabled_card_group: Option<usize>,
    disabled_card_item: Option<usize>,
    // end
    // code: Visually Hidden Legend
    legend_sr_only: Option<usize>,
    // end
    // code: Custom Legend Styling
    legend_custom: Option<usize>,
    // end
    // code: Typed Values
    typed_page: Option<usize>,
    typed_theme: Option<usize>,
    // end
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

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic
    let basic = RadioGroup::new("radio-basic", "Notification preference", s.pages.radio.basic)
        .option("Email")
        .option("SMS")
        .option("Push notification")
        .on_change(|s: &mut crate::State, i| s.pages.radio.basic = Some(i))
        .build(k);
    // end

    // code: Default (Vertical)
    let vertical = RadioGroup::new("radio-default", "Account type", s.pages.radio.default)
        .option("Personal")
        .option("Business")
        .option("Enterprise")
        .on_change(|s: &mut crate::State, i| s.pages.radio.default = Some(i))
        .build(k);
    // end

    // code: Horizontal
    let horizontal = RadioGroup::new("radio-horizontal", "Size", s.pages.radio.horizontal)
        .horizontal(true)
        .option("Small")
        .option("Medium")
        .option("Large")
        .on_change(|s: &mut crate::State, i| s.pages.radio.horizontal = Some(i))
        .build(k);
    // end

    // code: Segmented
    let segmented = RadioGroup::new("radio-segmented", "Duration preset", s.pages.radio.segmented)
        .appearance(RadioAppearance::Segmented)
        .option("1h")
        .option("12h")
        .option("24h")
        .on_change(|s: &mut crate::State, i| s.pages.radio.segmented = Some(i))
        .build(k);
    // end

    // code: Default and segmented
    let compare_default = RadioGroup::new("radio-compare-default", "Default appearance", s.pages.radio.compare_default)
        .horizontal(true)
        .option("1h")
        .option("12h")
        .option("24h")
        .on_change(|s: &mut crate::State, i| s.pages.radio.compare_default = Some(i))
        .build(k);
    let compare_segmented =
        RadioGroup::new("radio-compare-segmented", "Segmented appearance", s.pages.radio.compare_segmented)
            .appearance(RadioAppearance::Segmented)
            .option("1h")
            .option("12h")
            .option("24h")
            .on_change(|s: &mut crate::State, i| s.pages.radio.compare_segmented = Some(i))
            .build(k);
    let compare = row().flex_wrap().gap(32.0).child(compare_default).child(compare_segmented);
    // end

    // code: Disabled segmented controls
    let seg_group = RadioGroup::new("radio-seg-group", "Disabled group", s.pages.radio.seg_disabled_group)
        .appearance(RadioAppearance::Segmented)
        .disable_group(true)
        .option("1h")
        .option("12h")
        .option("24h")
        .on_change(|s: &mut crate::State, i| s.pages.radio.seg_disabled_group = Some(i))
        .build(k);
    let seg_item = RadioGroup::new("radio-seg-item", "Disabled item", s.pages.radio.seg_disabled_item)
        .appearance(RadioAppearance::Segmented)
        .option("1h")
        .option("12h")
        .disabled()
        .option("24h")
        .on_change(|s: &mut crate::State, i| s.pages.radio.seg_disabled_item = Some(i))
        .build(k);
    let segmented_disabled = row().flex_wrap().gap(32.0).child(seg_group).child(seg_item);
    // end

    // code: Segmented with a custom legend
    let seg_legend = RadioGroup::new("radio-seg-legend", "Configuration mode", s.pages.radio.seg_legend)
        .appearance(RadioAppearance::Segmented)
        .legend_style(type_::SM, k.text_subtle)
        .option("Automatic")
        .option("Manual")
        .on_change(|s: &mut crate::State, i| s.pages.radio.seg_legend = Some(i))
        .build(k);
    // end

    // code: Long labels and narrow layouts
    let seg_long = el().w(192.0).max_w_full().child(
        RadioGroup::new("radio-seg-long", "Processing preference", s.pages.radio.seg_long)
            .appearance(RadioAppearance::Segmented)
            .option("Automatic processing")
            .option("Manual configuration")
            .on_change(|s: &mut crate::State, i| s.pages.radio.seg_long = Some(i))
            .build(k),
    );
    // end

    // code: With Description
    let description = RadioGroup::new("radio-description", "Shipping method", s.pages.radio.description)
        .description("Choose how you'd like to receive your order")
        .option("Standard (5-7 days)")
        .option("Express (2-3 days)")
        .option("Overnight")
        .on_change(|s: &mut crate::State, i| s.pages.radio.description = Some(i))
        .build(k);
    // end

    // code: Control Position
    let control_position = RadioGroup::new("radio-control-position", "Preferences", s.pages.radio.control_position)
        .control_position(RadioControlPosition::End)
        .option("Label before radio")
        .option("Another option")
        .on_change(|s: &mut crate::State, i| s.pages.radio.control_position = Some(i))
        .build(k);
    // end

    // code: Radio Card
    let card = RadioGroup::new("radio-card", "Choose a plan", s.pages.radio.card)
        .appearance(RadioAppearance::Card)
        .described_option("Free", "For personal or hobby projects that aren't business-critical.")
        .described_option("Pro", "For professional websites that aren't business-critical.")
        .described_option("Business", "For small businesses operating online.")
        .described_option("Contract", "For mission-critical applications that are core to your business.")
        .on_change(|s: &mut crate::State, i| s.pages.radio.card = Some(i))
        .build(k);
    // end

    // code: Radio Card (Control on the Left)
    let card_start = RadioGroup::new("radio-card-start", "Choose a plan", s.pages.radio.card_start)
        .appearance(RadioAppearance::Card)
        .control_position(RadioControlPosition::Start)
        .described_option("Free", "For personal or hobby projects that aren't business-critical.")
        .described_option("Pro", "For professional websites that aren't business-critical.")
        .on_change(|s: &mut crate::State, i| s.pages.radio.card_start = Some(i))
        .build(k);
    // end

    // code: Rich Label Content
    let rich_free = row()
        .items_center()
        .gap(8.0)
        .child(Text::new("Free").bold().build(k))
        .child(Badge::new("$0", BadgeVariant::Neutral).build(k));
    let rich_pro = row()
        .items_center()
        .gap(8.0)
        .child(Text::new("Pro").bold().build(k))
        .child(Badge::new("Popular", BadgeVariant::Inverted).build(k));
    let rich = RadioGroup::new("radio-rich", "Choose a plan", s.pages.radio.rich)
        .appearance(RadioAppearance::Card)
        .rich_described_option(rich_free, "Free", "For personal or hobby projects.")
        .rich_described_option(rich_pro, "Pro", "For professional websites.")
        .on_change(|s: &mut crate::State, i| s.pages.radio.rich = Some(i))
        .build(k);
    // end

    // code: Radio Card (Horizontal)
    let card_horizontal = RadioGroup::new("radio-card-horizontal", "Choose a plan", s.pages.radio.card_horizontal)
        .appearance(RadioAppearance::Card)
        .horizontal(true)
        .described_option("Free", "For personal or hobby projects that aren't business-critical.")
        .described_option("Pro", "For professional websites that aren't business-critical.")
        .described_option("Business", "For small businesses operating online.")
        .described_option("Contract", "For mission-critical applications that are core to your business.")
        .on_change(|s: &mut crate::State, i| s.pages.radio.card_horizontal = Some(i))
        .build(k);
    // end

    // code: With Error
    let error = el()
        .grid_columns(&[GridTrack::new(0.0, 1.0), GridTrack::new(0.0, 1.0)])
        .gaps(24.0, 24.0)
        .max_w_full()
        .child(
            RadioGroup::new("radio-error-list", "Payment method", s.pages.radio.error_list)
                .error(Some("Please select a payment method to continue"))
                .option("Credit Card")
                .error_item()
                .option("PayPal")
                .error_item()
                .on_change(|s: &mut crate::State, i| s.pages.radio.error_list = Some(i))
                .build(k),
        )
        .child(
            RadioGroup::new("radio-error-card", "Payment method", s.pages.radio.error_card)
                .appearance(RadioAppearance::Card)
                .error(Some("Please select a payment method to continue"))
                .described_option("Credit Card", "Pay with Visa, Mastercard, American Express, or Elo.")
                .error_item()
                .described_option("PayPal", "Pay with your PayPal account.")
                .error_item()
                .on_change(|s: &mut crate::State, i| s.pages.radio.error_card = Some(i))
                .build(k),
        );
    // end

    // code: Disabled
    let dis_group = RadioGroup::new("radio-dis-group", "Disabled group", s.pages.radio.disabled_group)
        .disable_group(true)
        .option("Option A")
        .option("Option B")
        .on_change(|s: &mut crate::State, i| s.pages.radio.disabled_group = Some(i))
        .build(k);
    let dis_item = RadioGroup::new("radio-dis-item", "Individual disabled", s.pages.radio.disabled_item)
        .option("Available")
        .option("Unavailable")
        .disabled()
        .on_change(|s: &mut crate::State, i| s.pages.radio.disabled_item = Some(i))
        .build(k);
    let dis_card_group =
        RadioGroup::new("radio-dis-card-group", "Disabled card group", s.pages.radio.disabled_card_group)
            .appearance(RadioAppearance::Card)
            .disable_group(true)
            .described_option("Option A", "This option is disabled.")
            .described_option("Option B", "This option is disabled.")
            .on_change(|s: &mut crate::State, i| s.pages.radio.disabled_card_group = Some(i))
            .build(k);
    let dis_card_item =
        RadioGroup::new("radio-dis-card-item", "Individual disabled card", s.pages.radio.disabled_card_item)
            .appearance(RadioAppearance::Card)
            .described_option("Available", "This option can be selected.")
            .described_option("Unavailable", "This option is not available.")
            .disabled()
            .on_change(|s: &mut crate::State, i| s.pages.radio.disabled_card_item = Some(i))
            .build(k);
    let disabled = el()
        .grid_columns(&[GridTrack::new(0.0, 1.0), GridTrack::new(0.0, 1.0)])
        .gaps(24.0, 24.0)
        .max_w_full()
        .child(dis_group)
        .child(dis_item)
        .child(dis_card_group)
        .child(dis_card_item);
    // end

    // code: Visually Hidden Legend
    let legend_sr_only = RadioGroup::new("radio-legend-sr", "Paths", s.pages.radio.legend_sr_only)
        .hide_legend()
        .option("Allow all paths")
        .option("Restrict to specific paths")
        .on_change(|s: &mut crate::State, i| s.pages.radio.legend_sr_only = Some(i))
        .build(k);
    // end

    // code: Custom Legend Styling
    let legend_custom = RadioGroup::new("radio-legend-custom", "Notification preference", s.pages.radio.legend_custom)
        .legend_style(type_::SM, k.text_subtle)
        .option("Email")
        .option("SMS")
        .option("Push notification")
        .on_change(|s: &mut crate::State, i| s.pages.radio.legend_custom = Some(i))
        .build(k);
    // end

    // code: Typed Values
    let typed_page = RadioGroup::new("radio-typed-page", "Items per page", s.pages.radio.typed_page)
        .option("10")
        .option("25")
        .option("50")
        .on_change(|s: &mut crate::State, i| s.pages.radio.typed_page = Some(i))
        .build(k);
    let typed_theme = RadioGroup::new("radio-typed-theme", "Theme", s.pages.radio.typed_theme)
        .option("Light")
        .option("Dark")
        .option("System")
        .on_change(|s: &mut crate::State, i| s.pages.radio.typed_theme = Some(i))
        .build(k);
    let typed = el()
        .grid_columns(&[GridTrack::new(0.0, 1.0), GridTrack::new(0.0, 1.0)])
        .gaps(24.0, 24.0)
        .max_w_full()
        .child(typed_page)
        .child(typed_theme);
    // end

    vec![
        ("Basic", basic),
        ("Default (Vertical)", vertical),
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
