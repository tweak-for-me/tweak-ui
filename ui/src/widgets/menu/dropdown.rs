mod multi;
mod options;
mod search;

pub use multi::MultiSelection;
use options::{Details, Options};
use std::{mem, rc::Rc};

use gpui_kit::{
    AnyElement, App, Div, FocusHandle, Pixels, Role as Aria, ScrollHandle, SharedString, Stateful, Window,
    base::{Align, ElementExt, StyledExt},
    component::input::{MoveDown, MoveUp},
    prelude::*,
};

use super::{
    acts::{Act, Left},
    opened::{Acts, OnAct, Opened},
    pop::{LIST, closes_by_keys, pop_list},
};
use crate::{
    tokens,
    widgets::{
        Callback, Handler, Side,
        anchor::{Anchor, anchor_if, pressing},
        control::{Focus, Press, id_of, ring},
        entrance::Entrance,
        forward::element,
        place::{Over, seen, watch},
    },
};
use rustc_hash::FxHashMap;

/// What a dropdown asks its owner, who keeps whether it is open.
#[derive(Clone, Copy, Debug)]
pub enum MenuEvent {
    Open(bool),
    /// The owner sets the option and closes the menu; a multiselect's (`windowed_multi`) toggles it and keeps the menu open.
    Pick(usize),
}

/// A group's head before option `at`, a rule above it unless it comes first.
struct Head {
    at: usize,
    text: SharedString,
    meta: Option<SharedString>,
}

type Lead = Box<dyn Fn(usize, &App) -> AnyElement>;

/// What the list shows, kept until it is gone: an owner may give its options only while it is open.
pub(super) struct Shown {
    search: Option<search::Search>,
    pub(super) lead: Option<Lead>,
    options: Options,
    current: Option<usize>,
    heads: Vec<Head>,
    pub(super) icons: Vec<(usize, &'static str)>,
    pub(super) metas: Vec<(usize, SharedString)>,
    details: Option<Details>,
    pub(super) multi: Option<MultiSelection>,
    pub(super) footer: usize,
    acts: Vec<(usize, Vec<Act>)>,
    pub(super) on_act: Option<OnAct>,
}

impl Shown {
    pub(super) fn label(&self, at: usize) -> SharedString {
        self.options.labels()[at].clone()
    }

    /// The current option; one out of range or a footer's is none.
    pub(super) fn chosen(&self) -> Option<usize> {
        self.current.filter(|&at| at < self.options.labels().len().min(self.footer))
    }

    /// Where the list opens: the current option, or a multiselect's first pick, or its first.
    fn start(&self) -> Option<usize> {
        self.chosen().or_else(|| self.multi.as_ref().and_then(MultiSelection::first))
    }
}

type ListStyle = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// Press opens at the current option. Up and Down also open it except from afar, where they move between controls.
/// A pick or Escape returns focus; Tab moves on. Pressing outside or scrolling the trigger out of sight closes the list.
#[derive(IntoElement)]
pub struct Dropdown {
    root: Stateful<Div>,
    list: Option<ListStyle>,
    name: SharedString,
    shown: Shown,
    open: bool,
    disabled: bool,
    width: Option<Pixels>,
    align: Align,
    anchor: Option<Anchor>,
    editable: Option<FocusHandle>,
    on_event: Handler<MenuEvent>,
    /// The popup it is made in (`Over::enclosing`).
    within: Option<Over>,
}

impl Dropdown {
    /// `current` is the option in effect, none where the options are not one of a few.
    pub fn new(
        trigger: impl FnOnce(SharedString) -> Stateful<Div>,
        name: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        current: impl Into<Option<usize>>,
        on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let options = Options::All(options.into_iter().map(Into::into).collect());
        Self::make(trigger, name.into(), options, current.into(), on_event)
    }

    fn make(
        trigger: impl FnOnce(SharedString) -> Stateful<Div>,
        name: SharedString,
        options: Options,
        current: Option<usize>,
        on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let label = current.and_then(|at| options.labels().get(at)).cloned().unwrap_or_default();
        let root = trigger(label).role(Aria::ComboBox).aria_label(name.clone());
        let on_event = Rc::new(on_event);
        Self {
            root,
            list: None,
            name,
            shown: Shown {
                search: None,
                lead: None,
                options,
                current,
                heads: Vec::new(),
                icons: Vec::new(),
                metas: Vec::new(),
                details: None,
                multi: None,
                footer: usize::MAX,
                acts: Vec::new(),
                on_act: None,
            },
            open: false,
            disabled: false,
            width: None,
            align: Align::Start,
            anchor: None,
            editable: None,
            on_event,
            within: Over::enclosing(),
        }
    }

