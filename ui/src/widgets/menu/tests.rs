//! Lists in a headless window: a field that drives one, a long one, and the handles a select or a list came with.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{
    AnyWindowHandle, Bounds, Context, FocusHandle, IntoElement, Pixels, Render, TestAppContext, Window, base::ElementExt as _,
    component::input::InputState, div, prelude::*, px,
};

use super::{Dropdown, ListBox, MenuEvent, drives, list_option, long_list};
use crate::testing::{app, click, press};
use crate::{
    Text,
    widgets::{input, navigable},
};

/// A text field over a list of three rows, the field driving them: where the active row was moved to, and the field.
struct Search {
    root: FocusHandle,
    state: gpui_kit::Entity<InputState>,
    active: Rc<Cell<usize>>,
    len: usize,
    rows: Rc<Cell<gpui_kit::Bounds<gpui_kit::Pixels>>>,
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (active, this) = (self.active.clone(), cx.weak_entity());
        let field = drives(div().child(input(&self.state, Text::Body, cx)), self.len, self.active.get(), None, move |to, _, cx| {
            active.set(to);
            this.update(cx, |_, cx| cx.notify()).ok();
        });
        let rows = (0..self.len).map(|at| list_option(("row", at), "Row", at == self.active.get(), cx).h(px(30.)));
        let seen = self.rows.clone();
        let list = div().id("rows").flex().flex_col().on_prepaint(move |bounds, _, _| seen.set(bounds));
        navigable(div().size_full())
            .track_focus(&self.root)
            .child(field)
            .child(ListBox::new(list, "Rows", Some(self.active.get())).driven().rows(rows))
    }
}

/// The row active after `keys` in a field with `text` over `len` rows, and the field's text.
fn searched(keys: &'static str, len: usize, text: &'static str) -> (usize, String) {
    let mut cx = app();
    let active = Rc::new(Cell::new(0));
    let window = cx.add_window({
        let active = active.clone();
        move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let state = cx.new(|cx| InputState::new(window, cx).default_value(text));
            Search { root, state, active, len, rows: Default::default() }
        }
    });
    press(&mut cx, window.into(), "tab");
    press(&mut cx, window.into(), keys);
    let typed = window.read_with(&cx, |view, cx| view.state.read(cx).value().to_string()).unwrap();
    (active.get(), typed)
}

#[test]
fn the_arrows_in_a_field_move_the_active_row_of_its_list_and_wrap_with_the_focus_staying_in_the_field() {
    assert_eq!(searched("down down", 3, "ab").0, 2);
    assert_eq!(searched("down down down", 3, "ab").0, 0, "past the last it comes round");
    assert_eq!(searched("up", 3, "ab").0, 2, "and before the first it goes to the last");
    assert_eq!(searched("down", 0, "ab").0, 0, "an empty list has none to move to");
    assert_eq!(searched("down up", 3, "ab").1, "ab", "the field keeps its text, and the focus");
}

#[test]
fn a_press_on_a_row_of_a_driven_list_leaves_the_focus_in_the_field() {
    use gpui_kit::{Focusable as _, component::input::InputState};
    let mut cx = app();
    let window = cx.add_window(|window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        let state = cx.new(|cx| InputState::new(window, cx).default_value("ab"));
        Search { root, state, active: Rc::new(Cell::new(0)), len: 3, rows: Default::default() }
    });
    press(&mut cx, window.into(), "tab");
    let rows = window.read_with(&cx, |view, _| view.rows.get()).unwrap();
    assert!(rows.size.height > px(0.), "the rows are laid out");
    click(&mut cx, window.into(), f32::from(rows.origin.x) + 20., f32::from(rows.origin.y) + 45.);
    let in_field = window.update(&mut cx, |view, window, cx| view.state.focus_handle(cx).is_focused(window)).unwrap();
    assert!(in_field, "the focus stays in the field");
}

/// A 150 px list of 200 rows of 30 px: the most rows its builder made in a frame, and the highest it was asked for.
struct Long {
    root: FocusHandle,
    scroll: gpui_kit::UniformListScrollHandle,
    picked: Rc<RefCell<Vec<usize>>>,
    made: Rc<Cell<(usize, usize)>>,
    current: Option<usize>,
}

