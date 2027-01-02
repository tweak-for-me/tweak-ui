//! A dropdown's open list: its rows, an option's actions.

use std::rc::Rc;

use gpui_kit::{App, Div, Entity, FocusHandle, Role as Aria, SharedString, Stateful, Window, div, prelude::*};

use super::{
    acts::{Act, under, with_acts},
    dropdown::{Held, MenuEvent, Shown},
    list::{CHECK, check, menu_icon, menu_item, menu_meta},
};
use crate::widgets::{
    Handler, Size,
    button::caption,
    clipped::clipped,
    control::{Press, control},
};
use crate::{Text, tokens};

/// Answers an action: its option, then which of its actions.
pub(super) type OnAct = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// The options' actions, each with its focus, by option.
pub(super) struct Acts {
    pub(super) of: Vec<(usize, Vec<(Act, FocusHandle)>)>,
    /// The option one of whose actions has the focus.
    pub(super) lit: Option<usize>,
}

/// One frame of the open list: what its rows share.
pub(super) struct Opened {
    pub(super) name: SharedString,
    pub(super) shown: Rc<Shown>,
    /// Where a pick puts the focus: the trigger's, or the field's.
    pub(super) focus: FocusHandle,
    pub(super) held: Entity<Held>,
    pub(super) on_event: Handler<MenuEvent>,
    pub(super) acts: Acts,
}

impl Opened {
    /// Option `at`: a press on it picks it.
    pub(super) fn row(&self, at: usize, cx: &App) -> Stateful<Div> {
        let option = self.shown.label(at);
        let details = &self.held.read(cx).details;
        let meta = self.shown.metas.iter().chain(details).find(|(of, _)| *of == at).map(|(_, meta)| meta.clone());
        let glyph = self.shown.icons.iter().find(|(of, _)| *of == at).map(|&(_, path)| path);
        let acts = self.acts.of.iter().any(|(of, acts)| *of == at && !acts.is_empty()).then_some(self.acts.lit == Some(at));
        let on = self.shown.multi.as_ref().map(|picks| picks.contains(at));
        let here = self.shown.chosen() == Some(at) || on == Some(true);
        let label = match at >= self.shown.footer {
            true => caption("label", option.clone(), Size::Md, cx),
            false => clipped("label", Text::Field, option.clone()),
        };
        // A list option's selection would hide a multiselect's checkbox state.
        let role = if on.is_some() { Aria::MenuItemCheckBox } else { Aria::ListBoxOption };
        let row = control(menu_item(("option", at), here, cx), role, option, cx)
            .when_some(on, |row, on| row.aria_toggled(on.into()))
            .when_some(self.shown.lead.as_ref(), |row, lead| row.child(lead(at, cx)))
            .when_some(glyph, |row, path| row.child(menu_icon(path, None, cx)))
            .child(label.min_w_0().flex_1())
            .when_some(meta, |row, meta| row.child(under(menu_meta(meta, cx), acts)))
            .when(here, |row| row.child(under(div().flex_none().child(check(cx)), acts)))
            // Off, it keeps the check's space.
            .when(on == Some(false), |row| row.child(div().w(tokens(cx).px(CHECK)).flex_none()));
        let row = self.picks(row, at);
        self.with_acts(row, at, cx)
    }

    fn with_acts(&self, row: Stateful<Div>, at: usize, cx: &App) -> Stateful<Div> {
        let Some(on_act) = self.shown.on_act.clone() else { return row };
        let Some((_, acts)) = self.acts.of.iter().find(|(of, _)| *of == at) else { return row };
        let focus = self.focus.clone();
        let press = move |n: usize, window: &mut Window, cx: &mut App| {
            // As a pick: the owner closes the list, the trigger keeps the focus.
            focus.focus(window, cx);
            on_act(at, n, window, cx);
        };
        with_acts(row, acts, self.acts.lit == Some(at), &self.held.read(cx).left, press, cx)
    }

    /// `row` picks option `at`, the focus put back first; a multiselect's keeps it, for the next pick: the list closing
    /// gives it back.
    fn picks(&self, row: Stateful<Div>, at: usize) -> Stateful<Div> {
        let (held, focus, pick) = (self.held.clone(), self.focus.clone(), self.on_event.clone());
        let multi = self.shown.multi.is_some();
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
