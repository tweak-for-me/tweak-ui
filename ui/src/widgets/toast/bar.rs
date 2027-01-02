//! What is tried, in a bar: over the dialogs, at the middle of the window's bottom edge, taking nothing from the page.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, FocusHandle, IntoElement, Pixels, Role as Aria, Stateful, Subscription, Window, anchored,
    base::{ElementExt, ToastManager, ToastOptions, ToastTransitionStatus},
    deferred, div, point,
    prelude::*,
    px,
};

use super::{
    Host, Spot, Toast, card, motion,
    placement::{MARGIN, PRIORITY},
};
use crate::{
    Role, Text,
    motion::present,
    tokens,
    widgets::{Callback, Dismiss, Press, Size, Variant, button, button::capped, clipped, control::on_escape, picture, pop},
};

/// The key of a bar's first action.
const ESCAPE: &str = "Esc";

/// The bars of a host: one is up at a time, the one before it may be leaving.
pub(super) struct Bars {
    pub manager: ToastManager<u64, Toast>,
    pub focus: FocusHandle,
    /// Where the last one drawn lay.
    seen: Rc<Cell<Bounds<Pixels>>>,
    keys: Option<Subscription>,
}

impl Bars {
    pub fn new(cx: &App) -> Self {
        Self { manager: ToastManager::new(motion(cx)), focus: cx.focus_handle(), seen: Rc::default(), keys: None }
    }

    pub fn push(&mut self, id: u64, toast: Toast, cx: &App) {
        let now = cx.background_executor().now();
        if self.manager.is_empty() {
            self.manager = ToastManager::new(motion(cx));
        }
        self.manager.dismiss_all(now);
        self.manager.push(id, toast, ToastOptions { timeout: None }, now);
    }

    #[cfg(test)]
    pub fn seen(&self) -> Bounds<Pixels> {
        self.seen.get()
    }

    fn escape(&self) -> Option<(u64, Callback)> {
        let (id, toast, _) = self.manager.visible(1).find(|(_, _, status)| *status != ToastTransitionStatus::Ending)?;
        Some((*id, toast.actions.first()?.act.clone()))
    }
}

impl Host {
    /// The bars, and how far up they push a stack of cards at `spot`.
    pub(super) fn draw_bars(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) -> (Vec<AnyElement>, Pixels) {
        let Bars { manager, focus, seen, keys } = &mut self.bars;
        manager.advance(cx.background_executor().now(), false);
        match (manager.is_empty(), &keys) {
            (true, _) => *keys = None,
            (false, None) => *keys = Some(listen(window, cx)),
            (false, Some(_)) => {}
        }
        if manager.iter().any(|(_, _, status)| status != ToastTransitionStatus::Present) {
            window.request_animation_frame();
        }
        let (viewport, mut lift) = (window.viewport_size(), px(0.));
        let margin = px(MARGIN);
        let met = spot.at_bottom() && (spot == Spot::BottomCenter || seen.get().left() < card::WIDTH + margin * 2.);
        let drawn = manager.iter().map(|(&id, toast, status)| {
            let up = status != ToastTransitionStatus::Ending;
            let shown = present((("bar", id), "shown"), up, window, cx).progress;
            let above = px(toast.bar.unwrap_or_default());
            if met {
                lift = lift.max((above + seen.get().size.height) * shown);
            }
            let seen = seen.clone();
            let bar = face(id, toast, window, cx)
                .when(up, |bar| bar.track_focus(focus))
                .max_w(viewport.width - margin * 2.)
                .opacity(shown)
                .mb(above - margin * (1. - shown))
                .on_prepaint(move |bounds, window, _| {
                    if up && seen.replace(bounds).size != bounds.size {
                        window.request_animation_frame();
                    }
                });
            let place = div().w(viewport.width).h(viewport.height).flex().items_end().justify_center().child(bar);
            deferred(anchored().position(point(px(0.), px(0.))).child(place)).with_priority(PRIORITY).into_any_element()
        });
        (drawn.collect(), lift)
    }
}

/// Escape without the focus, as the page under it may have a use for it too. What is open around the focus closes first.
fn listen(window: &Window, cx: &mut Context<Host>) -> Subscription {
    let this = cx.weak_entity();
    on_escape(window, cx, move |window, cx| {
        if window.is_action_available(&Dismiss, cx) {
            return false;
        }
        let taken = this.update(cx, |host, cx| {
            let first = host.bars.escape();
            first.map(|(id, act)| host.act(id, act, window, cx)).is_some()
        });
        taken.unwrap_or_default()
    })
}

fn face(id: u64, toast: &Toast, window: &mut Window, cx: &mut Context<Host>) -> Stateful<Div> {
    let (title, detail) = toast.words();
    let body = toast.body.as_ref().map(|draw| div().flex_none().child(draw(window, cx)));
    let acts: Vec<_> = (toast.actions.iter().zip(["toast-act", "toast-next"]).enumerate())
        .map(|(at, (action, name))| {
            let (variant, role) = [(Variant::Outline, Role::Neutral), (Variant::Solid, Role::Accent)][at];
            let face = button((name, id), action.label.clone(), variant, role, Size::Md, cx);
            let face = if at == 0 { capped(face, "key", ESCAPE, variant, role, Size::Md, cx) } else { face };
            let act = action.act.clone();
            face.on_press(cx.listener(move |host, _, window, cx| host.act(id, act.clone(), window, cx)))
        })
        .collect();
    let t = tokens(cx);
    let words = div()
        .flex()
        .flex_col()
        .min_w_0()
        .max_w(t.px(360.))
        .gap(t.px(2.))
        .child(clipped("title", Text::Name, title.clone()).text_color(t.color.text_1))
        .children(detail.map(|detail| clipped("description", Text::Hint, detail).text_color(t.color.text_2)));
    pop(cx)
        .id(("toast-bar", id))
        .role(Aria::Toolbar)
        .aria_label(title)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(t.u(4.))
        .pl(t.u(4.))
        .pr(t.u(3.5))
        .py(t.u(3.))
        .children(toast.picture.clone().map(|(name, art)| picture(name, art).size(32.)))
        .child(words)
        .children(body)
        .child(div().flex().flex_none().ml_auto().gap(t.u(2.)).children(acts))
        .block_mouse_except_scroll()
        // A press in it leaves the focus with the page; Tab still walks in.
        .capture_any_mouse_down(|_, window, _| window.prevent_default())
}