impl Render for Long {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (picked, made) = (self.picked.clone(), self.made.clone());
        let rows = move |range: std::ops::Range<usize>, _: &mut Window, cx: &mut gpui_kit::App| {
            made.set((made.get().0.max(range.len()), made.get().1.max(range.end)));
            range.map(|at| list_option(("row", at), "Row", false, cx).h(px(30.))).collect()
        };
        let list = long_list(div().id("long").h(px(150.)), "Long", 200, self.current, &self.scroll, rows)
            .on_pick(move |at, _, _| picked.borrow_mut().push(at));
        navigable(div().size_full()).track_focus(&self.root).child(list)
    }
}

#[test]
fn a_long_list_makes_only_the_rows_in_view_and_its_keys_move_an_active_row_into_view() {
    let mut cx = app();
    let (picked, made) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new((0, 0))));
    let window = cx.add_window({
        let (picked, made) = (picked.clone(), made.clone());
        move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            Long { root, scroll: gpui_kit::UniformListScrollHandle::new(), picked, made, current: None }
        }
    });
    press(&mut cx, window.into(), "tab");
    assert!(made.get().0 <= 12, "of 200 rows it made {} in a frame", made.get().0);
    press(&mut cx, window.into(), "down down enter");
    assert_eq!(*picked.borrow(), [2], "Down moves the active row, Enter picks it");
    press(&mut cx, window.into(), "end");
    press(&mut cx, window.into(), "enter");
    assert_eq!(*picked.borrow(), [2, 199], "End goes to the last row, which the list scrolled to");
    assert!(made.get().1 >= 199, "and made it: {:?}", made.get());
    press(&mut cx, window.into(), "down enter");
    assert_eq!(*picked.borrow(), [2, 199, 199], "Down at the last stays on it");
    press(&mut cx, window.into(), "home up space");
    assert_eq!(*picked.borrow(), [2, 199, 199, 0], "Home goes to the first, Up stays on it, Space picks");
}

/// A select and a long list, each on a focus handle of the caller's.
struct Mine {
    far: bool,
    root: FocusHandle,
    select: FocusHandle,
    list: FocusHandle,
    scroll: gpui_kit::UniformListScrollHandle,
    open: Rc<Cell<bool>>,
    shown: Rc<Cell<Bounds<Pixels>>>,
}

impl Render for Mine {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open, this, shown) = (self.open.clone(), cx.weak_entity(), self.shown.clone());
        let select = Dropdown::new(
            |label| div().id("select").h(px(30.)).child(label),
            "Pick",
            (0..20).map(|at| at.to_string()),
            0,
            move |event, _, cx| {
                open.set(matches!(event, MenuEvent::Open(true)));
                this.update(cx, |_, cx| cx.notify()).ok();
            },
        )
        .open(self.open.get())
        .track_focus(&self.select)
        .list_style(move |list| list.max_h(px(500.)).on_prepaint(move |bounds, _, _| shown.set(bounds)));
        let rows = |range: std::ops::Range<usize>, _: &mut Window, cx: &mut gpui_kit::App| {
            range.map(|at| list_option(("row", at), "Row", false, cx).h(px(20.))).collect()
        };
        let list = long_list(div().id("long").h(px(60.)), "Long", 5, None, &self.scroll, rows).track_focus(&self.list);
        let select = if self.far { crate::far(|| select).into_any_element() } else { select.into_any_element() };
        navigable(div().size_full()).track_focus(&self.root).child(select).child(list)
    }
}

#[test]
fn a_select_and_a_long_list_keep_the_focus_handle_their_caller_gave_and_a_select_list_takes_its_caller_style() {
    let mut cx = app();
    let (open, shown) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(Bounds::default())));
    let (select, list) = cx.update(|cx| (cx.focus_handle().tab_stop(true), cx.focus_handle().tab_stop(true)));
    let window: AnyWindowHandle = cx
        .add_window({
            let (open, shown, select, list) = (open.clone(), shown.clone(), select.clone(), list.clone());
            move |window, cx| {
                let root = cx.focus_handle();
                root.focus(window, cx);
                Mine { far: false, root, select, list, scroll: Default::default(), open, shown }
            }
        })
        .into();
    let focused =
        |cx: &mut TestAppContext, handle: &FocusHandle| cx.update_window(window, |_, window, _| handle.is_focused(window)).unwrap();
    press(&mut cx, window, "tab");
    assert!(focused(&mut cx, &select), "Tab reaches the caller's handle, not one of the kit's");
    press(&mut cx, window, "down");
    assert!(open.get());
    assert!(shown.get().top() >= px(36.), "the list leaves space below the 30 px trigger");
    let height = shown.get().size.height;
    assert!(height > px(300.) && height <= px(500.), "the caller's maximum height wins over the default: {height:?}");
    press(&mut cx, window, "escape");
    assert!(!open.get() && focused(&mut cx, &select), "Escape gives the focus back to the caller's handle");
    press(&mut cx, window, "tab");
    assert!(focused(&mut cx, &list), "the long list's focus is the caller's handle");
}

