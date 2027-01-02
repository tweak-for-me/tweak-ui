use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::{
    Role, tokens,
    widgets::{Press, Size, StatusCell, Variant, button_with_icon, status_strip},
};

use crate::stories::{page, section, view};

struct Demo(bool);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Demo(false))
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let retry = cx.listener(|this, _, _, cx| {
            this.0 = !this.0;
            cx.notify();
        });
        let action =
            button_with_icon("again", "Retry", "icons/refresh-cw.svg", Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(retry);
        let found = || StatusCell::new("Library", "2 found").glyph("icons/circle-check.svg", Role::Success);
        let slow = if self.0 {
            found()
        } else {
            StatusCell::new("Library", "Busy, again in 5 minutes").glyph("icons/triangle-alert.svg", Role::Warning).action(action)
        };
        let strip = |id: &'static str, cells| status_strip(id, "Sources", cells).w(tokens(cx).px(770.));
        page(cx)
            .child(section("LOOKING", cx).child(strip(
                "busy",
                [
                    found(),
                    StatusCell::new("Archive", "Looking"),
                    StatusCell::new("Index", "Nothing for this game").glyph("icons/minus.svg", Role::Neutral),
                ],
            )))
            .child(
                section("RETRY", cx).child(strip(
                    "retry",
                    [
                        slow,
                        StatusCell::new("Archive", "Lets no programs in").glyph("icons/circle-alert.svg", Role::Danger),
                        StatusCell::new("Veröffentlichungsverzeichnis", "Keine Ergebnisse für diese Suchanfrage")
                            .glyph("icons/minus.svg", Role::Neutral),
                    ],
                )),
            )
    }
}
