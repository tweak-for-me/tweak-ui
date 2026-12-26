use std::{cell::Cell, rc::Rc, time::Duration};

use gpui_kit::{
    AnyWindowHandle, Context, CursorStyle, KeyDownEvent, Keystroke, ListAlignment, ListState, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PlatformInput, Render, ScrollCursor, ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, Window, div, list, point,
    prelude::*, px,
};

use crate::{
    motion,
    testing::{app, draw, window_of},
};

/// What scrolls, on the left a box in a box that cannot, on the right a list.
#[derive(Clone)]
struct Page {
    scroll: ScrollHandle,
    list: ListState,
    mounted: Rc<Cell<bool>>,
    clicks: Rc<Cell<usize>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (clicks, aux) = (self.clicks.clone(), self.clicks.clone());
        let short =
            div().id("short").size_full().overflow_y_scroll().on_aux_click(move |_, _, _| aux.set(aux.get() + 1)).child(div().h(px(20.)));
        let tall = div()
            .id("tall")
            .size(px(100.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .cursor_pointer()
            .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
            .child(div().flex_none().h(px(100_000.)).child(div().size(px(100.)).child(short)));
        div().relative().size_full().flex().when(self.mounted.get(), |page| {
            page.child(tall).child(list(self.list.clone(), |_, _, _| div().h(px(50.)).into_any_element()).size(px(100.)))
        })
    }
}

struct Run {
    cx: TestAppContext,
    window: AnyWindowHandle,
    page: Page,
    cursor: Rc<Cell<CursorStyle>>,
}

impl Run {
    fn new(on: bool) -> Self {
        let mut cx = app();
        cx.update(|cx| {
            motion::set_glide(Duration::ZERO, cx);
            cx.set_middle_scroll(on);
        });
        let page = Page {
            scroll: ScrollHandle::new(),
            list: ListState::new(2000, ListAlignment::Top, px(100.)),
            mounted: Rc::new(Cell::new(true)),
            clicks: Rc::default(),
        };
        let view = page.clone();
        let window = window_of(&mut cx, move |_| view);
        let cursor = Rc::new(Cell::new(CursorStyle::Arrow));
        let given = cursor.clone();
        cx.update_window(window, |_, window, _| window.mirror_cursor(Some(Box::new(move |style| given.set(style))))).unwrap();
        draw(&mut cx, window);
        Self { cx, window, page, cursor }
    }

    fn send(&mut self, event: PlatformInput) -> bool {
        self.cx.update_window(self.window, |_, window, cx| !window.dispatch_event(event, cx).propagate).unwrap()
    }

    fn down(&mut self, button: MouseButton, x: f32, y: f32) {
        self.send(PlatformInput::MouseDown(MouseDownEvent { button, position: point(px(x), px(y)), click_count: 1, ..Default::default() }));
    }

    fn up(&mut self, button: MouseButton, x: f32, y: f32) {
        self.send(PlatformInput::MouseUp(MouseUpEvent { button, position: point(px(x), px(y)), click_count: 1, ..Default::default() }));
    }

    fn to(&mut self, x: f32, y: f32) {
        self.send(PlatformInput::MouseMove(MouseMoveEvent { position: point(px(x), px(y)), ..Default::default() }));
    }

    /// With the middle button held.
    fn lead(&mut self, x: f32, y: f32) {
        let pressed_button = Some(MouseButton::Middle);
        self.send(PlatformInput::MouseMove(MouseMoveEvent { position: point(px(x), px(y)), pressed_button, ..Default::default() }));
    }

    /// A press and a release in one place, the pointer then at `y`.
    fn begin(&mut self, x: f32, y: f32) {
        self.down(MouseButton::Middle, x, 50.);
        self.up(MouseButton::Middle, x, 50.);
        draw(&mut self.cx, self.window);
        self.to(x, y);
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.cx.executor().advance_clock(Duration::from_millis(16));
            self.cx.update_window(self.window, |_, window, cx| window.simulate_next_frame(cx)).unwrap();
        }
    }

    /// How many ran of what waited for the next frame.
    fn asked(&mut self) -> usize {
        self.cx.update_window(self.window, |_, window, cx| window.simulate_next_frame(cx)).unwrap()
    }

    /// How far a box and the list went down in ten frames.
    fn gone(&mut self) -> (f32, f32) {
        let at = |page: &Page| (-f32::from(page.scroll.offset().y), -f32::from(page.list.scroll_px_offset_for_scrollbar().y));
        let before = at(&self.page);
        self.frames(10);
        let after = at(&self.page);
        (after.0 - before.0, after.1 - before.1)
    }

    fn is_on(&mut self) -> bool {
        draw(&mut self.cx, self.window);
        matches!(self.cursor.get(), CursorStyle::Scroll(_))
    }
}

