use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*, px};
use tweak_ui::{
    Radius, Role, tokens,
    widgets::{Press, RadioLook, Size, Variant, badge, button, hint, icon, panel, picture, radio_group},
};

use crate::{
    art::{art, name},
    stories::{page, section, setter, view},
};

const QUALITY: [&str; 3] = ["Low", "Medium", "High"];
const SOURCES: [(&str, &str); 3] = [
    ("Catalog: Dust Protocol", "the catalog's match · 14 mods"),
    ("Import a table...", "a file you downloaded"),
    ("None for now", "add one later"),
];

struct Radios {
    quality: usize,
    side: usize,
    source: usize,
    shape: usize,
    place: usize,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Radios { quality: 1, side: 0, source: 0, shape: 0, place: 1 })
}

impl Render for Radios {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let shape = |round: f32| {
            div()
                .w_full()
                .h(px(56.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_t(tk.radius(Radius::Base))
                .bg(tk.color.hover)
                .child(div().size(px(24.)).rounded(px(round)).bg(tk.color.accent.base))
        };
        page(cx)
            .child(section("VERTICAL", cx).child(radio_group(
                "quality",
                "Quality",
                QUALITY,
                self.quality,
                setter(cx, |this: &mut Self, at| this.quality = at),
            )))
            .child(
                section("HORIZONTAL", cx)
                    .child(radio_group("side", "Side", QUALITY, self.side, setter(cx, |this: &mut Self, at| this.side = at)).horizontal()),
            )
            .child(
                section("ROWS", cx).child(
                    radio_group(
                        "source",
                        "Source",
                        SOURCES.map(|(name, _)| name),
                        self.source,
                        setter(cx, |this: &mut Self, at| this.source = at),
                    )
                    .look(RadioLook::Rows)
                    .hints(SOURCES.map(|(_, hint)| hint))
                    .w_full()
                    .max_w(px(480.)),
                ),
            )
            .child(
                section("ROWS IN A CARD, WITH PICTURES AND ENDS", cx)
                    .child(
                        panel(cx).w(px(560.)).px(tk.u(4.)).child(
                            radio_group(
                                "place",
                                "Place",
                                ["Our own", name(0), name(1)],
                                self.place,
                                setter(cx, |this: &mut Self, at| this.place = at),
                            )
                            .look(RadioLook::Rows)
                            .divided()
                            .leads([
                                Some(icon("icons/folder.svg", 16., tk.color.text_3).into_any_element()),
                                Some(picture(name(0), art(0)).size(20.).decoration().into_any_element()),
                                Some(picture(name(1), None).size(20.).decoration().into_any_element()),
                            ])
                            .trailing([
                                Some(hint("The list and the page", cx).into_any_element()),
                                Some(badge("In place", Role::Accent).into_any_element()),
                                Some(
                                    button("other", "Use this one", Variant::Outline, Role::Neutral, Size::Sm, cx)
                                        .on_press(|_, _, _| {})
                                        .into_any_element(),
                                ),
                            ]),
                        ),
                    )
                    .child(hint("A press on words or a badge at the end is the option's; one on a button is the button's.", cx)),
            )
            .child(section("DISABLED", cx).child(radio_group("locked", "Quality", QUALITY, 1, |_, _, _| {}).horizontal().disabled(true)))
            .child(
                section("TILES", cx).child(
                    radio_group(
                        "shape",
                        "Shape",
                        ["Round", "Soft", "Square"],
                        self.shape,
                        setter(cx, |this: &mut Self, at| this.shape = at),
                    )
                    .look(RadioLook::Tiles(3))
                    .pictures([12., 6., 0.].map(shape))
                    .w(px(300.)),
                ),
            )
    }
}
