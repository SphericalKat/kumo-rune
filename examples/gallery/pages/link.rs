use kumo_rune::{Link, LinkVariant, Theme, say, type_};
use rune::{El, GridTrack, InlineBox, col, el, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic
    let default_link = Link::new("Default inline link", "#").key("link-inline").build(k);
    let current_link = Link::new("Current color link", "#").variant(LinkVariant::Current).key("link-current").build(k);
    let plain_link = Link::new("Plain inline link", "#").variant(LinkVariant::Plain).key("link-plain").build(k);
    let basic = if s.window.get().0 >= 768.0 {
        el().w_fit().grid_columns(&[GridTrack::fr(1.0); 3]).gaps(16.0, 24.0).children([
            default_link,
            current_link,
            plain_link,
        ])
    } else {
        col().gap(16.0).children([default_link, current_link, plain_link])
    };
    // end

    // code: In Paragraph
    let before = "This is a paragraph with an ";
    let link = "inline link";
    let after =
        " that flows naturally with the surrounding text. Links maintain proper underline offset for readability.";
    let full = format!("{before}{after}");
    let style = type_::BASE.lh(22.75);
    let slot = InlineBox::new(61.56, 22.75).baseline(16.0);
    let child = Link::new(link, "#").font(style).key("link-paragraph").build(k);
    let paragraph = say(full, style, k.text_default).wrap().max_w(448.0).inline(before.len(), slot, child);
    // end

    // code: External
    let external = Link::new("Visit Cloudflare", "https://cloudflare.com").external().key("link-external").build(k);
    // end

    // code: Current Variant
    let before = "This error message contains a ";
    let link = "link";
    let after = " that inherits the red color from its parent.";
    let full = format!("{before}{after}");
    let style = type_::BASE;
    let slot = InlineBox::new(22.75, 21.0).baseline(16.0);
    let child = Link::new(link, "#")
        .variant(LinkVariant::Current)
        .color(k.text_danger)
        .font(style)
        .key("link-current-demo")
        .build(k);
    let current = say(full, style, k.text_danger).inline(before.len(), slot, child);
    // end

    // code: Render
    let dashboard = Link::new("Dashboard (via render)", "/dashboard").build(k);
    let docs = Link::new("Cloudflare Docs", "https://developers.cloudflare.com").external().build(k);
    let render = if s.window.get().0 >= 768.0 {
        row().items_center().gap(24.0).child(dashboard).child(docs)
    } else {
        col().gap(16.0).child(dashboard).child(docs)
    };
    // end

    vec![
        ("Basic", basic),
        ("In Paragraph", paragraph),
        ("External", external),
        ("Current Variant", current),
        ("Render", render),
    ]
}
