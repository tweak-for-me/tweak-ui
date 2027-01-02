//! Where a popup over an element goes: beside it, on the side it prefers, flipped to the opposite one and shifted into
//! the window when it does not fit (gpui-base's `Positioner`). A popup is placed before its trigger is drawn again, so it
//! goes by where the trigger was a frame ago: a trigger that moves is followed a frame late.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{
    Along, AnyElement, App, Axis, Bounds, Deferred, Div, Element, ElementId, Entity, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Stateful, Window,
    base::{Align, ElementExt, Positioner},
    div, px,
};

use super::{
    Callback,
    side::Side,
    surface::{nose_room, overlay, pop_toward},
};
use crate::tokens;

/// Between the window's edge and a popup.
pub(crate) const MARGIN: Pixels = px(8.);
/// Between a nose's tip and what it points at.
const AIR: f32 = 2.;

/// The most a popup shows before it scrolls: all of it where the window has the room.
pub(crate) fn room(window: &Window) -> Pixels {
    window.viewport_size().height - MARGIN * 2.
}

/// `content` over the page, `gap` off `target`.
pub(crate) fn beside(target: Bounds<Pixels>, side: Side, align: Align, gap: Pixels, content: impl IntoElement) -> Deferred {
    overlay(positioner(target, side, align, gap).occlude().child(content))
}

/// The place `beside` puts a popup, for one that comes and goes (`Entrance`).
pub(crate) fn positioner(target: Bounds<Pixels>, side: Side, align: Align, gap: Pixels) -> Positioner {
    Positioner::side(target).placement(side.placement()).align(align).offset(gap).margin(MARGIN)
}

/// A `pop_toward` for a popup beside `target`, and the gap to leave.
pub(crate) fn pop_beside(target: Bounds<Pixels>, cx: &App) -> (Div, Pixels) {
    let (pop, gap) = pop_toward(target, cx);
    (pop, if tokens(cx).nose { gap + tokens(cx).px(AIR) } else { gap })
}

/// What to place a popup with a nose by, for one aligned to `target`'s start or end: as wide as the nose needs to stand
/// on the middle of a `target` smaller than a corner and half a nose.
pub(crate) fn nosed(target: Bounds<Pixels>, side: Side, cx: &App) -> Bounds<Pixels> {
    let axis = if side.vertical() { Axis::Horizontal } else { Axis::Vertical };
    let short = nose_room(cx) - target.size.along(axis) / 2.;
    if !tokens(cx).nose || short <= px(0.) {
        return target;
    }
    let origin = target.origin.apply_along(axis, |at| at - short);
    Bounds { origin, size: target.size.apply_along(axis, |length| length + short * 2.) }
}

/// Where a trigger was drawn last: none until it has been.
#[derive(Default)]
pub(crate) struct Seen(Option<Bounds<Pixels>>);

impl Seen {
    pub(crate) fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.0
    }
}