#[test]
fn the_farther_the_pointer_is_from_the_mark_the_faster_it_goes() {
    for (x, of) in [(50., (|gone: (f32, f32)| gone.0) as fn((f32, f32)) -> f32), (150., |gone| gone.1)] {
        let mut run = Run::new(true);
        run.begin(x, 60.);
        assert_eq!(run.gone(), (0., 0.), "too near the mark");
        run.to(x, 150.);
        let slow = of(run.gone());
        run.to(x, 350.);
        let fast = of(run.gone());
        assert!(0. < slow && slow * 5. < fast, "{slow} {fast}");
        run.to(x, -50.);
        assert!(of(run.gone()) < 0., "and back above it");
        assert!(run.is_on());
    }
}

#[test]
fn it_ends_with_a_press_a_key_the_wheel_and_a_drags_release() {
    let mut run = Run::new(true);
    run.begin(50., 150.);
    run.down(MouseButton::Left, 50., 50.);
    run.up(MouseButton::Left, 50., 50.);
    assert!(!run.is_on() && run.gone() == (0., 0.) && run.page.clicks.get() == 0, "the press only ends it");

    for (key, taken) in [("escape", true), ("a", false)] {
        run.begin(50., 150.);
        let keystroke = Keystroke::parse(key).unwrap();
        let event = KeyDownEvent { keystroke, is_held: false, prefer_character_input: false };
        assert_eq!(run.send(PlatformInput::KeyDown(event)), taken, "{key}");
        assert!(!run.is_on(), "{key}");
    }

    run.begin(50., 150.);
    let delta = ScrollDelta::Lines(point(0., -1.));
    let before = run.page.scroll.offset().y;
    run.send(PlatformInput::Scroll(ScrollEvent { position: point(px(50.), px(50.)), delta, ..Default::default() }));
    assert!(!run.is_on() && run.page.scroll.offset().y < before, "the wheel goes on");

    run.down(MouseButton::Middle, 50., 50.);
    draw(&mut run.cx, run.window);
    run.lead(50., 90.);
    assert!(run.gone().0 > 0., "held");
    run.up(MouseButton::Middle, 50., 90.);
    assert!(!run.is_on() && run.gone() == (0., 0.));

    run.down(MouseButton::Middle, 50., 50.);
    run.lead(50., 90.);
    run.lead(50., 50.);
    run.up(MouseButton::Middle, 50., 50.);
    assert!(!run.is_on(), "let go back at the mark");
    assert_eq!(run.page.clicks.get(), 0, "no release was a click");
}

#[test]
fn the_cursor_points_the_way_it_goes() {
    let mut run = Run::new(true);
    run.begin(50., 60.);
    for (y, way) in [(60., ScrollCursor::UpDown), (150., ScrollCursor::Down), (-50., ScrollCursor::Up), (45., ScrollCursor::UpDown)] {
        run.to(50., y);
        assert_eq!(run.cursor.get(), CursorStyle::Scroll(way), "{y}");
        run.frames(2);
        assert_eq!(run.cursor.get(), CursorStyle::Scroll(way), "{y}, drawn");
    }
    run.down(MouseButton::Left, 50., 45.);
    draw(&mut run.cx, run.window);
    assert_eq!(run.cursor.get(), CursorStyle::PointingHand, "the box's own again");
}

#[test]
fn no_frame_is_asked_for_while_nothing_moves() {
    for x in [50., 150.] {
        let mut run = Run::new(true);
        run.begin(x, 60.);
        run.frames(2);
        draw(&mut run.cx, run.window);
        assert_eq!(run.asked(), 0, "at the mark");
        run.to(x, -50.);
        run.frames(2);
        assert_eq!(run.asked(), 0, "at the top");
        run.to(x, 150.);
        let gone = run.gone();
        assert!(gone.0 + gone.1 > 0.);
    }
}

#[test]
fn it_needs_something_to_scroll_and_goes_with_it() {
    let mut off = Run::new(false);
    off.begin(50., 150.);
    assert!(!off.is_on() && off.gone() == (0., 0.));

    let mut run = Run::new(true);
    run.begin(250., 150.);
    assert!(!run.is_on(), "nothing scrolls there");
    run.begin(50., 150.);
    run.page.mounted.set(false);
    draw(&mut run.cx, run.window);
    assert!(!run.is_on(), "its container is gone");
    run.page.mounted.set(true);
    draw(&mut run.cx, run.window);
    assert!(!run.is_on() && run.gone() == (0., 0.));
}

#[test]
fn a_wheels_line_goes_as_far_as_asked_and_a_touchpad_as_it_did() {
    let went = |speed: f32, x: f32, delta: ScrollDelta| {
        let mut run = Run::new(true);
        run.cx.update(|cx| cx.set_wheel_speed(speed));
        run.send(PlatformInput::Scroll(ScrollEvent { position: point(px(x), px(50.)), delta, ..Default::default() }));
        draw(&mut run.cx, run.window);
        f32::from(run.page.scroll.offset().y + run.page.list.scroll_px_offset_for_scrollbar().y)
    };
    for x in [50., 150.] {
        let (line, precise) = (ScrollDelta::Lines(point(0., -1.)), ScrollDelta::Pixels(point(px(0.), px(-10.))));
        let once = went(1., x, line);
        assert!(once < 0. && (went(2.5, x, line) - once * 2.5).abs() < 0.01);
        assert_eq!(went(2.5, x, precise), -10.);
    }
}
