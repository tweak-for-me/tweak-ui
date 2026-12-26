//! One host per window root. gpui-base owns toast transitions and stack layout; the kit schedules idle wakes.

use std::{collections::HashMap, rc::Rc, time::Duration};

use gpui_kit::{
    Anchor, App, AppContext, Context, Div, Entity, FocusHandle, IntoElement, ParentElement, Render, RenderOnce, SharedString, Styled, Task,
    WeakEntity, WeakFocusHandle, Window, anchored,
    base::{Toast as Root, ToastManager, ToastMotion, ToastOptions, ToastStack, ToastStackState, ToastTransitionStatus},
    deferred, div, point,
    prelude::*,
    px,
};
use web_time::Instant;

use crate::{
    Role, Text,
    motion::{full, present},
    tokens,
    widgets::{
        Callback, Press, Side, Size, Variant, button,
        button::{glyph, icon, icon_button},
        edge_toast::{self, edge_toast},
        hosts, pop, text,
    },
};

/// Over the dialogs (10), under a popup (100).
const PRIORITY: usize = 12;
const WIDTH: f32 = 340.;
const MARGIN: f32 = 16.;
/// How many show at once; the older ones are hidden, and still run out their time.
const SHOWN: usize = 5;
const LEADING: f32 = 1.4;
const GLYPH: f32 = 18.;
const CLOSE: f32 = 32.;
const TIMEOUT: Duration = Duration::from_secs(5);

/// A fixed-height card, taller by a row for two actions. One text can wrap to two lines; a title and description get
/// one each.
#[derive(Clone)]
pub struct Toast {
    title: Option<SharedString>,
    description: Option<SharedString>,
    glyph: Option<&'static str>,
    role: Role,
    timeout: Option<Duration>,
    actions: Vec<(SharedString, Callback)>,
}

/// A toast with a title; `.description(..)` adds a line under it.
pub fn toast(title: impl Into<SharedString>) -> Toast {
    Toast { title: Some(title.into()), description: None, ..note("") }
}

/// A toast of a description alone.
pub fn note(description: impl Into<SharedString>) -> Toast {
    Toast {
        title: None,
        description: Some(description.into()),
        glyph: None,
        role: Role::Neutral,
        timeout: Some(TIMEOUT),
        actions: Vec::new(),
    }
}

impl Toast {
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An svg of the app's assets before the text, in place of its tone's.
    pub fn icon(mut self, path: &'static str) -> Self {
        self.glyph = Some(path);
        self
    }

    /// Its tone: its glyph's color, and a stock glyph for success, warning, danger and info.
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// How long it stays, while the pointer and the focus are away; five seconds by default.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// It stays until it is dismissed.
    pub fn sticky(mut self) -> Self {
        self.timeout = None;
        self
    }

    /// A button on it: `act` runs, and the toast goes. A second one puts both in a row under the text, itself the one
    /// that goes on.
    pub fn action(mut self, label: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.actions.push((label.into(), Rc::new(act)));
        self
    }

    /// The same words as an edge card's: a description alone is its title.
    fn edge(&self) -> edge_toast::EdgeToast {
        let (title, detail) = match (&self.title, &self.description) {
            (Some(title), detail) => (title.clone(), detail.clone()),
            (None, description) => (description.clone().unwrap_or_default(), None),
        };
        let card = edge_toast(title).role(self.role);
        let card = match detail {
            Some(detail) => card.detail(detail),
            None => card,
        };
        match self.glyph {
            Some(path) => card.icon(path),
            None => card,
        }
    }

    /// An empty text is none; two texts take a line each, so their line breaks are spaces.
    fn settled(mut self) -> Self {
        self.title = self.title.filter(|text| !text.is_empty());
        self.description = self.description.filter(|text| !text.is_empty());
        if let (Some(title), Some(description)) = (&mut self.title, &mut self.description) {
            for text in [title, description] {
                if text.contains('\n') {
                    *text = text.lines().collect::<Vec<_>>().join(" ").into();
                }
            }
        }
        self
    }
}

/// A shown toast's, to take it away before its time.
#[derive(Clone)]
pub struct ToastHandle {
    host: WeakEntity<Host>,
    id: u64,
}

impl ToastHandle {
    /// It is there and not leaving.
    pub fn is_up(&self, cx: &App) -> bool {
        self.host.upgrade().is_some_and(|host| {
            let mut shown = host.read(cx).manager.iter();
            shown.any(|(id, _, status)| *id == self.id && status != ToastTransitionStatus::Ending)
        })
    }

