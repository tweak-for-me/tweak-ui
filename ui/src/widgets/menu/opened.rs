//! A dropdown's open list: its rows, a branch's list beside its row, an option's actions.

use std::rc::Rc;

use gpui_kit::{
    App, Div, ElementId, Entity, FocusHandle, Pixels, Role as Aria, ScrollHandle, SharedString, Stateful, Window,
    base::{Align, ElementExt},
    component::scroll::ScrollableElement,
    div,
    prelude::*,
    px,
};

use super::{
    dropdown::{Held, MenuEvent, MultiSelection, close_branch, open_branch},
    list::{CHECK, ListBox, check, menu_icon, menu_item, menu_meta},
};
use crate::widgets::{
    Handler, Side, Size,
    button::{caption, glyph, icon, icon_button},
    clipped::clipped,
    control::{Dismiss, FocusNext, FocusPrev, Press, control},
    place::{Over, Seen, beside, watch},
    surface::{EDGE, pop},
};
use crate::{Text, tokens};

/// An option's action: its glyph and what it does.
pub(super) type Act = (&'static str, SharedString);
/// Answers an action: its option, then which of its actions.
pub(super) type OnAct = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// An option that opens a list of its own beside it.
pub(super) struct Branch {
    pub(super) at: usize,
    pub(super) items: Vec<Item>,
    pub(super) current: Option<usize>,
}

/// A branch's item; a switch's (`Dropdown::branch_checked`) says whether it is on and has a meta.
pub(super) struct Item {
    pub(super) label: SharedString,
    pub(super) on: Option<bool>,
    pub(super) meta: Option<SharedString>,
}

/// Item ids of a branch are `at << SHIFT | item`.
pub(super) const SHIFT: usize = 16;
/// The most an open list shows before it scrolls.
pub(super) const LIST: Pixels = px(300.);
/// A branch's list, at least.
pub(super) const BRANCH: Pixels = px(180.);

/// The group a row's actions light with.
const OPTION: &str = "dropdown-option";
/// An action's square.
pub(super) const ACT: f32 = 24.;

/// The options' actions, each with its focus, by option; and who answers them.
pub(super) struct Acts {
    pub(super) of: Vec<(usize, Vec<(Act, FocusHandle)>)>,
    /// The option one of whose actions has the focus.
    pub(super) lit: Option<usize>,
    pub(super) on_act: Option<OnAct>,
}

/// One frame of the open list: what its rows and a branch's list share.
pub(super) struct Opened {
    pub(super) name: SharedString,
    pub(super) commands: bool,
    pub(super) icons: Vec<(usize, &'static str)>,
    /// The current option, unless it is none or a footer's.
    pub(super) chosen: Option<usize>,
    /// Commands that turn something on or off, each with whether it is on (`Dropdown::checked`).
    pub(super) checked: Vec<(usize, bool)>,
    /// A multiselect's picks (`Dropdown::windowed_multi`): every option is a checkbox, none is the current one.
    pub(super) multi: Option<MultiSelection>,
    /// Some option is a branch.
    pub(super) branched: bool,
    /// Where a pick or a closed branch puts the focus: the trigger's, or the field's.
    pub(super) focus: FocusHandle,
    pub(super) held: Entity<Held>,
    pub(super) on_event: Handler<MenuEvent>,
    pub(super) over: Over,
    /// The branch open beside its row, whether the keys opened it, and its scroll.
    pub(super) branch: Option<usize>,
    pub(super) enter_branch: bool,
    pub(super) branch_scroll: ScrollHandle,
    /// Options from here on are commands (`Dropdown::footer`).
    pub(super) footer: usize,
    pub(super) acts: Acts,
}

impl Opened {
    /// Where the list opens: the current option, or a multiselect's first pick.
    pub(super) fn start(&self) -> Option<usize> {
        self.chosen.or_else(|| self.multi.as_ref().and_then(MultiSelection::first))
    }

    /// Option `at`: a pick, or with `branch` (and where its row was drawn) a row that opens its list beside it.
    pub(super) fn row(
        &self,
        at: usize,
        option: SharedString,
        branch: Option<(&Branch, &Entity<Seen>)>,
        meta: Option<SharedString>,
        cx: &App,
    ) -> Stateful<Div> {
        let command = self.commands || at >= self.footer;
        let toggled = match &self.multi {
            Some(picks) => Some(picks.contains(at)),
            None => self.checked.iter().rev().find(|(of, _)| *of == at).map(|&(_, on)| on),
        };
        let glyph = self.icons.iter().find(|(of, _)| *of == at).map(|&(_, path)| path);
        let item = Item { label: option, on: toggled, meta };
        let acts = self.acts.of.iter().any(|(of, acts)| *of == at && !acts.is_empty()).then_some(self.acts.lit == Some(at));
        let row = option_row(("option", at), &item, command, self.chosen == Some(at), glyph, acts, cx);
        if let Some((branch, spot)) = branch {
            return self.branch_row(row, at, branch, spot, cx);
        }
        // Another row under the pointer takes the open branch away.
        let held = self.held.clone();
        // A multiselect's row is a switch: it keeps the focus and the list for the next pick.
        let row = match self.multi {
            Some(_) => self.switches(row, MenuEvent::Pick(at)),
            None => self.picks(row, MenuEvent::Pick(at)),
        };
        let row = row.when(self.branched, |row| {
            row.on_hover(move |hovered, window, cx| {
                if *hovered {
                    close_branch(&held, window, cx);
                }
            })
        });
        self.with_acts(row, at, cx)
    }

    /// `row` with option `at`'s actions over its end, seen while the row is under the pointer or one of them has the
    /// focus, taking no room meanwhile; Tab goes from the row through them, and on out of the list from the last. Hidden,
    /// they are clear, not gone: assistive tech presses them still.
    fn with_acts(&self, row: Stateful<Div>, at: usize, cx: &App) -> Stateful<Div> {
        let Some(on_act) = &self.acts.on_act else { return row };
        let Some(acts) = self.acts.of.iter().find(|(of, _)| *of == at).map(|(_, acts)| acts).filter(|acts| !acts.is_empty()) else {
            return row;
        };
        let handles: Vec<FocusHandle> = acts.iter().map(|(_, handle)| handle.clone()).collect();
        let (forth, back, held) = (handles.clone(), handles, self.held.clone());
        let row = row
            .group(OPTION)
            .on_action(move |_: &FocusNext, window, cx| match forth.iter().position(|handle| handle.is_focused(window)) {
                None => {
                    let from = window.focused(cx);
                    held.update(cx, |held, _| held.act_from = from);
                    forth[0].focus(window, cx);
                }
                Some(n) if n + 1 < forth.len() => forth[n + 1].focus(window, cx),
                // From the last, on out of the list.
                Some(_) => cx.propagate(),
            })
            .on_action({
                let held = self.held.clone();
                move |_: &FocusPrev, window, cx| match back.iter().position(|handle| handle.is_focused(window)) {
                    Some(0) => match held.read(cx).act_from.clone() {
                        Some(row) => row.focus(window, cx),
                        None => cx.propagate(),
                    },
                    Some(n) => back[n - 1].focus(window, cx),
                    None => cx.propagate(),
                }
            });
        let t = tokens(cx);
        let lit = self.acts.lit == Some(at);
        // Over the check's column, their glyphs where it sits.
        let over = div()
            .absolute()
            .top_0()
            .bottom_0()
            .right(t.u(2.5) - px((ACT - CHECK) / 2.))
            .flex()
            .items_center()
            .gap(t.u(2.5))
            .opacity(if lit { 1. } else { 0. })
            .group_hover(OPTION, |style| style.opacity(1.));
        row.relative().child(over.children(acts.iter().enumerate().map(|(n, ((glyph, label), handle))| {
            let (on_act, focus) = (on_act.clone(), self.focus.clone());
            icon_button(("act", n), label.clone(), icon(glyph, 13., t.color.text_3), ACT, cx)
                .track_focus(handle)
                .on_press(move |_, window, cx| {
                    cx.stop_propagation();
                    // As a pick: the owner closes the list, the trigger keeps the focus.
                    focus.focus(window, cx);
                    on_act(at, n, window, cx);
                })
                // The row never sees the press start (released over it, it is still no pick), and the focus stays.
                .on_any_mouse_down(|_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
        })))
    }

    /// A branch's row, its words in: hovering it, Right on it or a press opens its list beside it.
    fn branch_row(&self, row: Stateful<Div>, at: usize, branch: &Branch, spot: &Entity<Seen>, cx: &App) -> Stateful<Div> {
        let t = tokens(cx);
        let open = self.branch == Some(at);
        let (hover, activate, keys) = (self.held.clone(), self.held.clone(), self.held.clone());
        let row = row
            .aria_expanded(open)
            .on_prepaint(watch(spot, None))
            .on_hover(move |hovered, window, cx| {
                if *hovered {
                    open_branch(&hover, at, false, window, cx);
                }
            })
            .on_activate(move |_, window, cx| open_branch(&activate, at, true, window, cx))
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "right" {
                    open_branch(&keys, at, true, window, cx);
                    cx.stop_propagation();
                }
            })
            .child(icon(glyph::CHEVRON_RIGHT, 14., t.color.text_3));
        let Some(bounds) = spot.read(cx).bounds().filter(|_| open) else { return row };
        // The parent can have custom padding. Align the first item of the submenu with its row.
        let mut target = self.over.bounds();
        target.origin.y = bounds.top() - list_pad(cx) - EDGE;
        target.size.height = bounds.size.height;
        row.child(beside(target, Side::Right, Align::Start, t.u(1.5), self.over.mark_beside(self.branch_list(at, branch, cx))))
    }

    /// `branch`'s items: Left and Escape go back to its row.
    fn branch_list(&self, at: usize, branch: &Branch, cx: &App) -> Div {
        let items = branch.items.iter().enumerate().map(|(n, item)| {
            let id = at << SHIFT | n;
            let current = branch.current == Some(n);
            let row = option_row(("branch", id), item, self.commands, current, None, None, cx);
            match item.on {
                Some(_) => self.switches(row, MenuEvent::PickIn(at, n)),
                None => self.picks(row, MenuEvent::PickIn(at, n)),
            }
        });
        let (escape, left) = (self.back(), self.back());
        let list = pop_list(("branch-list", at), BRANCH, &self.branch_scroll, cx)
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
        scrolled(ListBox::new(list, self.name.clone(), branch.current).rows(items).in_pop(self.enter_branch), &self.branch_scroll)
    }

    /// `row` picks `event`, the focus put back first.
    fn picks(&self, row: Stateful<Div>, event: MenuEvent) -> Stateful<Div> {
        let (focus, pick) = (self.focus.clone(), self.on_event.clone());
        row.on_activate(move |_, window, cx| {
            focus.focus(window, cx);
            pick(event, window, cx);
        })
    }

    /// A switch's `row` picks `event` and keeps the focus, for the next one; the list closing gives it back.
    fn switches(&self, row: Stateful<Div>, event: MenuEvent) -> Stateful<Div> {
        let (held, pick) = (self.held.clone(), self.on_event.clone());
        row.on_activate(move |_, window, cx| {
            let focused = window.focused(cx);
            held.update(cx, |held, _| held.switched = focused);
            pick(event, window, cx);
        })
    }

    /// Back to the trigger, and from there into the list on the current row: the branch closed by Left or Escape.
    fn back(&self) -> impl Fn(&mut Window, &mut App) + use<> {
        let (held, focus) = (self.held.clone(), self.focus.clone());
        move |window: &mut Window, cx: &mut App| {
            held.update(cx, |held, _| held.enter = true);
            focus.focus(window, cx);
            close_branch(&held, window, cx);
        }
    }
}

/// A switch keeps the check's space while off. A list option's selection would hide its checkbox state. `acts`: it has
/// actions over its end, `Some(true)` while one has the focus: its meta and check fade under them.
fn option_row(
    id: impl Into<ElementId>,
    item: &Item,
    command: bool,
    current: bool,
    glyph: Option<&'static str>,
    acts: Option<bool>,
    cx: &App,
) -> Stateful<Div> {
    let here = current || item.on == Some(true);
    let label = match command {
        true => caption("label", item.label.clone(), Size::Md, cx),
        false => clipped("label", Text::Field, item.label.clone()),
    };
    let role = if item.on.is_some() { Aria::MenuItemCheckBox } else { Aria::ListBoxOption };
    control(menu_item(id, here, cx), role, item.label.clone(), cx)
        .when_some(item.on, |row, on| row.aria_toggled(on.into()))
        .when_some(glyph, |row, path| row.child(menu_icon(path, false, cx)))
        .child(label.min_w_0().flex_1())
        .when_some(item.meta.clone(), |row, meta| row.child(under(menu_meta(meta, cx), acts)))
        .when(here, |row| row.child(under(div().flex_none().child(check(cx)), acts)))
        .when(item.on == Some(false), |row| row.child(div().w(px(CHECK)).flex_none()))
}

/// A trailing part, faded while the row's actions show over it.
fn under(part: Div, acts: Option<bool>) -> Div {
    match acts {
        Some(true) => part.opacity(0.),
        Some(false) => part.group_hover(OPTION, |style| style.opacity(0.)),
        None => part,
    }
}

fn list_pad(cx: &App) -> Pixels {
    tokens(cx).u(1.)
}

/// An open list's pop: at least `min_w` wide, scrolling past `LIST`.
pub(super) fn pop_list(id: impl Into<ElementId>, min_w: Pixels, scroll: &ScrollHandle, cx: &App) -> Stateful<Div> {
    pop(cx).id(id).min_w(min_w).max_h(LIST).overflow_y_scroll().track_scroll(scroll).p(list_pad(cx)).flex().flex_col()
}

/// `list` with its scrollbar.
pub(super) fn scrolled(list: impl IntoElement, scroll: &ScrollHandle) -> Div {
    div().relative().child(list).vertical_scrollbar(scroll)
}
