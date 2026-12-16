use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{Context, FocusHandle, IntoElement, Render, ScrollHandle, Window, div, point, prelude::*, px};

use crate::{
    Role,
    testing::{app, click, draw, press, window_of},
    widgets::{Press, Size, Variant, button, navigable, rows},
};

#[derive(Default, Clone)]
struct Page {
    scroll: ScrollHandle,
    built: Rc<RefCell<Vec<usize>>>,
    hit: Rc<Cell<Option<usize>>>,
    count: Rc<Cell<usize>>,
    swapped: Rc<Cell<bool>>,
}

impl Page {
    fn key(&self, i: usize) -> usize {
        match (self.swapped.get(), i) {
            (true, 51) => 150,
            (true, 150) => 51,
            _ => i,
        }
    }
}

struct View(FocusHandle, Page);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = self.1.clone();
        page.built.borrow_mut().clear();
        let keys = page.clone();
        let rows = rows().flush().flex_none().uniform(
            "items",
            page.count.get(),
            px(39.),
            move |i, _| keys.key(i).into(),
            move |i, _, cx| {
                page.built.borrow_mut().push(i);
                let hit = page.hit.clone();
                let key = page.key(i);
                button("item", "Press", Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(move |_, _, _| hit.set(Some(key)))
            },
        );
        navigable(div().size_full()).track_focus(&self.0).child(
            div()
                .h(px(120.))
                .w(px(180.))
                .flex()
                .flex_col()
                .id("page")
                .overflow_y_scroll()
                .track_scroll(&self.1.scroll)
                .child(div().flex_none().h(px(160.)))
                .child(rows),
        )
    }
}

#[test]
fn a_jump_draws_the_new_viewport_in_the_same_frame_at_both_scales() {
    for n in [200, 2000] {
        let mut cx = app();
        let page = Page::default();
        let window = window_of(&mut cx, {
            let page = page.clone();
            move |root| View(root, page)
        });
        page.count.set(n);
        page.scroll.set_offset(Default::default());
        draw(&mut cx, window);
        assert_eq!(&*page.built.borrow(), &[0, n - 1]);
        assert_eq!(page.scroll.max_offset().y, px((n * 40 + 39) as f32));
        page.scroll.scroll_to_top_of_item(1);
        draw(&mut cx, window);
        assert_eq!(&*page.built.borrow(), &[0, 1, 2, 3, 4, n - 1]);
        page.scroll.set_offset(point(px(0.), px(-2159.)));
        draw(&mut cx, window);
        assert_eq!(&*page.built.borrow(), &[0, 49, 50, 51, 52, 53, n - 1]);
        click(&mut cx, window, 60., 55.);
        assert_eq!(page.hit.get(), Some(51));
        page.scroll.scroll_to_bottom();
        draw(&mut cx, window);
        assert_eq!(&*page.built.borrow(), &[0, 50, 51, 52, n - 4, n - 3, n - 2, n - 1]);
        click(&mut cx, window, 60., 105.);
        assert_eq!(page.hit.get(), Some(n - 1));
        page.count.set(1);
        draw(&mut cx, window);
        assert_eq!(&*page.built.borrow(), &[0]);
        page.count.set(0);
        draw(&mut cx, window);
        assert!(page.built.borrow().is_empty());
    }
}

#[test]
fn focus_follows_the_record_when_it_moves_out_of_view() {
    let mut cx = app();
    let page = Page::default();
    page.count.set(200);
    let window = window_of(&mut cx, {
        let page = page.clone();
        move |root| View(root, page)
    });
    draw(&mut cx, window);
    page.scroll.set_offset(point(px(0.), px(-2159.)));
    draw(&mut cx, window);
    click(&mut cx, window, 60., 55.);
    assert_eq!(page.hit.take(), Some(51));
    page.swapped.set(true);
    press(&mut cx, window, "enter");
    assert_eq!(page.hit.take(), Some(51));
    press(&mut cx, window, "tab enter");
    assert_eq!(page.hit.take(), Some(151));
    assert!(page.scroll.offset().y < px(-5900.));
}

#[test]
fn tab_reveals_each_neighbor_through_the_parent_in_both_directions() {
    let mut cx = app();
    let page = Page::default();
    page.count.set(2000);
    let window = window_of(&mut cx, {
        let page = page.clone();
        move |root| View(root, page)
    });
    for i in 0..9 {
        if matches!(i, 1 | 5) {
            page.scroll.set_offset(point(px(0.), px(-2159.)));
            draw(&mut cx, window);
        }
        press(&mut cx, window, "tab enter");
        assert_eq!(page.hit.take(), Some(i));
    }
    for i in (0..8).rev() {
        press(&mut cx, window, "shift-tab enter");
        assert_eq!(page.hit.take(), Some(i));
    }
    press(&mut cx, window, "shift-tab enter");
    assert_eq!(page.hit.get(), Some(1999));
    assert!(page.scroll.offset().y < px(-79000.));
}
