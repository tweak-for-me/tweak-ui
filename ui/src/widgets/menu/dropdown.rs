mod multi;
mod options;

pub use multi::MultiSelection;
use options::{Details, Options};
use std::{
    mem,
    rc::{Rc, Weak},
};

use gpui_kit::{
    App, Div, FocusHandle, Pixels, Role as Aria, ScrollHandle, SharedString, Stateful, Window,
    base::{Align, ElementExt, StyledExt},
    component::input::{MoveDown, MoveUp},
    prelude::*,
    px,
};

use super::{
    opened::{Act, Acts, OnAct, Opened},
    pop::{closes_by_keys, pop_list},
};
use crate::widgets::{
    Callback, Handler, Side,
    anchor::{Anchor, anchor_if, pressing},
    control::{Focus, Press, id_of, ring},
    forward::element,
    place::{Over, beside, seen, watch},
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

/// The most an open list shows before it scrolls.
const LIST: Pixels = px(300.);

type ListStyle = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// A select on the caller's trigger. Press, Down or Up opens at the current option. A pick or Escape returns focus;
/// Tab moves on. Pressing outside or scrolling the trigger out of sight closes the list.
#[derive(IntoElement)]
pub struct Dropdown {
    root: Stateful<Div>,
    list: Option<ListStyle>,
    name: SharedString,
    options: Options,
    details: Option<Details>,
    current: Option<usize>,
    open: bool,
    disabled: bool,
    width: Option<Pixels>,
    align: Align,
    anchor: Option<Anchor>,
    editable: Option<FocusHandle>,
    heads: Vec<Head>,
    icons: Vec<(usize, &'static str)>,
    metas: Vec<(usize, SharedString)>,
    multi: Option<MultiSelection>,
    footer: usize,
    acts: Vec<(usize, Vec<Act>)>,
    on_act: Option<OnAct>,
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
            options,
            details: None,
            current,
            open: false,
            disabled: false,
            width: None,
            align: Align::Start,
            anchor: None,
            editable: None,
            heads: Vec::new(),
            icons: Vec::new(),
            metas: Vec::new(),
            multi: None,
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
    /// them has the focus; Tab from the row goes through them. A press sends `on_act`'s answer, never a pick.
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

    /// A glyph before option `at`, a footer command too.
    pub fn icon(mut self, at: usize, path: &'static str) -> Self {
        self.icons.push((at, path));
        self
    }

    /// Words at the end of option `at`: what it is set to, where it leads.
    pub fn meta(mut self, at: usize, meta: impl Into<SharedString>) -> Self {
        self.metas.push((at, meta.into()));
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
    rows: usize,
    snapshot: Option<Weak<[SharedString]>>,
    revision: usize,
    /// By option and action: a change in another option's actions moves no focus.
    acts: FxHashMap<(usize, usize), FocusHandle>,
    pub(super) act_from: Option<FocusHandle>,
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
        let Self { root, name, options, current, open, disabled, width, align, anchor, editable, on_event, .. } = self;
        let Self { list: list_style, heads, icons, metas, footer, acts, on_act, within, details, multi, .. } = self;
        // An option out of range or a footer's is none: the list opens on its first.
        let chosen = current.filter(|&at| at < options.labels().len().min(footer));
        let root = match &multi {
            Some(picks) => root.role(Aria::Button).aria_description(picks.value().clone()),
            None => root.aria_value(chosen.map(|at| options.labels()[at].clone()).unwrap_or_default()),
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
            rows: 0,
            snapshot: None,
            revision: 0,
            acts: FxHashMap::default(),
            act_from: None,
            switched: None,
        });
        let caller = Focus::of(&mut trigger);
        let drawn = seen(&id, window, cx);
        let target = drawn.read(cx).bounds().filter(|_| open);
        let (own, was_open, enter, scroll, switched) = held.update(cx, |held, _| {
            let was = held.open;
            let enter = if target.is_some() { mem::take(&mut held.enter) } else { false };
            let switched = if open { None } else { held.switched.take() };
            if !open {
                (held.enter, held.snapshot) = (false, None);
            }
            held.open = target.is_some();
            (held.trigger.clone(), was, enter, held.scroll.clone(), switched)
        });
        let toggle = on_event.clone();
        let trigger =
            trigger.relative().aria_expanded(open).when(multi.is_some(), |trigger| multi::actions(trigger, open, on_event.clone()));
        // Its tab stop is its handle's, or the field's.
        let (trigger, focus) = match editable.clone() {
            Some(field) => (trigger, field),
            None => {
                let own = caller.or(own, true);
                (trigger.track_focus(&own).on_activate(move |_, window, cx| toggle(MenuEvent::Open(!open), window, cx)), own)
            }
        };
        // A multiselect's row kept the focus; with the list gone, it goes back, as after any pick.
        if switched.is_some_and(|row| row.is_focused(window))
            || (multi.is_some() && was_open && !open && focus.contains_focused(window, cx))
        {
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
        let first = held.update(cx, |held, _| options.start(held, was_open));
        let menu = Opened {
            name: name.clone(),
            icons,
            chosen,
            multi,
            focus: focus.clone(),
            held: held.clone(),
            on_event,
            footer,
            acts: Acts { of: Vec::new(), lit: None, on_act },
        };
        let fixed = options.fixed();
        let min_w = width.or(fixed).unwrap_or(target.size.width);
        let list = pop_list("menu", min_w, LIST, &scroll, cx).when_some(fixed, |list, w| list.w(w));
        let list = match list_style {
            Some(style) => style(list),
            None => list,
        };
        let field_focused = editable.as_ref().is_some_and(|field| field.is_focused(window));
        let enter = enter || (first && !field_focused);
        let content = options::Content { options, heads, metas, acts, details, anchor, enter, first };
        let list = content.draw(list, menu, window, cx);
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
        let list = beside(target, Side::Bottom, align, crate::tokens(cx).u(2.), over.mark(list));
        // On the trigger, not the list: a right press focuses the trigger and leaves the list open.
        closes_by_keys(trigger, true, close).on_prepaint(watch(&drawn, Some(hide))).child(list)
    }
}

/// `run` on a field's Up and Down, ahead of its caret.
fn on_up_down(trigger: Stateful<Div>, run: impl Fn(&mut Window, &mut App) + Clone + 'static) -> Stateful<Div> {
    let up = run.clone();
    trigger.capture_action(move |_: &MoveUp, window, cx| up(window, cx)).capture_action(move |_: &MoveDown, window, cx| run(window, cx))
}
