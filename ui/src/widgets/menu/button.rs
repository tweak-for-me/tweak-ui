use std::rc::Rc;

use gpui_kit::{
    App, Div, Pixels, Role as Aria, SharedString, Stateful, Window,
    base::{Align, ElementExt},
    prelude::*,
};

use super::{
    Item,
    commands::{Commands, Kept, Make},
    pop::closes_by_keys,
};
use crate::{
    scaled, tokens,
    widgets::{
        Side, Tip, WithTip,
        control::{Focus, Press, id_of},
        place::{Over, seen, watch},
        tip,
    },
};

type Trigger = Box<dyn Fn(bool, &App) -> Stateful<Div>>;

/// A button's menu of commands, under it. A press, Down or Up opens it with the first command focused; the arrows, Home
/// and End move the focus, Enter and Space pick, and so does a press. Escape and a pick close it and give the focus back,
/// Tab moves on from the button, and a press outside or scrolling the button out of sight closes it too.
#[derive(IntoElement)]
pub struct Menu {
    name: SharedString,
    trigger: Trigger,
    items: Make,
    width: Pixels,
    align: Align,
    disabled: bool,
    tip: Option<Tip>,
    kept: Option<Kept>,
    /// The popup it is made in (`Over::enclosing`).
    within: Option<Over>,
}

impl Menu {
    /// A menu on the button `trigger` makes, told whether the menu is open: an element with an id, which is the menu's
    /// key, the same either way. It takes the caller's style and handlers there, and `name`, as the menu does. `items` runs
    /// while it is open.
    pub fn new<I: IntoIterator<Item = Item>>(
        name: impl Into<SharedString>,
        trigger: impl Fn(bool, &App) -> Stateful<Div> + 'static,
        items: impl FnOnce(&App) -> I + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            trigger: Box::new(trigger),
            items: Box::new(move |cx| items(cx).into_iter().collect()),
            width: scaled(180.),
            align: Align::Start,
            disabled: false,
            tip: None,
            kept: None,
            within: Over::enclosing(),
        }
    }

    /// The menu's least width.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Which edge of the button it lines up with: its start (the default) or its end.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The button is `unavailable`, and the menu does not open.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The button's tip.
    pub fn tip(mut self, tip: Tip) -> Self {
        self.tip = Some(tip);
        self
    }

    /// Its name as the button's tip.
    pub fn tipped(mut self) -> Self {
        self.tip = Some(tip(self.name.clone()));
        self
    }

    /// The caller keeps whether it is open, for what else goes by it: `open` says, `on_open(true)` comes at a press and
    /// `on_open(false)` at each close the menu makes. The caller can close it too.
    pub fn open(mut self, open: bool, on_open: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.kept = Some((open, Rc::new(on_open)));
        self
    }
}

impl RenderOnce for Menu {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tip = self.tip.take();
        let trigger = self.face(window, cx);
        match tip {
            Some(tip) => trigger.tip(tip).into_any_element(),
            None => trigger.into_any_element(),
        }
    }
}

impl Menu {
    fn face(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let Self { name, trigger, items, width, align, disabled, kept, within, .. } = self;
        let made = |open, cx: &App| trigger(open, cx).role(Aria::Button).aria_label(name.clone());
        let mut face = made(false, cx);
        if disabled {
            return face.tab_stop(false).unavailable();
        }
        let id = id_of(&mut face);
        let menu = Commands::under(&id, kept, window, cx);
        let open = menu.entrance.open();
        if open {
            face = made(true, cx);
        }
        let seen = seen(&id, window, cx);
        let (opens, close) = (menu.opens(), menu.closes());
        let press = if open { close.clone() } else { opens.clone() };
        let face = Focus::of(&mut face)
            .on(face, true)
            .aria_expanded(open)
            .on_activate(move |_, window, cx| press(window, cx))
            .on_prepaint(watch(&seen, open.then(|| close.clone())))
            .when(!open, |face| {
                face.on_key_down(move |event, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "down" | "up") {
                        opens(window, cx);
                        cx.stop_propagation();
                    }
                })
            });
        // First: a list made before the button was ever drawn would spend its focus on a frame that does not show it.
        let Some(target) = seen.read(cx).bounds() else { return face };
        let Some((over, list)) = menu.list(name, items, width, window, cx) else { return face };
        over.opened_from(within, menu.entrance.leaving());
        let list = menu.entrance.beside(target, Side::Bottom, align, tokens(cx).u(2.), list);
        face.when(open, |face| closes_by_keys(over.outside(face, close.clone()), true, close)).child(list)
    }
}
