//! What the open lists of a dropdown and of a menu share: the pop they are drawn in, and the keys that close it.

use gpui_kit::{
    App, Div, ElementId, Pixels, ScrollHandle, Stateful, Window, component::scroll::ScrollableElement, div, prelude::*, px,
    transparent_black,
};

use crate::{
    tokens,
    widgets::{
        Callback,
        control::{Dismiss, FocusNext, FocusPrev, step},
        surface::{EDGE, pop},
    },
};

pub(super) fn list_pad(cx: &App) -> Pixels {
    tokens(cx).u(1.)
}

/// The most a list beside a menu, or a dropdown's, shows before it scrolls.
pub(super) const LIST: Pixels = px(300.);

/// An open list's pop: at least `min_w` wide, scrolling past `max_h`.
pub(super) fn pop_list(id: impl Into<ElementId>, min_w: Pixels, max_h: Pixels, scroll: &ScrollHandle, cx: &App) -> Stateful<Div> {
    list_in(pop(cx), id, min_w, max_h, scroll, cx)
}

/// `pop_list` with no face of its own, for one that is drawn under it: the room a face's border takes is kept.
pub(super) fn bare_list(id: impl Into<ElementId>, min_w: Pixels, max_h: Pixels, scroll: &ScrollHandle, cx: &App) -> Stateful<Div> {
    list_in(div().border(EDGE).border_color(transparent_black()), id, min_w, max_h, scroll, cx)
}

fn list_in(face: Div, id: impl Into<ElementId>, min_w: Pixels, max_h: Pixels, scroll: &ScrollHandle, cx: &App) -> Stateful<Div> {
    face.id(id).min_w(min_w).max_h(max_h).overflow_y_scroll().track_scroll(scroll).p(list_pad(cx)).flex().flex_col()
}

/// `list` with its scrollbar.
pub(super) fn scrolled(list: impl IntoElement, scroll: &ScrollHandle) -> Div {
    div().relative().child(list).vertical_scrollbar(scroll)
}

/// Escape and Tab in the open list on `root` run `close`, which gives the focus back; `on`, Tab then moves on from there.
pub(super) fn closes_by_keys(root: Stateful<Div>, on: bool, close: Callback) -> Stateful<Div> {
    let tab = |advance: fn(&mut Window, &mut App)| {
        let close = close.clone();
        move |window: &mut Window, cx: &mut App| {
            close(window, cx);
            if on {
                step(window, cx, advance);
            }
        }
    };
    let (next, prev) = (tab(Window::focus_next), tab(Window::focus_prev));
    root.on_action(move |_: &Dismiss, window, cx| close(window, cx))
        .on_action(move |_: &FocusNext, window, cx| next(window, cx))
        .on_action(move |_: &FocusPrev, window, cx| prev(window, cx))
}
