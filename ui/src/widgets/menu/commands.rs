//! A menu's open list of commands, as a button's menu and a right press's share it: whether it is open, its rows, and a
//! branch's list beside its row.

use std::{mem, rc::Rc};

use gpui_kit::{
    App, Div, ElementId, Entity, Focusable, Pixels, ScrollHandle, SharedString, Stateful, Window,
    base::{Align, ElementExt, PopoverState, motion::PresenceSample},
    prelude::*,
    px,
};

use super::{
    Item, ListBox,
    pop::{list_pad, pop_list, scrolled},
};
use crate::{
    motion::present,
    tokens,
    widgets::{
        Callback, Handler, Side,
        button::{glyph, icon},
        control::{Dismiss, KEY_CONTEXT, Press},
        place::{MARGIN, Over, beside, seen, watch},
        surface::EDGE,
    },
};

/// A branch's list, at least.
const BRANCH: Pixels = px(180.);

/// Whether a menu is open, as its caller says, and who hears what it asks.
pub(super) type Kept = (bool, Handler<bool>);
/// Makes a menu's items.
pub(super) type Make = Box<dyn FnOnce(&App) -> Vec<Item>>;

/// Kept under a menu's id.
#[derive(Default)]
struct Held {
    was_open: bool,
    /// As last made: what fades out once it is closed.
    items: Rc<[Item]>,
    over: Over,
    scroll: ScrollHandle,
    branch: Option<usize>,
    /// The keys opened the branch: its list takes the focus.
    enter: bool,
    /// The branch Left or Escape closed: its row takes the focus.
    back: Option<usize>,
    branch_scroll: ScrollHandle,
}

/// One frame of a menu.
pub(super) struct Commands {
    id: ElementId,
    pub(super) open: bool,
    state: Entity<PopoverState>,
    held: Entity<Held>,
    shown: PresenceSample,
    told: Option<Handler<bool>>,
}

impl Commands {
    pub(super) fn under(id: &ElementId, kept: Option<Kept>, window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state((id.clone(), "state"), cx, |_, cx| PopoverState::new(false, cx));
        // Kept: the focus follows what the caller says, as a kept popover's does; a press it leaves closed moves none.
        if let Some((open, _)) = &kept {
            state.update(cx, |state, cx| state.sync_open(*open, window, cx));
        }
        let open = state.read(cx).is_open();
        let held = window.use_keyed_state((id.clone(), "held"), cx, |_, _| Held::default());
        let shown = present((id.clone(), "present"), open, window, cx);
        Self { id: id.clone(), open, state, held, shown, told: kept.map(|(_, told)| told) }
    }

    /// Opens it, or asks the caller that keeps it to.
    pub(super) fn opens(&self) -> Callback {
        let (state, told) = (self.state.clone(), self.told.clone());
        Rc::new(move |window, cx| match &told {
            Some(told) => told(true, window, cx),
            None => state.update(cx, |state, cx| state.show(window, cx)),
        })
    }

    /// Closes it and gives the focus back to where it was.
    pub(super) fn closes(&self) -> Callback {
        let (state, told) = (self.state.clone(), self.told.clone());
        Rc::new(move |window, cx| {
            state.update(cx, |state, cx| state.dismiss(window, cx));
            if let Some(told) = &told {
                told(false, window, cx);
            }
        })
    }