    /// Dismissing one that has gone does nothing.
    pub fn dismiss(&self, cx: &mut App) {
        if let Some(host) = self.host.upgrade() {
            host.update(cx, |host, cx| host.dismiss(self.id, cx));
        }
    }
}

/// How a toast is drawn; its time, its hold and its keys are one for both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastLook {
    /// A pop in the stack's spot.
    #[default]
    Card,
    /// The edge toast's card (`edge_toast`), flush with the window's side: its stripe, its lead, its title and detail.
    Edge,
}

/// Where the stack stands in the window: a corner, or the middle of the top or the bottom edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spot {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

impl Spot {
    fn anchor(self) -> Anchor {
        match self {
            Self::TopLeft => Anchor::TopLeft,
            Self::TopCenter => Anchor::TopCenter,
            Self::TopRight => Anchor::TopRight,
            Self::BottomLeft => Anchor::BottomLeft,
            Self::BottomCenter => Anchor::BottomCenter,
            Self::BottomRight => Anchor::BottomRight,
        }
    }

    /// Where an edge card goes: flush with a side, so a middle one goes right.
    fn sided(self) -> Self {
        match self {
            Self::TopCenter => Self::TopRight,
            Self::BottomCenter => Self::BottomRight,
            spot => spot,
        }
    }

    /// The window's side an edge card is flush with.
    fn side(self) -> Side {
        match self {
            Self::TopLeft | Self::BottomLeft => Side::Left,
            _ => Side::Right,
        }
    }

    fn at_bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomCenter | Self::BottomRight)
    }
}

/// The window's toasts.
#[derive(Clone, IntoElement)]
pub struct Toasts {
    host: Entity<Host>,
}

impl Toasts {
    pub fn new(window: &Window, cx: &mut App) -> Self {
        let host = cx.new(|cx| Host {
            manager: ToastManager::new(motion(cx)),
            snaps: !full(cx),
            clock: cx.background_executor().now(),
            left: HashMap::new(),
            wake: None,
            held: false,
            focused: false,
            back: None,
            state: ToastStackState::default(),
            fresh: true,
            focus: cx.focus_handle(),
            next: 0,
            spot: Spot::default(),
            look: ToastLook::default(),
        });
        hosts::register(window.window_handle().window_id(), &host, "Toasts", cx);
        Self { host }
    }

    /// The window's, for a place that was not handed it.
    pub fn of(window: &Window, cx: &App) -> Option<Self> {
        hosts::of(window, cx).map(|host| Self { host })
    }

    /// Moves the stack, those on it too; the bottom right is where it starts.
    pub fn place(&self, spot: Spot, cx: &mut App) {
        self.host.update(cx, |host, cx| {
            host.spot = spot;
            cx.notify();
        });
    }

    /// Draws every toast so, those on the stack too.
    pub fn look(&self, look: ToastLook, cx: &mut App) {
        self.host.update(cx, |host, cx| {
            host.look = look;
            cx.notify();
        });
    }

    /// Shows `toast` over the others, at its spot.
    pub fn push(&self, toast: Toast, cx: &mut App) -> ToastHandle {
        let id = self.host.update(cx, |host, cx| host.push(toast, cx));
        ToastHandle { host: self.host.downgrade(), id }
    }

    /// How many are mounted, those that are leaving included.
    #[cfg(test)]
    pub(super) fn mounted(&self, cx: &App) -> usize {
        self.host.read(cx).manager.len()
    }
}

impl RenderOnce for Toasts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.host
    }
}

/// What the theme's motion allows: gpui-base's timing at full, a stack that snaps when it is not.
fn motion(cx: &App) -> ToastMotion {
    match full(cx) {
        true => ToastMotion::sonner(),
        false => ToastMotion { duration: Duration::ZERO, exit_duration: Duration::ZERO, ..ToastMotion::sonner() },
    }
}

struct Host {
    manager: ToastManager<u64, Toast>,
    snaps: bool,
    // The manager's timers are private, so mirror them to wake an idle window.
    clock: Instant,
    left: HashMap<u64, Duration>,
    wake: Option<(Instant, Task<()>)>,
    // The stack writes these flags during draw, after the host reads them.
    held: bool,
    focused: bool,
    back: Option<WeakFocusHandle>,
    state: ToastStackState,
    /// `state` has no hover/expansion from an earlier stack, avoiding default reallocations when empty.
    fresh: bool,
    focus: FocusHandle,
    next: u64,
    spot: Spot,
    look: ToastLook,
}

