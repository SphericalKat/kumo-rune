use std::cell::{Cell, RefCell};
use std::rc::Rc;

use kumo_rune::{
    Button, Sidebar, SidebarClose, SidebarCollapsible, SidebarConfig, SidebarContent, SidebarHeader, SidebarMenu,
    SidebarMenuButton, SidebarMenuCollapsible, SidebarMenuItem, SidebarState, SidebarTrigger, Text, Theme, Ui,
};
use rune::{Cx, El, Tx, el, row};
use tear_host::Failure;

use crate::driver::{Act, App, Model, rule};
use crate::motion::{Ease, FRAME};

/// One scroll offset seen at a time.
#[derive(Clone, Copy)]
struct Sample {
    t: f64,
    y: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Top,
    Middle,
    Bottom,
    Lower,
}

struct Pending {
    target: Target,
    start: f32,
    traj: Vec<Sample>,
    idle: u32,
}

#[derive(Default)]
struct Log {
    samples: Vec<Sample>,
    /// The last offset the viewport reported.
    last_y: f32,
    pending: Option<Pending>,
    /// Whether the last action turned the sidebar or folded a part.
    turned: bool,
    /// What was open at the last check. An action that is cut short has none of its own.
    shape: [bool; 4],
}

#[derive(Clone, Copy)]
struct Before {
    open: bool,
    mobile: bool,
    phone: bool,
    group: bool,
    lower: bool,
    turning: bool,
}

pub struct State {
    ui: Ui,
    side: SidebarState,
    group: bool,
    phone: bool,
    lower: bool,
    turning: bool,
    /// The offset the viewport reported last, filled by a read that lands a frame later.
    seen: Rc<Cell<Option<f32>>>,
    log: RefCell<Log>,
    before: Cell<Before>,
}

fn init() -> State {
    State {
        ui: Ui::new(|s: &mut State| &mut s.ui),
        side: SidebarState::new(),
        group: true,
        phone: false,
        lower: false,
        turning: false,
        seen: Rc::default(),
        log: RefCell::new(Log::default()),
        before: Cell::new(Before {
            open: true,
            mobile: false,
            phone: false,
            group: true,
            lower: false,
            turning: false,
        }),
    }
}

fn note(s: &State) {
    s.before.set(Before {
        open: s.side.open(),
        mobile: s.side.is_open_mobile(),
        phone: s.phone,
        group: s.group,
        lower: s.lower,
        turning: s.turning,
    });
}

/// The sidebar is on screen: the desktop one, or the phone panel while it is open.
fn visible(s: &State) -> bool {
    !s.phone || s.side.is_open_mobile()
}

fn current_offset(s: &State) -> f32 {
    s.log.borrow().last_y
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    let moving = s.ui.poll(clock, tx);
    tx.read_scroll_offset_erased("side-viewport", move |s, pos, tx| {
        tx.live_only();
        let state = s.downcast::<State>();
        let y = pos.map(|p| p.offset[1]);
        state.seen.set(y);
        if let Some(y) = y {
            let mut log = state.log.borrow_mut();
            if log.pending.is_some() && (log.last_y - y).abs() > 0.01 {
                log.samples.push(Sample { t: clock, y });
            }
            log.last_y = y;
        }
    });
    moving
}

