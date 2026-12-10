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

/// A small tag in a role's wash; `outline` frames it instead, a state some value is in ("synced"), where a wash would
/// read as a button. Neutral speaks softer than the page's text.
#[derive(IntoElement)]
pub struct Badge {
    content: SharedString,
    role: Role,
    /// Framed, with a glyph before the word when given.
    outline: Option<Option<&'static str>>,
    small: bool,
    root: Div,
}

pub fn badge(content: impl Into<SharedString>, role: Role) -> Badge {
    Badge { content: content.into(), role, outline: None, small: false, root: div() }
}

impl Badge {
    /// A hairline frame in the role's edge, `glyph` (an svg of the app's assets) before the word.
    pub fn outline(mut self, glyph: Option<&'static str>) -> Self {
        self.outline = Some(glyph);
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
        let Self { content, role, outline, small, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let tone = t.color.tone(role);
        let ink = match (role, outline) {
            (Role::Neutral, None) => t.color.text_2,
            (Role::Neutral, Some(_)) => t.color.text_3,
            _ => tone.ink,
        };
        let word = text(Text::Tag, content, cx).text_color(ink).when(small, |word| {
            let size = t.character.of_text(Text::Tag).size - 1.;
            // As tall as the row's other small marks: a frame's hairlines come out of its line.
            let line = (size + 3.5).floor() - if outline.is_some() { 2. } else { 0. };
            word.text_size(t.text(size)).line_height(t.text(line))
        });
        let root = root.flex().flex_none().items_center().py(if small { px(0.) } else { px(1.) });
        let root = match outline {
            None => root.px(if small { px(5.) } else { t.u(2.) }).rounded(t.radius(Radius::Full)).bg(tone.soft),
            Some(glyph) => root
                .gap(t.u(1.))
                .px(if small { px(4.) } else { t.u(1.5) })
                .rounded(t.radius(Radius::Sm))
                .border_1()
                .border_color(tone.edge)
                .children(glyph.map(|path| icon(path, GLYPH, ink))),
        };
        root.child(word).refine_style(&style)
    }
}
