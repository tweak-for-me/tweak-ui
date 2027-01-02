use gpui_kit::{AnyView, App, Context, ExternalPaths, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DropTarget, Press, Size, Variant, button, drop_target, frame, list_row, text},
};

use crate::stories::{page, section, setter, view};

struct Drops(bool, Option<usize>);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Drops(true, None))
}

impl Render for Drops {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.0;
        let area = |cx: &App| frame(cx).relative().w(px(560.)).h(px(300.)).p(px(24.)).child(text(Text::Body, "The page under it", cx));
        let toggle = setter(cx, |this: &mut Self, shown| this.0 = shown);
        let targets = ["To try", "Weekend"].into_iter().enumerate().map(|(at, name)| {
            let row =
                list_row(at, self.1 == Some(at), cx).h(tokens(cx).px(36.)).px(tokens(cx).u(3.)).child(text(Text::Name, name, cx).flex_1());
            DropTarget::row::<ExternalPaths>(row, Some("icons/inbox.svg"), "Drop to import here", cx).on_drop(cx.listener(
                move |this, _: &ExternalPaths, _, cx| {
                    this.1 = Some(at);
                    cx.notify();
                },
            ))
        });
        page(cx)
            .child(section("DROP FILES ON ONE ROW", cx).child(frame(cx).w(tokens(cx).px(560.)).children(targets)))
            .child(
                section("SHOWN", cx).child(
                    button("shown", if shown { "Hide" } else { "Show" }, Variant::Outline, Role::Neutral, Size::Md, cx)
                        .self_start()
                        .on_press(move |_, window, cx| toggle(!shown, window, cx)),
                ),
            )
            .child(section("TAKES IT", cx).child(
                area(cx).child(drop_target("takes", shown, "icons/inbox.svg", "Drop to import").detail("A table for the open item")),
            ))
            .child(
                section("REFUSES IT", cx).child(
                    area(cx).child(drop_target("refuses", shown, "icons/triangle-alert.svg", "Drop one .txt file").role(Role::Warning)),
                ),
            )
    }
}
