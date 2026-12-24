//! A popup's way in and back. A popup says that it is open and what it comes out of; which effect it takes, how long it
//! is still drawn once closed, and that it takes no input by then, is here, the same for all of them.

mod pour;
mod swap;

use std::time::Duration;

use gpui_kit::{
    AnyElement, App, Bounds, Deferred, Element, ElementId, EntityId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    ParentElement, Picture, Pixels, Style, Window,
    base::{Align, motion::TransitionState},
    px,
};

pub(crate) use swap::Stand;
use swap::Swap;

use super::{
    Side,
    place::{Over, positioner},
    surface::overlay,
};
use crate::{
    Radius,
    motion::{full, present, slide},
    tokens,
};
use tweak_theme::Popup;

/// How much nearer what it comes out of a popup starts, when it rises.
const RISE: Pixels = px(6.);

/// The theme's effect, as far as the motion level and the renderer allow.
fn effect(window: &Window, cx: &App) -> Popup {
    match tokens(cx).popup {
        _ if !full(cx) => Popup::Fade,
        Popup::Pour if !window.draws_morphs() => Popup::Rise,
        popup => popup,
    }
}

/// Kept under a popup's id.
#[derive(Clone)]
struct Held {
    /// What it came by, while it shows.
    effect: Option<Popup>,
    pour: TransitionState<f32>,
}

/// Where a popup is on its way, this frame.
#[derive(Clone, Copy)]
pub(crate) struct Entrance {
    /// What its picture is kept under.
    id: EntityId,
    open: bool,
    effect: Popup,
    /// It is drawn: open, or on its way back.
    shows: bool,
    /// How far it has come, 0 to 1.
    progress: f32,
    risen: f32,
    from: Option<Bounds<Pixels>>,
    /// The popup has no rounding, whatever the theme says.
    square: bool,
    swap: Option<Swap>,
}

impl Entrance {
    /// Of the popup `id`. One made in a popup that is closed closes with it.
    pub(crate) fn of(id: impl Into<ElementId>, open: bool, window: &mut Window, cx: &mut App) -> Self {
        let id = id.into();
        let open = open && !Over::goes_back();
        Self::by(id, open, effect(window, cx), pour::WAY, window, cx)
    }

    /// Of a dialog, which stands where it stands: it pours out of the press that opened it, `from`, or of its own middle.
    pub(crate) fn of_dialog(id: impl Into<ElementId>, open: bool, from: Option<Bounds<Pixels>>, window: &mut Window, cx: &mut App) -> Self {
        let effect = if effect(window, cx) == Popup::Pour { Popup::Pour } else { Popup::Fade };
        let times = if from.is_some() { pour::WAY } else { pour::IN_PLACE };
        Self { from, ..Self::by(id.into(), open, effect, times, window, cx) }
    }

    /// By `effect`, a pour in `times`; one already on show keeps the effect it came by.
    fn by(id: ElementId, open: bool, effect: Popup, times: [Duration; 2], window: &mut Window, cx: &mut App) -> Self {
        let held = window.use_keyed_state((id.clone(), "way"), cx, |_, _| Held { effect: None, pour: Default::default() });
        let Held { effect: came_by, pour } = held.read(cx).clone();
        let effect = came_by.unwrap_or(effect);
        let risen = if effect == Popup::Rise { slide((id.clone(), "rise"), open, window, cx) } else { 1. };
        let (shows, progress) = if effect == Popup::Pour {
            let progress = pour::progress(&pour, times, came_by.is_none(), open, window, cx);
            (open || progress > 0., progress)
        } else {
            let sample = present((id, "present"), open, window, cx);
            (open || sample.should_render(), sample.progress)
        };
        let keeps = shows.then_some(effect);
        if keeps != came_by {
            held.update(cx, |held, _| held.effect = keeps);
        }
        Self { id: held.entity_id(), open, effect, shows, progress, risen, from: None, square: false, swap: None }
    }

    pub(crate) fn open(&self) -> bool {
        self.open
    }

