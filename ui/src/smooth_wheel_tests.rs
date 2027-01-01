mod response;
mod rows;

use std::{cell::Cell, ops::Range, rc::Rc, time::Duration};

use gpui_kit::{
    AnyWindowHandle, App, Context, IntoElement, ListAlignment, ListState, PlatformInput, Render, ScrollDelta, ScrollEvent, ScrollHandle,
    SharedString, TestAppContext, UniformListScrollHandle, Window, base::ElementExt, div, list, point, prelude::*, px,
};

use tweak_theme::{Knobs, Motion};

use crate::{
    motion,
    testing::{app, click, draw, hover, set_knobs, window_of},
    widgets::{Dropdown, MenuEvent, list_option, long_list, navigable, scroll_area},
};

#[derive(Clone)]
struct Page {
    scroll: ScrollHandle,
    list: ListState,
    mounted: Rc<Cell<bool>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().when(self.mounted.get(), |row| {
            row.child(
                div()
                    .id("page")
                    .size(px(100.))
                    .overflow_scroll()
                    .track_scroll(&self.scroll)
                    .child(div().flex_none().w(px(150.)).h(px(1000.))),
            )
            .child(list(self.list.clone(), |_, _, _| div().h(px(50.)).into_any_element()).size(px(100.)))
        })
    }
}

struct Run<P> {
    cx: TestAppContext,
    window: AnyWindowHandle,
    page: P,
    x: f32,
}

impl Run<Page> {
    fn new(x: f32) -> Self {
        let page = Page {
            scroll: ScrollHandle::new(),
            list: ListState::new(0, ListAlignment::Bottom, px(100.)),
            mounted: Rc::new(Cell::new(true)),
        };
        let mut run = Self::mount(x, page);
        // First layout invalidates size hints when it establishes the width.
        run.page.list.reset_with_uniform_height(2000, px(50.));
        hover(&mut run.cx, run.window, x, 50.);
        run
    }

    fn immediate_y(&mut self, lines: f32) -> gpui_kit::Pixels {
        self.wheel(lines);
        let y = self.page.scroll.offset().y;
        self.page.scroll.set_offset(Default::default());
        y
    }
}

impl<P: Render + Clone> Run<P> {
    fn mount(x: f32, page: P) -> Self {
        let mut cx = app();
        cx.update(|cx| motion::set_glide(Duration::ZERO, cx));
        let view = page.clone();
        let window = window_of(&mut cx, move |_| view);
        draw(&mut cx, window);
        Self { cx, window, page, x }
    }

    fn smooth(&self, millis: u64) {
        self.cx.update(|cx| cx.set_smooth_wheel(Duration::from_millis(millis)));
    }

    fn send(&mut self, delta: ScrollDelta) {
        let event = ScrollEvent { position: point(px(self.x), px(50.)), delta, ..Default::default() };
        self.cx.update_window(self.window, |_, w, cx| w.dispatch_event(PlatformInput::Scroll(event), cx)).unwrap();
    }

    fn wheel(&mut self, lines: f32) {
        self.send(ScrollDelta::Lines(point(0., lines)));
    }

    fn frame(&mut self, millis: u64) -> usize {
        self.cx.executor().advance_clock(Duration::from_millis(millis));
        self.cx.update_window(self.window, |_, w, cx| w.simulate_next_frame(cx)).unwrap()
    }
}

#[test]
fn strength_changes_the_glide_not_the_distance() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let target = run.immediate_y(-3.);
    assert!(target < px(0.));
    let mut previous = target;
    for millis in [100, 200] {
        scroll.set_offset(Default::default());
        run.smooth(millis);
        run.wheel(-1.);
        run.wheel(-2.);
        assert_eq!(scroll.offset().y, px(0.));
        run.frame(50);
        let y = scroll.offset().y;
        assert!(previous < y && y < px(0.), "{previous:?} {y:?}");
        previous = y;
        assert_eq!(run.frame(3 * millis - 50), 1);
        assert_eq!(scroll.offset().y, target);
        assert_eq!(run.frame(16), 0);
    }
}

