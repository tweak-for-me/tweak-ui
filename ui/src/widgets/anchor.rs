//! What a tour points at: an element wrapped in an anchor tells its window's runner where it is, while it is the target.
//! A `spot` points the user at one the same way: a search's find.

use std::{
    cell::RefCell,
    collections::HashMap,
    mem,
    panic::Location,
    rc::{Rc, Weak},
    time::Duration,
};

use gpui_kit::{
    AnyElement, App, BorrowAppContext, Bounds, Context, Corners, Element, ElementId, FocusHandle, Global, GlobalElementId,
    InspectorElementId, InteractiveElement, Interactivity, IntoElement, LayoutId, ParentElement, Pixels, StatefulInteractiveElement,
    StyleRefinement, Styled, Window, WindowId, fill, point,
};
use web_time::Instant;

use super::Callback;
use crate::{Motion, Radius, tokens};

/// How long a spot stays washed whole, then how long it fades.
const SPOT_HOLD: Duration = Duration::from_millis(700);
const SPOT_FADE: Duration = Duration::from_millis(500);
/// How far a spot's wash reaches past it, across and down, in spacing units.
const SPOT_PAD: (f32, f32) = (3., 1.);

/// A name the app declares as a const; `item` tells a list's rows or a select's options apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Anchor {
    name: &'static str,
    item: Option<usize>,
}

impl Anchor {
    pub const fn new(name: &'static str) -> Self {
        Self { name, item: None }
    }

    pub const fn item(self, item: usize) -> Self {
        Self { item: Some(item), ..self }
    }
}

/// A window's target: its runner names it, its anchor fills in where it is.
#[derive(Default)]
pub struct Target {
    pub anchor: Option<Anchor>,
    /// Scrolled into view once, when found.
    pub reveal: bool,
    /// Where it was drawn since the runner took it, in sight; the focus handles in it.
    pub found: Option<Bounds<Pixels>>,
    pub focus: Vec<FocusHandle>,
    /// What the runner drew: bounds found elsewhere ask for a frame more.
    pub drawn: Option<Bounds<Pixels>>,
    /// Called after a press with the focus in it has done its work.
    pub pressed: Option<Callback>,
    /// A blocking step's: no control but the target's and the tip's acts.
    pub blocks: bool,
    pub tip: Vec<FocusHandle>,
}

impl Target {
    pub fn focused(&self, window: &Window, cx: &App) -> bool {
        self.focus.iter().any(|focus| focus.contains_focused(window, cx))
    }

    /// Where the keys enter it: its tab stop, a list's current row, else its first handle.
    pub fn entry(&self) -> Option<&FocusHandle> {
        self.focus.iter().find(|focus| focus.tab_stop).or(self.focus.first())
    }
}

#[derive(Default)]
struct Targets {
    windows: HashMap<WindowId, Rc<RefCell<Target>>>,
    active: bool,
    /// Each window's spot, while its `Spotted` is kept.
    spots: HashMap<WindowId, Weak<RefCell<SpotState>>>,
}

/// `anchor` pointed out to the user: scrolled into view once drawn, then washed in the accent for a moment. It lasts while
/// kept; the window's next spot replaces it.
pub struct Spotted {
    _state: Rc<RefCell<SpotState>>,
}

struct SpotState {
    anchor: Anchor,
    /// When it was first drawn: the wash's clock, and its one reveal done.
    since: Option<Instant>,
}

/// Spots `anchor` in `window` from its next frame, apart from any tour's target.
pub fn spot(anchor: Anchor, window: &mut Window, cx: &mut App) -> Spotted {
    let spotted = Rc::new(RefCell::new(SpotState { anchor, since: None }));
    let spots = &mut cx.default_global::<Targets>().spots;
    // A closed window's spot is gone with it.
    spots.retain(|_, spot| spot.strong_count() > 0);
    spots.insert(window.window_handle().window_id(), Rc::downgrade(&spotted));
    window.refresh();
    Spotted { _state: spotted }
}

fn spotted(anchor: Anchor, window: &Window, cx: &App) -> Option<Rc<RefCell<SpotState>>> {
    let spots = &cx.try_global::<Targets>()?.spots;
    let spotted = spots.get(&window.window_handle().window_id())?.upgrade()?;
    let named = spotted.borrow().anchor == anchor;
    named.then_some(spotted)
}

/// The wash's strength (0 to 1) as `spotted` is drawn at `bounds`, `None` once it faded; scrolls it into view the first
/// time, after its children asked for theirs (a focused one), as the window keeps the last ask. Motion `none` ends it at
/// once instead of fading.
fn wash(spotted: &mut SpotState, bounds: Bounds<Pixels>, window: &mut Window, cx: &App) -> Option<f32> {
    let since = spotted.since.get_or_insert_with(|| {
        window.request_autoscroll(bounds);
        Instant::now()
    });
    let fading = since.elapsed().checked_sub(SPOT_HOLD);
    let strength = match fading {
        None => 1.,
        Some(_) if tokens(cx).motion == Motion::None => 0.,
        Some(fading) => 1. - fading.as_secs_f32() / SPOT_FADE.as_secs_f32(),
    };
    (strength > 0.).then(|| {
        window.request_animation_frame();
        strength
    })
}

impl Global for Targets {}

impl Targets {
    fn sync(&mut self) {
        self.active = self.windows.values().any(|target| {
            let target = target.borrow();
            target.anchor.is_some() || target.blocks
        });
    }
}

