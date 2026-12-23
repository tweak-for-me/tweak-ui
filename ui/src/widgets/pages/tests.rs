use gpui_kit::{Context, Entity, Render, ScrollHandle, TestAppContext, WindowHandle, div, prelude::*, rgb};
use tweak_theme::{Knobs, Motion};

use super::*;
use crate::{
    testing::{app, draw, set_knobs, window_of},
    widgets::{MeasuredRows, rows},
};

const INKS: [u32; 3] = [0xff0000, 0x00ff00, 0x0000ff];

/// A box in its page's ink, 100 wide and 200 tall unless `tall` says otherwise, under a header.
struct Book {
    page: usize,
    step: Option<Pixels>,
    header: f32,
    tall: [f32; 3],
}

impl Book {
    fn new(page: usize, step: Option<Pixels>) -> Self {
        Self { page, step, header: 50., tall: [200.; 3] }
    }
}

impl Render for Book {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = div().w(px(100.)).h(px(self.tall[self.page])).bg(rgb(INKS[self.page]));
        div().pt(px(self.header)).child(Pages { step: self.step, ..pages("book", self.page, Axis::Vertical, page) })
    }
}

/// The book in a cached view, which another part of the window redraws around.
struct Around(Entity<Book>);

impl Render for Around {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone().cached(gpui_kit::StyleRefinement::default().size_full()))
    }
}

/// Each ink on show with its top edge and its opacity.
fn shown<V: Render>(cx: &mut TestAppContext, window: WindowHandle<V>) -> Vec<(usize, f32, f32)> {
    draw(cx, window.into());
    let quads = window.update(cx, |_, window, _| (window.painted_quads(), window.scale_factor())).unwrap();
    let ink = |color: gpui_kit::Hsla| INKS.iter().position(|ink| gpui_kit::Hsla::from(rgb(*ink)).h == color.h && color.s > 0.);
    let (quads, scale) = quads;
    quads
        .iter()
        .filter_map(|quad| quad.background.as_solid().and_then(|color| Some((ink(color)?, quad.bounds.origin.y.0 / scale, color.a))))
        .collect()
}

fn book(motion: Motion, step: Option<Pixels>) -> (TestAppContext, WindowHandle<Book>) {
    let mut cx = app();
    cx.update(|cx| set_knobs(cx, Knobs { motion, ..Knobs::default() }));
    let window = window_of(&mut cx, move |_| Book::new(1, step)).downcast::<Book>().unwrap();
    assert_eq!(shown(&mut cx, window), [(1, 50., 1.)]);
    (cx, window)
}

fn turn(cx: &mut TestAppContext, window: WindowHandle<Book>, to: usize) {
    window.update(cx, |book, _, cx| (book.page = to, cx.notify())).unwrap();
}

fn wait(cx: &mut TestAppContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
}

#[test]
fn the_old_page_goes_off_as_the_new_one_comes_from_its_side() {
    for (to, side) in [(2, 1.), (0, -1.)] {
        let (mut cx, window) = book(Motion::Full, None);
        turn(&mut cx, window, to);
        assert_eq!(shown(&mut cx, window)[0], (1, 50., 1.), "it starts from what was there");
        wait(&mut cx, 60);
        let on_its_way = shown(&mut cx, window);
        let [(1, old, 1.), (new, coming, 1.)] = on_its_way[..] else { panic!("{on_its_way:?}") };
        assert_eq!((new, coming - old), (to, side * 200.), "one follows the other");
        assert!((old - 50.) * side < 0. && (coming - 50.) * side > 0., "{on_its_way:?}");
        wait(&mut cx, 1000);
        assert_eq!(shown(&mut cx, window), [(to, 50., 1.)]);
    }
}

#[test]
fn by_a_step_one_fades_into_the_other() {
    let (mut cx, window) = book(Motion::Full, Some(px(24.)));
    turn(&mut cx, window, 2);
    shown(&mut cx, window);
    wait(&mut cx, 60);
    let on_its_way = shown(&mut cx, window);
    let [(1, old, going), (2, new, coming)] = on_its_way[..] else { panic!("{on_its_way:?}") };
    assert!(26. < old && old < 50. && 50. < new && new < 74. && going < 1. && coming < 1., "{on_its_way:?}");
    wait(&mut cx, 1000);
    assert_eq!(shown(&mut cx, window), [(2, 50., 1.)]);
}

