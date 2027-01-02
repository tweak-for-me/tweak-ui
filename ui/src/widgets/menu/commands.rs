//! A menu's open list of commands, as a button's menu and a right press's share it: whether it is open, its rows, and a
//! branch's list beside its row.

use std::{mem, rc::Rc};

use gpui_kit::{
    App, Deferred, Div, ElementId, Entity, FocusHandle, Focusable, Pixels, ScrollHandle, SharedString, Stateful, Window,
    base::{Align, ElementExt, PopoverState},
    prelude::*,
    px,
};
use rustc_hash::FxHashMap;

use super::{
    Item, ListBox,
    acts::{Left, with_acts},
    pop::{LIST, bare_list, list_pad, pop_list, scrolled},
};
use crate::{
    tokens,
    widgets::{
        Callback, Handler, Side,
        button::{glyph, icon},
        control::{Dismiss, KEY_CONTEXT, Press},
        entrance::{Entrance, Stand},
        place::{Over, Seen, room, seen, watch},
        surface::{EDGE, pop},
    },
};

/// A menu's list, at least: a trigger's (by default), a right click's and a branch's.
pub(super) const WIDTH: Pixels = px(180.);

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
    /// The branch opened last, whether it still is.
    last: Option<usize>,
    /// Each branch's scroll, from its top as it opens.
    scrolls: FxHashMap<usize, ScrollHandle>,
    stand: Stand,
    /// The keys opened the branch: its list takes the focus.
    enter: bool,
    /// Holds the focus while a row of the branch's list has it.
    inside: Option<FocusHandle>,
    /// The items' actions' focus: by the branch they are in, their item and their place.
    acts: FxHashMap<(Option<usize>, usize, usize), FocusHandle>,
    /// The branch's row to take the focus: Left or Escape closed it, or the pointer took the list from under the focus.
    back: Option<usize>,
}

impl Held {
    fn has_focus_inside(&self, window: &Window, cx: &App) -> bool {
        self.branch.is_some() && self.inside.as_ref().is_some_and(|inside| inside.contains_focused(window, cx))
    }
}

/// One frame of a menu.
pub(super) struct Commands {
    id: ElementId,
    state: Entity<PopoverState>,
    held: Entity<Held>,
    pub(super) entrance: Entrance,
    told: Option<Handler<bool>>,
    left: Left,
}

