use std::rc::Rc;

use gpui_kit::{App, Div, Pixels, Role, ScrollHandle, SharedString, Stateful, Window, div, point, prelude::*, px};

use super::{Act, Branch, Dropdown, Head, MenuEvent, Opened};
use crate::widgets::{
    Anchor, ListBox,
    anchor::anchor_if,
    menu::{
        list::{HEAD, MENU_ROW, menu_head, windowed_row},
        opened::scrolled,
    },
    place::seen,
    roving, rule, viewport,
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
        current: usize,
        width: Pixels,
        on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::make(trigger, name.into(), Options::Shared(options, width), current, on_event)
    }

    /// Builds metadata and actions for mounted options before the footer.
    pub fn details(mut self, make: impl Fn(usize, &App) -> (SharedString, Vec<Act>) + 'static) -> Self {
        self.details = Some(Box::new(make));
        self
    }
}

impl Options {
    pub(super) fn start(&self, held: &mut super::Held, was_open: bool) -> bool {
        let snapshot = match self {
            Self::All(_) => None,
            Self::Shared(labels, _) => Some(Rc::downgrade(labels)),
        };
        let first = !was_open
            || match (&held.snapshot, &snapshot) {
                (None, None) => false,
                (Some(old), Some(new)) => !old.ptr_eq(new),
                _ => true,
            };
        if first || held.rows != self.labels().len() {
            held.scroll.set_offset(Default::default());
        }
        held.rows = self.labels().len();
        held.snapshot = snapshot;
        if first {
            held.revision += 1;
            held.act_from = None;
            held.acts.clear();
        }
        first
    }

    pub(super) fn fixed(&self, branched: bool) -> Option<Pixels> {
        match self {
            Self::Shared(labels, width) if labels.len() > 24 && !branched => Some(*width),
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
    pub options: Options,
    pub heads: Vec<Head>,
    pub metas: Vec<(usize, SharedString)>,
    pub acts: Vec<(usize, Vec<Act>)>,
    pub details: Option<Details>,
    pub branches: Vec<Branch>,
    pub anchor: Option<Anchor>,
    pub enter: bool,
    pub first: bool,
}

impl Content {
    fn prepare(&mut self, indices: impl Iterator<Item = usize>, menu: &mut Opened, window: &Window, cx: &mut App) {
        if let Some(make) = &self.details {
            for at in indices.take_while(|&i| i < menu.footer) {
                let (meta, acts) = make(at, cx);
                self.metas.push((at, meta));
                self.acts.push((at, acts));
            }
        }
        let keys = self.acts.iter().flat_map(|(at, acts)| (0..acts.len()).map(move |n| (*at, n)));
        let mut handles = menu.held.update(cx, |held, cx| roving::kept(&mut held.acts, keys, cx)).into_iter();
        menu.acts.of = self.acts.drain(..).map(|(at, acts)| (at, acts.into_iter().zip(handles.by_ref()).collect())).collect();
        menu.acts.lit = menu.acts.of.iter().find(|(_, acts)| acts.iter().any(|(_, handle)| handle.is_focused(window))).map(|(at, _)| *at);
    }

    fn before(&self, at: usize, footer: usize, cx: &App) -> Vec<Div> {
        let mut decorations = Vec::new();
        let start = self.heads.partition_point(|head| head.at < at);
        for head in self.heads[start..].iter().take_while(|head| head.at == at) {
            if at > 0 {
                decorations.push(rule(cx));
            }
            decorations.push(menu_head(head.text.clone(), head.meta.clone(), cx));
        }
        if at == footer && at > 0 {
            decorations.push(rule(cx));
        }
        decorations
    }

    fn meta(&self, at: usize) -> Option<SharedString> {
        self.metas.iter().find(|(of, _)| *of == at).map(|(_, meta)| meta.clone())
    }

    pub(super) fn draw(mut self, list: Stateful<Div>, mut menu: Opened, window: &mut Window, cx: &mut App) -> Div {
        let scroll = menu.held.read(cx).scroll.clone();
        let len = self.options.labels().len();
        if self.options.fixed(menu.branched).is_some() {
            return self.windowed(list, menu, &scroll, cx);
        }
        self.prepare(0..len, &mut menu, window, cx);
        let start = menu.start();
        let mut list = ListBox::new(list, menu.name.clone(), start);
        if menu.multi.is_some() {
            list = list.menu();
        }
        let mut children = 0;
        for (at, option) in self.options.labels().iter().enumerate() {
            let decorations = self.before(at, menu.footer, cx);
            children += decorations.len();
            list = list.children(decorations);
            if Some(at) == start && self.first {
                scroll.scroll_to_top_of_item(children);
            }
            children += 1;
            let branch = self.branches.iter().find(|branch| branch.at == at);
            let spot = branch.map(|_| seen(&("option", at).into(), window, cx));
            list = list.rows([menu.row(at, option.clone(), branch.zip(spot.as_ref()), self.meta(at), cx)]);
        }
        scrolled(list.in_pop(self.enter).anchor(self.anchor), &scroll)
    }

    fn windowed(mut self, list: Stateful<Div>, mut menu: Opened, scroll: &ScrollHandle, cx: &App) -> Div {
        // A multiselect's rows are checkboxes of a menu: none of them is the one selected.
        let multi = menu.multi.is_some();
        let list = list.role(if multi { Role::Menu } else { Role::ListBox }).aria_label(menu.name.clone());
        let len = self.options.labels().len();
        let footer = menu.footer;
        let (chosen, rest) = (menu.chosen, menu.start().unwrap_or(0));
        let rule_height = crate::widgets::surface::rule_height(cx);
        let heads: Vec<_> = self.heads.iter().map(|head| head.at).collect();
        let offset = move |at| {
            let count = heads.partition_point(|&i| i < at);
            let rules = count - heads[..count].partition_point(|&i| i == 0) + usize::from(footer > 0 && footer < at);
            MENU_ROW * at as f32 + HEAD * count as f32 + rule_height * rules as f32
        };
        if self.first {
            scroll.set_offset(point(px(0.), -offset(rest)));
        }
        let id = gpui_kit::ElementId::from(("options", menu.held.read(cx).revision));
        let rows = viewport::run(
            id.clone(),
            len,
            Some(rest),
            offset,
            |i, _| i.into(),
            move |batch, window, cx| {
                self.acts.retain(|(at, _)| batch.binary_search_by_key(at, |(i, _)| *i).is_ok());
                self.prepare(batch.iter().map(|(i, _)| *i), &mut menu, window, cx);
                let handles = Rc::new(roving::stops(id, batch.iter().map(|(_, key)| key.clone()), None, window, cx));
                if self.enter
                    && let Some(slot) = batch.iter().position(|&(i, _)| i == rest)
                {
                    let handle = handles[slot].clone();
                    window.defer(cx, move |window, cx| handle.focus(window, cx));
                }
                move |slot: usize, at: usize, _: &mut Window, cx: &mut App| {
                    let option = self.options.labels()[at].clone();
                    let row = menu.row(at, option, None, self.meta(at), cx);
                    let row = windowed_row(row, handles.clone(), slot, (!multi).then_some(chosen == Some(at)));
                    div()
                        .flex()
                        .flex_col()
                        .children(self.before(at, footer, cx))
                        .child(anchor_if(self.anchor.map(|anchor| anchor.item(at)), row))
                }
            },
        );
        scrolled(list.child(rows), scroll)
    }
}

#[cfg(test)]
mod tests;