#[test]
fn below_full_motion_it_is_just_there() {
    let (mut cx, window) = book(Motion::Reduced, None);
    turn(&mut cx, window, 2);
    assert_eq!(shown(&mut cx, window), [(2, 50., 1.)]);
}

#[test]
fn pages_leafed_through_do_not_start_the_way_again() {
    let (mut cx, window) = book(Motion::Full, None);
    turn(&mut cx, window, 2);
    shown(&mut cx, window);
    wait(&mut cx, 60);
    let before = shown(&mut cx, window);
    turn(&mut cx, window, 0);
    let after = shown(&mut cx, window);
    assert_eq!((after[0], after[1].0), (before[0], 0), "the same old page still goes");
    assert_eq!((after[1].1, after[1].2), (before[1].1, before[1].2), "the next one is where the last had come to");
    wait(&mut cx, 1000);
    assert_eq!(shown(&mut cx, window), [(0, 50., 1.)]);
}

#[test]
fn a_page_in_a_cached_view_is_found_after_replays() {
    let mut cx = app();
    let window = cx.add_window(|_, cx| Around(cx.new(|_| Book::new(1, None))));
    shown(&mut cx, window);
    for _ in 0..3 {
        window.update(&mut cx, |_, _, cx| cx.notify()).unwrap();
        assert_eq!(shown(&mut cx, window), [(1, 50., 1.)]);
    }
    window.update(&mut cx, |around, _, cx| around.0.update(cx, |book, cx| (book.page = 2, cx.notify()))).unwrap();
    assert_eq!(shown(&mut cx, window)[0], (1, 50., 1.));
    wait(&mut cx, 60);
    window.update(&mut cx, |_, window, cx| window.simulate_next_frame(cx)).unwrap();
    assert_eq!(shown(&mut cx, window).len(), 2, "the view is drawn again while a page turns");
}

#[test]
fn a_page_turned_away_on_its_way_in_goes_alone_from_where_it_was() {
    let (mut cx, window) = book(Motion::Full, None);
    turn(&mut cx, window, 2);
    shown(&mut cx, window);
    wait(&mut cx, 200);
    let coming = shown(&mut cx, window)[1];
    assert!(coming.0 == 2 && coming.1 > 51., "{coming:?}");
    turn(&mut cx, window, 0);
    assert_eq!(shown(&mut cx, window), [coming, (0, coming.1 - 200., 1.)], "no third page between them");
    wait(&mut cx, 1000);
    assert_eq!(shown(&mut cx, window), [(0, 50., 1.)]);
}

#[test]
fn a_page_after_one_cut_off_follows_what_is_there() {
    for (start, end, side) in [(0, 2, 1.), (2, 0, -1.)] {
        let (mut cx, window) = book(Motion::Full, None);
        turn(&mut cx, window, start);
        shown(&mut cx, window);
        wait(&mut cx, 1000);
        shown(&mut cx, window);
        turn(&mut cx, window, 1);
        shown(&mut cx, window);
        wait(&mut cx, 200);
        let past = shown(&mut cx, window)[1].1 - 50.;
        turn(&mut cx, window, end);
        shown(&mut cx, window);
        wait(&mut cx, 60);
        let on_its_way = shown(&mut cx, window);
        assert_eq!(on_its_way[1].1 - on_its_way[0].1, side * 200. - past, "{on_its_way:?}");
    }
}

#[test]
fn the_edges_of_pages_of_different_lengths_meet() {
    for to in [2, 0] {
        let (mut cx, window) = book(Motion::Full, None);
        window.update(&mut cx, |book, _, _| book.tall = [80., 200., 120.]).unwrap();
        turn(&mut cx, window, to);
        shown(&mut cx, window);
        wait(&mut cx, 100);
        let on_its_way = shown(&mut cx, window);
        let [(1, old, _), (_, coming, _)] = on_its_way[..] else { panic!("{on_its_way:?}") };
        assert_eq!(coming - old, if to == 2 { 200. } else { -80. });
    }
}

