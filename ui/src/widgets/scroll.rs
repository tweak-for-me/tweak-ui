//! A column that scrolls under its bar. The wheel goes by GPUI's own scroll, so it glides as the user asks (`motion::set_glide`):
//! gpui-component's `overflow_y_scrollbar` takes the wheel itself and jumps.

use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, RenderOnce, ScrollHandle, Stateful, Window,
    component::scroll::ScrollableElement, div, prelude::*, px,
};

use crate::widgets::{control::id_of, forward::element};

/// Content that scrolls down once it is taller than the box. The caller's style is the box's; a pad is the content's own,
/// so that it scrolls too.
#[derive(IntoElement)]
pub struct ScrollArea {
    root: Stateful<Div>,
    children: Vec<AnyElement>,
}

pub fn scroll_area(id: impl Into<ElementId>) -> ScrollArea {
    // The box is a column, so the content shrinks to its limit whether that is a height or a most.
    ScrollArea { root: div().id(id).relative().flex().flex_col().min_h(px(0.)), children: Vec::new() }
}

impl ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

element!(ScrollArea, root, stateful);

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { mut root, children } = self;
        let id = id_of(&mut root);
        let scroll = window.use_keyed_state((id, "scroll"), cx, |_, _| ScrollHandle::new()).read(cx).clone();
        let content = div().id("content").flex_grow(1.).min_h(px(0.)).flex().flex_col().overflow_y_scroll().track_scroll(&scroll);
        let content = content.child(div().flex_none().flex().flex_col().children(children));
        root.child(content).vertical_scrollbar(&scroll)
    }
}
