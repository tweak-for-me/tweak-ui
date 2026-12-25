//! A button's menu and its branches in a headless window: the pointer and the keys open them, an item does its own action,
//! and only a branch's checkbox leaves the menu open.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui_kit::{
    AnyWindowHandle, App, Context, FocusHandle, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, Render,
    TestAppContext, Window, div, point, prelude::*, px,
};
use tweak_theme::{Knobs, Motion};

use super::{ContextMenu, Item, Menu, acts::ACT, list::CHECK};
use crate::testing::{app, click, draw, hover, press, right_click, set_knobs, window_of};
use crate::{tokens, widgets::navigable};

/// What a branch's items are.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    Checked,
    /// One of a few, the second in effect.
    Current,
    /// More than a list beside shows at once.
    Long,
    /// C has a branch too, of one.
    Two,
    /// C stays.
    Stays,
    /// A has an action, x two.
    Acts,
}

/// A button with a menu of A, B with x, y and z beside it, and C, and an area under it with the same menu; what was
/// picked, how often the items were made, and the keys that reached the page.
struct Page {
    root: FocusHandle,
    kind: Kind,
    disabled: bool,
    shown: bool,
    log: Log,
}

#[derive(Clone, Default)]
struct Log {
    picked: Rc<RefCell<Vec<&'static str>>>,
    made: Rc<Cell<usize>>,
    keys: Rc<Cell<usize>>,
}

fn items(kind: Kind, log: Log) -> impl FnOnce(&App) -> [Item; 3] {
    move |_| {
        log.made.set(log.made.get() + 1);
        let item = |name: &'static str| {
            let picked = log.picked.clone();
            Item::new(name).on_pick(move |_, _| picked.borrow_mut().push(name))
        };
        let act = |item: Item, name: &'static str| {
            let picked = log.picked.clone();
            item.act("icons/close.svg", name, move |_, _| picked.borrow_mut().push(name))
        };
        let names = if kind == Kind::Long { [["x"; 11].as_slice(), &["z"]].concat() } else { vec!["x", "y", "z"] };
        let branch = names.into_iter().map(|name| match kind {
            Kind::Plain | Kind::Long | Kind::Two | Kind::Stays => item(name),
            Kind::Acts if name == "x" => act(act(item(name).current(true), "x1"), "x2"),
            Kind::Acts => item(name),
            Kind::Checked => item(name).checked(name != "y").meta("3"),
            Kind::Current => item(name).current(name == "y"),
        });
        let last = match kind {
            Kind::Two => Item::new("C").branch([item("c")]),
            Kind::Stays => item("C").checked(true).stays(),
            _ => item("C").group("Group"),
        };
        let first = if kind == Kind::Acts { act(item("A"), "a1") } else { item("A") };
        [first, Item::new("B").branch(branch), last]
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let keys = self.log.keys.clone();
        let button = Menu::new("Action", |_, _| div().id("button").w(px(200.)).h(px(30.)), items(self.kind, self.log.clone()));
        let area = div().id("area").absolute().left_0().top(px(300.)).size_full();
        navigable(div().size_full())
            .track_focus(&self.root)
            .on_key_down(move |_, _, _| keys.set(keys.get() + 1))
            .child(button.disabled(self.disabled).when(self.shown, |button| button.open(true, |_, _, _| {})))
            .child(ContextMenu::new("Area", area, items(self.kind, self.log.clone())))
    }
}

struct Run {
    cx: TestAppContext,
    window: AnyWindowHandle,
    log: Log,
    /// The inset of a list's rows.
    inset: f32,
}

impl Run {
    fn new(kind: Kind) -> Self {
        Self::with(kind, false, false, Motion::None)
    }

