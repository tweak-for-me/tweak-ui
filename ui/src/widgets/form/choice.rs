use gpui_kit::{App, Div, ElementId, Hsla, Pixels, Role as Aria, SharedString, Stateful, div, prelude::*, px};

use crate::widgets::{Size, control::control, text::styled};
use crate::{Radius, Text, Tokens, tokens};

/// A color to pick, named `name`, ringed while picked; the caller adds `on_press`.
pub fn swatch(id: impl Into<ElementId>, name: impl Into<SharedString>, color: impl Into<Hsla>, picked: bool, cx: &App) -> Stateful<Div> {
    let ring = tokens(cx).color.text_1;
    let face = div()
        .id(id)
        .size(px(26.))
        .flex_none()
        .p(px(3.))
        .rounded(px(13.))
        .border_2()
        .border_color(if picked { ring } else { ring.opacity(0.) })
        .cursor_pointer()
        .aria_toggled(picked.into())
        .child(div().size_full().rounded(px(9.)).bg(color.into()));
    control(face, Aria::RadioButton, name, cx)
}

/// An option's box: `lit` is its fill and ink, else its ink is `rest`.
pub(super) fn cell(text: impl Into<SharedString>, lit: Option<(Hsla, Hsla)>, rest: Hsla, t: &Tokens) -> Div {
    cell_box(styled(div(), Text::Tag, t), lit.map(|(fill, _)| fill), t)
        .px(t.u(3.))
        .text_color(lit.map_or(rest, |(_, ink)| ink))
        .child(text.into())
}

/// The box around an option, whatever it shows: centered, in `fill` while lit.
pub(super) fn cell_box(base: Div, fill: Option<Hsla>, t: &Tokens) -> Div {
    base.flex().justify_center().items_center().rounded(t.radius(Radius::Sm)).when_some(fill, |cell, fill| cell.bg(fill))
}

/// A track's height and its cells' least width at `size`; `None` is the compact track.
pub(super) fn sized(size: Option<Size>, t: &Tokens) -> (Pixels, Pixels) {
    match size {
        None => (px(t.character.compact), t.u(7.)),
        Some(size) => (px(t.character.controls[size as usize].height), t.u([7., 10., 12.][size as usize])),
    }
}
