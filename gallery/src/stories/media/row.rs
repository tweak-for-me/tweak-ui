use gpui_kit::{AnyElement, AnyView, App, Context, IntoElement, Render, UniformListScrollHandle, Window, div, prelude::*};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{MediaRow, badge, hint, long_list, media_row, media_row_skeleton, panel, picture, progress_ring, text},
};

use crate::{
    art::{art, name},
    stories::{page, row, section, setter, view},
};

const ROWS: usize = 4000;

struct Rows {
    picked: usize,
    scroll: UniformListScrollHandle,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Rows { picked: 2, scroll: UniformListScrollHandle::new() })
}

fn trailing(at: usize, cx: &App) -> Option<AnyElement> {
    let state = match at % 7 {
        1 => {
            let share = text(Text::Meta, "68 %", cx).text_color(tokens(cx).color.text_2);
            return Some(row(cx).child(progress_ring(("ring", at), "Downloading", 0.68, 14., cx)).child(share).into_any_element());
        }
        2 => badge("Installed", Role::Neutral).glyph("icons/check.svg"),
        3 => badge("Off", Role::Neutral).outline(None),
        4 => badge("Update", Role::Accent).glyph("icons/inbox.svg"),
        5 => badge("Withdrawn", Role::Danger).glyph("icons/triangle-alert.svg"),
        _ => return None,
    };
    Some(state.into_any_element())
}

fn made(at: usize, picked: bool, cx: &App) -> MediaRow {
    let (title, line) = match at % 7 {
        5 => ("Kartenfortschritt-Abgleich für Sammelnde und Entdecker", "Gleicht gefundene Sammelobjekte mit kartenhelfer.example ab"),
        6 => ("ボス攻略タイマー", "ボス戦の時間を画面の端に表示します"),
        _ => (name(at), "Counts your tries and the time on each of them"),
    };
    let image = if at % 7 == 4 { None } else { art(at) };
    let row = media_row(("row", at), picture(name(at), image).dimmed(at % 7 == 5), title, line, "Mika Aoyama · Themes");
    let row = if at == 2 { row.highlights([None, Some(12..17), None]) } else { row };
    match trailing(at, cx) {
        Some(trailing) => row.trailing(trailing).selected(picked),
        None => row.selected(picked),
    }
}

impl Render for Rows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let picked = self.picked;
        let list = long_list(div().id("list").size_full(), "Things", ROWS, Some(picked), &self.scroll, move |range, _, cx| {
            range.map(|at| made(at, at == picked, cx)).collect()
        })
        .on_pick(setter(cx, |view: &mut Self, at| view.picked = at));
        let boxed = || panel(cx).w(t.px(380.)).h(t.px(560.)).p(t.u(1.5));
        page(cx)
            .child(
                div()
                    .flex()
                    .gap(t.u(8.))
                    .child(section("ONE HEIGHT, WHATEVER THE TEXT", cx).child(boxed().child(list)))
                    .child(section("LOADING", cx).child(boxed().children((0..6).map(|at| media_row_skeleton(at, cx))))),
            )
            .child(hint("Each line is cut with an ellipsis, its tip says all of it. A list of thousands makes only the rows in view.", cx))
    }
}
