use kumo_rune::{InlineCopyText, Size, Text, Theme, type_};
use rune::{El, row};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let ui = &s.ui;
    let basic = InlineCopyText::new(ui, "basic", "f86b3f10-32e9-4db7-ae95-84a1b2c3d4e5")
        .labels("Copy database ID", "Database ID copied")
        .build(k);
    let resource = row()
        .w_full()
        .max_w(576.0)
        .items_center()
        .justify_between()
        .gap(16.0)
        .radius(8.0)
        .fill(k.base)
        .px(16.0)
        .py(12.0)
        .hover_group()
        .shadow_outside()
        .box_shadow(rune::Shadow { spread: 1.0, color: k.line, ..Default::default() })
        .child(Text::new("Production database").size(Size::Sm).build(k).truncate().shrink())
        .child(
            InlineCopyText::new(ui, "resource", "f86b3f10-32e9-4db7-ae95-84a1b2c3d4e5")
                .labels("Copy database ID", "Database ID copied")
                .in_group()
                .build(k),
        );
    let rich = InlineCopyText::new(ui, "rich", "f86b3f10…")
        .copies("f86b3f10-32e9-4db7-ae95-84a1b2c3d4e5")
        .content(
            row()
                .child(Text::new("Database ID: ").build(k))
                .child(Text::new("f86b3f10…").font(rune::TextStyle { weight: 700.0, ..type_::BASE }).build(k)),
        )
        .labels("Copy database ID", "Database ID copied")
        .build(k);
    vec![("Basic", basic), ("Resource Row", resource), ("Rich Content", rich)]
}
