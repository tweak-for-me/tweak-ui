use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::widgets::{RadioLook, radio_group};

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
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Radios { quality: 1, side: 0, source: 0 })
}

impl Render for Radios {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
    }
}
