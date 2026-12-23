//! Pages that take one another's place: the new one comes in from the side it stands on among them, and the old one,
//! by now only a picture of itself (`Window::picture`), goes off the other.

use std::{hash::Hash, time::Duration};

use gpui_kit::{
    Along, AnyElement, App, Axis, Bounds, ContentMask, Element, ElementId, Entity, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Picture, Pixels, Point, RenderOnce, Window,
    base::motion::{Easing, ReducedMotion, Transition, TransitionState},
    px,
};

use crate::motion::{full, smooth};

/// How long a page's whole length takes, and a step of it.
const WHOLE: Duration = Duration::from_millis(380);
const STEP: Duration = Duration::from_millis(240);

struct Held {
    page: u64,
    at: usize,
    /// The new one stands after the old one.
    onward: bool,
    old: Option<Picture>,
    way: TransitionState<f32>,
    /// How far from its place the page was drawn last, and the old one when it was turned away.
    drawn: Pixels,
    from: Pixels,
    /// Across the way, from the place to where the old page stood: a shorter page may pull its scroll back.
    aside: Option<Pixels>,
}

/// The page shown in the place `id`: the `at`th of those that follow one another along an axis.
#[derive(IntoElement)]
pub struct Pages {
    id: ElementId,
    page: u64,
    at: usize,
    axis: Axis,
    step: Option<Pixels>,
    content: AnyElement,
}

/// `content`, laid out as if it stood alone. A change of `at` turns to another page: one follows the other by all of
/// its length. Pages in a scroll area move with it, not in it: the area is the content.
pub fn pages(id: impl Into<ElementId>, at: usize, axis: Axis, content: impl IntoElement) -> Pages {
    Pages { id: id.into(), page: at as u64, at, axis, step: None, content: content.into_any_element() }
}

impl Pages {
    /// What tells the page from another, where its place does not: `at` then says only which way it is turned.
    pub fn of(mut self, page: &impl Hash) -> Self {
        self.page = gpui_kit::hash(page);
        self
    }

    /// A step of this length only, one page fading into the other: for pages that are leafed through, or come in parts.
    pub fn by(mut self, step: Pixels) -> Self {
        self.step = Some(step);
        self
    }
}

impl RenderOnce for Pages {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, page, at, axis, step, content } = self;
        let held = window.use_keyed_state((id.clone(), "pages"), cx, |_, _| Held {
            page,
            at,
            onward: true,
            old: None,
            way: TransitionState::default(),
            drawn: px(0.),
            from: px(0.),
            aside: None,
        });
        let place = held.entity_id();
        let time = if step.is_some() { STEP } else { WHOLE };
        let way =
            Transition::new(if full(cx) { time } else { Duration::ZERO }).easing(Easing::Linear).reduced_motion(ReducedMotion::Finish);
        let turn = held.update(cx, |held, cx| {
            if held.page != page {
                // Leafed through faster than they turn, pages change on the way of the first one.
                let early = held.old.is_some() && held.way.sample(1., way.clone(), window, cx).value < 0.5;
                if !early {
                    (held.old, held.onward, held.way) = (window.picture(place), at > held.at, TransitionState::default());
                    (held.from, held.aside) = (held.drawn, None);
                    held.way.sample(0., way.clone(), window, cx);
                }
                held.page = page;
            }
            held.at = at;
            let t = if held.old.is_some() { held.way.sample(1., way, window, cx).value } else { 1. };
            if t >= 1. {
                held.old = None;
            }
            held.old.clone().map(|old| Turn { old, t, onward: held.onward, from: held.from, step })
        });
        Turned { id, held, axis, turn, content }
    }
}

/// One frame of a page's turning.
struct Turn {
    old: Picture,
    /// 0 to 1, evenly.
    t: f32,
    onward: bool,
    /// How far from its place the old page set out: it was turned away on its way in.
    from: Pixels,
    /// `None`: by the page's length.
    step: Option<Pixels>,
}

