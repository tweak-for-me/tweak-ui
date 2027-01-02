//! Rows whose order is the user's: a grip to drag one by, two buttons for the keys and a controller. The caller keeps the
//! order; the rows slide to where it puts them.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Context, CursorStyle, Div, DragMoveEvent, ElementId, Empty, Entity, IntoElement, MouseButton, MouseUpEvent, Pixels,
    Render, RenderOnce, Role as Aria, SharedString, Stateful, Subscription, Window, accesskit::Live, base::StyledExt, div, prelude::*, px,
};

use super::{
    Press,
    button::{glyph, icon, icon_button},
    clipped,
    control::on_escape,
    forward::{bare, dress, element},
    panel, pop, styled,
};
use crate::{
    Radius, Text, Tokens,
    motion::{slide_in, slide_to},
    tokens,
};

const ROW: f32 = 44.;
const LINE: Pixels = px(1.);
const GLYPH: f32 = 14.;
const BUTTON: f32 = 24.;
/// A button at its end of the list.
const SPENT: f32 = 0.3;

/// A row of a `sortable`.
pub struct SortRow {
    key: ElementId,
    name: SharedString,
    moves: [SharedString; 2],
    lead: Option<AnyElement>,
    hint: Option<SharedString>,
    trailing: Option<AnyElement>,
    dimmed: bool,
}

impl SortRow {
    /// `key` is the row's own, whatever its place; `moves` name its two buttons, up and down.
    pub fn new(key: impl Into<ElementId>, name: impl Into<SharedString>, moves: [SharedString; 2]) -> Self {
        Self { key: key.into(), name: name.into(), moves, lead: None, hint: None, trailing: None, dimmed: false }
    }

    /// A 20 px picture or a glyph before the name.
    pub fn lead(mut self, lead: impl IntoElement) -> Self {
        self.lead = Some(lead.into_any_element());
        self
    }

    /// Words at the row's end.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// After the buttons: a switch.
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    /// Its name in a quieter ink: it has a place, and is off.
    pub fn dimmed(mut self, dimmed: bool) -> Self {
        self.dimmed = dimmed;
        self
    }
}

/// What the grip of a list's row carries. It draws nothing under the pointer: the row itself follows.
#[derive(Clone)]
struct Dragged(ElementId);

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

struct Held {
    from: usize,
    /// How far under the row's top the pointer took it.
    grab: Pixels,
    _escape: Subscription,
}

#[derive(Default)]
struct Sorting {
    held: Option<Held>,
    numbers: Vec<SharedString>,
    names: Vec<SharedString>,
    /// The row held or let go last, where it was then, and where among the others that is.
    row: Option<ElementId>,
    top: Pixels,
    to: usize,
    /// Counts the releases: each is a move of its own to the row's place.
    releases: usize,
    /// The last move, for who does not see it.
    said: SharedString,
}

impl Sorting {
    /// The row held goes from here to its place: where it was taken, and where it is let go.
    fn let_go(&mut self, cx: &mut Context<Self>) -> Option<(usize, usize)> {
        let held = self.held.take()?;
        self.releases += 1;
        cx.notify();
        Some((held.from, self.to))
    }
}

type OnMove = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;
type Said = Rc<dyn Fn(&SharedString, usize) -> SharedString>;

/// Rows in the user's order, on a panel.
#[derive(IntoElement)]
pub struct Sortable {
    id: ElementId,
    name: SharedString,
    rows: Vec<SortRow>,
    said: Said,
    on_move: OnMove,
    root: Stateful<Div>,
}

/// `said` tells a move, by the row's name and its place from 1, to who does not see it. `on_move` hears `(from, to)`.
pub fn sortable<S: Into<SharedString>>(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    rows: impl IntoIterator<Item = SortRow>,
    said: impl Fn(&SharedString, usize) -> S + 'static,
    on_move: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
) -> Sortable {
    let id = id.into();
    Sortable {
        root: div().id(id.clone()),
        id,
        name: name.into(),
        rows: rows.into_iter().collect(),
        said: Rc::new(move |name, place| said(name, place).into()),
        on_move: Rc::new(on_move),
    }
}

element!(Sortable, root, stateful);

/// Where row `at` stands while the one at `from` is held over `to`.
fn slot(at: usize, from: usize, to: usize) -> usize {
    match at {
        _ if at == from => to,
        _ if from < at && at <= to => at - 1,
        _ if to <= at && at < from => at + 1,
        _ => at,
    }
}

