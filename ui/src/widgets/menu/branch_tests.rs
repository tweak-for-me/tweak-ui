//! A dropdown option that opens a list beside it: the pointer and the keys open it, a pick in it says which, and a press in
//! it is not one outside the menu.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{
    AnyWindowHandle, App, Context, FocusHandle, IntoElement, Pixels, Point, Render, TestAppContext, Window, div, point, prelude::*, px,
};
use tweak_theme::{Knobs, Motion};

use super::{Dropdown, MenuEvent};
use crate::testing::{app, click, draw, hover, press, set_knobs, window_of};
use crate::{tokens, widgets::navigable};

/// A menu that starts open: A, a branch B with x, y, z, and C; and what it was asked. `switches`: B's items are switches
/// and a pick in them keeps the menu open; `at`: where it opens in place of under its trigger.
struct Branched {
    root: FocusHandle,
    open: Rc<Cell<bool>>,
    events: Rc<RefCell<Vec<String>>>,
    switches: bool,
    at: Rc<Cell<Option<Point<Pixels>>>>,
}

impl Render for Branched {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open, events, this, switches, at) = (self.open.clone(), self.events.clone(), cx.weak_entity(), self.switches, self.at.get());
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            events.borrow_mut().push(format!("{event:?}"));
            open.set(matches!(event, MenuEvent::Open(true)) || switches && matches!(event, MenuEvent::PickIn(..)));
            this.update(cx, |_, cx| cx.notify()).ok();
        };
        let select = Dropdown::new(|_| div().id("trigger").w(px(200.)).h(px(30.)), "Action", ["A", "B", "C"], 0, on_event)
            .icon(1, "icons/folder.svg");
        let select = match switches {
            true => select.branch_checked(1, ["x", "y", "z"].map(|item| (item.into(), item != "y", Some("3".into())))),
            false => select.branch(1, ["x", "y", "z"], None),
        };
        let select = select.list_style(|list| list.pr(px(24.)).track_scroll(&gpui_kit::ScrollHandle::new())).open(self.open.get()).at(at);
        navigable(div().size_full()).track_focus(&self.root).child(select)
    }
}

struct Run {
    cx: TestAppContext,
    window: AnyWindowHandle,
    open: Rc<Cell<bool>>,
    events: Rc<RefCell<Vec<String>>>,
    at: Rc<Cell<Option<Point<Pixels>>>>,
    /// The inset of a list's rows.
    inset: f32,
}

impl Run {
    fn new() -> Self {
        Self::with(false, None)
    }

    fn with(switches: bool, at: Option<Point<Pixels>>) -> Self {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
        let (open, events, at) = (Rc::new(Cell::new(true)), Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(at)));
        let window = window_of(&mut cx, {
            let (open, events, at) = (open.clone(), events.clone(), at.clone());
            move |root| Branched { root, open, events, switches, at }
        });
        draw(&mut cx, window);
        draw(&mut cx, window);
        let inset = cx.update(|cx| f32::from(tokens(cx).u(1.)));
        Self { cx, window, open, events, at, inset }
    }

    /// The trigger gap is twice the list inset.
    fn row(&self, at: usize) -> (f32, f32) {
        (100., 30. + 3. * self.inset + 32. * at as f32 + 16.)
    }

    fn item(&self, at: usize) -> (f32, f32) {
        (270., self.row(1).1 + 32. * at as f32)
    }

    fn hover(&mut self, (x, y): (f32, f32)) {
        hover(&mut self.cx, self.window, x, y);
    }

    fn click(&mut self, (x, y): (f32, f32)) {
        click(&mut self.cx, self.window, x, y);
    }

    fn press(&mut self, keys: &'static str) {
        press(&mut self.cx, self.window, keys);
    }

    fn events(&self) -> Vec<String> {
        self.events.borrow().clone()
    }
}