fn scroll_button(label: &'static str, id: &'static str, target: Target, k: &Theme) -> El {
    Button::new(label)
        .on_press(move |s: &mut State| {
            s.side.scroll_to_item(id);
            if !visible(s) {
                return;
            }
            let start = current_offset(s);
            let mut log = s.log.borrow_mut();
            match &mut log.pending {
                Some(pending) => pending.target = target,
                None => {
                    log.samples.clear();
                    log.pending = Some(Pending { target, start, traj: Vec::new(), idle: 0 });
                }
            }
        })
        .build(k)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    let layer = Vec::new();
    let config =
        SidebarConfig::new().collapsible(SidebarCollapsible::Icon).viewport_width(if s.phone { 420.0 } else { 1280.0 });
    let bar = Sidebar::new("side", &s.side, |s: &mut State| &mut s.side, config);
    let ctx = bar.context();
    let header = SidebarHeader::new(&ctx).child(SidebarClose::new(&ctx).build(k)).build(k);
    let mut menu = SidebarMenu::new(&ctx).child(SidebarMenuButton::new(&ctx, "Docs").item_id("top").build(k)).child(
        SidebarMenuCollapsible::new(&s.ui, &ctx, "projects", s.group)
            .trigger(SidebarMenuButton::new(&ctx, "Projects"))
            .content(SidebarMenu::new(&ctx).child(SidebarMenuButton::new(&ctx, "Alpha").build(k)).build(k))
            .on_toggle(|s: &mut State, on| s.group = on)
            .build(k),
    );
    menu = menu.child(
        SidebarMenuItem::new(&ctx).child(el().w_full().h(252.0).child(Text::new("Rows 01 to 12").build(k))).build(k),
    );
    menu = menu.child(
        SidebarMenuItem::new(&ctx)
            .item_id("middle")
            .child(el().w_full().h(21.0).child(Text::new("Row 13").build(k)))
            .build(k),
    );
    let lower = SidebarMenuCollapsible::new(&s.ui, &ctx, "lower", s.lower)
        .trigger(SidebarMenuButton::new(&ctx, "Lower"))
        .content(
            SidebarMenu::new(&ctx)
                .child(SidebarMenuButton::new(&ctx, "Lower one").build(k))
                .child(SidebarMenuButton::new(&ctx, "Lower two").build(k))
                .build(k),
        )
        .auto_scroll_on_open()
        .on_toggle(|s: &mut State, on| {
            s.lower = on;
            if on {
                let start = current_offset(s);
                let mut log = s.log.borrow_mut();
                if log.pending.is_none() {
                    log.samples.clear();
                    log.pending = Some(Pending { target: Target::Lower, start, traj: Vec::new(), idle: 0 });
                }
            }
        })
        .build(k);
    menu = menu.child(lower);
    menu = menu.child(
        SidebarMenuCollapsible::new(&s.ui, &ctx, "turning", s.turning)
            .trigger(SidebarMenuButton::new(&ctx, "Turning").chevron(s.turning))
            .content(SidebarMenu::new(&ctx).child(SidebarMenuButton::new(&ctx, "Turned").build(k)).build(k))
            .on_toggle(|s: &mut State, on| {
                s.turning = on;
            })
            .build(k),
    );
    menu = menu.child(
        SidebarMenuItem::new(&ctx).child(el().w_full().h(189.0).child(Text::new("Rows 14 to 22").build(k))).build(k),
    );
    menu = menu.child(
        SidebarMenuItem::new(&ctx)
            .item_id("bottom")
            .child(el().w_full().h(21.0).child(Text::new("Row 23").build(k)))
            .build(k),
    );
    let content = SidebarContent::new(&ctx).child(menu.build(k)).build(k);
    let main = row()
        .grow(1.0)
        .min_w(0.0)
        .padding(12.0)
        .gap(8.0)
        .flex_wrap()
        .items_start()
        .child(SidebarTrigger::new(&ctx).build(k))
        .child(
            Button::new("Phone")
                .on_press(|s: &mut State| {
                    s.phone = !s.phone;
                    s.log.borrow_mut().pending = None;
                })
                .build(k),
        )
        .child(Text::new("Main").build(k))
        .child(scroll_button("Scroll top", "top", Target::Top, k))
        .child(scroll_button("Scroll middle", "middle", Target::Middle, k))
        .child(scroll_button("Scroll bottom", "bottom", Target::Bottom, k));
    let layout = bar.header(header).body(content).main(main).build(k);
    kumo_rune::root(layout, layer)
}

fn shown(app: &App<State>, spot: &str) -> bool {
    app.at(spot).is_some_and(|e| !e.inert && e.opacity > 0.1 && e.rect[3] > 0.5)
}

fn in_sheet(e: &rune::ElementInfo) -> bool {
    e.path.contains("side-nav")
}

fn on_opener(e: Option<&rune::ElementInfo>) -> bool {
    e.is_some_and(|e| e.key.as_deref() == Some("side-trigger") || e.path.ends_with("side-trigger"))
}

/// The spot stood still before and after the action, so a press on it did not land where it used to be.
fn steady(app: &App<State>, spot: &str) -> bool {
    app.had_element(spot).zip(app.at(spot)).is_some_and(|(was, now)| {
        let rest = (was.rect[0] - was.target[0]).abs() <= 0.1 && (was.rect[1] - was.target[1]).abs() <= 0.1;
        rest && (was.rect[0] - now.rect[0]).abs() <= 0.2 && (was.rect[1] - now.rect[1]).abs() <= 0.2
    })
}

