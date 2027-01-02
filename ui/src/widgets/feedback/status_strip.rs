use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, RenderOnce, Role as Aria, SharedString, Stateful, Window, accesskit::Live,
    base::StyledExt, div, prelude::*,
};

use crate::{
    Radius, Role, Text, tokens,
    widgets::{
        button::glyph::LOADER,
        clipped,
        forward::{bare, element},
        icon, spinner,
    },
};

const GLYPH: f32 = 14.;

/// One source and its current status.
pub struct StatusCell {
    name: SharedString,
    line: SharedString,
    glyph: Option<&'static str>,
    role: Role,
    action: Option<AnyElement>,
}

impl StatusCell {
    /// A spinner until given a glyph. Changes to `line` are announced without moving focus.
    pub fn new(name: impl Into<SharedString>, line: impl Into<SharedString>) -> Self {
        Self { name: name.into(), line: line.into(), glyph: None, role: Role::Neutral, action: None }
    }

    /// Warnings and errors tint the line as well as the icon.
    pub fn glyph(mut self, path: &'static str, role: Role) -> Self {
        (self.glyph, self.role) = (Some(path), role);
        self
    }

    /// What can be done about it: one small ghost button.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    fn face(self, at: usize, cx: &App) -> Stateful<Div> {
        let Self { name, line, glyph, role, action } = self;
        let t = tokens(cx);
        let c = t.color;
        let ink = if role == Role::Neutral { c.text_3 } else { c.tone(role).ink };
        let told = if matches!(role, Role::Warning | Role::Danger) { ink } else { c.text_3 };
        let mark = glyph.map_or_else(|| spinner(LOADER, GLYPH, c.accent.ink, cx), |path| icon(path, GLYPH, ink));
        let words =
            div().flex().flex_col().flex_1().min_w_0().child(clipped("name", Text::Hint, name.clone()).text_color(c.text_1)).child(
                clipped("line", Text::Hint, line.clone()).text_color(told).role(Aria::Status).aria_label(line).aria_live(Live::Polite),
            );
        div()
            .id(("cell", at))
            .role(Aria::ListItem)
            .aria_label(name)
            .flex_1()
            .min_w_0()
            .h(t.px(44.))
            .px(t.u(3.))
            .flex()
            .items_center()
            .gap(t.u(2.))
            .when(at > 0, |cell| cell.border_l_1().border_color(c.stroke_1))
            .child(mark)
            .child(words)
            .children(action.map(|action| div().flex_none().child(action)))
    }
}

/// Equal cells in one frame, each updating independently.
#[derive(IntoElement)]
pub struct StatusStrip {
    name: SharedString,
    cells: Vec<StatusCell>,
    root: Stateful<Div>,
}

pub fn status_strip(id: impl Into<ElementId>, name: impl Into<SharedString>, cells: impl IntoIterator<Item = StatusCell>) -> StatusStrip {
    StatusStrip { name: name.into(), cells: cells.into_iter().collect(), root: div().id(id) }
}

element!(StatusStrip, root, stateful);

impl RenderOnce for StatusStrip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (root, style) = bare(self.root);
        let t = tokens(cx);
        root.role(Aria::List)
            .aria_label(self.name)
            .flex()
            .flex_none()
            .overflow_hidden()
            .border_1()
            .border_color(t.color.stroke_2)
            .rounded(t.radius(Radius::Lg))
            .children(self.cells.into_iter().enumerate().map(|(at, cell)| cell.face(at, cx)))
            .refine_style(&style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::sample;
    use gpui_kit::{base::ElementExt, px};
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn long_names_leave_the_other_cells_their_share_and_the_button_its_width() {
        let ends = Rc::new([Cell::default(), Cell::default()]);
        let measured = ends.clone();
        let (_cx, _, bounds) = sample(502., move |_, _| {
            let cells = ["A very long name that needs to be cut to a single line", "B"].into_iter().enumerate().map(|(at, name)| {
                let seen = measured.clone();
                StatusCell::new(name, "Looking").action(div().size(px(20.)).on_prepaint(move |b, _, _| seen[at].set(b)))
            });
            status_strip("s", "Sources", cells).into_any_element()
        });
        let [a, b] = ends.each_ref().map(Cell::get);
        assert_eq!(bounds.get().size.height, px(46.));
        assert_eq!(a.size.width, px(20.));
        assert!((b.right() - a.right() - px(250.)).abs() <= px(1.));
    }
}
