//! Fork: scrolling by the middle button, as browsers do. A press over what scrolls leaves a mark, and the farther the
//! pointer is from it, the faster the container's glide goes. The window keeps the mark and ends it.

use super::*;
use crate::ScrollCursor;

/// Within this of the mark nothing moves.
const STILL: f32 = 15.;
/// Chromium's curve, in pixels a second.
const SPEED: f32 = 0.008;
const POWER: f32 = 2.2;

/// Owned by the glide it moves: a glide that is over takes it along.
#[derive(Debug)]
pub(crate) struct MiddleScroll {
    mark: Point<Pixels>,
    axes: Point<bool>,
    view: EntityId,
    hitbox: Cell<HitboxId>,
    /// The press that began it is held and led away: its release ends it.
    dragged: Cell<bool>,
    /// The last step moved nothing: the pointer's next move asks for a frame.
    still: Cell<bool>,
}

impl MiddleScroll {
    /// The pointer from the mark, along the axes it moves.
    fn away(&self, pointer: Point<Pixels>) -> Point<f32> {
        let along = |on: bool, away: Pixels| {
            let away = f32::from(away);
            if on && away.abs() > STILL { away } else { 0. }
        };
        let away = pointer - self.mark;
        point(along(self.axes.x, away.x), along(self.axes.y, away.y))
    }

    fn moves(&self, pointer: Point<Pixels>) -> bool {
        self.away(pointer) != Point::default()
    }

    /// How far the offset goes in `secs`; a frame that came late does not leap.
    pub fn travel(&self, pointer: Point<Pixels>, secs: f32) -> Point<Pixels> {
        let secs = secs.min(0.05);
        self.away(pointer)
            .map(|away| px(-away.signum() * SPEED * away.abs().powf(POWER) * secs))
    }

    fn cursor(&self, pointer: Point<Pixels>) -> CursorStyle {
        let up_or_left = |away: f32| (away != 0.).then_some(away < 0.);
        let way = self.away(pointer).map(up_or_left);
        CursorStyle::Scroll(match (way.x, way.y) {
            (None, None) if self.axes.x && self.axes.y => ScrollCursor::All,
            (None, None) if self.axes.x => ScrollCursor::LeftRight,
            (None, None) => ScrollCursor::UpDown,
            (None, Some(true)) => ScrollCursor::Up,
            (None, Some(false)) => ScrollCursor::Down,
            (Some(true), None) => ScrollCursor::Left,
            (Some(false), None) => ScrollCursor::Right,
            (Some(true), Some(true)) => ScrollCursor::UpLeft,
            (Some(false), Some(true)) => ScrollCursor::UpRight,
            (Some(true), Some(false)) => ScrollCursor::DownLeft,
            (Some(false), Some(false)) => ScrollCursor::DownRight,
        })
    }

    pub fn stepped(&self, moved: bool) {
        self.still.set(!moved);
    }

    pub fn is_still(&self) -> bool {
        self.still.get()
    }

    pub fn mounted(&self, hitbox: HitboxId) {
        self.hitbox.set(hitbox);
    }
}

impl Window {
    /// The one under way, while its container is drawn.
    fn drawn_middle_scroll(&self) -> Option<Rc<MiddleScroll>> {
        let run = self.middle_scroll.upgrade()?;
        let hitboxes = &self.rendered_frame.hitboxes;
        let drawn = hitboxes.iter().any(|hitbox| hitbox.id == run.hitbox.get());
        drawn.then_some(run)
    }

    pub(super) fn middle_scroll_cursor(&self) -> Option<CursorStyle> {
        let run = self.drawn_middle_scroll()?;
        Some(run.cursor(self.mouse_position))
    }

    /// Nothing lights up as it goes by under the pointer; the wheel still finds it.
    pub(super) fn unhover_middle_scroll(&mut self) {
        if self.middle_scroll.strong_count() > 0 {
            self.mouse_hit_test.hover_hitbox_count = 0;
        }
    }

    pub(crate) fn is_middle_scroll(&self, run: &Rc<MiddleScroll>) -> bool {
        self.middle_scroll.as_ptr() == Rc::as_ptr(run)
    }

    /// A middle press over the container of `hitbox` in `view`, which can scroll along `axes`.
    pub(crate) fn begin_middle_scroll(
        &mut self,
        mark: Point<Pixels>,
        axes: Point<bool>,
        hitbox: HitboxId,
        view: EntityId,
        cx: &mut App,
    ) -> Option<Rc<MiddleScroll>> {
        if !cx.middle_scroll
            || axes == Point::default()
            || !hitbox.should_handle_scroll(self)
            || cx.has_active_drag()
        {
            return None;
        }
        let run = Rc::new(MiddleScroll {
            mark,
            axes,
            view,
            hitbox: Cell::new(hitbox),
            dragged: Cell::new(false),
            still: Cell::new(true),
        });
        self.middle_scroll = Rc::downgrade(&run);
        self.refresh();
        cx.stop_propagation();
        Some(run)
    }

    pub(super) fn end_middle_scroll(&mut self) {
        if mem::take(&mut self.middle_scroll).upgrade().is_some() {
            self.refresh();
        }
    }

    /// Whether a scroll under way takes `event` for itself. A press, a key, the wheel or the end of a drag ends it.
    pub(super) fn middle_scroll_takes(&mut self, event: &PlatformInput, cx: &mut App) -> bool {
        let Some(run) = self.drawn_middle_scroll() else {
            self.end_middle_scroll();
            return false;
        };
        match event {
            PlatformInput::MouseMove(event) => {
                self.mouse_position = event.position;
                if run.moves(event.position) {
                    if event.pressed_button == Some(MouseButton::Middle) {
                        run.dragged.set(true);
                    }
                    if run.still.take() {
                        cx.notify(run.view);
                    }
                }
                self.reset_cursor_style(cx);
                true
            }
            PlatformInput::MouseUp(event) if event.button == MouseButton::Middle => {
                if run.dragged.get() || run.moves(event.position) {
                    // Not before the release has gone by unhovered: it is no click on what is under it.
                    self.defer(cx, |window, _| window.end_middle_scroll());
                }
                false
            }
            PlatformInput::MouseDown(_) => {
                self.end_middle_scroll();
                true
            }
            PlatformInput::KeyDown(event) => {
                self.end_middle_scroll();
                event.keystroke.key == "escape"
            }
            PlatformInput::Scroll(_) | PlatformInput::Touch(_) => {
                self.end_middle_scroll();
                false
            }
            _ => false,
        }
    }
}