#[test]
fn a_far_select_leaves_arrows_free_until_enter_opens_it() {
    let mut cx = app();
    let open = Rc::new(Cell::new(false));
    let window = cx.add_window({
        let open = open.clone();
        move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let select = cx.focus_handle().tab_stop(true);
            Mine { far: true, root, select, list: cx.focus_handle(), scroll: Default::default(), open, shown: Default::default() }
        }
    });
    press(&mut cx, window.into(), "tab down up");
    assert!(!open.get());
    press(&mut cx, window.into(), "enter");
    assert!(open.get());
    press(&mut cx, window.into(), "down enter");
    assert!(!open.get());
}

#[test]
fn a_long_list_opens_on_its_current_row_and_a_press_on_a_row_picks_it() {
    let mut cx = app();
    let (picked, made) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new((0, 0))));
    let window = cx.add_window({
        let (picked, made) = (picked.clone(), made.clone());
        move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            Long { root, scroll: gpui_kit::UniformListScrollHandle::new(), picked, made, current: Some(150) }
        }
    });
    press(&mut cx, window.into(), "tab");
    assert!(made.get().1 > 150, "the current row is in view: {:?}", made.get());
    press(&mut cx, window.into(), "enter");
    assert_eq!(*picked.borrow(), [150], "and it is the active one");
    for y in [10., 40., 70., 100.] {
        click(&mut cx, window.into(), 20., y);
    }
    assert_eq!(*picked.borrow(), [150, 146, 147, 148, 149], "a press on a row picks it as Enter does, across its width");
}

/// A select whose trigger came with a handle, a select and a long list their caller took out of the tab order, and a stop
/// after them.
struct Taken {
    root: FocusHandle,
    mine: FocusHandle,
    after: FocusHandle,
    scroll: gpui_kit::UniformListScrollHandle,
}

impl Render for Taken {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (mine, none) = (self.mine.clone(), |_: MenuEvent, _: &mut Window, _: &mut gpui_kit::App| {});
        let own = Dropdown::new(move |label| div().id("own").h(px(30.)).track_focus(&mine).child(label), "Own", ["a", "b"], 0, none);
        let off = Dropdown::new(|label| div().id("off").h(px(30.)).tab_index(0).child(label), "Off", ["a"], 0, none).disabled(true);
        let skipped = Dropdown::new(|label| div().id("skipped").h(px(30.)).child(label), "Skipped", ["a", "b"], 0, none).tab_stop(false);
        let rows = |range: std::ops::Range<usize>, _: &mut Window, cx: &mut gpui_kit::App| {
            range.map(|at| list_option(("row", at), "Row", false, cx).h(px(20.))).collect()
        };
        let list = long_list(div().id("skipped-list").h(px(60.)), "Long", 5, None, &self.scroll, rows).tab_stop(false);
        navigable(div().size_full())
            .track_focus(&self.root)
            .child(own)
            .child(off)
            .child(skipped)
            .child(list)
            .child(div().id("after").h(px(30.)).track_focus(&self.after))
    }
}

#[test]
fn a_select_keeps_the_handle_its_trigger_came_with_and_a_select_or_list_the_caller_took_out_of_the_order_is_skipped() {
    let mut cx = app();
    let (mine, after) = cx.update(|cx| (cx.focus_handle().tab_stop(true), cx.focus_handle().tab_stop(true)));
    let window: AnyWindowHandle = cx
        .add_window({
            let (mine, after) = (mine.clone(), after.clone());
            move |window, cx| {
                let root = cx.focus_handle();
                root.focus(window, cx);
                Taken { root, mine, after, scroll: Default::default() }
            }
        })
        .into();
    let focused =
        |cx: &mut TestAppContext, handle: &FocusHandle| cx.update_window(window, |_, window, _| handle.is_focused(window)).unwrap();
    press(&mut cx, window, "tab");
    assert!(focused(&mut cx, &mine), "the trigger's own handle is the stop");
    press(&mut cx, window, "tab");
    assert!(focused(&mut cx, &after), "a disabled select, a select and a list taken out of the order are passed");
}