fn check(app: &App<State>, act: &Act) -> Result<(), Failure> {
    let s = &app.rt.state;
    let was = s.before.get();
    let phone_before = was.phone;
    let sheet_before = was.phone && was.mobile;
    let open_before = was.open;
    let sheet = if s.phone { s.side.is_open_mobile() } else { s.side.open() };
    let alpha = shown(app, "Alpha");
    rule("group-content-shows-when-open-and-expanded", alpha == (s.group && sheet), || {
        format!("Alpha shown {alpha}, group {}, sheet {sheet} (phone {})", s.group, s.phone)
    })?;
    let focus = app.focus();
    let focus_in_sheet = focus.as_ref().is_some_and(in_sheet);
    let focus_on_opener = on_opener(focus.as_ref());
    if app.hit
        && matches!(act, Act::Click(_) | Act::SlowClick(_))
        && let Some(spot) = act.clicked()
    {
        match spot {
            "Collapse sidebar" | "Expand sidebar" => {
                if s.phone {
                    rule("trigger-toggles-the-phone-panel", s.side.is_open_mobile() != sheet_before, || {
                        format!("mobile went {sheet_before} to {}", s.side.is_open_mobile())
                    })?;
                    rule("phone-trigger-keeps-desktop-open", s.side.open() == open_before, || {
                        format!("desktop went {open_before} to {}", s.side.open())
                    })?;
                } else {
                    rule("trigger-collapses-the-desktop-sidebar", s.side.open() != open_before, || {
                        format!("desktop went {open_before} to {}", s.side.open())
                    })?;
                    rule("desktop-trigger-keeps-phone-panel", s.side.is_open_mobile() == sheet_before, || {
                        format!("mobile went {sheet_before} to {}", s.side.is_open_mobile())
                    })?;
                }
            }
            "Close navigation" => {
                if sheet_before {
                    rule("close-shuts-the-phone-panel", !s.side.is_open_mobile(), || {
                        "the phone panel stays open".into()
                    })?;
                    // Live Kumo (table/tear.md): Close leaves the focus on nothing; the next Tab reaches the button.
                    rule("close-leaves-focus-on-nothing", focus.is_none(), || {
                        format!("focus is {:?}", focus.as_ref().map(|e| (&e.path, &e.key)))
                    })?;
                }
                rule("close-keeps-desktop-open", s.side.open() == open_before, || {
                    format!("desktop went {open_before} to {}", s.side.open())
                })?;
            }
            "Projects" => {
                if steady(app, "Projects") {
                    // sidebar.tsx:2299-2305, :2401-2408: the trigger calls toggle(), which flips the group's
                    // own open state. isCollapsibleContentShown (:2295) only hides the content while the
                    // sidebar is collapsed.
                    rule("group-trigger-toggles-the-group", s.group == !was.group, || {
                        format!("group went {} to {}", was.group, s.group)
                    })?;
                }
            }
            "Lower" => {
                if steady(app, "Lower") {
                    rule("lower-trigger-toggles-the-section", s.lower == !was.lower, || {
                        format!("lower went {} to {}", was.lower, s.lower)
                    })?;
                }
            }
            "Phone" => {
                if phone_before && sheet_before {
                    rule("clicking-beside-the-phone-panel-closes-it", !s.side.is_open_mobile(), || {
                        "the phone panel stays open".into()
                    })?;
                    // sidebar.tsx:840: the backdrop takes the press, so the page control behind it does not fire.
                    rule("clicking-beside-the-phone-panel-keeps-the-layout", s.phone, || {
                        "the press went through the backdrop".into()
                    })?;
                } else {
                    rule("phone-button-switches-layout", s.phone != phone_before, || "layout did not change".into())?;
                    rule(
                        "switching-layout-keeps-sidebar-state",
                        s.side.open() == open_before && s.side.is_open_mobile() == sheet_before,
                        || "sidebar state changed with the layout".into(),
                    )?;
                }
            }
            _ => {}
        }
    }
    if matches!(act, Act::Key(k) if k == "Enter" || k == "Space") && app.had_focus("Lower") {
        rule("lower-trigger-toggles-from-the-keyboard", s.lower == !was.lower, || {
            format!("lower went {} to {}", was.lower, s.lower)
        })?;
    }
    if matches!(act, Act::Key(k) if k == "Enter" || k == "Space") && app.had_focus("Turning") {
        rule("turning-group-toggles-from-the-keyboard", s.turning == !was.turning, || {
            format!("turning went {} to {}", was.turning, s.turning)
        })?;
    }
    if matches!(act, Act::Key(k) if k == "Escape") && sheet_before {
        rule("escape-closes-the-phone-panel", !s.side.is_open_mobile(), || "the phone panel stays open".into())?;
        rule("escape-keeps-desktop-open", s.side.open() == open_before, || "desktop changed".into())?;
        // sidebar.tsx:761-787 and live Kumo: Escape always returns focus to the button that opened the sheet,
        // also after Shift+Tab carried the focus out of it.
        rule("escape-returns-focus-to-the-opener", focus_on_opener, || {
            format!("focus is {:?}", focus.as_ref().map(|e| (&e.path, &e.key)))
        })?;
    }
    // sidebar.tsx:761-787: opening moves the focus into the sheet, by mouse and by key. The first control is
    // the Close button.
    if !sheet_before && s.phone && s.side.is_open_mobile() {
        rule("opening-the-phone-panel-focuses-inside-it", focus_in_sheet, || {
            format!("focus is {:?}", focus.as_ref().map(|e| (&e.path, &e.key)))
        })?;
    }
    if matches!(act, Act::Key(k) if k == "BackTab") && sheet_before && app.had_focus("Close navigation") {
        // Live Kumo does not trap the focus: Shift+Tab from the first control leaves the sheet.
        rule(
            "backtab-from-the-first-sheet-control-leaves-the-sheet",
            focus.as_ref().is_none_or(|e| !in_sheet(e)),
            || format!("focus stayed in the sheet at {:?}", focus.as_ref().map(|e| &e.path)),
        )?;
    }
    if s.phone && s.side.is_open_mobile() {
        // Kumo does not mark the page inert while the sheet is open (sidebar.tsx:761-787; checked live).
        rule("page-behind-an-open-sheet-is-not-inert", app.at("Main").is_some_and(|e| !e.inert), || {
            "the page behind the sheet is inert".into()
        })?;
    }
    if matches!(act, Act::Key(k) if k == "Tab") && s.phone && !s.side.is_open_mobile() {
        rule(
            "closed-phone-panel-is-not-a-tab-stop",
            app.focus().is_none_or(|e| e.label.as_deref() != Some("Docs") && !in_sheet(&e)),
            || format!("focus is inside the closed panel: {:?}", app.focus().map(|e| e.path)),
        )?;
    }
    // The sidebar settles at its open or icon width after every step.
    if let Some(aside) = app.rt.elements().into_iter().find(|e| e.path.ends_with("side-aside") && !e.exiting) {
        let want = if s.side.open() { 260.0 } else { 57.0 };
        rule("sidebar-settles-at-its-width", (aside.rect[2] - want).abs() <= 0.6, || {
            format!("aside is {:.1} wide, want {want}", aside.rect[2])
        })?;
    }
    // The entries change their height while the sidebar turns, so the target of a running scroll moves away.
    // A part that folds does the same, and the focus brings its control into view at once.
    let shape = [s.side.open(), s.group, s.lower, s.turning];
    let turned = std::mem::replace(&mut s.log.borrow_mut().shape, shape) != shape
        || matches!(act, Act::Key(k) if k == "Tab" || k == "BackTab");
    if std::mem::replace(&mut s.log.borrow_mut().turned, turned) && app.cut_in() || turned {
        s.log.borrow_mut().pending = None;
    }
    check_scroll(app, s)?;
    Ok(())
}

