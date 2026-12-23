//! A popup that takes over from another opened in its place: one box runs from where that one stood to its own, the edge
//! in front first, and what the other showed fades out of it. Plain quads, so every renderer draws it.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    ParentElement, Pixels, Size, Styled, Window,
    base::motion::{Easing, ReducedMotion, Transition, TransitionState},
    div, point,
};

use crate::{motion::full, widgets::surface::EDGE};

const FRONT: Duration = Duration::from_millis(170);
const BACK: Duration = Duration::from_millis(260);
const PACE: Easing = Easing::CubicBezier { x1: 0.2, y1: 0.8, x2: 0.2, y2: 1. };

/// Which popup stands in a place, and how the last change of it goes. The default: none does.
#[derive(Clone, Default)]
pub(crate) struct Stand {
    shown: Option<usize>,
    /// The one it took over from, while that one fades.
    before: Option<usize>,
    /// Where it was drawn last, and what it came out of.
    drawn: Rc<Cell<[Bounds<Pixels>; 2]>>,
    from: [Bounds<Pixels>; 2],
    edges: [TransitionState<f32>; 2],
    /// How clear the rows it shows and those of `before` are, now and as the change found them.
    clear: [f32; 2],
    clear_from: [f32; 2],
}

impl Stand {
    /// This frame `what` stands here, out of `row`. One that takes over mid-way starts from where the box has got to, and
    /// one that comes back from as clear as it still is.
    pub(crate) fn show(&mut self, what: usize, row: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Swap {
        let taken = self.shown.replace(what).filter(|shown| *shown != what);
        if taken.is_some() {
            let [shown, fading] = self.clear;
            let returns = self.before == Some(what);
            // Of the two it takes over from, the one seen better is left to fade.
            let (before, left) = if !returns && fading > shown { (self.before, fading) } else { (taken, shown) };
            self.clear_from = [if returns { fading } else { 0. }, left];
            (self.before, self.from, self.edges) = (before, self.drawn.get(), Default::default());
        }
        let mut edges = [1.; 2];
        if self.before.is_some() {
            for ((edge, state), time) in edges.iter_mut().zip(&self.edges).zip([FRONT, BACK]) {
                let way = Transition::new(if full(cx) { time } else { Duration::ZERO }).easing(PACE).reduced_motion(ReducedMotion::Finish);
                if taken.is_some() {
                    state.sample(0., way.clone(), window, cx);
                }
                *edge = state.sample(1., way, window, cx).value;
            }
            self.before = self.before.filter(|_| edges != [1.; 2]);
        }
        let (come, [shown, fading]) = (edges[0], self.clear_from);
        self.clear = match self.before {
            Some(_) => [shown + (1. - shown) * ((come - 0.25) / 0.75).clamp(0., 1.), fading * (1. - come / 0.6).clamp(0., 1.)],
            None => [1., 0.],
        };
        let swap = Swap { from: self.from[0], out_of: row, edges, clear: self.clear, before: self.before };
        Swap { out_of: swap.between(self.from[1], row), ..swap }
    }

    /// The popup: its `face`, empty, and its `list` in it, which gives it its size; `before`, what it took over from.
    pub(crate) fn popup(&self, swap: Swap, face: AnyElement, list: AnyElement, before: Option<AnyElement>) -> Swapped {
        let fades = |list: AnyElement, opacity: f32| match opacity < 1. {
            true => div().opacity(opacity).child(list).into_any_element(),
            false => list,
        };
        let [shown, fading] = swap.clear;
        let before = before.map(|list| fades(list, fading));
        Swapped { swap, face, list: fades(list, shown), before, drawn: self.drawn.clone() }
    }
}

/// One frame of a popup's taking over.
#[derive(Clone, Copy)]
pub(crate) struct Swap {
    from: Bounds<Pixels>,
    /// What it comes out of now.
    pub(super) out_of: Bounds<Pixels>,
    /// How far the edges in front and those behind have come, 0 to 1.
    edges: [f32; 2],
    clear: [f32; 2],
    pub(crate) before: Option<usize>,
}

impl Swap {
    /// Where the popup that comes to stand at `to` is now.
    pub(super) fn popup(self, to: Bounds<Pixels>) -> Bounds<Pixels> {
        self.between(self.from, to)
    }

