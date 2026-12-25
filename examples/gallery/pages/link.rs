use kumo_rune::{Link, LinkVariant, Theme, say, type_};
use rune::{El, InlineBox, col, el, row};

use super::{Demos, width};

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, _: f32, _: f32, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let basic = {
        let links = vec![
            Link::new("Default inline link", "#").key("link-inline").build(k),
            Link::new("Current color link", "#").variant(LinkVariant::Current).key("link-current").build(k),
            Link::new("Plain inline link", "#").variant(LinkVariant::Plain).key("link-plain").build(k),
        ];
        if width() >= 768.0 {
            el().w_fit().grid_columns(&[rune::GridTrack::fr(1.0); 3]).gaps(16.0, 24.0).children(links)
        } else {
            col().gap(16.0).children(links)
        }
    };
    let paragraph = {
        let before = "This is a paragraph with an ";
        let link = "inline link";
        let after = " that flows naturally with the surrounding text. Links maintain proper underline offset for readability.";
        let full = format!("{before}{after}");
        let style = type_::BASE.lh(22.75);
        let slot = InlineBox::new(61.56, 22.75).baseline(16.0);
        let child = Link::new(link, "#").font(style).key("link-paragraph").build(k);
        say(full, style, k.text_default).wrap().max_w(448.0).inline(before.len(), slot, child)
    };
    let external = Link::new("Visit Cloudflare", "https://cloudflare.com").external().key("link-external").build(k);
    let current = {
        let before = "This error message contains a ";
        let link = "link";
        let after = " that inherits the red color from its parent.";
        let full = format!("{before}{after}");
        let style = type_::BASE;
        let slot = InlineBox::new(22.75, 21.0).baseline(16.0);
        let child = Link::new(link, "#").variant(LinkVariant::Current).color(k.text_danger).font(style).key("link-current-demo").build(k);
        say(full, style, k.text_danger).inline(before.len(), slot, child)
    };
    let render = {
        let links = vec![
            Link::new("Dashboard (via render)", "/dashboard").build(k),
            Link::new("Cloudflare Docs", "https://developers.cloudflare.com").external().build(k),
        ];
        if width() >= 768.0 {
            row().items_center().gap(24.0).children(links)
        } else {
            col().gap(16.0).children(links)
        }
    };
    vec![
        ("Basic", basic),
        ("In Paragraph", paragraph),
        ("External", external),
        ("Current Variant", current),
        ("Render", render),
    ]
}
