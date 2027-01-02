use gpui_kit::{Anchor, IntoElement, Pixels, ScrollHandle, Size, anchored, base::ToastStack, deferred, div, point, prelude::*, px};

use super::{Side, card, edge_toast};

/// Over the dialogs (10), under a popup (100).
pub(super) const PRIORITY: usize = 12;
pub(super) const MARGIN: f32 = 16.;

/// Where the stack stands in the window: a corner, or the middle of the top or the bottom edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spot {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

impl Spot {
    pub(super) fn anchor(self) -> Anchor {
        match self {
            Self::TopLeft => Anchor::TopLeft,
            Self::TopCenter => Anchor::TopCenter,
            Self::TopRight => Anchor::TopRight,
            Self::BottomLeft => Anchor::BottomLeft,
            Self::BottomCenter => Anchor::BottomCenter,
            Self::BottomRight => Anchor::BottomRight,
        }
    }

    /// Where an edge card goes: flush with a side, so a middle one goes right.
    pub(super) fn sided(self) -> Self {
        match self {
            Self::TopCenter => Self::TopRight,
            Self::BottomCenter => Self::BottomRight,
            spot => spot,
        }
    }

    /// The window's side an edge card is flush with.
    pub(super) fn side(self) -> Side {
        match self {
            Self::TopLeft | Self::BottomLeft => Side::Left,
            _ => Side::Right,
        }
    }

    pub(super) fn at_bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomCenter | Self::BottomRight)
    }

    /// The `stack` there, `lift` higher than it stands by itself.
    pub(super) fn place(
        self,
        stack: ToastStack,
        edge: bool,
        lift: Pixels,
        viewport: Size<Pixels>,
        scroll: &ScrollHandle,
        reveal: bool,
    ) -> impl IntoElement + use<> {
        let corner = div().w(viewport.width).h(viewport.height).flex().map(|root| match self {
            Self::TopLeft | Self::BottomLeft => root.justify_start(),
            Self::TopCenter | Self::BottomCenter => root.justify_center(),
            Self::TopRight | Self::BottomRight => root.justify_end(),
        });
        let corner = if self.at_bottom() { corner.items_end() } else { corner.items_start() };
        let corner = if edge {
            corner.py(px(MARGIN)).pb(px(MARGIN) + lift).child(div().w(edge_toast::EDGE_AREA.width).child(stack))
        } else {
            let bottom = -scroll.max_offset().y;
            let follow = self.at_bottom() && !reveal && scroll.offset().y == bottom;
            if follow && bottom == px(0.) {
                scroll.scroll_to_bottom();
            }
            // A scroll mask clips the shadow. Only Tab needs one before the first height measurement.
            let mask = reveal || bottom < px(0.);
            let measured = scroll.clone();
            let hit = scroll.clone();
            let slot = div()
                .on_children_prepainted(move |_, window, _| {
                    let next = -measured.max_offset().y;
                    let grew = follow && next < bottom && measured.offset().y == bottom;
                    if grew {
                        measured.adjust_for_reflow(point(px(0.), next - bottom));
                    }
                    if grew || mask != (next < px(0.)) {
                        window.request_animation_frame();
                    }
                })
                .id("toast-viewport")
                .w(viewport.width.min(card::WIDTH + px(2. * MARGIN)))
                .max_h(viewport.height)
                .p(px(MARGIN))
                .pb(px(MARGIN) + lift)
                .when(mask, |slot| slot.overflow_y_scroll())
                .on_scroll(move |event, _, cx| {
                    if hit.bounds_for_item(0).is_some_and(|bounds| bounds.contains(&(event.position - hit.offset()))) {
                        cx.stop_propagation();
                    }
                })
                .track_scroll(scroll)
                .child(stack);
            corner.child(slot)
        };
        deferred(anchored().position(point(px(0.), px(0.))).child(corner)).with_priority(PRIORITY)
    }
}
