use std::time::Duration;

use gpui_kit::{AnyView, App, Context, IntoElement, Render, Task, Window, prelude::*};
use tweak_ui::{
    Role, far, tokens,
    widgets::{Edge, HOLD, Hint, Press, Size, Variant, bar, button, hint, hints, round_keycap},
};

use crate::stories::{page, row, section, view};

/// The held one, while the button is down, and how many times it was held to the end.
struct Foot {
    held: Option<Task<()>>,
    left: usize,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Foot { held: None, left: 0 })
}

impl Foot {
    fn hold(&mut self, cx: &mut Context<Self>) {
        self.held = Some(cx.spawn(async |this, cx| {
            cx.background_executor().timer(HOLD + Duration::from_millis(120)).await;
            this.update(cx, |this, cx| {
                this.held = None;
                this.left += 1;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for Foot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pad = |held: bool| {
            let foot = [
                Hint::new("Open").button("A").on_press(|_, _, _| {}),
                Hint::new("Launch").button("X"),
                Hint::new("Favorite").button("Y"),
                Hint::new("Filter").key("LB").key("RB"),
            ];
            (foot, [Hint::new("Desktop").button("B").hold("Hold", held)])
        };
        let keys = || {
            let foot = [Hint::new("Open").key("Enter"), Hint::new("Launch").key("Ctrl Enter"), Hint::new("Filter").key("Q").key("E")];
            (foot, [Hint::new("Desktop").key("Esc")])
        };
        let held = self.held.is_some();
        let foot = move |id: &'static str, items: Vec<Hint>, end: [Hint; 1], cx: &App| {
            let t = tokens(cx);
            bar(Edge::Top, cx)
                .h(t.px(38.))
                .px(t.u(5.))
                .flex()
                .items_center()
                .justify_between()
                .child(hints((id, 0u32), items))
                .child(hints((id, 1u32), end))
        };
        let (near, near_end) = pad(held);
        let (typed, typed_end) = keys();
        page(cx)
            .child(section("KEYCAPS", cx).child(row(cx).children(["A", "B", "X", "Y"].map(|name| round_keycap(name, name, cx)))))
            .child(section("A CONTROLLER'S", cx).child(foot("pad", near.into(), near_end, cx)))
            .child(section("THE KEYS, WHEN A KEY WAS PRESSED LAST", cx).child(foot("keys", typed.into(), typed_end, cx)))
            .child(section("SEEN FROM AFAR", cx).child(far(|| {
                let (items, end) = pad(held);
                foot("far", items.into(), end, cx)
            })))
            .child(
                section("HELD", cx)
                    .child(
                        row(cx).child(
                            button("hold", "Hold B", Variant::Outline, Role::Neutral, Size::Md, cx)
                                .on_press(cx.listener(|this, _, _, cx| this.hold(cx))),
                        ),
                    )
                    .child(hint(format!("The ring tells how long to hold, at every level of motion. Held to the end: {}", self.left), cx)),
            )
    }
}
