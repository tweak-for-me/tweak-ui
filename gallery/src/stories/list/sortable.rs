use gpui_kit::{AnyView, App, Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use tweak_ui::{
    tokens,
    widgets::{SortRow, hint, icon, picture, sortable, switch_pair},
};

use crate::{
    art::{art, name},
    stories::{page, section, view},
};

struct Demo {
    /// Each row's picture and whether it is on, in the user's order.
    rows: Vec<(usize, bool)>,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Demo { rows: vec![(0, true), (2, true), (3, false), (4, true)] })
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let rows = self.rows.iter().map(|&(at, on)| {
            let title: SharedString = name(at).into();
            let moves = ["up", "down"].map(|way| format!("Move {title} {way}").into());
            let flip = cx.listener(move |view, _, _, cx| {
                view.rows.iter_mut().filter(|row| row.0 == at).for_each(|row| row.1 = !row.1);
                cx.notify();
            });
            let row = SortRow::new(at, title.clone(), moves).dimmed(!on).trailing(switch_pair("on", title.clone(), on, cx).on_press(flip));
            match at {
                2 => row.lead(icon("icons/inbox.svg", 16., tokens(cx).color.text_2)).hint("The app's own"),
                _ => row.lead(picture(title, art(at)).size(20.)).hint("From a pack"),
            }
        });
        let rows: Vec<_> = rows.collect();
        let list = sortable(
            "places",
            "On the page",
            rows,
            |name, place| format!("{name}, now {place}"),
            move |from, to, _, cx| {
                this.update(cx, |view, cx| {
                    let row = view.rows.remove(from);
                    view.rows.insert(to, row);
                    cx.notify();
                });
            },
        );
        page(cx).child(
            section("SORTABLE", cx).child(list.w(px(740.))).child(hint(
                "Drag a row by its grip, or press its buttons: the focus goes with the row. Escape lets a held one go back.",
                cx,
            )),
        )
    }
}
