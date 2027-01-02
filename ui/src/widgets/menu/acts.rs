//! A row's actions at its end: a dropdown option's and a menu item's.

use gpui_kit::{App, Div, Entity, FocusHandle, Pixels, SharedString, Stateful, Window, div, prelude::*};

use super::list::CHECK;
use crate::{
    tokens,
    widgets::{
        button::{icon, icon_button},
        control::{FocusNext, FocusPrev, Press},
    },
};

/// An action: its glyph and what it does.
pub(super) type Act = (&'static str, SharedString);

/// The group a row's actions light with.
const ROW: &str = "acting-row";
/// An action's square.
pub(super) const ACT: f32 = 24.;
/// How far the last one's square goes past the check's place, its glyph where the check sits.
const OVER: f32 = (ACT - CHECK) / 2.;

/// The row Tab left for its actions: Shift-Tab goes back to it.
pub(super) type Left = Entity<Option<FocusHandle>>;

/// `row` with `acts` over its end, seen while it is under the pointer or one of them has the focus (`lit`), taking no
/// room meanwhile; Tab goes from the row through them, and on out of the list from the last. Hidden, they are clear, not
/// gone: assistive tech presses them still. `press` answers one, which never picks the row.
pub(super) fn with_acts(
    row: Stateful<Div>,
    acts: &[(Act, FocusHandle)],
    lit: bool,
    left: &Left,
    press: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> Stateful<Div> {
    if acts.is_empty() {
        return row;
    }
    let handles: Vec<FocusHandle> = acts.iter().map(|(_, handle)| handle.clone()).collect();
    let (forth, back, leaves, left) = (handles.clone(), handles, left.clone(), left.clone());
    let row = row
        .group(ROW)
        .on_action(move |_: &FocusNext, window, cx| match forth.iter().position(|handle| handle.is_focused(window)) {
            None => {
                let from = window.focused(cx);
                leaves.update(cx, |left, _| *left = from);
                forth[0].focus(window, cx);
            }
            Some(n) if n + 1 < forth.len() => forth[n + 1].focus(window, cx),
            // From the last, on out of the list.
            Some(_) => cx.propagate(),
        })
        .on_action(move |_: &FocusPrev, window, cx| match back.iter().position(|handle| handle.is_focused(window)) {
            Some(0) => match left.read(cx).clone() {
                Some(row) => row.focus(window, cx),
                None => cx.propagate(),
            },
            Some(n) => back[n - 1].focus(window, cx),
            None => cx.propagate(),
        });
    let t = tokens(cx);
    // Over the check's column, their glyphs where it sits.
    let over = div()
        .absolute()
        .top_0()
        .bottom_0()
        .right(t.u(2.5) - t.px(OVER))
        .flex()
        .items_center()
        .gap(t.u(2.5))
        .opacity(if lit { 1. } else { 0. })
        .group_hover(ROW, |style| style.opacity(1.));
    row.relative().child(over.children(acts.iter().enumerate().map(|(n, ((glyph, label), handle))| {
        let press = press.clone();
        icon_button(("act", n), label.clone(), icon(glyph, 13., t.color.text_3), ACT, cx)
            .track_focus(handle)
            .on_press(move |_, window, cx| {
                cx.stop_propagation();
                press(n, window, cx);
            })
            // The row never sees the press start (released over it, it is still no pick), and the focus stays.
            .on_any_mouse_down(|_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
    })))
}

/// The width `count` actions cover from a row's end.
pub(super) fn room(count: usize, cx: &App) -> Pixels {
    let t = tokens(cx);
    let gap = t.u(2.5);
    (t.px(ACT) + gap) * count as f32 - gap - t.px(OVER)
}

/// A trailing part of a row, faded while the row's actions show over it; `lit`: one of them has the focus, `None`: it has none.
pub(super) fn under(part: Div, lit: Option<bool>) -> Div {
    match lit {
        Some(true) => part.opacity(0.),
        Some(false) => part.group_hover(ROW, |style| style.opacity(0.)),
        None => part,
    }
}
