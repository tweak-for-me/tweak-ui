use gpui_kit::{App, Context, Div, Entity, IntoElement, Pixels, Point, Render, SharedString, Subscription, Window, div, prelude::*, zoom};

use crate::{
    Radius, Role, Text, far, tokens,
    widgets::{badge, button::glyph, clipped, control::on_escape, icon, pop},
};

/// The preview of one row or several. Build it with the source row, not in the pointer handler.
#[derive(Clone)]
pub struct DragCard {
    title: SharedString,
    count: SharedString,
    glyph: &'static str,
    scale: f32,
}

pub fn drag_card(title: impl Into<SharedString>, count: impl Into<SharedString>) -> DragCard {
    DragCard { title: title.into(), count: count.into(), glyph: glyph::FILE, scale: zoom() }
}

impl DragCard {
    pub fn glyph(mut self, glyph: &'static str) -> Self {
        self.glyph = glyph;
        self
    }

    pub fn face(&self, cx: &App) -> Div {
        let t = tokens(cx);
        pop(cx)
            .flex()
            .items_center()
            .gap(t.u(2.))
            .px(t.u(3.))
            .h(t.px(36.))
            .max_w(t.px(340.))
            .rounded(t.radius(Radius::Base))
            .border_color(t.color.accent.edge)
            .child(icon(self.glyph, 14., t.color.text_3))
            .child(clipped("drag-name", Text::Name, self.title.clone()).min_w_0().text_color(t.color.text_1))
            .child(badge(self.count.clone(), Role::Accent))
    }

    /// Pass to `row.on_drag(value, card.drag())`. Escape cancels without calling a drop handler.
    pub fn drag<T>(self) -> impl Fn(&T, Point<Pixels>, &mut Window, &mut App) -> Entity<Dragging> {
        move |_, offset, window, cx| {
            let escape = on_escape(window, cx, |window, cx| cx.stop_active_drag(window));
            cx.new(|_| Dragging { card: self.clone(), offset, _escape: escape })
        }
    }
}

/// The window holds this view only for the duration of the drag.
pub struct Dragging {
    card: DragCard,
    offset: Point<Pixels>,
    _escape: Subscription,
}

impl Render for Dragging {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        far::at(self.card.scale, || {
            let gap = tokens(cx).u(2.);
            // GPUI anchors the view at the row's origin, not the pointer.
            div().pl(self.offset.x + gap).pt(self.offset.y + gap).child(self.card.face(cx))
        })
    }
}