pub(crate) fn seen(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Seen> {
    window.use_keyed_state((id.clone(), "seen"), cx, |_, _| Seen::default())
}

/// The trigger's prepaint: notes where it is, and repaints the first time, for a popup that is already open to find it.
/// `away` is given while the popup is open: it repaints as the trigger moves (a scroll), for the popup to follow, and
/// closes it once the trigger is scrolled out of sight, as a popup left over it would still take clicks.
pub(crate) fn watch(seen: &Entity<Seen>, away: Option<Callback>) -> impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static {
    let seen = seen.clone();
    move |bounds, window, cx| {
        let before = seen.update(cx, |seen, _| seen.0.replace(bounds));
        if before.is_none() || (away.is_some() && before != Some(bounds)) {
            // Not in a draw: a notify there would not repaint.
            let seen = seen.clone();
            window.defer(cx, move |_, cx| seen.update(cx, |_, cx| cx.notify()));
        }
        if let Some(away) = away.clone().filter(|_| !window.content_mask().bounds.intersects(&bounds)) {
            window.defer(cx, move |window, cx| away(window, cx));
        }
    }
}

thread_local! {
    /// The popup whose content is being made (`Over::building`).
    static BUILDING: RefCell<Option<Over>> = const { RefCell::new(None) };
}

/// Where a popup and the one it opens beside itself were drawn last, and the popups opened from its content, for a press
/// on any of them not to be one outside its trigger, which holds them.
#[derive(Clone, Default)]
pub(crate) struct Over(Rc<Marks>);

#[derive(Default)]
struct Marks {
    own: [Cell<Bounds<Pixels>>; 2],
    /// Drawn this frame: a popup's `Over` is made with each frame, or holds none.
    nested: RefCell<Vec<Bounds<Pixels>>>,
    /// The popup it was opened from: what is drawn here is part of that one too.
    outer: RefCell<Option<Over>>,
    /// It is closed, and drawn on its way back.
    leaving: Cell<bool>,
}

impl Over {
    /// Opened from `outer`'s content (`enclosing`), or from none. `leaving`, it is no part of that one any more, and what
    /// is made in its own content goes back with it (`Entrance`).
    pub(crate) fn opened_from(&self, outer: Option<Over>, leaving: bool) {
        *self.0.outer.borrow_mut() = outer.filter(|_| !leaving);
        self.0.leaving.set(leaving);
    }

    /// `build` makes this popup's content: a popup made there is part of it (`enclosing`).
    fn building<R>(&self, build: impl FnOnce() -> R) -> R {
        let outer = BUILDING.with(|building| building.replace(Some(self.clone())));
        let built = build();
        BUILDING.with(|building| *building.borrow_mut() = outer);
        built
    }

    /// The popup whose content is being made now, for a popup made in it to take its place there.
    pub(crate) fn enclosing() -> Option<Over> {
        BUILDING.with(|building| building.borrow().clone())
    }

    pub(crate) fn is_leaving(&self) -> bool {
        self.0.leaving.get()
    }

    /// The popup whose content is being made now is closed.
    pub(crate) fn goes_back() -> bool {
        Self::enclosing().is_some_and(|outer| outer.is_leaving())
    }

    /// What `build` makes as this popup's content: what a component in it makes as it renders, at its layout or a cached
    /// view at its prepaint, is part of it too.
    pub(crate) fn content<E: IntoElement>(&self, build: impl FnOnce() -> E) -> Content {
        Content { over: self.clone(), child: self.building(build).into_any_element() }
    }

    pub(crate) fn bounds(&self) -> Bounds<Pixels> {
        self.0.own[0].get()
    }

    /// `popup` in a box that notes where it is drawn.
    pub(crate) fn mark(&self, popup: impl IntoElement) -> Div {
        self.note(0, popup)
    }

    /// `popup` the marked one opens beside itself, noted the same way.
    pub(crate) fn mark_beside(&self, popup: impl IntoElement) -> Div {
        self.note(1, popup)
    }

    /// The beside popup is gone: a press where it was is outside again.
    pub(crate) fn clear_beside(&self) {
        self.0.own[1].set(Bounds::default());
    }

    fn note(&self, slot: usize, popup: impl IntoElement) -> Div {
        let this = self.clone();
        div().child(popup).on_prepaint(move |bounds, _, _| {
            this.0.own[slot].set(bounds);
            if let Some(outer) = &*this.0.outer.borrow() {
                outer.hold(bounds);
            }
        })
    }

    /// `bounds` were drawn from this popup's content: part of it, and of the one it was opened from.
    fn hold(&self, bounds: Bounds<Pixels>) {
        self.0.nested.borrow_mut().push(bounds);
        if let Some(outer) = &*self.0.outer.borrow() {
            outer.hold(bounds);
        }
    }

    /// `trigger`, closing on a press that is on neither it nor a marked popup.
    pub(crate) fn outside(&self, trigger: Stateful<Div>, close: Callback) -> Stateful<Div> {
        let this = self.0.clone();
        trigger.on_mouse_down_out(move |event, window, cx| {
            let on = |bounds: &Bounds<Pixels>| bounds.contains(&event.position);
            if !this.own.iter().any(|cell| on(&cell.get())) && !this.nested.borrow().iter().any(on) {
                close(window, cx);
            }
        })
    }
}

/// A popup's content (`Over::content`).
pub(crate) struct Content {
    over: Over,
    child: AnyElement,
}

impl Element for Content {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let Self { over, child } = self;
        (over.building(|| child.request_layout(window, cx)), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Self { over, child } = self;
        over.building(|| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{AppContext, Context, Corners, Render, Styled, point, size};
    use tweak_theme::{Knobs, Surface};

    use super::*;
    use crate::{
        Radius,
        testing::{app, draw, set_knobs, window_of},
    };

    #[test]
    fn a_pop_aligned_to_a_small_trigger_reaches_past_it_for_its_nose_to_stand_on_its_middle() {
        let cx = app();
        let small = Bounds::new(point(px(400.), px(100.)), size(px(24.), px(24.)));
        let wide = Bounds::new(small.origin, size(px(200.), px(24.)));
        for (radius, surface) in [(0., Surface::Flat), (16., Surface::Flat), (16., Surface::Glass)] {
            cx.update(|cx| {
                set_knobs(cx, Knobs { radius, surface, ..Knobs::default() });
                let place = nosed(small, Side::Bottom, cx);
                assert_eq!((place.top(), place.bottom()), (small.top(), small.bottom()));
                let corners = Corners::all(tokens(cx).radius(Radius::Lg));
                let nose = pop_beside(small, cx).0.style().nose.unwrap();
                for left in [place.left(), place.right() - px(300.)] {
                    let body = Bounds::new(point(left, px(136.)), size(px(300.), px(80.)));
                    let at = left + px(nose.shape(body, corners).at);
                    assert!((at - small.center().x).abs() < px(0.01), "{radius} {surface:?}: {at:?}");
                }
                assert_eq!(nosed(wide, Side::Bottom, cx), wide);
            });
        }
    }

    /// A trigger `x` px in, its popup open or not.
    struct Trigger {
        seen: Entity<Seen>,
        x: Rc<Cell<f32>>,
        open: bool,
    }

    impl Render for Trigger {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let away = self.open.then(|| Rc::new(|_: &mut Window, _: &mut App| {}) as Callback);
            div().child(div().ml(px(self.x.get())).size(px(20.)).on_prepaint(watch(&self.seen, away)))
        }
    }

    /// How many repaints `watch` asked for: drawn, then moved and drawn again.
    fn repaints(open: bool) -> usize {
        let mut cx = app();
        let (seen, x, asked) = (cx.new(|_| Seen::default()), Rc::new(Cell::new(0.)), Rc::new(Cell::new(0)));
        let counted = asked.clone();
        cx.update(|cx| cx.observe(&seen, move |_, _| counted.set(counted.get() + 1)).detach());
        let window = window_of(&mut cx, {
            let (seen, x) = (seen.clone(), x.clone());
            move |_| Trigger { seen, x, open }
        });
        draw(&mut cx, window);
        x.set(30.);
        cx.update_window(window, |_, window, _| window.refresh()).unwrap();
        draw(&mut cx, window);
        cx.run_until_parked();
        asked.get()
    }

    #[test]
    fn an_open_popups_trigger_that_moves_asks_for_a_frame_and_a_closed_ones_only_the_first() {
        assert_eq!(repaints(true), 2);
        assert_eq!(repaints(false), 1);
    }
}
