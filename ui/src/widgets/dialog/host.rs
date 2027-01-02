//! The stack of dialogs: commands in, gpui-base's dialog for the top one, inert cards for the rest. Nothing here lays out
//! by the stack's depth: a card is its own size, and the depth moves what is painted (a lift, a shade).

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, AppContext, Bounds, ClickEvent, Context, Entity, FocusHandle, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, RenderOnce, SharedString, Size, Styled, Subscription, WeakEntity, Window, WindowId, anchored,
    base::{AlertDialog, Dialog as Base},
    deferred, div, hsla, point,
    prelude::FluentBuilder,
    px,
};

use crate::{
    Motion,
    motion::{fade_to, present, slide_to},
    tokens,
    widgets::{Callback, Dismiss, entrance::Entrance, hosts, place::Over, surface::pop_radius},
};

/// How far a card above lifts the one under it, and how far a card rises as it enters.
const LIFT: f32 = 12.;
const RISE: f32 = 8.;
/// The largest control a card comes out of whole: of a wider row or a picture, only where it was pressed.
const CONTROL: Size<Pixels> = Size { width: px(360.), height: px(96.) };
/// Under as many others a card is still painted.
const BEHIND: f32 = 2.;
/// Under the cards, in `deferred`'s order: over the page, under gpui-base's dialog (10). A `modal` is under them all.
pub(super) const MODAL_SCRIM: usize = 6;
pub(super) const MODAL: usize = 7;
const SCRIM: usize = 8;
const INERT: usize = 9;

type Build = Rc<dyn Fn(&DialogHandle, &mut Window, &mut App) -> AnyElement>;
type Confirm = Rc<dyn Fn(&DialogHandle, &mut Window, &mut App)>;

/// What to open: a name for assistive tech, and the card, built each frame it is shown.
#[derive(Clone)]
pub struct Dialog {
    name: SharedString,
    alert: bool,
    persistent: bool,
    scrim: bool,
    top: bool,
    build: Build,
    closed: Option<Callback>,
    confirm: Option<Confirm>,
}

pub fn dialog<E: IntoElement>(
    name: impl Into<SharedString>,
    build: impl Fn(&DialogHandle, &mut Window, &mut App) -> E + 'static,
) -> Dialog {
    Dialog {
        name: name.into(),
        alert: false,
        persistent: false,
        scrim: true,
        top: false,
        build: Rc::new(move |handle, window, cx| build(handle, window, cx).into_any_element()),
        closed: None,
        confirm: None,
    }
}

impl Dialog {
    /// An alert dialog: its role says so, and a press on the scrim does not close it.
    pub fn alert(mut self) -> Self {
        self.alert = true;
        self
    }

    /// Neither Escape nor a press on the scrim closes it: only its own handle does, from a button in it.
    pub fn persistent(mut self) -> Self {
        self.persistent = true;
        self
    }

    /// A press on the scrim does not close it, so what was typed in it stays; Escape and its × still do.
    pub fn ignore_scrim(mut self) -> Self {
        self.scrim = false;
        self
    }

    /// Hangs from a fixed line near the top instead of the middle: a card whose height changes (tabs, a list that
    /// filters) grows downward and does not jump.
    pub fn at_top(mut self) -> Self {
        self.top = true;
        self
    }

    /// Enter while the card itself has the focus, as it has when the dialog opens: `confirm` runs. A control in the card
    /// that has the focus keeps its Enter, and `confirm` is the one to close the dialog if it should.
    pub fn on_confirm(mut self, confirm: impl Fn(&DialogHandle, &mut Window, &mut App) + 'static) -> Self {
        self.confirm = Some(Rc::new(confirm));
        self
    }

    /// Called once it has been closed, by whatever means.
    pub fn on_close(mut self, closed: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.closed = Some(Rc::new(closed));
        self
    }
}

/// An open dialog's, to close it from its card.
#[derive(Clone)]
pub struct DialogHandle {
    host: WeakEntity<Host>,
    id: u64,
}

impl DialogHandle {
    /// Whether it is open: a closing one is not.
    pub fn is_open(&self, cx: &App) -> bool {
        self.host.upgrade().is_some_and(|host| host.read(cx).stack.iter().any(|entry| entry.id == self.id && entry.open))
    }

