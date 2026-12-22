use gpui_kit::{Div, EffectLayer, IntoElement, Pixels, Styled, canvas, prelude::*, px};

pub(super) fn lights(layer: Div, top: Pixels) -> (Div, Pixels) {
    let hooks = (top - px(9.)).max(px(1.));
    let lights = garland().absolute().top(hooks).left_0().h(px(1.));
    (layer.child(lights), hooks + px(21.))
}

/// A string of lights along the top of its box, hooked at both ends.
pub fn garland() -> impl IntoElement + Styled {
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
