use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*, px};
use tweak_ui::{
    Radius, tokens,
    widgets::{RadioLook, radio_group},
};

use crate::stories::{page, section, setter, view};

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
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Radios { quality: 1, side: 0, source: 0, shape: 0 })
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