    /// Whether it is the open dialog on top: the one the keys are for.
    pub fn is_top(&self, cx: &App) -> bool {
        self.host.upgrade().is_some_and(|host| host.read(cx).is_top(self.id))
    }

    /// Closing a closed dialog does nothing.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        if let Some(host) = self.host.upgrade() {
            host.update(cx, |host, cx| host.close(self.id, window, cx));
        }
    }
}

struct Entry {
    id: u64,
    dialog: Dialog,
    /// Until its exit ends it stays, closed.
    open: bool,
    /// The card's: the focus goes in on open, and back to it, or to the control that had it, when what is over it closes.
    focus: FocusHandle,
    /// What was pressed to open it.
    from: Option<Bounds<Pixels>>,
    /// What had the focus in the card under it.
    opener: Option<FocusHandle>,
}

/// The window's dialogs, made once where the window is composed and mounted once at its root, over the page.
#[derive(Clone, IntoElement)]
pub struct Dialogs {
    host: Entity<Host>,
}

impl Dialogs {
    pub fn new(window: &Window, cx: &mut App) -> Self {
        let window_id = window.window_handle().window_id();
        let host = cx.new(|_| Host { stack: Vec::new(), next: 0, page: None, window: window_id });
        hosts::register(window_id, &host, "Dialogs", cx);
        Self { host }
    }

    /// The window's, for a place that was not handed it.
    pub fn of(window: &Window, cx: &App) -> Option<Self> {
        hosts::of(window, cx).map(|host| Self { host })
    }

    /// Opens `dialog` over the others: the focus goes into it, and comes back to where it was when it closes.
    pub fn open(&self, dialog: Dialog, window: &mut Window, cx: &mut App) -> DialogHandle {
        let id = self.host.update(cx, |host, cx| host.open(dialog, window, cx));
        DialogHandle { host: self.host.downgrade(), id }
    }

    /// Whether any is open: a closing one is not.
    pub fn any_open(&self, cx: &App) -> bool {
        self.host.read(cx).top().is_some()
    }

    /// Calls `changed` as one opens or closes: what waits until none is open asks `any_open` then.
    pub fn observe<T: 'static>(
        &self,
        window: &mut Window,
        cx: &mut Context<T>,
        mut changed: impl FnMut(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> Subscription {
        cx.observe_in(&self.host, window, move |this, _, window, cx| changed(this, window, cx))
    }

    /// Puts the focus back in the top card, if one is open: something that came up late took it.
    pub fn refocus(&self, window: &mut Window, cx: &mut App) {
        let host = self.host.read(cx);
        let focus = host.top().map(|at| host.stack[at].focus.clone());
        if let Some(focus) = focus {
            focus.focus(window, cx);
        }
    }

    /// How many are open, not counting those that are closing.
    #[cfg(test)]
    pub(super) fn open_count(&self, cx: &App) -> usize {
        self.host.read(cx).stack.iter().filter(|entry| entry.open).count()
    }

    /// How many are drawn, closing ones included.
    #[cfg(test)]
    pub(super) fn drawn_count(&self, cx: &App) -> usize {
        self.host.read(cx).stack.len()
    }
}

impl RenderOnce for Dialogs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.host
    }
}

struct Host {
    /// In the order they opened.
    stack: Vec<Entry>,
    next: u64,
    /// What had the focus when the page last gave it up for a dialog: where it goes when none is open.
    page: Option<FocusHandle>,
    window: WindowId,
}

impl Host {
    /// The last open one: the one that has the input.
    fn top(&self) -> Option<usize> {
        self.stack.iter().rposition(|entry| entry.open)
    }

    fn is_top(&self, id: u64) -> bool {
        self.top().is_some_and(|at| self.stack[at].id == id)
    }

