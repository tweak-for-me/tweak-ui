//! The mark on the one picked of a row: a segment's fill, a tab's line, a radio's dot, a switch's thumb. It runs from the item it was on
//! to the one picked now, the edge in front first and the one behind catching up, as a drop would; the items it runs
//! over take its ink as far as it covers them.

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui_kit::{
    Along, App, Axis, Bounds, ElementId, IntoElement, PaintQuad, Pixels, Point, Styled, Window,
    base::{
        ElementExt,
        motion::{Easing, ReducedMotion, Transition, TransitionState},
    },
    canvas, point,
    prelude::*,
    px,
};

use crate::motion::full;

const FRONT: Duration = Duration::from_millis(190);
const BACK: Duration = Duration::from_millis(340);
const FRONT_PACE: Easing = Easing::CubicBezier { x1: 0.2, y1: 0.8, x2: 0.2, y2: 1. };
/// Late to leave, and a little too far before it settles: the mark gathers itself.
const BACK_PACE: Easing = Easing::CubicBezier { x1: 0.45, y1: 0., x2: 0.25, y2: 1.3 };
/// By this much of an item at most, or a long way would carry it past the edge in front.
const TOO_FAR: f32 = 0.15;
/// Of an item, the least the mark is long: over a wide gap the edge behind would pass the one in front.
const LEAST: f32 = 0.6;

struct Held {
    at: usize,
    count: usize,
    /// It runs toward the end.
    onward: bool,
    edges: [TransitionState<f32>; 2],
}

/// One frame of a mark.
#[derive(Clone)]
pub(super) struct Mark {
    /// Where its near and far edges are, counted in items: at rest both are the picked one's index.
    edges: [f32; 2],
    onward: bool,
    axis: Axis,
    items: Rc<RefCell<Vec<Bounds<Pixels>>>>,
}

impl Mark {
    /// On item `at` of the `count` of the collection `id`, which follow one another along `axis`; past them, on none.
    pub(super) fn of(id: &ElementId, at: usize, count: usize, axis: Axis, window: &mut Window, cx: &mut App) -> Self {
        let held = window.use_keyed_state((id.clone(), "mark"), cx, |_, _| Held { at, count, onward: true, edges: Default::default() });
        let (onward, edges, runs) = held.update(cx, |held, _| {
            // From none, to none, or among other items it is just there.
            let runs = held.at.max(at) < count && held.count == count;
            if held.at != at {
                (held.onward, held.at) = (at > held.at, at);
            }
            held.count = count;
            (held.onward, held.edges.clone(), runs)
        });
        let moves = runs && full(cx);
        let mut edge = |state: &TransitionState<f32>, front: bool| {
            let (time, pace) = if front { (FRONT, FRONT_PACE) } else { (BACK, BACK_PACE) };
            let way = Transition::new(if moves { time } else { Duration::ZERO }).easing(pace).reduced_motion(ReducedMotion::Finish);
            state.sample(at as f32, way, window, cx).value
        };
        let [near, far] = [edge(&edges[0], !onward), edge(&edges[1], onward)];
        let edges = if onward { [near.min(far + TOO_FAR), far] } else { [near, far.max(near - TOO_FAR)] };
        Self { edges, onward, axis, items: Rc::default() }
    }

    /// Its near and far edges, 0 to 1, between two items.
    pub(super) fn between(&self) -> [f32; 2] {
        self.edges.map(|edge| edge.clamp(0., 1.))
    }

    /// How much of item `at` it covers, 0 to 1.
    pub(super) fn covers(&self, at: usize) -> f32 {
        let at = at as f32;
        (1. - (self.edges[0] - at).max(at - self.edges[1])).clamp(0., 1.)
    }

    /// How far it is drawn out, in items.
    pub(super) fn stretch(&self) -> f32 {
        (self.edges[1] - self.edges[0]).max(0.)
    }

    fn rests(&self) -> bool {
        self.edges[0] == self.edges[1]
    }

    fn notes(&self, at: usize) -> bool {
        !self.rests() || self.covers(at) > 0.
    }

    /// `item`, the `at`th and the next in order, noted where it is laid out, less its border: at rest only the picked one.
    pub(super) fn item<E: ParentElement>(&self, at: usize, item: E) -> E {
        if !self.notes(at) {
            return item;
        }
        let items = self.items.clone();
        item.on_prepaint(move |bounds, _, _| items.borrow_mut().push(bounds))
    }

    /// The mark, a `quad` at its box among the items'; drawn out by an item, it is `thinner` by that on each side. A child
    /// beside them: before them, it is under them.
    pub(super) fn drawn(&self, thinner: Pixels, quad: impl FnOnce(Bounds<Pixels>) -> PaintQuad + 'static) -> impl IntoElement {
        let mark = self.clone();
        let paint = move |_, (), window: &mut Window, _: &mut App| {
            if let Some(at) = mark.bounds() {
                let thinner = Point::default().apply_along(mark.axis.invert(), |_| thinner * mark.stretch().min(1.));
                let mut quad = quad(Bounds::from_corners(at.origin + thinner, at.bottom_right() - thinner));
                // As a styled box's: a radius over half of it would draw nothing.
                quad.corner_radii = quad.corner_radii.clamp_radii_for_quad_size(quad.bounds.size);
                window.paint_quad(quad);
            }
        };
        // No inset: at a padding's edge it would widen what the items' parent scrolls.
        canvas(|_, _, _| (), paint).absolute().size(px(0.))
    }

    fn bounds(&self) -> Option<Bounds<Pixels>> {
        let items = self.items.borrow();
        if self.rests() {
            return items.first().copied();
        }
        let last = items.len().checked_sub(1)?;
        let corner = |edge: f32, corner: fn(&Bounds<Pixels>) -> Point<Pixels>| {
            let inside = edge.clamp(0., last as f32);
            let at = inside as usize;
            let (from, to, part) = (corner(&items[at]), corner(&items[(at + 1).min(last)]), inside.fract());
            let place = point(from.x + (to.x - from.x) * part, from.y + (to.y - from.y) * part);
            // Past an end item's edge, into the item.
            place.apply_along(self.axis, |along| along + items[at].size.along(self.axis) * (edge - inside))
        };
        let (near, far) = (corner(self.edges[0], |item| item.origin), corner(self.edges[1], Bounds::bottom_right));
        let front = self.edges[usize::from(self.onward)].clamp(0., last as f32) as usize;
        let short = items[front].size.along(self.axis) * LEAST - (far.along(self.axis) - near.along(self.axis));
        let (near, far) = match short > px(0.) {
            true if self.onward => (near.apply_along(self.axis, |near| near - short), far),
            true => (near, far.apply_along(self.axis, |far| far + short)),
            false => (near, far),
        };
        Some(Bounds::from_corners(near, far))
    }
}

#[cfg(test)]
mod tests;
