//! The wheel: a step each notch while the slider is given it, else the page's.

use gpui_kit::{ScrollDelta, ScrollEvent};

use super::*;

/// The wheel over the middle of the slider, `x` and `y` of it, positive `y` up.
fn scroll(x: f32, y: f32) -> PlatformInput {
    PlatformInput::Scroll(ScrollEvent {
        position: point(px(100.), px(20.)),
        delta: ScrollDelta::Pixels(point(px(x), px(y))),
        ..Default::default()
    })
}

#[test]
fn a_stepped_slider_takes_the_wheel_up_and_down_and_leaves_a_sideways_scroll_to_the_page() {
    let Rig { mut cx, window, sent, scrolled, .. } = page(VALUE);
    mouse(&mut cx, window, scroll(10., 0.));
    assert!(sent.borrow().is_empty(), "a sideways scroll is not a step: {:?}", sent.borrow());
    assert_eq!(scrolled.get(), 1, "the page gets it");
    mouse(&mut cx, window, scroll(0., 10.));
    assert_eq!(*sent.borrow(), [(3., 3.)]);
    assert_eq!(scrolled.get(), 1, "and a step is the slider's alone");
}

#[test]
fn a_slider_leaves_the_wheel_to_the_page_until_it_is_given_it() {
    let mut rig = page(Spec { wheel: false, ..VALUE });
    mouse(&mut rig.cx, rig.window, scroll(0., 10.));
    assert!(rig.sent.borrow().is_empty() && rig.scrolled.get() == 1);
    edit(&mut rig, |spec| spec.wheel = true);
    mouse(&mut rig.cx, rig.window, scroll(0., 10.));
    assert_eq!(*rig.sent.borrow(), [(3., 3.)]);
}
