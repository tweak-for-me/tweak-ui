use std::{cell::Cell, rc::Rc};

use gpui_kit::{IntoElement, base::ElementExt, div, prelude::*, px};

use super::*;
use crate::{
    Role,
    testing::{click, press, sample},
    widgets::{Press, Size, Variant, button},
};

#[test]
fn a_fixed_column_lines_up_after_a_flexible_one_and_only_the_sorted_head_reverses() {
    let (head, row, picked) = (Rc::new(Cell::default()), Rc::new(Cell::default()), Rc::new(Cell::default()));
    let (a, b, result) = (head.clone(), row.clone(), picked.clone());
    let (mut cx, win, _) = sample(500., move |_, cx| {
        let grid = ColumnGrid::new(&[0., 90., 28.]);
        let (a, b, result) = (a.clone(), b.clone(), result.clone());
        let header = columns("h", grid, ["Name", "File", ""])
            .sort(0, Direction::Ascending)
            .on_sort(move |at, dir, _, _| result.set(Some((at, dir))))
            .cell(2, div().w_full().on_prepaint(move |bounds, _, _| a.set(bounds.left())));
        let body = grid.row([div(), div(), div().w_full().on_prepaint(move |bounds, _, _| b.set(bounds.left()))], cx);
        div().flex().flex_col().child(header).child(body).into_any_element()
    });
    assert_eq!(head.get(), px(468.));
    assert_eq!(head.get(), row.get());
    press(&mut cx, win, "tab enter");
    assert_eq!(picked.get(), Some((0, Direction::Descending)));
    click(&mut cx, win, 400., 15.);
    assert_eq!(picked.get(), Some((1, Direction::Ascending)));
}

#[test]
fn a_groups_trailing_action_does_not_fold_it() {
    let (folded, pressed) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(false)));
    let (a, b) = (folded.clone(), pressed.clone());
    let (mut cx, win, seen) = sample(380., move |_, cx| {
        let (a, b) = (a.clone(), b.clone());
        let action = button("add", "Add", Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(move |_, _, _| b.set(true));
        group_row("g", "Weekend", "0").on_toggle(move |next, _, _| a.set(next)).trailing(action).into_any_element()
    });
    assert_eq!(seen.get().size.height, px(36.));
    press(&mut cx, win, "tab tab enter");
    assert!(pressed.get());
    assert!(!folded.get());
    click(&mut cx, win, 24., 18.);
    assert!(folded.get());
}

#[test]
fn escape_cancels_the_preview_and_does_not_drop_a_row() {
    use crate::testing::draw;
    use gpui_kit::{AppContext, MouseButton, MouseDownEvent, MouseMoveEvent, PlatformInput, point};

    let (mut cx, win, _) =
        sample(300., |_, _| div().id("file").h(px(36.)).on_drag(3usize, drag_card("File", "1").drag()).into_any_element());
    let (button, modifiers) = (MouseButton::Left, Default::default());
    for event in [
        PlatformInput::MouseDown(MouseDownEvent {
            button,
            modifiers,
            position: point(px(10.), px(10.)),
            click_count: 1,
            first_mouse: false,
        }),
        PlatformInput::MouseMove(MouseMoveEvent { pressed_button: Some(button), modifiers, position: point(px(40.), px(10.)) }),
    ] {
        cx.update_window(win, |_, window, cx| window.dispatch_event(event, cx)).unwrap();
        draw(&mut cx, win);
    }
    assert_eq!(cx.update(|cx| cx.dragged::<usize>().copied()), Some(3));
    press(&mut cx, win, "escape");
    assert!(!cx.update(|cx| cx.has_active_drag()));
}
