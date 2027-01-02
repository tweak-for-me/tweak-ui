use gpui_kit::{
    AnyElement, App, Axis, Div, ElementId, Hsla, InteractiveElement, MouseButton, Pixels, Role as Aria, ScrollHandle, SharedString,
    Stateful, Window,
    component::input::{MoveDown, MoveUp},
    div,
    prelude::*,
};

use crate::{
    Radius, Text, tokens,
    widgets::{
        Size,
        anchor::{Anchor, anchor_if},
        button::{caption, glyph, icon},
        control::{control, id_of},
        forward::element,
        place::Over,
        roving,
        text::styled,
    },
};

/// A menu row's height and its check column's width.
/// How tall a row is, and a head over a group of them.
pub(crate) const MENU_ROW: f32 = 32.;
pub(super) const CHECK: f32 = 14.;
pub(super) const HEAD: f32 = 28.;
const INSET: f32 = 2.5;

/// Rows to pick from in `list`, the caller's box: one tab stop, at the row focused, else the current, else the first;
/// the arrows, Home and End move the focus, Enter and Space activate. A row is `control(.., ListBoxOption, ..)` with
/// `on_activate` and an id of its own, not its position; a `child` between rows, a heading, takes no focus. `list` is its
/// element: the caller's style, handlers and key context go to it.
#[derive(IntoElement)]
pub struct ListBox {
    root: Stateful<Div>,
    current: Option<usize>,
    entries: Vec<Entry>,
    /// In a pop: whether the current row, else the first, takes the focus.
    pop: Option<bool>,
    /// A field drives it: no row takes the focus.
    driven: bool,
    anchor: Option<Anchor>,
    role: Aria,
}

enum Entry {
    Row(Stateful<Div>),
    Other(AnyElement),
}

impl ListBox {
    /// One continuous list inside a scrolling page. `offset(0)` is zero and `offset(count)` its total height.
    /// Supply constant-time offsets and stable keys. The parent scrolls to the focused option.
    pub fn windowed(
        mut list: Stateful<Div>,
        name: impl Into<SharedString>,
        current: Option<usize>,
        count: usize,
        offset: impl Fn(usize) -> Pixels + 'static,
        key: impl Fn(usize, &App) -> ElementId + 'static,
        mut make: impl FnMut(usize, &mut Window, &mut App) -> Stateful<Div> + 'static,
    ) -> Stateful<Div> {
        let id = id_of(&mut list);
        let list = list.role(Aria::ListBox).aria_label(name);
        if count == 0 {
            return list;
        }
        let rest = current.unwrap_or(0).min(count - 1);
        let rows = crate::widgets::viewport::run(id.clone(), Axis::Vertical, count, Some(rest), offset, key, move |batch, window, cx| {
            let stop = batch.iter().position(|(at, _)| *at == rest);
            let keys = batch.iter().map(|(_, key)| key.clone());
            let handles = std::rc::Rc::new(roving::stops(id, keys, stop, window, cx));
            move |slot: usize, at, window: &mut Window, cx: &mut App| {
                windowed_row(make(at, window, cx), handles.clone(), slot, Some(Some(at) == current))
            }
        });
        list.child(rows)
    }

    pub fn new(list: Stateful<Div>, name: impl Into<SharedString>, current: Option<usize>) -> Self {
        let root = list.role(Aria::ListBox).aria_label(name);
        Self { root, current, entries: Vec::new(), pop: None, driven: false, anchor: None, role: Aria::ListBox }
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = Stateful<Div>>) -> Self {
        self.entries.extend(rows.into_iter().map(Entry::Row));
        self
    }

    /// A menu of commands, not a list to choose from: its rows are `MenuItem`s, none of them selected.
    pub fn menu(mut self) -> Self {
        self.role = Aria::Menu;
        self.root = self.root.role(Aria::Menu);
        self
    }

    /// A pop's list, reached by opening it: no row is a tab stop. `focus` gives the current row, else the first, the
    /// focus once this frame is drawn.
    pub fn in_pop(mut self, focus: bool) -> Self {
        self.pop = Some(focus);
        self
    }

    /// A list a field above it drives (see `drives`): the focus stays in the field, so no row is a tab stop, and a press
    /// on one leaves it there.
    pub fn driven(mut self) -> Self {
        self.driven = true;
        self
    }

    /// Each row a tour's target as `anchor.item(at)`, `at` its place among the rows.
    pub fn anchor(mut self, anchor: Option<Anchor>) -> Self {
        self.anchor = anchor;
        self
    }
}

element!(ListBox, root, stateful);

