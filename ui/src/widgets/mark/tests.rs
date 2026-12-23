use gpui_kit::{Context, Render, div, size};
use tweak_theme::{Knobs, Motion};

use super::*;
use crate::{
    testing::{app, draw, set_knobs, window_of},
    widgets::{RadioLook, radio_group, switch_pair, tabs},
};

fn mark(edges: [f32; 2]) -> Mark {
    let item = |at: f32, wide| Bounds::new(point(px(at), px(0.)), size(px(wide), px(20.)));
    let mark = Mark { edges, onward: edges[1] >= 1., axis: Axis::Horizontal, items: Rc::default() };
    let items = [item(0., 40.), item(40., 60.), item(100., 40.)].into_iter().enumerate();
    mark.items.borrow_mut().extend(items.filter(|(at, _)| mark.notes(*at)).map(|(_, item)| item));
    mark
}

#[test]
fn at_rest_it_is_its_items_box_and_on_its_way_it_spans_the_items_between() {
    let along = |edges| mark(edges).bounds().map(|at| (f32::from(at.left()), f32::from(at.right())));
    assert_eq!(along([1., 1.]), Some((40., 100.)));
    assert_eq!(along([0.5, 1.]), Some((20., 100.)));
    assert_eq!(along([0., 2.]), Some((0., 140.)));
    assert_eq!(along([2.1, 2.]), Some((104., 140.)), "it gathers inside the last item");
    assert_eq!(along([0., -0.1]), Some((0., 36.)), "and inside the first");
    assert_eq!(along([7., 7.]), None, "nothing is picked");
    let apart = Mark { edges: [1.1, 1.], onward: true, axis: Axis::Horizontal, items: Rc::default() };
    apart.items.borrow_mut().extend([0., 200., 400.].map(|at| Bounds::new(point(px(at), px(0.)), size(px(16.), px(16.)))));
    let wide = apart.bounds().unwrap();
    assert!(wide.right() == px(216.) && wide.size.width > px(9.), "far apart, the edge behind does not pass the one in front: {wide:?}");
    assert_eq!(mark([1., 1.]).items.borrow().len(), 1, "at rest it asks where the picked one is, and no other");
    assert_eq!((mark([0.25, 1.]).covers(0), mark([0.25, 1.]).covers(1), mark([0.25, 1.]).covers(2)), (0.75, 1., 0.));
}

/// The item picked of three, and its mark.
struct Row(usize, Option<Mark>);

impl Render for Row {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.1 = Some(Mark::of(&"row".into(), self.0, 3, Axis::Horizontal, window, cx));
        div()
    }
}

/// The edges right after a pick of item 2 once `from` was, a moment later, and at the end.
fn after(from: usize, motion: Motion) -> [[f32; 2]; 3] {
    let mut cx = app();
    cx.update(|cx| set_knobs(cx, Knobs { motion, ..Knobs::default() }));
    let window = window_of(&mut cx, move |_| Row(from, None));
    draw(&mut cx, window);
    let row = window.downcast::<Row>().unwrap();
    row.update(&mut cx, |row, _, cx| (row.0 = 2, cx.notify())).unwrap();
    [0, 80, 1000].map(|millis| {
        cx.executor().advance_clock(Duration::from_millis(millis));
        draw(&mut cx, window);
        row.read_with(&cx, |row, _| row.1.as_ref().unwrap().edges).unwrap()
    })
}

#[test]
fn the_edge_in_front_leads_and_it_snaps_below_full_motion() {
    let [start, on_its_way, end] = after(0, Motion::Full);
    assert_eq!((start, end), ([0., 0.], [2., 2.]));
    assert!(on_its_way[1] > 1. && on_its_way[0] < 0.6, "{on_its_way:?}");
    assert_eq!(after(0, Motion::Reduced), [[2., 2.]; 3]);
    assert_eq!(after(3, Motion::Full), [[2., 2.]; 3], "from none it is just there");
}

#[test]
fn over_a_long_way_it_never_turns_inside_out() {
    struct Strip(usize, Option<Mark>);
    impl Render for Strip {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.1 = Some(Mark::of(&"strip".into(), self.0, 24, Axis::Horizontal, window, cx));
            div()
        }
    }
    let mut cx = app();
    cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::Full, ..Knobs::default() }));
    let window = window_of(&mut cx, |_| Strip(0, None));
    draw(&mut cx, window);
    let strip = window.downcast::<Strip>().unwrap();
    for to in [23, 0] {
        strip.update(&mut cx, |strip, _, cx| (strip.0 = to, cx.notify())).unwrap();
        for _ in 0..40 {
            cx.executor().advance_clock(Duration::from_millis(10));
            draw(&mut cx, window);
            let [near, far] = strip.read_with(&cx, |strip, _| strip.1.as_ref().unwrap().edges).unwrap();
            assert!(near <= far + TOO_FAR, "{near} {far}");
        }
    }
}

/// Every look that has a mark, with its second item picked.
struct Looks;

impl Render for Looks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let group = |id: &'static str| radio_group(id, id, ["A", "B"], 1, |_, _, _| {});
        let strip = |id: &'static str| tabs(id, id, ["A", "B"], 1, |_, _, _| {});
        div()
            .flex()
            .flex_col()
            .child(group("circles"))
            .child(group("rows").look(RadioLook::Rows))
            .child(group("cells").look(RadioLook::Segmented))
            .child(strip("strip"))
            .child(strip("rail").vertical().w(px(12.)))
            .child(strip("boxed").boxed())
            .child(switch_pair("pair", "Pair", true, cx))
    }
}

#[test]
fn every_look_draws_it_with_corners_that_fit() {
    for radius in [0., 28.] {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { radius, ..Knobs::default() }));
        let window = window_of(&mut cx, |_| Looks);
        draw(&mut cx, window);
        let (quads, scale) = window.update(&mut cx, |_, window, _| (window.painted_quads(), window.scale_factor())).unwrap();
        for quad in &quads {
            let (corners, size) = (quad.corner_radii, quad.bounds.size);
            let most = size.width.min(size.height) / 2.;
            assert!(
                [corners.top_left, corners.top_right, corners.bottom_left, corners.bottom_right].iter().all(|at| *at <= most),
                "{quad:?}"
            );
        }
        // A picked circle's thick edge, at its socket; a quad with a hole is drawn in parts.
        let mut dots: Vec<_> = quads
            .iter()
            .filter(|quad| quad.border_widths.top.0 == 5. * scale && quad.bounds.size.width.0 == 16. * scale)
            .map(|quad| quad.bounds.origin.y.0)
            .collect();
        dots.dedup();
        assert_eq!(dots.len(), 2, "of the circles and of the rows");
    }
}