fn check_scroll(app: &App<State>, s: &State) -> Result<(), Failure> {
    let mut log = s.log.borrow_mut();
    if !visible(s) {
        log.pending = None;
    }
    if log.pending.is_none() {
        log.samples.clear();
        return Ok(());
    }
    let fresh: Vec<Sample> = std::mem::take(&mut log.samples);
    let pending = log.pending.as_mut().expect("checked above");
    pending.traj.extend(fresh.iter().copied());
    if !fresh.is_empty() {
        pending.idle = 0;
    }
    let last = pending.traj.last().copied();
    let y_now = last.map_or(pending.start, |l| l.y);
    let elements = app.rt.elements();
    let view = elements.iter().find(|e| e.key.as_deref() == Some("side-viewport"));
    let reached = match pending.target {
        Target::Top => y_now.abs() <= 1.0,
        Target::Bottom => {
            let bottom = elements.iter().find(|e| e.key.as_deref().is_some_and(|k| k.ends_with("item-bottom")));
            match (bottom, view) {
                (Some(item), Some(view)) => {
                    let bottom_y = item.rect[1] + item.rect[3];
                    let view_bottom = view.rect[1] + view.rect[3];
                    bottom_y <= view_bottom + 1.0 && bottom_y >= view_bottom - 40.0
                }
                _ => false,
            }
        }
        Target::Middle => {
            let item = elements.iter().find(|e| e.key.as_deref().is_some_and(|k| k.ends_with("item-middle")));
            match (item, view) {
                (Some(item), Some(view)) => {
                    let (a, b) = (item.rect[1] + item.rect[3] / 2.0, view.rect[1] + view.rect[3] / 2.0);
                    (a - b).abs() <= 1.5
                }
                _ => false,
            }
        }
        Target::Lower => {
            let panel =
                elements.iter().find(|e| e.key.as_deref().is_some_and(|k| k.ends_with("collapse-lower-content")));
            match (panel, view) {
                (Some(panel), Some(view)) => {
                    panel.rect[1] >= view.rect[1] - 1.0
                        && panel.rect[1] + panel.rect[3] <= view.rect[1] + view.rect[3] + 1.0
                }
                _ => false,
            }
        }
    };
    if reached {
        let (start, traj) = (pending.start, pending.traj.clone());
        log.pending = None;
        smooth(&traj, start)?;
        return Ok(());
    }
    if fresh.is_empty() {
        pending.idle += 1;
        if pending.idle >= 4 {
            return Err(Failure::assert(
                "scroll-ends-on-the-last-target",
                format!("the scroll stopped at {:?} before its target", last.map(|l| l.y)),
            ));
        }
    }
    Ok(())
}

