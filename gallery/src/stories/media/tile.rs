use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*};
use tweak_ui::{
    Role, tokens,
    widgets::{PictureTile, add_tile, badge, hint, menu_meta, picture, picture_tile, picture_tile_skeleton},
};

use crate::{
    art::{art, name},
    stories::{page, row, section, setter, view},
};

const COVER: f32 = 92. / 118.;
const WIDE: f32 = 16. / 10.;

struct Tiles {
    picked: usize,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Tiles { picked: 0 })
}

fn cover(at: usize) -> PictureTile {
    picture_tile(("cover", at), picture(name(at), art(at)).ratio(COVER), name(at)).on_press(|_, _, _| {})
}

fn lead() -> PictureTile {
    picture_tile("lead", picture(name(0), art(0)).ratio(COVER), name(0)).on_press(|_, _, _| {})
}

fn wide(at: usize) -> PictureTile {
    picture_tile(("wide", at), picture(name(at), art(at)).ratio(WIDE), name(at)).on_press(|_, _, _| {})
}

impl Tiles {
    fn look(&self, at: usize, cx: &Context<Self>) -> PictureTile {
        let pick = setter(cx, |view: &mut Self, at| view.picked = at);
        let tile = picture_tile(("look", at), picture(name(at), art(at)).ratio(WIDE), name(at)).selected(self.picked == at);
        let tile = if self.picked == at { tile.badge(badge("In use", Role::Accent).solid().glyph("icons/check.svg")) } else { tile };
        tile.on_press(move |_, window, cx| pick(at, window, cx))
    }
}

impl Render for Tiles {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let held = |tile: PictureTile| tile.w(t.px(92.));
        let (check, minus) = ("icons/check.svg", "icons/minus.svg");
        let states = [
            held(cover(0)).note(Some(check), "27 mods", Role::Success),
            held(cover(1)).note(Some(check), "27 mods", Role::Success).selected(true),
            held(cover(3)).note(Some(check), "52 mods", Role::Success).corner("icons/star.svg"),
            held(cover(2)).note(Some("icons/inbox.svg"), "Needs an update", Role::Warning),
            held(cover(4)).note(Some(minus), "No table yet", Role::Neutral).disabled(true),
            held(picture_tile("none", picture("Silent Harbor", None).ratio(COVER), "Silent Harbor"))
                .note(Some(minus), "No table yet", Role::Neutral)
                .on_press(|_, _, _| {}),
        ];
        let look = |at, cx: &Context<Self>| self.look(at, cx).w(t.px(180.));
        page(cx)
            .child(
                section("A COVER, ONE BUTTON", cx)
                    .child(row(cx).items_start().gap(t.u(5.5)).children(states).child(picture_tile_skeleton(COVER, cx).w(t.px(92.))))
                    .child(hint(
                        "The ring goes around the picture, the wash under the whole tile. The title and the note are one line each.",
                        cx,
                    )),
            )
            .child(
                section("PICKED BY EYE", cx)
                    .child(
                        row(cx)
                            .items_start()
                            .child(look(0, cx).by(None, "Built in"))
                            .child(look(1, cx).by(Some(picture("Orbit", art(3))), "Orbit"))
                            .child(look(2, cx).by(Some(picture("Kite", None)), "Kite"))
                            .child(
                                add_tile("more", "icons/plus.svg", WIDE, "More themes")
                                    .note(None, "In the catalog", Role::Neutral)
                                    .on_press(|_, _, _| {})
                                    .w(t.px(180.)),
                            ),
                    )
                    .child(hint("The picked one has the accent's edge, a badge may say so over it. The last cell leads to more.", cx)),
            )
            .child(
                section("WORDS AROUND THE TITLE", cx).child(
                    row(cx)
                        .items_start()
                        .child(wide(3).w(t.px(240.)).aside("Mika Aoyama").trailing(menu_meta("3 looks", cx)))
                        .child(
                            wide(4)
                                .w(t.px(240.))
                                .aside("Somebody with a long name")
                                .trailing(badge("Installed", Role::Neutral).outline(None)),
                        )
                        .child(div().w(t.px(260.)).child(lead().note(Some(check), "24 mods", Role::Success).lead(
                            t.px(13.),
                            "Last played",
                            Some("Yesterday, 2 h 10 min".into()),
                        ))),
                ),
            )
    }
}
