use std::rc::Rc;

use gpui_kit::base::StyledExt;
use gpui_kit::{
    AnyElement, App, Axis, BorderStyle, Div, ElementId, Hsla, MouseButton, Pixels, Role as Aria, SharedString, Stateful, Window, div,
    prelude::*, px, quad, relative,
};

use super::choice::{cell_box, labelled, sized};
use crate::{
    Radius, Text, Tokens,
    motion::mix,
    tokens,
    widgets::{
        Handler, Size,
        control::{DISABLED, control, ring},
        forward::{bare, element},
        icon,
        mark::Mark,
        roving,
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
    /// A row per option, its mark before its label and hint (`hints`), a hairline under each: a dialog's choice. In a card,
    /// `divided`.
    Rows,
    /// A picture (`pictures`) over each option's label, so many in a row.
    Tiles(u16),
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
    pictures: Vec<AnyElement>,
    leads: Vec<Option<AnyElement>>,
    trailing: Vec<Option<AnyElement>>,
    disabled: bool,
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
        pictures: Vec::new(),
        leads: Vec::new(),
        trailing: Vec::new(),
        disabled: false,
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

    /// A hairline between the cells of a track in a frame (where the style picks solid), the well's cells have a gap; between
    /// rows, with none under the last.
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

    /// Segments and rows: what stands before each option's label, in option order, for those that have it: a picture of 16
    /// px in a segment, of 20 in a row.
    pub fn leads(mut self, leads: impl IntoIterator<Item = Option<impl IntoElement>>) -> Self {
        self.leads = slots(leads);
        self
    }

    /// Rows: what each has at its end, in option order: words, a badge, or a control, whose press is not the option's.
    pub fn trailing(mut self, trailing: impl IntoIterator<Item = Option<impl IntoElement>>) -> Self {
        self.trailing = slots(trailing);
        self
    }

    /// Takes no pick and no focus, and is read as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Tiles: what each shows over its label, in option order; it rounds its own upper corners.
    pub fn pictures(mut self, pictures: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.pictures = pictures.into_iter().map(IntoElement::into_any_element).collect();
        self
    }
}

element!(RadioGroup, root, stateful);

fn slots(elements: impl IntoIterator<Item = Option<impl IntoElement>>) -> Vec<Option<AnyElement>> {
    elements.into_iter().map(|element| element.map(IntoElement::into_any_element)).collect()
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            options,
            current,
            look,
            size,
            horizontal,
            divided,
            icons,
            hints,
            pictures,
            leads,
            trailing,
            disabled,
            on_pick,
            root,
        } = self;
        let (root, style) = bare(root);
        let across = matches!(look, RadioLook::Segmented | RadioLook::Tiles(_)) || (look == RadioLook::Circles && horizontal);
        let axis = if across { Axis::Horizontal } else { Axis::Vertical };
        let mark = Mark::of(&id, current, options.len(), axis, window, cx);
        let handles = roving::stops(id, options.iter().cloned().map(ElementId::from), Some(current), window, cx);
        let t = tokens(cx);
        let (height, least) = sized(size, t);
        let solid = t.character.solid_pick;
        let (mut pictures, mut leads, mut trailing) = (pictures.into_iter(), leads.into_iter(), trailing.into_iter());
        let count = options.len();
        let items = options.into_iter().zip(&handles).enumerate().map(|(index, (option, handle))| {
            let picked = index == current;
            let glyph = icons.get(index).copied().filter(|_| look == RadioLook::Segmented);
            let hint = hints.get(index).filter(|_| look == RadioLook::Rows);
            let item = match look {
                RadioLook::Segmented => {
                    let line = divided && index > 0 && solid;
                    let cell = segment(&option, glyph, leads.next().flatten(), mark.covers(index), least, t);
                    mark.item(index, cell.when(line, |cell| cell.border_l_1().border_color(t.color.stroke_1)))
                }
                RadioLook::Rows => row(&option, hint, socket(&mark, index, Some(&option), t), leads.next().flatten(), t)
                    .when(!divided || index + 1 < count, |row| row.border_b_1().border_color(t.color.stroke_1))
                    .children(trailing.next().flatten().map(beside)),
                RadioLook::Tiles(_) => mark.item(index, tile(&option, pictures.next(), mark.covers(index), t)),
                RadioLook::Circles => circle(&option, picked, mark.covers(index), socket(&mark, index, None, t), t),
            };
            let item = control(item.id(option.clone()), Aria::RadioButton, option.clone(), cx).aria_toggled(picked.into());
            // Rows touch: the ring stays inside its own, and the hint is said with the label.
            let item = if look == RadioLook::Rows { ring(item, true, cx) } else { item };
            let item = item.when_some(hint.cloned(), |item, hint| item.aria_description(hint));
            let item = if disabled { item.cursor_default().no_hover() } else { roving::pick_item(item, handle, index, &on_pick) };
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
            RadioLook::Tiles(columns) => root.grid().grid_cols(columns).gap(t.u(1.5)),
        };
        let shown = match look {
            RadioLook::Segmented => filled(&mark, t).into_any_element(),
            RadioLook::Tiles(_) => framed(&mark, t).into_any_element(),
            RadioLook::Circles | RadioLook::Rows => dot(&mark, t).into_any_element(),
        };
        let group = group.refine_style(&style).child(shown).children(items);
        if disabled {
            group.opacity(DISABLED).aria_disabled(true).into_any_element()
        } else {
            roving::pick_keys(group, handles, on_pick).into_any_element()
        }
    }
}

