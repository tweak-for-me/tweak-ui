use std::{mem, rc::Rc};

use gpui_kit::{
    App, Div, ElementId, Entity, FocusHandle, Pixels, Point, Role as Aria, ScrollHandle, SharedString, Stateful, Window,
    base::{Align, ElementExt, StyledExt},
    component::input::{MoveDown, MoveUp},
    prelude::*,
};

use super::opened::{Act, Acts, Branch, Item, OnAct, Opened, pop_list, scrolled};
use crate::widgets::{
    Callback, Handler, Side,
    anchor::{Anchor, anchor_if, pressing},
    control::{Dismiss, Focus, FocusNext, FocusPrev, Press, id_of, ring, step},
    forward::element,
    menu::list::{ListBox, menu_head},
    place::{Over, at_point, beside, seen, watch},
    roving,
    surface::rule,
};
use rustc_hash::FxHashMap;

/// What a dropdown asks its owner, who keeps whether it is open.
#[derive(Clone, Copy, Debug)]
pub enum MenuEvent {
    Open(bool),
    /// The owner sets the option and closes the menu.
    Pick(usize),
    /// An item of a branch (`Dropdown::branch`): the branch's option, then the item. The owner closes the menu.
    PickIn(usize, usize),
}

/// A group's head before option `at`, a rule above it unless it comes first.
struct Head {
    at: usize,
    text: SharedString,
    meta: Option<SharedString>,
}

type ListStyle = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// A select on the caller's trigger. Press, Down or Up opens at the current option. A pick or Escape returns focus;
/// Tab moves on. Pressing outside or scrolling the trigger out of sight closes the list.
#[derive(IntoElement)]
pub struct Dropdown {
    root: Stateful<Div>,
    list: Option<ListStyle>,
    name: SharedString,
    options: Vec<SharedString>,
    current: usize,
    open: bool,
    disabled: bool,
    width: Option<Pixels>,
    align: Align,
    at: Option<Point<Pixels>>,
    anchor: Option<Anchor>,
    editable: Option<FocusHandle>,
    branches: Vec<Branch>,
    heads: Vec<Head>,
    icons: Vec<(usize, &'static str)>,
    metas: Vec<(usize, SharedString)>,
    checked: Vec<(usize, bool)>,
    commands: bool,
    footer: usize,
    acts: Vec<(usize, Vec<Act>)>,
    on_act: Option<OnAct>,
    on_event: Handler<MenuEvent>,
    /// The popup it is made in (`Over::enclosing`).
    within: Option<Over>,
}

impl Dropdown {
    pub fn new(
        trigger: impl FnOnce(SharedString) -> Stateful<Div>,
        name: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        current: usize,
        on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let options: Vec<SharedString> = options.into_iter().map(Into::into).collect();
        let name = name.into();
        let root = trigger(options.get(current).cloned().unwrap_or_default()).role(Aria::ComboBox).aria_label(name.clone());
        let on_event = Rc::new(on_event);
        Self {
            root,
            list: None,
            name,
            options,
            current,
            open: false,
            disabled: false,
            width: None,
            align: Align::Start,
            at: None,
            anchor: None,
            editable: None,
            branches: Vec::new(),
            heads: Vec::new(),
            icons: Vec::new(),
            metas: Vec::new(),
            checked: Vec::new(),
            commands: false,
            footer: usize::MAX,
            acts: Vec::new(),
            on_act: None,
            on_event,
            within: Over::enclosing(),
        }
    }

    /// Options from `at` on are commands under a rule (adding, a way elsewhere): captions, picked as any option, never the
    /// current one: the owner keeps its value on a pick of one.
    pub fn footer(mut self, at: usize) -> Self {
        self.footer = at;
        self
    }

