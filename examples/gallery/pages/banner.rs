use kumo_rune::{
    Banner, BannerAction, BannerVariant, Link, Size, Theme, icons, say, type_,
};
use rune::{El, Span, col};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, _: f32, _: f32, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let desc = "A DNS record for puppies.cloudflare.dev already exists in this zone.";
    let action_banner = |variant: BannerVariant, icon, title: &str, text: &str, k: &Theme| {
        Banner::new(title)
            .description(text)
            .variant(variant)
            .icon(icon)
            .cta(
                BannerAction::new(match variant {
                    BannerVariant::Default => "Update",
                    _ => "Retry",
                })
                .key(format!("banner-{variant:?}-primary").to_lowercase()),
            )
            .cta(
                BannerAction::icon_only(&icons::X, "Dismiss")
                    .ghost()
                    .key(format!("banner-{variant:?}-ghost").to_lowercase()),
            )
            .build(k)
    };
    let variants = col()
        .w_full()
        .gap(12.0)
        .child(
            Banner::new("Update available")
                .description("A new version is ready to install.")
                .icon(&icons::INFO_FILL)
                .build(k),
        )
        .child(
            Banner::new("Session expiring")
                .description("Your session will expire in 5 minutes.")
                .variant(BannerVariant::Alert)
                .icon(&icons::WARNING_FILL)
                .build(k),
        )
        .child(
            Banner::new("Save failed")
                .description("We couldn't save your changes. Please try again.")
                .variant(BannerVariant::Error)
                .icon(&icons::WARNING_CIRCLE_FILL)
                .build(k),
        )
        .child(
            Banner::new("Maintenance scheduled")
                .description("This service will be unavailable for 10 minutes.")
                .variant(BannerVariant::Secondary)
                .icon(&icons::INFO_FILL)
                .build(k),
        );
    let default = Banner::new("Update available")
        .description("A new version is ready to install.")
        .icon(&icons::INFO_FILL)
        .build(k);
    let alert = Banner::new("Session expiring")
        .description("Your session will expire in 5 minutes.")
        .variant(BannerVariant::Alert)
        .icon(&icons::WARNING_FILL)
        .build(k);
    let error = Banner::new("Save failed")
        .description("We couldn't save your changes. Please try again.")
        .variant(BannerVariant::Error)
        .icon(&icons::WARNING_CIRCLE_FILL)
        .build(k);
    let secondary = Banner::new("Maintenance scheduled")
        .description("This service will be unavailable for 10 minutes.")
        .variant(BannerVariant::Secondary)
        .icon(&icons::INFO_FILL)
        .build(k);
    let with_icon = Banner::new("Review required")
        .description("Please review your billing information before proceeding.")
        .variant(BannerVariant::Alert)
        .icon(&icons::WARNING_FILL)
        .build(k);
    let with_action = col()
        .w_full()
        .gap(12.0)
        .child(action_banner(
            BannerVariant::Default,
            &icons::INFO_FILL,
            "Update available",
            "A new version is ready to install.",
            k,
        ))
        .child(action_banner(
            BannerVariant::Error,
            &icons::WARNING_CIRCLE_FILL,
            "Save failed",
            "We couldn't save your changes. Please try again.",
            k,
        ))
        .child(action_banner(
            BannerVariant::Alert,
            &icons::WARNING_CIRCLE_FILL,
            "Save failed",
            "We couldn't save your changes. Please try again.",
            k,
        ))
        .child(action_banner(
            BannerVariant::Secondary,
            &icons::WARNING_CIRCLE_FILL,
            "Save failed",
            "We couldn't save your changes. Please try again.",
            k,
        ));
    let with_actions = col().w_full().gap(12.0).child(
        Banner::new("Your account is 90 days past due.")
            .description("Pay now to avoid interruption.")
            .variant(BannerVariant::Error)
            .icon(&icons::WARNING_FILL)
            .cta(BannerAction::new("Pay now").key("banner-pay"))
            .cta(BannerAction::new("Go to billing").secondary().key("banner-billing"))
            .build(k),
    );
    let with_links = Banner::new("Review your payment method")
        .description("Add a credit or debit card directly in Billing to continue.")
        .variant(BannerVariant::Alert)
        .icon(&icons::WARNING_FILL)
        .cta(
            BannerAction::new("View docs")
                .secondary()
                .href("https://developers.cloudflare.com/billing/")
                .key("banner-viewdocs"),
        )
        .cta(BannerAction::new("Manage payments").href("https://dash.cloudflare.com/").key("banner-payments"))
        .build(k);
    let compact = Banner::text(desc)
        .size(Size::Sm)
        .link_action(Link::new("Manage DNS for puppies.cloudflare.dev", "#"))
        .build(k);
    let compact_cta = Banner::text(desc)
        .size(Size::Sm)
        .cta(BannerAction::new("Manage DNS").key("banner-manage-dns"))
        .cta(BannerAction::icon_only(&icons::X, "Dismiss").ghost().key("banner-compact-dismiss"))
        .build(k);
    let compact_plain = Banner::text(desc).size(Size::Sm).build(k);
    let text = "This banner supports custom content with Text.";
    let start = text.find("custom content").unwrap_or(0);
    let end = start + "custom content".len();
    let custom = Banner::new("Custom content supported")
        .icon(&icons::INFO_FILL)
        .description_el(
            say(text, type_::BASE, k.text_info)
                .spans(vec![Span::new(start, end).weight(700.0)])
                .wrap(),
        )
        .build(k);
    vec![
        ("Variants", variants),
        ("Default", default),
        ("Alert", alert),
        ("Error", error),
        ("Secondary", secondary),
        ("With Icon", with_icon),
        ("With Action", with_action),
        ("With Actions", with_actions),
        ("With Links", with_links),
        ("Compact", compact),
        ("Compact With CTA", compact_cta),
        ("Compact Without Action", compact_plain),
        ("Custom Content", custom),
    ]
}
