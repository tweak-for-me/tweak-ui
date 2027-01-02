use gpui_kit::{AnyElement, App, Div, IntoElement, SharedString, Window, base::StyledExt, div, prelude::*, relative};

use crate::{
    Role, Text, tokens,
    widgets::{
        eyebrow,
        forward::{bare, element},
        hint,
        text::styled,
    },
};

/// A fact: its label and its value.
#[derive(IntoElement)]
pub struct Stat {
    label: SharedString,
    value: AnyElement,
    role: Role,
    look: Look,
    root: Div,
}

#[derive(Clone, Copy)]
enum Look {
    Stacked(Text),
    Line,
}

/// `value` under `label`: words, or an element of them such as a link, in the value's text and ink.
pub fn stat(label: impl Into<SharedString>, value: impl IntoElement) -> Stat {
    Stat { label: label.into(), value: value.into_any_element(), role: Role::Neutral, look: Look::Stacked(Text::Group), root: div() }
}

impl Stat {
    /// On one line as wide as its box, the value at the end.
    pub fn line(mut self) -> Self {
        self.look = Look::Line;
        self
    }

    /// The value in a hint's text: a size or a license, among words and not a figure to read from afar.
    pub fn small(mut self) -> Self {
        self.look = Look::Stacked(Text::Hint);
        self
    }

    /// The value's tone; its label stays quiet.
    pub fn tone(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
}

element!(Stat, root);

impl RenderOnce for Stat {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { label, value, role, look, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let ink = if role == Role::Neutral { t.color.text_1 } else { t.color.tone(role).ink };
        let value = |role| styled(div(), role, t).text_color(ink).min_w_0().truncate().child(value);
        let root = root.flex().min_w_0();
        let root = match look {
            Look::Stacked(role) => root.flex_col().flex_none().gap(t.px(2.)).child(eyebrow(label, cx)).child(value(role)),
            Look::Line => {
                let label = hint(label, cx).flex_1().min_w_0().truncate();
                root.items_center().gap(t.u(3.)).child(label).child(value(Text::Hint).flex_none().max_w(relative(0.7)))
            }
        };
        root.refine_style(&style)
    }
}
