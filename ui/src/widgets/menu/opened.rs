//! A dropdown's open list: its rows, an option's actions.

use std::rc::Rc;

use gpui_kit::{App, Div, Entity, FocusHandle, Role as Aria, SharedString, Stateful, Window, div, prelude::*, px};

use super::{
    dropdown::{Held, MenuEvent, MultiSelection},
    list::{CHECK, check, menu_icon, menu_item, menu_meta},
};
use crate::widgets::{
    Handler, Size,
    button::{caption, icon, icon_button},
    clipped::clipped,
    control::{FocusNext, FocusPrev, Press, control},
};
use crate::{Text, tokens};

/// An option's action: its glyph and what it does.
pub(super) type Act = (&'static str, SharedString);
/// Answers an action: its option, then which of its actions.
pub(super) type OnAct = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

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

/// One frame of the open list: what its rows share.
pub(super) struct Opened {
    pub(super) name: SharedString,
    pub(super) icons: Vec<(usize, &'static str)>,
    /// The current option, unless it is none or a footer's.
    pub(super) chosen: Option<usize>,
    /// A multiselect's picks (`Dropdown::windowed_multi`): every option is a checkbox, none is the current one.
    pub(super) multi: Option<MultiSelection>,
    /// Where a pick puts the focus: the trigger's, or the field's.
    pub(super) focus: FocusHandle,
    pub(super) held: Entity<Held>,
    pub(super) on_event: Handler<MenuEvent>,
    /// Options from here on are commands (`Dropdown::footer`).
    pub(super) footer: usize,
    pub(super) acts: Acts,
}

impl Opened {
    /// Where the list opens: the current option, or a multiselect's first pick.
    pub(super) fn start(&self) -> Option<usize> {
        self.chosen.or_else(|| self.multi.as_ref().and_then(MultiSelection::first))
    }

    /// Option `at`: a press on it picks it.
    pub(super) fn row(&self, at: usize, option: SharedString, meta: Option<SharedString>, cx: &App) -> Stateful<Div> {
        let glyph = self.icons.iter().find(|(of, _)| *of == at).map(|&(_, path)| path);
        let acts = self.acts.of.iter().any(|(of, acts)| *of == at && !acts.is_empty()).then_some(self.acts.lit == Some(at));
        let on = self.multi.as_ref().map(|picks| picks.contains(at));
        let here = self.chosen == Some(at) || on == Some(true);
        let label = match at >= self.footer {
            true => caption("label", option.clone(), Size::Md, cx),
            false => clipped("label", Text::Field, option.clone()),
        };
        // A list option's selection would hide a multiselect's checkbox state.
        let role = if on.is_some() { Aria::MenuItemCheckBox } else { Aria::ListBoxOption };
        let row = control(menu_item(("option", at), here, cx), role, option, cx)
            .when_some(on, |row, on| row.aria_toggled(on.into()))
            .when_some(glyph, |row, path| row.child(menu_icon(path, false, cx)))
            .child(label.min_w_0().flex_1())
            .when_some(meta, |row, meta| row.child(under(menu_meta(meta, cx), acts)))
            .when(here, |row| row.child(under(div().flex_none().child(check(cx)), acts)))
            // Off, it keeps the check's space.
            .when(on == Some(false), |row| row.child(div().w(px(CHECK)).flex_none()));
        let row = self.picks(row, at);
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

    /// `row` picks option `at`, the focus put back first; a multiselect's keeps it, for the next pick: the list closing
    /// gives it back.
    fn picks(&self, row: Stateful<Div>, at: usize) -> Stateful<Div> {
        let (held, focus, pick) = (self.held.clone(), self.focus.clone(), self.on_event.clone());
        let multi = self.multi.is_some();
        row.on_activate(move |_, window, cx| {
            if multi {
                let focused = window.focused(cx);
                held.update(cx, |held, _| held.switched = focused);
            } else {
                focus.focus(window, cx);
            }
            pick(MenuEvent::Pick(at), window, cx);
        })
    }
}

/// A trailing part, faded while the row's actions show over it.
fn under(part: Div, acts: Option<bool>) -> Div {
    match acts {
        Some(true) => part.opacity(0.),
        Some(false) => part.group_hover(OPTION, |style| style.opacity(0.)),
        None => part,
    }
}
