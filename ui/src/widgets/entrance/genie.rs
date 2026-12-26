//! A pane that goes into the button that hides it and comes back out of it, as a window into its dock: the choreography.
//! The renderer draws each frame of it (`Window::paint_morph`).

use std::time::Duration;

use gpui_kit::{App, Bounds, ElementId, Funnel, IntoElement, Morph, Pixels, Size, Window, base::motion::Easing, point, px};

use super::{Entrance, OnItsWay, pour::Pace};
use crate::motion::smooth;

pub(super) const PACE: Pace = Pace { times: [Duration::from_millis(440), Duration::from_millis(360)], back: Easing::Linear };
/// Of the button's width, on each side: the pane ends within its frame.
const INSET: f32 = 0.15;

/// A pane on show: in its place or on its way.
pub struct Genie(Entrance);

/// The pane `id`, `None` when there is nothing to draw. Ask it closed too, or it has no way back; `button` is where what
/// shows and hides it is. Below full motion it fades.
pub fn genie(id: impl Into<ElementId>, open: bool, button: Option<Bounds<Pixels>>, window: &mut Window, cx: &mut App) -> Option<Genie> {
    let entrance = Entrance::of_pane(id.into(), open, button, window, cx);
    entrance.shows().then_some(Genie(entrance))
}

impl Genie {
    /// It is only a picture of what it painted last: `draws` needs no content.
    pub fn leaving(&self) -> bool {
        self.0.leaving()
    }

    /// `pane`, a `pop` laid out where it stands open.
    pub fn draws(self, pane: impl IntoElement) -> impl IntoElement {
        OnItsWay { entrance: self.0, popup: pane.into_any_element(), beside: true, last: None }
    }
}

/// The frame `at` of the way from `button` to the pane `to`, whose corners are `radius`.
pub(super) fn frame(button: Option<Bounds<Pixels>>, to: Bounds<Pixels>, radius: Pixels, at: f32) -> Morph {
    let mut root = button.unwrap_or(Bounds::centered_at(point(to.center().x, to.top()), Size::default()));
    let inset = root.size.width * INSET;
    root.origin.x += inset;
    root.size.width -= inset * 2.;
    let gone = 1. - at;
    // It falls in: faster and faster, and slows to a stop coming out.
    let pull = ((gone - 0.2) / 0.8).max(0.).powf(1.6);
    Morph {
        root,
        popup: to,
        popup_radius: radius.max(px(0.)),
        drop: to,
        funnel: Some(Funnel { bend: smooth(gone / 0.5), pull }),
        ..Morph::default()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::size;

    use super::*;

    #[test]
    fn a_pane_ends_in_its_place_and_starts_all_in_the_button() {
        let button = Bounds::new(point(px(600.), px(20.)), size(px(40.), px(40.)));
        let to = Bounds::new(point(px(24.), px(88.)), size(px(560.), px(900.)));
        let funnel = |at| frame(Some(button), to, px(10.), at).funnel.unwrap();
        assert_eq!(funnel(1.), Funnel { bend: 0., pull: 0. });
        assert_eq!(funnel(0.), Funnel { bend: 1., pull: 1. });
        let root = frame(Some(button), to, px(10.), 0.5).root;
        assert!(root.left() > button.left() && root.right() < button.right() && root.center() == button.center());
        assert!((0..100).all(|step| funnel(step as f32 / 100.).pull >= funnel((step + 1) as f32 / 100.).pull));
    }
}
