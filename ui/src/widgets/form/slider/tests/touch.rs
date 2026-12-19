use TouchPhase::{Cancelled, Ended, Moved, Started};
use gpui_kit::{PlatformInput, TouchEvent, TouchId, TouchPhase, point, px};

use super::{RANGE, Rig, Spec, VALUE, dispatch, draw, edit, key, page};

fn touch(rig: &mut Rig, phase: TouchPhase, x: f32, y: f32) {
    dispatch(
        rig,
        PlatformInput::Touch(TouchEvent { id: TouchId(1), phase, position: point(px(x), px(y)), predicted_position: None, force: None }),
    );
}

#[test]
fn a_perpendicular_swipe_on_a_stepped_track_scrolls_the_page_and_never_steps() {
    let mut rig = page(VALUE);
    touch(&mut rig, Started, 100., 15.);
    touch(&mut rig, Moved, 102., 40.);
    touch(&mut rig, Moved, 180., 42.);
    touch(&mut rig, Ended, 180., 50.);
    assert!(rig.scrolled.get() > 0);
    assert!(rig.sent.borrow().is_empty());
}

#[test]
fn a_drag_previews_then_sends_only_the_terminal_position_outside_the_track() {
    let mut rig = page(VALUE);
    touch(&mut rig, Started, 55., 15.);
    touch(&mut rig, Moved, 144., 15.);
    draw(&mut rig.cx, rig.window);
    assert!(rig.sent.borrow().is_empty());
    assert_eq!(rig.asked.borrow().last(), Some(&3.));
    touch(&mut rig, Ended, 250., 100.);
    assert_eq!(*rig.sent.borrow(), [(4., 4.)]);
    assert_eq!(rig.scrolled.get(), 0);
}

#[test]
fn a_tap_on_a_vertical_track_moves_once_and_a_swipe_across_it_scrolls() {
    let mut rig = page(Spec { vertical: true, ..VALUE });
    touch(&mut rig, Started, 12., 12.);
    touch(&mut rig, Ended, 12., 12.);
    touch(&mut rig, Started, 12., 12.);
    touch(&mut rig, Ended, 120., 50.);
    assert_eq!(*rig.sent.borrow(), [(4., 4.)]);
    assert!(rig.scrolled.get() > 0);
}

#[test]
fn a_range_drag_chooses_the_knob_at_contact_not_at_release() {
    let mut rig = page(RANGE);
    touch(&mut rig, Started, 55., 14.);
    touch(&mut rig, Moved, 120., 14.);
    touch(&mut rig, Ended, 190., 14.);
    assert_eq!(*rig.sent.borrow(), [(3., 3.)]);
}

#[test]
fn new_values_before_the_first_move_cannot_switch_the_touched_knob() {
    for span in [(0., 1.), (2., 2.)] {
        let mut rig = page(RANGE);
        touch(&mut rig, Started, 55., 15.);
        edit(&mut rig, |spec| spec.span = span);
        touch(&mut rig, Moved, 144., 15.);
        touch(&mut rig, Ended, 144., 15.);
        assert_eq!(*rig.sent.borrow(), [(span.1, span.1)]);
    }
}

#[test]
fn a_touch_on_stacked_knobs_can_separate_them_in_either_direction() {
    for (x, expected) in [(55., (1., 2.)), (144., (2., 3.))] {
        let mut rig = page(Spec { span: (2., 2.), ..RANGE });
        touch(&mut rig, Started, 100., 15.);
        touch(&mut rig, Moved, x, 15.);
        touch(&mut rig, Ended, x, 15.);
        assert_eq!(*rig.sent.borrow(), [expected]);
    }
}

#[test]
fn replacing_the_grid_or_knobs_discards_the_contact_and_its_preview() {
    for spec in [Spec { steps: 4, ..RANGE }, Spec { top: 8., ..RANGE }, Spec { vertical: true, ..RANGE }, VALUE] {
        let mut rig = page(RANGE);
        touch(&mut rig, Started, 144., 15.);
        touch(&mut rig, Moved, 100., 15.);
        draw(&mut rig.cx, rig.window);
        rig.asked.borrow_mut().clear();
        edit(&mut rig, |old| *old = spec);
        assert!(rig.asked.borrow().is_empty());
        touch(&mut rig, Ended, 100., 15.);
        assert!(rig.sent.borrow().is_empty());
    }
}

#[test]
fn a_cancelled_preview_is_not_the_start_of_the_next_key_step() {
    let mut rig = page(VALUE);
    touch(&mut rig, Started, 100., 15.);
    touch(&mut rig, Moved, 12., 15.);
    draw(&mut rig.cx, rig.window);
    touch(&mut rig, Cancelled, 12., 15.);
    draw(&mut rig.cx, rig.window);
    assert!(rig.sent.borrow().is_empty());
    key(&mut rig, "right");
    assert_eq!(*rig.sent.borrow(), [(3., 3.)]);
}

#[test]
fn a_tap_that_began_while_disabled_cannot_set_a_newly_enabled_track() {
    let mut rig = page(Spec { disabled: true, ..VALUE });
    key(&mut rig, "tab");
    touch(&mut rig, Started, 55., 15.);
    edit(&mut rig, |spec| spec.disabled = false);
    touch(&mut rig, Ended, 55., 15.);
    key(&mut rig, "right");
    assert!(rig.sent.borrow().is_empty());
}

#[test]
fn disabling_and_reenabling_before_release_invalidates_even_a_pending_tap() {
    for moved in [false, true] {
        let mut rig = page(VALUE);
        touch(&mut rig, Started, 55., 15.);
        if moved {
            touch(&mut rig, Moved, 144., 15.);
        }
        edit(&mut rig, |spec| spec.disabled = true);
        edit(&mut rig, |spec| spec.disabled = false);
        touch(&mut rig, Ended, 55., 15.);
        assert!(rig.sent.borrow().is_empty());
    }
}
