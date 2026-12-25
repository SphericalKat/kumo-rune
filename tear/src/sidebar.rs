use std::cell::Cell;

use kumo_rune::{
    Button, Sidebar, SidebarClose, SidebarCollapsible, SidebarConfig, SidebarContent, SidebarHeader, SidebarMenu,
    SidebarMenuButton, SidebarMenuCollapsible, SidebarState, SidebarTrigger, Text, Theme, Ui,
};
use rune::{Cx, El, Tx, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};

pub struct State {
    ui: Ui,
    side: SidebarState,
    group: bool,
    phone: bool,
    open_before: Cell<bool>,
    mobile_before: Cell<bool>,
    group_before: Cell<bool>,
    phone_before: Cell<bool>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        side: SidebarState::new(),
        group: true,
        phone: false,
        open_before: Cell::new(true),
        mobile_before: Cell::new(false),
        group_before: Cell::new(true),
        phone_before: Cell::new(false),
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.ui.poll(clock, tx)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let layer = Vec::new();
    let config =
        SidebarConfig::new().collapsible(SidebarCollapsible::Icon).viewport_width(if s.phone { 420.0 } else { 1280.0 });
    let bar = Sidebar::new("side", &s.side, |s: &mut State| &mut s.side, config);
    let ctx = bar.context();
    let header = SidebarHeader::new(&ctx).child(SidebarClose::new(&ctx).build(k)).build(k);
    let menu = SidebarMenu::new(&ctx)
        .child(SidebarMenuButton::new(&ctx, "Docs").build(k))
        .child(
            SidebarMenuCollapsible::new(&s.ui, &ctx, "projects", s.group)
                .trigger(SidebarMenuButton::new(&ctx, "Projects").chevron(s.group))
                .content(SidebarMenu::new(&ctx).child(SidebarMenuButton::new(&ctx, "Alpha").build(k)).build(k))
                .on_toggle(|s: &mut State, on| s.group = on)
                .build(k),
        )
        .build(k);
    let content = SidebarContent::new(&ctx).child(menu).build(k);
    let main = row()
        .padding(20.0)
        .gap(20.0)
        .items_start()
        .child(Button::new("Phone").on_press(|s: &mut State| s.phone = !s.phone).build(k))
        .child(SidebarTrigger::new(&ctx).build(k))
        .child(Text::new("Main").build(k));
    let layout = bar.header(header).body(content).main(main).build(k);
    kumo_rune::root(layout, layer)
}

fn shown(app: &App<State>, spot: &str) -> bool {
    app.at(spot).is_some_and(|e| !e.inert && e.opacity > 0.1 && e.rect[3] > 0.5)
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let open_before = s.open_before.replace(s.side.open());
    let mobile_before = s.mobile_before.replace(s.side.is_open_mobile());
    let group_before = s.group_before.replace(s.group);
    let phone_before = s.phone_before.replace(s.phone);
    let sheet = if s.phone { s.side.is_open_mobile() } else { s.side.open() };
    let alpha = shown(app, "Alpha");
    rule("group-content-shows-when-open-and-expanded", alpha == (s.group && sheet), || {
        format!("Alpha shown {alpha}, group {}, sheet {sheet} (phone {})", s.group, s.phone)
    })?;
    if app.hit
        && matches!(act, Act::Click(_) | Act::SlowClick(_))
        && let Some(spot) = act.clicked()
    {
        match spot {
            "Collapse sidebar" | "Expand sidebar" => {
                if s.phone {
                    rule("trigger-toggles-the-phone-panel", s.side.is_open_mobile() != mobile_before, || {
                        format!("mobile went {mobile_before} to {}", s.side.is_open_mobile())
                    })?;
                    rule("phone-trigger-keeps-desktop-open", s.side.open() == open_before, || {
                        format!("desktop went {open_before} to {}", s.side.open())
                    })?;
                } else {
                    rule("trigger-collapses-the-desktop-sidebar", s.side.open() != open_before, || {
                        format!("desktop went {open_before} to {}", s.side.open())
                    })?;
                    rule("desktop-trigger-keeps-phone-panel", s.side.is_open_mobile() == mobile_before, || {
                        format!("mobile went {mobile_before} to {}", s.side.is_open_mobile())
                    })?;
                }
            }
            "Close navigation" => {
                if s.phone && mobile_before {
                    rule("close-shuts-the-phone-panel", !s.side.is_open_mobile(), || {
                        "the phone panel stays open".into()
                    })?;
                }
                rule("close-keeps-desktop-open", s.side.open() == open_before, || {
                    format!("desktop went {open_before} to {}", s.side.open())
                })?;
            }
            "Projects" => {
                if shown(app, "Projects") {
                    rule("group-trigger-toggles-the-group", s.group != group_before, || {
                        format!("group went {group_before} to {}", s.group)
                    })?;
                }
            }
            "Phone" => {
                if phone_before && s.phone && mobile_before {
                    rule("clicking-beside-the-phone-panel-closes-it", !s.side.is_open_mobile(), || {
                        "the phone panel stays open".into()
                    })?;
                } else {
                    rule("phone-button-switches-layout", s.phone != phone_before, || "layout did not change".into())?;
                    rule(
                        "switching-layout-keeps-sidebar-state",
                        s.side.open() == open_before && s.side.is_open_mobile() == mobile_before,
                        || "sidebar state changed with the layout".into(),
                    )?;
                }
            }
            _ => {}
        }
    }
    if matches!(act, Act::Key(k) if k == "Escape") && s.phone && mobile_before {
        rule("escape-closes-the-phone-panel", !s.side.is_open_mobile(), || "the phone panel stays open".into())?;
        rule("escape-keeps-desktop-open", s.side.open() == open_before, || "desktop changed".into())?;
    }
    if matches!(act, Act::Key(k) if k == "Tab") && s.phone && !s.side.is_open_mobile() && !sheet {
        rule(
            "closed-phone-panel-is-not-a-tab-stop",
            app.focus().is_none_or(|e| e.label.as_deref() != Some("Docs") && !e.path.contains("side-nav")),
            || format!("focus is inside the closed panel: {:?}", app.focus().map(|e| e.path)),
        )?;
    }
    Ok(())
}

pub fn model() -> Model<State> {
    Model {
        id: "sidebar",
        steps: 12,
        init,
        view,
        poll: Some(poll),
        note: |_| {},
        drags: &[],
        spots: &["Collapse sidebar", "Expand sidebar", "Close navigation", "Projects", "Alpha", "Docs", "Phone"],
        keys: &["Tab", "BackTab", "Enter", "Space", "Escape"],
        texts: &[],
        pastes: &[],
        waits: &[],
        wheels: &[],
        check,
    }
}
