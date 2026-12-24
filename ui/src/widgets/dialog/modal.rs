//! A view over the page that its caller keeps and draws itself, a map or a viewer: it dims the page and comes and goes as
//! a dialog does. The stack, the focus and Escape are a dialog's (`host`); here they stay the caller's.

use std::{mem, rc::Rc};

use gpui_kit::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, Role as Aria, SharedString,
    Styled, Window, div, prelude::*, px,
};

use super::host::{MODAL, MODAL_SCRIM, dim, layer};
use crate::{
    motion::present,
    widgets::{Callback, entrance::Entrance, place::Over, pop},
};

#[derive(IntoElement)]
pub struct Modal {
    id: ElementId,
    name: SharedString,
    open: bool,
    content: AnyElement,
    from: Option<Bounds<Pixels>>,
    inset: Pixels,
    square: bool,
    close: Option<Callback>,
    gone: Option<Callback>,
}

/// `content` over the window while `open`, and on its way back after; `name` is for assistive tech. Draw it closed too,
/// or it has no way back.
pub fn modal(id: impl Into<ElementId>, name: impl Into<SharedString>, open: bool, content: impl IntoElement) -> Modal {
    Modal {
        id: id.into(),
        name: name.into(),
        open,
        content: content.into_any_element(),
        from: None,
        inset: px(0.),
        square: false,
        close: None,
        gone: None,
    }
}

impl Modal {
    /// What it comes out of, whole: `Window::clicked_on` as it was opened. None, it wells up in its middle.
    pub fn out_of(mut self, from: Option<Bounds<Pixels>>) -> Self {
        self.from = from;
        self
    }

    /// Between it and the window's edges.
    pub fn inset(mut self, inset: Pixels) -> Self {
        self.inset = inset;
        self
    }

    /// No rounding, for content that only a rectangle clips.
    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    /// A press beside it.
    pub fn on_close(mut self, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Rc::new(close));
        self
    }

    /// It is not drawn, once each time: what only its content needs can go.
    pub fn on_gone(mut self, gone: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.gone = Some(Rc::new(gone));
        self
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, open, content, from, inset, square, close, gone } = self;
        let way = window.use_keyed_state((id.clone(), "way"), cx, |_, _| (true, from));
        // Opened again on its way back, it still goes by what it came out of.
        let from = way.update(cx, |(drawn, kept), _| {
            if !*drawn {
                *kept = from;
            }
            *kept
        });
        let entrance = Entrance::of_dialog(id.clone(), open, from, window, cx);
        let entrance = if square { entrance.square() } else { entrance };
        let scrim = present((id.clone(), "scrim"), open, window, cx);
        let was = way.update(cx, |(drawn, _), _| mem::replace(drawn, entrance.shows()));
        if let Some(gone) = gone.filter(|_| was && !entrance.shows()) {
            window.defer(cx, move |window, cx| gone(window, cx));
        }

        let viewport = window.viewport_size();
        let scrim = scrim.should_render().then(|| {
            let shade = div().size_full().bg(dim(cx)).opacity(scrim.progress);
            // Its own element: a press held as it closes goes with it.
            let beside = open.then(|| div().id((id.clone(), "beside")).size_full().occlude());
            let beside = beside.map(|beside| beside.when_some(close, |it, close| it.on_click(move |_, window, cx| close(window, cx))));
            layer(MODAL_SCRIM, viewport, px(0.), None, shade.children(beside))
        });
        let face = entrance.shows().then(|| {
            let over = Over::default();
            over.opened_from(None, entrance.leaving());
            let face = pop(cx)
                .when(square, |face| face.rounded_none())
                .id((id, "face"))
                .role(Aria::Dialog)
                .aria_label(name)
                .occlude()
                .size_full()
                .overflow_hidden()
                .opacity(entrance.opacity())
                .child(over.content(|| content));
            layer(MODAL, viewport, inset, None, entrance.draws(face))
        });
        div().absolute().children(scrim).children(face)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, time::Duration};

    use gpui_kit::{AnyWindowHandle, Context, Render, TestAppContext, size};
    use tweak_theme::{Knobs, Motion};

    use super::*;
    use crate::testing::{app, click, draw, set_knobs, window_of};

    struct Page {
        open: bool,
        log: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let says = |what| {
                let log = self.log.clone();
                move || log.borrow_mut().push(what)
            };
            let (page, face, gone) = (says("page"), says("face"), says("gone"));
            let view = cx.weak_entity();
            let close = move |_: &mut Window, cx: &mut App| _ = view.update(cx, |page, cx| (page.open = false, cx.notify()));
            let face = div().id("in").size_full().on_click(move |_, _, _| face());
            div().size_full().child(div().id("page").size_full().on_click(move |_, _, _| page())).child(
                modal("modal", "Modal", self.open, face)
                    .square()
                    .inset(px(40.))
                    .out_of(Some(Bounds::new(Default::default(), size(px(60.), px(30.)))))
                    .on_close(close)
                    .on_gone(move |_, _| gone()),
            )
        }
    }

    struct Run {
        cx: TestAppContext,
        window: AnyWindowHandle,
        log: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Run {
        fn new(motion: Motion) -> Self {
            let mut cx = app();
            cx.update(|cx| set_knobs(cx, Knobs { motion, ..Knobs::default() }));
            let log = Rc::new(RefCell::new(Vec::new()));
            let held = log.clone();
            let window = window_of(&mut cx, move |_| Page { open: false, log: held });
            let mut run = Self { cx, window, log };
            run.wait(0);
            run
        }

        fn wait(&mut self, millis: u64) {
            self.cx.executor().advance_clock(Duration::from_millis(millis));
            draw(&mut self.cx, self.window);
        }

        fn open(&mut self) {
            let page = self.window.downcast::<Page>().unwrap();
            page.update(&mut self.cx, |page, _, cx| (page.open = true, cx.notify())).unwrap();
            self.wait(0);
            self.wait(1000);
        }

        fn click(&mut self, at: f32) -> Vec<&'static str> {
            click(&mut self.cx, self.window, at, at);
            self.log.take()
        }
    }

    #[test]
    fn a_press_beside_it_closes_it_and_it_tells_once_it_is_not_drawn() {
        for motion in [Motion::Full, Motion::Reduced] {
            let mut run = Run::new(motion);
            assert_eq!(run.log.take(), ["gone"], "{motion:?}: it was never there");
            run.open();
            assert_eq!(run.click(200.), ["face"], "{motion:?}: the page is covered");
            assert!(run.click(20.).is_empty(), "{motion:?}: neither has the press beside it, and it is still drawn");
            assert_eq!(run.click(200.), ["page"], "{motion:?}: on its way back it is only a picture");
            run.wait(1000);
            run.wait(0);
            assert_eq!(run.log.take(), ["gone"], "{motion:?}");
        }
    }

    #[test]
    fn one_opened_again_on_its_way_back_is_not_gone() {
        let mut run = Run::new(Motion::Full);
        run.log.take();
        run.open();
        run.click(20.);
        run.wait(60);
        run.open();
        assert_eq!(run.click(200.), ["face"], "and nothing was let go of");
    }
}