    fn open(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) -> u64 {
        debug_assert_eq!(window.window_handle().window_id(), self.window, "a window's Dialogs is opened from that window");
        let had = window.focused(cx);
        let opener = if self.top().is_some() {
            had
        } else {
            self.page = had;
            None
        };
        let (id, focus) = (self.next, cx.focus_handle());
        self.next += 1;
        let from = window.clicked_on().map(|at| match at.size {
            size if size.width <= CONTROL.width && size.height <= CONTROL.height => at,
            _ => {
                let pointer = window.mouse_position();
                Bounds { origin: if at.contains(&pointer) { pointer } else { at.center() }, size: Size::default() }
            }
        });
        self.stack.push(Entry { id, dialog, open: true, focus: focus.clone(), from, opener });
        focus.focus(window, cx);
        cx.notify();
        id
    }

    fn close(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        debug_assert_eq!(window.window_handle().window_id(), self.window, "a window's Dialogs is closed from that window");
        let was_top = self.is_top(id);
        let Some(entry) = self.stack.iter_mut().find(|entry| entry.id == id && entry.open) else { return };
        entry.open = false;
        let (closed, opener) = (entry.dialog.closed.clone(), entry.opener.take());
        // The one under goes back to its card first: what a covered card drew may be gone.
        if was_top && let Some(back) = self.top().map(|at| self.stack[at].focus.clone()).or_else(|| self.page.take()) {
            back.focus(window, cx);
            if let Some(opener) = opener {
                window.on_next_frame(move |window, cx| {
                    if back.is_focused(window) && opener.is_rendered(window) {
                        opener.focus(window, cx);
                    }
                });
            }
        }
        cx.notify();
        if let Some(closed) = closed {
            window.defer(cx, move |window, cx| closed(window, cx));
        }
    }
}

/// The line a card hung `at_top` starts at, in units, from the window's top edge.
const TOP: f32 = 24.;

/// A host laid out for its card: centered by default, from `top` down when the dialog hangs. gpui-base's host is
/// centered too, and takes this as its style.
fn placed<S: Styled>(host: S, top: Option<gpui_kit::Pixels>) -> S {
    match top {
        Some(top) => host.items_start().pt(top),
        None => host,
    }
}

/// `child` over the whole window, centered or from `top`, at `priority`: it paints after the page, and after the layers
/// under it.
pub(super) fn layer(
    priority: usize,
    window: Size<gpui_kit::Pixels>,
    padding: gpui_kit::Pixels,
    top: Option<gpui_kit::Pixels>,
    child: impl IntoElement,
) -> AnyElement {
    let host = div().w(window.width).h(window.height).p(padding).flex().items_center().justify_center().child(child);
    deferred(anchored().position(point(px(0.), px(0.))).child(placed(host, top))).with_priority(priority).into_any_element()
}

/// What lies under a dialog: the page dimmed by black, as much as the mode asks.
pub(super) fn dim(cx: &App) -> Hsla {
    dimmed(1., cx)
}