    fn with(kind: Kind, disabled: bool, shown: bool, motion: Motion) -> Self {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { motion, ..Knobs::default() }));
        let log = Log::default();
        let window = window_of(&mut cx, {
            let log = log.clone();
            move |root| Page { root, kind, disabled, shown, log }
        });
        draw(&mut cx, window);
        draw(&mut cx, window);
        let inset = cx.update(|cx| f32::from(tokens(cx).u(1.)));
        Self { cx, window, log, inset }
    }

    /// `new` with the menu opened by a press on its button.
    fn opened(kind: Kind) -> Self {
        let mut run = Self::new(kind);
        run.click((100., 15.));
        run
    }

    /// Row `at` of the button's menu: the gap to it is twice the list's inset.
    fn row(&self, at: usize) -> (f32, f32) {
        (100., 30. + 3. * self.inset + 32. * at as f32 + 16.)
    }

    /// Item `at` of the list beside row 1, past the menu's edge.
    fn beside(&self, at: usize) -> (f32, f32) {
        (270., self.row(1).1 + 32. * at as f32)
    }

    /// An action of a row at `y` in the list whose left edge is `left`: `back` from the last, which sits where a check does.
    fn act(&self, left: f32, y: f32, back: usize) -> (f32, f32) {
        let gap = 2.5 * self.inset;
        (left + 180. - self.inset - gap - CHECK / 2. - back as f32 * (ACT + gap), y)
    }

    fn hover(&mut self, (x, y): (f32, f32)) {
        hover(&mut self.cx, self.window, x, y);
    }

    fn click(&mut self, (x, y): (f32, f32)) {
        click(&mut self.cx, self.window, x, y);
        draw(&mut self.cx, self.window);
    }

    fn press(&mut self, keys: &'static str) {
        press(&mut self.cx, self.window, keys);
    }

    fn picked(&self) -> Vec<&'static str> {
        self.log.picked.borrow().clone()
    }

    /// The items are made at each frame of an open menu, and only then.
    fn is_open(&mut self) -> bool {
        self.log.made.set(0);
        self.cx.update_window(self.window, |_, window, _| window.refresh()).unwrap();
        draw(&mut self.cx, self.window);
        self.log.made.get() > 0
    }
}

#[test]
fn a_press_opens_it_and_a_press_on_a_command_runs_that_commands_action_and_closes_it() {
    let mut run = Run::new(Kind::Plain);
    assert!(!run.is_open(), "closed, its items are not made");
    run.click((100., 15.));
    assert!(run.is_open());
    run.click(run.row(0));
    assert_eq!(run.picked(), ["A"]);
    assert!(!run.is_open());
    run.press("enter");
    assert!(run.is_open(), "the focus is back on the button");
    run.click((100., 15.));
    assert!(!run.is_open(), "a press on the button closes it");
}

#[test]
fn down_opens_it_on_its_first_command_and_the_keys_stay_in_it() {
    let mut run = Run::new(Kind::Plain);
    run.press("tab down");
    let before = run.log.keys.get();
    run.press("down down up up enter");
    assert_eq!(run.picked(), ["A"]);
    assert_eq!(run.log.keys.get(), before, "the page under it hears none of them");
}

#[test]
fn escape_tab_and_a_press_elsewhere_close_it() {
    let mut run = Run::opened(Kind::Plain);
    run.press("escape");
    assert!(!run.is_open());
    run.click((100., 15.));
    run.press("tab");
    assert!(!run.is_open());
    run.click((100., 15.));
    run.click((700., 250.));
    assert!(!run.is_open());
    assert!(run.picked().is_empty());
}

#[test]
fn a_disabled_one_does_not_open() {
    let mut run = Run::with(Kind::Plain, true, false, Motion::None);
    run.click((100., 15.));
    run.press("tab down");
    assert!(!run.is_open());
}

#[test]
fn a_command_pressed_again_as_the_menu_fades_out_runs_once() {
    let mut run = Run::with(Kind::Plain, false, false, Motion::Full);
    run.click((100., 15.));
    // Drawn whole, to have something to fade.
    run.cx.executor().advance_clock(Duration::from_secs(1));
    draw(&mut run.cx, run.window);
    let row = run.row(0);
    run.click(row);
    run.click(row);
    assert_eq!(run.picked(), ["A"]);
}

#[test]
fn a_command_pressed_twice_before_the_next_frame_runs_once() {
    let mut run = Run::opened(Kind::Plain);
    let (x, y) = run.row(0);
    let (button, position, modifiers) = (MouseButton::Left, point(px(x), px(y)), Default::default());
    // One update: a frame is drawn at its end, none between the presses.
    let presses = |_, window: &mut Window, cx: &mut App| {
        for _ in 0..2 {
            let down = MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false };
            window.dispatch_event(PlatformInput::MouseDown(down), cx);
            window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
        }
    };
    run.cx.update_window(run.window, presses).unwrap();
    assert_eq!(run.picked(), ["A"]);
}