/// Holds a smooth scroll to Chrome's curve: it moves in every frame, never by half its travel at once, and ends
/// on its target. Chrome's steepest frame in live Kumo was 43% of the travel (layout.md: 3, 19, 59, 82, 94).
fn smooth(traj: &[Sample], start: f32) -> Result<(), Failure> {
    let mut ys = vec![start];
    ys.extend(traj.iter().map(|s| s.y));
    let lo = ys.iter().copied().fold(start, f32::min);
    let hi = ys.iter().copied().fold(start, f32::max);
    let extent = hi - lo;
    if extent <= 2.0 {
        return Ok(());
    }
    rule("a-smooth-scroll-moves-in-every-frame", traj.len() >= 2, || {
        format!("the offset jumped {extent:.1} points in {} frames", traj.len())
    })?;
    let mut step = (traj[0].y - start).abs();
    for pair in traj.windows(2) {
        step = step.max((pair[1].y - pair[0].y).abs());
    }
    // A short scroll takes few frames, and the curve itself makes more of its way in one of them.
    let frames = (extent * 2.0).sqrt();
    let curve = |t: f32| Ease(0.4, 0.0, 0.0, 1.0).at((t / frames).min(1.0));
    let most = (0..200).map(|n| n as f32 / 200.0 * frames).map(|t| curve(t + 1.0) - curve(t)).fold(0.0, f32::max);
    rule("a-smooth-scroll-never-jumps", step <= extent * (most + 0.03).max(0.55), || {
        format!("one frame moved {step:.1} of {extent:.1} points ({:.0}%)", step / extent * 100.0)
    })?;
    // A browser scrolls by whole points, so it also stands still for a frame before a last step of less than one.
    // Where the last step was that small, one scroll had come to rest and the pause lies before the next.
    let stalls = |n: &usize| {
        let (old, new) = (traj[*n - 1], traj[*n]);
        let from = if *n > 1 { traj[*n - 2].y } else { start };
        new.t - old.t > FRAME * 1.6 && (new.y - old.y).abs() >= 1.0 && (old.y - from).abs() >= 1.0
    };
    if let Some(pair) = (1..traj.len()).find(stalls).map(|n| &traj[n - 1..=n]) {
        rule("a-smooth-scroll-moves-in-every-frame", false, || {
            format!("no change for {:.1} ms", (pair[1].t - pair[0].t) * 1000.0)
        })?;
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
        key_capture: None,
        keep: Some(|s| {
            let side = s.side.clone();
            Box::new(move |s| s.side = side)
        }),
        note,
        drags: &[],
        spots: &[
            "Collapse sidebar",
            "Expand sidebar",
            "Close navigation",
            "Projects",
            "Turning",
            "Alpha",
            "Docs",
            "Phone",
            "Scroll top",
            "Scroll middle",
            "Scroll bottom",
        ],
        keys: &["Tab", "BackTab", "Enter", "Space", "Escape"],
        texts: &[],
        pastes: &[],
        waits: &[120, 260],
        wheels: &[],
        check,
    }
}