/// Under `dialogs` of them, each as dark as the first.
fn dimmed(dialogs: f32, cx: &App) -> Hsla {
    let left: f32 = if tokens(cx).dark { 0.45 } else { 0.65 };
    hsla(0., 0., 0., 1. - left.powf(dialogs))
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let (level, padding) = (t.motion, t.u(6.));
        let viewport = window.viewport_size();
        // Leave a tall card 560 px on a short screen without covering the title bar.
        let line = (viewport.height - padding - t.px(560.)).clamp(t.u(14.), t.u(TOP));
        let host = cx.entity();
        let top = self.top();
        let mut layers = Vec::new();

        let scrim = present("dialogs-scrim", top.is_some(), window, cx);
        let mut above = self.stack.iter().filter(|entry| entry.open).count();
        if scrim.should_render() {
            let deep = fade_to("dialogs-deep", above.max(1) as f32, window, cx);
            layers.push(layer(SCRIM, viewport, px(0.), None, div().size_full().bg(dimmed(deep, cx)).opacity(scrim.progress)));
        }

        let mut gone = Vec::new();
        let mut cards = false;
        for (at, entry) in self.stack.iter().enumerate() {
            // What is over a card moves it back: a depth that is retargeted as dialogs open and close over it.
            above -= usize::from(entry.open);
            let key = entry.id as usize;
            let entrance = Entrance::of_dialog(("dialog-way", key), entry.open, entry.from, window, cx);
            if !entrance.shows() {
                gone.push(entry.id);
                continue;
            }
            let covered = above as f32;
            let (depth, veil) = (slide_to((key, "depth"), covered, window, cx), fade_to((key, "veil"), covered, window, cx));
            let (lift, rise) = match level {
                Motion::Full => (depth.min(BEHIND + 1.) * LIFT, (1. - entrance.opacity()) * RISE),
                _ => (0., 0.),
            };
            let alpha = (BEHIND + 1. - veil).clamp(0., 1.) * entrance.opacity();
            if alpha <= 0. && top != Some(at) {
                continue;
            }

            let handle = DialogHandle { host: host.downgrade(), id: entry.id };
            // Under the card's own namespace: what its builder keeps by key is its own, not another card's.
            // What is open in a card that leaves goes with it.
            let over = Over::default();
            over.opened_from(None, entrance.leaving());
            let card = window.with_id(("dialog", key), |window| over.content(|| (entry.dialog.build)(&handle, window, cx)));
            // Moved without being resized: a box that is lifted does not wrap its text again.
            let card = div()
                .id(("dialog", key))
                .track_focus(&entry.focus)
                // A press in the card is not one on the backdrop under it, as gpui-base's own popup keeps it.
                .occlude()
                .relative()
                .top(px(rise - lift))
                .opacity(alpha)
                .flex()
                .flex_col()
                .max_w_full()
                .max_h_full()
                .child(card)
                // Dark, not see-through: the page would be read through it.
                .when(veil > 0., |card| card.child(div().absolute().inset_0().rounded(pop_radius(cx)).bg(dimmed(veil, cx))));
            cards = true;

            let hung = entry.dialog.top.then_some(line);
            if top != Some(at) {
                layers.push(layer(INERT, viewport, padding, hung, entrance.draws(card)));
                continue;
            }
            let card = match entry.dialog.confirm.clone() {
                Some(confirm) => {
                    let (handle, focus) = (handle.clone(), entry.focus.clone());
                    card.on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "enter" && !event.keystroke.modifiers.modified() && focus.is_focused(window) {
                            confirm(&handle, window, cx);
                            cx.stop_propagation();
                        }
                    })
                }
                None => card,
            };
            let card = entrance.draws(card);
            let (closed, escape, persistent) = (handle.clone(), handle, entry.dialog.persistent);
            let closed = move |_: &ClickEvent, window: &mut Window, cx: &mut App| closed.close(window, cx);
            // The scrim is the host's; this backdrop only takes the press, for the top dialog to close on.
            let catcher = div().size_full();
            let modal = if entry.dialog.alert {
                let alert = AlertDialog::new(cx).close_on_escape(false).backdrop(catcher).popup(card).on_close(closed).p(padding);
                placed(alert, hung).into_any_element()
            } else {
                let base = Base::new(cx)
                    .accessibility_label(entry.dialog.name.clone())
                    .close_on_escape(false)
                    .close_on_backdrop_press(!persistent && entry.dialog.scrim)
                    .backdrop(catcher)
                    .popup(card)
                    .on_close(closed)
                    .p(padding);
                placed(base, hung).into_any_element()
            };
            // Escape is the kit's, on an ancestor of the trap too: a focus the trap puts on its own container reaches it,
            // and a menu open in the card has had it first.
            // A persistent one still takes the action: it is its, not the page's under it.
            let dismiss = move |_: &Dismiss, window: &mut Window, cx: &mut App| {
                if !persistent {
                    escape.close(window, cx);
                }
            };
            layers.push(div().on_action(dismiss).child(modal).into_any_element());
        }
        if cards && top.is_some() {
            // Over the cards that are covered or leaving, under the top dialog: they take no hover and no press.
            layers.push(layer(INERT, viewport, px(0.), None, div().size_full().occlude()));
        }
        if !gone.is_empty() {
            // Not in a draw: a notify there would not repaint.
            window.defer(cx, move |_, cx| {
                host.update(cx, |host, cx| {
                    host.stack.retain(|entry| !gone.contains(&entry.id));
                    cx.notify();
                })
            });
        }
        div().children(layers)
    }
}