#[test]
fn one_shown_from_the_start_has_the_focus_on_its_first_command() {
    let mut run = Run::with(Kind::Plain, false, true, Motion::None);
    run.press("enter");
    assert_eq!(run.picked(), ["A"]);
}

#[test]
fn hovering_a_branch_opens_its_list_and_a_press_in_it_picks() {
    let mut run = Run::opened(Kind::Plain);
    run.hover(run.row(1));
    run.hover((211., run.row(1).1));
    run.click(run.beside(2));
    assert_eq!(run.picked(), ["z"], "a press in the list beside is not one outside the menu");
    assert!(!run.is_open());
}

#[test]
fn another_row_under_the_pointer_takes_the_branch_away() {
    let mut run = Run::opened(Kind::Plain);
    run.hover(run.row(1));
    run.hover(run.row(0));
    run.click(run.beside(0));
    assert!(run.picked().is_empty() && !run.is_open(), "with its list gone, a press there is one outside the menu");
}

#[test]
fn a_branch_that_pours_out_picks_at_once_and_takes_no_press_on_its_way_back() {
    let opened = || {
        let mut run = Run::with(Kind::Plain, false, false, Motion::Full);
        run.click((100., 15.));
        run.hover(run.row(1));
        run.hover((211., run.row(1).1));
        run
    };
    let mut run = opened();
    run.click(run.beside(2));
    assert_eq!(run.picked(), ["z"]);
    let mut run = opened();
    run.hover(run.row(0));
    run.click(run.beside(2));
    assert!(run.picked().is_empty() && !run.is_open(), "a press where it was is one outside the menu");
}

#[test]
fn right_opens_the_branch_and_left_goes_back_to_its_row() {
    let mut run = Run::opened(Kind::Plain);
    run.press("down right down down down enter");
    assert_eq!(run.picked(), ["z"], "Down at its end stays in it");
    run.press("enter down right left down enter");
    assert_eq!(run.picked(), ["z", "C"], "the row after the branch's");
}

#[test]
fn left_goes_back_to_the_row_of_a_branch_the_pointer_opened() {
    let mut run = Run::opened(Kind::Checked);
    run.hover(run.row(1));
    run.click(run.beside(0));
    run.press("left down enter");
    assert_eq!(run.picked(), ["x", "C"]);
}

#[test]
fn a_long_branch_scrolls_and_the_keys_reach_its_end() {
    let mut run = Run::opened(Kind::Long);
    run.hover(run.row(1));
    run.click(run.beside(11));
    assert!(run.picked().is_empty() && !run.is_open(), "it ends before its last item");
    let mut run = Run::opened(Kind::Long);
    run.press("down right end enter");
    assert_eq!(run.picked(), ["z"]);
}

#[test]
fn the_next_branch_takes_the_list_over_where_it_stands_and_brings_it_to_its_own_row() {
    let after = |millis| {
        let mut run = Run::with(Kind::Two, false, false, Motion::Full);
        run.click((100., 15.));
        for at in [1, 2] {
            run.hover(run.row(at));
            run.cx.executor().advance_clock(Duration::from_millis(if at == 1 { 1000 } else { millis }));
            draw(&mut run.cx, run.window);
        }
        run.click(run.beside(0));
        (run.picked(), run.is_open())
    };
    assert_eq!(after(0), (vec!["c"], false), "its first item, where the other's was");
    assert_eq!(after(1000), (vec![], false), "by now it is a row lower: a press there is outside");
}

#[test]
fn the_pointer_taking_a_list_from_under_the_focus_leaves_it_on_a_row() {
    for motion in [Motion::None, Motion::Full] {
        let mut run = Run::with(Kind::Two, false, false, motion);
        run.click((100., 15.));
        run.press("down right");
        run.hover(run.row(2));
        run.press("enter enter");
        assert_eq!(run.picked(), ["c"], "{motion:?}: on the row of the branch that took over");
        run.click((100., 15.));
        run.press("down right");
        run.hover(run.row(0));
        run.press("up enter");
        assert_eq!(run.picked(), ["c", "A"], "{motion:?}: on the row it was opened from");
    }
}