impl Commands {
    pub(super) fn under(id: &ElementId, kept: Option<Kept>, window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state((id.clone(), "state"), cx, |_, cx| PopoverState::new(false, cx));
        // Kept: the focus follows what the caller says, as a kept popover's does; a press it leaves closed moves none.
        if let Some((open, _)) = kept.as_ref().filter(|_| !Over::goes_back()) {
            state.update(cx, |state, cx| state.sync_open(*open, window, cx));
        }
        let entrance = Entrance::of(id.clone(), state.read(cx).is_open(), window, cx);
        let held = window.use_keyed_state((id.clone(), "held"), cx, |_, _| Held::default());
        let left = window.use_keyed_state((id.clone(), "left"), cx, |_, _| None);
        Self { id: id.clone(), state, held, entrance, told: kept.map(|(_, told)| told), left }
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
        let open = self.entrance.open();
        let first = open && !self.held.read(cx).was_open;
        if open {
            let items: Rc<[Item]> = items(cx).into();
            self.held.update(cx, |held, cx| match first {
                true => *held = Held { was_open: true, items, ..Held::default() },
                false => {
                    // Another in its place, or one that opens nothing now, is not the branch that was opened.
                    let name = |items: &[Item], at: usize| items.get(at).filter(|item| item.opens()).map(|item| item.label.clone());
                    let kept = held.branch.filter(|at| name(&items, *at).is_some_and(|new| Some(new) == name(&held.items, *at)));
                    if kept != held.branch {
                        held.back =
                            held.branch.filter(|_| held.has_focus_inside(window, cx)).map(|at| at.min(items.len().saturating_sub(1)));
                        (held.branch, held.last) = (None, None);
                    }
                    held.items = items;
                }
            });
        } else {
            let gone = !self.entrance.shows();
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
            // The arrows move the focus off a branch's row: its list is no longer the one beside the focus.
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "up" | "down" | "home" | "end") {
                    close_branch(&closing, window, cx);
                }
            });
        let mut rows = Vec::with_capacity(items.len());
        for (at, item) in items.iter().enumerate() {
            rows.push(if !item.opens() {
                let held = self.held.clone();
                // Another row under the pointer takes the open branch away.
                self.command(None, at, item, item.stays, window, cx).when(branch.is_some(), |row| {
                    row.on_hover(move |hovered, window, cx| {
                        if *hovered {
                            close_branch(&held, window, cx);
                        }
                    })
                })
            } else {
                self.branch_row(item.row(("item", at), false, cx), at, open && branch == Some(at), window, cx)
            });
        }
        let start = back.or_else(|| items.iter().position(Item::is_current));
        let list = with_heads(ListBox::new(list, name, start), &items, rows, cx).in_pop(first || back.is_some());
        let list = takes_keys(scrolled(list, &scroll))
            // Its Escape comes before one an app binds in a context of its own around it.
            .key_context(KEY_CONTEXT)
            .track_focus(&self.state.read(cx).focus_handle(cx))
            .children(self.beside(&items, enter, window, cx));
        Some((over.clone(), over.mark(list)))
    }

    /// A branch's row: under the pointer, by Right on it or a press its list opens beside it.
    fn branch_row(&self, row: Stateful<Div>, at: usize, open: bool, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let (hover, press, keys) = (self.held.clone(), self.held.clone(), self.held.clone());
        row.aria_expanded(open)
            .on_prepaint(watch(&self.spot(at, window, cx), None))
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
            .child(icon(glyph::CHEVRON_RIGHT, 14., tokens(cx).color.text_3))
    }

    fn spot(&self, at: usize, window: &mut Window, cx: &mut App) -> Entity<Seen> {
        seen(&(self.id.clone(), SharedString::from(format!("item-{at}"))).into(), window, cx)
    }

    /// The list beside a branch's row: one popup for them all, which the next branch takes over.
    fn beside(&self, items: &[Item], enter: bool, window: &mut Window, cx: &mut App) -> Option<Deferred> {
        let open = self.entrance.open() && self.held.read(cx).branch.is_some();
        let entrance = Entrance::of((self.id.clone(), "branch"), open, window, cx);
        let shown = self.held.read(cx).last.filter(|at| entrance.shows() && items.get(*at).is_some_and(Item::opens));
        let row = shown.and_then(|at| Some((at, self.spot(at, window, cx).read(cx).bounds()?)));
        let Some((at, row)) = row else {
            self.held.update(cx, |held, _| held.stand = Stand::default());
            return None;
        };
        let (swap, stand, over) = self.held.update(cx, |held, cx| {
            let swap = held.stand.show(at, row, window, cx);
            (swap, held.stand.clone(), held.over.clone())
        });
        // Beside the menu, whatever its padding, its first item in line with the row.
        let mut target = over.bounds();
        target.origin.y = row.top() - list_pad(cx) - EDGE;
        target.size.height = row.size.height;
        let list = self.branch(at, &items[at], open && enter, window, cx).into_any_element();
        let before = swap.before.and_then(|at| Some(self.branch(at, items.get(at)?, false, window, cx).into_any_element()));
        // Noted where it is drawn now, for a press on it; one where it is on its way back is outside.
        let face = pop(cx).size_full();
        let face = if entrance.leaving() { face } else { over.mark_beside(face).size_full().occlude() };
        let popup = stand.popup(swap, face.into_any_element(), list, before);
        Some(entrance.taking_over(swap).beside(target, Side::Right, Align::Start, tokens(cx).u(1.5), popup))
    }

    /// The list of `item`, the one at `at`, with no face.
    fn branch(&self, at: usize, item: &Item, enter: bool, window: &Window, cx: &mut App) -> Stateful<Div> {
        let focus = self.held.update(cx, |held, cx| held.inside.get_or_insert_with(|| cx.focus_handle()).clone());
        let scroll = self.held.read(cx).scrolls.get(&at).cloned().unwrap_or_default();
        let (escape, left) = (self.leaves_branch(), self.leaves_branch());
        let list = bare_list(("branch", at), WIDTH, LIST.min(room(window)), &scroll, cx)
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
        let rows = item
            .branch
            .iter()
            .enumerate()
            .map(|(n, item)| self.command(Some(at), n, item, item.stays || item.is_checkbox(), window, cx))
            .collect();
        let list = ListBox::new(list, item.label.clone(), item.branch.iter().position(Item::is_current));
        // Under an id of its own: two scrollbars are drawn while one list takes over from another.
        let list = scrolled(with_heads(list, &item.branch, rows, cx).in_pop(enter), &scroll);
        takes_keys(list).id(("beside", at)).track_focus(&focus)
    }

    /// The row of `item`, the one at `at` in the menu or in the list of `branch`. It does what the item does, the menu
    /// closed first unless it `stays`; so do its actions.
    fn command(&self, branch: Option<usize>, at: usize, item: &Item, stays: bool, window: &Window, cx: &mut App) -> Stateful<Div> {
        let acts: Vec<_> = self.held.update(cx, |held, cx| {
            let mut handle = |n| held.acts.entry((branch, at, n)).or_insert_with(|| cx.focus_handle()).clone();
            item.acts.iter().enumerate().map(|(n, (act, _))| (act.clone(), handle(n))).collect()
        });
        let lit = acts.iter().any(|(_, handle)| handle.is_focused(window));
        let row = item.row(("item", at), lit, cx);
        if item.disabled {
            return row.unavailable();
        }
        let close = (!stays).then(|| self.closes());
        let runs = {
            let state = self.state.clone();
            move |run: Option<&Callback>, window: &mut Window, cx: &mut App| {
                // Closed by the pick before, whether drawn since or not, it takes no second one.
                if !state.read(cx).is_open() {
                    return;
                }
                for run in [close.as_ref(), run].into_iter().flatten() {
                    run(window, cx);
                }
            }
        };
        let (pick, picks) = (item.pick.clone(), runs.clone());
        let row = row.on_activate(move |_, window, cx| picks(pick.as_ref(), window, cx));
        let does: Rc<[Callback]> = item.acts.iter().map(|(_, act)| act.clone()).collect();
        with_acts(row, &acts, lit, &self.left, move |n, window, cx| runs(does.get(n), window, cx), cx)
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
    let changed = held.update(cx, |held, cx| {
        held.enter |= keys;
        if held.branch == Some(at) {
            return keys;
        }
        if !keys && held.has_focus_inside(window, cx) {
            held.back = Some(at);
        }
        (held.branch, held.last) = (Some(at), Some(at));
        held.scrolls.insert(at, ScrollHandle::new());
        true
    });
    if changed {
        window.refresh();
    }
}

fn close_branch(held: &Entity<Held>, window: &mut Window, cx: &mut App) {
    let closed = held.update(cx, |held, cx| {
        let inside = held.has_focus_inside(window, cx);
        let closed = held.branch.take();
        if inside {
            held.back = closed;
        }
        closed.is_some()
    });
    if closed {
        window.refresh();
    }
}

/// `rows`, drawn from `items`, with the groups' heads and rules among them, as a menu.
fn with_heads(list: ListBox, items: &[Item], rows: Vec<Stateful<Div>>, cx: &App) -> ListBox {
    items.iter().zip(rows).enumerate().fold(list.menu(), |list, (at, (item, row))| list.children(item.before(at == 0, cx)).rows([row]))
}

/// `popup` keeps the keys pressed in it: they are none of the page's under it.
fn takes_keys(popup: Div) -> Div {
    popup.on_key_down(|_, _, cx| cx.stop_propagation())
}
