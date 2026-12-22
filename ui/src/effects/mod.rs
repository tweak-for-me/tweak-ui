//! A stage effect paints behind the page, on controls and over the page. Decor is independent of the stage.

mod new_year;
mod snow;

use gpui_kit::{App, Bounds, Div, Hsla, Pixels, Styled, Window, div, fill, px};
use tweak_theme::{Decor, Effect};

use crate::{motion, tokens};

pub use new_year::garland;
pub use snow::snowfall;

/// Set once at the window root: all procedural layers share one clock.
pub fn hold(hold: bool, window: &mut Window, cx: &App) {
    window.hold_effects(hold || !motion::full(cx));
}

pub(crate) fn paint(effect: Effect, base: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    // A renderer without effects still shows the page color.
    window.paint_quad(fill(bounds, base));
    match effect {
        Effect::Snow => snow::night(base, bounds, window),
    }
}

pub(crate) enum Surface {
    SolidButton,
    Callout,
    Panel,
    Dialog,
}

pub(crate) trait Decorate: Styled + Sized {
    fn decorate(self, surface: Surface, cx: &App) -> Self {
        match tokens(cx).stage.effect {
            Some(Effect::Snow) => snow::cap(self, surface),
            None => self,
        }
    }
}

impl<E: Styled> Decorate for E {}

/// The page's last child. `top` and `bottom` are its bar heights; `covered` keeps the reading area clear.
pub fn foreground(top: Pixels, bottom: Pixels, covered: bool, cx: &App) -> Option<Div> {
    let t = tokens(cx);
    let decor = if covered { Decor::None } else { t.decor };
    if decor == Decor::None && t.stage.effect.is_none() {
        return None;
    }
    let layer = div().absolute().inset_0();
    let (layer, lamps) = match decor {
        Decor::None => (layer, px(0.)),
        Decor::NewYear => new_year::lights(layer, top),
    };
    Some(match t.stage.effect {
        Some(Effect::Snow) => snow::foreground(layer, lamps, bottom, covered),
        None => layer,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        testing::{app, set_knobs},
        widgets::{panel, plate},
    };
    use tweak_theme::{Knobs, Stage};

    #[test]
    fn only_the_stage_dresses_controls_and_never_floating_plates() {
        let cx = app();
        cx.update(|cx| {
            let overlay = |cx: &App| foreground(px(52.), px(40.), false, cx).is_some();
            assert!(!overlay(cx));
            set_knobs(cx, Knobs { decor: Decor::NewYear, ..Knobs::default() });
            assert!(overlay(cx));
            assert_eq!(panel(cx).style().snow, None);
            assert!(foreground(px(52.), px(40.), true, cx).is_none());
            set_knobs(cx, Knobs { stage: Stage::Snow, ..Knobs::default() });
            assert!(overlay(cx));
            assert!(panel(cx).style().snow.is_some());
            assert_eq!(plate(cx).style().snow, None);
        });
    }
}
