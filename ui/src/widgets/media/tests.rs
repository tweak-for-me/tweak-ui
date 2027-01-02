use std::{cell::Cell, rc::Rc};

use gpui_kit::{AnyWindowHandle, App, Bounds, Pixels, TestAppContext, UniformListScrollHandle, Window, div, prelude::*, px};
use tweak_theme::Knobs;

use super::{PictureTile, media_row, picture, picture_tile};
use crate::{
    Role,
    testing::{click, draw, press, sample, set_knobs},
    widgets::{badge, long_list},
};

#[test]
fn a_tiles_foot_is_all_it_has_under_its_picture() {
    for noted in [false, true] {
        let (cx, _, seen) = sample(200., move |_, _| {
            let tile = picture_tile("tile", picture("Tile", None).ratio(1.), "Tile");
            let tile = if noted { tile.note(None, "27 mods", Role::Success) } else { tile };
            tile.into_any_element()
        });
        let foot = cx.update(|cx| PictureTile::foot(noted, cx));
        let under = seen.get().size.height - px(200.);
        assert!((under - foot).abs() <= px(1.), "{under:?} against {foot:?}");
    }
}

#[test]
fn a_tile_is_one_button_and_a_disabled_one_takes_neither_press_nor_focus() {
    for disabled in [false, true] {
        let hits = Rc::new(Cell::new(0));
        let (mut cx, window, _) = sample(200., {
            let hits = hits.clone();
            move |_, _| {
                let hits = hits.clone();
                let tile = picture_tile("tile", picture("Tile", None).ratio(1.), "Tile").disabled(disabled);
                tile.on_press(move |_, _, _| hits.set(hits.get() + 1)).into_any_element()
            }
        });
        click(&mut cx, window, 100., 100.);
        press(&mut cx, window, "tab enter");
        assert_eq!(hits.get(), if disabled { 0 } else { 2 });
    }
}

/// The ring, 3 px wide.
fn rings(cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<Bounds<Pixels>> {
    cx.update_window(window, |_, window, _| {
        let scale = window.scale_factor();
        let rings = window.painted_quads().into_iter().filter(|quad| quad.border_widths.top.0 == 3. * scale);
        rings.map(|quad| quad.bounds.map(|value| px(value.0 / scale))).collect()
    })
    .unwrap()
}

#[test]
fn a_tiles_ring_is_around_its_picture_alone() {
    let (mut cx, window, _) = sample(200., |_, _| {
        let tile = picture_tile("tile", picture("Tile", None).ratio(1.), "Tile").note(None, "27 mods", Role::Success);
        tile.on_press(|_, _, _| {}).into_any_element()
    });
    assert!(rings(&mut cx, window).is_empty());
    press(&mut cx, window, "tab");
    let rings = rings(&mut cx, window);
    let ring = rings.iter().skip(1).fold(*rings.first().expect("a ring"), |all, ring| all.union(ring));
    assert_eq!((ring.top(), ring.bottom()), (px(-6.), px(206.)));
}

#[test]
fn a_media_row_keeps_its_pitch_for_large_text_and_long_names() {
    for body in [13., 15., 17., 20.] {
        let heights =
            [("A", "B", "C"), ("A long title that will not fit", "And a line of text that is as long as that", "")].map(|(a, b, c)| {
                let (mut cx, window, seen) = sample(200., move |_, cx| {
                    let row = media_row("row", picture("P", None), a, b, c);
                    let row = if c.is_empty() { row.trailing(badge("Withdrawn", Role::Danger)) } else { row };
                    let _ = cx;
                    row.into_any_element()
                });
                cx.update(|cx| set_knobs(cx, Knobs { text: body, ..Knobs::default() }));
                draw(&mut cx, window);
                draw(&mut cx, window);
                seen.get().size.height
            });
        assert_eq!(heights[0], heights[1]);
        assert_eq!(heights[0], px(72.), "{body}: {heights:?}");
    }
}

#[test]
fn a_list_of_media_rows_picks_by_press_and_by_key() {
    let picked = Rc::new(Cell::new(0));
    let (mut cx, window, _) = sample(200., {
        let picked = picked.clone();
        move |_, _| {
            let picked = picked.clone();
            let rows = |range: std::ops::Range<usize>, _: &mut Window, _: &mut App| {
                range.map(|at| media_row(at, picture("P", None), format!("Row {at}"), "", "")).collect()
            };
            let list = long_list(div().id("list").h(px(300.)), "Rows", 1000, Some(0), &UniformListScrollHandle::new(), rows);
            list.on_pick(move |at, _, _| picked.set(at)).into_any_element()
        }
    });
    click(&mut cx, window, 20., 80.);
    assert_eq!(picked.get(), 1);
    press(&mut cx, window, "end enter");
    assert_eq!(picked.get(), 999);
}

#[test]
fn a_missing_picture_shows_the_first_letter_that_reads_as_one() {
    assert_eq!(super::picture::letter("xX_kurokami_Xx"), "X");
    assert_eq!(super::picture::letter("!!! free"), "F");
    assert_eq!(super::picture::letter("ボス攻略"), "ボ");
    assert_eq!(super::picture::letter("..."), ".");
}