    pub(crate) fn shows(&self) -> bool {
        self.shows
    }

    pub(crate) fn leaving(&self) -> bool {
        self.shows && !self.open
    }

    /// It comes out of `from`, not of what it is placed beside.
    pub(crate) fn out_of(self, from: Bounds<Pixels>) -> Self {
        Self { from: Some(from), ..self }
    }

    pub(crate) fn square(self) -> Self {
        Self { square: true, ..self }
    }

    /// It takes over from another as `swap` says (`Stand::popup`); its face keeps the pointer off what it is over, as it
    /// is not yet where it is placed.
    pub(crate) fn taking_over(self, swap: Swap) -> Self {
        Self { from: Some(swap.out_of), swap: Some(swap), ..self }
    }

    /// `popup` as `place::beside` puts it, on its way. Closed, it leaves the pointer to the page at once and goes back as
    /// it was painted last, whatever `popup` is by then: its owner may have dropped what it showed.
    pub(crate) fn beside(self, target: Bounds<Pixels>, side: Side, align: Align, gap: Pixels, popup: impl IntoElement) -> Deferred {
        let place = positioner(target, side, align, gap - RISE * (1. - self.risen));
        let place = if self.leaving() || self.swap.is_some() { place } else { place.occlude() };
        let entrance = self.out_of(self.from.unwrap_or(target));
        overlay(place.child(OnItsWay { entrance, popup: popup.into_any_element(), beside: true, last: None }))
    }

    /// `popup` on its way, where it is laid out: its opacity is the caller's to give it.
    pub(crate) fn draws(self, popup: impl IntoElement) -> impl IntoElement {
        OnItsWay { entrance: self, popup: popup.into_any_element(), beside: false, last: None }
    }

    pub(crate) fn opacity(&self) -> f32 {
        if self.effect == Popup::Pour { 1. } else { self.progress }
    }

    fn pours(&self) -> bool {
        self.effect == Popup::Pour && self.progress < 1.
    }
}

struct OnItsWay {
    entrance: Entrance,
    popup: AnyElement,
    /// Its opacity and its picture are its own (`Entrance::beside`).
    beside: bool,
    /// Going back, what it painted last.
    last: Option<Picture>,
}

impl OnItsWay {
    fn within<R>(&mut self, window: &mut Window, draw: impl FnOnce(&mut Self, &mut Window) -> R) -> R {
        let outlines = if self.entrance.pours() { pour::settled(self.entrance.progress) } else { 1. };
        let opacity = self.beside.then(|| self.entrance.opacity());
        window.with_inert(self.entrance.leaving(), |window| {
            window.with_outlines(outlines, |window| window.with_element_opacity(opacity, |window| draw(self, window)))
        })
    }
}

impl Element for OnItsWay {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        // Laid out all the same: a popup made in it goes back on its own.
        let popup = self.popup.request_layout(window, cx);
        self.last = (self.beside && self.entrance.leaving()).then(|| window.picture(self.entrance.id)).flatten();
        let Some(last) = &self.last else { return (popup, ()) };
        let style = Style { size: last.bounds().size.map(Into::into), flex_shrink: 0., ..Style::default() };
        (window.request_layout(style, [popup], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.within(window, |way, window| way.popup.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        to: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.within(window, |Self { entrance, popup, last, .. }, window| {
            let morph = entrance.pours().then(|| {
                let to = entrance.swap.map_or(to, |swap| swap.popup(to));
                let radius = if entrance.square { px(0.) } else { tokens(cx).radius(Radius::Lg) };
                pour::frame(entrance.from, to, radius, entrance.progress, cx)
            });
            let mut paint = |window: &mut Window| {
                window.with_picture(entrance.id, to, |window| match last {
                    Some(last) => window.paint_picture(last, to.origin, 1.),
                    None => popup.paint(window, cx),
                });
            };
            match morph {
                Some(morph) => window.paint_morph(morph, paint),
                None => paint(window),
            }
        });
    }
}

#[cfg(test)]
mod tests;
