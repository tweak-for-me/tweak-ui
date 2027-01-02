use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::widgets::{Size, hint, picture, segmented};

use crate::{
    art::{art, name},
    stories::{page, section, setter, view},
};

struct Segments {
    mode: usize,
    seen: usize,
    size: usize,
    limit: usize,
    place: usize,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Segments { mode: 0, seen: 0, size: 1, limit: 1, place: 0 })
}

impl Render for Segments {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx)
            .child(section("TWO", cx).child(segmented(
                "mode",
                "Mode",
                ["Dark", "Light"],
                self.mode,
                setter(cx, |this: &mut Self, at| this.mode = at),
            )))
            .child(section("THREE", cx).child(segmented(
                "size",
                "Size",
                ["Small", "Medium", "Large"],
                self.size,
                setter(cx, |this: &mut Self, at| this.size = at),
            )))
            .child(
                section("IN A ROW OF CONTROLS", cx)
                    .child(
                        segmented("size-md", "Size", ["7.5", "7.7"], self.size.min(1), setter(cx, |this: &mut Self, at| this.size = at))
                            .size(Size::Md),
                    )
                    .child(hint("`.size(..)`: as tall as a control of that size; without it, the compact track.", cx)),
            )
            .child(
                section("GLYPHS", cx)
                    .child(
                        segmented("seen", "Shown", ["Shown", "Hidden"], self.seen, setter(cx, |this: &mut Self, at| this.seen = at))
                            .icons(["icons/eye.svg", "icons/eye-off.svg"]),
                    )
                    .child(hint("`.icons(..)`: a glyph per cell; the label stays its name and shows as its tip.", cx)),
            )
            .child(
                section("WITH PICTURES", cx).child(
                    segmented(
                        "place",
                        "Place",
                        ["Our own", name(0), name(1)],
                        self.place,
                        setter(cx, |this: &mut Self, at| this.place = at),
                    )
                    .size(Size::Md)
                    .leads([None, Some(0), Some(1)].map(|at| at.map(|at| picture(name(at), art(at)).size(16.).decoration()))),
                ),
            )
            .child(section("DISABLED", cx).child(segmented("locked", "Period", ["Day", "Week"], 0, |_, _, _| {}).disabled(true)))
            .child(
                section("DIVIDED", cx)
                    .child(
                        segmented(
                            "limit",
                            "Limit",
                            ["500 MB", "1 GB", "2 GB", "5 GB", "None"],
                            self.limit,
                            setter(cx, |this: &mut Self, at| this.limit = at),
                        )
                        .divided(),
                    )
                    .child(hint(
                        "A hairline between the cells where the style frames its track (a solid pick); a well keeps its gaps.",
                        cx,
                    )),
            )
    }
}