    /// The list while it shows, and where it is drawn; `items` are made while it is open.
    pub(super) fn list(&self, name: SharedString, items: Make, min_w: Pixels, window: &mut Window, cx: &mut App) -> Option<(Over, Div)> {
        let first = self.open && !self.held.read(cx).was_open;
        if self.open {
            let items = items(cx).into();
            self.held.update(cx, |held, _| match first {
                true => *held = Held { was_open: true, items, ..Held::default() },
                false => held.items = items,
            });
        } else {
            let gone = !self.shown.should_render();
            self.held.update(cx, |held, _| {
                held.was_open = false;
                if gone && !held.items.is_empty() {
                    held.items = Rc::default();
                }
            });
            if gone {
                return None;
            }
        }
        let (enter, back) = self.held.update(cx, |held, _| (mem::take(&mut held.enter), held.back.take()));
        let held = self.held.read(cx);
        let (items, over, scroll, branch) = (held.items.clone(), held.over.clone(), held.scroll.clone(), held.branch);
        if branch.is_none() {
            over.clear_beside();
        }
        let closing = self.held.clone();
        let list = pop_list("menu", min_w, room(window), &scroll, cx)
            // Its Escape comes before one an app binds in a context of its own around it.
            .key_context(KEY_CONTEXT)
            .track_focus(&self.state.read(cx).focus_handle(cx))
            // The arrows move the focus off a branch's row: its list is no longer the one beside the focus.
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "up" | "down" | "home" | "end") {
                    close_branch(&closing, window, cx);
                }
            });
        let mut rows = Vec::with_capacity(items.len());
        for (at, item) in items.iter().enumerate() {
            let row = item.row(("item", at), cx);
            rows.push(if item.branch.is_empty() || item.disabled {
                let held = self.held.clone();
                // Another row under the pointer takes the open branch away.
                self.answers(row, item, false).when(branch.is_some(), |row| {
                    row.on_hover(move |hovered, window, cx| {
                        if *hovered {
                            close_branch(&held, window, cx);
                        }
                    })
                })
            } else {
                self.branch_row(row, at, item, (branch == Some(at)).then_some(enter), window, cx)
            });
        }
        let start = back.or_else(|| items.iter().position(Item::is_current));
        let list = with_heads(ListBox::new(list, name, start), &items, rows, cx).in_pop(first || back.is_some());
        Some((over.clone(), over.mark(takes_keys(scrolled(list, &scroll)).opacity(self.shown.progress))))
    }

    /// A branch's row: under the pointer, by Right on it or a press its list opens beside it. `open`: it is, and whether
    /// its list takes the focus.
    fn branch_row(
        &self,
        row: Stateful<Div>,
        at: usize,
        item: &Item,
        open: Option<bool>,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let spot = seen(&(self.id.clone(), SharedString::from(format!("item-{at}"))).into(), window, cx);
        let (hover, press, keys) = (self.held.clone(), self.held.clone(), self.held.clone());
        let t = tokens(cx);
        let row = row
            .aria_expanded(open.is_some())
            .on_prepaint(watch(&spot, None))
            .on_hover(move |hovered, window, cx| {
                if *hovered {
                    open_branch(&hover, at, false, window, cx);
                }
            })
            .on_activate(move |_, window, cx| open_branch(&press, at, true, window, cx))
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "right" {
                    open_branch(&keys, at, true, window, cx);
                    cx.stop_propagation();
                }
            })
            .child(icon(glyph::CHEVRON_RIGHT, 14., t.color.text_3));
        let Some((bounds, enter)) = spot.read(cx).bounds().zip(open) else { return row };
        let held = self.held.read(cx);
        // Beside the menu, whatever its padding, its first item in line with the row.
        let mut target = held.over.bounds();
        target.origin.y = bounds.top() - list_pad(cx) - EDGE;
        target.size.height = bounds.size.height;
        let (over, scroll) = (held.over.clone(), held.branch_scroll.clone());
        let (escape, left) = (self.leaves_branch(), self.leaves_branch());
        let list = pop_list("branch", BRANCH, room(window), &scroll, cx)
            .on_action(move |_: &Dismiss, window, cx| escape(window, cx))
            .on_key_down(move |event, window, cx| match event.keystroke.key.as_str() {
                "left" => {
                    left(window, cx);
                    cx.stop_propagation();
                }
                // Not the branch row's: the list is open already.
                "right" => cx.stop_propagation(),
                _ => {}
            });
        let rows =
            item.branch.iter().enumerate().map(|(n, item)| self.answers(item.row(("item", n), cx), item, item.is_checkbox())).collect();
        let list = ListBox::new(list, item.label.clone(), item.branch.iter().position(Item::is_current));
        let list = with_heads(list, &item.branch, rows, cx).in_pop(enter);
        row.child(beside(target, Side::Right, Align::Start, t.u(1.5), over.mark_beside(takes_keys(scrolled(list, &scroll)))))
    }

    /// `row` does what `item` does, the menu closed first unless it `stays`.
    fn answers(&self, row: Stateful<Div>, item: &Item, stays: bool) -> Stateful<Div> {
        if item.disabled {
            return row.unavailable();
        }
        let (state, pick, close) = (self.state.clone(), item.pick.clone(), (!stays).then(|| self.closes()));
        row.on_activate(move |_, window, cx| {
            // Closed by the pick before, whether drawn since or not, it takes no second one.
            if !state.read(cx).is_open() {
                return;
            }
            for run in [&close, &pick].into_iter().flatten() {
                run(window, cx);
            }
        })
    }

    /// The branch closed, and the focus back on its row.
    fn leaves_branch(&self) -> impl Fn(&mut Window, &mut App) + use<> {
        let held = self.held.clone();
        move |window: &mut Window, cx: &mut App| {
            held.update(cx, |held, _| held.back = held.branch.take());
            window.refresh();
        }
    }
}

/// Opens the list of the item `at` beside its row; `keys` when a press or the keyboard did, for the list to take the focus.
fn open_branch(held: &Entity<Held>, at: usize, keys: bool, window: &mut Window, cx: &mut App) {
    let changed = held.update(cx, |held, _| {
        held.enter |= keys;
        if held.branch == Some(at) {
            return keys;
        }
        held.branch = Some(at);
        held.branch_scroll.set_offset(Default::default());
        true
    });
    if changed {
        window.refresh();
    }
}

fn close_branch(held: &Entity<Held>, window: &mut Window, cx: &mut App) {
    if held.update(cx, |held, _| held.branch.take().is_some()) {
        window.refresh();
    }
}

/// The most a list shows before it scrolls: all of it where the window has the room.
fn room(window: &Window) -> Pixels {
    window.viewport_size().height - MARGIN * 2.
}

/// `rows`, drawn from `items`, with the groups' heads and rules among them, as a menu.
fn with_heads(list: ListBox, items: &[Item], rows: Vec<Stateful<Div>>, cx: &App) -> ListBox {
    items.iter().zip(rows).enumerate().fold(list.menu(), |list, (at, (item, row))| list.children(item.before(at == 0, cx)).rows([row]))
}

/// `popup` keeps the keys pressed in it: they are none of the page's under it.
fn takes_keys(popup: Div) -> Div {
    popup.on_key_down(|_, _, cx| cx.stop_propagation())
}
