use std::sync::Arc;

use gpui_kit::{App, EffectShader, EffectShaders, IntoElement, Rgba, Styled, canvas, px};

use crate::{Motion, tokens};

/// A host layer occupies the same face as a built-in decoration.
#[derive(Clone, Copy)]
#[repr(u8)]
pub enum At {
    Behind,
    Over,
    Button,
    Panel,
    Callout,
    Dialog,
}

/// An instanced shader compiled locally by the host for the fork's effect pass.
pub struct Layer {
    pub at: At,
    pub vertex: Arc<[u8]>,
    pub pixel: Arc<[u8]>,
    pub count: u32,
    pub numbers: [f32; 16],
}

/// Replace every stack together. The host refreshes this only on look or parameter changes.
pub fn set_layers(cx: &mut App, layers: Vec<Layer>) {
    let mut slots = EffectShaders::default();
    if !layers.is_empty() {
        slots.0.resize_with(At::Dialog as usize + 1, Vec::new);
        let colors = colors(cx);
        for Layer { at, vertex, pixel, count, numbers } in layers {
            slots.0[at as usize].push(Arc::new(EffectShader { vertex, pixel, count, numbers, colors }));
        }
    }
    cx.set_global(slots);
    cx.refresh_windows();
}

fn colors(cx: &App) -> [[f32; 4]; 4] {
    let t = tokens(cx);
    [t.color.accent.base, t.stage.base, t.color.text_1, t.material.panel.fill].map(|color| {
        let Rgba { r, g, b, a } = color.into();
        [r, g, b, a]
    })
}

pub(crate) fn recolor(cx: &mut App) {
    if cx.has_global::<EffectShaders>() {
        let colors = colors(cx);
        for shader in cx.global_mut::<EffectShaders>().0.iter_mut().flatten() {
            if shader.colors != colors {
                Arc::make_mut(shader).colors = colors;
            }
        }
    }
}

pub(super) fn active(at: At, cx: &App) -> bool {
    tokens(cx).motion != Motion::None
        && cx.try_global::<EffectShaders>().and_then(|slots| slots.0.get(at as usize)).is_some_and(|s| !s.is_empty())
}

/// Put this between the stage and the page, not in a miniature.
pub fn behind(cx: &App) -> Option<impl IntoElement + use<>> {
    active(At::Behind, cx).then(|| stack(At::Behind))
}

pub(super) fn stack(at: At) -> impl IntoElement {
    canvas(|_, _, _| (), move |bounds, _, window, cx| window.paint_shaders(bounds, px(0.), at as u8, cx)).absolute().inset_0()
}

#[cfg(test)]
mod tests {
    use tweak_theme::Knobs;

    use super::*;
    use crate::{
        testing::{app, set_knobs},
        widgets::{panel, plate},
    };

    #[test]
    fn a_stack_lives_on_its_face_only_and_returns_after_motion_is_restored() {
        let cx = app();
        cx.update(|cx| {
            let layer = |at| Layer { at, vertex: Arc::from([]), pixel: Arc::from([]), count: 1, numbers: [0.; 16] };
            set_layers(cx, vec![layer(At::Panel), layer(At::Behind)]);
            for motion in [Motion::None, Motion::Reduced, Motion::Full] {
                set_knobs(cx, Knobs { motion, ..Knobs::default() });
                assert_eq!(panel(cx).style().effect_slot, (motion != Motion::None).then_some(At::Panel as u8));
                assert_eq!(plate(cx).style().effect_slot, None);
                assert_eq!(behind(cx).is_some(), motion != Motion::None);
            }
            set_layers(cx, vec![]);
            assert!(behind(cx).is_none());
            assert_eq!(panel(cx).style().effect_slot, None);
        });
    }
}
