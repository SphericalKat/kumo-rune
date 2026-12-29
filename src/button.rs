use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Curve, El, IconSource, IntoPressHandler, LoopSpec, Shadow, TextStyle, TxHandler, el, row,
};
use rune_headless as headless;

use crate::base::{
    EASE, FAST, PRESS_DOWN, PRESS_UP, SHADOW_XS, Size, Wire, fade, glyph, hover_ink, keyboard_rings, oklab_gradient,
    press_emphasis_wash, press_surface, ringed, say, still, toward, wired,
};
use crate::loader::spinner;
use crate::popup::Tooltip;
use crate::type_::{BASE, XS, weight};
use crate::ui::FocusTrack;
use crate::{Theme, Ui, icons};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Destructive,
    SecondaryDestructive,
    Outline,
}

type OwnContent = Rc<dyn Fn(&Theme, TextStyle, Color) -> El>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Base,
    Square,
    Circle,
}

/// A button with a label, an icon, or both.
///
/// ```
/// # use kumo_rune::{Button, Theme, icons};
/// # struct App { saved: bool }
/// let save = Button::new("Save").primary().icon(&icons::CHECK).on_press(|s: &mut App| s.saved = true);
/// # let _ = save.build(Theme::light());
/// ```
pub struct Button {
    label: String,
    content: Option<OwnContent>,
    icon: Option<IconSource>,
    icon_size: Option<f32>,
    variant: ButtonVariant,
    variant_set: bool,
    size: Size,
    shape: Shape,
    loading: bool,
    disabled: bool,
    focusable_when_disabled: bool,
    keep_enabled_while_loading: bool,
    no_press: bool,
    press: Option<TxHandler>,
    wire: Vec<Wire>,
    joined: Option<(bool, bool)>,
    corner_override: Option<[f32; 4]>,
    fixed: Option<(f32, f32, f32)>,
    ringless: bool,
    focus: Option<(f32, Color)>,
    ring_left: f32,
    ink: Option<Color>,
    tone: Option<Color>,
    accent: Option<(Color, Color)>,
    icon_sequence: Option<rune::Sequence>,
    href: Option<String>,
    title: Option<String>,
    refresh: bool,
    align_start: bool,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Button {
        Button {
            label: label.into(),
            content: None,
            icon: None,
            icon_size: None,
            variant: ButtonVariant::default(),
            variant_set: false,
            size: Size::default(),
            shape: Shape::Base,
            loading: false,
            disabled: false,
            focusable_when_disabled: true,
            keep_enabled_while_loading: false,
            no_press: false,
            press: None,
            wire: Vec::new(),
            joined: None,
            corner_override: None,
            fixed: None,
            ringless: false,
            focus: None,
            ring_left: 0.0,
            ink: None,
            tone: None,
            accent: None,
            icon_sequence: None,
            href: None,
            title: None,
            refresh: false,
            align_start: false,
        }
    }

    /// A square button that shows only an icon. Screen readers read `label`.
    pub fn icon_only(icon: impl Into<IconSource>, label: impl Into<String>) -> Button {
        Button { icon: Some(icon.into()), shape: Shape::Square, ..Button::new(label) }
    }

    /// A button with the refresh icon, which turns while `loading`.
    pub fn refresh(label: impl Into<String>) -> Button {
        Button {
            icon: Some((&icons::ARROWS_CLOCKWISE).into()),
            refresh: true,
            ..Button::icon_only(&icons::ARROWS_CLOCKWISE, label)
        }
    }

    /// Replaces the visible label with content of your own, such as text, an icon and a badge in a row.
    /// The closure gets the theme, the font and the text colour for the button's state, so the content follows sizes and states.
    /// The label stays the accessible name, so the content can have no text.
    pub fn content(mut self, content: impl Fn(&Theme, TextStyle, Color) -> El + 'static) -> Self {
        self.content = Some(Rc::new(content));
        self
    }

