use std::{rc::Rc, time::Duration};

use gpui_kit::{
    App, ClickEvent, Div, ElementId, IntoElement, RenderOnce, Role as Aria, SharedString, Stateful, Window, base::StyledExt, div,
    prelude::*,
};

use crate::{
    Radius, Text, motion, tokens,
    widgets::{
        Clipped,
        control::{OnPress, Press, control, id_of},
        feedback::progress_ring,
        forward::{bare, element},
        keycap,
        text::text,
    },
};

const CAP: f32 = 20.;
/// The ring around a cap that is held.
const RING: f32 = 28.;
/// Between two hints.
const GAP: f32 = 22.;

/// How long a held hint is to be held: its ring is full then, and its owner acts.
pub const HOLD: Duration = Duration::from_millis(600);

/// A `keycap` in a circle: a button of a controller, A or B.
pub fn round_keycap(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Clipped {
    let t = tokens(cx);
    let cap = key(id, text, cx).w(t.px(CAP)).px_0().rounded(t.radius(Radius::Full).max(t.px(CAP / 2.)));
    cap.border_color(t.color.stroke_3).text_color(t.color.text_1)
}

fn key(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Clipped {
    let side = tokens(cx).px(CAP);
    keycap(id, text, cx).flex_none().h(side).min_w(side).py_0().text_center()
}

enum Cap {
    Round(SharedString),
    Key(SharedString),
}

/// What a button of a controller, or a key, does here.
pub struct Hint {
    label: SharedString,
    caps: Vec<Cap>,
    hold: Option<(SharedString, bool)>,
    on_press: Option<OnPress>,
}

impl Hint {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), caps: Vec::new(), hold: None, on_press: None }
    }

    /// A round button, A or B. A second cap stands beside the first: LB and RB walk one thing.
    pub fn button(mut self, name: impl Into<SharedString>) -> Self {
        self.caps.push(Cap::Round(name.into()));
        self
    }

    /// A key, a chord, or a button that is not round: LB.
    pub fn key(mut self, name: impl Into<SharedString>) -> Self {
        self.caps.push(Cap::Key(name.into()));
        self
    }

    /// It is to be held for `HOLD`, as `word` before it says; a ring fills around a round button while it is `held`.
    pub fn hold(mut self, word: impl Into<SharedString>, held: bool) -> Self {
        self.hold = Some((word.into(), held));
        self
    }

    /// A press with the pointer does it too.
    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }

    fn face(self, at: usize, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let Self { label, caps, hold, on_press } = self;
        let id: ElementId = ("hint", at).into();
        let held = hold.as_ref().is_some_and(|(_, held)| *held);
        let past = if hold.is_some() { motion::passed((id.clone(), "held"), held, HOLD, window, cx) } else { 0. };
        let t = tokens(cx);
        let caps = caps.into_iter().enumerate().map(|(at, cap)| match cap {
            Cap::Key(name) => key(("cap", at), name, cx).into_any_element(),
            Cap::Round(name) => {
                let out = (t.px(CAP) - t.px(RING)) / 2.;
                let ring = held.then(|| div().absolute().top(out).left(out).child(progress_ring("ring", label.clone(), past, RING, cx)));
                div().relative().flex_none().children(ring).child(round_keycap(("cap", at), name, cx)).into_any_element()
            }
        });
        let words = |words: SharedString| text(Text::Label, words, cx).whitespace_nowrap();
        let lit = t.color.text_1;
        let hint = div()
            .id(id)
            .flex()
            .flex_none()
            .items_center()
            .gap(t.u(2.))
            .text_color(t.color.text_2)
            .children(hold.map(|(word, _)| words(word).text_color(t.color.text_3)))
            .children(caps)
            .child(words(label.clone()));
        match on_press {
            None => hint,
            // No stop: its button or its key is the way without a pointer.
            Some(handler) => control(hint, Aria::Button, label, cx)
                .cursor_pointer()
                .hover(move |style| style.text_color(lit))
                .keeps_focus()
                .on_activate(move |event, window, cx| handler(event, window, cx)),
        }
    }
}

/// What the buttons of a controller do, or the keys, in a row: the foot of a screen seen from afar. Which of the two it
/// shows is the caller's, by what was pressed last.
#[derive(IntoElement)]
pub struct Hints {
    items: Vec<Hint>,
    root: Stateful<Div>,
}

pub fn hints(id: impl Into<ElementId>, items: impl IntoIterator<Item = Hint>) -> Hints {
    Hints { items: items.into_iter().collect(), root: div().id(id) }
}

element!(Hints, root, stateful);

impl RenderOnce for Hints {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (mut root, style) = bare(self.root);
        window.with_id(id_of(&mut root), |window| {
            let items = self.items.into_iter().enumerate().map(|(at, hint)| hint.face(at, window, cx));
            root.flex().flex_none().items_center().children(items).gap(tokens(cx).px(GAP)).refine_style(&style)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::testing::{click, press, sample};

    #[test]
    fn a_hint_takes_the_pointer_and_is_no_stop() {
        let presses = Rc::new(Cell::new(0));
        let seen = presses.clone();
        let (mut cx, window, _) = sample(300., move |_, _| {
            let seen = seen.clone();
            hints("hints", [Hint::new("Open").button("A").on_press(move |_, _, _| seen.set(seen.get() + 1))]).into_any_element()
        });
        press(&mut cx, window, "tab space");
        assert_eq!(presses.get(), 0);
        click(&mut cx, window, 10., 10.);
        assert_eq!(presses.get(), 1);
    }
}
