//! Fork: reserve one axis without consuming the parent's pan.

use super::{
    ActiveTouch, RecognizedTouchGesture, TouchGestureRecognizer, TouchGestureState, dominant_axis,
    lock_delta_to_axis, scroll_event,
};
use crate::{Axis, EntityId, Pixels, Point, TouchDragEvent, TouchEvent, TouchPhase};
use smallvec::{SmallVec, smallvec};

#[derive(Debug)]
pub(crate) struct AxisDrag {
    pub owner: EntityId,
    pub event: TouchDragEvent,
}

pub(super) enum DragOffer {
    Ready,
    Dispatching,
    Closed,
}

pub(super) enum Motion {
    Pending,
    Track,
    Pan(Axis),
}

impl TouchGestureRecognizer {
    pub(crate) fn reserve_axis(&mut self, axis: Axis, owner: EntityId) -> bool {
        let TouchGestureState::Pending {
            touch,
            long_press_offered,
            drag_offer: DragOffer::Dispatching,
            ..
        } = &mut self.state
        else {
            return false;
        };
        touch.track = Some((axis, owner));
        // A stationary hold on a track must not open an ancestor's menu.
        *long_press_offered = true;
        self.last_tap = None;
        true
    }
}

impl ActiveTouch {
    pub(super) fn motion(&self, delta: Point<Pixels>, slop: Pixels) -> Motion {
        if delta.magnitude() <= f64::from(slop) {
            return Motion::Pending;
        }
        let axis = dominant_axis(delta);
        if self.track.is_some_and(|(wanted, _)| wanted == axis) {
            Motion::Track
        } else {
            Motion::Pan(axis)
        }
    }

    pub(super) fn drag_step(
        &self,
        phase: TouchPhase,
        position: Point<Pixels>,
    ) -> RecognizedTouchGesture {
        let event = TouchDragEvent {
            phase,
            start_position: self.start_position,
            position,
        };
        if let Some((_, owner)) = self.track {
            RecognizedTouchGesture::AxisDrag(AxisDrag { owner, event })
        } else {
            RecognizedTouchGesture::TouchDrag(event)
        }
    }

    pub(super) fn finish_track(
        &self,
        event: &TouchEvent,
        slop: Pixels,
    ) -> SmallVec<[RecognizedTouchGesture; 2]> {
        let start = self.start_position;
        let mut delta = event.position - start;
        let Motion::Pan(axis) = self.motion(delta, slop) else {
            return smallvec![self.drag_step(event.phase, event.position)];
        };
        lock_delta_to_axis(&mut delta, axis);
        smallvec![
            self.drag_step(TouchPhase::Cancelled, event.position),
            RecognizedTouchGesture::Scroll(scroll_event(start, delta, TouchPhase::Started)),
            RecognizedTouchGesture::Scroll(scroll_event(
                start,
                Point::default(),
                TouchPhase::Ended
            )),
        ]
    }
}
