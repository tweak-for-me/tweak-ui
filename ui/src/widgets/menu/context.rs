use std::rc::Rc;

use gpui_kit::{App, Bounds, Div, Entity, MouseButton, Pixels, Point, SharedString, Stateful, Window, base::Align, div, prelude::*, px};

use super::{
    Item,
    commands::{Commands, Kept, Make},
    pop::closes_by_keys,
};
use crate::{
    tokens,
    widgets::{Side, control::id_of, forward::element, place::Over, surface::overlay},
};

/// A menu of the commands `items` makes, at the point of a right press on `area`. The first command has the focus; the
/// arrows, Home and End move it, Enter and Space pick, and so does a press. Escape, Tab, a press anywhere else and a pick
/// close it, and give the focus back to where it was. The menu goes to the other side of the point, and is shifted, where
/// the window has no room. Of areas one in another the innermost opens its menu. `area` is its element: the caller's
/// style, handlers and key context go to it.
#[derive(IntoElement)]
pub struct ContextMenu {
    name: SharedString,
    root: Stateful<Div>,
    items: Make,
    kept: Option<Kept>,
    /// The popup it is made in (`Over::enclosing`).
    within: Option<Over>,
}

impl ContextMenu {
    /// A menu named `name`, over `area`: an element with an id, which is the menu's key. `items` runs while it is open.
    pub fn new<I: IntoIterator<Item = Item>>(
        name: impl Into<SharedString>,
        area: Stateful<Div>,
        items: impl FnOnce(&App) -> I + 'static,
    ) -> Self {
        let items = Box::new(move |cx: &App| items(cx).into_iter().collect());
        Self { name: name.into(), root: area, items, kept: None, within: Over::enclosing() }
    }

    /// The caller keeps whether it is open, for what else goes by it: `open` says, `on_open(true)` comes at a right press
    /// and `on_open(false)` at each close the menu makes. The caller can close it too (a list that changes under it).
    pub fn open(mut self, open: bool, on_open: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.kept = Some((open, Rc::new(on_open)));
        self
    }
}

element!(ContextMenu, root, stateful);

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { name, root: mut area, items, kept, within } = self;
        let id = id_of(&mut area);
        let menu = Commands::under(&id, kept, window, cx);
        let at: Entity<Point<Pixels>> = window.use_keyed_state((id, "at"), cx, |_, _| Point::default());
        let (point, opens) = (at.clone(), menu.opens());
        let area = area.on_mouse_down(MouseButton::Right, move |event, window, cx| {
            // The notify redraws the owner: a kept caller may only set a flag.
            point.update(cx, |point, cx| {
                *point = event.position;
                cx.notify();
            });
            opens(window, cx);
            // Of an area in another's, the inner menu alone.
            cx.stop_propagation();
        });
        let Some((over, list)) = menu.list(name, items, tokens(cx).px(180.), window, cx) else { return area };
        over.opened_from(within, menu.entrance.leaving());
        let close = menu.closes();
        let point = Bounds { origin: *at.read(cx), size: Default::default() };
        let list = menu.entrance.beside(point, Side::Bottom, Align::Start, px(0.), list);
        let area = area.when(menu.entrance.open(), |area| {
            // A press on the area, outside the menu, closes it and goes no further, as a native menu's does.
            let backdrop =
                [MouseButton::Left, MouseButton::Right].into_iter().fold(div().absolute().inset_0().occlude(), |backdrop, button| {
                    let close = close.clone();
                    backdrop.on_mouse_down(button, move |_, window, cx| close(window, cx))
                });
            closes_by_keys(over.outside(area, close.clone()), false, close).child(overlay(backdrop))
        });
        area.child(list)
    }
}