/// The place a row with its top at `top` is nearest to.
fn nearest(top: Pixels, pitch: Pixels, count: usize) -> usize {
    ((top / pitch).round().max(0.) as usize).min(count - 1)
}

impl RenderOnce for Sortable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, rows, said, on_move, root } = self;
        let (root, style) = bare(root);
        let state = window.use_keyed_state((id.clone(), "sorting"), cx, |_, _| Sorting::default());
        let count = rows.len();
        let dragging = cx.dragged::<Dragged>().is_some_and(|drag| drag.0 == id);
        state.update(cx, |state, _| {
            if let Some(held) = &state.held
                && (!dragging || state.to >= count || rows.get(held.from).map(|r| &r.key) != state.row.as_ref())
            {
                state.held = None;
            }
            state.numbers.extend((state.numbers.len()..count).map(|i| SharedString::from((i + 1).to_string())));
            if !state.names.iter().eq(rows.iter().map(|r| &r.name)) {
                state.names.clear();
                state.names.extend(rows.iter().map(|r| r.name.clone()));
            }
        });
        let pitch = tokens(cx).px(ROW) + LINE;
        let now = state.read(cx);
        let (held, last, top, to, releases) = (now.held.as_ref().map(|held| held.from), now.row.clone(), now.top, now.to, now.releases);
        let go: OnMove = {
            let state = state.clone();
            Rc::new(move |from, to, window, cx| {
                state.update(cx, |state, cx| {
                    state.said = said(&state.names[from], to + 1);
                    cx.notify();
                });
                on_move(from, to, window, cx);
            })
        };
        let mover = Mover { list: id, count, state: state.clone(), go };
        let mut lifted = None;
        let mut children = Vec::with_capacity(count);
        window.with_id(mover.list.clone(), |window| {
            for (at, row) in rows.into_iter().enumerate() {
                let place = held.map_or(at, |from| slot(at, from, to));
                let still = pitch * slide_to((row.key.clone(), "y"), place as f32, window, cx);
                let (under_pointer, last) = (held == Some(at), last.as_ref() == Some(&row.key));
                // Let go, it goes from where it was to its place.
                let settled = if last && releases > 0 { slide_in(ElementId::from(("release", releases)), window, cx) } else { 1. };
                let y = if under_pointer { top } else { top + (still - top) * settled };
                let face = row.face(at, place, &mover, cx).top(y);
                match under_pointer {
                    true => lifted = Some(lift(face, cx)),
                    false => children.push(face),
                }
            }
        });
        let t = tokens(cx);
        let lines =
            (1..count).map(|at| div().absolute().left(t.u(2.5)).right(t.u(2.5)).top(pitch * at as f32 - LINE).h(LINE).bg(t.color.stroke_1));
        let said = state.read(cx).said.clone();
        let live = div().id("said").absolute().size(px(1.)).role(Aria::Status).aria_label(said).aria_live(Live::Polite);
        let (drop, Mover { list, state, .. }) = (mover.release(), mover);
        dress(root, panel(cx))
            .relative()
            .h(pitch * count as f32 + LINE)
            .role(Aria::List)
            .aria_label(name)
            .on_drag_move(move |event: &DragMoveEvent<Dragged>, _, cx| {
                if event.drag(cx).0 != list {
                    return;
                }
                let y = event.event.position.y - event.bounds.top();
                state.update(cx, |state, cx| {
                    let Some(held) = &state.held else { return };
                    state.top = (y - held.grab).clamp(px(0.), pitch * (count - 1) as f32);
                    state.to = nearest(state.top, pitch, count);
                    cx.notify();
                });
            })
            .on_mouse_up(MouseButton::Left, drop.clone())
            .on_mouse_up_out(MouseButton::Left, drop)
            .children(lines)
            .children(children)
            .children(lifted)
            .child(live)
            .refine_style(&style)
    }
}

/// What every row of a list moves itself by.
struct Mover {
    list: ElementId,
    count: usize,
    state: Entity<Sorting>,
    go: OnMove,
}

impl Mover {
    /// The end of a drag, wherever the pointer is.
    fn release(&self) -> impl Fn(&MouseUpEvent, &mut Window, &mut App) + Clone + 'static {
        let (state, go) = (self.state.clone(), self.go.clone());
        move |_, window, cx| {
            if let Some((from, to)) = state.update(cx, Sorting::let_go)
                && from != to
            {
                go(from, to, window, cx);
            }
        }
    }
}

