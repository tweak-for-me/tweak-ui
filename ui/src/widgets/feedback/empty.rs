use gpui_kit::{AnyElement, App, Div, IntoElement, SharedString, Window, base::StyledExt, div, prelude::*};

use crate::{
    Radius, Role, Text, tokens,
    widgets::{
        forward::{bare, element},
        icon,
        text::{text, tile},
    },
};

const TILE: f32 = 44.;
const GLYPH: f32 = 20.;

/// What a list or a view says when it has nothing: a glyph in a tile, a title, and what would change it.
#[derive(IntoElement)]
pub struct Empty {
    glyph: &'static str,
    title: SharedString,
    text: Option<SharedString>,
    actions: Vec<AnyElement>,
    root: Div,
}

/// `glyph`: an svg of the app's assets.
pub fn empty(glyph: &'static str, title: impl Into<SharedString>) -> Empty {
    Empty { glyph, title: title.into(), text: None, actions: Vec::new(), root: div() }
}

impl Empty {
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// A button under the words; a second call adds one beside it.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

element!(Empty, root);

impl RenderOnce for Empty {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { glyph, title, text: words, actions, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let c = t.color;
        let mark = tile(Role::Neutral, TILE, cx).rounded(t.radius(Radius::Lg)).mb(t.u(0.5)).child(icon(glyph, GLYPH, c.text_2));
        let (heading, body, width, gap, extra) =
            if gpui_kit::zoom() == crate::FAR { (Text::Lead, Text::Body, 400., 3., 2.) } else { (Text::Group, Text::Hint, 420., 2., 1.) };
        let steps = || div().flex().flex_wrap().justify_center().gap(t.u(gap)).pt(t.u(extra));
        root.flex()
            .flex_col()
            .items_center()
            .text_center()
            .gap(t.u(gap))
            .py(t.px(6.))
            .child(mark)
            .child(text(heading, title, cx).max_w_full().text_color(c.text_1))
            .children(words.map(|words| text(body, words, cx).max_w(t.px(width)).text_color(c.text_2)))
            .when(!actions.is_empty(), |empty| empty.child(steps().children(actions)))
            .refine_style(&style)
    }
}