#[test]
fn an_edge_stays_idle_and_a_reversal_replaces_remaining_travel() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let line = -run.immediate_y(-1.);
    run.smooth(100);
    run.wheel(1.);
    run.frame(16);
    assert_eq!(run.frame(16), 0);
    scroll.set_offset(point(px(0.), px(-250.)));
    run.wheel(-4.);
    run.frame(30);
    let at = scroll.offset().y;
    run.wheel(1.);
    run.frame(300);
    assert_eq!(scroll.offset().y, at + line);
}

#[test]
fn hitting_one_edge_does_not_stop_the_other_axis() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let target = run.immediate_y(-3.);
    run.smooth(100);
    run.wheel(-3.);
    run.send(ScrollDelta::Lines(point(-100., 0.)));
    run.frame(50);
    assert_eq!(scroll.offset().x, px(-50.));
    assert!(scroll.offset().y > target);
    run.frame(250);
    assert_eq!(scroll.offset(), point(px(-50.), target));
    assert_eq!(run.frame(16), 0);
}

#[test]
fn reflow_keeps_the_wheel_but_precise_input_and_manual_navigation_cancel_it() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let target = run.immediate_y(-2.);
    run.smooth(100);
    run.wheel(-2.);
    run.frame(50);
    scroll.adjust_for_reflow(point(px(0.), px(-40.)));
    run.frame(250);
    assert_eq!(scroll.offset().y, target - px(40.));
    run.wheel(-2.);
    scroll.set_offset(point(px(0.), px(-90.)));
    run.frame(300);
    assert_eq!(scroll.offset().y, px(-90.));
    run.wheel(-2.);
    run.send(ScrollDelta::Pixels(point(px(0.), px(15.))));
    run.frame(300);
    assert_eq!(scroll.offset().y, px(-75.));
}

#[test]
fn zero_and_reduced_motion_scroll_immediately() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    run.smooth(100);
    run.wheel(-1.);
    run.frame(16);
    run.smooth(0);
    run.frame(16);
    let line = scroll.offset().y;
    run.wheel(-1.);
    assert_eq!(scroll.offset().y, line * 2.);
    run.smooth(100);
    run.cx.update(|cx| cx.set_reduce_motion(true));
    run.wheel(-1.);
    assert_eq!(scroll.offset().y, line * 3.);
    assert_eq!(run.frame(16), 0);
}

#[test]
fn a_bottom_aligned_list_scrolls_from_the_visible_top_and_yields_to_the_scrollbar() {
    let mut run = Run::new(150.);
    let list = run.page.list.clone();
    let y = || list.scroll_px_offset_for_scrollbar().y;
    let bottom = y();
    assert_eq!(bottom, px(-99900.));
    run.smooth(100);
    run.send(ScrollDelta::Lines(point(1., 0.)));
    run.wheel(-1.);
    run.frame(16);
    assert_eq!(run.frame(16), 0);
    run.wheel(3.);
    run.frame(0);
    assert_eq!(run.frame(50), 1);
    assert!(bottom < y() && y() < bottom + px(60.));
    run.frame(250);
    assert_eq!(y(), bottom + px(60.));
    run.wheel(3.);
    run.frame(0);
    list.set_offset_from_scrollbar(point(px(0.), px(-500.)));
    run.frame(300);
    assert_eq!(y(), px(-500.));
    assert_eq!(run.frame(16), 0);
}

#[test]
fn the_measured_frontier_is_not_the_end_of_the_list() {
    for interval in [16, 300] {
        let mut run = Run::new(150.);
        let list = run.page.list.clone();
        run.smooth(100);
        list.reset(2000);
        draw(&mut run.cx, run.window);
        run.wheel(9.);
        for _ in 0..20 {
            if run.frame(interval) == 0 {
                break;
            }
        }
        let top = list.logical_scroll_top();
        assert_eq!(top.item_ix, 1994);
        assert!((top.offset_in_item - px(20.)).abs() < px(0.1));
        assert_eq!(run.frame(16), 0);
    }
}

#[test]
fn prepending_items_does_not_move_a_glide_to_an_old_index() {
    let mut run = Run::new(150.);
    let list = run.page.list.clone();
    list.scroll_to(gpui_kit::ListOffset { item_ix: 100, offset_in_item: px(0.) });
    draw(&mut run.cx, run.window);
    run.smooth(100);
    run.wheel(-1.);
    list.splice(0..0, 20);
    run.frame(300);
    let top = list.logical_scroll_top();
    assert_eq!(top.item_ix, 120);
    assert_eq!(top.offset_in_item, px(20.));
}

