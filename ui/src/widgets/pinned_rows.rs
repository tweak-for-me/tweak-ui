use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Display, Element, ElementId, FlexDirection, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, ScrollHandle, Style, Window, point, px,
};

/// Keeps a section's controls above its rows, without giving the section a second scrollbar.
#[derive(Clone)]
pub struct PinnedRows {
    page: ScrollHandle,
    geometry: Rc<Cell<(Pixels, Pixels)>>,
}

impl PinnedRows {
    pub fn new(page: &ScrollHandle) -> Self {
        Self { page: page.clone(), geometry: Rc::default() }
    }

    pub fn section(&self, head: impl IntoElement, rows: impl IntoElement) -> AnyElement {
        Section { held: self.clone(), head: head.into_any_element(), rows: rows.into_any_element() }.into_any_element()
    }

    /// Show the given interval relative to the first row, clear of the pinned head.
    pub fn reveal(&self, start: Pixels, height: Pixels) {
        let (top, head) = self.geometry.get();
        let mut offset = self.page.offset();
        let room = self.page.bounds().size.height - head;
        offset.y = reveal(offset.y, top + start, height, room);
        self.page.set_offset(offset);
    }
}

fn reveal(offset: Pixels, row: Pixels, height: Pixels, room: Pixels) -> Pixels {
    offset.min(room - row - height).max(-row).min(px(0.))
}

struct Section {
    held: PinnedRows,
    head: AnyElement,
    rows: AnyElement,
}

impl Element for Section {
    type RequestLayoutState = LayoutId;
    type PrepaintState = ContentMask<Pixels>;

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
    ) -> (LayoutId, LayoutId) {
        let head = self.head.request_layout(window, cx);
        let rows = self.rows.request_layout(window, cx);
        let style = Style { display: Display::Flex, flex_direction: FlexDirection::Column, flex_shrink: 0., ..Style::default() };
        (window.request_layout(style, [head, rows], cx), head)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        head: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let height = window.layout_bounds(*head).size.height;
        let page = &self.held.page;
        self.held.geometry.set((bounds.top() - page.bounds().top() - page.offset().y, height));
        let y = window.content_mask().bounds.top().min(bounds.bottom() - height).max(bounds.top());
        let by = point(px(0.), y - bounds.top());
        let mask = ContentMask { bounds: Bounds::from_corners(point(bounds.left(), y + height), bounds.bottom_right()) };
        window.with_element_offset(by, |window| self.head.prepaint(window, cx));
        window.with_content_mask(Some(mask), |window| self.rows.prepaint(window, cx));
        mask
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut LayoutId,
        mask: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.head.paint(window, cx);
        window.with_content_mask(Some(*mask), |window| self.rows.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Context, Render, div, prelude::*};

    use super::*;
    use crate::{
        Role,
        testing::{app, click, draw, window_of},
        widgets::{Press, Size, Variant, button, rows},
    };

    #[derive(Clone)]
    struct Page {
        pinned: PinnedRows,
        count: usize,
        built: Rc<Cell<usize>>,
        hit: Rc<Cell<Option<usize>>>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.built.set(0);
            let hit = self.hit.clone();
            let head = button("head", "Sort", Variant::Ghost, Role::Neutral, Size::Sm, cx)
                .h(px(40.))
                .flex_none()
                .on_press(move |_, _, _| hit.set(Some(0)));
            let (built, hit) = (self.built.clone(), self.hit.clone());
            let rows = rows().flush().uniform(
                "rows",
                self.count,
                px(39.),
                |i, _| i.into(),
                move |i, _, cx| {
                    built.set(built.get() + 1);
                    let hit = hit.clone();
                    button("row", "Use", Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(move |_, _, _| hit.set(Some(i + 1)))
                },
            );
            div()
                .id("page")
                .h(px(160.))
                .w(px(200.))
                .overflow_y_scroll()
                .track_scroll(&self.pinned.page)
                .child(self.pinned.section(head, rows))
        }
    }

    #[test]
    fn a_distant_jump_keeps_the_head_clickable_without_mounting_the_gap() {
        for count in [200, 10_000] {
            let mut cx = app();
            let page = Page { pinned: PinnedRows::new(&ScrollHandle::new()), count, built: Rc::default(), hit: Rc::default() };
            let view = page.clone();
            let window = window_of(&mut cx, move |_| view);
            draw(&mut cx, window);
            page.pinned.reveal(px((count * 20) as f32), px(40.));
            draw(&mut cx, window);
            assert!(page.built.get() < 12);
            click(&mut cx, window, 60., 20.);
            assert_eq!(page.hit.take(), Some(0));
            click(&mut cx, window, 60., 140.);
            assert_eq!(page.hit.take(), Some(count / 2 + 1));
        }
    }

    #[test]
    fn reveal_moves_only_the_hidden_part_of_a_row_past_the_header_or_the_bottom() {
        let to = |at| reveal(px(-120.), px(at), px(36.), px(180.));
        assert_eq!(to(100.), px(-100.));
        assert_eq!(to(130.), px(-120.));
        assert_eq!(to(280.), px(-136.));
    }
}
