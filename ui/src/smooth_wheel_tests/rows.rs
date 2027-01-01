use std::{cell::Cell, rc::Rc};

use gpui_kit::{Context, FocusHandle, IntoElement, Pixels, Render, ScrollHandle, Window, base::ElementExt, div, point, prelude::*, px};

use super::Run;
use crate::{
    Role,
    testing::{app, draw, hover, press, window_of},
    widgets::{Press, RowOffsets, Size, Variant, button, navigable},
};

const COUNT: usize = 2000;
const HEIGHT: Pixels = px(100.);
const BORDER: Pixels = px(2.);
const SHORT: Pixels = px(50.);
const TALL: Pixels = px(60.);

fn top_of(i: usize) -> Pixels {
    SHORT * i.div_ceil(2) + TALL * (i / 2)
}

#[derive(Clone)]
struct Rows {
    scroll: ScrollHandle,
    offsets: Rc<RowOffsets>,
    top: Rc<Cell<Pixels>>,
    built: Rc<Cell<usize>>,
}

impl Render for Rows {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (top, built) = (self.top.clone(), self.built.clone());
        self.offsets.windowed(
            div().id("rows").size(HEIGHT).border(BORDER),
            &self.scroll,
            |i, _| i.into(),
            move |i, _, _| {
                built.set(built.get() + 1);
                let seen = top.clone();
                div().on_prepaint(move |bounds, _, _| seen.set(bounds.top() - BORDER - top_of(i)))
            },
        )
    }
}

fn rows() -> (Run<Rows>, Rows) {
    let rows = Rows {
        scroll: ScrollHandle::new(),
        offsets: Rc::new(RowOffsets::new([SHORT, TALL].into_iter().cycle().take(COUNT))),
        top: Rc::default(),
        built: Rc::default(),
    };
    let mut run = Run::mount(50., rows.clone());
    hover(&mut run.cx, run.window, 50., 50.);
    run.smooth(120);
    (run, rows)
}

#[test]
fn virtual_rows_use_this_frames_offset_even_on_the_last_step() {
    let (mut run, rows) = rows();
    run.wheel(-3.);
    rows.built.set(0);
    run.frame(16);
    assert!((1..=7).contains(&rows.built.get()));
    assert!(rows.top.get() < px(0.));
    assert!((rows.top.get() - rows.scroll.offset().y).abs() <= px(0.5));
    run.wheel(3.);
    run.frame(360);
    assert_eq!(rows.top.get(), px(0.));
    assert_eq!(run.frame(16), 0);
}

#[test]
fn tab_keeps_both_actions_and_crosses_a_heading_after_scrolling_away() {
    struct Actions {
        root: FocusHandle,
        scroll: ScrollHandle,
        offsets: RowOffsets,
        hit: Rc<Cell<Option<(usize, usize)>>>,
        swapped: Rc<Cell<bool>>,
    }

    impl Render for Actions {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let hit = self.hit.clone();
            let swapped = self.swapped.get();
            let key = move |i| if swapped && matches!(i, 0 | 1000) { 1000 - i } else { i };
            navigable(div().size_full()).track_focus(&self.root).child(self.offsets.windowed(
                div().id("actions").w(px(180.)).h(px(90.)).pt(px(4.)).pb(px(12.)),
                &self.scroll,
                move |i, _| key(i).into(),
                move |i, _, cx| {
                    let actions = ["Open", "Pin"].into_iter().enumerate().map(|(j, name)| {
                        let hit = hit.clone();
                        button(name, name, Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(move |_, _, _| hit.set(Some((key(i), j))))
                    });
                    div().when(i == 1, |row| row.child(div().h(px(26.)).child("Group"))).child(div().flex().children(actions))
                },
            ))
        }
    }

    let mut cx = app();
    let scroll = ScrollHandle::new();
    let hit = Rc::new(Cell::new(None));
    let offsets = RowOffsets::new((0..2000).map(|i| px(if i == 1 { 66. } else { 40. })));
    let swapped = Rc::new(Cell::new(false));
    let window = window_of(&mut cx, {
        let (scroll, hit, swapped) = (scroll.clone(), hit.clone(), swapped.clone());
        move |root| Actions { root, scroll, offsets, hit, swapped }
    });
    press(&mut cx, window, "tab tab enter");
    assert_eq!(hit.take(), Some((0, 1)));
    scroll.set_offset(point(px(0.), px(-40000.)));
    press(&mut cx, window, "tab enter");
    assert_eq!(hit.take(), Some((1, 0)));
    assert!(scroll.offset().y > px(-90.));
    press(&mut cx, window, "shift-tab enter");
    assert_eq!(hit.take(), Some((0, 1)));
    swapped.set(true);
    press(&mut cx, window, "enter");
    assert_eq!(hit.take(), Some((0, 1)));
    assert!(scroll.offset().y < px(-39900.));
    scroll.set_offset(point(px(0.), px(-500.)));
    draw(&mut cx, window);
    assert_eq!(scroll.offset().y, px(-500.));
}

#[test]
fn a_driving_field_can_reveal_the_last_row_and_wrap_back_during_a_glide() {
    let (mut run, rows) = rows();
    run.wheel(-3.);
    run.frame(16);
    let end = HEIGHT - BORDER * 2. - top_of(COUNT);
    for (row, y) in [(COUNT - 1, end), (COUNT - 2, -top_of(COUNT - 2)), (0, px(0.))] {
        run.cx.update_window(run.window, |_, w, _| rows.offsets.reveal(row, &rows.scroll, w)).unwrap();
        draw(&mut run.cx, run.window);
        assert_eq!(rows.top.get(), y);
    }
}
