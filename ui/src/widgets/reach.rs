//! Arrow keys between what a screen can focus, by where it lies: a screen used from a couch has no pointer.

use std::{cell::RefCell, cmp::Ordering, rc::Rc};

use gpui_kit::{App, Bounds, FocusHandle, ParentElement, Pixels, Window, base::ElementExt, px};

use super::Side;

type Stop = (FocusHandle, Bounds<Pixels>);

/// The stops of one view and where each lay when last drawn.
#[derive(Clone, Default)]
pub struct Reach(Rc<RefCell<Stops>>);

#[derive(Default)]
struct Stops {
    drawn: Vec<Stop>,
    /// The stop the last step up or down went to, and the column it is in: kept through a shorter or a wider line.
    column: Option<(FocusHandle, Pixels)>,
}

impl Reach {
    /// As the view's render begins: what it no longer draws is no stop.
    pub fn clear(&self) {
        self.0.borrow_mut().drawn.clear();
    }

    /// `element` as a stop; it or something in it tracks `focus`.
    pub fn stop<E: ParentElement>(&self, element: E, focus: &FocusHandle) -> E {
        let (stops, focus) = (self.0.clone(), focus.clone());
        element.on_prepaint(move |bounds, _, _| stops.borrow_mut().drawn.push((focus.clone(), bounds)))
    }

    /// Focuses the nearest stop on `side` of the focused one, else the first; `false` if there is none. Steps up and down
    /// keep to the column they began in.
    pub fn go(&self, side: Side, window: &mut Window, cx: &mut App) -> bool {
        let mut stops = self.0.borrow_mut();
        let Stops { drawn, column } = &mut *stops;
        let next = match drawn.iter().find(|(focus, _)| focus.is_focused(window)) {
            Some((focus, from)) => {
                let kept = column.take().filter(|(last, _)| last == focus).map(|(_, x)| x);
                let mut from = *from;
                if side.vertical() {
                    let x = kept.unwrap_or(from.center().x);
                    from.origin.x = x - from.size.width / 2.;
                    *column = Some((focus.clone(), x));
                }
                let costs = drawn.iter().filter_map(|(to, at)| Some((cost(side, &from, at)?, to)));
                let next = costs.min_by(|(a, _), (b, _)| a.partial_cmp(b).unwrap_or(Ordering::Equal)).map(|(_, to)| to.clone());
                if let (Some(next), Some((last, _))) = (&next, column.as_mut()) {
                    *last = next.clone();
                }
                next
            }
            None => drawn.first().map(|(focus, _)| focus.clone()),
        };
        drop(stops);
        let Some(next) = next else { return false };
        next.focus(window, cx);
        true
    }
}

