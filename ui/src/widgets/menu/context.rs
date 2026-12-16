use std::{mem, rc::Rc};

use gpui_kit::{
    App, Div, Entity, Focusable, MouseButton, Pixels, Point, Role as Aria, SharedString, Stateful, Window, base::PopoverState, div,
    prelude::*, px,
};

use crate::widgets::{
    Callback, Handler, Size as Control,
    button::caption,
    control::{Dismiss, FocusNext, FocusPrev, KEY_CONTEXT, Press, control, id_of},
    forward::element,
    menu::list::{CHECK, ListBox, check, menu_icon, menu_item},
    place::{Over, at_point},
    surface::{self, overlay, pop},
};
use crate::{motion::present, tokens};

/// A command of a context menu.
pub struct Item {
    label: SharedString,
    icon: Option<&'static str>,
    danger: bool,
    disabled: bool,
    rule: bool,
    on: Option<bool>,
}

impl Item {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), icon: None, danger: false, disabled: false, rule: false, on: None }
    }

    /// Turns something on or off: a check at its end while `on`, read as a checkbox.
    pub fn checked(mut self, on: bool) -> Self {
        self.on = Some(on);
        self
    }

    pub fn icon(mut self, path: &'static str) -> Self {
        self.icon = Some(path);
        self
    }

    /// Destroys something: drawn in the danger tone.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Shown but not available: a press does nothing. The keys still stop on it, as a menu's do.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A rule above it, to set a group apart.
    pub fn rule(mut self) -> Self {
        self.rule = true;
        self
    }
}

/// `area`, with a menu of `items` at the point of a right press on it. The first command has the focus; the arrows, Home
/// and End move it, Enter and Space pick, and so does a press. Escape, Tab, a press anywhere else and a pick close it, and
/// give the focus back to where it was. A pick is `on_pick(at)`, `at` the item's place among `items`. The menu goes to the
/// other side of the point, and is shifted, where the window has no room. `area` is its element: the caller's style,
/// handlers and key context go to it.
#[derive(IntoElement)]
pub struct ContextMenu {
    name: SharedString,
    root: Stateful<Div>,
    items: Vec<Item>,
    on_pick: Handler<usize>,
    kept: Option<(bool, Handler<bool>)>,
    /// The popup it is made in (`Over::enclosing`).
    within: Option<Over>,
}

/// A menu named `name`, over `area`: an element with an id, which is the menu's key.
pub fn context_menu(
    name: impl Into<SharedString>,
    area: Stateful<Div>,
    items: impl IntoIterator<Item = Item>,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> ContextMenu {
    let items = items.into_iter().collect();
    ContextMenu { name: name.into(), root: area, items, on_pick: Rc::new(on_pick), kept: None, within: Over::enclosing() }
}

impl ContextMenu {
    /// The caller keeps whether it is open, as a `Dropdown`'s does: `open` says, `on_open(true)` comes at a right press and
    /// `on_open(false)` at each close the menu makes. The caller can close it too (Escape it answers itself, a list that
    /// changes under it), and gives the focus back then.
    pub fn open(mut self, open: bool, on_open: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.kept = Some((open, Rc::new(on_open)));
        self
    }
}

element!(ContextMenu, root, stateful);

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { name, root: mut area, items, on_pick, kept, within } = self;
        let id = id_of(&mut area);
        let state = window.use_keyed_state((id.clone(), "state"), cx, |_, cx| PopoverState::new(false, cx));
        // Kept: the focus follows what the caller says, as a kept popover's does; a press it leaves closed moves none.
        if let Some((open, _)) = &kept {
            state.update(cx, |state, cx| state.sync_open(*open, window, cx));
        }
        let open = state.read(cx).is_open();
        let at: Entity<Point<Pixels>> = window.use_keyed_state((id.clone(), "at"), cx, |_, _| Point::default());
        let was: Entity<bool> = window.use_keyed_state((id.clone(), "was"), cx, |_, _| false);
        let told = kept.map(|(_, on_open)| on_open);
        let shown = present((id.clone(), "present"), open, window, cx);
        let first = !was.update(cx, |was, _| mem::replace(was, open)) && open;

        let (opens, point, told_open) = (state.clone(), at.clone(), told.clone());
        let area = area.on_mouse_down(MouseButton::Right, move |event, window, cx| {
            // The notify redraws the owner: a kept caller may only set a flag.
            point.update(cx, |point, cx| {
                *point = event.position;
                cx.notify();
            });
            match &told_open {
                Some(on_open) => on_open(true, window, cx),
                None => opens.update(cx, |state, cx| state.show(window, cx)),
            }
        });
        if !shown.should_render() {
            return area;
        }

        let close: Callback = {
            let state = state.clone();
            Rc::new(move |window, cx| {
                state.update(cx, |state, cx| state.dismiss(window, cx));
                if let Some(on_open) = &told {
                    on_open(false, window, cx);
                }
            })
        };
        let t = tokens(cx);
        let mut menu = ListBox::new(
            pop(cx)
                .id("menu")
                // Its Escape comes before one an app binds in a context of its own around it.
                .key_context(KEY_CONTEXT)
                .track_focus(&state.read(cx).focus_handle(cx))
                .min_w(px(180.))
                .p(t.u(1.))
                .flex()
                .flex_col()
                .opacity(shown.progress),
            name,
            None,
        )
        .menu()
        .in_pop(first);
        for (index, Item { label, icon, danger, disabled, rule, on }) in items.into_iter().enumerate() {
            if rule {
                menu = menu.child(surface::rule(cx));
            }
            let (pick, close) = (on_pick.clone(), close.clone());
            let tone = t.color.danger;
            let role = if on.is_some() { Aria::MenuItemCheckBox } else { Aria::MenuItem };
            let row = control(menu_item(("item", index), on == Some(true), cx), role, label.clone(), cx)
                .when_some(on, |row, on| row.aria_toggled(on.into()))
                .when(danger, |row| row.text_color(tone.ink).no_hover().hover(move |style| style.bg(tone.soft)))
                .when_some(icon, |row, path| row.child(menu_icon(path, danger, cx)))
                .child(caption(("cut", index), label, Control::Md, cx).min_w_0().flex_1())
                .when(on == Some(true), |row| row.child(check(cx)))
                .when(on == Some(false), |row| row.child(div().w(px(CHECK)).flex_none()));
            let row = if disabled {
                row.unavailable()
            } else {
                row.on_activate(move |_, window, cx| {
                    close(window, cx);
                    pick(index, window, cx);
                })
            };
            menu = menu.rows([row]);
        }

        let over = Over::default();
        over.opened_from(within);
        let (dismiss, next, prev) = (close.clone(), close.clone(), close.clone());
        // A press on the area, outside the menu, closes it and goes no further, as a native menu's does.
        let backdrop = div().absolute().inset_0().occlude().on_mouse_down(MouseButton::Left, {
            let close = close.clone();
            move |_, window, cx| close(window, cx)
        });
        let backdrop = backdrop.on_mouse_down(MouseButton::Right, {
            let close = close.clone();
            move |_, window, cx| close(window, cx)
        });
        over.outside(area, close)
            .on_action(move |_: &Dismiss, window, cx| dismiss(window, cx))
            .on_action(move |_: &FocusNext, window, cx| next(window, cx))
            .on_action(move |_: &FocusPrev, window, cx| prev(window, cx))
            .when(open, |area| area.child(overlay(backdrop)))
            .child(at_point(*at.read(cx), over.mark(menu)))
    }
}
