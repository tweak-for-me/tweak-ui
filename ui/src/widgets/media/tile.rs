use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Role as Aria, SharedString, Stateful,
    Window, base::StyledExt, div, prelude::*, px,
};

use super::{Picture, skeleton};
use crate::{
    Radius, Role, Text, tokens,
    widgets::{
        Press, clipped,
        control::{Focus, OnPress, id_of},
        eyebrow,
        forward::{bare, element},
        icon, text,
    },
};

const GROUP: &str = "picture-tile";
/// Between the picture and the words, and between the words' lines.
const GAP: f32 = 7.;
const LINE_GAP: f32 = 2.;
/// The second line holds a picture of 16.
const SECOND: f32 = 18.;

/// A picture with its words under it, one button as a whole: the ring is the picture's alone, the wash under the pointer
/// all of it. Without `on_press` it is a look-only sample.
#[derive(IntoElement)]
pub struct PictureTile {
    picture: Picture,
    title: SharedString,
    aside: Option<SharedString>,
    trailing: Option<AnyElement>,
    second: Option<Second>,
    corner: Option<&'static str>,
    badge: Option<AnyElement>,
    lead: Option<Lead>,
    add: bool,
    selected: bool,
    disabled: bool,
    on_press: Option<OnPress>,
    root: Stateful<Div>,
}

struct Second {
    text: SharedString,
    role: Role,
    glyph: Option<&'static str>,
    picture: Option<Picture>,
}

struct Lead {
    gap: Pixels,
    eyebrow: SharedString,
    detail: Option<SharedString>,
}

pub fn picture_tile(id: impl Into<ElementId>, picture: Picture, title: impl Into<SharedString>) -> PictureTile {
    PictureTile {
        picture,
        title: title.into(),
        aside: None,
        trailing: None,
        second: None,
        corner: None,
        badge: None,
        lead: None,
        add: false,
        selected: false,
        disabled: false,
        on_press: None,
        root: div().id(id),
    }
}

/// A grid's last cell, which adds to it or leads to more: `glyph` in a dashed frame of the other tiles' `ratio`.
pub fn add_tile(id: impl Into<ElementId>, glyph: &'static str, ratio: f32, title: impl Into<SharedString>) -> PictureTile {
    let title = title.into();
    let tile = picture_tile(id, Picture::add(title.clone(), glyph).ratio(ratio), title);
    PictureTile { add: true, ..tile }
}

/// A tile still loading, as tall as one with a note.
pub fn picture_tile_skeleton(ratio: f32, cx: &App) -> Div {
    let t = tokens(cx);
    let bar = |width: f32, height: f32| skeleton(cx).max_w_full().w(t.px(width)).h(t.px(height));
    div().flex().flex_col().gap(t.u(2.)).child(skeleton(cx).w_full().aspect_ratio(ratio)).child(bar(76., 12.)).child(bar(50., 10.))
}

impl PictureTile {
    /// The height under the picture, one for every width: what `Tiles::grid(..).foot(..)` takes. `noted`: with the
    /// second line.
    pub fn foot(noted: bool, cx: &App) -> Pixels {
        let t = tokens(cx);
        t.px(GAP) + t.line(Text::Name) + if noted { t.px(LINE_GAP) + second_line(cx) } else { px(0.) }
    }

    /// A second line in `role`'s tone (neutral: quiet), `glyph` before it.
    pub fn note(mut self, glyph: Option<&'static str>, text: impl Into<SharedString>, role: Role) -> Self {
        self.second = Some(Second { text: text.into(), role, glyph, picture: None });
        self
    }

    /// The second line says whose it is, their picture before the name.
    pub fn by(mut self, picture: Option<Picture>, name: impl Into<SharedString>) -> Self {
        self.second = Some(Second { text: name.into(), role: Role::Neutral, glyph: None, picture });
        self
    }

    /// Quiet words after the title, on its line.
    pub fn aside(mut self, text: impl Into<SharedString>) -> Self {
        self.aside = Some(text.into());
        self
    }

    /// At the end of the title's line.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// One glyph over the picture, at its top right: a favorite.
    pub fn corner(mut self, glyph: &'static str) -> Self {
        self.corner = Some(glyph);
        self
    }

    /// Over the picture, at its bottom left.
    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }

    /// The words beside the picture, for a tile two columns wide (`Tiles::lead`) with `gap` between them: `eyebrow`
    /// over a larger title, `detail` under it.
    pub fn lead(mut self, gap: Pixels, eyebrow: impl Into<SharedString>, detail: Option<SharedString>) -> Self {
        self.lead = Some(Lead { gap, eyebrow: eyebrow.into(), detail });
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Takes no press and no focus, and is read as disabled; the picture alone is dimmed, so its words still read.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

element!(PictureTile, root, stateful);

/// Under the tile's own: a `Reach`'s stop.
impl ParentElement for PictureTile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.root.extend(elements);
    }
}

