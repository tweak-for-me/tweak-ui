//! Popups on their way back, in a headless window.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, FocusHandle, IntoElement, Pixels, Render, ScrollHandle, SharedString,
    TestAppContext, Window, base::ElementExt as _, canvas, div, prelude::*, px,
};
use tweak_theme::{Choices, Knobs, Motion, Popup};

use super::*;
use crate::{
    testing::{app, click, draw, press, set_knobs, window_of},
    widgets::{Dropdown, Item, MeasuredRows, Menu, MenuEvent, Row, navigable, popover, rows},
};

#[derive(Clone, Default)]
struct Seen {
    /// The list, if it was drawn.
    list: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// The options whose details were asked for.
    asked: Rc<RefCell<Vec<usize>>>,
    picked: Rc<Cell<usize>>,
    under: Rc<Cell<usize>>,
}

/// A dropdown, in a popover or not, over a page that takes presses. Its owner gives the options only while it is open.
struct Page {
    /// The popover, if it is in one, and the dropdown.
    open: [bool; 2],
    nested: bool,
    names: Rc<[SharedString]>,
    page: FocusHandle,
    seen: Seen,
}

impl Page {
    fn dropdown(&self, cx: &Context<Self>) -> impl FnOnce() -> Dropdown + use<> {
        let (view, seen) = (cx.weak_entity(), self.seen.clone());
        let on = move |event, _: &mut Window, cx: &mut App| match event {
            MenuEvent::Open(open) => _ = view.update(cx, |page, cx| (page.open[1] = open, cx.notify())),
            MenuEvent::Pick(_) => seen.picked.set(seen.picked.get() + 1),
        };
        let face = |_| div().id("pick").w(px(200.)).h(px(30.));
        let (list, asked, open) = (self.seen.list.clone(), self.seen.asked.clone(), self.open[1]);
        let names = if open { self.names.clone() } else { Rc::default() };
        move || {
            let dropdown = Dropdown::windowed(face, "Names", names, open.then_some(30), px(200.), on).open(open);
            dropdown.list_style(move |it| it.on_prepaint(move |bounds, _, _| list.set(Some(bounds)))).details(move |at, _| {
                asked.borrow_mut().push(at);
                ("".into(), Vec::new())
            })
        }
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.seen.asked.borrow_mut().clear();
        self.seen.list.set(None);
        let under = self.seen.under.clone();
        let page = div().id("page").absolute().top(px(40.)).size(px(600.)).track_focus(&self.page);
        let dropdown = self.dropdown(cx);
        let view = cx.weak_entity();
        let asks = move |open, _: &mut Window, cx: &mut App| _ = view.update(cx, |page, cx| (page.open[0] = open, cx.notify()));
        let popup = match self.nested {
            true => popover("Over", div().id("over").w(px(200.)).h(px(30.)), move |_, _, _| dropdown())
                .open(self.open[0])
                .on_open_change(asks)
                .into_any_element(),
            false => dropdown().into_any_element(),
        };
        navigable(div().size_full()).child(popup).child(page.on_click(move |_, _, _| under.set(under.get() + 1)))
    }
}

struct Run {
    cx: TestAppContext,
    window: AnyWindowHandle,
    seen: Seen,
    page: FocusHandle,
}

impl Run {
    fn new(nested: bool, open: [bool; 2], popup: Popup) -> Self {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { popup, ..Knobs::default() }));
        let page = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let (seen, focus) = (Seen::default(), page.clone());
        let view = seen.clone();
        let names = (0..60).map(|at| format!("Name {at}").into()).collect();
        let window = window_of(&mut cx, move |_| Page { open, nested, names, page: focus, seen: view });
        let mut run = Self { cx, window, seen, page };
        for _ in 0..4 {
            run.wait(500);
        }
        run
    }

    fn wait(&mut self, millis: u64) {
        self.cx.executor().advance_clock(Duration::from_millis(millis));
        draw(&mut self.cx, self.window);
    }

    fn open_popover(&self) -> bool {
        self.window.downcast::<Page>().unwrap().read_with(&self.cx, |page, _| page.open[0]).unwrap()
    }

    fn set(&mut self, open: [bool; 2]) {
        let view = self.window.downcast::<Page>().unwrap();
        view.update(&mut self.cx, |page, _, cx| {
            page.open = open;
            cx.notify();
        })
        .unwrap();
        self.wait(30);
    }
}

