use std::ops::Range;

use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Role as Aria, SharedString, Stateful, Window,
    base::StyledExt, div, prelude::*, relative,
};

use super::{Picture, skeleton};
use crate::{
    Text, tokens,
    widgets::{
        clipped, control,
        forward::{bare, element},
        menu::washed,
    },
};

const HEIGHT: f32 = 72.;
const PICTURE: f32 = 40.;
const LINE_GAP: f32 = 2.;
/// The third line holds a badge.
const THIRD: f32 = 18.;

/// A row of a `long_list` of things with a picture: a title, a line of text and a line about it, each cut with an
/// ellipsis, so every row of one list is as tall whatever it says. The list answers its press.
#[derive(IntoElement)]
pub struct MediaRow {
    picture: Picture,
    title: SharedString,
    text: SharedString,
    meta: SharedString,
    highlights: [Option<Range<usize>>; 3],
    trailing: Option<AnyElement>,
    selected: bool,
    root: Stateful<Div>,
}

pub fn media_row(
    id: impl Into<ElementId>,
    picture: Picture,
    title: impl Into<SharedString>,
    text: impl Into<SharedString>,
    meta: impl Into<SharedString>,
) -> MediaRow {
    MediaRow {
        picture,
        title: title.into(),
        text: text.into(),
        meta: meta.into(),
        highlights: Default::default(),
        trailing: None,
        selected: false,
        root: div().id(id),
    }
}

impl MediaRow {
    /// A matching byte range in the title, text and metadata, respectively.
    pub fn highlights(mut self, ranges: [Option<Range<usize>>; 3]) -> Self {
        self.highlights = ranges;
        self
    }

    /// At the end of the third line: what state it is in.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

element!(MediaRow, root, stateful);

// The list's pitch never changes. At the largest text sizes only the leading tightens.
fn line_height(role: Text, cx: &App) -> Pixels {
    let t = tokens(cx);
    t.line(role).min(t.px((HEIGHT - 2. * LINE_GAP) / 3.).floor())
}

fn face<E: Styled>(row: E, cx: &App) -> E {
    let t = tokens(cx);
    row.flex().flex_none().items_center().w_full().h(t.px(HEIGHT)).gap(t.u(3.)).pl(t.u(3.)).pr(t.u(3.5))
}

/// A row still loading, `at` in its list: their bars differ in length.
pub fn media_row_skeleton(at: usize, cx: &App) -> Div {
    const BARS: [(f32, f32); 6] = [(0.46, 0.82), (0.6, 0.74), (0.38, 0.9), (0.52, 0.7), (0.64, 0.86), (0.42, 0.78)];
    let t = tokens(cx);
    let (title, text) = BARS[at % BARS.len()];
    let bars = div().flex().flex_col().flex_1().gap(t.u(2.));
    let bars = bars.child(skeleton(cx).h(t.px(10.)).w(relative(title))).child(skeleton(cx).h(t.px(8.)).w(relative(text)));
    face(div(), cx).child(skeleton(cx).size(t.px(PICTURE))).child(bars)
}

impl RenderOnce for MediaRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { picture, title, text, meta, highlights, trailing, selected, mut root } = self;
        let own_hover = root.interactivity().has_hover();
        let (root, style) = bare(root);
        let t = tokens(cx);
        let c = t.color;
        let line = |id: &'static str, role, text, ink| clipped(id, role, text).min_w_0().line_height(line_height(role, cx)).text_color(ink);
        let [in_title, in_text, in_meta] = highlights;
        let last = div()
            .flex()
            .items_center()
            .justify_between()
            .h(t.px(THIRD).max(line_height(Text::Hint, cx)))
            .gap(t.u(2.))
            .child(line("meta", Text::Hint, meta, c.text_3).when_some(in_meta, |line, range| line.highlight(range)))
            .children(trailing.map(|trailing| div().flex_none().child(trailing)));
        let words = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(t.px(LINE_GAP))
            .child(line("title", Text::Name, title.clone(), c.text_1).when_some(in_title, |line, range| line.highlight(range)))
            .child(line("text", Text::Hint, text, c.text_2).when_some(in_text, |line, range| line.highlight(range)))
            .child(last);
        control(washed(face(root, cx), selected, own_hover, cx), Aria::ListBoxOption, title, cx)
            .aria_selected(selected)
            .child(picture.size(PICTURE).decoration())
            .child(words)
            .refine_style(&style)
    }
}
