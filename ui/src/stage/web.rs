use gpui_kit::{Context, IntoElement, Render, Styled, Window, canvas};

use super::{GROUND, ground};
use crate::tokens;

/// A browser has no access to the theme's local files. Media stages show their base and never emit `Picked`.
pub struct Stage;

impl Stage {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }

    pub fn opening(&self) -> bool {
        false
    }
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = tokens(cx).stage.clone();
        canvas(|_, _, _| (), move |bounds, _, window, _| ground::paint(GROUND.into(), &look, bounds, window)).size_full()
    }
}
