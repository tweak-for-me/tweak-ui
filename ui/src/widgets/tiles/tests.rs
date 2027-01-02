use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{AnyWindowHandle, Context, FocusHandle, Render, TestAppContext, point};

use super::*;
use crate::{
    testing::{app, draw, press, window_of},
    widgets::{Press, Reach, Side, navigable},
};

/// A grid of 100 x 150 and gaps of 10, at two device pixels in one of ours.
fn grid(width: f32, count: usize, set: impl FnOnce(&mut Grid)) -> Lines {
    let mut grid = Grid { least: size(px(100.), px(150.)), foot: px(0.), lines: None, lead: false };
    set(&mut grid);
    Lay::Grid(grid).lines(px(width), px(10.), count, 2.)
}

#[test]
fn a_grid_takes_as_many_as_fit_and_widens_them_in_their_shape() {
    let lines = |width, count| grid(width, count, |_| {});
    assert_eq!((lines(320., 7).across, lines(320., 7).tile), (3, size(px(100.), px(150.))));
    assert_eq!(lines(430., 7).across, 4);
    assert_eq!(lines(395., 7).tile, size(px(125.), px(187.5)));
    assert_eq!(lines(60., 7).across, 1, "one is made narrower where not even one fits");
    assert_eq!(lines(320., 7).height(), px(3. * 150. + 2. * 10.));
    assert_eq!(lines(320., 1).height(), px(150.));
}

#[test]
fn a_tile_is_whole_device_pixels_and_its_foot_does_not_grow_with_it() {
    for width in 320..430 {
        let lines = grid(width as f32, 7, |grid| grid.foot = px(38.3));
        let Size { width: wide, height } = lines.tile;
        let line = wide * lines.across as f32 + px(10.) * (lines.across - 1) as f32;
        assert!(f32::from(wide * 2.).fract() < 0.01 && f32::from(height * 2.).fract() < 0.01, "{wide:?} {height:?}");
        assert!(line <= px(width as f32) && line > px(width as f32 - lines.across as f32), "{line:?} of {width}");
        assert!((height - wide * 1.5 - px(38.3)).abs() <= px(0.5));
    }
}

#[test]
fn a_lead_tile_takes_two_columns_and_the_rest_close_up() {
    let lines = grid(430., 8, |grid| (grid.lead, grid.lines) = (true, Some(px(20.))));
    assert_eq!(lines.of(0), size(px(210.), px(150.)));
    assert_eq!((0..lines.lines()).map(|line| lines.on(line)).collect::<Vec<_>>(), [0..3, 3..7, 7..8]);
    assert_eq!((lines.cell(2), lines.cell(3)), (3, 4), "the last of the first line and the first of the next");
    assert_eq!(lines.height(), px(3. * 150. + 2. * 20.));
    assert!(!grid(100., 8, |grid| grid.lead = true).lead, "one column has no room for it");
}

#[test]
fn a_line_out_of_view_comes_by_whole_lines() {
    // Lines of 150 and gaps of 10, a view of 400 from the top of the grid.
    let lines = grid(320., 30, |_| {});
    let view = |from: f32| px(from)..px(from + 400.);
    assert_eq!(lines.reveal(px(200.), view(0.)), px(160.)..px(310.), "one in view is only itself");
    assert_eq!(lines.reveal(px(330.), view(0.)), px(160.)..px(560.), "the third is cut: the second is at the top");
    assert_eq!(lines.reveal(px(170.), view(320.)), px(160.)..px(310.), "the way up needs no more than the line");
}

#[derive(Default, Clone)]
struct Page {
    scroll: ScrollHandle,
    reach: Reach,
    built: Rc<RefCell<Vec<usize>>>,
    hit: Rc<Cell<Option<(u32, usize)>>>,
    at: Rc<Cell<(usize, usize)>>,
}

struct View(FocusHandle, Page);

const COUNT: usize = 5000;

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = self.1.clone();
        page.built.borrow_mut().clear();
        page.reach.clear();
        let tile = move |which: u32, page: Page| {
            move |i: usize, window: &mut Window, cx: &mut App| {
                let focus = window.use_keyed_state(("focus", i), cx, |_, cx| cx.focus_handle().tab_stop(true)).read(cx).clone();
                if which == 1 {
                    page.built.borrow_mut().push(i);
                }
                let (hit, at) = (page.hit.clone(), page.at.clone());
                let seen = focus.is_focused(window);
                if seen {
                    at.set(if which == 0 { (i, at.get().1) } else { (at.get().0, i) });
                }
                page.reach.stop(div().id(i).track_focus(&focus).on_activate(move |_, _, _| hit.set(Some((which, i)))), &focus)
            }
        };
        let (first, second) = self.1.at.get();
        let (shelf, grid) = (tile(0, page.clone()), tile(1, page.clone()));
        let arrows = page.reach.clone();
        navigable(div().size_full()).track_focus(&self.0).child(
            div()
                .id("page")
                .h(px(300.))
                .w(px(320.))
                .overflow_y_scroll()
                .track_scroll(&page.scroll)
                .on_key_down(move |event, window, cx| {
                    let side = match event.keystroke.key.as_str() {
                        "up" => Side::Top,
                        "down" => Side::Bottom,
                        "left" => Side::Left,
                        "right" => Side::Right,
                        _ => return,
                    };
                    arrows.go(side, window, cx);
                })
                .child(Tiles::shelf("shelf", size(px(100.), px(150.)), px(10.), 200, shelf).current(Some(first)))
                .child(Tiles::grid("grid", size(px(100.), px(50.)), px(10.), COUNT, grid).current(Some(second))),
        )
    }
}

fn opened() -> (TestAppContext, AnyWindowHandle, Page) {
    let (mut cx, page) = (app(), Page::default());
    let window = window_of(&mut cx, {
        let page = page.clone();
        move |root| View(root, page)
    });
    draw(&mut cx, window);
    (cx, window, page)
}

#[test]
fn only_the_lines_in_view_are_made_of_thousands() {
    let (mut cx, window, page) = opened();
    let lines = COUNT.div_ceil(3) as f32;
    assert_eq!(page.scroll.max_offset().y, px(150. + lines * 60. - 10. - 300.));
    assert!(page.built.borrow().len() < 20, "{:?}", page.built);
    page.scroll.set_offset(point(px(0.), px(-150. - 60. * 500.)));
    draw(&mut cx, window);
    let built = page.built.borrow().clone();
    assert!(built.contains(&1500) && built.len() < 35, "{built:?}");
    assert!(built.contains(&(COUNT - 1)) && built.contains(&0), "both ends stay for Tab");
}

#[test]
fn the_arrows_walk_a_shelf_past_its_edge_and_go_down_into_the_grid() {
    let (mut cx, window, page) = opened();
    press(&mut cx, window, "tab right right right right enter");
    assert_eq!(page.hit.take(), Some((0, 4)), "scrolled aside as it goes");
    press(&mut cx, window, "down enter");
    let (which, first) = page.hit.take().unwrap();
    assert!(which == 1 && first < 3, "{first}");
    press(&mut cx, window, "down down down down down down enter");
    assert_eq!(page.hit.take(), Some((1, first + 18)));
    assert!(page.scroll.offset().y < px(-200.), "the page follows");
    press(&mut cx, window, "up up up up up up up enter");
    assert_eq!(page.hit.take().map(|(which, _)| which), Some(0));
}
