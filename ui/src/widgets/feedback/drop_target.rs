use gpui_kit::{
    Div, ElementId, Empty, IntoElement, ParentElement, RenderOnce, Role as Aria, SharedString, Styled, Window, base::StyledExt, div,
    prelude::*, px,
};

use crate::{
    Role, Text, motion, tokens,
    widgets::{
        forward::{bare, element},
        icon, text, tile, title,
    },
};

const INSET: f32 = 12.;
const TILE: f32 = 64.;
const GLYPH: f32 = 24.;

/// What a file dragged over the window would do: a scrim inside an edge in `role`'s tone, a tile with the glyph, the
/// title and a detail under it. It fades in while `shown` and out after, keeping what it said; the caller takes the drop.
#[derive(IntoElement)]
pub struct DropTarget {
    id: ElementId,
    shown: bool,
    glyph: &'static str,
    role: Role,
    title: SharedString,
    detail: Option<SharedString>,
    root: Div,
}

pub fn drop_target(id: impl Into<ElementId>, shown: bool, glyph: &'static str, title: impl Into<SharedString>) -> DropTarget {
    DropTarget { id: id.into(), shown, glyph, role: Role::Accent, title: title.into(), detail: None, root: div() }
}

impl DropTarget {
    /// Accent by default; a drop that would do nothing says so in another tone.
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

element!(DropTarget, root);

impl RenderOnce for DropTarget {
    fn render(self, window: &mut Window, cx: &mut gpui_kit::App) -> impl IntoElement {
        let Self { id, shown, glyph, role, title: caption, detail, root } = self;
        let presence = motion::present((id.clone(), "present"), shown, window, cx);
        if !presence.should_render() {
            return Empty.into_any_element();
        }
        let (root, style) = bare(root);
        let t = tokens(cx);
        let tone = t.color.tone(role);
        root.id(id)
            .role(Aria::Status)
            .aria_label(caption.clone())
            .when_some(detail.clone(), |root, detail| root.aria_description(detail))
            .absolute()
            .inset(px(INSET))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(t.u(3.5))
            .opacity(presence.progress)
            .bg(t.color.scrim)
            .border_2()
            .border_color(tone.edge)
            .child(tile(role, TILE, cx).child(icon(glyph, GLYPH, tone.ink)))
            .child(title(caption, cx))
            .children(detail.map(|detail| text(Text::Hint, detail, cx).text_color(t.color.text_2)))
            .refine_style(&style)
            .into_any_element()
    }
}
