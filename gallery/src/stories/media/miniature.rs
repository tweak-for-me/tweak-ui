use gpui_kit::{AnyView, App, Context, ImageSource, IntoElement, Render, Window, prelude::*};
use tweak_theme::{Knobs, Mode, Overrides, Stage, Surface, resolve};
use tweak_ui::{
    Role, tokens,
    widgets::{badge, miniature, picture, picture_tile},
};

use crate::stories::{page, row, section, setter, view};

struct Looks {
    art: [ImageSource; 4],
    selected: usize,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| {
        let art = [Stage::Grid, Stage::Plain, Stage::Noisy, Stage::Snow].map(|stage| {
            let mode = if stage == Stage::Plain { Mode::Light } else { Mode::Dark };
            let surface = if stage == Stage::Noisy { Surface::Glass } else { Surface::Flat };
            miniature(&resolve(&Knobs { mode, surface, stage, ..Knobs::default() }, &Overrides::default(), None))
        });
        Looks { art, selected: 0 }
    })
}

impl Render for Looks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tiles = |id: &'static str, width| {
            row(cx).children(["Grid", "Paper", "Glass", "Snow"].into_iter().enumerate().map(|(at, label)| {
                let pick = setter(cx, |view: &mut Self, at| view.selected = at);
                let shot = picture(label, Some(self.art[at].clone())).ratio(1.6);
                picture_tile((id, at), shot, label)
                    .w(tokens(cx).px(width))
                    .selected(self.selected == at)
                    .when(self.selected == at, |tile| tile.badge(badge("In use", Role::Accent).solid().glyph("icons/check.svg")))
                    .on_press(move |_, window, cx| pick(at, window, cx))
            }))
        };
        page(cx).child(section("PRESETS", cx).child(tiles("small", 138.))).child(section("BROWSE", cx).child(tiles("large", 320.)))
    }
}
