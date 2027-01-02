use gpui_kit::{AnyElement, AnyView, App, Context, IntoElement, Render, Window, div, prelude::*};
use tweak_ui::{
    tokens,
    widgets::{hint, picture, skeleton},
};

use crate::{
    art::{art, name},
    stories::{page, row, section, view},
};

struct Pictures;

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Pictures)
}

impl Render for Pictures {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let sizes = [16., 20., 32., 40., 64.];
        let sample = |label: &'static str, cover: AnyElement| {
            div().w(t.px(if label == "16:10" { 160. } else { 72. })).flex().flex_col().gap(t.u(2.)).child(cover).child(hint(label, cx))
        };
        let of = |ratio: f32, name: &'static str, art| picture(name, art).ratio(ratio).into_any_element();
        page(cx)
            .child(
                section("SQUARES", cx)
                    .child(row(cx).children(sizes.iter().enumerate().map(|(at, &side)| picture(name(at), art(at)).size(side))))
                    .child(row(cx).children(sizes.iter().enumerate().map(|(at, &side)| picture(name(at), None).size(side))))
                    .child(row(cx).children(sizes.iter().enumerate().map(|(at, &side)| picture(name(at), art(at)).size(side).dimmed(true))))
                    .child(hint(
                        "16 to 64 px, the corners by the size. With no image, the name's first letter. Dimmed: off, or cannot be used.",
                        cx,
                    )),
            )
            .child(
                section("COVERS", cx)
                    .child(
                        row(cx)
                            .items_start()
                            .child(sample("3:4", of(0.75, name(0), art(0))))
                            .child(sample("1:1", of(1., name(1), art(1))))
                            .child(sample("16:10", of(1.6, name(2), art(2))))
                            .child(sample("Loading", skeleton(cx).w_full().aspect_ratio(1.).into_any_element()))
                            .child(sample("Not there", of(1., name(1), None)))
                            .child(sample("Broken", of(1., name(3), Some("missing/picture.png".into())))),
                    )
                    .child(hint("As wide as its box, in a shape. With no image, the name.", cx)),
            )
    }
}
