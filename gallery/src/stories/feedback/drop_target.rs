use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Role, Text,
    widgets::{Press, Size, Variant, button, drop_target, frame, text},
};

use crate::stories::{page, section, setter, view};

struct Drops(bool);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Drops(true))
}

impl Render for Drops {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.0;
        let area = |cx: &App| frame(cx).relative().w(px(560.)).h(px(300.)).p(px(24.)).child(text(Text::Body, "The page under it", cx));
        let toggle = setter(cx, |this: &mut Self, shown| this.0 = shown);
        page(cx)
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
