use std::collections::HashMap;

use gpui_kit::{AnyView, App, Context, Entity, FocusHandle, IntoElement, Render, ScrollHandle, Window, div, prelude::*, size};
use tweak_ui::{
    Role, far, tokens,
    widgets::{PictureTile, Reach, Side, Tiles, hint, panel, picture, picture_tile, switch},
};

use crate::{
    art::{art, name},
    stories::{labelled, page, row, section, setter, view},
};

const COUNT: usize = 3000;

struct Grid {
    afar: bool,
    at: usize,
    handles: HashMap<usize, FocusHandle>,
    reach: Reach,
    scroll: ScrollHandle,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Grid { afar: false, at: 0, handles: HashMap::new(), reach: Reach::default(), scroll: ScrollHandle::new() })
}

fn made(this: &Entity<Grid>, i: usize, lead: bool, window: &Window, cx: &mut App) -> PictureTile {
    let (focus, reach) = this.update(cx, |view, cx| {
        let focus = view.handles.entry(i).or_insert_with(|| cx.focus_handle().tab_stop(true)).clone();
        if focus.is_focused(window) {
            view.at = i;
        }
        (focus, view.reach.clone())
    });
    let tile = picture_tile(i, picture(name(i), art(i)).ratio(0.9), format!("{} {}", name(i), i + 1)).track_focus(&focus);
    let tile = match i % 4 {
        3 => tile.note(Some("icons/minus.svg"), "No table yet", Role::Neutral),
        _ => tile.note(Some("icons/check.svg"), format!("{} mods", 12 + i % 40), Role::Success),
    };
    let tile = if lead { tile.lead(tokens(cx).px(12.), "Last played", Some("Yesterday, 2 h 10 min".into())) } else { tile };
    reach.stop(tile.on_press(|_, _, _| {}), &focus)
}

impl Render for Grid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.reach.clear();
        let t = tokens(cx);
        let turn = setter(cx, |view: &mut Self, ()| view.afar ^= true);
        let (this, at, reach) = (cx.entity(), self.at, self.reach.clone());
        let grid = move |cx: &App| {
            let t = tokens(cx);
            let make = move |i: usize, window: &mut Window, cx: &mut App| made(&this, i, i == 0, window, cx);
            let least = size(t.px(104.), t.px(104. / 0.9));
            Tiles::grid("grid", least, t.px(13.), COUNT, make)
                .foot(PictureTile::foot(true, cx))
                .line_gap(t.px(16.))
                .lead()
                .current(Some(at))
        };
        let grid = if self.afar { far(|| grid(cx)).into_any_element() } else { grid(cx).into_any_element() };
        let scrolled = div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .on_key_down(move |event, window, cx| {
                let side = match event.keystroke.key.as_str() {
                    "up" => Side::Top,
                    "down" => Side::Bottom,
                    "left" => Side::Left,
                    "right" => Side::Right,
                    _ => return,
                };
                reach.go(side, window, cx);
            })
            .child(grid);
        page(cx).child(
            section("THOUSANDS OF TILES, THE FIRST TWO COLUMNS WIDE", cx)
                .child(row(cx).child(labelled(switch("afar", "From afar", self.afar, cx).on_press(move |_, window, cx| turn((), window, cx)), "From afar", cx)))
                .child(panel(cx).w(t.px(920.)).h(t.px(560.)).p(t.u(3.)).child(scrolled))
                .child(hint("The arrows go to the nearest tile that way, keep to their column and scroll by whole rows. Only what is in view is made.", cx)),
        )
    }
}
