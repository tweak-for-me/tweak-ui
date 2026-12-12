use std::rc::Rc;

use gpui_kit::base::StyledExt;
use gpui_kit::{App, Div, ElementId, Hsla, Pixels, Role as Aria, SharedString, Stateful, Window, div, prelude::*, px};

use super::choice::{cell, cell_box, sized};
use crate::{
    Radius, Text, Tokens, tokens,
    widgets::{
        Handler, Size,
        control::{control, ring},
        forward::{bare, element},
        icon, roving,
        text::styled,
        tip::{WithTip, tip},
    },
};

const SIDE: f32 = 16.;
/// A picked mark's edge: what is left inside reads as its dot.
const PICKED_EDGE: f32 = 5.;
const GLYPH: f32 = 12.;

/// How a radio group is drawn; its keys and focus are one for all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioLook {
    /// Labeled circles, one under another or side by side (`.horizontal()`).
    #[default]
    Circles,
    /// A track of cells. The pick takes the accent's wash in a well, or its solid fill in a hairline frame.
    Segmented,
    /// A row per option, its mark before its label and hint (`hints`), a hairline under each: a dialog's choice.
    Rows,
}

/// One of a few options, a radio group: one tab stop, at the current option; the arrows, Home and End pick. An option's
/// label is its identity.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    options: Vec<SharedString>,
    current: usize,
    look: RadioLook,
    size: Option<Size>,
    horizontal: bool,
    divided: bool,
    icons: Vec<&'static str>,
    hints: Vec<SharedString>,
    on_pick: Handler<usize>,
    root: Stateful<Div>,
}

pub fn radio_group(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    options: impl IntoIterator<Item = impl Into<SharedString>>,
    current: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> RadioGroup {
    let options = options.into_iter().map(Into::into).collect();
    let id = id.into();
    let root = div().id(id.clone()).role(Aria::RadioGroup).aria_label(name);
    RadioGroup {
        root,
        id,
        options,
        current,
        look: RadioLook::default(),
        size: None,
        horizontal: false,
        divided: false,
        icons: Vec::new(),
        hints: Vec::new(),
        on_pick: Rc::new(on_pick),
    }
}

/// A `radio_group` drawn as `RadioLook::Segmented`.
pub fn segmented(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    options: impl IntoIterator<Item = impl Into<SharedString>>,
    current: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> RadioGroup {
    radio_group(id, name, options, current, on_pick).look(RadioLook::Segmented)
}

impl RadioGroup {
    pub fn look(mut self, look: RadioLook) -> Self {
        self.look = look;
        self
    }

    /// The track's height, a control's at `size`, for a row of controls; else the compact one.
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Circles side by side, not one under another; cells always are.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// A hairline between the cells of a track in a frame (where the style picks solid); the well's cells have a gap.
    pub fn divided(mut self) -> Self {
        self.divided = true;
        self
    }

    /// Segmented: each cell draws its glyph (an svg of the app's assets), in option order; its label stays its name and
    /// shows as its tip.
    pub fn icons(mut self, paths: impl IntoIterator<Item = &'static str>) -> Self {
        self.icons = paths.into_iter().collect();
        self
    }

    /// Rows: a line under each option's label, in option order.
    pub fn hints(mut self, hints: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.hints = hints.into_iter().map(Into::into).collect();
        self
    }
}

element!(RadioGroup, root, stateful);

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, options, current, look, size, horizontal, divided, icons, hints, on_pick, root } = self;
        let (root, style) = bare(root);
        let handles = roving::stops(id, options.iter().cloned().map(ElementId::from), Some(current), window, cx);
        let t = tokens(cx);
        let (height, least) = sized(size, t);
        let items = options.into_iter().zip(&handles).enumerate().map(|(index, (option, handle))| {
            let picked = index == current;
            let glyph = icons.get(index).copied().filter(|_| look == RadioLook::Segmented);
            let hint = hints.get(index).filter(|_| look == RadioLook::Rows);
            let item = match look {
                RadioLook::Circles => circle(&option, picked, t),
                RadioLook::Segmented => {
                    let line = divided && index > 0 && t.character.solid_pick;
                    segment(&option, glyph, picked, least, t).when(line, |cell| cell.border_l_1().border_color(t.color.stroke_1))
                }
                RadioLook::Rows => row(&option, hint, picked, t),
            };
            let item = control(item.id(option.clone()), Aria::RadioButton, option.clone(), cx).aria_toggled(picked.into());
            // Rows touch: the ring stays inside its own, and the hint is said with the label.
            let item = if look == RadioLook::Rows { ring(item, true, cx) } else { item };
            let item = item.when_some(hint.cloned(), |item, hint| item.aria_description(hint));
            let item = roving::pick_item(item, handle, index, &on_pick);
            match glyph {
                Some(_) => item.tip(tip(option)).into_any_element(),
                None => item.into_any_element(),
            }
        });
        let group = match look {
            RadioLook::Circles if horizontal => root.flex().gap(t.u(5.)),
            RadioLook::Circles => root.flex().flex_col().gap(t.u(2.)),
            RadioLook::Segmented => track(root, height, t),
            RadioLook::Rows => root.flex().flex_col(),
        };
        roving::pick_keys(group.refine_style(&style).children(items), handles, on_pick)
    }
}

