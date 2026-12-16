use std::{cell::Cell, rc::Rc};

use gpui_kit::{Context, FocusHandle, IntoElement, Render, ScrollHandle, Window, div, point, prelude::*, px};

use super::{ListBox, list_option};
use crate::{
    testing::{app, click, draw, press, window_of},
    widgets::{Press, navigable},
};

#[derive(Default, Clone)]
struct Page {
    scroll: ScrollHandle,
    built: Rc<Cell<usize>>,
    hit: Rc<Cell<Option<usize>>>,
    swapped: Rc<Cell<bool>>,
}

struct View(FocusHandle, Page);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = self.1.clone();
        page.built.set(0);
        let swapped = page.swapped.get();
        let key = move |i| match (swapped, i) {
            (true, 301) => 1500,
            (true, 1500) => 301,
            _ => i,
        };
        let list = ListBox::windowed(
            div().id("items").flex_none(),
            "Items",
            Some(300),
            5000,
            |i| px((i * 30 + i / 2 * 20) as f32 + (i % 3) as f32 * 0.4),
            move |i, _| key(i).into(),
            move |i, _, cx| {
                page.built.set(page.built.get() + 1);
                let hit = page.hit.clone();
                list_option("item", "Pick", i == 300, cx).on_activate(move |_, _, _| hit.set(Some(key(i))))
            },
        );
        navigable(div().size_full())
            .track_focus(&self.0)
            .child(div().id("page").h(px(120.)).w(px(180.)).flex().flex_col().overflow_y_scroll().track_scroll(&self.1.scroll).child(list))
    }
}

#[test]
fn mixed_rows_roam_by_record_across_jumps_and_reorders() {
    let mut cx = app();
    let page = Page::default();
    let window = window_of(&mut cx, {
        let page = page.clone();
        move |root| View(root, page)
    });
    draw(&mut cx, window);
    assert_eq!(page.scroll.max_offset().y, px(199881.));
    press(&mut cx, window, "tab enter");
    assert_eq!(page.hit.take(), Some(300));
    assert!(page.scroll.offset().y < px(-11800.));
    page.scroll.set_offset(point(px(0.), px(-2000.)));
    draw(&mut cx, window);
    press(&mut cx, window, "down enter");
    assert_eq!(page.hit.take(), Some(301));
    page.swapped.set(true);
    draw(&mut cx, window);
    assert!(page.built.get() <= 15);
    for (keys, expected) in [("enter", 301), ("up enter", 1499), ("end enter", 4999), ("home enter", 0)] {
        press(&mut cx, window, keys);
        assert_eq!(page.hit.take(), Some(expected));
    }
    click(&mut cx, window, 60., 80.5);
    assert_eq!(page.hit.take(), Some(1));
}