#[test]
fn a_precise_move_off_the_edge_then_a_notch_in_one_frame_uses_the_new_position() {
    let mut run = Run::new(150.);
    run.smooth(100);
    run.cx
        .update_window(run.window, |_, window, cx| {
            for delta in [ScrollDelta::Pixels(point(px(0.), px(40.))), ScrollDelta::Lines(point(0., -1.))] {
                let event = ScrollEvent { position: point(px(150.), px(50.)), delta, ..Default::default() };
                window.dispatch_event(PlatformInput::Scroll(event), cx);
            }
        })
        .unwrap();
    run.frame(300);
    assert_eq!(run.page.list.scroll_px_offset_for_scrollbar().y, px(-99880.));
}

#[test]
fn a_cached_replay_preserves_the_mounted_lists_step() {
    struct Cached(gpui_kit::Entity<Page>);
    impl Render for Cached {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.0.clone().cached(gpui_kit::StyleRefinement::default().size_full()))
        }
    }
    let mut run = Run::new(150.);
    let child = run.cx.new(|_| run.page.clone());
    run.window = window_of(&mut run.cx, move |_| Cached(child));
    draw(&mut run.cx, run.window);
    hover(&mut run.cx, run.window, 150., 50.);
    run.smooth(100);
    run.wheel(1.);
    draw(&mut run.cx, run.window);
    assert_eq!(run.frame(300), 1);
    assert_eq!(run.page.list.scroll_px_offset_for_scrollbar().y, px(-99880.));
}

#[test]
fn retained_handles_do_not_restart_a_glide_after_unmount() {
    for x in [50., 150.] {
        let mut run = Run::new(x);
        run.smooth(100);
        run.wheel(if x < 100. { -3. } else { 3. });
        run.frame(10);
        let at = (run.page.scroll.offset(), run.page.list.scroll_px_offset_for_scrollbar());
        run.page.mounted.set(false);
        draw(&mut run.cx, run.window);
        run.frame(50);
        run.page.mounted.set(true);
        draw(&mut run.cx, run.window);
        assert_eq!(run.frame(300), 0);
        assert_eq!(run.frame(16), 0);
        assert_eq!(at, (run.page.scroll.offset(), run.page.list.scroll_px_offset_for_scrollbar()));
    }
}

#[test]
fn the_wheel_glides_at_full_motion_as_softly_as_the_user_asks() {
    let asked = Duration::from_millis(100);
    let publish = |level, cx: &mut App| set_knobs(cx, Knobs { motion: level, ..Knobs::default() });
    TestAppContext::single().update(|cx| {
        gpui_kit::init(cx);
        motion::set_glide(asked, cx);
        publish(Motion::Full, cx);
        assert_eq!(cx.smooth_wheel(), asked, "asked before the first theme");
    });
    app().update(|cx| {
        assert_eq!(cx.smooth_wheel(), Duration::from_millis(70), "with nothing asked");
        cx.set_reduce_motion(true);
        motion::set_glide(asked, cx);
        for (level, glide) in [(Motion::Reduced, Duration::ZERO), (Motion::None, Duration::ZERO), (Motion::Full, asked)] {
            publish(level, cx);
            assert_eq!(cx.smooth_wheel(), Duration::ZERO, "the system asks for less");
            cx.set_reduce_motion(false);
            assert_eq!(cx.smooth_wheel(), glide, "{level:?}");
            cx.set_reduce_motion(true);
        }
    });
}

/// A dropdown's long list, or a list of its own.
struct Lists {
    dropdown: bool,
    open: bool,
    names: Rc<[SharedString]>,
    scroll: UniformListScrollHandle,
    /// The last row drawn, but for the very last, which a dropdown keeps mounted.
    last: Rc<Cell<usize>>,
}

