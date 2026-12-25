//! A tip its owner shows: a tooltip's look and place, for as long as the owner says, not by hover.

use std::rc::Rc;

use gpui_kit::{App, Div, IntoElement, ParentElement, RenderOnce, Stateful, Styled, Window, base::Align, base::ElementExt};

use super::{Tip, face};
use crate::widgets::{
    Callback,
    control::id_of,
    forward::element,
    place::{beside, pop_beside, seen, watch},
};

/// `trigger` with `tip` beside it while one is given: what a control says in a state of its own (the keys that end a
/// capture), where a hover's tip would come late or not at all. Centered on the side the tip prefers, flipped and shifted
/// to fit; it follows the trigger as it moves.
#[derive(IntoElement)]
pub struct Pinned {
    root: Stateful<Div>,
    tip: Option<Tip>,
}

pub fn pinned(trigger: Stateful<Div>, tip: Option<Tip>) -> Pinned {
    Pinned { root: trigger, tip }
}

element!(Pinned, root, stateful);

impl RenderOnce for Pinned {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        pin(self.root, self.tip, window, cx)
    }
}

/// `root` with `tip` pinned beside it; nothing is kept while none is given, so it shows from the frame after the
/// trigger is seen.
pub(crate) fn pin(mut root: Stateful<Div>, tip: Option<Tip>, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let Some(tip) = tip else { return root };
    let id = id_of(&mut root);
    let seen = seen(&id, window, cx);
    // A move of the trigger repaints it; out of sight it stays the owner's to end.
    let follow: Callback = Rc::new(|_, _| {});
    let root = root.on_prepaint(watch(&seen, Some(follow)));
    let Some(target) = seen.read(cx).bounds() else { return root };
    let (pop, gap) = pop_beside(target, cx);
    // A child of the trigger takes its text style: a cut trigger's (`Clipped`) would cut the tip to one line.
    let face = face(pop, &tip, window, cx).whitespace_normal().line_clamp(4);
    root.child(beside(target, tip.side, Align::Center, gap, face))
}