/// How far `to` is from `from` going to `side`, none if it is not there. What is straight on comes before what is aside;
/// left and right never leave the line.
fn cost(side: Side, from: &Bounds<Pixels>, to: &Bounds<Pixels>) -> Option<(bool, f32)> {
    let ahead = match side {
        Side::Top => to.top() < from.top() && to.bottom() < from.bottom(),
        Side::Bottom => to.top() > from.top() && to.bottom() > from.bottom(),
        Side::Left => to.left() < from.left() && to.right() < from.right(),
        Side::Right => to.left() > from.left() && to.right() > from.right(),
    };
    let (gap, aside, straight) = if side.vertical() {
        let gap = if side == Side::Top { from.top() - to.bottom() } else { to.top() - from.bottom() };
        (gap, to.center().x - from.center().x, to.left() < from.right() && from.left() < to.right())
    } else {
        let gap = if side == Side::Left { from.left() - to.right() } else { to.left() - from.right() };
        (gap, to.center().y - from.center().y, to.top() < from.bottom() && from.top() < to.bottom())
    };
    if !ahead || !straight && !side.vertical() {
        return None;
    }
    // The way ahead weighs more: a little aside in the next line beats the one after it.
    let (gap, aside) = (f32::from(gap.max(px(0.))), f32::from(aside));
    Some((!straight, 13. * gap * gap + aside * aside))
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Context, IntoElement, Render, div, point, prelude::*, size};

    use super::*;
    use crate::testing::{app, window_of};

    fn at(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    fn nearest(side: Side, from: usize, stops: &[Bounds<Pixels>]) -> Option<usize> {
        let costs = stops.iter().enumerate().filter_map(|(at, to)| Some((cost(side, &stops[from], to)?, at)));
        costs.min_by(|a, b| a.partial_cmp(b).unwrap()).map(|(_, at)| at)
    }

    /// A button over two shelves of three, the second turned half a tile aside.
    fn home() -> Vec<Bounds<Pixels>> {
        let shelf = |x: f32, y: f32| (0..3).map(move |i| at(x + 110. * i as f32, y, 100., 150.));
        std::iter::once(at(0., 0., 80., 30.)).chain(shelf(0., 100.)).chain(shelf(-50., 300.)).collect()
    }

    #[test]
    fn the_arrows_go_along_a_shelf_and_across_to_the_nearest_of_the_next() {
        let home = home();
        assert_eq!(nearest(Side::Right, 1, &home), Some(2));
        assert_eq!(nearest(Side::Left, 3, &home), Some(2));
        assert_eq!(nearest(Side::Bottom, 2, &home), Some(5), "the one that shares most of the way down");
        assert_eq!(nearest(Side::Top, 5, &home), Some(2));
        assert_eq!(nearest(Side::Bottom, 0, &home), Some(1));
    }

    #[test]
    fn up_finds_what_is_aside_but_left_and_right_stay_on_the_line() {
        let home = home();
        assert_eq!(nearest(Side::Top, 3, &home), Some(0), "nothing is straight above the last of the shelf");
        assert_eq!(nearest(Side::Right, 3, &home), None);
        assert_eq!(nearest(Side::Left, 0, &home), None);
        assert_eq!(nearest(Side::Bottom, 5, &home), None);
    }

    #[test]
    fn steps_up_and_down_keep_the_column_through_a_wide_and_a_short_line() {
        // A line of one wide and one, a line of three, a line of one.
        let places = [at(0., 0., 210., 100.), at(220., 0., 100., 100.)]
            .into_iter()
            .chain((0..3).map(|i| at(110. * i as f32, 110., 100., 100.)))
            .chain([at(0., 220., 100., 100.)])
            .collect::<Vec<_>>();
        struct Board(Vec<(FocusHandle, Bounds<Pixels>)>);
        impl Render for Board {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().children(self.0.iter().map(|(focus, _)| div().track_focus(focus)))
            }
        }
        let mut cx = app();
        let stops: Vec<_> = cx.update(|cx| places.into_iter().map(|place| (cx.focus_handle(), place)).collect());
        let reach = Reach::default();
        reach.0.borrow_mut().drawn = stops.clone();
        let window = window_of(&mut cx, {
            let stops = stops.clone();
            |_| Board(stops)
        });
        cx.update_window(window, |_, window, cx| {
            let mut walk = |from: usize, sides: &[Side]| {
                stops[from].0.focus(window, cx);
                let went = sides.iter().map(|&side| {
                    reach.go(side, window, cx);
                    stops.iter().position(|(focus, _)| focus.is_focused(window)).unwrap()
                });
                went.collect::<Vec<_>>()
            };
            use Side::{Bottom, Left, Right, Top};
            assert_eq!(walk(3, &[Top, Bottom]), [0, 3], "back from the wide one to where it came from");
            assert_eq!(walk(4, &[Bottom, Top, Top]), [5, 4, 1], "the third, through a line that has only the first");
            assert_eq!(walk(4, &[Bottom, Top, Left, Top, Bottom]), [5, 4, 3, 0, 3], "aside starts a column anew");
            assert_eq!(walk(0, &[Right, Bottom]), [1, 4]);
        })
        .unwrap();
    }
}
