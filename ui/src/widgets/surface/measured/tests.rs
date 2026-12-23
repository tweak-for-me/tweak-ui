use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{
    App, Context, Entity, FocusHandle, IntoElement, Render, ScrollHandle, Window, component::input::InputState, div, point, prelude::*, px,
};

use crate::{
    Role,
    testing::{app, click, draw, hover, press, window_of},
    widgets::{MeasuredRows, Press, Row, Size, Variant, button, navigable, rows, text_field},
};

#[derive(Default, Clone)]
struct Page {
    scroll: ScrollHandle,
    built: Rc<RefCell<Vec<usize>>>,
    hit: Rc<Cell<Option<usize>>>,
    expanded: Rc<Cell<bool>>,
    kept: bool,
}

struct View(FocusHandle, Page);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = self.1.clone();
        page.built.borrow_mut().clear();
        let run = MeasuredRows {
            scroll: page.scroll.clone(),
            count: 2000,
            revision: 0,
            estimate: px(40.),
            tabs: Rc::from([1, 50, 81, 1998]),
            retain: vec![1200],
        };
        let tabs = run.tabs.clone();
        let content = rows().flush().flex_none().measured(
            "items",
            run,
            |i, _| i.into(),
            move |i, window, cx| {
                page.built.borrow_mut().push(i);
                let height = if i == 49 && page.expanded.get() {
                    120.
                } else if i == 50 {
                    80.
                } else {
                    40.
                };
                if !tabs.contains(&i) {
                    return div().h(px(height)).into();
                }
                let hit = page.hit.clone();
                let row = move |_: &mut Window, cx: &mut App| {
                    button("button", "Press", Variant::Ghost, Role::Neutral, Size::Sm, cx)
                        .h(px(height))
                        .on_press(move |_, _, _| hit.set(Some(i)))
                        .into()
                };
                if page.kept { Row::memo(0, row) } else { row(window, cx) }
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
                .child(div().flex_none().h(px(80.)))
                .child(content),
        )
    }
}

#[test]
fn a_jump_measures_at_once_and_growth_above_the_viewport_preserves_the_target() {
    let mut cx = app();
    let page = Page::default();
    let window = window_of(&mut cx, {
        let page = page.clone();
        move |root| View(root, page)
    });
    draw(&mut cx, window);
    page.scroll.set_offset(point(px(0.), px(-2080.)));
    draw(&mut cx, window);
    assert!(page.built.borrow().contains(&1200));
    assert!(page.built.borrow().len() <= 9);
    click(&mut cx, window, 60., 65.);
    assert_eq!(page.hit.take(), Some(50));
    page.expanded.set(true);
    draw(&mut cx, window);
    assert_eq!(page.scroll.offset().y, px(-2160.));
    draw(&mut cx, window);
    click(&mut cx, window, 60., 65.);
    assert_eq!(page.hit.take(), Some(50));
    page.scroll.set_offset(point(px(0.), px(-2180.)));
    page.expanded.set(false);
    draw(&mut cx, window);
    assert_eq!(page.scroll.offset().y, px(-2100.));
}

#[test]
fn a_tall_predecessor_measured_after_tab_keeps_the_new_focus_in_view() {
    let mut cx = app();
    let page = Page::default();
    page.expanded.set(true);
    let window = window_of(&mut cx, {
        let page = page.clone();
        move |root| View(root, page)
    });
    press(&mut cx, window, "tab tab");
    draw(&mut cx, window);
    let top = px(2160.) + page.scroll.offset().y;
    assert!(top >= px(0.) && top + px(80.) <= px(120.), "target starts at {top:?}");
}

#[test]
fn tab_crosses_noninteractive_gaps_after_a_wheel_jump() {
    for kept in [false, true] {
        let mut cx = app();
        let page = Page { kept, ..Page::default() };
        let window = window_of(&mut cx, {
            let page = page.clone();
            move |root| View(root, page)
        });
        press(&mut cx, window, "tab enter");
        assert_eq!(page.hit.take(), Some(1));
        page.scroll.scroll_to_bottom();
        draw(&mut cx, window);
        for (keys, at) in [("tab enter", 50), ("tab enter", 81), ("shift-tab enter", 50), ("shift-tab enter", 1), ("shift-tab enter", 1998)]
        {
            press(&mut cx, window, keys);
            assert_eq!(page.hit.take(), Some(at));
            assert!(page.built.borrow().len() <= 12);
        }
        assert!(page.scroll.offset().y < px(-79000.));
    }
}

struct Fields(ScrollHandle, Rc<Cell<usize>>, Rc<[usize]>);