    /// Buttons at option `at`'s end, each a glyph and what it does, seen while its row is under the pointer or one of
    /// them has the focus; Tab from the row goes through them. A press sends `on_act`'s answer, never a pick. A branch's
    /// row shows none.
    pub fn actions(mut self, at: usize, actions: impl IntoIterator<Item = (&'static str, SharedString)>) -> Self {
        self.acts.push((at, actions.into_iter().collect()));
        self
    }

    /// Answers an option's action (`actions`): the option, then which of its actions. The owner closes the list, as after
    /// a pick.
    pub fn on_act(mut self, handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_act = Some(Rc::new(handler));
        self
    }

    /// Starts a group at option `at` under `head`, with `meta` at the head's end; heads go in the options' order.
    pub fn group(mut self, at: usize, head: impl Into<SharedString>, meta: Option<SharedString>) -> Self {
        self.heads.push(Head { at, text: head.into(), meta });
        self
    }

    /// A glyph before option `at`, including a branch trigger or footer command.
    pub fn icon(mut self, at: usize, path: &'static str) -> Self {
        self.icons.push((at, path));
        self
    }

    /// Words at the end of option `at`: what it is set to, where it leads.
    pub fn meta(mut self, at: usize, meta: impl Into<SharedString>) -> Self {
        self.metas.push((at, meta.into()));
        self
    }

    /// Option `at`, a command that turns something on or off (not a branch): its check shows, and assistive tech says
    /// it, while `on`; a pick is still `Pick(at)`. The last call for an option wins.
    pub fn checked(mut self, at: usize, on: bool) -> Self {
        self.checked.push((at, on));
        self
    }

    /// A menu of commands, not values to pick: its rows are captions, as buttons are; values are in the field's face, as
    /// a select shows them.
    pub fn commands(mut self) -> Self {
        self.commands = true;
        self
    }

    /// Makes option `at` a branch: hovering it, or Right on it, opens `items` beside it with `current` marked, and Left or
    /// Escape closes them. A pick sends `MenuEvent::PickIn(at, item)`; pressing the option itself picks nothing. Rows are
    /// expected to stay under 65 536.
    pub fn branch(mut self, at: usize, items: impl IntoIterator<Item = impl Into<SharedString>>, current: Option<usize>) -> Self {
        let items = items.into_iter().map(|label| Item { label: label.into(), on: None, meta: None }).collect();
        self.branches.push(Branch { at, items, current });
        self
    }

    /// `branch` with words at an item's end, as `meta` gives an option.
    pub fn branch_metas(
        mut self,
        at: usize,
        items: impl IntoIterator<Item = (SharedString, Option<SharedString>)>,
        current: Option<usize>,
    ) -> Self {
        let items = items.into_iter().map(|(label, meta)| Item { label, on: None, meta }).collect();
        self.branches.push(Branch { at, items, current });
        self
    }

    /// `branch` of switches: each item shows its check while on, and its meta (a count) at its end. A pick is still
    /// `PickIn(at, item)` and leaves the focus on the item: the owner may keep the list open for the next one.
    pub fn branch_checked(mut self, at: usize, items: impl IntoIterator<Item = (SharedString, bool, Option<SharedString>)>) -> Self {
        let items = items.into_iter().map(|(label, on, meta)| Item { label, on: Some(on), meta }).collect();
        self.branches.push(Branch { at, items, current: None });
        self
    }

    /// Shows the list; its owner keeps whether it is shown.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The list's least width, in place of the trigger's.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Which edge of the trigger the list lines up with: its start (the default) or its end, for a list wider than it.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Opens the list at `point` (a right press's) as a context menu does, in place of beside the trigger; the trigger
    /// still owns it and gets the focus back.
    pub fn at(mut self, point: Option<Point<Pixels>>) -> Self {
        self.at = point;
        self
    }

    /// Shows its value but takes no input; no tab stop. Dimmed, as any unavailable control is.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A trigger that holds a text field, which has the focus `field`: the trigger is no button and no tab stop, a press
    /// on it does not open the list (the caller's own button in it sends `MenuEvent::Open`), Down and Up in the field open
    /// it, and the focus goes back to the field. When the list opens while `field` already has the focus (for instance, as
    /// the user types), the focus stays in `field` until Down or Up moves into the list.
    pub fn editable(mut self, field: &FocusHandle) -> Self {
        self.editable = Some(field.clone());
        self
    }

    /// The open list's own style, laid over the kit's (a least width of the trigger's, at most 300 px tall, scrolling).
    pub fn list_style(mut self, style: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.list = Some(Box::new(style));
        self
    }

    /// A tour's target: the trigger as `anchor`, an option as `anchor.item(at)`.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = Some(anchor);
        self
    }
}

element!(Dropdown, root, stateful);

/// Kept under the trigger's id: its focus, whether the list was open last frame, whether Down/Up asked to enter the
/// list, its scroll handle and how many rows it had, the branch open beside its row, whether the keys opened it (its first
/// row then takes the focus) and its scroll; the options' actions' focus, and the row Tab left for them.
pub(super) struct Held {
    trigger: FocusHandle,
    open: bool,
    /// Where it opened (`Dropdown::at`): another point while open is another right press, which opens it anew.
    at: Option<Point<Pixels>>,
    pub(super) enter: bool,
    scroll: ScrollHandle,
    over: Over,
    rows: usize,
    branch: Option<usize>,
    branch_enter: bool,
    branch_scroll: ScrollHandle,
    /// By option and action: a change in another option's actions moves no focus.
    acts: FxHashMap<(usize, usize), FocusHandle>,
    pub(super) act_from: Option<FocusHandle>,
    /// What had the focus at a switch's pick (`branch_checked`), which kept it there.
    pub(super) switched: Option<FocusHandle>,
}

/// Opens `at`'s list beside its row; `keys` when the keyboard did, for its first row to take the focus.
pub(super) fn open_branch(held: &Entity<Held>, at: usize, keys: bool, window: &mut Window, cx: &mut App) {
    let changed = held.update(cx, |held, _| {
        held.branch_enter |= keys;
        if held.branch == Some(at) {
            return keys;
        }
        held.branch = Some(at);
        held.branch_scroll.set_offset(Point::default());
        true
    });
    if changed {
        window.refresh();
    }
}

pub(super) fn close_branch(held: &Entity<Held>, window: &mut Window, cx: &mut App) {
    if held.update(cx, |held, _| held.branch.take().is_some()) {
        window.refresh();
    }
}

impl RenderOnce for Dropdown {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (anchor, style) = (self.anchor, mem::take(self.root.style()));
        anchor_if(anchor, self.face(window, cx).refine_style(&style))
    }
}