fn second_line(cx: &App) -> Pixels {
    let t = tokens(cx);
    t.px(SECOND).max(t.line(Text::Hint))
}

impl Second {
    fn draw(self, cx: &App) -> Div {
        let t = tokens(cx);
        let ink = if self.role == Role::Neutral { t.color.text_3 } else { t.color.tone(self.role).ink };
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(second_line(cx))
            .gap(t.u(1.5))
            .children(self.picture.map(|picture| picture.size(16.).decoration()))
            .children(self.glyph.map(|glyph| icon(glyph, 12., ink)))
            .child(clipped("note", Text::Hint, self.text).min_w_0().text_color(ink))
    }
}

impl RenderOnce for PictureTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { picture, title, aside, trailing, second, corner, badge, lead, add, selected, disabled, on_press, mut root } = self;
        let id = id_of(&mut root);
        let (press, focus) = (on_press.filter(|_| !disabled), Focus::of(&mut root));
        let own = window.use_keyed_state((id, "focus"), cx, |_, cx| cx.focus_handle()).read(cx).clone();
        let focus = focus.or(own, press.is_some());
        let lit = !disabled && (selected || add || focus.is_focused(window) && window.last_input_was_keyboard());
        let (root, style) = bare(root);
        let t = tokens(cx);
        let c = t.color;
        let (ink, hover) = (if lit { c.text_1 } else { c.text_2 }, c.text_1);
        let note = second.as_ref().map(|second| second.text.clone());
        let second = second.map(|second| second.draw(cx));
        let corner = corner.map(|glyph| {
            let face = &t.material.pop;
            div()
                .absolute()
                .top(t.px(6.))
                .right(t.px(6.))
                .size(t.px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(t.radius(Radius::Sm))
                .bg(face.fill)
                .border_1()
                .border_color(face.stroke)
                .child(icon(glyph, 12., c.text_1))
        });
        let badge = badge.map(|badge| div().absolute().left(t.px(6.)).bottom(t.px(6.)).child(badge));
        let picture = picture.in_tile(selected, focus.clone()).dimmed(disabled).children(corner).children(badge);
        // Past the tile on every side, so the picture's edge does not touch the wash's.
        let wash =
            div().absolute().inset(-t.px(4.)).rounded(t.radius(Radius::Lg) + t.px(4.)).group_hover(GROUP, move |style| style.bg(c.hover));
        let root = root
            .group(GROUP)
            .relative()
            .flex()
            .min_w_0()
            .when(press.is_some(), |root| root.cursor_pointer().child(wash))
            .when(lead.is_none(), |root| root.flex_col());
        let root = match lead {
            Some(Lead { gap, eyebrow: over, detail }) => root.gap(gap).child(div().flex_1().min_w_0().child(picture)).child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(t.u(2.))
                    .child(eyebrow(over, cx).text_color(c.accent.ink).truncate())
                    .child(text(Text::Lead, title.clone(), cx).text_color(c.text_1).line_clamp(3).text_ellipsis())
                    .children(detail.map(|detail| clipped("detail", Text::Hint, detail).min_w_0().text_color(c.text_2)))
                    .children(second),
            ),
            None => {
                let words = clipped("title", Text::Name, title.clone()).min_w_0().text_color(ink);
                let words = words.when(press.is_some(), |words| words.group_hover(GROUP, move |style| style.text_color(hover)));
                let line = div()
                    .flex()
                    .items_center()
                    .h(t.line(Text::Name))
                    .gap(t.u(2.))
                    .child(words)
                    .children(aside.map(|aside| {
                        // Gives way before the title does.
                        let mut words = clipped("aside", Text::Hint, aside).min_w_0().text_color(c.text_3);
                        words.style().flex_shrink = Some(1000.);
                        words
                    }))
                    .children(trailing.map(|trailing| div().flex_none().ml_auto().child(trailing)));
                root.child(picture)
                    .child(div().flex().flex_col().flex_none().gap(t.px(LINE_GAP)).pt(t.px(GAP)).child(line).children(second))
            }
        };
        let root = root.track_focus(&focus).role(Aria::Button).aria_label(title).aria_toggled(selected.into());
        let root = root.when_some(note, |root, note| root.aria_description(note));
        let root = match press {
            Some(press) => root.on_activate(move |event, window, cx| press(event, window, cx)),
            None => root.keeps_focus().aria_disabled(disabled),
        };
        root.refine_style(&style)
    }
}