#[test]
fn both_pages_go_along_with_their_place() {
    let (mut cx, window) = book(Motion::Full, None);
    turn(&mut cx, window, 2);
    shown(&mut cx, window);
    wait(&mut cx, 60);
    let before = shown(&mut cx, window);
    window.update(&mut cx, |book, _, cx| (book.header = 80., cx.notify())).unwrap();
    let lower: Vec<_> = before.iter().map(|&(ink, top, opacity)| (ink, top + 30., opacity)).collect();
    assert_eq!(shown(&mut cx, window), lower);
}

/// Two places side by side with pages of the same name in each.
struct Nested([usize; 2]);

impl Render for Nested {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let outer = |id: &'static str, page: usize| {
            let inner = div().w(px(100.)).h(px(200.)).bg(rgb(INKS[page]));
            pages(id, 0, Axis::Vertical, div().child(pages("tabs", page, Axis::Vertical, inner)))
        };
        div().flex().child(outer("left", self.0[0])).child(outer("right", self.0[1]))
    }
}

#[test]
fn pages_within_pages_are_their_own() {
    let mut cx = app();
    let window = cx.add_window(|_, _| Nested([0, 1]));
    assert_eq!(shown(&mut cx, window), [(0, 0., 1.), (1, 0., 1.)]);
    window.update(&mut cx, |nested, _, cx| (nested.0[1] = 2, cx.notify())).unwrap();
    let inks: Vec<_> = shown(&mut cx, window).iter().map(|page| page.0).collect();
    assert_eq!(inks, [0, 1], "the right one's own old page is what goes");
}

/// A page longer than the area it scrolls in, then a short one.
struct Scrolled(usize, ScrollHandle);

impl Render for Scrolled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = div().w(px(100.)).h(px([1000., 100.][self.0])).bg(rgb(INKS[self.0]));
        let area = div().id("area").w(px(100.)).h(px(200.)).overflow_y_scroll().track_scroll(&self.1);
        area.child(div().h(px(50.))).child(pages("scrolled", self.0, Axis::Horizontal, page))
    }
}

#[test]
fn a_page_stays_at_its_height_when_a_shorter_one_pulls_the_scroll_back() {
    let mut cx = app();
    let scroll = ScrollHandle::new();
    let window = cx.add_window(|_, _| Scrolled(0, scroll.clone()));
    shown(&mut cx, window);
    scroll.set_offset(gpui_kit::point(px(0.), px(-500.)));
    window.update(&mut cx, |_, _, cx| cx.notify()).unwrap();
    assert_eq!(shown(&mut cx, window), [(0, -450., 1.)]);
    window.update(&mut cx, |scrolled, _, cx| (scrolled.0 = 1, cx.notify())).unwrap();
    shown(&mut cx, window);
    wait(&mut cx, 60);
    assert_eq!(shown(&mut cx, window), [(0, -450., 1.), (1, 50., 1.)]);
}

/// Rows measured as they come into view, after an empty page or before one.
struct Shelf(usize, ScrollHandle);

impl Render for Shelf {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let run = MeasuredRows { scroll: self.1.clone(), count: 20, revision: 0, estimate: px(40.), tabs: [0].into(), retain: Vec::new() };
        let shelf = || rows().flush().flex_none().measured("rows", run, |i, _| i.into(), |_, _, _| div().h(px(90.)).into());
        let page = div().id("shelf").size_full().flex().flex_col().overflow_y_scroll().track_scroll(&self.1);
        let page = page.when(self.0 == 1, |page| page.child(shelf()));
        div().w(px(100.)).h(px(200.)).child(pages("shelves", self.0, Axis::Vertical, page))
    }
}

#[test]
fn rows_measured_on_the_way_in_do_not_scroll_their_page() {
    for from in [0, 2] {
        let mut cx = app();
        let scroll = ScrollHandle::new();
        let window = cx.add_window(|_, _| Shelf(from, scroll.clone()));
        shown(&mut cx, window);
        window.update(&mut cx, |shelf, _, cx| (shelf.0 = 1, cx.notify())).unwrap();
        for frame in 0..30 {
            shown(&mut cx, window);
            assert_eq!(scroll.offset().y, px(0.), "from {from}, frame {frame}");
            wait(&mut cx, 16);
        }
        assert!(scroll.max_offset().y > px(20. * 40. - 200.), "the rows were measured");
    }
}
