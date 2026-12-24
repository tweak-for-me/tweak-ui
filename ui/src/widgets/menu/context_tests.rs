//! A context menu in a headless window: it opens at the right press, its keys and presses pick, and it closes by Escape, a
//! press anywhere else, or a pick.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{AnyWindowHandle, Context, FocusHandle, IntoElement, MouseButton, Render, TestAppContext, Window, div, prelude::*, px};
use tweak_theme::{Knobs, Motion};

use super::{ContextMenu, Item};
use crate::testing::{app, click, draw, menu_row as row, press, right_click, set_knobs, window_of};
use crate::widgets::navigable;

type Picked = Rc<RefCell<Vec<usize>>>;

/// `items`, a pick of each noted by its place.
fn noted<const N: usize>(items: [Item; N], picked: &Picked) -> impl Iterator<Item = Item> + use<N> {
    let picked = picked.clone();
    items.into_iter().enumerate().map(move |(at, item)| {
        let picked = picked.clone();
        item.on_pick(move |_, _| picked.borrow_mut().push(at))
    })
}

/// An area of files from x = 100 to 600 over the window's height, a menu on it, and what it was asked and clicked.
struct Files {
    root: FocusHandle,
    picked: Rc<RefCell<Vec<usize>>>,
    clicks: Rc<Cell<usize>>,
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let area = div().id("files").absolute().left(px(100.)).top_0().w(px(500.)).h_full();
        let area = area.on_click(move |_, _, _| clicks.set(clicks.get() + 1));
        let items = [
            Item::new("Rename"),
            Item::new("Duplicate").icon("icons/copy.svg"),
            Item::new("Share").disabled(true),
            Item::new("Delete").danger().rule(),
        ];
        let items = noted(items, &self.picked);
        navigable(div().size_full()).track_focus(&self.root).child(ContextMenu::new("File", area, move |_| items))
    }
}

struct Run {
    cx: TestAppContext,
    window: AnyWindowHandle,
    picked: Rc<RefCell<Vec<usize>>>,
    clicks: Rc<Cell<usize>>,
    height: f32,
}

impl Run {
    fn new() -> Self {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
        let (picked, clicks) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(0)));
        let window = window_of(&mut cx, {
            let (picked, clicks) = (picked.clone(), clicks.clone());
            move |root| Files { root, picked, clicks }
        });
        draw(&mut cx, window);
        draw(&mut cx, window);
        let height = cx.update_window(window, |_, window, _| f32::from(window.viewport_size().height)).unwrap();
        Self { cx, window, picked, clicks, height }
    }

    fn right_click(&mut self, x: f32, y: f32) {
        right_click(&mut self.cx, self.window, x, y);
    }

    fn click(&mut self, x: f32, y: f32) {
        click(&mut self.cx, self.window, x, y);
    }

    fn press(&mut self, keys: &'static str) {
        press(&mut self.cx, self.window, keys);
    }

    fn picked(&self) -> Vec<usize> {
        self.picked.borrow().clone()
    }

    /// Whether the menu is open: Enter on it picks, and on the page does nothing.
    fn is_open(&mut self) -> bool {
        let before = self.picked().len();
        self.press("enter");
        let open = self.picked().len() > before;
        self.picked.borrow_mut().truncate(before);
        open
    }
}

#[test]
fn a_right_press_opens_it_at_the_point_and_a_press_on_a_command_picks_it_and_closes() {
    let mut run = Run::new();
    run.right_click(200., 150.);
    run.click(220., row(150., 1, false));
    assert_eq!(run.picked(), [1], "the icon belongs to the second command");
    assert!(!run.is_open());
    run.right_click(300., 250.);
    run.click(310., row(250., 3, true));
    assert_eq!(run.picked(), [1, 3], "a menu opened at another point is under that one, and a rule sets the last apart");
}

#[test]
fn the_first_command_has_the_focus_and_the_arrows_move_it() {
    let mut run = Run::new();
    run.right_click(200., 150.);
    run.press("enter");
    assert_eq!(run.picked(), [0]);
    run.right_click(200., 150.);
    run.press("down down enter");
    assert_eq!(run.picked(), [0], "the third is unavailable: the focus stops on it, and Enter does nothing");
    run.press("down enter");
    assert_eq!(run.picked(), [0, 3]);
}

#[test]
fn an_unavailable_command_takes_no_press_and_the_menu_stays_open() {
    let mut run = Run::new();
    run.right_click(200., 150.);
    run.click(210., row(150., 2, false));
    assert!(run.picked().is_empty());
    assert!(run.is_open());
}

#[test]
fn escape_a_press_elsewhere_and_tab_close_it() {
    for (how, close) in [
        ("Escape", (|run| run.press("escape")) as fn(&mut Run)),
        ("a press outside the area", |run| run.click(700., 300.)),
        ("Tab", |run| run.press("tab")),
    ] {
        let mut run = Run::new();
        run.right_click(200., 150.);
        close(&mut run);
        // A press on where its first command was picks it if it is still there.
        run.click(210., row(150., 0, false));
        assert!(run.picked().is_empty(), "{how} closes it");
    }
}

