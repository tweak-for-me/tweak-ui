use gpui_kit::base::StyledExt;
use gpui_kit::{App, Div, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px};

use crate::{
    Radius, Role, Text, tokens,
    widgets::{
        forward::{bare, element},
        icon, text,
    },
};

/// A tag's glyph, in px.
const GLYPH: f32 = 10.;

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Soft,
    Solid,
    Outline,
}

/// A small tag in a role's wash; `outline` frames it instead, a state some value is in ("synced"), where a wash would
/// read as a button; `solid` fills it, over a picture. Neutral speaks softer than the page's text.
#[derive(IntoElement)]
pub struct Badge {
    content: SharedString,
    role: Role,
    look: Look,
    glyph: Option<&'static str>,
    small: bool,
    root: Div,
}

pub fn badge(content: impl Into<SharedString>, role: Role) -> Badge {
    Badge { content: content.into(), role, look: Look::Soft, glyph: None, small: false, root: div() }
}

impl Badge {
    /// A hairline frame in the role's edge, `glyph` (an svg of the app's assets) before the word.
    pub fn outline(mut self, glyph: Option<&'static str>) -> Self {
        (self.look, self.glyph) = (Look::Outline, glyph);
        self
    }

    /// The role's full color, opaque: a mark over a picture.
    pub fn solid(mut self) -> Self {
        self.look = Look::Solid;
        self
    }

    /// An svg of the app's assets before the word, in its color.
    pub fn glyph(mut self, path: &'static str) -> Self {
        self.glyph = Some(path);
        self
    }

    /// A size down, for a dense row: the tag's face a pixel smaller, tight sides.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

element!(Badge, root);

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { content, role, look, glyph, small, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let tone = t.color.tone(role);
        let ink = match (role, look) {
            (_, Look::Solid) => tone.fg,
            (Role::Neutral, Look::Soft) => t.color.text_2,
            (Role::Neutral, Look::Outline) => t.color.text_3,
            _ => tone.ink,
        };
        let word = text(Text::Tag, content, cx).text_color(ink).when(small, |word| {
            let size = t.character.of_text(Text::Tag).size - 1.;
            // As tall as the row's other small marks: a frame's hairlines come out of its line.
            let line = (size + 3.5).floor() - if look == Look::Outline { 2. } else { 0. };
            word.text_size(t.text(size)).line_height(t.text(line))
        });
        let root = root.flex().flex_none().items_center().py(if small { px(0.) } else { px(1.) });
        let pill = |root: Div| root.px(if small { t.px(5.) } else { t.u(2.) }).rounded(t.radius(Radius::Full));
        let root = match look {
            Look::Soft => pill(root).bg(tone.soft),
            Look::Solid => pill(root).bg(tone.base),
            Look::Outline => {
                root.px(if small { t.px(4.) } else { t.u(1.5) }).rounded(t.radius(Radius::Sm)).border_1().border_color(tone.edge)
            }
        };
        let root = root.gap(t.u(1.)).children(glyph.map(|path| icon(path, GLYPH, ink)));
        root.child(word).refine_style(&style)
    }
}