impl ParentElement for ListBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.entries.extend(elements.into_iter().map(Entry::Other));
    }
}

impl RenderOnce for ListBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { root: mut list, current, mut entries, pop, driven, anchor, role } = self;
        let list_id = id_of(&mut list);
        let rest = pop.is_none().then(|| current.unwrap_or(0));
        let handles = match driven {
            true => Vec::new(),
            false => {
                let rows = entries.iter_mut().filter_map(|entry| match entry {
                    Entry::Row(row) => Some(id_of(row)),
                    Entry::Other(_) => None,
                });
                roving::stops(list_id, rows, rest, window, cx)
            }
        };
        // In a popup on its way back the focus has gone where it was.
        let enters = pop == Some(true) && !Over::goes_back();
        if let Some(handle) = handles.get(current.unwrap_or(0)).filter(|_| enters).cloned() {
            window.defer(cx, move |window, cx| handle.focus(window, cx));
        }
        let mut places = 0..;
        let children = entries.into_iter().map(|entry| match entry {
            Entry::Row(row) => {
                let at = places.next().unwrap_or_default();
                let row = match handles.get(at) {
                    Some(handle) => row.track_focus(handle),
                    // The page's focus would take the press otherwise.
                    None => row.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default()),
                };
                let row = if role == Aria::ListBox { row.aria_selected(Some(at) == current) } else { row };
                anchor_if(anchor.map(|anchor| anchor.item(at)), row)
            }
            Entry::Other(other) => other,
        });
        list.children(children).on_key_down(move |event, window, cx| move_focus(&handles, &event.keystroke.key, window, cx))
    }
}

pub(super) fn windowed_row(
    row: Stateful<Div>,
    handles: std::rc::Rc<Vec<gpui_kit::FocusHandle>>,
    slot: usize,
    selected: Option<bool>,
) -> Stateful<Div> {
    row.track_focus(&handles[slot]).when_some(selected, |row, selected| row.aria_selected(selected)).on_key_down(
        move |event, window, cx| {
            move_focus(&handles, &event.keystroke.key, window, cx);
        },
    )
}

fn move_focus(handles: &[gpui_kit::FocusHandle], key: &str, window: &mut Window, cx: &mut App) {
    if let Some(to) = roving::moved(handles, key, window) {
        handles[to].focus(window, cx);
        cx.stop_propagation();
    }
}

/// `field`, whose text field drives the `len` rows of a list below it while the focus stays in the field: Up and Down move
/// `active` to the next row, wrapping, ahead of the caret, and `scroll`, the list's, follows. The caller marks the active
/// row (`list_option`'s `selected`) and picks it on Enter, which its field already says. `scroll` counts the list's
/// children: a list with headings among its rows is `drives_grouped`'s.
pub fn drives<E: InteractiveElement>(
    field: E,
    len: usize,
    active: usize,
    scroll: Option<ScrollHandle>,
    on_move: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> E {
    drives_grouped(field, len, active, scroll, Vec::new(), on_move)
}

/// `drives` with a heading before each row in `heads` (ascending), which `scroll` counts as children.
pub fn drives_grouped<E: InteractiveElement>(
    field: E,
    len: usize,
    active: usize,
    scroll: Option<ScrollHandle>,
    heads: Vec<usize>,
    on_move: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> E {
    let (on_move, heads) = (std::rc::Rc::new(on_move), std::rc::Rc::<[usize]>::from(heads));
    let step = move |by: isize| {
        let (scroll, on_move, heads) = (scroll.clone(), on_move.clone(), heads.clone());
        move |window: &mut Window, cx: &mut App| {
            if len == 0 {
                return;
            }
            let to = (active as isize + by).rem_euclid(len as isize) as usize;
            if let Some(scroll) = &scroll {
                scroll.scroll_to_item(child_of(to, &heads));
            }
            on_move(to, window, cx);
            cx.stop_propagation();
        }
    };
    let (up, down) = (step(-1), step(1));
    field.capture_action(move |_: &MoveUp, window, cx| up(window, cx)).capture_action(move |_: &MoveDown, window, cx| down(window, cx))
}

/// Row `row`'s place among the list's children, after the headings before it.
fn child_of(row: usize, heads: &[usize]) -> usize {
    row + heads.iter().take_while(|&&head| head <= row).count()
}

/// A row's look: washed while `selected`, else lit on hover. Its collection gives it a role (`control`) and decides
/// whether it is a tab stop.
pub fn list_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    washed(div().id(id).flex().items_center(), selected, false, cx)
}

/// `row` with a list row's corners and wash, but its own hover where it has one.
pub(in crate::widgets) fn washed(row: Stateful<Div>, selected: bool, own_hover: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = t.color;
    // A filled pick marks the row itself and takes a grey wash; a soft one takes the accent's.
    let wash = if t.character.solid_pick { c.selected } else { c.accent.soft };
    row.rounded(t.radius(Radius::Base)).cursor_pointer().map(|row| match selected {
        true => row.bg(wash),
        false if own_hover => row,
        false => row.hover(move |style| style.bg(c.hover)),
    })
}

/// `list_row` for a list edge to edge in its panel: square, as a rounded wash would leave the panel's face beside it.
pub fn flush_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    list_row(id, selected, cx).rounded_none()
}