/// The mark of cells: the picked one's fill, thinner on its way where there is a well around it.
fn filled(mark: &Mark, t: &Tokens) -> impl IntoElement {
    let radius = t.radius(Radius::Sm);
    let (color, thinner) = if t.character.solid_pick { (t.color.accent.base, 0.) } else { (t.color.accent.soft, 1.5) };
    mark.drawn(t.px(thinner), move |at| quad(at, radius, color, px(0.), color, BorderStyle::Solid))
}

/// The mark of tiles: the picked one's wash and edge.
fn framed(mark: &Mark, t: &Tokens) -> impl IntoElement {
    let (radius, accent) = (t.radius(Radius::Base), t.color.accent);
    // Over the tile's own edge, which its box leaves out.
    mark.drawn(px(0.), move |at| quad(at.dilate(px(1.)), radius, accent.soft, px(1.), accent.edge, BorderStyle::Solid))
}

/// The mark of circles: a thick accent edge, which closes up and draws out to a thread on its way.
fn dot(mark: &Mark, t: &Tokens) -> impl IntoElement {
    let (radius, accent) = (t.radius(Radius::Full), t.color.accent.base);
    let closed = accent.opacity((mark.stretch() * 4.).min(1.));
    let edge = t.px(PICKED_EDGE);
    mark.drawn(t.px(SIDE * 0.36), move |at| {
        let edge = edge.min(at.size.width.min(at.size.height) / 2.);
        quad(at, radius, closed, edge, accent, BorderStyle::Solid)
    })
}

/// Where option `at`'s mark sits: a hairline in the theme's full radius (square where corners are square), gone under it,
/// lit with the group `lit` under the pointer.
fn socket(mark: &Mark, at: usize, lit: Option<&SharedString>, t: &Tokens) -> Div {
    let c = t.color;
    let bare = 1. - mark.covers(at);
    let line = div().size_full().rounded(t.radius(Radius::Full)).border_1().border_color(c.stroke_3.opacity(bare));
    let line = line.when_some(lit.cloned(), |line, group| line.group_hover(group, move |style| style.border_color(c.text_3.opacity(bare))));
    mark.item(at, div().size(t.px(SIDE)).flex_none()).child(line)
}

/// An option as its mark and label.
fn circle(option: &SharedString, picked: bool, covered: f32, socket: Div, t: &Tokens) -> Div {
    let c = t.color;
    styled(div(), Text::Label, t)
        .flex()
        .items_center()
        .gap(t.u(2.5))
        .py(t.px(2.))
        .rounded(t.radius(Radius::Sm))
        .cursor_pointer()
        .text_color(mix(c.text_2, c.text_1, covered))
        .when(!picked, |row| row.hover(move |style| style.text_color(c.text_1)))
        .child(socket)
        .child(option.clone())
}

/// An option as a dialog's row: its mark, what leads it, its label over its hint.
fn row(option: &SharedString, hint: Option<&SharedString>, socket: Div, lead: Option<AnyElement>, t: &Tokens) -> Div {
    let c = t.color;
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(t.px(2.))
        .child(styled(div(), Text::Name, t).text_color(c.text_1).child(option.clone()))
        .children(hint.map(|hint| styled(div(), Text::Hint, t).text_color(c.text_3).child(hint.clone())));
    div()
        .group(option.clone())
        .flex()
        .items_center()
        .gap(t.u(3.))
        .min_h(t.px(48.))
        .py(t.u(2.))
        .cursor_pointer()
        .child(socket)
        .children(lead)
        .child(words)
}

