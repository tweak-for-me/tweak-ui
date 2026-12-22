//! The snow stage: a night sky behind the page, the snow on its faces, and what an app hangs over it.

use gpui_kit::{App, Bounds, EffectLayer, Hsla, IntoElement, Pixels, Styled, Window, canvas, fill, px};

use crate::{Pattern, StageLook, motion, tokens};

/// Whether the theme's stage is the snow one: its faces then carry snow.
pub fn snowy(cx: &App) -> bool {
    tokens(cx).stage.pattern == Some(Pattern::Snow)
}

/// Snow on a face's top edge while the stage is the snow one.
pub(crate) trait Snowed: Styled + Sized {
    fn snowed(self, depth: f32, cx: &App) -> Self {
        if snowy(cx) { self.snow(px(depth)) } else { self }
    }
}

impl<E: Styled> Snowed for E {}

/// Holds the window's snow still while `hold`, or at less than full motion. For the root's `render`.
pub fn hold_snow(hold: bool, window: &mut Window, cx: &App) {
    window.hold_effects(hold || !motion::full(cx));
}

/// A flake for each `area` px² of the bounds.
fn flakes(bounds: Bounds<Pixels>, area: f32) -> u32 {
    (bounds.size.width.as_f32() * bounds.size.height.as_f32() / area).min(1200.) as u32
}

pub(super) fn night(look: &StageLook<Hsla>, bounds: Bounds<Pixels>, window: &mut Window) {
    // What a renderer without effects shows.
    window.paint_quad(fill(bounds, look.base));
    window.paint_effect(bounds, EffectLayer::Sky { page: look.base.into() });
    window.paint_effect(bounds, EffectLayer::Snow { count: flakes(bounds, 3600.), seed: 1, melt: 0., lamps: 0. });
}

/// Sparse flakes over the page, gone before its lower part, lit by a `garland` hung `lamps` down.
pub fn snowfall(lamps: Pixels) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let flakes = EffectLayer::Snow { count: flakes(bounds, 9000.), seed: 2, melt: 0.4, lamps: lamps.as_f32() };
            window.paint_effect(bounds, flakes);
        },
    )
    .absolute()
    .inset_0()
}

/// A string of lights along the top of its box, hooked at both ends.
pub fn garland() -> impl IntoElement {
    const SPACING: f32 = 25.;
    const BULBS: u32 = 8;
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let width = bounds.size.width.as_f32();
            let hung = (width / (SPACING * BULBS as f32)).round().max(1.) * BULBS as f32;
            window.paint_effect(bounds, EffectLayer::Garland { spacing: px(width / hung), sag: px(8.), bulbs: BULBS });
        },
    )
    .size_full()
}
