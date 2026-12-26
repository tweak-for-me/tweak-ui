//! Fork: ease wheel lines, or follow the middle button's mark. The mounted scroll owner drives each frame.

use std::rc::Rc;

use gpui_scheduler::Instant;

use crate::{App, HitboxId, MiddleScroll, Pixels, Point, ScrollDelta, Window, WindowId, point, px};

type Offset = Point<Pixels>;

/// Shares a container's existing input state. Only a moving wheel needs storage.
#[derive(Default, Debug)]
pub(super) struct Glide(Option<Box<Motion>>);

#[derive(Debug)]
struct Motion {
    left: Offset,
    start: Instant,
    last: Instant,
    window: WindowId,
    frame: u64,
    hitbox: Option<HitboxId>,
    /// What says the speed in place of a distance left.
    by: Option<Rc<MiddleScroll>>,
}

impl Motion {
    fn new(left: Offset, by: Option<Rc<MiddleScroll>>, window: &Window, cx: &App) -> Box<Self> {
        let now = cx.background_executor().now();
        Box::new(Self {
            left,
            start: now,
            last: now,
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
        self.0 = Some(Motion::new(Offset::default(), Some(by), window, cx));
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
        let old = self.0.as_ref().map_or_else(Offset::default, |m| m.left);
        let add = |left: Pixels, by: Pixels, pos: Pixels, limit: Pixels| {
            let sum = if left.signum() == by.signum() || by == px(0.) {
                left + by
            } else {
                by
            };
            if (sum > px(0.) && pos >= px(0.)) || (sum < px(0.) && pos <= -limit) {
                px(0.)
            } else {
                sum
            }
        };
        let left = point(
            add(old.x, delta.x, at.x, max.x),
            add(old.y, delta.y, at.y, max.y),
        );
        if left == Offset::default() {
            self.cancel();
            return false;
        }
        let motion = self
            .0
            .get_or_insert_with(|| Motion::new(left, None, window, cx));
        motion.left = left;
        motion.start = motion.last;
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
        // Cubic ease-out starts at the exponential's speed but has no long tail.
        let duration = 3. * cx.smooth_wheel().as_secs_f32();
        let left = duration - (motion.last - motion.start).as_secs_f32();
        let dt = (now - motion.last).as_secs_f32();
        if let Some(by) = &motion.by {
            motion.left = by.travel(window.mouse_position(), dt);
        }
        let share = if motion.by.is_some() || dt >= left {
            1.
        } else {
            1. - (1. - dt / left).powi(3)
        };
        // Measured content can grow on the next frame. Clamp the step, not the destination.
        let advance = |pos: Pixels, left: &mut Pixels, limit: Pixels| {
            if *left == px(0.) {
                return pos;
            }
            let target = pos + *left;
            let mut next = pos + *left * share;
            if (target - next).abs() < px(0.5) {
                next = target;
            }
            let edge = if *left > px(0.) { px(0.) } else { -limit };
            if (next - pos).abs() >= (edge - pos).abs() {
                if !estimated || duration == 0. || (edge - pos).abs() <= px(1.) {
                    *left = px(0.);
                    return edge;
                }
                // Stay inside a measured row so the next layout extends the known range.
                next = edge - px(left.signum());
            }
            *left = target - next;
            next
        };
        let next = point(
            advance(at.x, &mut motion.left.x, max.x),
            advance(at.y, &mut motion.left.y, max.y),
        );
        motion.last = now;
        if let Some(by) = &motion.by {
            // A frame with no time in it says nothing yet.
            by.stepped(next != at || dt == 0.);
        } else if motion.left == Offset::default() {
            self.cancel();
        }
        next
    }
}

pub(super) fn wanted(delta: &ScrollDelta, cx: &App) -> bool {
    !delta.precise() && !cx.smooth_wheel().is_zero()
}
