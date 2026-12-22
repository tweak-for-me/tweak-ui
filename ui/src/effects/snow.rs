use gpui_kit::{Bounds, Div, EffectLayer, Hsla, IntoElement, Pixels, Styled, Window, canvas, div, prelude::*, px};

use super::Surface;

/// A flake for each `area` px² of the bounds.
fn flakes(bounds: Bounds<Pixels>, area: f32) -> u32 {
    (bounds.size.width.as_f32() * bounds.size.height.as_f32() / area).min(1200.) as u32
}

pub(super) fn night(base: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    window.paint_effect(bounds, EffectLayer::Sky { page: base.into() });
    window.paint_effect(bounds, EffectLayer::Snow { count: flakes(bounds, 3600.), seed: 1, melt: 0., lamps: 0. });
}

pub(super) fn cap<E: Styled>(face: E, surface: Surface) -> E {
    let depth = match surface {
        Surface::SolidButton => 7.,
        Surface::Callout => 9.,
        Surface::Panel => 11.,
        Surface::Dialog => 13.,
    };
    face.snow(px(depth))
}

pub(super) fn foreground(layer: Div, lamps: Pixels, bottom: Pixels, covered: bool) -> Div {
    layer
        // Past both sides, where a drift thins out.
        .when(bottom > px(0.), |layer| layer.child(div().absolute().bottom_0().left(px(-40.)).right(px(-40.)).h(bottom).snow(px(17.))))
        .when(!covered, |layer| layer.child(snowfall(lamps)))
}

/// Sparse flakes over the page. `lamps` is the height of the light source, zero for none.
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
