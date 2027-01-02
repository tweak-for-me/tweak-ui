//! Chips in one line: those that fit, and the rest in a menu after them.

use std::{mem, rc::Rc};

use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Role as Aria, SharedString, Stateful, Style, Styled, Toggled, Window, base::StyledExt, div, point, prelude::*, px, relative, size,
};

use crate::{
    tokens,
    widgets::{
        Handler, Item, Menu, Size, Variant,
        button::glyph::CHEVRON_DOWN,
        control::Press,
        forward::{bare, element},
        icon, pressable, toggle_look,
    },
};

const GLYPH: f32 = 12.;
/// Between chips, in the style's units.
const GAP: f32 = 1.5;

/// An independent pick, small: a filter. `glyph`, an svg of the app's assets, before its name. The caller adds `on_press`.
pub fn chip(id: impl Into<ElementId>, name: impl Into<SharedString>, glyph: Option<&'static str>, on: bool, cx: &App) -> Stateful<Div> {
    let name = name.into();
    face(id, name.clone(), on, cx)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .when_some(glyph, |face, path| face.child(icon(path, GLYPH, ink(on, cx))))
        .child(name)
}

fn ink(on: bool, cx: &App) -> gpui_kit::Hsla {
    let c = tokens(cx).color;
    if on { c.accent.ink } else { c.text_2 }
}

fn face(id: impl Into<ElementId>, name: SharedString, on: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let (_, role) = toggle_look(on);
    let (fill, lifted) = (t.color.accent.soft, t.color.accent.soft_hover);
    pressable(id, name, Variant::Outline, role, Size::Sm, cx)
        .px(t.u(2.5))
        .gap(t.u(1.5))
        .when(on, |face| face.bg(fill).no_hover().hover(move |style| style.bg(lifted)))
}

/// Names the menu of those with no room, by how many they are.
type More = Rc<dyn Fn(usize, &App) -> SharedString>;

/// `chip`s in one line as wide as its box. Those with no room go to a menu under the last of them, which is lit while one
/// of them is on.
#[derive(IntoElement)]
pub struct ChipRow {
    chips: Vec<(SharedString, bool)>,
    more: More,
    on_press: Handler<usize>,
    root: Stateful<Div>,
}

/// `chips`: each one's name and whether it is on. `more` names the menu of those with no room by how many they are;
/// `on_press` gets the one pressed, in the line or in the menu.
pub fn chip_row(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    chips: impl IntoIterator<Item = (impl Into<SharedString>, bool)>,
    more: impl Fn(usize, &App) -> SharedString + 'static,
    on_press: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> ChipRow {
    ChipRow {
        chips: chips.into_iter().map(|(name, on)| (name.into(), on)).collect(),
        more: Rc::new(more),
        on_press: Rc::new(on_press),
        root: div().id(id).role(Aria::Group).aria_label(name),
    }
}

element!(ChipRow, root, stateful);

impl RenderOnce for ChipRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { chips, more, on_press, root } = self;
        let (root, style) = bare(root);
        let height = px(tokens(cx).character.controls[Size::Sm as usize].height);
        root.w_full().min_w_0().h(height).refine_style(&style).child(Line { chips, more, on_press })
    }
}

/// Measures its chips before it places them: the line is right on the first frame.
struct Line {
    chips: Vec<(SharedString, bool)>,
    more: More,
    on_press: Handler<usize>,
}

impl Line {
    fn chip(&self, at: usize, cx: &App) -> AnyElement {
        let ((name, on), on_press) = (self.chips[at].clone(), self.on_press.clone());
        chip(at, name, None, on, cx).on_press(move |_, window, cx| on_press(at, window, cx)).into_any_element()
    }

    fn button(name: SharedString, on: bool, cx: &App) -> Stateful<Div> {
        face("more", name.clone(), on, cx).child(name).child(icon(CHEVRON_DOWN, GLYPH, ink(on, cx)))
    }

