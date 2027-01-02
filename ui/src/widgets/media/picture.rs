use gpui_kit::{
    AnyElement, App, Div, FocusHandle, FontWeight, ImageSource, IntoElement, ObjectFit, Outline, ParentElement, RenderOnce, Role as Aria,
    SharedString, Stateful, Window, base::StyledExt, div, img, prelude::*, px,
};

use crate::{
    Radius, Text, tokens,
    widgets::{
        forward::{bare, element},
        icon,
        text::styled,
    },
};

/// The letter's height to the square's side.
const LETTER: f32 = 0.42;
const DIMMED: f32 = 0.45;

#[derive(Clone, Copy)]
enum Shape {
    Square(f32),
    Ratio(f32),
}

enum Art {
    Image(Option<ImageSource>),
    Drawn(AnyElement),
    /// A glyph in a dashed frame: room for one more.
    Add(&'static str),
}

/// An image in the theme's frame, filling it: a square of 40 px unless told. While it loads the frame is a plain fill;
/// one that is missing or broken is the name's first letter in a square, the name on a cover. Children lie over it.
#[derive(IntoElement)]
pub struct Picture {
    name: SharedString,
    art: Art,
    shape: Shape,
    dimmed: bool,
    decoration: bool,
    /// The role of a cover's name when there is no image.
    caption: Text,
    selected: bool,
    focus: Option<FocusHandle>,
    over: Vec<AnyElement>,
    root: Stateful<Div>,
}

/// `name` says what is pictured, to assistive tech and where there is no image.
pub fn picture(name: impl Into<SharedString>, art: Option<ImageSource>) -> Picture {
    Picture::new(name.into(), Art::Image(art))
}

impl Picture {
    fn new(name: SharedString, art: Art) -> Self {
        Self {
            root: div().id(name.clone()),
            name,
            art,
            shape: Shape::Square(40.),
            dimmed: false,
            decoration: false,
            caption: Text::Hint,
            selected: false,
            focus: None,
            over: Vec::new(),
        }
    }

    pub(super) fn add(name: SharedString, glyph: &'static str) -> Self {
        Self::new(name, Art::Add(glyph))
    }

    /// A tile's: its words are beside it, and the edge and the ring of the whole tile are around it.
    pub(super) fn in_tile(mut self, selected: bool, focus: FocusHandle) -> Self {
        (self.caption, self.selected, self.focus) = (Text::Name, selected, Some(focus));
        self.decoration()
    }

    /// A square of `side` near px, 16 to 64, with the corners of its size.
    pub fn size(mut self, side: f32) -> Self {
        self.shape = Shape::Square(side);
        self
    }

    /// A cover: as wide as its box, `width / height` in shape.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.shape = Shape::Ratio(ratio);
        self
    }

    /// Quiet: what it stands for is off or cannot be used.
    pub fn dimmed(mut self, dimmed: bool) -> Self {
        self.dimmed = dimmed;
        self
    }

    /// `content`, drawn by elements, in place of the image: a miniature.
    pub fn drawn(mut self, content: impl IntoElement) -> Self {
        self.art = Art::Drawn(content.into_any_element());
        self
    }

    /// Its name stands beside it: assistive tech is told it once.
    pub fn decoration(mut self) -> Self {
        self.decoration = true;
        self
    }
}

element!(Picture, root, stateful);

impl ParentElement for Picture {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.over.extend(elements);
    }
}

/// A small square's corners are smaller, so they stay corners.
fn corner(side: f32) -> Radius {
    match side {
        ..32. => Radius::Sm,
        32.0..64. => Radius::Base,
        _ => Radius::Lg,
    }
}

/// The first letter that reads as one.
pub(super) fn letter(name: &str) -> SharedString {
    let first = name.chars().find(|c| c.is_alphanumeric()).or_else(|| name.chars().next());
    first.into_iter().flat_map(char::to_uppercase).collect::<String>().into()
}

// Only a failed or absent picture needs a letter or a text style.
#[derive(Clone, IntoElement)]
struct Missing {
    shape: Shape,
    caption: Text,
    name: SharedString,
}

impl RenderOnce for Missing {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = tokens(cx);
        let word = match self.shape {
            Shape::Square(side) => styled(div(), Text::Tag, t)
                .text_size(t.px((side * LETTER).round()))
                .font_weight(FontWeight::BOLD)
                .letter_spacing(0.)
                .child(letter(&self.name)),
            Shape::Ratio(_) => styled(div(), self.caption, t).p(t.u(2.)).child(self.name),
        };
        div().absolute().inset_0().flex().items_center().justify_center().overflow_hidden().child(word.w_full().text_center())
    }
}

impl RenderOnce for Picture {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { name, art, shape, dimmed, decoration, caption, selected, focus, over, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let c = t.color;
        let (root, radius) = match shape {
            Shape::Square(side) => {
                let least = if side < 20. { t.px(3.) } else { t.px(side / 2.) };
                (root.size(t.px(side)), t.radius(corner(side)).min(least))
            }
            Shape::Ratio(ratio) => (root.w_full().aspect_ratio(ratio), t.radius(Radius::Lg)),
        };
        let missing = Missing { shape, caption, name: name.clone() };
        let edge = if selected { px(2.) } else { px(1.) };
        let inside = (radius - edge).max(px(0.));
        let add = matches!(art, Art::Add(_));
        let root = match art {
            // Its picture's clear parts show the frame, so the letters come only in place of one that fails.
            Art::Image(Some(source)) => {
                let image = img(source).absolute().inset_0().size_full().object_fit(ObjectFit::Cover).rounded(inside);
                root.child(image.with_fallback(move || missing.clone().into_any_element()))
            }
            Art::Image(None) => root.child(missing),
            Art::Drawn(content) => root.child(div().absolute().inset_0().rounded(inside).overflow_hidden().child(content)),
            Art::Add(glyph) => root.flex().items_center().justify_center().child(icon(glyph, 20., c.text_2)),
        };
        root.relative()
            .flex_none()
            .overflow_hidden()
            .rounded(radius)
            .border(edge)
            .map(|root| match (selected, add) {
                (true, _) => root.border_color(c.accent.base),
                (_, true) => root.border_dashed().border_color(c.stroke_3),
                _ => root.border_color(c.stroke_2),
            })
            // Opaque: a filled pick under it would wash out the letter and an icon's clear parts.
            .when(!add, |root| root.bg(t.stage.base.blend(c.neutral.soft)))
            .text_color(c.text_3)
            .when(dimmed, |root| root.opacity(DIMMED))
            .when(!decoration, |root| root.role(Aria::Image).aria_label(name))
            .when_some(focus, |root, focus| {
                root.focus_outline_of(&focus, Outline { color: c.accent.base, width: t.px(3.), offset: t.px(3.) })
            })
            .children(over)
            .refine_style(&style)
    }
}