impl Host {
    fn push(&mut self, toast: Toast, cx: &mut Context<Self>) -> u64 {
        let id = self.next;
        self.next += 1;
        let snaps = !full(cx);
        if self.manager.is_empty() && self.snaps != snaps {
            (self.manager, self.snaps) = (ToastManager::new(motion(cx)), snaps);
        }
        let options = ToastOptions { timeout: toast.timeout };
        self.manager.push(id, toast.settled(), options, cx.background_executor().now());
        cx.notify();
        id
    }

    fn dismiss(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.manager.dismiss(&id, cx.background_executor().now()) {
            cx.notify();
        }
    }

    // No frames arrive during a hold. Charge elapsed time against the previous frame's state.
    fn advance(&mut self, now: Instant) {
        let elapsed = now.saturating_duration_since(std::mem::replace(&mut self.clock, now));
        if !self.held {
            for left in self.left.values_mut() {
                *left = left.saturating_sub(elapsed);
            }
        }
        let advanced = self.manager.advance(now, self.held);
        for id in advanced.ending.iter().chain(advanced.removed.iter().map(|(id, _)| id)) {
            self.left.remove(id);
        }
        for id in advanced.presented {
            if let Some(timeout) = self.manager.get(&id).and_then(|toast| toast.timeout) {
                self.left.insert(id, timeout);
            }
        }
    }

    fn wake_at(&mut self, now: Instant, cx: &mut Context<Self>) {
        let present = self.manager.iter().filter(|(_, _, status)| *status == ToastTransitionStatus::Present);
        let Some(left) = (!self.held).then(|| present.filter_map(|(id, _, _)| self.left.get(id)).min().copied()).flatten() else {
            self.wake = None;
            return;
        };
        let due = now + left;
        // Browser timers round down to milliseconds and can fire before their deadline.
        if self.wake.as_ref().is_none_or(|(at, task)| *at != due || task.is_ready()) {
            let task = cx.spawn(async move |host, cx| {
                cx.background_executor().timer(left).await;
                host.update(cx, |_, cx| cx.notify()).ok();
            });
            self.wake = Some((due, task));
        }
    }

    /// Only the first press on a leaving toast acts.
    fn dismiss_pressed(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let first = self.manager.dismiss(&id, cx.background_executor().now());
        if first {
            cx.notify();
        }
        if let Some(back) = self.back.as_ref().and_then(WeakFocusHandle::upgrade) {
            back.focus(window, cx);
        }
        first
    }
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.contains_focused(window, cx);
        if !focused {
            self.back = window.focused(cx).map(|focus| focus.downgrade());
        }
        let now = cx.background_executor().now();
        self.advance(now);
        if self.manager.is_empty() {
            if !std::mem::replace(&mut self.fresh, true) {
                // The pointer that was on the last stack is not on the next.
                (self.state, self.held, self.focused) = (ToastStackState::default(), false, false);
                self.wake = None;
            }
            return div().into_any_element();
        }
        self.fresh = false;
        // The stack takes the focus in its draw: a frame more reads it, or a toast left held would never time out.
        if focused != std::mem::replace(&mut self.focused, focused) {
            window.request_animation_frame();
        }
        self.held = focused || self.state.is_expanded();
        // Enters and exits run on the clock, a frame at a time; the stack's springs ask for their own frames, and a timer
        // that runs out for a toast at rest wakes the host once.
        if self.manager.iter().any(|(_, _, status)| status != ToastTransitionStatus::Present) {
            window.request_animation_frame();
        }
        self.wake_at(now, cx);
        let edge = self.look == ToastLook::Edge;
        let spot = if edge { self.spot.sided() } else { self.spot };
        let mut stack =
            ToastStack::new("toasts", self.state.clone()).placement(spot.anchor()).motion(motion(cx)).focus_handle(self.focus.clone());
        for (&id, toast, status) in self.manager.visible(SHOWN) {
            let ending = status == ToastTransitionStatus::Ending;
            let shown = present((("toast", id), "shown"), !ending, window, cx).progress;
            let card = card(id, toast, status, shown, self.look, spot.side(), cx);
            stack = stack.item(("toast", id), card);
        }
        // A box of the window's size, the stack at its spot: nothing in it takes a press the page could have.
        let viewport = window.viewport_size();
        let width = if edge { edge_toast::EDGE_AREA.width } else { px(WIDTH) };
        let corner =
            div().w(viewport.width).h(viewport.height).p(px(MARGIN)).when(edge, |corner| corner.px_0()).flex().map(|corner| match spot {
                Spot::TopLeft | Spot::BottomLeft => corner.justify_start(),
                Spot::TopCenter | Spot::BottomCenter => corner.justify_center(),
                Spot::TopRight | Spot::BottomRight => corner.justify_end(),
            });
        let corner = match spot.at_bottom() {
            true => corner.items_end(),
            false => corner.items_start(),
        }
        .child(div().w(width).child(stack));
        deferred(anchored().position(point(px(0.), px(0.))).child(corner)).with_priority(PRIORITY).into_any_element()
    }
}

