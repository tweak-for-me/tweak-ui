use gpui_kit::{App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful, Styled, div, px};

use crate::{
    Role, Text, tokens,
    widgets::{
        Size, Variant,
        button::{glyph, pressable},
        frame, icon, text,
        text::styled,
    },
};

/// A `Dropdown`'s trigger as a select: the current label, cut to fit (text, or a glyph and a text in a row), and a
/// chevron, in a `frame` at the medium height, its label in the field's face, as the options are. A text style the
/// caller sets on it reaches the label.
pub fn select(id: impl Into<ElementId>, label: impl IntoElement, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    styled(frame(cx), Text::Field, t)
        .id(id)
        .h(px(t.character.controls[Size::Md as usize].height))
        .flex()
        .items_center()
        .justify_between()
        .gap(t.u(2.))
        .px(t.u(2.5))
        .cursor_pointer()
        .child(div().min_w_0().truncate().child(label))
        .child(icon(glyph::CHEVRON_DOWN, 11., t.color.text_3))
}

/// `select` with no face at rest, a small button's size, its label in the meta face: a value at the end of a row.
pub fn quiet_select(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let (t, label) = (tokens(cx), label.into());
    pressable(id, label.clone(), Variant::Ghost, Role::Neutral, Size::Sm, cx)
        .gap(t.u(1.5))
        .child(text(Text::Meta, label, cx).text_color(t.color.text_2))
        .child(icon(glyph::CHEVRON_DOWN, 11., t.color.text_3))
}
