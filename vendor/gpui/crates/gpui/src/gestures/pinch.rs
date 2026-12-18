//! Fork: incremental scale, rotation and translation of two contacts.

use std::f32::consts::{PI, TAU};

use crate::{Modifiers, PinchEvent, Pixels, Point, TouchId, TouchPhase};
#[cfg(test)]
use crate::{point, px};

/// Touches closer than this, in pixels, have no usable scale or angle.
const MIN_SPAN: f32 = 1.;

/// One incremental step of a two-touch pinch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PinchStep {
    pub phase: TouchPhase,
    pub start: Point<Pixels>,
    /// The centroid of both touches after this step.
    pub position: Point<Pixels>,
    /// Scale ratio since the previous step, minus one.
    pub delta: f32,
    /// Rotation since the previous step, in signed clockwise radians
    /// (screen y points down, so a positive angle turns clockwise).
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub rotation: f32,
}

impl PinchStep {
    pub(crate) fn into_event(self, modifiers: Modifiers) -> PinchEvent {
        PinchEvent {
            position: self.position,
            delta: self.delta,
            modifiers,
            phase: self.phase,
            #[cfg(target_arch = "wasm32")]
            rotation: self.rotation,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TwoTouchPinch {
    start: Point<Pixels>,
    first: (TouchId, Point<Pixels>),
    second: (TouchId, Point<Pixels>),
}

impl TwoTouchPinch {
    pub(crate) fn new(
        first: (TouchId, Point<Pixels>),
        second: (TouchId, Point<Pixels>),
    ) -> (Self, PinchStep) {
        let pinch = Self {
            start: (first.1 + second.1) / 2.,
            first,
            second,
        };
        let step = pinch.step(TouchPhase::Started);
        (pinch, step)
    }

    pub(crate) fn involves(&self, id: TouchId) -> bool {
        id == self.first.0 || id == self.second.0
    }

    /// The step that closes the pinch at its last centroid, with no change.
    pub(crate) fn finish(&self, phase: TouchPhase) -> PinchStep {
        self.step(phase)
    }

    /// The touch left after `lifted` goes away, with its last position.
    pub(crate) fn survivor(&self, lifted: TouchId) -> (TouchId, Point<Pixels>) {
        if lifted == self.first.0 {
            self.second
        } else {
            self.first
        }
    }

    /// Moves one touch. `None` when neither centroid, scale nor angle changed.
    pub(crate) fn update(&mut self, id: TouchId, position: Point<Pixels>) -> Option<PinchStep> {
        let (old_centroid, (old_length, old_angle)) = (self.centroid(), self.span());
        if id == self.first.0 {
            self.first.1 = position;
        } else if id == self.second.0 {
            self.second.1 = position;
        } else {
            return None;
        }
        let (length, angle) = self.span();
        let (delta, rotation) = if old_length >= MIN_SPAN && length >= MIN_SPAN {
            (length / old_length - 1., wrap_angle(angle - old_angle))
        } else {
            (0., 0.)
        };
        let centroid = self.centroid();
        if delta == 0. && rotation == 0. && centroid == old_centroid {
            return None;
        }
        Some(PinchStep {
            phase: TouchPhase::Moved,
            start: self.start,
            position: centroid,
            delta,
            rotation,
        })
    }

    fn step(&self, phase: TouchPhase) -> PinchStep {
        PinchStep {
            phase,
            start: self.start,
            position: self.centroid(),
            delta: 0.,
            rotation: 0.,
        }
    }

    fn centroid(&self) -> Point<Pixels> {
        (self.first.1 + self.second.1) / 2.
    }

    /// Distance and angle of the vector from the first touch to the second.
    fn span(&self) -> (f32, f32) {
        let [(ax, ay), (bx, by)] = self.coordinates();
        let (dx, dy) = (bx - ax, by - ay);
        (dx.hypot(dy), dy.atan2(dx))
    }

    fn coordinates(&self) -> [(f32, f32); 2] {
        [self.first.1, self.second.1].map(|p| (f32::from(p.x), f32::from(p.y)))
    }
}

/// Maps an angle difference into `(-π, π]` so a crossing of the ±π seam is a
/// small turn.
fn wrap_angle(angle: f32) -> f32 {
    let wrapped = angle - TAU * (angle / TAU).round();
    if wrapped <= -PI {
        wrapped + TAU
    } else {
        wrapped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32) -> Point<Pixels> {
        point(px(x), px(y))
    }

    fn pinch(a: (f32, f32), b: (f32, f32)) -> TwoTouchPinch {
        TwoTouchPinch::new((TouchId(1), at(a.0, a.1)), (TouchId(2), at(b.0, b.1))).0
    }

    #[test]
    fn started_step_is_the_centroid_with_no_change() {
        let (_, step) = TwoTouchPinch::new((TouchId(1), at(0., 0.)), (TouchId(2), at(10., 20.)));
        assert_eq!(step.phase, TouchPhase::Started);
        assert_eq!(step.position, at(5., 10.));
        assert_eq!((step.delta, step.rotation), (0., 0.));
    }

    #[test]
    fn spreading_apart_reports_the_ratio_minus_one() {
        let mut pinch = pinch((0., 0.), (10., 0.));
        let step = pinch.update(TouchId(2), at(15., 0.)).unwrap();
        assert!((step.delta - 0.5).abs() < 1e-6);
        assert_eq!(step.rotation, 0.);
        let step = pinch.update(TouchId(2), at(7.5, 0.)).unwrap();
        assert!((step.delta + 0.5).abs() < 1e-6);
    }

    #[test]
    fn clockwise_turn_on_screen_is_positive() {
        let mut pinch = pinch((0., 0.), (10., 0.));
        let step = pinch.update(TouchId(2), at(0., 10.)).unwrap();
        assert!((step.rotation - PI / 2.).abs() < 1e-6);
        assert!((step.delta - 0.).abs() < 1e-6);
    }

    #[test]
    fn rotation_is_a_small_turn_across_the_seam() {
        let mut pinch = pinch((0., 0.), (-10., 1.));
        let step = pinch.update(TouchId(2), at(-10., -1.)).unwrap();
        assert!(step.rotation.abs() < 0.3, "{}", step.rotation);
        assert!(step.rotation > 0.);
    }

    #[test]
    fn moving_both_touches_together_only_translates() {
        let mut pinch = pinch((0., 0.), (10., 0.));
        let first = pinch.update(TouchId(1), at(4., 3.)).unwrap();
        assert!(first.delta != 0.);
        let second = pinch.update(TouchId(2), at(14., 3.)).unwrap();
        assert_eq!(second.position, at(9., 3.));
        let (length, angle) = pinch.span();
        assert!((length - 10.).abs() < 1e-5 && angle.abs() < 1e-6);
    }

    #[test]
    fn steps_compose_to_the_total_change() {
        let mut pinch = pinch((0., 0.), (10., 0.));
        let a = pinch.update(TouchId(2), at(20., 0.)).unwrap();
        let b = pinch.update(TouchId(2), at(30., 0.)).unwrap();
        assert!(((1. + a.delta) * (1. + b.delta) - 3.).abs() < 1e-5);
    }

    #[test]
    fn unchanged_or_foreign_touch_gives_no_step() {
        let mut pinch = pinch((0., 0.), (10., 0.));
        assert!(pinch.update(TouchId(2), at(10., 0.)).is_none());
        assert!(pinch.update(TouchId(3), at(50., 50.)).is_none());
    }

    #[test]
    fn touches_on_top_of_each_other_do_not_scale_or_turn() {
        let mut pinch = pinch((5., 5.), (5., 5.));
        let step = pinch.update(TouchId(2), at(9., 5.)).unwrap();
        assert_eq!((step.delta, step.rotation), (0., 0.));
        assert_eq!(step.position, at(7., 5.));
    }

    #[test]
    fn survivor_is_the_other_touch() {
        let pinch = pinch((0., 0.), (10., 0.));
        assert_eq!(pinch.survivor(TouchId(1)), (TouchId(2), at(10., 0.)));
        assert_eq!(pinch.survivor(TouchId(2)), (TouchId(1), at(0., 0.)));
    }
}
