use kumo_rune::{
    CloudflareLogo, CloudflareLogoColor, CloudflareLogoVariant, Dropdown, DropdownItem, PoweredByCloudflare, Size,
    Text, Theme, cloudflare_logo_svg, icons, say,
};
use rune::{Color, Cursor, Curve, El, TextStyle, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {
    menu_open: bool,
    /// Whether the pointer rested on the trigger while the menu was last closed.
    trigger_hovered: bool,
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.cloudflare_logo
}

pub fn demos(s: &crate::State, k: &'static Theme, layer: &mut Vec<El>) -> Demos {
    let page = &s.pages.cloudflare_logo;
    let color_box = |fill: Color, child: El| el().radius(8.0).padding(16.0).fill(fill).child(child);
    let colors = row().flex_wrap().max_w_full().items_center().gap(32.0).children([
        CloudflareLogo::new(112.0).build(k),
        color_box(Color::WHITE, CloudflareLogo::new(112.0).color(CloudflareLogoColor::Black).build(k)),
        color_box(Color::BLACK, CloudflareLogo::new(112.0).color(CloudflareLogoColor::White).build(k)),
    ]);
    let glyphs = row().flex_wrap().max_w_full().items_center().gap(32.0).children([
        CloudflareLogo::new(48.0).variant(CloudflareLogoVariant::Glyph).build(k),
        color_box(
            Color::WHITE,
            CloudflareLogo::new(48.0)
                .variant(CloudflareLogoVariant::Glyph)
                .color(CloudflareLogoColor::Black)
                .build(k),
        ),
        color_box(
            Color::BLACK,
            CloudflareLogo::new(48.0)
                .variant(CloudflareLogoVariant::Glyph)
                .color(CloudflareLogoColor::White)
                .build(k),
        ),
    ]);
    let sizes = row().flex_wrap().max_w_full().items_end().gap(24.0).children([
        CloudflareLogo::new(80.0).build(k),
        CloudflareLogo::new(112.0).build(k),
        CloudflareLogo::new(176.0).build(k),
    ]);
    let curve = Curve::tween(0.1, rune::Easing::cubic(0.4, 0.0, 0.2, 1.0));
    let logo = CloudflareLogo::new(32.0)
        .variant(CloudflareLogoVariant::Glyph)
        .color(CloudflareLogoColor::White)
        .build(k);
    let visual = row()
        .w_fit()
        .items_center()
        .gap(8.0)
        .px(16.0)
        .py(12.0)
        .radius(8.0)
        .fill(Color::BLACK)
        .child(logo)
        .child(say("Logo", TextStyle::new(16.0, 500.0).lh(20.0), Color::WHITE));
    let held = page.menu_open && page.trigger_hovered;
    let visual = if held {
        visual.opacity(0.8)
    } else {
        visual.group_opacity(1.0, 0.8).group_motion(curve, curve)
    };
    let trigger = row()
        .w_fit()
        .items_center()
        .hover_group_pointer()
        .focusable(true)
        .role("button")
        .label("Logo")
        .cursor(Cursor::Pointer)
        .on_hover_change(|s: &mut crate::State, on, _| {
            let page = state(s);
            if !page.menu_open {
                page.trigger_hovered = on;
            }
        })
        .child(visual);
    let glyph_copied = s.ui.is_copied("logo-glyph");
    let full_copied = s.ui.is_copied("logo-full");
    let menu = Dropdown::new(&s.ui, "logo-menu", "Brand assets", page.menu_open)
        .on_open_change(|s: &mut crate::State, open| state(s).menu_open = open)
        .item(
            DropdownItem::new(if glyph_copied { "Copied!" } else { "Copy logo as SVG" })
                .icon(&icons::CLOUD)
                .on_press(|s: &mut crate::State, tx: &mut rune::Tx| {
                    s.ui.copy_for(
                        "logo-glyph",
                        cloudflare_logo_svg(CloudflareLogoVariant::Glyph, CloudflareLogoColor::Color),
                        2.0,
                        tx,
                    );
                }),
        )
        .item(
            DropdownItem::new(if full_copied { "Copied!" } else { "Copy full logo as SVG" })
                .icon(&icons::CODE)
                .on_press(|s: &mut crate::State, tx: &mut rune::Tx| {
                    s.ui.copy_for(
                        "logo-full",
                        cloudflare_logo_svg(CloudflareLogoVariant::Full, CloudflareLogoColor::Color),
                        2.0,
                        tx,
                    );
                }),
        )
        .item(
            DropdownItem::new("Download brand assets")
                .icon(&icons::DOWNLOAD_SIMPLE)
                .href("https://www.cloudflare.com/press-kit/"),
        )
        .separator()
        .item(
            DropdownItem::new("Visit brand guidelines")
                .icon(&icons::ARROW_SQUARE_OUT)
                .href("https://www.cloudflare.com/brand-assets/"),
        )
        .build(trigger, k, layer);
    let copy_demo = row()
        .items_center()
        .gap(16.0)
        .child(menu)
        .child(Text::new("Click to open the brand assets menu").size(Size::Sm).secondary().build(k));
    let variants = row().flex_wrap().max_w_full().items_center().gap(16.0).children([
        PoweredByCloudflare::new().build(k),
        PoweredByCloudflare::new().color(CloudflareLogoColor::Black).build(k),
        el()
            .radius(8.0)
            .padding(12.0)
            .fill(Color::BLACK)
            .child(PoweredByCloudflare::new().color(CloudflareLogoColor::White).build(k)),
    ]);
    let footer = row()
        .w_full()
        .items_center()
        .justify_between()
        .px(24.0)
        .py(16.0)
        .radius(8.0)
        .border(1.0, k.hairline)
        .border_layout()
        .fill(k.elevated)
        .child(Text::new("\u{00a9} 2026 Your Company. All rights reserved.").size(Size::Sm).secondary().build(k))
        .child(PoweredByCloudflare::new().build(k));
    vec![
        ("Default", CloudflareLogo::new(288.0).build(k)),
        ("Glyph Only", CloudflareLogo::new(96.0).variant(CloudflareLogoVariant::Glyph).build(k)),
        ("Color Variants", colors),
        ("Glyph Color Variants", glyphs),
        ("Sizing", sizes),
        ("Brand Assets Menu", copy_demo),
        ("Powered By Cloudflare Basic", PoweredByCloudflare::new().build(k)),
        ("Powered By Cloudflare Variants", variants),
        ("Powered By Cloudflare Footer", footer),
    ]
}