#[test]
fn hovering_the_branch_opens_its_list_and_a_press_in_it_picks_the_item() {
    let mut run = Run::new();
    run.hover(run.row(1));
    run.hover((211., run.row(1).1));
    run.click(run.item(2));
    assert_eq!(run.events(), ["PickIn(1, 2)"], "the press in the list beside is not one outside the menu");
    assert!(!run.open.get());
}

#[test]
fn a_list_at_a_point_opens_there_with_its_branch_beside_it() {
    let mut run = Run::with(false, Some(point(px(300.), px(200.))));
    let row = |at: usize| (400., 200. + run.inset + 32. * at as f32 + 16.);
    let (branch, under_trigger) = (row(1), run.row(1));
    run.hover(branch);
    run.hover((511., branch.1));
    run.click((570., branch.1));
    assert_eq!(run.events(), ["PickIn(1, 0)"], "its rows are at the point");
    let mut run = Run::with(false, Some(point(px(300.), px(200.))));
    run.click(under_trigger);
    assert_eq!(run.events(), ["Open(false)"], "under the trigger is outside it");
}

#[test]
fn another_point_opens_the_list_anew_with_its_branch_closed() {
    let mut run = Run::with(false, Some(point(px(300.), px(200.))));
    run.press("down right");
    run.at.set(Some(point(px(300.), px(320.))));
    run.cx.update_window(run.window, |_, window, _| window.refresh()).unwrap();
    run.press("enter");
    assert_eq!(run.events(), ["Pick(0)"], "the focus is on its current option, not in the branch");
}

#[test]
fn a_branch_of_switches_kept_open_takes_the_next_pick() {
    let mut run = Run::with(true, None);
    run.hover(run.row(1));
    run.hover((211., run.row(1).1));
    run.click(run.item(1));
    run.click(run.item(2));
    assert_eq!(run.events(), ["PickIn(1, 1)", "PickIn(1, 2)"], "its list stays beside its row");
    assert!(run.open.get());
}

#[test]
fn a_switch_picked_by_the_keys_keeps_the_focus_for_the_next() {
    let mut run = Run::with(true, None);
    run.press("down right enter down enter");
    assert_eq!(run.events(), ["PickIn(1, 0)", "PickIn(1, 1)"]);
    run.press("escape escape");
    assert_eq!(run.events()[2..], ["Open(false)"], "Escape closes the branch, then the menu");
    assert!(!run.open.get());
}

#[test]
fn a_branch_clears_the_parent_even_with_extra_padding() {
    let mut run = Run::new();
    run.hover(run.row(1));
    // 8 px window margin, 200 px parent, then the gap.
    run.click((211., run.row(1).1));
    assert_eq!(run.events(), ["Open(false)"]);
}

#[test]
fn another_row_under_the_pointer_takes_the_branch_away() {
    let mut run = Run::new();
    run.hover(run.row(1));
    run.hover(run.row(2));
    run.click(run.item(0));
    assert_eq!(run.events(), ["Open(false)"], "with its list gone, a press there is a press outside the menu");
}

#[test]
fn right_opens_the_branch_with_its_first_item_focused_and_enter_picks_it() {
    let mut run = Run::new();
    run.press("down right enter");
    assert_eq!(run.events(), ["PickIn(1, 0)"]);
}

#[test]
fn left_closes_the_branch_and_the_menu_stays_open_on_its_current_row() {
    let mut run = Run::new();
    run.press("down right left");
    assert!(run.events().is_empty() && run.open.get());
    run.press("enter");
    assert_eq!(run.events(), ["Pick(0)"]);
}

#[test]
fn escape_closes_the_branch_first_and_the_menu_next() {
    let mut run = Run::new();
    run.press("down right escape");
    assert!(run.events().is_empty() && run.open.get(), "the first Escape closes the branch only");
    run.press("escape");
    assert_eq!(run.events(), ["Open(false)"]);
}

#[test]
fn pressing_the_branch_row_itself_picks_nothing() {
    let mut run = Run::new();
    run.click(run.row(1));
    assert!(run.events().is_empty() && run.open.get());
}