#[test]
fn a_list_goes_back_as_it_was_and_leaves_the_page_to_the_pointer_and_to_tab() {
    for &popup in Popup::ALL {
        let mut run = Run::new(false, [false, false], popup);
        click(&mut run.cx, run.window, 50., 15.);
        run.wait(1000);
        let list = run.seen.list.get().unwrap();
        assert!(run.seen.asked.borrow().contains(&30) && list.size.height > px(200.), "{list:?}");
        press(&mut run.cx, run.window, "escape");
        run.wait(30);
        assert_eq!(run.seen.list.get(), Some(list), "{popup:?}: its size and its scroll");
        assert!(run.seen.asked.borrow().is_empty(), "its owner is asked for nothing more");
        click(&mut run.cx, run.window, 50., 150.);
        assert_eq!((run.seen.picked.get(), run.seen.under.get()), (0, 1), "a press goes through it");
        run.wait(1000);
        assert_eq!(run.seen.list.get(), None, "and it is gone");
    }
    let mut run = Run::new(false, [false, false], Popup::Pour);
    click(&mut run.cx, run.window, 50., 15.);
    run.wait(1000);
    press(&mut run.cx, run.window, "escape tab");
    assert!(run.seen.list.get().is_some(), "still on its way");
    let page = run.page.clone();
    assert!(run.cx.update_window(run.window, |_, window, _| page.is_focused(window)).unwrap());
}

#[test]
fn a_popup_whose_owner_drops_its_content_goes_back_with_it() {
    /// Whether it is open; its way, and how often its content was painted.
    struct Dropped(bool, Option<Entrance>, Rc<Cell<usize>>);
    impl Render for Dropped {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let entrance = Entrance::of("way", self.0, window, cx);
            self.1 = Some(entrance);
            let painted = self.2.clone();
            let content = canvas(|_, _, _| (), move |_, _, _, _| painted.set(painted.get() + 1)).size(px(80.));
            let popup = div().children(self.0.then_some(content));
            div().children(entrance.shows().then(|| entrance.beside(Bounds::default(), Side::Bottom, Align::Start, px(4.), popup)))
        }
    }
    for &popup in Popup::ALL {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { popup, ..Knobs::default() }));
        let painted = Rc::new(Cell::new(0));
        let count = painted.clone();
        let window = window_of(&mut cx, |_| Dropped(true, None, count));
        let view = window.downcast::<Dropped>().unwrap();
        let mut at = |on, millis| {
            cx.executor().advance_clock(Duration::from_millis(millis));
            view.update(&mut cx, |view, _, cx| (view.0 = on, cx.notify())).unwrap();
            draw(&mut cx, window);
            let id = view.read_with(&cx, |view, _| view.1.unwrap().id).unwrap();
            cx.update_window(window, |_, window, _| window.picture(id).map(|picture| picture.bounds().size)).unwrap()
        };
        at(true, 0);
        let whole = Some(gpui_kit::size(px(80.), px(80.)));
        assert_eq!(at(true, 1000), whole);
        let before = painted.get();
        assert!([0, 30, 30].into_iter().all(|millis| at(false, millis) == whole), "{popup:?}: as large as it was");
        assert_eq!(painted.get(), before, "and only its picture");
        assert!(at(true, 0) == whole && painted.get() > before, "open again, it is itself");
        at(false, 0);
        assert_eq!(at(false, 1000), None);
    }
}

#[test]
fn a_list_going_back_with_the_focus_still_in_it_hears_no_key() {
    let mut run = Run::new(false, [false, false], Popup::Pour);
    click(&mut run.cx, run.window, 50., 15.);
    run.wait(1000);
    press(&mut run.cx, run.window, "down");
    run.set([false, false]);
    assert!(run.seen.list.get().is_some());
    press(&mut run.cx, run.window, "enter");
    assert_eq!(run.seen.picked.get(), 0);
    run.set([false, true]);
    run.wait(1000);
    press(&mut run.cx, run.window, "enter");
    assert_eq!(run.seen.picked.get(), 1, "open again, it does");
}