impl Render for Fields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let built = self.1.clone();
        built.set(0);
        let run = MeasuredRows {
            scroll: self.0.clone(),
            count: self.2.len(),
            revision: 0,
            estimate: px(44.),
            tabs: self.2.clone(),
            retain: vec![],
        };
        let content = rows().flex_none().measured(
            "fields",
            run,
            |i, _| i.into(),
            move |i, window, cx| {
                built.set(built.get() + 1);
                let field = window.use_keyed_state("field", cx, |window, cx| InputState::new(window, cx).default_value(i.to_string()));
                div().min_h(px(44.)).flex().items_center().child(text_field(&field, "Value").w(px(72.))).into()
            },
        );
        navigable(div().size_full())
            .child(div().w(px(320.)).h(px(440.)).id("page").overflow_y_scroll().track_scroll(&self.0).child(content))
    }
}

#[test]
fn numeric_fields_are_built_only_for_the_viewport_and_keyboard_entry() {
    let mut cx = app();
    let built = Rc::new(Cell::new(0));
    let scroll = ScrollHandle::new();
    let window = window_of(&mut cx, {
        let fields = Fields(scroll.clone(), built.clone(), (0..2000).collect());
        move |_| fields
    });
    for y in [0., -44000.] {
        scroll.set_offset(point(px(0.), px(y)));
        draw(&mut cx, window);
        assert!((10..=15).contains(&built.get()), "{} fields at {y}", built.get());
    }
    click(&mut cx, window, 36., 111.);
    let focused = |cx: &mut gpui_kit::TestAppContext| cx.update_window(window, |_, window, cx| window.focused(cx)).unwrap();
    let field = focused(&mut cx).unwrap();
    scroll.set_offset(Default::default());
    draw(&mut cx, window);
    assert_eq!(focused(&mut cx).as_ref(), Some(&field));
    assert!(built.get() <= 18);
    press(&mut cx, window, "tab");
    assert!(scroll.offset().y < px(-43000.));
}

/// Rows kept as drawn: what each shows, how often it was drawn, a control in each.
struct Kept {
    scroll: ScrollHandle,
    values: Vec<Entity<usize>>,
    revisions: Vec<u64>,
    drawn: Rc<RefCell<Vec<usize>>>,
    hit: Rc<Cell<Option<usize>>>,
}

impl Render for Kept {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let run = MeasuredRows {
            scroll: self.scroll.clone(),
            count: self.values.len(),
            revision: 0,
            estimate: px(40.),
            tabs: (0..self.values.len()).collect(),
            retain: vec![],
        };
        let (values, revisions, drawn, hit) = (self.values.clone(), self.revisions.clone(), self.drawn.clone(), self.hit.clone());
        let content = rows().flush().flex_none().measured(
            "kept",
            run,
            |i, _| i.into(),
            move |i, _, _| {
                let (value, drawn, hit) = (values[i].clone(), drawn.clone(), hit.clone());
                Row::memo(revisions[i], move |_, cx| {
                    drawn.borrow_mut()[i] += 1;
                    button("button", "Press", Variant::Ghost, Role::Neutral, Size::Sm, cx)
                        .h(px(40. * *value.read(cx) as f32))
                        .on_press(move |_, _, _| hit.set(Some(i)))
                        .into()
                })
            },
        );
        div().h(px(120.)).w(px(180.)).id("page").overflow_y_scroll().track_scroll(&self.scroll).child(content)
    }
}

#[test]
fn a_kept_row_is_drawn_again_alone_and_only_when_it_changes() {
    let mut cx = app();
    let values: Vec<_> = (0..20).map(|_| cx.new(|_| 1)).collect();
    let (hit, drawn) = (Rc::default(), Rc::new(RefCell::new(vec![0; 20])));
    let rows =
        Kept { scroll: ScrollHandle::new(), values: values.clone(), revisions: vec![0; 20], drawn: drawn.clone(), hit: Rc::clone(&hit) };
    let window = cx.add_window(|_, _| rows);
    // The rows drawn since the last look.
    let seen = || {
        let counts = std::mem::replace(&mut *drawn.borrow_mut(), vec![0; 20]);
        counts.into_iter().enumerate().filter_map(|(i, n)| (n > 0).then_some(i)).collect::<Vec<_>>()
    };
    draw(&mut cx, window.into());
    draw(&mut cx, window.into());
    assert_eq!(seen(), [0, 1, 2, 3, 19]);
    window.update(&mut cx, |_, _, cx| cx.notify()).unwrap();
    assert_eq!(seen(), [0; 0], "the list alone was drawn");
    hover(&mut cx, window.into(), 60., 60.);
    assert_eq!(seen(), [1], "a hover");
    let revise = |kept: &mut Kept, _: &mut Window, cx: &mut Context<Kept>| {
        kept.revisions[2] = 1;
        cx.notify();
    };
    window.update(&mut cx, revise).unwrap();
    assert_eq!(seen(), [2], "a revision");
    values[0].update(&mut cx, |value, cx| {
        *value = 2;
        cx.notify();
    });
    draw(&mut cx, window.into());
    assert_eq!(seen(), [0, 1, 2, 19], "what a row reads, and those it moved");
    click(&mut cx, window.into(), 60., 100.);
    assert_eq!(hit.get(), Some(1), "at its new place");
}
