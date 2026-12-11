use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Text,
    widgets::{check_tile, eyebrow, hint, text},
};

use crate::stories::{page, section, view};

struct Tiles {
    on: [bool; 2],
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Tiles { on: [true, false] })
}

impl Render for Tiles {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Each tile's body: a sentence, then an eyebrow-headed list.
        let body = |cx: &App| {
            [
                text(Text::Body, "Keeps the overlay on top of the game and draws its panels over it.", cx).into_any_element(),
                eyebrow("INCLUDES", cx).into_any_element(),
                text(Text::Hint, "Panels\nHotkeys\nSound cues", cx).into_any_element(),
            ]
        };
        let tile = |at: usize, name: &'static str, cx: &mut Context<Self>| {
            check_tile(name, name, self.on[at], cx)
                .on_press(cx.listener(move |this, _, _, cx| {
                    this.on[at] = !this.on[at];
                    cx.notify();
                }))
                .children(body(cx))
        };
        page(cx)
            .child(
                section("PLAYGROUND", cx)
                    .child(gpui_kit::div().flex().gap(px(16.)).w(px(640.)).child(tile(0, "Overlay", cx)).child(tile(1, "Window", cx)))
                    .child(hint("Click a tile, or Tab to it and press Space or Enter. The ring shows on keyboard focus only.", cx)),
            )
            .child(
                section("DISABLED", cx)
                    .child(
                        gpui_kit::div()
                            .flex()
                            .w(px(312.))
                            .child(check_tile("locked", "Locked", true, cx).disabled(true).children(body(cx))),
                    )
                    .child(hint("`.disabled(true)`: no press, no focus, dimmed.", cx)),
            )
    }
}