#[test]
fn a_popup_made_in_one_that_closes_goes_back_with_it() {
    let mut run = Run::new(true, [true, true], Popup::Pour);
    // The list lies under the popover's trigger and the dropdown's own.
    click(&mut run.cx, run.window, 100., 240.);
    assert_eq!(run.seen.picked.get(), 1);
    run.set([false, true]);
    assert!(run.seen.list.get().is_some(), "on its way back");
    click(&mut run.cx, run.window, 100., 240.);
    assert_eq!(run.seen.picked.get(), 1);
}

#[test]
fn a_press_through_a_list_going_back_is_outside_the_popover_it_was_in() {
    let mut run = Run::new(true, [true, true], Popup::Pour);
    run.set([true, false]);
    assert!(run.seen.list.get().is_some() && run.open_popover());
    click(&mut run.cx, run.window, 100., 240.);
    assert!(!run.open_popover());
}

#[test]
fn a_menu_its_owner_closed_asks_to_close_no_more() {
    struct Owner(bool, Rc<Cell<usize>>);
    impl Render for Owner {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let asked = self.1.clone();
            let menu = Menu::new("Menu", |_, _| div().id("menu").w(px(200.)).h(px(30.)), |_: &App| [Item::new("A")]);
            navigable(div().size_full()).child(menu.open(self.0, move |_, _, _| asked.set(asked.get() + 1)))
        }
    }
    let (mut cx, asked) = (app(), Rc::new(Cell::new(0)));
    let seen = asked.clone();
    let window = window_of(&mut cx, |_| Owner(true, seen));
    for open in [true, true, true, false] {
        let view = window.downcast::<Owner>().unwrap();
        view.update(&mut cx, |owner, _, cx| (owner.0 = open, cx.notify())).unwrap();
        cx.executor().advance_clock(Duration::from_millis(30));
        draw(&mut cx, window);
    }
    click(&mut cx, window, 400., 400.);
    assert_eq!(asked.get(), 0);
    let view = window.downcast::<Owner>().unwrap();
    view.update(&mut cx, |owner, _, cx| (owner.0 = true, cx.notify())).unwrap();
    draw(&mut cx, window);
    click(&mut cx, window, 400., 400.);
    assert_eq!(asked.get(), 1, "open, it does");
}

#[test]
fn a_way_turned_around_goes_on_from_where_it_is() {
    struct Way(bool, f32);
    impl Render for Way {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.1 = Entrance::of("way", self.0, window, cx).progress;
            div()
        }
    }
    for &popup in Popup::ALL {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { popup, ..Knobs::default() }));
        let window = window_of(&mut cx, |_| Way(true, 1.));
        let mut at = |on, millis| {
            cx.executor().advance_clock(Duration::from_millis(millis));
            let view = window.downcast::<Way>().unwrap();
            view.update(&mut cx, |way, _, cx| (way.0 = on, cx.notify())).unwrap();
            draw(&mut cx, window);
            view.read_with(&cx, |way, _| way.1).unwrap()
        };
        assert!(at(true, 0) < 0.1, "{popup:?}: one drawn open comes in too");
        assert_eq!(at(true, 1000), 1.);
        at(false, 0);
        let back = at(false, 50);
        assert!(back > 0. && back < 1. && (at(true, 0) - back).abs() < 0.001, "{popup:?}: {back}");
    }
}

#[test]
fn an_open_popup_keeps_the_effect_it_came_by() {
    struct Shown(f32);
    impl Render for Shown {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0 = Entrance::of("way", true, window, cx).progress;
            div()
        }
    }
    let mut cx = app();
    let window = window_of(&mut cx, |_| Shown(1.));
    draw(&mut cx, window);
    cx.executor().advance_clock(Duration::from_secs(1));
    draw(&mut cx, window);
    for &popup in Popup::ALL {
        cx.update(|cx| set_knobs(cx, Knobs { popup, ..Knobs::default() }));
        draw(&mut cx, window);
        assert_eq!(window.downcast::<Shown>().unwrap().read_with(&cx, |shown, _| shown.0).unwrap(), 1., "{popup:?}");
    }
}

