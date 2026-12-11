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
    dropdown::{BRANCH, Branch, Held, LIST, MenuEvent, SHIFT, close_branch, open_branch},
    list::{ListBox, menu_meta, menu_row},
};
use crate::widgets::{
    Handler, Side, Size,
    button::{caption, glyph, icon, icon_button},
    clipped::{Clipped, clipped},
    control::{Dismiss, FocusNext, FocusPrev, Press, control},
    place::{Over, Seen, beside, watch},
    surface::pop,
};
use crate::{Text, tokens};

/// An option's action: its glyph and what it does.
pub(super) type Act = (&'static str, SharedString);
/// Answers an action: its option, then which of its actions.
pub(super) type OnAct = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// The group a row's actions light with.
const OPTION: &str = "dropdown-option";
/// An action's square.
const ACT: f32 = 24.;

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
    /// The current option, unless it is none or a footer's.
    pub(super) chosen: Option<usize>,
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
        let row = option_row(("option", at), option.clone(), self.chosen == Some(at), cx);
        let label = self.label(("cut", at), option, command, cx);
        let meta = meta.map(|meta| menu_meta(meta, cx));
        if let Some((branch, spot)) = branch {
            return self.branch_row(row.child(label.flex_1()).children(meta), at, branch, spot, cx);
        }
        // Another row under the pointer takes the open branch away.
        let held = self.held.clone();
        let row = self.picks(row, MenuEvent::Pick(at)).child(label.flex_1()).children(meta).when(self.branched, |row| {
            row.on_hover(move |hovered, window, cx| {
                if *hovered {
                    close_branch(&held, window, cx);
                }
            })
        });
        self.with_acts(row, at, cx)
    }

    /// `row` ended by option `at`'s actions, seen while the row is under the pointer or one of them has the focus; Tab
    /// goes from the row through them, and on out of the list from the last. Hidden, they are clear, not gone: assistive
    /// tech presses them still.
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
        let (ink, lit) = (tokens(cx).color.text_3, self.acts.lit == Some(at));
        row.children(acts.iter().enumerate().map(|(n, ((glyph, label), handle))| {
            let (on_act, focus) = (on_act.clone(), self.focus.clone());
            icon_button(("act", n), label.clone(), icon(glyph, 13., ink), ACT, cx)
                .track_focus(handle)
                .opacity(if lit { 1. } else { 0. })
                .group_hover(OPTION, |style| style.opacity(1.))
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
        }))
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
        row.child(beside(bounds, Side::Right, Align::Start, px(2.), self.over.mark_beside(self.branch_list(at, branch, cx))))
    }

    /// `branch`'s items: Left and Escape go back to its row.
    fn branch_list(&self, at: usize, branch: &Branch, cx: &App) -> Div {
        let items = branch.items.iter().enumerate().map(|(item, label)| {
            let id = at << SHIFT | item;
            let row = option_row(("branch", id), label.clone(), branch.current == Some(item), cx);
            self.picks(row, MenuEvent::PickIn(at, item)).child(self.label(("cut-branch", id), label.clone(), self.commands, cx).flex_1())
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

    /// An option's words, cut where they do not fit; a `command`'s as a caption.
    fn label(&self, id: impl Into<ElementId>, text: SharedString, command: bool, cx: &App) -> Clipped {
        match command {
            true => caption(id, text, Size::Md, cx),
            false => clipped(id, Text::Field, text),
        }
        .min_w_0()
    }

    /// `row` picks `event`, the focus put back first.
    fn picks(&self, row: Stateful<Div>, event: MenuEvent) -> Stateful<Div> {
        let (focus, pick) = (self.focus.clone(), self.on_event.clone());
        row.on_activate(move |_, window, cx| {
            focus.focus(window, cx);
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

/// An open list's row, checked when it is the current one; the caller adds its label and its press.
fn option_row(id: impl Into<ElementId>, label: SharedString, here: bool, cx: &App) -> Stateful<Div> {
    control(menu_row(id, here, cx), Aria::ListBoxOption, label, cx)
}

/// An open list's pop: at least `min_w` wide, scrolling past `LIST`.
pub(super) fn pop_list(id: impl Into<ElementId>, min_w: Pixels, scroll: &ScrollHandle, cx: &App) -> Stateful<Div> {
    pop(cx).id(id).min_w(min_w).max_h(LIST).overflow_y_scroll().track_scroll(scroll).p(tokens(cx).u(1.)).flex().flex_col()
}

/// `list` with its scrollbar.
pub(super) fn scrolled(list: ListBox, scroll: &ScrollHandle) -> Div {
    div().relative().child(list).vertical_scrollbar(scroll)
}