fn card(
    id: u64,
    toast: &Toast,
    status: ToastTransitionStatus,
    shown: f32,
    look: ToastLook,
    side: Side,
    cx: &mut Context<Host>,
) -> impl IntoElement + use<> {
    let t = tokens(cx);
    let c = t.color;
    let two = toast.actions.len() > 1;
    let mut acts: Vec<_> = (toast.actions.iter().cloned().zip(["toast-act", "toast-next"]))
        .map(|((label, act), name)| {
            let (variant, role) = if name == "toast-next" { (Variant::Solid, Role::Accent) } else { (Variant::Ghost, Role::Neutral) };
            button((name, id), label, variant, role, Size::Sm, cx).on_press(cx.listener(move |host, _, window, cx| {
                // After the toast has gone and the focus is back: an action may push a toast or open a dialog.
                if host.dismiss_pressed(id, window, cx) {
                    let act = act.clone();
                    window.defer(cx, move |window, cx| act(window, cx));
                }
            }))
        })
        .collect();
    let close = icon_button(("toast-close", id), "Dismiss", icon(glyph::X, GLYPH, c.text_3), CLOSE, cx).on_press(cx.listener(
        move |host, _, window, cx| {
            host.dismiss_pressed(id, window, cx);
        },
    ));
    let under = two.then(|| div().w_full().flex().justify_end().gap(t.u(1.5)).children(acts.drain(..)));
    // The card takes the pointer: no hover or press reaches what lies under it.
    if look == ToastLook::Edge {
        let face = edge_toast::face(id, &toast.edge(), side, shown, cx).occlude().children(acts).child(close);
        // The row breaks under the words: the card grows by it.
        let face = if two { face.h_auto().flex_wrap().py(t.u(3.)).gap_y(t.u(2.5)) } else { face };
        let face = face.children(under);
        return Root::new(("toast-root", id)).transition_status(status).child(face);
    }
    let (name, hint) = (t.character.of_text(Text::Name).size, t.character.of_text(Text::Hint).size);
    let line = t.text(name.max(hint)) * LEADING;
    let gap = t.u(0.5);
    let both = toast.title.is_some() && toast.description.is_some();
    let fit = |words: Div| match both {
        true => words.h(line).truncate(),
        false => words.max_h(line * 2.).line_clamp(2).text_ellipsis(),
    };
    let words = div()
        .flex_1()
        .min_w_0()
        .h(line * 2. + gap)
        .flex()
        .flex_col()
        .justify_center()
        .gap(gap)
        .children(toast.title.clone().map(|title| fit(text(Text::Name, title, cx).line_height(line).text_color(c.text_1))))
        .children(toast.description.clone().map(|description| {
            fit(text(Text::Hint, description, cx).line_height(line).text_color(if both { c.text_2 } else { c.text_1 }))
        }));
    let ink = if toast.role == Role::Neutral { c.text_2 } else { c.tone(toast.role).ink };
    let before = toast.glyph.or_else(|| stock(toast.role)).map(|path| icon(path, GLYPH, ink));
    let under = under.map(|row| row.pr(t.u(1.)));
    let said = div().flex().items_center().gap(t.u(2.5)).children(before).child(words).children(acts).child(close);
    let body =
        pop(cx).occlude().py(t.u(3.)).pl(t.u(3.)).pr(t.u(2.)).flex().flex_col().gap(t.u(2.5)).opacity(shown).child(said).children(under);
    Root::new(("toast-root", id)).transition_status(status).child(body)
}

pub(super) fn stock(role: Role) -> Option<&'static str> {
    match role {
        Role::Success => Some(glyph::CIRCLE_CHECK),
        Role::Warning => Some(glyph::TRIANGLE_ALERT),
        Role::Danger => Some(glyph::CIRCLE_X),
        Role::Info => Some(glyph::INFO),
        Role::Neutral | Role::Accent | Role::Mark => None,
    }
}

#[cfg(test)]
mod tests;