#[test]
fn one_that_poured_out_goes_at_once_when_motion_is_off_by_then() {
    let mut run = Run::new(false, [false, true], Popup::Pour);
    run.cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
    run.wait(0);
    assert!(run.seen.list.get().is_some());
    run.set([false, false]);
    assert_eq!(run.seen.list.get(), None);
}

/// The effect a window draws with `popup` in the theme.
fn drawn(popup: Popup, motion: Motion) -> Popup {
    struct Draws(Option<Popup>);
    impl Render for Draws {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0 = Some(effect(window, cx));
            div()
        }
    }
    let mut cx = app();
    cx.update(|cx| set_knobs(cx, Knobs { popup, motion, ..Knobs::default() }));
    let window = window_of(&mut cx, |_| Draws(None));
    draw(&mut cx, window);
    window.downcast::<Draws>().unwrap().read_with(&cx, |view, _| view.0).unwrap().unwrap()
}

#[test]
fn the_theme_names_the_effect_and_the_motion_level_bounds_it() {
    for &popup in Popup::ALL {
        assert_eq!(drawn(popup, Motion::Full), popup);
        assert_eq!([Motion::Reduced, Motion::None].map(|level| drawn(popup, level)), [Popup::Fade; 2]);
    }
}

/// A dropdown in a row kept as it was drawn.
struct Kept {
    scroll: ScrollHandle,
    open: Entity<bool>,
    list: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Render for Kept {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (open, list) = (self.open.clone(), self.list.clone());
        let run =
            MeasuredRows { scroll: self.scroll.clone(), count: 1, revision: 0, estimate: px(40.), tabs: Rc::from([0]), retain: vec![] };
        let line = move |_, _: &mut Window, _: &mut App| {
            let (open, list) = (open.clone(), list.clone());
            Row::memo(0, move |_, cx| {
                list.set(None);
                let (is_open, names) = (*open.read(cx), (0..4).map(|at| format!("Name {at}").into()).collect());
                let on = move |event, _: &mut Window, cx: &mut App| {
                    if let MenuEvent::Open(to) = event {
                        open.update(cx, |open, cx| (*open, _) = (to, cx.notify()));
                    }
                };
                let dropdown = Dropdown::windowed(|_| div().id("pick").w(px(200.)).h(px(40.)), "Names", names, None, px(200.), on);
                dropdown.open(is_open).list_style(move |it| it.on_prepaint(move |bounds, _, _| list.set(Some(bounds)))).into()
            })
        };
        let content = rows().flush().flex_none().measured("rows", run, |i, _| i.into(), line);
        navigable(div().size_full()).child(div().id("page").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(content))
    }
}

#[test]
fn a_popup_in_a_row_kept_as_drawn_comes_and_goes_by_the_rows_frames_alone() {
    let mut cx = app();
    let (list, open) = (Rc::new(Cell::new(None)), cx.new(|_| false));
    let kept = Kept { scroll: ScrollHandle::new(), open: open.clone(), list: list.clone() };
    let window = window_of(&mut cx, |_| kept);
    let frames = |cx: &mut TestAppContext, millis: u64| {
        for _ in 0..millis / 10 {
            cx.executor().advance_clock(Duration::from_millis(10));
            cx.update_window(window, |_, window, cx| window.simulate_next_frame(cx)).unwrap();
            draw(cx, window);
        }
    };
    draw(&mut cx, window);
    frames(&mut cx, 50);
    open.update(&mut cx, |open, cx| (*open, _) = (true, cx.notify()));
    frames(&mut cx, 1000);
    assert!(list.get().is_some(), "open");
    open.update(&mut cx, |open, cx| (*open, _) = (false, cx.notify()));
    frames(&mut cx, 100);
    assert!(list.get().is_some(), "on its way back");
    frames(&mut cx, 1000);
    assert_eq!(list.get(), None, "gone");
}