/// What a row has at its end. A control in it prevents the default as it takes the focus: its press ends here, and one on
/// words is the row's.
fn beside(element: AnyElement) -> Div {
    div().flex_none().max_w(relative(0.5)).child(element).on_mouse_down(MouseButton::Left, |_, window, cx| {
        if window.default_prevented() {
            cx.stop_propagation();
        }
    })
}

/// An option as its picture, up to its edges, over its label.
fn tile(option: &SharedString, picture: Option<AnyElement>, covered: f32, t: &Tokens) -> Div {
    let c = t.color;
    let edge = move |color: Hsla| color.opacity(1. - covered);
    styled(div(), Text::Hint, t)
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .rounded(t.radius(Radius::Base))
        .border_1()
        .border_color(edge(c.stroke_2))
        .cursor_pointer()
        .text_color(mix(c.text_2, c.text_1, covered))
        .hover(move |style| style.border_color(edge(c.text_3)).text_color(c.text_1))
        .children(picture)
        .child(div().max_w_full().px(t.u(1.)).py(t.u(1.)).truncate().child(option.clone()))
}

/// A cell of the track, as tall as it: its label after what leads it, or its glyph when given, lit under the pointer;
/// `covered`, how much of it is under the mark.
fn segment(option: &SharedString, glyph: Option<&'static str>, lead: Option<AnyElement>, covered: f32, least: Pixels, t: &Tokens) -> Div {
    let c = t.color;
    let (rest, lit) = if t.character.solid_pick { (c.text_3, c.accent.fg) } else { (c.text_2, c.accent.ink) };
    let (ink, hovered) = (mix(rest, lit, covered), mix(c.text_1, lit, covered));
    let cell = match glyph {
        None => labelled(option.clone(), lead, ink, t).hover(move |style| style.text_color(hovered)),
        Some(path) => {
            // An icon takes no color from its parent: it lights with the cell, as a label would.
            let mark = icon(path, GLYPH, ink).group_hover(option.clone(), move |style| style.text_color(hovered));
            cell_box(div().group(option.clone())).px(t.u(1.5)).child(mark)
        }
    };
    cell.flex_grow(1.).min_w(least).h_full().cursor_pointer()
}

/// The cells' row: a hairline frame for a solid pick, else a well.
fn track(root: Stateful<Div>, height: Pixels, t: &Tokens) -> Stateful<Div> {
    let c = t.color;
    let track = root.flex().h(height).rounded(t.radius(Radius::Base));
    if t.character.solid_pick {
        track.border_1().border_color(c.stroke_2)
    } else {
        // The hover wash reads on every surface.
        track.p(t.px(3.)).gap(t.px(2.)).bg(c.hover)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;
    use crate::{
        Role,
        testing::{click, press, sample},
        widgets::{Press, Variant, button},
    };

    #[test]
    fn a_rows_end_is_the_options_but_for_a_control_in_it() {
        let (picks, pressed) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(0)));
        let (into, presses) = (picks.clone(), pressed.clone());
        let (mut cx, window, _) = sample(300., move |_, cx| {
            let (into, presses) = (into.clone(), presses.clone());
            let end =
                button("end", "End", Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(move |_, _, _| presses.set(presses.get() + 1));
            radio_group("rows", "Pick", ["A", "B"], 0, move |at, _, _| into.borrow_mut().push(at))
                .look(RadioLook::Rows)
                .trailing([Some(div().size(px(20.)).into_any_element()), Some(end.into_any_element())])
                .into_any_element()
        });
        click(&mut cx, window, 290., 48. + 24.);
        assert_eq!((picks.borrow().len(), pressed.get()), (0, 1), "a button's press is its own");
        click(&mut cx, window, 290., 24.);
        click(&mut cx, window, 120., 48. + 24.);
        assert_eq!((&*picks.borrow(), pressed.get()), (&vec![0, 1], 1));
    }

    #[test]
    fn a_disabled_group_takes_no_press_and_no_stop() {
        let picks = Rc::new(Cell::new(0));
        let seen = picks.clone();
        let (mut cx, window, _) = sample(300., move |_, _| {
            let seen = seen.clone();
            radio_group("rows", "Pick", ["A", "B"], 0, move |_, _, _| seen.set(seen.get() + 1)).disabled(true).into_any_element()
        });
        click(&mut cx, window, 20., 30.);
        press(&mut cx, window, "tab down");
        assert_eq!(picks.get(), 0);
    }
}
