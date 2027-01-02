use gpui_kit::{AnyElement, App, Div, ElementId, Hsla, Pixels, Role as Aria, SharedString, Stateful, div, prelude::*, px};

use crate::widgets::{Size, control::control, text::styled};
use crate::{Text, Tokens, tokens};

/// A color to pick, named `name`, ringed while picked; the caller adds `on_press`.
pub fn swatch(id: impl Into<ElementId>, name: impl Into<SharedString>, color: impl Into<Hsla>, picked: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let ring = t.color.text_1;
    let face = div()
        .id(id)
        .size(t.px(26.))
        .flex_none()
        .p(t.px(3.))
        .rounded(t.px(13.))
        .border_2()
        .border_color(if picked { ring } else { ring.opacity(0.) })
        .cursor_pointer()
        .aria_toggled(picked.into())
        .child(div().size_full().rounded(t.px(9.)).bg(color.into()));
    control(face, Aria::RadioButton, name, cx)
}

/// An option's box, its text in `ink`. The fill of the one picked is a `Mark`'s.
pub(super) fn cell(text: impl Into<SharedString>, ink: Hsla, t: &Tokens) -> Div {
    labelled(text, None, ink, t)
}

/// `cell` with something before its text.
pub(super) fn labelled(text: impl Into<SharedString>, lead: Option<AnyElement>, ink: Hsla, t: &Tokens) -> Div {
    cell_box(styled(div(), Text::Tag, t)).gap(t.u(1.5)).px(t.u(3.)).text_color(ink).children(lead).child(text.into())
}

/// The box around an option, whatever it shows: centered.
pub(super) fn cell_box(base: Div) -> Div {
    base.flex().justify_center().items_center()
}

/// A track's height and its cells' least width at `size`; `None` is the compact track.
pub(super) fn sized(size: Option<Size>, t: &Tokens) -> (Pixels, Pixels) {
    match size {
        None => (px(t.character.compact), t.u(7.)),
        Some(size) => (px(t.character.controls[size as usize].height), t.u([7., 10., 12.][size as usize])),
    }
}
