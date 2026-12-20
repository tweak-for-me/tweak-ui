//! An option's actions and a list's footer: an action presses without picking, shows only on its hot or focused row, and
//! Tab goes through them; a footer row picks as any option and is never the current one.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{AnyWindowHandle, App, Context, FocusHandle, IntoElement, Render, TestAppContext, Window, div, prelude::*, px};
use tweak_theme::{Knobs, Motion};

use super::{Dropdown, MenuEvent, list::CHECK, opened::ACT};
use crate::testing::{app, click, draw, hover, press, set_knobs, window_of};
use crate::{tokens, widgets::navigable};

/// An open select of A and B, each with two actions, then the footer rows Add and All; `current` its value.
struct Acted {
    root: FocusHandle,
    current: usize,
    open: Rc<Cell<bool>>,
    events: Rc<RefCell<Vec<String>>>,
}

impl Render for Acted {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open, events, this) = (self.open.clone(), self.events.clone(), cx.weak_entity());
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            events.borrow_mut().push(format!("{event:?}"));
            open.set(matches!(event, MenuEvent::Open(true)));
            this.update(cx, |_, cx| cx.notify()).ok();
        };
        let acted = self.events.clone();
        let acts = || [("icons/check.svg", "Redo".into()), ("icons/close.svg", "Drop".into())];
        let select =
            Dropdown::new(|_| div().id("trigger").w(px(200.)).h(px(30.)), "File", ["A", "B", "Add", "All"], self.current, on_event)
                .actions(0, acts())
                .actions(1, acts())
                .on_act(move |option, action, _, _| acted.borrow_mut().push(format!("Act({option}, {action})")))
                .footer(2)
                .icon(2, "icons/plus.svg")
                .icon(3, "icons/folder.svg")
                .open(self.open.get());
        navigable(div().size_full()).track_focus(&self.root).child(select)
    }
}

struct Run {
    cx: TestAppContext,
    window: AnyWindowHandle,
    events: Rc<RefCell<Vec<String>>>,
    inset: f32,
    gap: f32,
}

impl Run {
    fn new(current: usize) -> Self {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
        let (open, events) = (Rc::new(Cell::new(true)), Rc::new(RefCell::new(Vec::new())));
        let window = window_of(&mut cx, {
            let (open, events) = (open.clone(), events.clone());
            move |root| Acted { root, current, open, events }
        });
        draw(&mut cx, window);
        draw(&mut cx, window);
        let (inset, gap) = cx.update(|cx| (f32::from(tokens(cx).u(1.)), f32::from(tokens(cx).u(2.5))));
        Self { cx, window, events, inset, gap }
    }

    /// The trigger gap is twice the list inset. A footer row comes after a rule.
    fn row(&self, at: usize) -> (f32, f32) {
        let ruled = if at >= 2 { 9. } else { 0. };
        (60., 30. + 3. * self.inset + 32. * at as f32 + ruled + 16.)
    }

    /// The middle of row `at`'s action `n` of two, over the row's end: the last one's glyph where a check sits.
    fn act(&self, at: usize, n: usize) -> (f32, f32) {
        let last = 200. - self.inset - self.gap - CHECK / 2.;
        (last - (1 - n) as f32 * (ACT + self.gap), self.row(at).1)
    }

    fn events(&self) -> Vec<String> {
        self.events.borrow().clone()
    }
}

#[test]
fn an_action_on_a_hot_row_answers_its_option_and_action_and_picks_nothing() {
    let mut run = Run::new(0);
    let (x, y) = run.act(1, 1);
    hover(&mut run.cx, run.window, x, y);
    click(&mut run.cx, run.window, x, y);
    assert_eq!(run.events(), ["Act(1, 1)"]);
}

#[test]
fn a_hidden_action_is_clear_not_gone_and_a_press_on_its_row_beside_it_picks_the_row() {
    let mut run = Run::new(0);
    let (x, y) = run.act(1, 0);
    click(&mut run.cx, run.window, x, y);
    assert_eq!(run.events(), ["Act(1, 0)"]);
    let mut run = Run::new(0);
    let (x, y) = run.row(1);
    click(&mut run.cx, run.window, x, y);
    assert_eq!(run.events(), ["Pick(1)"]);
}

#[test]
fn tab_goes_from_the_focused_row_through_its_actions_and_out_of_the_list() {
    let tab = |keys: &'static str| {
        let mut run = Run::new(0);
        press(&mut run.cx, run.window, keys);
        run.events()
    };
    assert_eq!(tab("tab enter"), ["Act(0, 0)"], "the current row has the focus, Tab its first action");
    assert_eq!(tab("tab tab enter"), ["Act(0, 1)"]);
    assert_eq!(tab("tab tab shift-tab enter"), ["Act(0, 0)"], "back from the second to the first");
    assert_eq!(tab("tab shift-tab enter"), ["Pick(0)"], "back from the first to its row");
    assert_eq!(tab("tab tab tab"), ["Open(false)"], "on from the last closes the list");
}

#[test]
fn a_footer_row_picks_with_its_index_and_is_never_the_current_one() {
    let mut run = Run::new(3);
    press(&mut run.cx, run.window, "enter");
    assert_eq!(run.events(), ["Pick(0)"], "a footer's value opens the list on its first row");
    let mut run = Run::new(0);
    let (x, y) = run.row(3);
    click(&mut run.cx, run.window, x, y);
    assert_eq!(run.events(), ["Pick(3)"]);
}