    /// The icon shown before the label.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The icon's size, when it isn't the text size.
    pub fn icon_size(mut self, points: f32) -> Self {
        self.icon_size = Some(points);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self.variant_set = true;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }

    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }

    pub fn destructive(self) -> Self {
        self.variant(ButtonVariant::Destructive)
    }

    pub fn outline(self) -> Self {
        self.variant(ButtonVariant::Outline)
    }

    /// The control height and text size. Base by default.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Makes an icon-only button round.
    pub fn circle(mut self) -> Self {
        self.shape = Shape::Circle;
        self
    }

    /// Shows a spinner in place of the icon and stops presses. On a refresh button, the icon
    /// turns and presses still work.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Stops presses and shows the disabled style.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether a disabled or loading button stays in the focus order inside a `Toolbar`. On by default.
    /// Outside a toolbar the option has no effect.
    pub fn focusable_when_disabled(mut self, focusable: bool) -> Self {
        self.focusable_when_disabled = focusable;
        self
    }

    /// Runs when someone presses the button. The handler gets your app state and may take `&mut Tx`.
    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.press = Some(handler.into_tx_handler());
        self
    }

    /// Opens `url` when pressed, and reads as a link.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.href = Some(url.into());
        if !self.variant_set {
            self.variant = ButtonVariant::Ghost;
        }
        self
    }

    /// Accepted for parity with Kumo's LinkButton; Rune opens every href the same way.
    pub fn external(self, _external: bool) -> Self {
        self
    }

    /// A tooltip shown on hover and keyboard focus. While disabled or loading, the button stays
    /// focusable so the tooltip can explain why it is unavailable.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The element key, unique among the button's siblings.
    pub fn key(self, key: impl Into<String>) -> Self {
        let key = key.into();
        self.with(move |e| e.key(key))
    }

    /// Changes the finished element: a width, a margin, a handler the builder doesn't offer.
    /// Packs the label at the start of a stretched button.
    pub fn justify_start(mut self) -> Self {
        self.align_start = true;
        self
    }

    /// Adds a function that rewrites the Button element before it is drawn.
    pub fn with(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
        self.wire.push(Box::new(f));
        self
    }

    /// Square corners on the joined sides, as `(left, right)`, and no drop shadow.
    pub(crate) fn joined(mut self, left: bool, right: bool) -> Self {
        self.joined = Some((left, right));
        self
    }

    /// The corner radii of a control inside a group or toolbar.
    pub(crate) fn corners(mut self, corners: [f32; 4]) -> Self {
        self.corner_override = Some(corners);
        self
    }

    /// No ring or shadow: the container draws them.
    pub(crate) fn ringless(mut self) -> Self {
        self.ringless = true;
        self
    }

    /// A toast's close button: 20 points, tinted with the toast's own colour.
    pub(crate) fn toast_close(self, ink: Color) -> Self {
        let hovered = fade(ink, 0.15);
        let pressed = fade(ink, 0.28);
        self.ghost()
            .size(Size::Sm)
            .icon_size(12.0)
            .ink(ink)
            .fixed(20.0, 20.0, 4.0)
            .with(move |e| e.hover_fill(hovered).press_fill(pressed).press_motion(PRESS_DOWN, PRESS_UP))
    }

    /// Replaces the default focus rings with one keyboard-only ring of `width` points.
    pub fn focus_ring(mut self, width: f32, color: Color) -> Self {
        self.focus = Some((width, color));
        self
    }

    /// The text and icon colour. The theme's default text colour by default.
    pub fn ink(mut self, ink: Color) -> Self {
        self.ink = Some(ink);
        self
    }

    /// The colour a primary button's fill and ring are mixed from.
    pub(crate) fn tone(mut self, tone: Color) -> Self {
        self.tone = Some(tone);
        self
    }

    /// An outline button in a toast's accent: its ring and text take the accent, and hover fills with a tenth of it.
    pub(crate) fn accent(mut self, accent: Color, ink: Color) -> Self {
        self.accent = Some((accent, ink));
        self.ink = Some(ink);
        self
    }

    pub(crate) fn icon_sequence(mut self, sequence: rune::Sequence) -> Self {
        self.icon_sequence = Some(sequence);
        self
    }

    pub(crate) fn size_of(&self) -> Size {
        self.size
    }

    pub(crate) fn is_hard_disabled(&self) -> bool {
        (self.disabled || self.loading) && self.title.as_deref().is_none_or(str::is_empty)
    }

    /// Whether a `Toolbar` treats this button as disabled: when `disabled` is set, or while it is loading.
    pub(crate) fn is_off(&self) -> bool {
        self.disabled || self.loading && !self.refresh
    }

    /// Whether `disabled` is set.
    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Whether a `Toolbar` keeps this button in the focus order while it is disabled. Only a `Toolbar` reads it.
    pub(crate) fn keeps_focus_when_disabled(&self) -> bool {
        self.focusable_when_disabled
    }

    /// Lets a loading button keep the look and pointer of an enabled button while it spins, for a `Toolbar`, which
    /// adds `aria-disabled`, the cursor and the tint itself. It lives here because the ink colour is chosen at build.
    pub(crate) fn loading_look_enabled(mut self) -> Self {
        self.keep_enabled_while_loading = true;
        self
    }

    /// Suppresses press visual feedback (used for locked toolbar items announced as `aria-disabled`).
    pub(crate) fn no_press_feedback(mut self) -> Self {
        self.no_press = true;
        self
    }

    /// The button as a quiet toolbar control: ghost, the toolbar's size, square when icon-only.
    /// `border` is the width of the border that the toolbar adds at the left. The browser draws the focus
    /// ring outside it.
    pub(crate) fn in_toolbar(mut self, size: Size, border: f32) -> Self {
        self.ring_left = -border;
        self.variant = ButtonVariant::Ghost;
        self.variant_set = true;
        self.size = size;
        if self.shape == Shape::Base && self.content.is_none() && self.label.is_empty() && self.icon.is_some() {
            self.shape = Shape::Square;
        }
        self
    }

    fn fixed(mut self, w: f32, h: f32, radius: f32) -> Self {
        self.fixed = Some((w, h, radius));
        self
    }

    fn build_inner(self, k: &Theme, tip: Option<(&Ui, String)>, layer: &mut Vec<El>) -> El {
        let (mut h, pad, pad_icon, gap, mut radius, font) = match self.size {
            Size::Xs => (20.0, 6.0, 4.0, 4.0, 4.0, weight(XS, 500.0)),
            Size::Sm => (26.0, 8.0, 6.0, 4.0, 6.0, weight(XS, 500.0)),
            Size::Base => (36.0, 12.0, 10.0, 6.0, 8.0, weight(BASE, 500.0).lh(20.0)),
            Size::Lg => (40.0, 16.0, 14.0, 8.0, 8.0, weight(BASE, 500.0).lh(20.0)),
        };
        let mut width = None;
        if let Some((w, fh, r)) = self.fixed {
            width = Some(w);
            h = fh;
            radius = r;
        }
        let has_title = self.title.as_deref().is_some_and(|t| !t.is_empty());
        // A refresh button keeps taking presses while its icon turns.
        let loading = self.loading && !self.refresh;
        let off = self.disabled || loading && !self.keep_enabled_while_loading;
        let unavailable = has_title && off;
        let is_link = self.href.is_some();
        let link_like = is_link && !off;
        let ink = match self.variant {
            _ if self.ink.is_some() => self.ink.unwrap_or(k.text_default),
            ButtonVariant::Primary | ButtonVariant::Destructive => match self.tone {
                Some(c) if c == k.info => k.text_on_info,
                Some(c) if c == k.success => k.text_on_success,
                Some(c) if c == k.warning => k.text_on_warning,
                Some(c) if c == k.danger => k.text_on_danger,
                Some(c) if c == k.brand => k.text_on_brand,
                Some(c) => crate::theme::color_math::best_contrast_pair(c, Color::BLACK, Color::WHITE),
                None if self.variant == ButtonVariant::Destructive => k.text_on_danger,
                None => k.text_on_brand,
            },
            ButtonVariant::SecondaryDestructive if off => fade(k.text_danger, 0.7),
            ButtonVariant::SecondaryDestructive => k.text_danger,
            ButtonVariant::Ghost | ButtonVariant::Outline if off => k.text_subtle,
            ButtonVariant::Secondary if off => fade(k.text_default, 0.7),
            _ => k.text_default,
        };

        let mut corners = match self.shape {
            Shape::Circle => [h / 2.0; 4],
            _ => match self.joined {
                Some((left, right)) => {
                    let (l, r) = (if left { 0.0 } else { radius }, if right { 0.0 } else { radius });
                    [l, r, r, l]
                }
                None => [radius; 4],
            },
        };
        if let Some(c) = self.corner_override {
            corners = c;
        }
        let mut e = row().items_center().gap(gap).h(h);
        e = if self.align_start { e.justify_start() } else { e.justify_center() };
        e = match (self.shape, self.size) {
            (Shape::Base, _) => e.pl(if self.icon.is_some() || self.loading { pad_icon } else { pad }).pr(pad),
            (_, Size::Xs) => e.size(14.0, 14.0),
            _ => e.w(h),
        };
        if let Some(w) = width {
            e = e.w(w);
        }
        e = e.corners(corners);

        let drop: &[Shadow] = if self.joined.is_some() { &[] } else { SHADOW_XS };
        let ring = |e: El, color: Color| if self.ringless { e } else { ringed(e, 1.0, color, drop) };
        // For a border that `hover_edge` draws: a second one under it would darken both.
        let shade =
            |e: El| if self.ringless { e } else { drop.iter().fold(e.shadow_outside(), |e, s| e.box_shadow(*s)) };
        let emphasis = matches!(self.variant, ButtonVariant::Primary | ButtonVariant::Destructive);
        let tone = match self.variant {
            ButtonVariant::Primary => Some(self.tone.unwrap_or(k.brand)),
            ButtonVariant::Destructive => Some(self.tone.unwrap_or(k.danger)),
            _ => None,
        };
        let mut hover_ring_edge = None;
        e = match self.variant {
            ButtonVariant::Primary | ButtonVariant::Destructive => {
                let tone = tone.unwrap_or(k.brand);
                let (top, start) = (toward(tone, 1.0, 0.3), toward(tone, 1.0, 0.15));
                let lit = Shadow { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: top, inset: true };
                let ring_color = toward(tone, 0.0, 0.1);
                let base = ring(e.fill(toward(tone, 1.0, 0.3)), ring_color);
                let gradient =
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners(corners).inert().a11y_hidden();
                let rest = oklab_gradient(gradient.fill(tone), start, tone).box_shadow(lit);
                let hovered = oklab_gradient(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).corners(corners).inert().a11y_hidden(),
                    top,
                    tone,
                )
                .box_shadow(lit);
                // Kumo's `group-hover` on an emphasis button also lights it while disabled; Rune gives a
                // disabled element no hover, so an unavailable button takes the group on an outer box.
                let base = if off { base } else { base.hover_group_pointer() };
                let base = base.child(rest).child(hovered.group_opacity(0.0, 1.0).inert());
                if !off && !self.no_press { base.press_group().child(press_emphasis_wash(tone, corners)) } else { base }
            }
            ButtonVariant::Secondary if off => ring(e.fill(fade(k.base, 0.5)), k.line),
            ButtonVariant::Secondary => ring(e.fill(k.base).hover_fill(k.tint), k.line),
            ButtonVariant::SecondaryDestructive if off => ring(e.fill(fade(k.base, 0.5)), k.line),
            ButtonVariant::SecondaryDestructive => {
                let edge = hover_edge(k.line, fade(k.danger, 0.3), corners);
                hover_ring_edge = Some(edge);
                shade(e.fill(k.base))
            }
            ButtonVariant::Ghost if off => e.fill(Color::TRANSPARENT).group_fill(k.tint),
            ButtonVariant::Ghost => e.fill(Color::TRANSPARENT).hover_fill(k.tint),
            ButtonVariant::Outline if off => ring(e, k.line),
            ButtonVariant::Outline => {
                if let Some((accent, _)) = self.accent {
                    let line = fade(accent, 0.5);
                    let edge = hover_edge(line, line, corners);
                    hover_ring_edge = Some(edge);
                    // A `transition-colors` runs on the button itself, so that also this fill fades.
                    let colors = Curve::tween_proportional(FAST, EASE);
                    shade(e).hover_fill(fade(accent, 0.1)).hover_motion(colors, colors)
                } else {
                    let edge = hover_edge(k.line, fade(k.focus, 0.25), corners);
                    hover_ring_edge = Some(edge);
                    shade(e)
                }
            }
        };
        if !off && !self.no_press {
            e = match self.variant {
                ButtonVariant::Primary | ButtonVariant::Destructive => e,
                ButtonVariant::Secondary | ButtonVariant::Ghost => press_surface(e, k.interact, false),
                ButtonVariant::SecondaryDestructive => {
                    press_surface(e, fade(k.danger, if k.dark { 0.18 } else { 0.12 }), false)
                }
                ButtonVariant::Outline => {
                    press_surface(e, self.accent.map_or(k.interact, |(accent, _)| fade(accent, 0.18)), false)
                }
            };
        }
        let outline = self.variant == ButtonVariant::Outline;
        // An outline button has an outer box, so that its text keeps its hover when it turns off. Without a press or an
        // address it can be a trigger. Then it has no box, because its press arrives on the element it returns. Turning
        // off must not change that: a different tree would cut the fade of the text.
        let boxed =
            off && (emphasis || self.variant == ButtonVariant::Ghost) || outline && (is_link || self.press.is_some());
        // Only the outline button has `transition-colors`. Its ring is a shadow, which that leaves out.
        let colors = Curve::tween_proportional(FAST, EASE);
        if let Some(edge) = hover_ring_edge {
            e = match boxed {
                true => e,
                false if outline && self.accent.is_none() => e.hover_group_pointer().hover_motion(colors, colors),
                false => e.hover_group_pointer(),
            }
            .child(edge);
        }

        let icon_size = if self.refresh {
            match self.size {
                Size::Xs => 12.0,
                Size::Sm => 16.0,
                Size::Base => 18.0,
                Size::Lg => 20.0,
            }
        } else {
            self.icon_size.unwrap_or(font.size)
        };
        // The keys keep the icon and the label when a disabled button loses its hover ring.
        let lit = if off || self.accent.is_some() { ink } else { k.text_strong };
        let mut content = Vec::new();
        if self.loading && !self.refresh {
            content.push(spinner(if self.size == Size::Lg { 16.0 } else { 14.0 }, ink));
        } else if let Some(i) = self.icon {
            let mut g = glyph(i, icon_size, ink);
            if self.refresh && self.loading {
                g = g.looping(LoopSpec::rotation(1.0));
            }
            if let Some(sequence) = self.icon_sequence {
                g = g.sequence(sequence);
            }
            if outline {
                g = hover_ink(g, ink, lit, colors).key("icon");
            }
            content.push(g);
        }
        if let Some(own) = &self.content {
            let rest = own(k, font, ink);
            let words = if outline {
                let over = own(k, font, lit)
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .unselectable()
                    .group_opacity(0.0, 1.0);
                row().dissolve().child(rest.group_opacity(1.0, 0.0)).child(over).key("label")
            } else {
                rest
            };
            content.push(words.a11y_hidden());
        } else if self.shape == Shape::Base {
            let words = say(self.label.clone(), font, ink).a11y_hidden();
            let words = if outline { hover_ink(words, ink, lit, colors).key("label") } else { words };
            content.push(words);
        }
        if emphasis {
            let inner = row().items_center().gap(6.0).children(content);
            e = e.child(inner);
        } else {
            for child in content {
                e = e.child(child);
            }
        }

        if is_link {
            e = e.selectable(true);
        } else {
            e = e.unselectable();
        }
        e = e.cursor(if off { Cursor::NotAllowed } else { Cursor::Pointer });

        let edge = tone.map(|t| toward(t, 0.0, 0.1));
        let keyboard = edge.unwrap_or(k.brand);
        let pointer = if emphasis {
            edge
        } else {
            match self.variant {
                ButtonVariant::Ghost => None,
                _ if self.ringless => Some(k.focus_soft()),
                _ => {
                    let line = self.accent.map_or(k.line, |(accent, _)| fade(accent, 0.5));
                    Some(instead_of(line, k.focus_soft(), k.canvas))
                }
            }
        };
        let swap = |e: El, rest: f32, lit: f32| hover_swap(e, corners, rest, lit);
        // These two keep the border of the hover while the pointer stays after a click.
        let hover_wins = !off && matches!(self.variant, ButtonVariant::Outline | ButtonVariant::SecondaryDestructive);
        e = e.no_focus_ring();
        if let Some((width, color)) = self.focus {
            e = e.children(keyboard_rings(ring_overlay(corners, width, color)));
        } else {
            if let Some(color) = pointer {
                let ring = ring_overlay(corners, 1.0, color).focus_ring_always();
                e = e.child(if hover_wins { swap(ring, 1.0, 0.0) } else { ring });
            }
            let ring = ring_overlay(corners, 2.0, keyboard).ml(self.ring_left);
            if hover_wins && self.accent.is_none() {
                // The hover colour wins over the brand of the 2 px focus ring too. The hover edge draws its
                // inner pixel, so draw only the outer one: a ring over the edge would blend the colour twice.
                let hovered = match self.variant {
                    ButtonVariant::Outline => fade(k.focus, 0.25),
                    _ => fade(k.danger, 0.3),
                };
                let outer = el()
                    .pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
                    .corners(corners.map(|r| if r > 0.0 { r + 1.0 } else { 0.0 }))
                    .focus_ring(1.0, 0.0, hovered)
                    .inert()
                    .a11y_hidden();
                e = e.children(keyboard_rings(ring).map(|r| swap(r, 1.0, 0.0)));
                e = e.children(keyboard_rings(outer).map(|r| swap(r, 0.0, 1.0)));
            } else {
                e = e.children(keyboard_rings(ring));
            }
        }

        let name = if self.label.is_empty() && has_title {
            self.title.clone().unwrap_or_default()
        } else {
            self.label.clone()
        };
        let mut button = headless::Button::new(still(e)).label(name);
        // As in a browser, a button that starts to load keeps the focus it has, and Tab passes it by.
        let waits = loading && off && !self.disabled && !unavailable;
        if unavailable || waits {
            button = button.aria_disabled(true);
        } else {
            button = button.disabled(off);
        }
        let repeats_name = self.title.as_deref().is_some_and(|t| t == self.label);
        if unavailable
            && !repeats_name
            && let Some(title) = self.title.clone()
        {
            button = button.description(title);
        }
        let press = self.press.clone();
        if !link_like && let Some(press) = press.clone() {
            button = button.on_press(press);
        }
        let mut e = button.build().busy(loading);
        if waits {
            e = e.tab_index(-1);
        }
        if let Some(url) = self.href.clone().filter(|_| link_like) {
            e = e.href(url);
            e = e.role("link");
            if let Some(press) = press {
                e = e.chain_on_press(press);
            }
        }
        if self.disabled || off && emphasis {
            e = e.layer_opacity(0.5);
        }
        if boxed {
            let compact = self.shape != Shape::Base && self.size == Size::Xs && self.fixed.is_none();
            let mut frame = row().h(if compact { 14.0 } else { h });
            if let Some(w) = width.or((self.shape != Shape::Base).then_some(if compact { 14.0 } else { h })) {
                frame = frame.w(w);
            }
            // The colour of the outline button's text follows this motion; its ring changes at once.
            let motion = if outline { colors } else { Anim::INSTANT };
            let mut frame = frame.hover_group_pointer().hover_motion(motion, motion);
            let mut inner = e.w_full().h_full();
            if !off && !self.no_press {
                frame = frame.press_group();
                inner = inner.group_press();
            }
            e = frame.child(inner);
        }
        e = wired(e, self.wire);
        match (tip, self.title.filter(|_| has_title)) {
            (Some((ui, key)), Some(title)) => Tooltip::new(ui, key, title).build(e, k, layer),
            _ => e,
        }
    }

    pub fn build(self, k: &Theme) -> El {
        self.build_inner(k, None, &mut Vec::new())
    }

    /// Builds the button with its `title` tooltip, keyed in the window for `ui`.
    pub fn build_with(self, ui: &Ui, key: impl Into<String>, k: &Theme, layer: &mut Vec<El>) -> El {
        self.build_inner(k, Some((ui, key.into())), layer)
    }
}

