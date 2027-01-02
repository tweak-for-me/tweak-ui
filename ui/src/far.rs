//! A far view: a part of a window for one who sits across the room, the theme's sizes larger in it and nowhere else.
//! Nothing is published for it: `tokens` reads the scale of what is being drawn (`gpui::zoom`).

use std::panic::Location;

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Window, px, with_zoom,
    zoom,
};

/// The scale of a far view.
pub const FAR: f32 = 1.5;

/// What `build` makes, seen from afar: every token it reads, and every one read as it is drawn, is at `FAR`. So are the
/// rows a list makes as it scrolls, the menus and tips opened from it and the cached views in it. It has no node of its
/// own: what it holds keeps its place, its ids and its state as the far view comes and goes.
pub fn far<E: IntoElement>(build: impl FnOnce() -> E) -> Far {
    at(FAR, build)
}

/// What `build` makes at `scale`: for what is opened from a part of a window and drawn apart from it.
pub(crate) fn at<E: IntoElement>(scale: f32, build: impl FnOnce() -> E) -> Far {
    Far { scale, child: with_zoom(scale, || build().into_any_element()) }
}

/// `Tokens::px` where no tokens are at hand.
pub(crate) fn scaled(n: f32) -> Pixels {
    px(n * zoom())
}

/// An element at a scale (`far`).
pub struct Far {
    scale: f32,
    child: AnyElement,
}

impl Far {
    /// gpui-component sizes its parts in rems.
    fn within<R>(&mut self, window: &mut Window, f: impl FnOnce(&mut AnyElement, &mut Window) -> R) -> R {
        let rem = window.rem_size() * (self.scale / zoom());
        with_zoom(self.scale, || window.with_rem_size(Some(rem), |window| f(&mut self.child, window)))
    }
}

impl Element for Far {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
        (self.within(window, |child, window| child.request_layout(window, cx)), ())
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
        self.within(window, |child, window| child.prepaint(window, cx));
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
        self.within(window, |child, window| child.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        collections::BTreeMap,
        rc::Rc,
    };

    use gpui_kit::{
        AnyView, AnyWindowHandle, App, AppContext, Context, Entity, IntoElement, Pixels, Render, StyleRefinement, TestAppContext, Window,
        div, prelude::*, px, rems, uniform_list,
    };

    use super::{FAR, far, scaled};
    use crate::{
        Current, Role,
        testing::{app, click, draw, window_of},
        tokens,
        widgets::{Item, Menu, Size, Variant, button, overlay},
    };

    /// What ten px were to each part, when it was drawn last.
    type Read = Rc<RefCell<BTreeMap<&'static str, f32>>>;

    fn note(read: &Read, part: &'static str, cx: &App) {
        read.borrow_mut().insert(part, tokens(cx).px(10.).into());
    }

    fn list(id: &'static str, read: &Read) -> impl IntoElement + use<> {
        let read = read.clone();
        uniform_list(id, 3, move |range, _, cx| {
            note(&read, id, cx);
            range.map(|_| div().h(px(10.))).collect::<Vec<_>>()
        })
        .h(px(30.))
    }

    struct Cached(Read);

    impl Render for Cached {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            note(&self.0, "cached", cx);
            div()
        }
    }

    struct Page {
        read: Read,
        far: bool,
        cached: Entity<Cached>,
    }

    struct Root(Entity<Page>);

    impl Render for Root {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.0.clone())
        }
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (read, cached) = (self.read.clone(), self.cached.clone());
            let part = move || {
                let (menu, shown) = (read.clone(), read.clone());
                let trigger = |_, cx: &App| button("menu", "Menu", Variant::Outline, Role::Neutral, Size::Md, cx);
                let items = move |cx: &App| {
                    note(&menu, "menu", cx);
                    [Item::new("One")]
                };
                div()
                    .child(Menu::new("Menu", trigger, items))
                    .child(list("row", &read))
                    .child(AnyView::from(cached).cached(StyleRefinement::default().size(px(10.))))
                    .child(overlay(div().absolute().child(list("row over the page", &read)).on_children_prepainted(move |_, _, cx| {
                        note(&shown, "overlay", cx);
                    })))
            };
            div()
                .size_full()
                .child(if self.far { far(part).into_any_element() } else { part().into_any_element() })
                .child(list("sibling", &self.read))
        }
    }

    /// The page drawn with its menu open, near or far, and what its parts read then.
    fn drawn(far: bool) -> (TestAppContext, AnyWindowHandle, Entity<Page>, Read) {
        let (mut cx, read) = (app(), Read::default());
        let cached = cx.new(|_| Cached(read.clone()));
        let page = cx.new(|_| Page { read: read.clone(), far, cached });
        let shown = page.clone();
        let window = window_of(&mut cx, move |_| Root(shown));
        draw(&mut cx, window);
        click(&mut cx, window, 20., 20.);
        draw(&mut cx, window);
        (cx, window, page, read)
    }

    fn all(read: &Read, far: f32) {
        let (near, mut read) = (10., read.borrow().clone());
        assert_eq!(read.remove("sibling"), Some(near), "a list beside the far view");
        let inside = ["cached", "menu", "overlay", "row", "row over the page"];
        assert_eq!(read, inside.map(|part| (part, near * far)).into(), "all of it in the far view, whenever it is drawn");
    }

    #[test]
    fn all_in_a_far_view_reads_its_scale_and_a_sibling_the_theme_s() {
        let (_cx, _, _, read) = drawn(true);
        all(&read, FAR);
    }

    #[test]
    fn it_comes_and_goes_with_no_theme_published() {
        let (mut cx, window, page, read) = drawn(false);
        all(&read, 1.);
        let published = Rc::new(Cell::new(0));
        let count = published.clone();
        cx.update(|cx| cx.observe_global::<Current>(move |_| count.set(count.get() + 1)).detach());
        for far in [true, false] {
            read.borrow_mut().clear();
            page.update(&mut cx, |page, cx| {
                page.far = far;
                cx.notify();
            });
            draw(&mut cx, window);
            all(&read, if far { FAR } else { 1. });
        }
        assert_eq!(published.get(), 0);
    }

    #[test]
    fn rems_grow_with_it_and_one_in_another_is_no_larger() {
        let mut cx = app();
        let width = Rc::new(Cell::new((px(0.), px(0.))));
        let seen = width.clone();
        struct Nested(Rc<Cell<(Pixels, Pixels)>>);
        impl Render for Nested {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let seen = self.0.clone();
                far(|| far(|| div().flex().child(div().w(rems(1.)).h(px(1.))).child(div().w(scaled(16.))))).into_any_element().map(
                    |nested| {
                        div().flex().child(nested).on_children_prepainted(move |bounds, _, _| seen.set((bounds[0].size.width, px(48.))))
                    },
                )
            }
        }
        let window = window_of(&mut cx, move |_| Nested(seen));
        draw(&mut cx, window);
        assert_eq!(width.get().0, width.get().1, "16 px and a rem, each 1.5 times as large");
    }
}
