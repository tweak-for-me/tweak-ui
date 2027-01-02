use std::rc::Rc;

use gpui_kit::{App, Axis, Div, Pixels, Role, ScrollHandle, SharedString, Stateful, Window, div, point, prelude::*, px};

use super::{Dropdown, MenuEvent, Opened, Shown};
use crate::{
    tokens,
    widgets::{
        Anchor, ListBox,
        anchor::anchor_if,
        menu::{
            acts::Act,
            list::{HEAD, MENU_ROW, menu_head, windowed_row},
            pop::scrolled,
        },
        roving, rule, viewport,
    },
};

pub(super) enum Options {
    All(Vec<SharedString>),
    Shared(Rc<[SharedString]>, Pixels),
}

pub(super) type Details = Box<dyn Fn(usize, &App) -> (SharedString, Vec<Act>)>;

impl Dropdown {
    /// Keep the same snapshot while the option order is unchanged. Long flat lists use a fixed popup width.
    pub fn windowed(
        trigger: impl FnOnce(SharedString) -> Stateful<Div>,
        name: impl Into<SharedString>,
        options: Rc<[SharedString]>,
        current: impl Into<Option<usize>>,
        width: Pixels,
        on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::make(trigger, name.into(), Options::Shared(options, width), current.into(), on_event)
    }

    /// Builds metadata and actions for mounted options before the footer.
    pub fn details(mut self, make: impl Fn(usize, &App) -> (SharedString, Vec<Act>) + 'static) -> Self {
        self.shown.details = Some(Box::new(make));
        self
    }
}

impl Shown {
    /// Whether an open list starts anew with this: just opened, or over another snapshot of options.
    pub(super) fn starts(&self, held: &mut super::Held, was_open: bool) -> bool {
        let last = held.shown.as_ref().filter(|_| was_open).map(|last| &last.options);
        let first = !last.is_some_and(|last| last.same(&self.options))
            || held.query.is_some() != self.search.is_some()
            || (self.search.is_some()
                && matches!(self.options, Options::All(_))
                && last.is_some_and(|last| last.labels() != self.options.labels()));
        if first || last.is_some_and(|last| last.labels().len() != self.options.labels().len()) {
            held.scroll.set_offset(Default::default());
        }
        if first {
            held.revision += 1;
            held.acts.clear();
        }
        first
    }
}

impl Options {
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::All(_), Self::All(_)) => true,
            (Self::Shared(one, _), Self::Shared(other, _)) => Rc::ptr_eq(one, other),
            _ => false,
        }
    }

    pub(super) fn fixed(&self) -> Option<Pixels> {
        match self {
            Self::Shared(labels, width) if labels.len() > 24 => Some(*width),
            _ => None,
        }
    }

    pub(super) fn labels(&self) -> &[SharedString] {
        match self {
            Self::All(labels) => labels,
            Self::Shared(labels, _) => labels,
        }
    }
}

pub(super) struct Content {
    pub anchor: Option<Anchor>,
    pub enter: bool,
    pub first: bool,
}

/// The details and actions of the options `drawn`. On the list's way back its rows stay as they were: the owner may have
/// let go of what they are made from.
pub(super) fn prepare(drawn: impl Iterator<Item = usize> + Clone, menu: &mut Opened, window: &Window, cx: &mut App) {
    if !menu.held.read(cx).open {
        return;
    }
    let shown = menu.shown.clone();
    let mut acts: Vec<_> = shown.acts.iter().filter(|(of, _)| drawn.clone().any(|at| at == *of)).cloned().collect();
    let mut details = Vec::new();
    if let Some(make) = &shown.details {
        for at in drawn.take_while(|&at| at < shown.footer) {
            let (meta, more) = make(at, cx);
            details.push((at, meta));
            acts.push((at, more));
        }
    }
    let keys = acts.iter().flat_map(|(at, acts)| (0..acts.len()).map(move |n| (*at, n)));
    let mut handles = menu.held.update(cx, |held, cx| {
        held.details = details;
        roving::kept(&mut held.acts, keys, cx).into_iter()
    });
    menu.acts.of = acts.into_iter().map(|(at, acts)| (at, acts.into_iter().zip(handles.by_ref()).collect())).collect();
    menu.acts.lit = menu.acts.of.iter().find(|(_, acts)| acts.iter().any(|(_, handle)| handle.is_focused(window))).map(|(at, _)| *at);
}

