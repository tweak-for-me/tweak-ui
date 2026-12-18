use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*, px};
use tweak_ui::widgets::{Size, WithTip, hint, switch, switch_pair, tip};

use tweak_ui::{Text, widgets::text};

use crate::stories::{labelled, page, section, view};

const ITEMS: [&str; 3] = ["Keyboard shortcuts", "Sound cues", "Start at login"];

struct Switches([bool; 3]);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Switches([true, false, true]))
}

impl Render for Switches {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx)
            .child(section("PLAYGROUND", cx).children(ITEMS.iter().enumerate().map(|(at, &label)| {
                labelled(
                    switch(("switch", at), label, self.0[at], cx).on_press(cx.listener(move |this, _, _, cx| {
                        this.0[at] = !this.0[at];
                        cx.notify();
                    })),
                    label,
                    cx,
                )
            })))
            .child(
                section("AS AN ELEMENT", cx).child(
                    div()
                        .flex()
                        .items_center()
                        .w(px(320.))
                        .child(text(Text::Body, "Layout styles and a tooltip, as on any element", cx))
                        .child(
                            switch("composed", "Composed", self.0[0], cx)
                                .ml_auto()
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.0[0] = !this.0[0];
                                    cx.notify();
                                }))
                                .tip(tip("The switch has a tooltip and sits at the end of its row")),
                        ),
                ),
            )
            .child(
                section("PAIR, WHATEVER THE STYLE", cx)
                    .child(labelled(
                        switch_pair("pair", "Sound cues", self.0[1], cx).on_press(cx.listener(|this, _, _, cx| {
                            this.0[1] = !this.0[1];
                            cx.notify();
                        })),
                        "A toggle that names its state",
                        cx,
                    ))
                    .child(labelled(
                        switch_pair("pair-small", "Small", self.0[1], cx).size(Size::Sm).on_press(cx.listener(|this, _, _, cx| {
                            this.0[1] = !this.0[1];
                            cx.notify();
                        })),
                        "Small, in a menu's row",
                        cx,
                    ))
                    .child(labelled(
                        switch_pair("pair-dense", "Dense", self.0[1], cx).size(Size::Sm).dense().h(px(22.)).on_press(cx.listener(|this, _, _, cx| {
                            this.0[1] = !this.0[1];
                            cx.notify();
                        })),
                        "Dense cells, custom height",
                        cx,
                    ))
                    .child(labelled(switch_pair("pair-locked-on", "Locked on", true, cx).disabled(true), "Locked, on: not lit", cx))
                    .child(labelled(switch_pair("pair-locked-off", "Locked off", false, cx).disabled(true), "Locked, off", cx))
                    .child(hint("`switch_pair`: the cells under any style; a `switch` above is a thumb where the style picks soft (the web preset).", cx)),
            )
            .child(
                section("DISABLED", cx)
                    .child(labelled(switch("disabled-on", "Disabled on", true, cx).disabled(true), "On, no press, no focus", cx))
                    .child(labelled(switch("disabled-off", "Disabled off", false, cx).disabled(true), "Off", cx)),
            )
    }
}
