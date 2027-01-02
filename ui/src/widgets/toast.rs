//! One host per window root. gpui-base owns toast transitions and stack layout; the kit schedules idle wakes.

mod bar;
mod card;
mod content;
mod placement;

use std::{collections::HashMap, time::Duration};

use gpui_kit::{
    App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, RenderOnce, ScrollHandle, Styled, Task, WeakEntity,
    WeakFocusHandle, Window,
    base::{Toast as Root, ToastManager, ToastMotion, ToastOptions, ToastStack, ToastStackState, ToastTransitionStatus},
    div,
    prelude::*,
};
use web_time::Instant;

use crate::{
    Role,
    motion::{full, present},
    tokens,
    widgets::{
        Callback, Press, Side, Size, Variant, button,
        button::{glyph, icon, icon_button},
        edge_toast, hosts,
    },
};

use bar::Bars;
use content::Action;
pub use content::{Toast, note, toast};
#[cfg(test)]
use placement::MARGIN;
pub use placement::Spot;

/// How many show at once; the older ones are hidden, and still run out their time.
const SHOWN: usize = 5;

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
            let host = host.read(cx);
            let mut shown = host.manager.iter().chain(host.bars.manager.iter());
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
            scroll: ScrollHandle::new(),
            fresh: true,
            focus: cx.focus_handle(),
            bars: Bars::new(cx),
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
    scroll: ScrollHandle,
    /// `state` has no hover/expansion from an earlier stack, avoiding default reallocations when empty.
    fresh: bool,
    focus: FocusHandle,
    bars: Bars,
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
        match toast.bar {
            Some(_) => self.bars.push(id, toast.settled(), cx),
            None => drop(self.manager.push(id, toast.settled(), options, cx.background_executor().now())),
        }
        cx.notify();
        id
    }

    /// Whether it was there and not leaving.
    fn dismiss(&mut self, id: u64, cx: &mut Context<Self>) -> bool {
        let now = cx.background_executor().now();
        let first = self.manager.dismiss(&id, now) || self.bars.manager.dismiss(&id, now);
        if first {
            cx.notify();
        }
        first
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
        let first = self.dismiss(id, cx);
        if let Some(back) = self.back.as_ref().and_then(WeakFocusHandle::upgrade) {
            back.focus(window, cx);
        }
        first
    }

    /// An action of toast `id`: it goes, then `act` runs, which may push another toast or open a dialog: after the focus
    /// is back.
    fn act(&mut self, id: u64, act: Callback, window: &mut Window, cx: &mut Context<Self>) {
        if self.dismiss_pressed(id, window, cx) {
            window.defer(cx, move |window, cx| act(window, cx));
        }
    }
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.contains_focused(window, cx);
        if !focused && !self.bars.focus.contains_focused(window, cx) {
            self.back = window.focused(cx).map(|focus| focus.downgrade());
        }
        let now = cx.background_executor().now();
        self.advance(now);
        let edge = self.look == ToastLook::Edge;
        let spot = if edge { self.spot.sided() } else { self.spot };
        let (bars, lift) = self.draw_bars(spot, window, cx);
        if self.manager.is_empty() {
            if !std::mem::replace(&mut self.fresh, true) {
                // The pointer that was on the last stack is not on the next.
                (self.state, self.held, self.focused) = (ToastStackState::default(), false, false);
                self.scroll = ScrollHandle::new();
                self.wake = None;
            }
            return div().children(bars);
        }
        self.fresh = false;
        // The stack takes the focus in its draw: a frame more reads it, or a toast left held would never time out.
        let focus_changed = focused != std::mem::replace(&mut self.focused, focused);
        if focus_changed {
            window.request_animation_frame();
        }
        self.held = focused || self.state.is_expanded();
        // Enters and exits run on the clock, a frame at a time; the stack's springs ask for their own frames, and a timer
        // that runs out for a toast at rest wakes the host once.
        if self.manager.iter().any(|(_, _, status)| status != ToastTransitionStatus::Present) {
            window.request_animation_frame();
        }
        self.wake_at(now, cx);
        let mut layout = motion(cx);
        // Tab reveals its destination once, before an animated expansion would move it.
        if !edge && focused {
            layout.duration = Duration::ZERO;
        }
        let mut stack =
            ToastStack::new("toasts", self.state.clone()).placement(spot.anchor()).motion(layout).focus_handle(self.focus.clone());
        for (&id, toast, status) in self.manager.visible(SHOWN) {
            let ending = status == ToastTransitionStatus::Ending;
            let shown = present((("toast", id), "shown"), !ending, window, cx).progress;
            let card = card(id, toast, status, shown, self.look, spot.side(), cx);
            stack = stack.item(("toast", id), card);
        }
        div().child(spot.place(stack, edge, lift, window.viewport_size(), &self.scroll, focused && focus_changed)).children(bars)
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
    let edge = look == ToastLook::Edge;
    let two = toast.actions.len() > 1;
    let mut acts = toast.actions.iter().zip(["toast-act", "toast-next"]).map(|(action, name)| {
        let (variant, role) = if name == "toast-next" {
            (Variant::Solid, Role::Accent)
        } else if edge || two {
            (Variant::Ghost, Role::Neutral)
        } else {
            (Variant::Outline, Role::Neutral)
        };
        let face = if edge {
            button((name, id), action.label.clone(), variant, role, Size::Sm, cx)
        } else {
            card::action((name, id), action, variant, role, cx)
        };
        let act = action.act.clone();
        face.on_press(cx.listener(move |host, _, window, cx| host.act(id, act.clone(), window, cx)))
    });
    let (glyph, target) = if edge { (18., 32.) } else { (14., card::CLOSE) };
    let close = icon_button(("toast-close", id), "Dismiss", icon(glyph::X, glyph, t.color.text_3), target, cx).on_press(cx.listener(
        move |host, _, window, cx| {
            host.dismiss_pressed(id, window, cx);
        },
    ));
    let body = if edge {
        let under = two.then(|| div().w_full().flex().justify_end().gap(t.u(1.5)).children(acts.by_ref()));
        let (title, detail) = toast.words();
        let mut note = edge_toast(title).role(toast.role);
        if let Some(detail) = detail {
            note = note.detail(detail);
        }
        if let Some(path) = toast.glyph {
            note = note.icon(path);
        }
        let face = edge_toast::face(id, &note, side, shown, cx).children(acts).child(close);
        face.when(two, |face| face.h_auto().flex_wrap().py(t.u(3.)).gap_y(t.u(2.5))).children(under).occlude()
    } else {
        card::face(id, toast, acts, close, cx).opacity(shown).block_mouse_except_scroll()
    };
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