/// An option's mark: the theme's full radius (square where corners are square), a thick accent edge while picked.
fn mark(picked: bool, t: &Tokens) -> Div {
    let c = t.color;
    let mark = div().size(px(SIDE)).flex_none().rounded(t.radius(Radius::Full));
    match picked {
        true => mark.border(px(PICKED_EDGE)).border_color(c.accent.base),
        false => mark.border_1().border_color(c.stroke_3),
    }
}

/// An option as its mark and label.
fn circle(option: &SharedString, picked: bool, t: &Tokens) -> Div {
    let c = t.color;
    styled(div(), Text::Label, t)
        .flex()
        .items_center()
        .gap(t.u(2.5))
        .py(px(2.))
        .rounded(t.radius(Radius::Sm))
        .cursor_pointer()
        .text_color(if picked { c.text_1 } else { c.text_2 })
        .when(!picked, |row| row.hover(move |style| style.text_color(c.text_1)))
        .child(mark(picked, t))
        .child(option.clone())
}

/// An option as a dialog's row: its mark, its label over its hint, a hairline under; the mark lights under the pointer.
fn row(option: &SharedString, hint: Option<&SharedString>, picked: bool, t: &Tokens) -> Div {
    let c = t.color;
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(2.))
        .child(styled(div(), Text::Name, t).text_color(c.text_1).child(option.clone()))
        .children(hint.map(|hint| styled(div(), Text::Hint, t).text_color(c.text_3).child(hint.clone())));
    let mark = mark(picked, t).when(!picked, |mark| mark.group_hover(option.clone(), move |style| style.border_color(c.text_3)));
    div()
        .group(option.clone())
        .flex()
        .items_center()
        .gap(t.u(3.))
        .min_h(px(48.))
        .py(t.u(2.))
        .border_b_1()
        .border_color(c.stroke_1)
        .cursor_pointer()
        .child(mark)
        .child(words)
}

/// A cell of the track, as tall as it: its label, or its glyph when given, lit under the pointer while not picked.
fn segment(option: &SharedString, glyph: Option<&'static str>, picked: bool, least: Pixels, t: &Tokens) -> Div {
    let c = t.color;
    let (lit, rest) = inks(picked, t);
    let cell = match glyph {
        None => cell(option.clone(), lit, rest, t).when(!picked, |cell| cell.hover(move |style| style.text_color(c.text_1))),
        Some(path) => {
            // An icon takes no color from its parent: it lights with the cell, as a label would.
            let mark = icon(path, GLYPH, lit.map_or(rest, |(_, ink)| ink))
                .when(!picked, |mark| mark.group_hover(option.clone(), move |style| style.text_color(c.text_1)));
            cell_box(div().group(option.clone()), lit.map(|(fill, _)| fill), t).px(t.u(1.5)).child(mark)
        }
    };
    cell.flex_grow(1.).min_w(least).h_full().cursor_pointer()
}

/// A cell's fill and ink while picked, and its ink at rest.
fn inks(picked: bool, t: &Tokens) -> (Option<(Hsla, Hsla)>, Hsla) {
    let c = t.color;
    let solid = t.character.solid_pick;
    let lit = picked.then_some(if solid { (c.accent.base, c.accent.fg) } else { (c.accent.soft, c.accent.ink) });
    (lit, if solid { c.text_3 } else { c.text_2 })
}

/// The cells' row: a hairline frame for a solid pick, else a well.
fn track(root: Stateful<Div>, height: Pixels, t: &Tokens) -> Stateful<Div> {
    let c = t.color;
    let track = root.flex().h(height).rounded(t.radius(Radius::Base));
    if t.character.solid_pick {
        track.border_1().border_color(c.stroke_2)
    } else {
        // The hover wash reads on every surface.
        track.p(px(3.)).gap(px(2.)).bg(c.hover)
    }
}