/// The row under the pointer, over the others.
fn lift(row: Stateful<Div>, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    dress(row, pop(cx)).rounded(t.radius(Radius::Base)).border_color(t.color.accent.edge)
}

/// A grip's dots: the stock bundle has no glyph for it.
fn dots(t: &Tokens) -> Div {
    let dot = || div().size(t.px(2.)).rounded(t.radius(Radius::Full).min(t.px(1.))).bg(t.color.text_4);
    let column = || div().flex().flex_col().gap(t.px(2.)).children([dot(), dot(), dot()]);
    div().w(t.px(GLYPH)).flex().flex_none().justify_center().gap(t.px(2.)).children([column(), column()])
}

impl SortRow {
    fn face(self, at: usize, place: usize, mover: &Mover, cx: &App) -> Stateful<Div> {
        let Self { key, name, moves: [up, down], lead, hint, trailing, dimmed } = self;
        let t = tokens(cx);
        let c = t.color;
        let (taking, taken) = (mover.state.clone(), key.clone());
        let top = (t.px(ROW) + LINE) * at as f32;
        let grip = div().id("grip").h_full().flex().items_center().pl(t.u(2.5)).cursor(CursorStyle::OpenHand).child(dots(t)).on_drag(
            Dragged(mover.list.clone()),
            move |list, grab, window, cx| {
                let back = taking.clone();
                let escape = on_escape(window, cx, move |window, cx| {
                    back.update(cx, Sorting::let_go);
                    cx.stop_active_drag(window)
                });
                taking.update(cx, |state, cx| {
                    (state.held, state.row) = (Some(Held { from: at, grab: grab.y, _escape: escape }), Some(taken.clone()));
                    (state.top, state.to) = (top, at);
                    cx.notify();
                });
                cx.new(|_| list.clone())
            },
        );
        let step = |id: &'static str, name: SharedString, path: &'static str, to: Option<usize>| {
            let (go, ink) = (mover.go.clone(), c.text_3);
            icon_button(id, name, icon(path, GLYPH, ink), BUTTON, cx)
                // At an end it keeps the focus: a D-pad's user is on it.
                .when(to.is_none(), |button| button.opacity(SPENT).cursor_default().no_hover().aria_disabled(true))
                .on_press(move |_, window, cx| {
                    if let Some(to) = to {
                        go(at, to, window, cx);
                    }
                })
        };
        let steps = div().flex().flex_none().child(step("up", up, glyph::CHEVRON_UP, at.checked_sub(1))).child(step(
            "down",
            down,
            glyph::CHEVRON_DOWN,
            (at + 1 < mover.count).then_some(at + 1),
        ));
        let number = styled(div(), Text::Meta, t)
            .flex_none()
            .min_w(t.px(10.))
            .text_color(c.text_3)
            .child(mover.state.read(cx).numbers[place].clone());
        let ink = if dimmed { c.text_3 } else { c.text_1 };
        div()
            .id(key)
            .role(Aria::ListItem)
            .aria_label(name.clone())
            .absolute()
            .w_full()
            .h(t.px(ROW))
            .flex()
            .items_center()
            .gap(t.u(3.))
            .pr(t.u(1.5))
            .child(grip)
            .child(number)
            .children(lead)
            .child(div().flex_1().min_w_0().child(clipped("name", Text::Name, name).text_color(ink)))
            .children(hint.map(|hint| clipped("hint", Text::Hint, hint).flex_shrink_1().text_color(c.text_3)))
            .child(steps)
            .children(trailing.map(|trailing| div().flex_none().child(trailing)))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui_kit::{AnyWindowHandle, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, TestAppContext, point};

    use tweak_theme::{Knobs, Motion};

    use super::*;
    use crate::testing::{draw, press, sample, set_knobs};

    const PITCH: f32 = ROW + 1.;

    #[test]
    fn rows_make_room_for_the_held_one_either_way() {
        let places = |from, to| [0, 1, 2, 3].map(|at| slot(at, from, to));
        assert_eq!(places(0, 2), [2, 0, 1, 3]);
        assert_eq!(places(3, 1), [0, 2, 3, 1]);
        assert_eq!(places(1, 1), [0, 1, 2, 3]);
        assert_eq!([-9., 20., 30., 400.].map(|top| nearest(px(top), px(PITCH), 3)), [0, 0, 1, 2]);
    }

    type Moves = Rc<RefCell<Vec<(usize, usize)>>>;

    /// Three rows, in the order the moves leave them.
    fn three() -> (TestAppContext, AnyWindowHandle, Moves) {
        let (moves, order) = (Moves::default(), Rc::new(RefCell::new(vec!["a", "b", "c"])));
        let heard = moves.clone();
        let (cx, window, _) = sample(400., move |_, _| {
            let (heard, kept) = (heard.clone(), order.clone());
            let rows = order.borrow().iter().map(|&name| SortRow::new(name, name, ["Up".into(), "Down".into()])).collect::<Vec<_>>();
            sortable(
                "list",
                "List",
                rows,
                |name, place| format!("{name} {place}"),
                move |from, to, window, _| {
                    heard.borrow_mut().push((from, to));
                    let row = kept.borrow_mut().remove(from);
                    kept.borrow_mut().insert(to, row);
                    window.refresh();
                },
            )
            .into_any_element()
        });
        cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
        (cx, window, moves)
    }

    fn send(cx: &mut TestAppContext, window: AnyWindowHandle, event: PlatformInput) {
        cx.update_window(window, |_, window, cx| window.dispatch_event(event, cx)).unwrap();
        draw(cx, window);
    }

    /// The grip at the first of `ys` taken and moved through them all.
    fn drag(cx: &mut TestAppContext, window: AnyWindowHandle, ys: &[f32]) {
        let (button, modifiers) = (MouseButton::Left, Default::default());
        let down = MouseDownEvent { button, position: point(px(16.), px(ys[0])), modifiers, click_count: 1, first_mouse: false };
        send(cx, window, PlatformInput::MouseDown(down));
        for &y in ys {
            let position = point(px(16.), px(y));
            send(cx, window, PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: Some(button), modifiers }));
        }
    }

    fn drop_at(cx: &mut TestAppContext, window: AnyWindowHandle, y: f32) {
        let (button, modifiers) = (MouseButton::Left, Default::default());
        send(cx, window, PlatformInput::MouseUp(MouseUpEvent { button, position: point(px(16.), px(y)), modifiers, click_count: 1 }));
    }

    #[test]
    fn a_row_dragged_by_its_grip_lands_where_it_is_nearest_even_under_the_list() {
        let (mut cx, window, moves) = three();
        drag(&mut cx, window, &[20., 30., 20. + PITCH]);
        drop_at(&mut cx, window, 20. + PITCH);
        assert_eq!(*moves.borrow(), [(0, 1)]);
        drag(&mut cx, window, &[20., 60., 500.]);
        drop_at(&mut cx, window, 500.);
        assert_eq!(*moves.borrow(), [(0, 1), (0, 2)], "let go under the list");
        drag(&mut cx, window, &[20., 30., 22.]);
        drop_at(&mut cx, window, 22.);
        assert_eq!(moves.borrow().len(), 2, "back in its place it is no move");
    }

    #[test]
    fn a_destination_removed_during_a_drag_is_not_reported() {
        let count = Rc::new(std::cell::Cell::new(3usize));
        let rows = count.clone();
        let (mut cx, window, _) = sample(400., move |_, _| {
            let items = (0..rows.get()).map(|i| SortRow::new(i, "Item", ["Up".into(), "Down".into()]));
            sortable("list", "List", items, |_, _| "Moved", |_, _, _, _| panic!("stale destination")).into_any_element()
        });
        drag(&mut cx, window, &[20., 30., 200.]);
        count.set(1);
        draw(&mut cx, window);
        drop_at(&mut cx, window, 200.);
    }

    #[test]
    fn escape_lets_a_held_row_go_back() {
        let (mut cx, window, moves) = three();
        drag(&mut cx, window, &[20., 30., 20. + PITCH]);
        press(&mut cx, window, "escape");
        drop_at(&mut cx, window, 20. + PITCH);
        assert!(moves.borrow().is_empty());
        drag(&mut cx, window, &[20. + PITCH, 30. + PITCH, 20. + PITCH * 2.]);
        drop_at(&mut cx, window, 20. + PITCH * 2.);
        assert_eq!(*moves.borrow(), [(1, 2)], "the next drag is its own");
    }

    #[test]
    fn a_button_keeps_the_focus_as_its_row_moves_and_says_nothing_at_an_end() {
        let (mut cx, window, moves) = three();
        press(&mut cx, window, "tab tab space space space");
        assert_eq!(*moves.borrow(), [(0, 1), (1, 2)]);
    }
}
