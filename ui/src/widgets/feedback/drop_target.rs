use gpui_kit::{
    App, Div, ElementId, Empty, IntoElement, ParentElement, RenderOnce, Role as Aria, SharedString, Stateful, Styled, Window,
    base::StyledExt, div, prelude::*,
};

use crate::{
    Role, Text, motion, tokens,
    widgets::{
        button::outline,
        clipped,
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
    /// Add a drop hint at this point in a flex row. The caller takes the drop with `on_drop::<T>`.
    pub fn row<T: 'static>(row: Stateful<Div>, glyph: Option<&'static str>, hint: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
        const GROUP: &str = "drop-row";
        if cx.dragged::<T>().is_none() {
            return row;
        }
        let t = tokens(cx);
        let accent = t.color.accent;
        let hint = div()
            .flex()
            .min_w_0()
            .items_center()
            .gap(t.u(1.5))
            // A group drag style is only evaluated for children with their own hitbox.
            .cursor_default()
            .opacity(0.)
            .group_drag_over::<T>(GROUP, |style| style.opacity(1.))
            .when_some(glyph, |hint, path| hint.child(icon(path, 14., accent.ink)))
            .child(clipped("drop-hint", Text::Hint, hint).min_w_0().text_color(accent.ink));
        row.group(GROUP).drag_over::<T>(move |style, _, _, _| style.bg(accent.soft).shadow(vec![outline(accent.base)])).child(hint)
    }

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
            .inset(t.px(INSET))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{draw, sample};
    use gpui_kit::{ExternalPaths, FileDropEvent, PlatformInput, point, px};
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn a_drop_goes_to_the_row_under_it_only() {
        let hit = Rc::new(Cell::new(None));
        let hits = hit.clone();
        let (mut cx, window, _) = sample(300., move |_, cx| {
            div()
                .flex()
                .flex_col()
                .children((0..2).map(|at| {
                    let hits = hits.clone();
                    let row = div().id(at).flex().h(px(36.)).child(div().flex_1());
                    DropTarget::row::<ExternalPaths>(row, None, "Drop here", cx)
                        .on_drop(move |paths: &ExternalPaths, _, _| hits.set(Some((at, paths.paths().len()))))
                }))
                .into_any_element()
        });
        let position = point(px(50.), px(53.));
        let paths = ExternalPaths(["first".into(), "second".into()].into());
        for event in [FileDropEvent::Entered { position, paths }, FileDropEvent::Pending { position }, FileDropEvent::Submit { position }] {
            cx.update_window(window, |_, window, cx| window.dispatch_event(PlatformInput::FileDrop(event), cx)).unwrap();
            draw(&mut cx, window);
        }
        assert_eq!(hit.get(), Some((1, 2)));
    }
}