/// The window's target, for its one runner `cx`, until it is released.
pub fn target<T: 'static>(window: &Window, cx: &mut Context<T>) -> Rc<RefCell<Target>> {
    let (id, target) = (window.window_handle().window_id(), Rc::default());
    let targets = cx.default_global::<Targets>();
    targets.windows.insert(id, Rc::clone(&target));
    targets.sync();
    cx.on_release(move |_, cx| {
        let targets = cx.default_global::<Targets>();
        targets.windows.remove(&id);
        targets.sync();
    })
    .detach();
    target
}

/// Recomputes whether any window has an active tour target or blocking step.
pub fn sync(cx: &mut App) {
    if cx.has_global::<Targets>() {
        cx.update_global::<Targets, _>(|targets, _| targets.sync());
    }
}

fn of(window: &Window, cx: &App) -> Option<Rc<RefCell<Target>>> {
    let targets = cx.try_global::<Targets>()?;
    if !targets.active {
        return None;
    }
    targets.windows.get(&window.window_handle().window_id()).cloned()
}

/// `press`, a control's work, then the runner told if the focus was in its target before: a pick moves it on.
pub(super) fn pressing(window: &mut Window, cx: &mut App, press: impl FnOnce(&mut Window, &mut App)) {
    let mut pressed = None;
    if let Some(target) = of(window, cx) {
        let target = target.borrow();
        let inside = target.focused(window, cx);
        // Assistive tech reaches what the walls hide; its Click focuses the control first.
        if target.blocks && !inside && !target.tip.iter().any(|focus| focus.contains_focused(window, cx)) {
            return;
        }
        pressed = target.pressed.clone().filter(|_| inside);
    }
    press(window, cx);
    if let Some(pressed) = pressed {
        pressed(window, cx);
    }
}

pub fn anchor<E: IntoElement>(anchor: Anchor, element: E) -> Anchored<E> {
    Anchored { anchor, element }
}

/// `element` anchored if `anchor` is set, else as it is.
pub fn anchor_if(anchor: Option<Anchor>, element: impl IntoElement) -> AnyElement {
    match anchor {
        Some(at) => self::anchor(at, element).into_any_element(),
        None => element.into_any_element(),
    }
}

/// An element and the anchor it answers to: no node of its own, so what GPUI gives the element (style, handlers, `.tip(..)`)
/// goes on through it to the element, as long as the element has it.
pub struct Anchored<E = AnyElement> {
    anchor: Anchor,
    element: E,
}

impl<E: Styled> Styled for Anchored<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.element.style()
    }
}

impl<E: InteractiveElement> InteractiveElement for Anchored<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.element.interactivity()
    }
}

impl<E: StatefulInteractiveElement> StatefulInteractiveElement for Anchored<E> {}

impl<E: ParentElement> ParentElement for Anchored<E> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.element.extend(elements);
    }
}

impl<E: IntoElement> IntoElement for Anchored<E> {
    type Element = AnchorNode;

    fn into_element(self) -> AnchorNode {
        AnchorNode { anchor: self.anchor, element: self.element.into_any_element() }
    }
}

/// What an `Anchored` draws.
pub struct AnchorNode {
    anchor: Anchor,
    element: AnyElement,
}

impl Element for AnchorNode {
    type RequestLayoutState = ();
    /// A spot's wash.
    type PrepaintState = Option<f32>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.element.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<f32> {
        let washed = |window: &mut Window, cx: &App| {
            spotted(self.anchor, window, cx).and_then(|spotted| wash(&mut spotted.borrow_mut(), bounds, window, cx))
        };
        let target = cx.try_global::<Targets>().and_then(|targets| {
            if !targets.active {
                return None;
            }
            let target = targets.windows.get(&window.window_handle().window_id())?;
            (target.borrow().anchor == Some(self.anchor)).then(|| Rc::clone(target))
        });
        let Some(target) = target else {
            self.element.prepaint(window, cx);
            return washed(window, cx);
        };
        let (_, focus) = window.capture_focus(cx, |window, cx| self.element.prepaint(window, cx));
        let mut target = target.borrow_mut();
        if mem::take(&mut target.reveal) {
            window.request_autoscroll(bounds);
        }
        let shown = Some(bounds.intersect(&window.content_mask().bounds)).filter(|shown| !shown.is_empty());
        if shown != target.drawn {
            window.request_animation_frame();
        }
        (target.found, target.focus) = (shown, focus);
        washed(window, cx)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        washed: &mut Option<f32>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(strength) = *washed {
            let tk = tokens(cx);
            // Past its edges: a row's text starts at them, and a wash that hugs it looks cramped.
            let (x, y) = (tk.u(SPOT_PAD.0), tk.u(SPOT_PAD.1));
            let wash = Bounds::from_corners(point(bounds.left() - x, bounds.top() - y), point(bounds.right() + x, bounds.bottom() + y));
            let corners = Corners::all(tk.radius(Radius::Lg)).clamp_radii_for_quad_size(wash.size);
            window.paint_quad(fill(wash, tk.color.accent.soft.opacity(strength)).corner_radii(corners));
        }
        self.element.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::Empty;

    use super::*;
    use crate::testing::{app, window_of};

    #[test]
    fn a_spot_names_only_its_anchor_and_ends_when_dropped_or_replaced() {
        let mut cx = app();
        let window = window_of(&mut cx, |_| Empty);
        window
            .update(&mut cx, |_, window, cx| {
                let (a, b) = (Anchor::new("a"), Anchor::new("b"));
                let first = spot(a, window, cx);
                assert!(spotted(a, window, cx).is_some());
                assert!(spotted(b, window, cx).is_none());
                let second = spot(b, window, cx);
                assert!(spotted(a, window, cx).is_none(), "replaced");
                drop((first, second));
                assert!(spotted(b, window, cx).is_none(), "dropped");
            })
            .unwrap();
    }
}
