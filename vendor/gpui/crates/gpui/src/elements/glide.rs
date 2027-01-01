//! Fork: ease wheel lines, or follow the middle button's mark. The mounted scroll owner drives each frame.

use std::rc::Rc;

use gpui_scheduler::Instant;

use crate::{App, HitboxId, MiddleScroll, Pixels, Point, ScrollDelta, Window, WindowId, point, px};

type Offset = Point<Pixels>;

/// Shares a container's existing input state. Only a moving wheel needs storage.
#[derive(Default, Debug)]
pub(super) struct Glide(Option<Box<Motion>>);

// Fork: each axis keeps its own deadline when the other takes another notch.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Travel {
    left: Pixels,
    // Part of `left` already due when a notch arrived between paints.
    pending: Pixels,
    speed: Pixels,
    start: Instant,
    duration: f32,
}

impl Travel {
    fn push(old: Option<Self>, by: Pixels, last: Instant, now: Instant, strength: f32) -> Self {
        let (left, pending, speed) = match old {
            Some(mut t) if t.left.signum() == by.signum() => {
                let due = t.step(t.left, last, now);
                let speed = if due == t.left {
                    by / strength
                } else {
                    t.speed
                };
                (t.left + by, due, speed)
            }
            _ => (by, px(0.), by / strength),
        };
        // Freeze the ramp at input time. Recomputing it as the distance shrinks would stretch the tail.
        let ramp = (((left - pending).abs() - px(120.)) / px(360.)).clamp(0., 1.);
        let duration = (0.200 - 0.100 * ramp) * (strength / 0.120);
        Self {
            left,
            pending,
            speed,
            start: now,
            duration,
        }
    }

    fn step(&mut self, distance: Pixels, last: Instant, now: Instant) -> Pixels {
        if distance.abs() <= self.pending.abs() {
            return distance;
        }
        let left = distance - self.pending;
        let from = last.max(self.start);
        let dt = (now - from).as_secs_f32();
        // A cubic ending at rest overshoots a close edge above an initial slope of three.
        let remaining =
            (self.duration - (from - self.start).as_secs_f32()).min(3. * left / self.speed);
        if dt >= remaining {
            return distance;
        }
        if dt == 0. {
            return self.pending;
        }
        let t = dt / remaining;
        let u = 1. - t;
        let slope = self.speed / left * remaining;
        self.speed = left * (u * (6. * t + slope * (1. - 3. * t)) / remaining);
        let step = self.pending + left * (t * (t * (3. - 2. * t) + slope * u * u));
        if (distance - step).abs() < px(0.5) {
            distance
        } else {
            step
        }
    }
}

#[derive(Debug)]
struct Motion {
    travel: Point<Option<Travel>>,
    last: Instant,
    window: WindowId,
    frame: u64,
    hitbox: Option<HitboxId>,
    /// What says the speed in place of a distance left.
    by: Option<Rc<MiddleScroll>>,
}

impl Motion {
    fn new(by: Option<Rc<MiddleScroll>>, window: &Window, last: Instant) -> Box<Self> {
        Box::new(Self {
            travel: Point::default(),
            last,
            window: window.window_handle().window_id(),
            frame: window.frame_number,
            hitbox: None,
            by,
        })
    }

    // Only a cached replay can keep the previous hitbox across skipped paints.
    fn present(&self, window: &Window, frame: u64) -> bool {
        self.window == window.window_handle().window_id()
            && self
                .by
                .as_ref()
                .is_none_or(|by| window.is_middle_scroll(by))
            && (self.frame >= frame
                || window
                    .rendered_frame
                    .hitboxes
                    .iter()
                    .any(|h| Some(h.id) == self.hitbox))
    }
}

impl Glide {
    pub fn cancel(&mut self) {
        self.0 = None;
    }

    /// Whether it wants the next frame.
    pub fn active(&self) -> bool {
        let still = |motion: &Motion| motion.by.as_ref().is_some_and(|by| by.is_still());
        self.0.as_ref().is_some_and(|motion| !still(motion))
    }

    pub fn follow(&mut self, by: Rc<MiddleScroll>, window: &Window, cx: &App) {
        self.0 = Some(Motion::new(
            Some(by),
            window,
            cx.background_executor().now(),
        ));
    }