    fn menu(&mut self, shown: usize, name: SharedString) -> AnyElement {
        let on_press = self.on_press.clone();
        let chips = mem::take(&mut self.chips);
        let on = chips[shown..].iter().any(|(_, on)| *on);
        let items = move |_: &App| {
            chips.into_iter().enumerate().skip(shown).map(move |(at, (name, on))| {
                let on_press = on_press.clone();
                Item::new(name).checked(on).on_pick(move |window, cx| on_press(at, window, cx))
            })
        };
        Menu::new(name.clone(), move |_, cx| Self::button(name.clone(), on, cx), items).into_any_element()
    }
}

impl Element for Line {
    type RequestLayoutState = ();
    type PrepaintState = Vec<(AnyElement, Pixels)>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style { size: size(relative(1.).into(), relative(1.).into()), ..Default::default() };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let free = size(AvailableSpace::MaxContent, bounds.size.height.into());
        let gap = tokens(cx).u(GAP);
        let mut line = Vec::new();
        let mut left = bounds.left();
        for at in 0..self.chips.len() {
            let mut chip = self.chip(at, cx);
            let width = chip.layout_as_root(free, window, cx).width;
            if left + width > bounds.right() {
                break;
            }
            line.push((chip, left));
            left += width + gap;
        }
        // A translation can change width with the count, even when the digits fit.
        while line.len() < self.chips.len() {
            let name = (self.more)(self.chips.len() - line.len(), cx);
            let mut button = Self::button(name.clone(), false, cx).into_any_element();
            if left + button.layout_as_root(free, window, cx).width <= bounds.right() || line.is_empty() {
                let mut menu = self.menu(line.len(), name);
                menu.layout_as_root(free, window, cx);
                line.push((menu, left));
                break;
            }
            left = line.pop().unwrap().1;
        }
        for (chip, left) in &mut line {
            chip.prepaint_at(point(*left, bounds.top()), window, cx);
        }
        line
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        line: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (mut chip, _) in mem::take(line) {
            chip.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use super::*;
    use crate::testing::{press, sample};

    #[test]
    fn the_menu_fits_its_actual_count_from_the_first_frame() {
        let counts = Rc::new(RefCell::new(Vec::new()));
        let seen = counts.clone();
        let _ = sample(200., move |_, _| {
            let seen = seen.clone();
            let chips = ["A", "B", "A long label that will not fit in this row"].map(|label| (label, false));
            let more = move |hidden, _: &App| {
                seen.borrow_mut().push(hidden);
                if hidden == 1 { "A long singular form that does not fit".into() } else { "More".into() }
            };
            chip_row("row", "Kinds", chips, more, |_, _, _| {}).into_any_element()
        });
        assert!(counts.borrow().starts_with(&[1, 2]));
        assert!(!counts.borrow().contains(&3));
    }

    #[test]
    fn a_line_with_room_never_builds_a_menu() {
        let _ = sample(200., |_, _| chip_row("row", "Kinds", [("A", false)], |_, _| panic!("all fit"), |_, _, _| {}).into_any_element());
    }

    /// What the first stop of a line of eight chips and its last one report, in a box `width` px wide.
    fn ends(width: f32) -> Vec<usize> {
        let pressed = Rc::new(RefCell::new(Vec::new()));
        let (mut cx, window, _) = sample(width, {
            let pressed = pressed.clone();
            move |_, _| {
                let pressed = pressed.clone();
                let chips = (0..8).map(|at| (format!("Chip {at}"), false));
                let more = |hidden, _: &App| format!("More {hidden}").into();
                chip_row("row", "Kinds", chips, more, move |at, _, _| pressed.borrow_mut().push(at)).into_any_element()
            }
        });
        press(&mut cx, window, "tab enter shift-tab enter enter");
        pressed.take()
    }

    #[test]
    fn a_chip_reports_its_place_from_the_line_and_from_the_menu() {
        let wide = ends(900.);
        assert_eq!(wide, [0, 7, 7], "all in the line, where a second Enter presses again");
        let narrow = ends(200.);
        assert!(narrow.len() == 2 && narrow[0] == 0 && (1..7).contains(&narrow[1]), "the first with no room: {narrow:?}");
    }
}
