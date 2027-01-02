//! A command of a menu, and its row.

use std::rc::Rc;

use gpui_kit::{
    App, Context, Div, ElementId, Hsla, ImageSource, Role as Aria, SharedString, Stateful, WeakEntity, Window, div, prelude::*,
};

use super::{
    acts::{Act, room, under},
    list::{CHECK, check, menu_head, menu_icon, menu_item, menu_meta},
};
use crate::{
    tokens,
    widgets::{Callback, Size, button::caption, control::control, picture, surface},
};

/// A command of a `Menu` or a `ContextMenu`, with what it does (`on_pick`).
pub struct Item {
    pub(super) label: SharedString,
    icon: Option<&'static str>,
    picture: Option<(SharedString, Option<ImageSource>)>,
    tint: Option<Hsla>,
    meta: Option<SharedString>,
    mark: Option<Mark>,
    danger: bool,
    pub(super) stays: bool,
    pub(super) disabled: bool,
    group: Option<Group>,
    pub(super) branch: Vec<Item>,
    pub(super) pick: Option<Callback>,
    pub(super) acts: Vec<(Act, Callback)>,
}

impl FluentBuilder for Item {}

#[derive(Clone, Copy)]
enum Mark {
    /// Turns something on or off.
    Check(bool),
    /// One of a few, the one in effect or another.
    Radio(bool),
}

/// What comes before an item that is not the first.
enum Group {
    Rule,
    Head(SharedString),
}

impl Item {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            picture: None,
            tint: None,
            meta: None,
            mark: None,
            danger: false,
            stays: false,
            disabled: false,
            group: None,
            branch: Vec::new(),
            pick: None,
            acts: Vec::new(),
        }
    }

    /// What it does. The menu closes first, the focus back where it was; a `checked` item of a branch, and one that `stays`,
    /// leaves both for the next pick.
    pub fn on_pick(mut self, pick: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.pick = Some(Rc::new(pick));
        self
    }

    /// `on_pick` on `view`, while it is there.
    pub fn on_pick_in<V: 'static>(self, view: &WeakEntity<V>, pick: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static) -> Self {
        let view = view.clone();
        self.on_pick(move |window, cx| {
            view.update(cx, |view, cx| pick(view, window, cx)).ok();
        })
    }

    /// A button at its end, a glyph and what it does, seen while its row is under the pointer or the button has the focus;
    /// Tab from the row goes through them. The menu closes first, as at a pick. One with a branch has none.
    pub fn act(mut self, glyph: &'static str, name: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.acts.push(((glyph, name.into()), Rc::new(act)));
        self
    }

    /// Turns something on or off: a check at its end while `on`, read as a checkbox.
    pub fn checked(mut self, on: bool) -> Self {
        self.mark = Some(Mark::Check(on));
        self
    }

    /// One of a few to choose from, checked while it is the one in effect and read as a radio button; its list opens on it.
    pub fn current(mut self, current: bool) -> Self {
        self.mark = Some(Mark::Radio(current));
        self
    }

    pub fn icon(mut self, path: &'static str) -> Self {
        self.icon = Some(path);
        self
    }

    /// The framed `picture` of who adds it, in place of an icon: `name` is what it is a picture of.
    pub fn picture(mut self, name: impl Into<SharedString>, art: Option<ImageSource>) -> Self {
        self.picture = Some((name.into(), art));
        self
    }

    /// Its icon in `color`: what it stands for is told by its color elsewhere too.
    pub fn tint(mut self, color: impl Into<Hsla>) -> Self {
        self.tint = Some(color.into());
        self
    }

    /// The menu stays open after its pick, for the next one: a list of checks that is a menu of its own.
    pub fn stays(mut self) -> Self {
        self.stays = true;
        self
    }

    /// Words at its end: what it is set to, where it leads.
    pub fn meta(mut self, words: impl Into<SharedString>) -> Self {
        self.meta = Some(words.into());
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

    /// A rule above it unless it comes first, to set a group apart.
    pub fn rule(mut self) -> Self {
        self.group = Some(Group::Rule);
        self
    }

    /// `rule`, and the group's `head` under it; the first item has the head alone.
    pub fn group(mut self, head: impl Into<SharedString>) -> Self {
        self.group = Some(Group::Head(head.into()));
        self
    }

    /// Opens `items` beside it, under the pointer or by Right, in place of doing something; they have no branches.
    pub fn branch(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.branch = items.into_iter().collect();
        self
    }

    /// It has items to open beside it.
    pub(super) fn opens(&self) -> bool {
        !self.branch.is_empty() && !self.disabled
    }

    pub(super) fn is_current(&self) -> bool {
        matches!(self.mark, Some(Mark::Radio(true)))
    }

    pub(super) fn is_checkbox(&self) -> bool {
        matches!(self.mark, Some(Mark::Check(_)))
    }

    /// What goes above it.
    pub(super) fn before(&self, first: bool, cx: &App) -> Vec<Div> {
        let Some(group) = &self.group else { return Vec::new() };
        let rule = (!first).then(|| surface::rule(cx));
        let head = match group {
            Group::Rule => None,
            Group::Head(head) => Some(menu_head(head.clone(), None, cx)),
        };
        rule.into_iter().chain(head).collect()
    }

    /// Its row, not yet answering a press; `lit`: one of its actions has the focus.
    pub(super) fn row(&self, id: impl Into<ElementId>, lit: bool, cx: &App) -> Stateful<Div> {
        let tone = tokens(cx).color.danger;
        let acts = (!self.acts.is_empty()).then_some(lit);
        let (role, on) = match self.mark {
            None => (Aria::MenuItem, None),
            Some(Mark::Check(on)) => (Aria::MenuItemCheckBox, Some(on)),
            Some(Mark::Radio(on)) => (Aria::MenuItemRadio, Some(on)),
        };
        let meta = self.meta.clone().map(|meta| under(menu_meta(meta, cx), acts));
        // Off, the check's place is kept: the metas of a list of marks line up.
        let mark = on.map(|on| under(div().w(tokens(cx).px(CHECK)).flex_none().when(on, |place| place.child(check(cx))), acts));
        let end = meta.into_iter().chain(mark);
        control(menu_item(id, on == Some(true), cx), role, self.label.clone(), cx)
            .when_some(on, |row, on| row.aria_toggled(on.into()))
            .when(self.danger, |row| row.text_color(tone.ink).no_hover().hover(move |style| style.bg(tone.soft)))
            .when_some(self.icon, |row, path| row.child(menu_icon(path, self.tint.or(self.danger.then_some(tone.ink)), cx)))
            .when_some(self.picture.clone(), |row, (name, art)| row.child(picture(name, art).size(16.).decoration()))
            .child(caption("label", self.label.clone(), Size::Md, cx).min_w_0().flex_1())
            .map(|row| match self.acts.len() {
                0 => row.children(end),
                // The list is as wide as its items: this one's name ends where its actions show.
                count => row.child(
                    div().flex().flex_none().items_center().justify_end().gap(tokens(cx).u(2.5)).min_w(room(count, cx)).children(end),
                ),
            })
    }
}
