use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, ParentElement, SharedString, Window,
    base::{Checkbox as Base, StyledExt},
    div,
    prelude::*,
};

use super::checkbox::{primitive, tick};
use crate::{
    Radius, Text, tokens,
    widgets::{
        button::glyph,
        control::{Focus, OnPress, gate},
        forward::{bare, element},
        text::styled,
    },
};

/// A large choice card that is a checkbox named `name`: a header (the box, then the name) over the caller's children.
/// Behavior is the checkbox's (role, state, Space and Enter, the ring on keyboard focus); `disabled` gates `on_press`.
/// Without `on_press` it is a look-only sample: no tab stop, unless the caller says so.
#[derive(IntoElement)]
pub struct CheckTile {
    face: Base,
    name: SharedString,
    checked: bool,
    body: Vec<AnyElement>,
    disabled: bool,
    on_press: Option<OnPress>,
}

pub fn check_tile(id: impl Into<ElementId>, name: impl Into<SharedString>, checked: bool, cx: &App) -> CheckTile {
    let name = name.into();
    let face = primitive(id, checked.into(), name.clone(), cx);
    CheckTile { face, name, checked, body: Vec::new(), disabled: false, on_press: None }
}

impl CheckTile {
    /// Takes no press and no focus, and is read as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

element!(CheckTile, face, stateful);

impl ParentElement for CheckTile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for CheckTile {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { mut face, name, checked, body, disabled, on_press } = self;
        let t = tokens(cx);
        let c = t.color;
        let focus = Focus::of(&mut face);
        let own_hover = face.interactivity().has_hover();
        let (face, style) = bare(face);
        let (edge, fill, wash) = match checked {
            true => (c.accent.edge, c.accent.soft, c.accent.soft_hover),
            false => (c.stroke_2, t.material.panel.fill, c.hover),
        };
        let header = div()
            .flex()
            .items_center()
            .gap(t.u(2.5))
            .child(tick(checked.then_some(glyph::CHECK), c.stroke_3, t))
            .child(styled(div(), Text::Lead, t).text_color(c.text_1).child(name));
        let face = face
            .flex()
            .flex_col()
            .flex_1()
            .gap(t.u(3.))
            .p(t.u(5.))
            .border_1()
            .border_color(edge)
            .rounded(t.radius(Radius::Lg))
            .bg(fill)
            .cursor_pointer()
            .when(!own_hover && !disabled, |face| face.hover(move |style| style.bg(wash)))
            .child(header)
            .children(body);
        gate(face.refine_style(&style), focus, disabled, on_press)
    }
}