impl Render for Lists {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (view, last) = (cx.weak_entity(), self.last.clone());
        last.set(0);
        let end = self.names.len() - 1;
        let seen = move |at: usize| last.set(last.get().max(if at == end { 0 } else { at }));
        let on = move |event, _: &mut Window, cx: &mut App| {
            let MenuEvent::Open(open) = event else { return };
            view.update(cx, |view, cx| {
                view.open = open;
                cx.notify();
            })
            .ok();
        };
        let list = if self.dropdown {
            let face = |label| div().id("pick").w(px(200.)).h(px(30.)).child(label);
            let menu = Dropdown::windowed(face, "Names", self.names.clone(), 0, px(200.), on).open(self.open);
            menu.details(move |at, _| {
                seen(at);
                ("".into(), Vec::new())
            })
            .into_any_element()
        } else {
            let rows = move |range: Range<usize>, _: &mut Window, cx: &mut App| {
                seen(range.end);
                range.map(|at| list_option(("row", at), "Row", false, cx).h(px(30.))).collect::<Vec<_>>()
            };
            long_list(div().id("long").size(px(300.)), "Rows", 500, None, &self.scroll, rows).into_any_element()
        };
        navigable(div().size_full()).child(list)
    }
}

/// The last row drawn as a notch comes, a frame later and once it has come to rest.
fn scrolled(dropdown: bool, glide: Duration) -> [usize; 3] {
    let mut cx = app();
    cx.update(|cx| motion::set_glide(glide, cx));
    let last = Rc::new(Cell::new(0));
    let (names, seen) = ((0..60).map(|at| format!("Name {at}").into()).collect(), last.clone());
    let window = window_of(&mut cx, move |_| Lists { dropdown, open: false, names, scroll: UniformListScrollHandle::new(), last: seen });
    let wait = |cx: &mut TestAppContext, millis| {
        cx.executor().advance_clock(Duration::from_millis(millis));
        draw(cx, window);
    };
    draw(&mut cx, window);
    if dropdown {
        click(&mut cx, window, 50., 15.);
        wait(&mut cx, 1000);
    }
    hover(&mut cx, window, 50., 150.);
    let event = ScrollEvent { position: point(px(50.), px(150.)), delta: ScrollDelta::Lines(point(0., -20.)), ..Default::default() };
    cx.update_window(window, |_, w, cx| w.dispatch_event(PlatformInput::Scroll(event), cx)).unwrap();
    [0, 16, 1000].map(|millis| {
        wait(&mut cx, millis);
        last.get()
    })
}

#[test]
fn a_notch_glides_in_a_popups_list_and_in_a_long_one() {
    for dropdown in [true, false] {
        let (soft, hard) = (scrolled(dropdown, Duration::from_millis(100)), scrolled(dropdown, Duration::ZERO));
        assert!(hard[0] == hard[2] && soft[2] == hard[2], "both get there: {soft:?} {hard:?}");
        assert!(soft[0] <= soft[1] && soft[1] < soft[2], "one in time: {soft:?} {hard:?}");
    }
}

/// A box a hundred high, or at most that, over five hundred of content.
struct Area {
    most: bool,
    top: Rc<Cell<f32>>,
}

impl Render for Area {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let top = self.top.clone();
        let content = div().h(px(500.)).flex_none().on_prepaint(move |bounds, _, _| top.set(bounds.top().into()));
        let area = scroll_area("area").w(px(100.)).child(content);
        let area = if self.most { area.max_h(px(100.)) } else { area.flex_1() };
        div().h(px(if self.most { 400. } else { 100. })).flex().flex_col().child(area)
    }
}

#[test]
fn a_notch_glides_in_a_scroll_area_to_its_end() {
    for most in [true, false] {
        let mut cx = app();
        cx.update(|cx| motion::set_glide(Duration::from_millis(100), cx));
        let top = Rc::new(Cell::new(0.));
        let seen = top.clone();
        let window = window_of(&mut cx, move |_| Area { most, top: seen });
        draw(&mut cx, window);
        hover(&mut cx, window, 50., 50.);
        let event = ScrollEvent { position: point(px(50.), px(50.)), delta: ScrollDelta::Lines(point(0., -100.)), ..Default::default() };
        cx.update_window(window, |_, w, cx| w.dispatch_event(PlatformInput::Scroll(event), cx)).unwrap();
        let [now, soon, end] = [0, 16, 1000].map(|millis| {
            cx.executor().advance_clock(Duration::from_millis(millis));
            draw(&mut cx, window);
            top.get()
        });
        assert!(now > soon && soon > -400. && end == -400., "{now} {soon} {end}");
    }
}