#[test]
fn a_press_on_the_area_beside_it_closes_it_and_goes_no_further() {
    let mut run = Run::new();
    run.right_click(200., 150.);
    run.click(500., 400.);
    assert!(!run.is_open());
    assert_eq!(run.clicks.get(), 0, "the press only closed it");
    run.click(500., 400.);
    assert_eq!(run.clicks.get(), 1, "and with it closed the area gets it");
}

/// The same menu with its openness in the caller's cell, and what it was told; the cell `follows` what it is told.
struct Kept {
    root: FocusHandle,
    open: Rc<Cell<bool>>,
    told: Rc<RefCell<Vec<bool>>>,
    picked: Rc<RefCell<Vec<usize>>>,
    follows: bool,
}

impl Render for Kept {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (open, told, follows) = (self.open.clone(), self.told.clone(), self.follows);
        let area = div().id("files").absolute().left(px(100.)).top(px(0.)).w(px(500.)).h_full();
        // A press would move the focus to the root, hiding where the menu put it.
        let area = area.when(!follows, |area| area.on_mouse_down(MouseButton::Right, |_, window, _| window.prevent_default()));
        let items = noted([Item::new("Rename"), Item::new("Delete")], &self.picked);
        let menu = ContextMenu::new("File", area, move |_| items);
        let kept = self.open.get();
        navigable(div().size_full()).track_focus(&self.root).child(menu.open(kept, move |now, _, _| {
            if follows {
                open.set(now);
            }
            told.borrow_mut().push(now);
        }))
    }
}

#[test]
fn a_menu_the_caller_keeps_says_each_open_and_close_and_the_caller_can_close_it() {
    let mut cx = app();
    cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
    let (open, told, picked) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())), Rc::new(RefCell::new(Vec::new())));
    let window = window_of(&mut cx, {
        let (open, told, picked) = (open.clone(), told.clone(), picked.clone());
        move |root| Kept { root, open, told, picked, follows: true }
    });
    draw(&mut cx, window);
    right_click(&mut cx, window, 200., 150.);
    draw(&mut cx, window);
    assert_eq!((open.get(), told.borrow().clone()), (true, vec![true]), "a right press opens it");
    press(&mut cx, window, "escape");
    draw(&mut cx, window);
    assert_eq!((open.get(), told.borrow().clone()), (false, vec![true, false]), "Escape closes it, and says so");

    right_click(&mut cx, window, 200., 150.);
    draw(&mut cx, window);
    open.set(false);
    cx.update_window(window, |_, window, _| window.refresh()).unwrap();
    draw(&mut cx, window);
    click(&mut cx, window, 210., row(150., 0, false));
    assert!(picked.borrow().is_empty(), "closed by the caller, it is gone");
}

#[test]
fn a_right_press_the_caller_keeps_closed_leaves_the_focus_where_it_was() {
    let mut cx = app();
    cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
    let (open, told) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())));
    let root: Rc<RefCell<Option<FocusHandle>>> = Rc::default();
    let window = window_of(&mut cx, {
        let (open, told, root) = (open.clone(), told.clone(), root.clone());
        move |handle| {
            *root.borrow_mut() = Some(handle.clone());
            Kept { root: handle, open, told, picked: Rc::default(), follows: false }
        }
    });
    draw(&mut cx, window);
    right_click(&mut cx, window, 200., 150.);
    assert_eq!((open.get(), told.borrow().clone()), (false, vec![true]), "asked, and declined");
    let focused = cx.update_window(window, |_, window, _| root.borrow().as_ref().is_some_and(|root| root.is_focused(window))).unwrap();
    assert!(focused);
}

#[test]
fn near_the_windows_bottom_it_opens_above_the_point() {
    let mut run = Run::new();
    let at = run.height - 20.;
    run.right_click(200., at);
    // The last command is 4 px of padding up from the point, 30 px tall; shifted into the window, as it would be below the
    // point, it would stand 8 px of margin from the bottom, and the press here would be on the unavailable one.
    run.click(210., at - 28.);
    assert_eq!(run.picked(), [3]);
}

/// An area with a menu, in another with one.
struct Nested {
    root: FocusHandle,
    picked: Rc<RefCell<Vec<usize>>>,
}

impl Render for Nested {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut items = noted([Item::new("Outer"), Item::new("Inner")], &self.picked);
        let (outer, inner) = (items.next(), items.next());
        let inner = ContextMenu::new("Inner", div().id("inner").w(px(100.)).h(px(100.)), move |_| inner);
        let outer = ContextMenu::new("Outer", div().id("outer").size_full().child(inner), move |_| outer);
        navigable(div().size_full()).track_focus(&self.root).child(outer)
    }
}

#[test]
fn of_areas_one_in_another_the_innermost_opens() {
    let mut cx = app();
    cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
    let picked = Rc::new(RefCell::new(Vec::new()));
    let window = window_of(&mut cx, {
        let picked = picked.clone();
        move |root| Nested { root, picked }
    });
    draw(&mut cx, window);
    for (x, menus) in [(50., vec![1]), (300., vec![1, 0])] {
        right_click(&mut cx, window, x, 50.);
        draw(&mut cx, window);
        press(&mut cx, window, "enter");
        draw(&mut cx, window);
        assert_eq!(*picked.borrow(), menus);
        press(&mut cx, window, "escape");
        draw(&mut cx, window);
    }
}
