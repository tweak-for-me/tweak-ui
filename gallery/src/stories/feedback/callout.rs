use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Role, tokens,
    widgets::{Callout, Press, Size, Variant, button, callout, markdown_as},
};

use crate::stories::{page, section, setter, view};

const ROLES: [Role; 6] = [Role::Accent, Role::Neutral, Role::Success, Role::Warning, Role::Danger, Role::Info];
const TEXT: &str = "Some files may not open yet. Open anyway or wait for an update.";

struct Callouts([bool; 2]);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Callouts([true, false]))
}

impl Render for Callouts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wide = |note: Callout| note.w(px(420.));
        let t = tokens(cx);
        let steps = ["Edits saved on this device", "A backup copy is ready", "Attachments checked and ready to share"];
        page(cx)
            .child(section("TONES", cx).children(ROLES.map(|role| wide(callout(role, format!("{role:?}")).description(TEXT)))))
            .child(
                section("RICH BODY AND POINTS", cx).child(wide(
                    callout(Role::Accent, "Ready to send")
                        .glyph("icons/info.svg")
                        .body(markdown_as("details", "Share **one copy** with your team.", t.character.note, cx))
                        .action(button("send", "Send copy", Variant::Solid, Role::Accent, Size::Sm, cx).on_press(|_, _, _| {}))
                        .points(steps.map(|step| ("icons/check.svg", step))),
                )),
            )
            .child(section("TITLE ONLY", cx).child(wide(callout(Role::Info, "A newer build is out"))))
            .child(section("LINES", cx).child(callout(Role::Info, "Wraps unless cut").description(TEXT).lines(1).w(px(300.))))
            .child(
                section("GLYPH", cx)
                    .child(wide(callout(Role::Warning, "A newer build is out").description(TEXT).glyph("icons/circle-alert.svg"))),
            )
            .child(
                section("ACTION", cx).child(
                    callout(Role::Warning, "4 files did not open")
                        .description("They are marked below.")
                        .glyph("icons/triangle-alert.svg")
                        .action(button("show", "Show them", Variant::Outline, Role::Neutral, Size::Md, cx).on_press(|_, _, _| {}))
                        .w(px(560.)),
                ),
            )
            .child(section("COLLAPSIBLE", cx).children(self.0.iter().enumerate().map(|(at, &open)| {
                let note = callout(Role::Neutral, format!("Details {}", at + 1)).description(TEXT).collapsible(
                    ("fold", at),
                    open,
                    setter(cx, move |this: &mut Self, open| this.0[at] = open),
                );
                wide(note)
            })))
    }
}