/// A focus ring that overlays the button instead of taking room in its layout.
fn ring_overlay(corners: [f32; 4], width: f32, color: Color) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(corners)
        .focus_ring(width, 0.0, color)
        .inert()
        .a11y_hidden()
}

/// The colour that, painted over `line`, looks as `color` does without the line. CSS replaces a ring by another one,
/// and Rune can only paint the second over the first. If the line hides `page`, the result is right on `page` alone.
pub(crate) fn instead_of(line: Color, color: Color, page: Color) -> Color {
    let a = if line.a < 1.0 { 1.0 - (1.0 - color.a) / (1.0 - line.a) } else { 1.0 };
    let (top, share) = (color.premul_srgb(1.0), if line.a < 1.0 { a - 1.0 } else { 1.0 - color.a });
    let below = if line.a < 1.0 { line } else { page }.premul_srgb(1.0);
    let [r, g, b] = std::array::from_fn(|i| ((top[i] + below[i] * share) / a * 255.0).round() as u8);
    Color::srgb_u8(r, g, b).alpha(a)
}

/// A ring that changes colour under the pointer, which a shadow can't do.
fn hover_edge(rest: Color, hovered: Color, corners: [f32; 4]) -> El {
    let edge = |color| {
        el().pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
            .corners(corners.map(|r| if r > 0.0 { r + 1.0 } else { 0.0 }))
            .border(1.0, color)
            .inert()
    };
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(corners)
        .child(hover_swap(edge(rest), corners, 1.0, 0.0))
        .child(hover_swap(edge(hovered), corners, 0.0, 1.0))
}