/// The head and the rule over option `at`.
fn before(shown: &Shown, at: usize, cx: &App) -> Vec<Div> {
    let mut decorations = Vec::new();
    let start = shown.heads.partition_point(|head| head.at < at);
    for head in shown.heads[start..].iter().take_while(|head| head.at == at) {
        if at > 0 {
            decorations.push(rule(cx));
        }
        decorations.push(menu_head(head.text.clone(), head.meta.clone(), cx));
    }
    if at == shown.footer && at > 0 {
        decorations.push(rule(cx));
    }
    decorations
}

impl Content {
    pub(super) fn draw(self, list: Stateful<Div>, mut menu: Opened, window: &mut Window, cx: &mut App) -> Div {
        let scroll = menu.held.read(cx).scroll.clone();
        let shown = menu.shown.clone();
        let len = shown.options.labels().len();
        if shown.options.fixed().is_some() {
            return self.windowed(list, menu, &scroll, cx);
        }
        prepare(0..len, &mut menu, window, cx);
        let start = shown.start();
        let mut list = ListBox::new(list, menu.name.clone(), start);
        if shown.multi.is_some() {
            list = list.menu();
        }
        let mut children = 0;
        for at in 0..len {
            let decorations = before(&shown, at, cx);
            children += decorations.len();
            list = list.children(decorations);
            if Some(at) == start && self.first {
                scroll.scroll_to_top_of_item(children);
            }
            children += 1;
            list = list.rows([menu.row(at, cx)]);
        }
        scrolled(list.in_pop(self.enter).anchor(self.anchor), &scroll)
    }

    fn windowed(self, list: Stateful<Div>, mut menu: Opened, scroll: &ScrollHandle, cx: &App) -> Div {
        // A multiselect's rows are checkboxes of a menu: none of them is the one selected.
        let shown = menu.shown.clone();
        let multi = shown.multi.is_some();
        let list = list.role(if multi { Role::Menu } else { Role::ListBox }).aria_label(menu.name.clone());
        let len = shown.options.labels().len();
        let footer = shown.footer;
        let (chosen, rest) = (shown.chosen(), shown.start().unwrap_or(0));
        let t = tokens(cx);
        let (row, head, rule) = (t.px(MENU_ROW), t.px(HEAD), crate::widgets::surface::rule_height(cx));
        let heads: Vec<_> = shown.heads.iter().map(|head| head.at).collect();
        let offset = move |at| {
            let count = heads.partition_point(|&i| i < at);
            let rules = count - heads[..count].partition_point(|&i| i == 0) + usize::from(footer > 0 && footer < at);
            row * at as f32 + head * count as f32 + rule * rules as f32
        };
        if self.first {
            scroll.set_offset(point(px(0.), -offset(rest)));
        }
        let id = gpui_kit::ElementId::from(("options", menu.held.read(cx).revision));
        let rows = viewport::run(
            id.clone(),
            Axis::Vertical,
            len,
            Some(rest),
            offset,
            |i, _| i.into(),
            move |batch, window, cx| {
                prepare(batch.iter().map(|(i, _)| *i), &mut menu, window, cx);
                let handles = Rc::new(roving::stops(id, batch.iter().map(|(_, key)| key.clone()), None, window, cx));
                if self.enter
                    && let Some(slot) = batch.iter().position(|&(i, _)| i == rest)
                {
                    let handle = handles[slot].clone();
                    window.defer(cx, move |window, cx| handle.focus(window, cx));
                }
                move |slot: usize, at: usize, _: &mut Window, cx: &mut App| {
                    let row = windowed_row(menu.row(at, cx), handles.clone(), slot, (!multi).then_some(chosen == Some(at)));
                    div()
                        .flex()
                        .flex_col()
                        .children(before(&shown, at, cx))
                        .child(anchor_if(self.anchor.map(|anchor| anchor.item(at)), row))
                }
            },
        );
        scrolled(list.child(rows), scroll)
    }
}

#[cfg(test)]
mod tests;
