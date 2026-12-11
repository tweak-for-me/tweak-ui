use std::{cell::Cell, rc::Rc, time::Duration};

use gpui_kit::{AnyWindowHandle, AppContext, Context, Entity, FocusHandle, IntoElement, MouseButton, Render, TestAppContext, Window, div};
use tweak_theme::{Knobs, Motion};

use super::*;
use crate::{
    motion::LEAVE,
    testing::{app, click, draw, hover, press, set_knobs},
    widgets::navigable,
};

/// A page that counts the presses that reach it, under the toasts.
struct Page(Entity<EdgeToasts>, FocusHandle, Rc<Cell<u32>>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let under = self.2.clone();
        navigable(div().size_full())
            .id("page")
            .track_focus(&self.1)
            .on_mouse_down(MouseButton::Left, move |_, _, _| under.set(under.get() + 1))
            .child(self.0.clone())
    }
}

struct Run {
    cx: TestAppContext,
    window: AnyWindowHandle,
    toasts: Entity<EdgeToasts>,
    under: Rc<Cell<u32>>,
    /// Where the card's title is, as far from its buttons as can be.
    card: (f32, f32),
}

impl Run {
    fn new(toast: EdgeToast) -> Self {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
        let (toasts, under) = (cx.update(|cx| cx.new(|_| EdgeToasts::default())), Rc::new(Cell::new(0)));
        let window: AnyWindowHandle = cx
            .add_window({
                let (toasts, under) = (toasts.clone(), under.clone());
                move |window, cx| {
                    let root = cx.focus_handle();
                    root.focus(window, cx);
                    Page(toasts, root, under)
                }
            })
            .into();
        let width = cx.update_window(window, |_, window, _| f32::from(window.viewport_size().width)).unwrap();
        cx.update(|cx| toasts.update(cx, |toasts, cx| toasts.push("a", toast, cx)));
        draw(&mut cx, window);
        Self { cx, window, toasts, under, card: (width - card::WIDTH + 40., card::CARD / 2.) }
    }

    fn wait(&mut self, by: Duration) {
        self.cx.executor().advance_clock(by);
        draw(&mut self.cx, self.window);
    }

    fn gone(&mut self) -> bool {
        self.wait(LEAVE);
        self.cx.update(|cx| self.toasts.read(cx).is_empty())
    }

    /// Where the close button is: at the card's end, inside its padding.
    fn close(&mut self) -> (f32, f32) {
        let pr = self.cx.update(|cx| f32::from(tokens(cx).u(3.)));
        (self.card.0 - 40. + card::WIDTH - pr - card::CLOSE / 2., card::CARD / 2.)
    }
}

fn counted(runs: &Rc<Cell<u32>>) -> impl Fn(&mut Window, &mut App) + 'static {
    let runs = runs.clone();
    move |_, _| runs.set(runs.get() + 1)
}

#[test]
fn toasts_go_on_their_deadlines_undrawn_and_the_waiting_take_their_place() {
    let cx = app();
    let toasts = cx.update(|cx| cx.new(|_| EdgeToasts::default()));
    cx.update(|cx| {
        toasts.update(cx, |toasts, cx| {
            for key in ["a", "b", "c", "d"] {
                toasts.push(key, edge_toast(key), cx);
            }
        })
    });
    for _ in 0..2 {
        cx.executor().advance_clock(TIMEOUT);
        cx.run_until_parked();
        cx.executor().advance_clock(LEAVE);
        cx.run_until_parked();
    }
    assert!(cx.update(|cx| toasts.read(cx).is_empty()));
}

#[test]
fn an_action_pressed_runs_its_handler_once_and_the_toast_leaves() {
    let runs = Rc::new(Cell::new(0));
    let mut run = Run::new(edge_toast("Removed").action("Undo", counted(&runs)));
    // Tab reaches the action first: it comes before the close in the card.
    press(&mut run.cx, run.window, "tab enter");
    assert_eq!(runs.get(), 1);
    assert!(run.gone());
    press(&mut run.cx, run.window, "enter");
    assert_eq!(runs.get(), 1, "a toast that left has no action to press");
}

#[test]
fn space_presses_the_action_too() {
    let runs = Rc::new(Cell::new(0));
    let mut run = Run::new(edge_toast("Removed").action("Undo", counted(&runs)));
    press(&mut run.cx, run.window, "tab space");
    assert_eq!(runs.get(), 1);
    assert!(run.gone());
}

#[test]
fn a_close_leaves_without_running_the_action() {
    let runs = Rc::new(Cell::new(0));
    let mut run = Run::new(edge_toast("Removed").action("Undo", counted(&runs)));
    let (x, y) = run.close();
    click(&mut run.cx, run.window, x, y);
    assert!(run.gone());
    assert_eq!((runs.get(), run.under.get()), (0, 0));
}

#[test]
fn a_closable_toast_with_no_action_leaves_when_closed() {
    let mut run = Run::new(edge_toast("Saved").closable());
    let (x, y) = run.close();
    click(&mut run.cx, run.window, x, y);
    assert!(run.gone());
}

#[test]
fn the_pointer_over_a_closable_toast_pauses_its_time() {
    let mut run = Run::new(edge_toast("Saved").closable());
    hover(&mut run.cx, run.window, run.card.0, run.card.1);
    run.wait(TIMEOUT * 3);
    assert!(!run.cx.update(|cx| run.toasts.read(cx).is_empty()), "its time does not run under the pointer");
    run.wait(TIMEOUT / 2);
    hover(&mut run.cx, run.window, 5., 300.);
    run.wait(TIMEOUT / 2);
    assert!(!run.cx.update(|cx| run.toasts.read(cx).is_empty()), "it has its time to run again");
    run.wait(TIMEOUT);
    assert!(run.gone());
}

#[test]
fn a_toast_with_no_action_or_close_lets_a_press_reach_what_is_under_it() {
    let mut run = Run::new(edge_toast("Saved"));
    click(&mut run.cx, run.window, run.card.0, run.card.1);
    assert_eq!(run.under.get(), 1);
    run.wait(TIMEOUT);
    assert!(run.gone(), "and the pointer on it holds nothing");
}

#[test]
fn a_toast_with_a_close_takes_the_press_over_its_card_alone() {
    let mut run = Run::new(edge_toast("Saved").closable());
    click(&mut run.cx, run.window, run.card.0, run.card.1);
    assert_eq!(run.under.get(), 0);
    click(&mut run.cx, run.window, 20., 300.);
    assert_eq!(run.under.get(), 1, "beside the card the host lets it through");
}