/// Shows `e` at the opacity `rest` or, under the pointer group, at `lit`, at once and whatever the group's own motion.
///
/// Rune gives an inert part with a `group_motion` no hover, so this puts `e` in a part with the button's shape.
fn hover_swap(e: El, corners: [f32; 4], rest: f32, lit: f32) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(corners)
        .group_opacity(rest, lit)
        .group_motion(Anim::INSTANT, Anim::INSTANT)
        .child(e)
}

enum GroupItem<'a> {
    Button(Button),
    Dropdown(Box<crate::Dropdown<'a>>, Button),
}

/// Buttons joined into one control.
///
/// ```
/// # use kumo_rune::{Button, ButtonGroup, Theme};
/// let k = Theme::light();
/// let _ = ButtonGroup::new("Actions").child(Button::new("Save")).build(k);
/// ```
pub struct ButtonGroup<'a> {
    label: String,
    items: Vec<GroupItem<'a>>,
    focus: Option<FocusTrack>,
}

impl<'a> ButtonGroup<'a> {
    /// Screen readers read `label` as the group's name.
    pub fn new(label: impl Into<String>) -> ButtonGroup<'a> {
        ButtonGroup { label: label.into(), items: Vec::new(), focus: None }
    }

    /// Adds a button to the group. The first and last buttons keep their outer corners round.
    pub fn child(mut self, button: Button) -> Self {
        self.items.push(GroupItem::Button(button));
        self
    }

    /// A dropdown menu with its trigger button joined into the group.
    pub fn dropdown(mut self, menu: crate::Dropdown<'a>, trigger: Button) -> Self {
        self.items.push(GroupItem::Dropdown(Box::new(menu), trigger));
        self
    }

    /// Remembers which child the keyboard focused, so it can sit above its neighbours.
    pub fn track(mut self, ui: &Ui, key: impl Into<String>) -> Self {
        self.focus = Some(FocusTrack::new(ui, key));
        self
    }

    pub fn build(self, k: &Theme) -> El {
        self.build_with(k, &mut Vec::new())
    }

    /// Draws the group. A dropdown button adds its menu to `layer`.
    pub fn build_with(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let last = self.items.len().saturating_sub(1);
        let focused = self.focus.as_ref().and_then(FocusTrack::at);
        let hard: Vec<bool> = self
            .items
            .iter()
            .map(|item| match item {
                GroupItem::Button(b) => b.is_hard_disabled(),
                GroupItem::Dropdown(_, trigger) => trigger.is_hard_disabled(),
            })
            .collect();
        let mut children = Vec::new();
        for (i, item) in self.items.into_iter().enumerate() {
            let size = match &item {
                GroupItem::Button(b) => b.size_of(),
                GroupItem::Dropdown(_, trigger) => trigger.size_of(),
            };
            let e = match item {
                GroupItem::Button(b) => b.joined(i > 0, i < last).build(k),
                GroupItem::Dropdown(menu, trigger) => {
                    let trigger = trigger.joined(i > 0, i < last);
                    (*menu).build(trigger, k, layer)
                }
            };
            let next_disabled = hard.get(i + 1).copied().unwrap_or(false);
            let keyboard_focused = matches!(focused, Some((at, true)) if at == i);
            let clip = i < last && next_disabled && !keyboard_focused;
            let mut e = if clip {
                let child = e.ml(1.0).mr(-1.0).mt(1.0);
                row().clip_x().h(size.points() + 2.0).mt(-1.0).mb(-1.0).ml(-1.0).mr(1.0).child(child)
            } else {
                e
            };
            if let Some(track) = &self.focus {
                e = e.on_focus_within_change_handler(track.watch(i));
            }
            if matches!(focused, Some((at, true)) if at == i) {
                e = e.paint_order(1);
            }
            children.push(e);
        }
        let group = row().role("group").label(self.label).w_fit().children(children);
        match &self.focus {
            Some(track) => track.watch_keys(group),
            None => group,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_scale(e: &El) -> bool {
        e.handlers.get().is_some_and(|h| h.has_press_scale())
    }

    fn tracks_press_tree(e: &El) -> bool {
        e.vis.tracks_press() || e.children.iter().any(tracks_press_tree)
    }

    fn has_scale_tree(e: &El) -> bool {
        has_scale(e) || e.children.iter().any(has_scale_tree)
    }

    #[test]
    fn enabled_standalone_buttons_track_press_without_scale() {
        let variants = [
            ButtonVariant::Primary,
            ButtonVariant::Secondary,
            ButtonVariant::Ghost,
            ButtonVariant::Outline,
            ButtonVariant::Destructive,
            ButtonVariant::SecondaryDestructive,
        ];
        for k in [Theme::light(), Theme::dark()] {
            for variant in variants {
                for e in [
                    Button::new("Action").variant(variant).build(k),
                    Button::new("Action").variant(variant).on_press(|_: &mut ()| {}).build(k),
                    Button::new("Action").variant(variant).href("https://example.com").build(k),
                ] {
                    assert!(tracks_press_tree(&e), "{variant:?} (dark={}) should track press", k.dark);
                    assert!(!has_scale_tree(&e), "{variant:?} (dark={}) should not have press_scale", k.dark);
                    assert!(
                        matches!(e.handlers.get().and_then(|h| h.press_scale_opt()), None | Some([1.0, 1.0])),
                        "{variant:?} (dark={}) should have no non-1.0 press_scale",
                        k.dark
                    );
                }
            }
        }
    }

    #[test]
    fn joined_button_tracks_press_without_scale() {
        let k = Theme::light();
        let group = ButtonGroup::new("Actions")
            .child(Button::new("One").primary())
            .child(Button::new("Two"))
            .child(Button::new("Three").ghost())
            .build(k);
        assert_eq!(group.children.len(), 3);
        for (i, child) in group.children.iter().enumerate() {
            assert!(tracks_press_tree(child), "joined button {i} should track press");
            assert!(!has_scale_tree(child), "joined button {i} should not have press_scale");
            assert!(
                matches!(child.handlers.get().and_then(|h| h.press_scale_opt()), None | Some([1.0, 1.0])),
                "joined button {i} should have no non-1.0 press_scale"
            );
        }
    }

    #[test]
    fn disabled_button_has_no_press_feedback() {
        let variants = [
            ButtonVariant::Primary,
            ButtonVariant::Secondary,
            ButtonVariant::Ghost,
            ButtonVariant::Outline,
            ButtonVariant::Destructive,
            ButtonVariant::SecondaryDestructive,
        ];
        for k in [Theme::light(), Theme::dark()] {
            for variant in variants {
                let e = Button::new("Action").variant(variant).disabled(true).build(k);
                assert!(!e.vis.tracks_press(), "disabled {variant:?} (dark={}) must not track press", k.dark);
                assert!(!has_scale(&e), "disabled {variant:?} (dark={}) must not have press_scale", k.dark);
                if matches!(variant, ButtonVariant::Primary | ButtonVariant::Destructive | ButtonVariant::Ghost) {
                    let inner = &e.children[0];
                    assert!(
                        !inner.vis.tracks_press(),
                        "disabled boxed {variant:?} (dark={}) inner must not track press",
                        k.dark
                    );
                    assert!(
                        !has_scale(inner),
                        "disabled boxed {variant:?} (dark={}) inner must not have press_scale",
                        k.dark
                    );
                }
            }
        }
    }
}
