//! A tooltip: what an element says when the pointer rests on it, on the side it prefers, in a pop's material with a
//! nose when the theme has noses. The timing and the placement are gpui-base's: a delay before it shows, a grace period
//! in which the next one shows at once, the preferred side flipped and shifted to fit the window.

mod glide;
mod layer;
mod pinned;
#[cfg(test)]
mod tests;
mod trigger;

use std::{rc::Rc, time::Duration};

use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role as Aria, SharedString,
    Stateful, StatefulInteractiveElement, Styled, TextLayout, Window, div, prelude::*, zoom,
};

pub use layer::TipLayer;
pub(crate) use pinned::pin;
pub use pinned::{Pinned, pinned};
pub use trigger::{Tipped, tipped};

use crate::{
    Text,
    far::at,
    tokens,
    widgets::{Side, place::pop_beside, text},
};

/// What a tooltip says and where it prefers to be. It is a hint: the control's own name is `control`'s.
#[derive(Clone)]
pub struct Tip {
    text: SharedString,
    body: Option<Body>,
    side: Side,
    delay: Option<Duration>,
    /// The layout of the text it is for, when it has something to say only while that text is cut short.
    cut: Option<TextLayout>,
    /// The scale of what it is for: it is drawn apart from it, by the window's layer.
    zoom: f32,
}

type Body = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

pub fn tip(text: impl Into<SharedString>) -> Tip {
    Tip { text: text.into(), body: None, side: Side::Top, delay: None, cut: None, zoom: zoom() }
}

impl Tip {
    /// What it shows in place of its text, which stays its name: a preview of what a press opens. Made as it is drawn;
    /// put nothing to press in it: it goes with the pointer.
    pub fn body<E: IntoElement>(mut self, body: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        self.body = Some(Rc::new(move |window, cx| body(window, cx).into_any_element()));
        self
    }

    /// The side of the element it prefers, above it by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// How long the pointer rests before it shows, in place of the app's (`TooltipDefaults`); a tip entered within the
    /// grace period of another shows at once all the same.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = Some(delay);
        self
    }

    /// Only while `layout`, that of the text it says whole, is drawn cut short: a tip for an ellipsis.
    pub(crate) fn if_cut(mut self, layout: TextLayout) -> Self {
        self.cut = Some(layout);
        self
    }

    /// Whether it has anything to say: not while the text it is for is whole.
    fn worth(&self) -> bool {
        self.cut.as_ref().is_none_or(TextLayout::is_truncated)
    }
}

/// `.tip(..)` on a stateful element, which keys the tip by its id. Last: what it returns is no longer the element.
pub trait WithTip: StatefulInteractiveElement + IntoElement + Sized {
    fn tip(mut self, tip: Tip) -> Tipped<Self> {
        let key = self.interactivity().element_id.clone().expect("a stateful element has an id");
        tipped(key, self, tip)
    }

    /// The control's name as its tip: for a glyph alone, which shows no name.
    fn tipped(mut self) -> Tipped<Self> {
        let name = self.interactivity().accessible_label().cloned().expect("a control has a name");
        self.tip(tip(name))
    }
}

impl<E: StatefulInteractiveElement + IntoElement> WithTip for E {}

struct View {
    tip: Tip,
    target: Bounds<Pixels>,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        tests::SHOWN.with(|shown| shown.borrow_mut().push(self.tip.text.clone()));
        at(self.tip.zoom, || self.face(window, cx))
    }
}

impl View {
    fn face(&self, window: &mut Window, cx: &mut App) -> Div {
        let (body, gap) = pop_beside(self.target, cx);
        let body = face(body, &self.tip, window, cx);
        // The gap the nose needs, on the placement's axis and on both of its sides: the overlay measures what it
        // places, and the side it lands on is not known here. A tip flips a gap sooner than it must.
        div().map(|wrap| if self.tip.side.vertical() { wrap.py(gap) } else { wrap.px(gap) }).child(body)
    }
}

/// `tip` in `pop`: its body, else its text.
fn face(pop: Div, tip: &Tip, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let body = tip.body.as_ref().map(|body| body(window, cx));
    let t = tokens(cx);
    let (width, said) = match body {
        Some(body) => (320., body),
        None => (240., text(Text::Tag, tip.text.clone(), cx).into_any_element()),
    };
    pop.id("tip")
        .role(Aria::Tooltip)
        .aria_label(tip.text.clone())
        .px(t.u(2.5))
        .py(t.u(1.5))
        .max_w(t.px(width))
        .text_color(t.color.text_1)
        .child(said)
}

/// The text view positions this tip itself, beside the pointer rather than a control.
pub(super) fn address(url: SharedString, scale: f32, cx: &mut App) -> gpui_kit::AnyView {
    struct Address(Tip);
    impl Render for Address {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            at(self.0.zoom, || face(crate::widgets::pop(cx), &self.0, window, cx))
        }
    }
    cx.new(|_| Address(Tip { zoom: scale, ..tip(url) })).into()
}
