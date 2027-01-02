//! A headless app and window, and keys typed into it.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext, Bounds, Context, FocusHandle, IntoElement, KeyUpEvent, Keystroke, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Render, TestAppContext, Window, base::ElementExt, div, point,
    prelude::*, px,
};
use tweak_theme::{Knobs, Overrides, resolve};

use super::widgets::{bind_keys, navigable};

pub fn app() -> TestAppContext {
    let cx = TestAppContext::single();
    cx.update(|cx| {
        gpui_kit::init(cx);
        bind_keys(cx);
        set_knobs(cx, Knobs::default());
    });
    cx
}

/// The theme `knobs` make, installed.
pub fn set_knobs(cx: &mut App, knobs: Knobs) {
    super::set(cx, &resolve(&knobs, &Overrides::default(), None));
}

/// A window with the view `make` makes, its root focused as an app's is: keys reach no action without a focus.
pub fn window_of<V: Render>(cx: &mut TestAppContext, make: impl FnOnce(FocusHandle) -> V + 'static) -> AnyWindowHandle {
    cx.add_window(|window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        make(root)
    })
    .into()
}

/// The effects settled, then a frame.
pub fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
}

/// Each key down and up on the frame drawn, then a frame for it and one for the focus it moved after the frame.
pub fn press(cx: &mut TestAppContext, window: AnyWindowHandle, keys: &'static str) {
    draw(cx, window);
    for key in keys.split(' ') {
        let keystroke = Keystroke::parse(key).unwrap();
        cx.update_window(window, |_, window, cx| {
            window.dispatch_keystroke(keystroke.clone(), cx);
            window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
        })
        .unwrap();
        draw(cx, window);
        draw(cx, window);
    }
}

/// The pointer at `(x, y)`, then a frame.
pub fn hover(cx: &mut TestAppContext, window: AnyWindowHandle, x: f32, y: f32) {
    let event = MouseMoveEvent { position: point(px(x), px(y)), pressed_button: None, modifiers: Default::default() };
    cx.update_window(window, |_, window, cx| window.dispatch_event(PlatformInput::MouseMove(event), cx)).unwrap();
    draw(cx, window);
}

/// A press and a release of the left button at `(x, y)`, then a frame.
pub fn click(cx: &mut TestAppContext, window: AnyWindowHandle, x: f32, y: f32) {
    pointer(cx, window, MouseButton::Left, (x, y), (x, y));
}

/// The same with the right button.
pub fn right_click(cx: &mut TestAppContext, window: AnyWindowHandle, x: f32, y: f32) {
    pointer(cx, window, MouseButton::Right, (x, y), (x, y));
}

/// A press of the left button at `from`, moved to `to` and released there, then a frame.
pub fn release_at(cx: &mut TestAppContext, window: AnyWindowHandle, from: (f32, f32), to: (f32, f32)) {
    pointer(cx, window, MouseButton::Left, from, to);
}

/// A context menu row's middle, the menu's corner at height `y`: its padding, rows of 32 px, and a rule's 1 px and 4 + 4
/// of margin.
pub fn menu_row(y: f32, at: usize, ruled: bool) -> f32 {
    y + 4. + 32. * at as f32 + 16. + if ruled { 9. } else { 0. }
}

fn pointer(cx: &mut TestAppContext, window: AnyWindowHandle, button: MouseButton, (x, y): (f32, f32), (to_x, to_y): (f32, f32)) {
    let (from, to, modifiers) = (point(px(x), px(y)), point(px(to_x), px(to_y)), Default::default());
    let events = [
        Some(PlatformInput::MouseDown(MouseDownEvent { button, position: from, modifiers, click_count: 1, first_mouse: false })),
        (from != to).then_some(PlatformInput::MouseMove(MouseMoveEvent { position: to, pressed_button: Some(button), modifiers })),
        Some(PlatformInput::MouseUp(MouseUpEvent { button, position: to, modifiers, click_count: 1 })),
    ];
    for event in events.into_iter().flatten() {
        cx.update_window(window, |_, window, cx| window.dispatch_event(event, cx)).unwrap();
    }
    draw(cx, window);
}

pub type Seen = Rc<Cell<Bounds<Pixels>>>;

/// What `make` draws in a box `width` px wide at the window's corner, and where it lay.
struct Sample<F> {
    make: F,
    width: f32,
    seen: Seen,
    root: FocusHandle,
}

impl<F: Fn(&mut Window, &mut App) -> AnyElement + 'static> Render for Sample<F> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let seen = self.seen.clone();
        let sample = div().w(px(self.width)).child((self.make)(window, cx)).on_prepaint(move |bounds, _, _| seen.set(bounds));
        navigable(div().size_full().flex().items_start()).track_focus(&self.root).child(sample)
    }
}

/// `make`'s element drawn `width` px wide at the corner of a window of its own, whose keys reach it, and its bounds.
pub fn sample(width: f32, make: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> (TestAppContext, AnyWindowHandle, Seen) {
    let (mut cx, seen) = (app(), Seen::default());
    let window = window_of(&mut cx, {
        let seen = seen.clone();
        move |root| Sample { make, width, seen, root }
    });
    draw(&mut cx, window);
    draw(&mut cx, window);
    (cx, window, seen)
}