/// A menu's row: a check column (`checked` marks it and lights the row's ink), then the caller's label (`caption` at the
/// medium size) and trailing parts (`menu_meta`, a chevron). Lit under the pointer; its collection gives it a role and a
/// press.
pub fn menu_row(id: impl Into<ElementId>, checked: bool, cx: &App) -> Stateful<Div> {
    let column = div().w(tokens(cx).px(CHECK)).flex_none().when(checked, |column| column.child(check(cx)));
    menu_item(id, checked, cx).child(column)
}

pub(super) fn check(cx: &App) -> gpui_kit::Svg {
    icon(glyph::CHECK, CHECK, tokens(cx).color.accent.ink)
}

pub(super) fn menu_icon(path: &'static str, ink: Option<Hsla>, cx: &App) -> gpui_kit::Svg {
    icon(path, 14., ink.unwrap_or(tokens(cx).color.text_3))
}

pub(super) fn menu_item(id: impl Into<ElementId>, checked: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = t.color;
    row_box(cx)
        .id(id)
        .rounded(t.radius(Radius::Sm))
        .cursor_pointer()
        .text_color(if checked { c.text_1 } else { c.text_2 })
        .hover(move |style| style.bg(c.hover).text_color(c.text_1))
}

/// A menu row of a setting: its name, cut where it does not fit, then its `control` (a switch, a keycap).
pub fn menu_control(id: impl Into<ElementId>, name: impl Into<SharedString>, control: impl IntoElement, cx: &App) -> Div {
    let t = tokens(cx);
    setting_row(caption(id, name, Size::Md, cx).min_w_0().text_color(t.color.text_2), control, cx).px(t.u(INSET))
}

/// `menu_control` in a panel, whose inset is its own; `name` is any element.
pub fn setting_row(name: impl IntoElement, control: impl IntoElement, cx: &App) -> Div {
    // A name of two lines, or in large text, stands taller.
    line(cx).h_auto().min_h(tokens(cx).px(MENU_ROW)).justify_between().child(name).child(control)
}

fn line(cx: &App) -> Div {
    div().flex().flex_none().items_center().h(tokens(cx).px(MENU_ROW)).gap(tokens(cx).u(2.5))
}

fn row_box(cx: &App) -> Div {
    line(cx).px(tokens(cx).u(INSET))
}

/// A menu row's trailing words, at its end.
pub fn menu_meta(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    styled(div(), Text::Meta, t).flex_none().ml_auto().text_color(t.color.text_3).child(text.into())
}

/// A group's head in a menu, with `meta` at its end; a `rule` goes above each but the first.
pub fn menu_head(text: impl Into<SharedString>, meta: Option<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    styled(div(), Text::Eyebrow, t)
        .flex()
        .flex_none()
        .items_center()
        .h(t.px(HEAD))
        .px(t.u(INSET))
        .gap(t.u(2.))
        .text_color(t.color.text_3)
        .child(text.into())
        .when_some(meta, |head, meta| head.child(div().ml_auto().text_color(t.color.text_4).child(meta)))
}

/// A `list_row` that is a `ListBox`'s option named `name`: its role and its ring. The caller adds `on_activate`.
pub fn list_option(id: impl Into<ElementId>, name: impl Into<SharedString>, selected: bool, cx: &App) -> Stateful<Div> {
    control(list_row(id, selected, cx), Aria::ListBoxOption, name, cx)
}

#[cfg(test)]
mod windowed;

#[cfg(test)]
mod tests {
    use super::child_of;

    #[test]
    fn a_driven_row_scrolls_past_the_headings_before_it() {
        let heads = [0, 2, 5];
        assert_eq!([0, 1, 2, 4, 5].map(|row| child_of(row, &heads)), [1, 2, 4, 6, 8]);
        assert_eq!(child_of(3, &[]), 3);
    }
}