    /// Options from `at` on are commands under a rule (adding, a way elsewhere): captions, picked as any option, never the
    /// current one: the owner keeps its value on a pick of one.
    pub fn footer(mut self, at: usize) -> Self {
        self.shown.footer = at;
        self
    }

    /// Buttons at option `at`'s end, each a glyph and what it does, seen while its row is under the pointer or one of
    /// them has the focus; Tab from the row goes through them. A press sends `on_act`'s answer, never a pick.
    pub fn actions(mut self, at: usize, actions: impl IntoIterator<Item = (&'static str, SharedString)>) -> Self {
        self.shown.acts.push((at, actions.into_iter().collect()));
        self
    }

    /// Answers an option's action (`actions`): the option, then which of its actions. The owner closes the list, as after
    /// a pick.
    pub fn on_act(mut self, handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static) -> Self {
        self.shown.on_act = Some(Rc::new(handler));
        self
    }

    /// Starts a group at option `at` under `head`, with `meta` at the head's end; heads go in the options' order.
    pub fn group(mut self, at: usize, head: impl Into<SharedString>, meta: Option<SharedString>) -> Self {
        self.shown.heads.push(Head { at, text: head.into(), meta });
        self
    }

    /// A picture or glyph made only for a mounted option, by original index.
    pub fn option_lead<E: IntoElement>(mut self, lead: impl Fn(usize, &App) -> E + 'static) -> Self {
        self.shown.lead = Some(Box::new(move |at, cx| lead(at, cx).into_any_element()));
        self
    }

    /// A glyph before option `at`, a footer command too.
    pub fn icon(mut self, at: usize, path: &'static str) -> Self {
        self.shown.icons.push((at, path));
        self
    }

    /// Words at the end of option `at`: what it is set to, where it leads.
    pub fn meta(mut self, at: usize, meta: impl Into<SharedString>) -> Self {
        self.shown.metas.push((at, meta.into()));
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
/// list, its scroll handle and how many rows it had; the options' actions' focus, and the row Tab left for them.
pub(super) struct Held {
    trigger: FocusHandle,
    open: bool,
    enter: bool,
    scroll: ScrollHandle,
    over: Over,
    shown: Option<Rc<Shown>>,
    query: Option<search::Query>,
    /// What `Shown::details` said of the options drawn last.
    pub(super) details: Vec<(usize, SharedString)>,
    revision: usize,
    /// By option and action: a change in another option's actions moves no focus.
    acts: FxHashMap<(usize, usize), FocusHandle>,
    pub(super) left: Left,
    /// What had the focus at a multiselect's pick, which kept it there.
    pub(super) switched: Option<FocusHandle>,
}

impl RenderOnce for Dropdown {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (anchor, style) = (self.anchor, mem::take(self.root.style()));
        anchor_if(anchor, self.face(window, cx).refine_style(&style))
    }
}

impl Dropdown {
    fn face(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let Self { root, list: list_style, name, shown, open, disabled, width, align, anchor, editable, on_event, within } = self;
        let multi = shown.multi.is_some();
        let root = match &shown.multi {
            Some(picks) => root.role(Aria::Button).aria_description(picks.value().clone()),
            None => root.aria_value(shown.chosen().map(|at| shown.label(at)).unwrap_or_default()),
        };
        let mut trigger = ring(root, false, cx);
        if disabled {
            // A tab stop or a press's focus the caller gave the trigger would still reach it.
            return trigger.tab_stop(false).unavailable().on_any_mouse_down(|_, window, _| window.prevent_default());
        }
        let id = id_of(&mut trigger);
        let held = window.use_keyed_state(id.clone(), cx, |_, cx| Held {
            trigger: cx.focus_handle().tab_stop(true),
            open: false,
            enter: false,
            scroll: ScrollHandle::new(),
            over: Over::default(),
            shown: None,
            query: None,
            details: Vec::new(),
            revision: 0,
            acts: FxHashMap::default(),
            left: cx.new(|_| None),
            switched: None,
        });
        let caller = Focus::of(&mut trigger);
        let drawn = seen(&id, window, cx);
        let entrance = Entrance::of(id, open, window, cx);
        let open = entrance.open();
        let target = drawn.read(cx).bounds();
        let (own, was_open, first, enter, switched) = held.update(cx, |held, cx| {
            let was = mem::replace(&mut held.open, open && target.is_some());
            let first = held.open && shown.starts(held, was);
            if first {
                held.details.clear();
                held.query = search::Query::new(&shown, window, cx);
                held.left.update(cx, |left, _| *left = None);
            }
            let enter = held.open && mem::take(&mut held.enter);
            held.enter &= open;
            if held.open {
                held.shown = Some(Rc::new(shown));
            } else if !entrance.shows() {
                held.shown = None;
                held.query = None;
            }
            let switched = if open { None } else { held.switched.take() };
            (held.trigger.clone(), was, first, enter, switched)
        });
        let toggle = on_event.clone();
        let trigger = trigger.relative().aria_expanded(open).when(multi, |trigger| multi::actions(trigger, open, on_event.clone()));
        // Its tab stop is its handle's, or the field's.
        let (trigger, focus) = match editable.clone() {
            Some(field) => (trigger, field),
            None => {
                let own = caller.or(own, true);
                (trigger.track_focus(&own).on_activate(move |_, window, cx| toggle(MenuEvent::Open(!open), window, cx)), own)
            }
        };
        // A multiselect's row kept the focus; with the list gone, it goes back, as after any pick.
        // In a popover that closes too, the popover gives it back.
        let own = !within.as_ref().is_some_and(Over::is_leaving);
        if own && (switched.is_some_and(|row| row.is_focused(window)) || (multi && was_open && !open && focus.contains_focused(window, cx)))
        {
            let focus = focus.clone();
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
        let field_focused = editable.as_ref().is_some_and(|field| field.is_focused(window));
        let list = target.zip(held.read(cx).shown.clone()).map(|(target, shown)| {
            let Held { over, scroll, .. } = held.read(cx);
            let (over, scroll, size) = (over.clone(), scroll.clone(), over.bounds().size);
            over.opened_from(within, entrance.leaving());
            let fixed = shown.options.fixed();
            let far = gpui_kit::zoom() > 1.;
            let space = window.viewport_size().width - crate::widgets::place::MARGIN * 2.;
            let height = tokens(cx).px(LIST).min(crate::widgets::place::room(window));
            let min_w = width.or(fixed).unwrap_or(target.size.width);
            let min_w = if far { min_w.max(tokens(cx).px(300.)).min(space) } else { min_w };
            let menu = Opened {
                name,
                shown,
                focus: focus.clone(),
                held: held.clone(),
                on_event: on_event.clone(),
                acts: Acts { of: Vec::new(), lit: None },
            };
            let list = if menu.shown.search.is_some() {
                let width = min_w.max(tokens(cx).px(268.)).min(space);
                search::draw(menu, width, first, height, cx)
            } else {
                let list = pop_list("menu", min_w, height, &scroll, cx).when_some(fixed, |list, w| list.w(if far { min_w } else { w }));
                let list = match list_style {
                    Some(style) => style(list),
                    None => list,
                };
                let list = list.when(!open, |list| list.min_w(size.width).w(size.width).h(size.height).max_h(size.height));
                let enter = enter || (first && !field_focused);
                options::Content { anchor, enter, first }.draw(list, menu, window, cx)
            };
            if far {
                entrance.centered(target, over.mark(list), window, cx)
            } else {
                entrance.beside(target, Side::Bottom, align, tokens(cx).u(2.), over.mark(list))
            }
        });
        if !held.read(cx).open {
            let open_now = move |window: &mut Window, cx: &mut App| {
                held.update(cx, |held, _| held.enter = true);
                pressing(window, cx, |window, cx| on_event(MenuEvent::Open(true), window, cx));
                cx.stop_propagation();
            };
            let trigger = trigger.on_prepaint(watch(&drawn, None)).children(list);
            // A field's own Up and Down are its caret's: they are taken ahead of it.
            return match editable {
                Some(_) => on_up_down(trigger, open_now),
                None if gpui_kit::zoom() == crate::FAR => trigger,
                None => trigger.on_key_down(move |event, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "down" | "up") {
                        open_now(window, cx);
                    }
                }),
            };
        }
        let hide: Callback = Rc::new(move |window, cx| on_event(MenuEvent::Open(false), window, cx));
        // The list's bounds of the last frame: a press on an option is not outside, so its click can land.
        let trigger = held.read(cx).over.clone().outside(trigger, hide.clone());
        let close: Callback = {
            let hide = hide.clone();
            Rc::new(move |window, cx| {
                focus.focus(window, cx);
                hide(window, cx);
            })
        };
        // A field that has the focus keeps it as the list opens: its Up and Down move it into the list.
        let trigger = trigger.when(field_focused, |trigger| {
            on_up_down(trigger, move |window, cx| {
                held.update(cx, |held, _| held.enter = true);
                window.refresh();
                cx.stop_propagation();
            })
        });
        // On the trigger, not the list: a right press focuses the trigger and leaves the list open.
        closes_by_keys(trigger, true, close).on_prepaint(watch(&drawn, Some(hide))).children(list)
    }
}

/// `run` on a field's Up and Down, ahead of its caret.
fn on_up_down(trigger: Stateful<Div>, run: impl Fn(&mut Window, &mut App) + Clone + 'static) -> Stateful<Div> {
    let up = run.clone();
    trigger.capture_action(move |_: &MoveUp, window, cx| up(window, cx)).capture_action(move |_: &MoveDown, window, cx| run(window, cx))
}