    /// A reversed axis drops its old momentum, not the new notch.
    pub fn push(
        &mut self,
        delta: Offset,
        at: Offset,
        max: Offset,
        window: &Window,
        cx: &App,
    ) -> bool {
        if self.0.as_ref().is_some_and(|motion| motion.by.is_some()) {
            self.cancel();
        }
        let now = cx.background_executor().now();
        let (old, last) = self
            .0
            .as_ref()
            .map_or((Point::default(), now), |m| (m.travel, m.last));
        let strength = cx.smooth_wheel().as_secs_f32();
        let add = |old: Option<Travel>, by: Pixels, pos: Pixels, limit: Pixels| {
            if by == px(0.) {
                return old;
            }
            if (by > px(0.) && pos >= px(0.)) || (by < px(0.) && pos <= -limit) {
                return None;
            }
            Some(Travel::push(old, by, last, now, strength))
        };
        let travel = point(
            add(old.x, delta.x, at.x, max.x),
            add(old.y, delta.y, at.y, max.y),
        );
        if travel == Point::default() {
            self.cancel();
            return false;
        }
        self.0
            .get_or_insert_with(|| Motion::new(None, window, now))
            .travel = travel;
        true
    }

    pub fn mounted(&mut self, window: &Window, hitbox: Option<HitboxId>) -> bool {
        let Some(motion) = &mut self.0 else {
            return false;
        };
        if !motion.present(window, window.frame_number.saturating_sub(1)) {
            self.cancel();
            return false;
        }
        motion.frame = window.frame_number;
        motion.hitbox = hitbox;
        if let (Some(by), Some(hitbox)) = (&motion.by, hitbox) {
            by.mounted(hitbox);
        }
        true
    }

    pub fn scheduled(&self, window: &Window, hitbox: HitboxId) -> bool {
        self.0.as_ref().is_some_and(|motion| {
            motion.hitbox == Some(hitbox) && motion.present(window, window.frame_number)
        })
    }

    pub fn step(
        &mut self,
        at: Offset,
        max: Offset,
        estimated: bool,
        window: &Window,
        cx: &App,
    ) -> Offset {
        let Some(motion) = &mut self.0 else { return at };
        let now = cx.background_executor().now();
        let immediate = cx.smooth_wheel().is_zero();
        let dt = (now - motion.last).as_secs_f32();
        let pointer = motion
            .by
            .as_ref()
            .map_or_else(Offset::default, |by| by.travel(window.mouse_position(), dt));
        let advance = |pos: Pixels, travel: &mut Option<Travel>, pointer: Pixels, limit: Pixels| {
            let (left, step) = match travel {
                Some(t) if immediate => (t.left, t.left),
                Some(t) => {
                    // Brake at a real edge without dropping travel before we reach it.
                    let distance = if estimated {
                        t.left
                    } else {
                        t.left.clamp(-limit - pos, -pos)
                    };
                    (t.left, t.step(distance, motion.last, now))
                }
                None if pointer != px(0.) => (pointer, pointer),
                None => return pos,
            };
            let target = pos + left;
            let mut next = pos + step;
            let edge = if left > px(0.) { px(0.) } else { -limit };
            if (next - pos).abs() >= (edge - pos).abs() {
                if !estimated || immediate || (edge - pos).abs() <= px(1.) {
                    *travel = None;
                    return edge;
                }
                // Stay inside a measured row so the next layout extends the known range.
                next = edge - px(left.signum());
            }
            if next == target {
                *travel = None;
            } else if let Some(t) = travel {
                t.left = target - next;
                t.pending = px(0.);
            }
            next
        };
        let next = point(
            advance(at.x, &mut motion.travel.x, pointer.x, max.x),
            advance(at.y, &mut motion.travel.y, pointer.y, max.y),
        );
        motion.last = now;
        if let Some(by) = &motion.by {
            // A frame with no time in it says nothing yet.
            by.stepped(next != at || dt == 0.);
        } else if motion.travel == Point::default() {
            self.cancel();
        }
        next
    }
}

pub(super) fn wanted(delta: &ScrollDelta, cx: &App) -> bool {
    !delta.precise() && !cx.smooth_wheel().is_zero()
}