#[test]
fn a_branch_that_is_another_item_by_now_is_closed() {
    let mut run = Run::opened(Kind::Two);
    run.hover(run.row(2));
    let page = run.window.downcast::<Page>().unwrap();
    page.update(&mut run.cx, |page, _, cx| (page.kind = Kind::Plain, cx.notify())).unwrap();
    draw(&mut run.cx, run.window);
    let (x, y) = run.beside(1);
    run.click((x, y));
    assert!(run.picked().is_empty() && !run.is_open(), "a press where its list was is outside");
}

#[test]
fn a_branch_replaced_under_the_focus_leaves_it_on_its_row() {
    let mut run = Run::opened(Kind::Two);
    run.press("down down right");
    let page = run.window.downcast::<Page>().unwrap();
    page.update(&mut run.cx, |page, _, cx| (page.kind = Kind::Plain, cx.notify())).unwrap();
    run.press("enter");
    assert_eq!(run.picked(), ["C"]);
}

#[test]
fn escape_closes_the_branch_first_and_the_menu_next() {
    let mut run = Run::opened(Kind::Plain);
    run.press("down right escape");
    assert!(run.is_open());
    run.press("escape");
    assert!(!run.is_open() && run.picked().is_empty());
}

#[test]
fn a_press_on_a_branchs_own_row_leaves_the_menu_open() {
    let mut run = Run::opened(Kind::Plain);
    run.click(run.row(1));
    assert!(run.is_open() && run.picked().is_empty());
}

#[test]
fn a_branchs_checkboxes_keep_the_menu_and_the_focus_for_the_next_pick() {
    let mut run = Run::opened(Kind::Checked);
    run.press("down right enter down enter");
    run.click(run.beside(2));
    assert_eq!(run.picked(), ["x", "y", "z"]);
    run.press("escape escape");
    assert!(!run.is_open());
}

#[test]
fn a_command_that_stays_keeps_the_menu_for_the_next_pick() {
    let mut run = Run::opened(Kind::Stays);
    run.press("end enter enter");
    assert_eq!(run.picked(), ["C", "C"]);
    assert!(run.is_open());
}

#[test]
fn a_branch_of_choices_opens_on_the_one_in_effect() {
    let mut run = Run::opened(Kind::Current);
    run.press("down right enter");
    assert_eq!(run.picked(), ["y"]);
    assert!(!run.is_open(), "a choice closes the menu");
}

#[test]
fn a_right_presss_menu_has_branches_too() {
    let mut run = Run::new(Kind::Plain);
    right_click(&mut run.cx, run.window, 300., 400.);
    draw(&mut run.cx, run.window);
    let row = 400. + run.inset + 32. + 16.;
    run.hover((350., row));
    run.hover((491., row));
    run.click((550., row));
    assert_eq!(run.picked(), ["x"]);
}

#[test]
fn an_items_action_runs_in_place_of_its_pick_and_closes_the_menu() {
    let mut run = Run::opened(Kind::Acts);
    let at = run.act(0., run.row(0).1, 0);
    run.hover(at);
    run.click(at);
    assert_eq!(run.picked(), ["a1"]);
    assert!(!run.is_open());
    run.press("enter");
    assert!(run.is_open(), "the focus is back on the button");
    run.click(run.row(0));
    assert_eq!(run.picked(), ["a1", "A"], "a press beside it picks the item");
}

#[test]
fn a_branchs_items_have_actions_for_the_pointer_and_for_tab() {
    let mut run = Run::opened(Kind::Acts);
    run.hover(run.row(1));
    let left = 180. + 1.5 * run.inset;
    let at = run.act(left, run.beside(0).1, 1);
    run.hover(run.beside(0));
    run.hover(at);
    run.click(at);
    assert_eq!(run.picked(), ["x1"]);
    assert!(!run.is_open());
    for (keys, picked) in [("tab enter", "x1"), ("tab tab enter", "x2"), ("tab shift-tab enter", "x")] {
        let mut run = Run::opened(Kind::Acts);
        run.press("down right");
        run.press(keys);
        assert_eq!(run.picked(), [picked], "{keys}");
        assert!(!run.is_open());
    }
}
