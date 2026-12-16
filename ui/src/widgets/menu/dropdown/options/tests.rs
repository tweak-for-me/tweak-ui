use std::{cell::Cell, rc::Rc};

use gpui_kit::{Context, FocusHandle, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use crate::{
    testing::{app, draw, press, window_of},
    widgets::{Dropdown, MenuEvent, navigable},
};

struct View {
    root: FocusHandle,
    labels: Rc<[SharedString]>,
    built: Rc<Cell<usize>>,
    hit: Rc<Cell<Option<(usize, bool)>>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (built, picked, acted) = (self.built.clone(), self.hit.clone(), self.hit.clone());
        built.set(0);
        let face = |label: SharedString| div().id("pick").w(px(180.)).h(px(30.)).child(label);
        let pick = move |event, _: &mut Window, _: &mut gpui_kit::App| {
            if let MenuEvent::Pick(i) = event {
                picked.set(Some((i, false)));
            }
        };
        let dropdown = if self.labels.len() > 24 {
            Dropdown::windowed(face, "Pick", self.labels.clone(), 1500, px(250.), pick)
        } else {
            Dropdown::new(face, "Pick", self.labels.iter().cloned(), 0, pick)
        }
        .group(0, "Files", None)
        .footer(2000)
        .details(move |_, _| {
            built.set(built.get() + 1);
            ("Size".into(), vec![("icons/close.svg", "Remove".into())])
        })
        .on_act(move |i, _, _, _| acted.set(Some((i, true))))
        .open(true);
        navigable(div().size_full()).track_focus(&self.root).child(dropdown)
    }
}

#[test]
fn appending_keeps_focus_but_a_new_windowed_snapshot_starts_at_the_selection() {
    for (before, after, expected) in [(2, 3, 1), (2000, 2000, 1500)] {
        let mut cx = app();
        let hit = Rc::new(Cell::new(None));
        let window = window_of(&mut cx, {
            let hit = hit.clone();
            move |root| View { root, labels: vec![SharedString::from("Old"); before].into(), built: Rc::default(), hit }
        });
        draw(&mut cx, window);
        draw(&mut cx, window);
        press(&mut cx, window, "down");
        window
            .downcast::<View>()
            .unwrap()
            .update(&mut cx, |view, _, cx| {
                view.labels = vec![SharedString::from("New"); after].into();
                cx.notify();
            })
            .unwrap();
        draw(&mut cx, window);
        draw(&mut cx, window);
        press(&mut cx, window, "enter");
        assert_eq!(hit.take(), Some((expected, false)));
    }
}

#[test]
fn long_menus_enter_on_the_selection_and_reach_actions_and_footer() {
    for (keys, expected) in [("down tab shift-tab end enter", (2001, false)), ("down tab enter", (1501, true))] {
        let mut cx = app();
        let (built, hit) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(None)));
        let window = window_of(&mut cx, {
            let (built, hit) = (built.clone(), hit.clone());
            let labels = (0..2002).map(|i| SharedString::from(i.to_string())).collect();
            move |root| View { root, labels, built, hit }
        });
        draw(&mut cx, window);
        draw(&mut cx, window);
        assert!((8..=18).contains(&built.get()), "{} built", built.get());
        press(&mut cx, window, keys);
        assert_eq!(hit.take(), Some(expected));
    }
}