impl Turn {
    /// How far along `axis` the old page and the new one are from their place `at`: a step apart, else edge to edge,
    /// whatever their lengths.
    fn offsets(&self, at: Bounds<Pixels>, axis: Axis) -> [Pixels; 2] {
        let (way, first) = if self.onward { (1., self.old.bounds()) } else { (-1., at) };
        // One turned away on its way in lacks what its place cut off: the next follows what is there.
        let cut = (self.from * way).max(px(0.));
        let apart = self.step.unwrap_or_else(|| first.size.along(axis) - cut) * way;
        let left = (1. - self.t).powi(if self.step.is_some() { 3 } else { 4 });
        let old = self.from * left - apart * (1. - left);
        [old, old + apart]
    }

    /// The old page is gone before the new one is all there: two texts over each other read as none.
    fn opacities(&self) -> [f32; 2] {
        if self.step.is_none() {
            return [1.; 2];
        }
        [1. - smooth(self.t / 0.45), smooth((self.t - 0.15) / 0.65)]
    }
}

struct Turned {
    id: ElementId,
    held: Entity<Held>,
    axis: Axis,
    turn: Option<Turn>,
    content: AnyElement,
}

impl Turned {
    /// Cut along the way only: a shadow at the page's sides stays whole.
    fn mask(&self, at: Bounds<Pixels>, window: &Window) -> Option<ContentMask<Pixels>> {
        self.turn.as_ref()?;
        let mut bounds = window.content_mask().bounds;
        match self.axis {
            Axis::Horizontal => (bounds.origin.x, bounds.size.width) = (at.origin.x, at.size.width),
            Axis::Vertical => (bounds.origin.y, bounds.size.height) = (at.origin.y, at.size.height),
        }
        Some(ContentMask { bounds })
    }

    fn fade(&self) -> Option<f32> {
        self.turn.as_ref().map(|turn| turn.opacities()[1])
    }

    /// How far the old page and the new one are from their place, in whole device pixels: text between them would swim.
    fn offsets(&self, at: Bounds<Pixels>, window: &Window) -> [Point<Pixels>; 2] {
        let scale = window.scale_factor();
        let offsets = self.turn.as_ref().map_or([px(0.); 2], |turn| turn.offsets(at, self.axis));
        offsets.map(|along| Point::default().apply_along(self.axis, |_| px((along.as_f32() * scale).round() / scale)))
    }
}

impl Element for Turned {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        (self.content.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        at: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let offset = self.offsets(at, window)[1];
        window.with_content_mask(self.mask(at, window), |window| {
            window.with_element_offset(offset, |window| {
                window.with_element_opacity(self.fade(), |window| self.content.prepaint(window, cx));
            });
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        at: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let [old, new] = self.offsets(at, window);
        let across = self.axis.invert();
        let aside = self.held.update(cx, |held, _| {
            held.drawn = new.along(self.axis);
            let stood = self.turn.as_ref()?.old.bounds().origin - at.origin;
            Some(*held.aside.get_or_insert(stood.along(across)))
        });
        window.with_content_mask(self.mask(at, window), |window| {
            if let Some((turn, aside)) = self.turn.as_ref().zip(aside) {
                let to = (at.origin + old).apply_along(across, |along| along + aside);
                // What it had scrolled past stays under what stands before the place now.
                let mask = window.content_mask().bounds;
                let mask = Bounds::from_corners(mask.origin.max(&at.origin), mask.bottom_right());
                window.with_content_mask((aside < px(0.)).then_some(ContentMask { bounds: mask }), |window| {
                    window.paint_picture(&turn.old, to, turn.opacities()[0]);
                });
            }
            // Without the old page: one turned away on its way in goes alone.
            window.with_picture(self.held.entity_id(), at + new, |window| {
                window.with_element_opacity(self.fade(), |window| self.content.paint(window, cx));
            });
        });
    }
}

#[cfg(test)]
mod tests;