    fn between(self, from: Bounds<Pixels>, to: Bounds<Pixels>) -> Bounds<Pixels> {
        let [front, back] = self.edges;
        // On the other side of the menu there is no way that does not cross it.
        if front.min(back) >= 1. || from.left() >= to.right() || from.right() <= to.left() {
            return to;
        }
        let edge = |from: Pixels, to: Pixels, outward: bool| from + (to - from) * if outward { front } else { back };
        let low = |from: Pixels, to: Pixels| edge(from, to, to < from);
        let high = |from: Pixels, to: Pixels| edge(from, to, to > from);
        Bounds::from_corners(
            point(low(from.left(), to.left()), low(from.top(), to.top())),
            point(high(from.right(), to.right()), high(from.bottom(), to.bottom())),
        )
    }
}

pub(crate) struct Swapped {
    swap: Swap,
    face: AnyElement,
    list: AnyElement,
    before: Option<AnyElement>,
    drawn: Rc<Cell<[Bounds<Pixels>; 2]>>,
}

impl Element for Swapped {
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
        (self.list.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        to: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let at = self.swap.popup(to);
        self.drawn.set([at, self.swap.out_of]);
        self.face.prepaint_as_root(at.origin, at.size.map(AvailableSpace::Definite), window, cx);
        window.with_content_mask(Some(inside(at)), |window| {
            if let Some(before) = &mut self.before {
                let room = Size { width: AvailableSpace::MaxContent, height: AvailableSpace::MaxContent };
                window.with_inert(true, |window| before.prepaint_as_root(at.origin, room, window, cx));
            }
            window.with_element_offset(at.origin - to.origin, |window| self.list.prepaint(window, cx));
        });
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
        self.face.paint(window, cx);
        window.with_content_mask(Some(inside(self.drawn.get()[0])), |window| {
            if let Some(before) = &mut self.before {
                window.with_inert(true, |window| before.paint(window, cx));
            }
            self.list.paint(window, cx);
        });
    }
}

/// Within a face's border.
fn inside(face: Bounds<Pixels>) -> ContentMask<Pixels> {
    ContentMask { bounds: face.inset(EDGE) }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Context, Render, px, size};

    use super::*;
    use crate::testing::{app, draw, window_of};

    #[test]
    fn a_box_leads_with_the_edges_that_go_outward_and_never_crosses_to_the_other_side() {
        let (from, to) = (
            Bounds::new(point(px(200.), px(100.)), size(px(180.), px(90.))),
            Bounds::new(point(px(200.), px(132.)), size(px(240.), px(60.))),
        );
        let swap = |edges| Swap { from, out_of: to, edges, clear: [1., 0.], before: Some(0) };
        assert_eq!(swap([0.; 2]).popup(to), from);
        assert_eq!(swap([1.; 2]).popup(to), to);
        let half = swap([0.5, 0.25]).popup(to);
        assert_eq!((half.left(), half.right(), half.top()), (px(200.), px(410.), px(108.)), "its right side leads, its top follows");
        let left = Bounds::new(point(px(-60.), px(132.)), size(px(240.), px(60.)));
        assert_eq!(swap([0.5, 0.25]).popup(left), left);
    }

    #[test]
    fn rows_turned_back_to_go_on_from_as_clear_as_they_are() {
        struct Page {
            what: usize,
            stand: Stand,
        }
        impl Render for Page {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                self.stand.show(self.what, Bounds::default(), window, cx);
                div()
            }
        }
        let mut cx = app();
        let window = window_of(&mut cx, |_| Page { what: 0, stand: Stand::default() });
        let mut shows = |what, millis| {
            let view = window.downcast::<Page>().unwrap();
            view.update(&mut cx, |page, _, cx| (page.what = what, cx.notify())).unwrap();
            draw(&mut cx, window);
            cx.executor().advance_clock(Duration::from_millis(millis));
            view.update(&mut cx, |_, _, cx| cx.notify()).unwrap();
            draw(&mut cx, window);
            view.read_with(&cx, |page, _| page.stand.clear).unwrap()
        };
        assert_eq!(shows(0, 0), [1., 0.]);
        let [coming, going] = shows(1, 20);
        assert!(coming < 0.3 && going > 0.1 && going < 1., "{coming} {going}");
        assert_eq!(shows(0, 0), [going, coming]);
        assert_eq!(shows(0, 1000), [1., 0.]);
        let [_, going] = shows(1, 5);
        assert_eq!(shows(2, 0), [0., going], "passed over, 1 was hardly there: 0 is still what fades");
    }
}