impl Dropdown {
    fn face(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let Self { root, name, options, current, open, disabled, width, align, at, anchor, editable, on_event, .. } = self;
        let Self { list: list_style, branches, heads, icons, metas, checked, commands, footer, acts, on_act, within, .. } = self;
        let value = options.get(current).filter(|_| current < footer).cloned().unwrap_or_default();
        let mut trigger = ring(root, false, cx).aria_value(value);
        if disabled {
            // A tab stop or a press's focus the caller gave the trigger would still reach it.
            return trigger.tab_stop(false).unavailable().on_any_mouse_down(|_, window, _| window.prevent_default());
        }
        let id = id_of(&mut trigger);
        let held = window.use_keyed_state(id.clone(), cx, |_, cx| Held {
            trigger: cx.focus_handle().tab_stop(true),
            open: false,
            at: None,
            enter: false,
            scroll: ScrollHandle::new(),
            over: Over::default(),
            rows: 0,
            branch: None,
            branch_enter: false,
            branch_scroll: ScrollHandle::new(),
            acts: FxHashMap::default(),
            act_from: None,
            switched: None,
        });
        let caller = Focus::of(&mut trigger);
        let drawn = seen(&id, window, cx);
        let target = drawn.read(cx).bounds().filter(|_| open);
        let (own, was_open, enter, scroll, switched) = held.update(cx, |held, _| {
            let moved = mem::replace(&mut held.at, at) != at && held.open;
            let was = held.open && !moved;
            let enter = if target.is_some() { mem::take(&mut held.enter) } else { false };
            let switched = if open { None } else { held.switched.take() };
            if !open || moved {
                (held.enter, held.branch, held.branch_enter) = (false, None, false);
            }
            held.open = target.is_some();
            (held.trigger.clone(), was, enter, held.scroll.clone(), switched)
        });
        let toggle = on_event.clone();
        let trigger = trigger.relative().aria_expanded(open);
        // Its tab stop is its handle's, or the field's.
        let (trigger, focus) = match editable.clone() {
            Some(field) => (trigger, field),
            None => {
                let own = caller.or(own, true);
                (trigger.track_focus(&own).on_activate(move |_, window, cx| toggle(MenuEvent::Open(!open), window, cx)), own)
            }
        };
        // A switch kept the focus; with the list gone, it goes back, as after any pick.
        if switched.is_some_and(|row| row.is_focused(window)) {
            let focus = focus.clone();
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
        let Some(target) = target else {
            let open_now = move |window: &mut Window, cx: &mut App| {
                held.update(cx, |held, _| held.enter = true);
                pressing(window, cx, |window, cx| on_event(MenuEvent::Open(true), window, cx));
                cx.stop_propagation();
            };
            let trigger = trigger.on_prepaint(watch(&drawn, None));
            // A field's own Up and Down are its caret's: they are taken ahead of it.
            return match editable {
                Some(_) => on_up_down(trigger, open_now),
                None => trigger.on_key_down(move |event, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "down" | "up") {
                        open_now(window, cx);
                    }
                }),
            };
        };
        let hide: Callback = {
            let on_event = on_event.clone();
            Rc::new(move |window, cx| on_event(MenuEvent::Open(false), window, cx))
        };
        // The list's bounds of the last frame: a press on an option is not outside, so its click can land.
        let over = held.read(cx).over.clone();
        over.opened_from(within);
        let trigger = over.outside(trigger, hide.clone());
        // An option out of range or a footer's is none: the list opens on its first.
        let chosen = (current < options.len().min(footer)).then_some(current);
        // Opens on its current option; other rows (typing narrows them) start it over, a stale offset would hide the matches.
        let len = options.len();
        let narrowed = held.update(cx, |held, _| mem::replace(&mut held.rows, len) != len);
        if !was_open || narrowed {
            scroll.set_offset(Point::default());
        }
        let (branch, enter_branch, branch_scroll) =
            held.update(cx, |held, _| (held.branch, mem::take(&mut held.branch_enter), held.branch_scroll.clone()));
        if branch.is_none() {
            over.clear_beside();
        }
        // Where each branch's row was drawn, for its list to go beside it; made ahead, as the rows only read.
        let spots: Vec<_> = branches.iter().map(|branch| seen(&ElementId::from(("option", branch.at)), window, cx)).collect();
        // One focus per action, kept across frames: Tab moves into them.
        let keys = acts.iter().flat_map(|(at, acts)| (0..acts.len()).map(move |n| (*at, n)));
        let mut handles = held.update(cx, |held, cx| roving::kept(&mut held.acts, keys, cx)).into_iter();
        let acts: Vec<(usize, Vec<_>)> =
            acts.into_iter().map(|(at, acts)| (at, acts.into_iter().zip(handles.by_ref()).collect())).collect();
        // Tabbing through one of an option's actions shows all of them.
        let lit = acts.iter().find(|(_, acts)| acts.iter().any(|(_, handle)| handle.is_focused(window))).map(|(at, _)| *at);
        let menu = Opened {
            name: name.clone(),
            commands,
            icons,
            chosen,
            checked,
            branched: !branches.is_empty(),
            focus: focus.clone(),
            held: held.clone(),
            on_event,
            over: over.clone(),
            branch,
            enter_branch,
            branch_scroll,
            footer,
            acts: Acts { of: acts, lit, on_act },
        };
        let list = pop_list("menu", width.unwrap_or(target.size.width), &scroll, cx);
        let list = match list_style {
            Some(style) => style(list),
            None => list,
        };
        // The arrows move the focus off a branch's row: its list is no longer the one beside the focus.
        let closing = held.clone();
        let list = list.when(menu.branched, move |list| {
            list.on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "up" | "down" | "home" | "end") {
                    close_branch(&closing, window, cx);
                }
            })
        });
        let mut list = ListBox::new(list, name, chosen);
        // The list's children, heads and rules too: where the current option lies for the scroll.
        let mut children = 0;
        for (at, option) in options.into_iter().enumerate() {
            for head in heads.iter().filter(|head| head.at == at) {
                list = list.when(at > 0, |list| list.child(rule(cx))).child(menu_head(head.text.clone(), head.meta.clone(), cx));
                children += if at > 0 { 2 } else { 1 };
            }
            if at == footer && at > 0 {
                list = list.child(rule(cx));
                children += 1;
            }
            if Some(at) == chosen && !was_open {
                scroll.scroll_to_top_of_item(children);
            }
            children += 1;
            let meta = metas.iter().find(|(of, _)| *of == at).map(|(_, meta)| meta.clone());
            let branch = branches.iter().zip(&spots).find(|(branch, _)| branch.at == at);
            list = list.rows([menu.row(at, option, branch, meta, cx)]);
        }
        let field_focused = editable.as_ref().is_some_and(|field| field.is_focused(window));
        let enter_pop = enter || (!was_open && !field_focused);
        let list = scrolled(list.in_pop(enter_pop).anchor(anchor), &scroll);
        // The focus back on the trigger, then `then` from there.
        let close = |then: fn(&mut Window, &mut App)| {
            let (focus, hide) = (focus.clone(), hide.clone());
            move |window: &mut Window, cx: &mut App| {
                focus.focus(window, cx);
                hide(window, cx);
                then(window, cx);
            }
        };
        let (dismiss, next, prev) = (
            close(|_, _| {}),
            close(|window, cx| step(window, cx, Window::focus_next)),
            close(|window, cx| step(window, cx, Window::focus_prev)),
        );
        // A field that has the focus keeps it as the list opens: its Up and Down move it into the list.
        let trigger = trigger.when(field_focused, |trigger| {
            on_up_down(trigger, move |window, cx| {
                held.update(cx, |held, _| held.enter = true);
                window.refresh();
                cx.stop_propagation();
            })
        });
        let list = over.mark(list);
        let list = match at {
            Some(point) => at_point(point, list),
            None => beside(target, Side::Bottom, align, crate::tokens(cx).u(2.), list),
        };
        // On the trigger, not the list: a right press focuses the trigger and leaves the list open.
        trigger
            .on_action(move |_: &Dismiss, window, cx| dismiss(window, cx))
            .on_action(move |_: &FocusNext, window, cx| next(window, cx))
            .on_action(move |_: &FocusPrev, window, cx| prev(window, cx))
            .on_prepaint(watch(&drawn, Some(hide)))
            .child(list)
    }
}

/// `run` on a field's Up and Down, ahead of its caret.
fn on_up_down(trigger: Stateful<Div>, run: impl Fn(&mut Window, &mut App) + Clone + 'static) -> Stateful<Div> {
    let up = run.clone();
    trigger.capture_action(move |_: &MoveUp, window, cx| up(window, cx)).capture_action(move |_: &MoveDown, window, cx| run(window, cx))
}
