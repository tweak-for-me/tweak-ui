use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, Role as Aria, SharedString, Stateful, Window, base::StyledExt, div,
    prelude::*,
};

use super::{DIVIDER, panel};
use crate::{
    Text, tokens,
    widgets::{
        control::{OnPress, Press, control},
        forward::{bare, dress, element},
        text::text,
    },
};

/// A `panel` of anything in a column, which may be one button (`on_press`) and may be the one picked.
#[derive(IntoElement)]
pub struct Card {
    name: SharedString,
    children: Vec<AnyElement>,
    selected: bool,
    on_press: Option<OnPress>,
    root: Stateful<Div>,
}

/// `name` is what assistive tech calls it.
pub fn card(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Card {
    Card { name: name.into(), children: Vec::new(), selected: false, on_press: None, root: div().id(id) }
}

impl Card {
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Makes it one button: what it holds takes no press of its own.
    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

element!(Card, root, stateful);

impl ParentElement for Card {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children);
    }
}

impl RenderOnce for Card {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { name, children, selected, on_press, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let c = t.color;
        let root =
            dress(root, panel(cx)).flex().flex_col().gap(t.u(2.)).p(t.u(3.5)).when(selected, |card| card.border_color(c.accent.edge));
        let root = match on_press {
            None => root.role(Aria::Group).aria_label(name),
            Some(handler) => {
                let edge = if selected { c.accent.base } else { c.stroke_3 };
                // The wash over its own fill: alone it would let the page through.
                let lit = t.material.panel.fill.blend(c.hover);
                control(root, Aria::Button, name, cx)
                    .aria_selected(selected)
                    .cursor_pointer()
                    .hover(move |style| style.bg(lit).border_color(edge))
                    .on_press(move |event, window, cx| handler(event, window, cx))
            }
        };
        root.children(children).refine_style(&style)
    }
}

/// A hairline between what is above and below it, in a column; `standing()` between two in a row. With a label, a small
/// heading on it.
#[derive(IntoElement)]
pub struct Divider {
    label: Option<SharedString>,
    standing: bool,
    root: Div,
}

pub fn divider() -> Divider {
    Divider { label: None, standing: false, root: div() }
}

impl Divider {
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// As tall as its row.
    pub fn standing(mut self) -> Self {
        self.standing = true;
        self
    }
}

element!(Divider, root);

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { label, standing, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let line = || div().bg(t.color.stroke_1);
        let root = root.flex().flex_none().items_center();
        let root = match (standing, label) {
            (false, None) => root.h(DIVIDER).w_full().bg(t.color.stroke_1),
            (false, Some(label)) => {
                let side = || line().h(DIVIDER).flex_1().min_w(t.u(4.));
                let label = text(Text::Eyebrow, label, cx).min_w_0().truncate().text_color(t.color.text_3);
                root.w_full().min_w_0().gap(t.u(2.5)).child(side()).child(label).child(side())
            }
            (true, None) => root.w(DIVIDER).self_stretch().min_h(t.u(6.)).bg(t.color.stroke_1),
            (true, Some(label)) => {
                let side = || line().w(DIVIDER).flex_1().min_h(t.u(1.5));
                let label = text(Text::Eyebrow, label, cx).text_color(t.color.text_3);
                root.flex_col().self_stretch().gap(t.u(1.)).child(side()).child(label).child(side())
            }
        };
        root.refine_style(&style)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use super::*;
    use crate::testing::{click, press, sample};

    #[test]
    fn a_card_with_a_press_is_one_button_and_one_without_takes_no_focus() {
        for pressed in [false, true] {
            let hits = Rc::new(Cell::new(0));
            let (mut cx, window, _) = sample(200., {
                let hits = hits.clone();
                move |_, _| {
                    let hits = hits.clone();
                    let card = card("card", "Card").child("Words");
                    let card = if pressed { card.on_press(move |_, _, _| hits.set(hits.get() + 1)) } else { card };
                    card.into_any_element()
                }
            });
            click(&mut cx, window, 20., 20.);
            press(&mut cx, window, "tab enter");
            assert_eq!(hits.get(), if pressed { 2 } else { 0 });
        }
    }

    #[test]
    fn a_divider_takes_the_way_it_lies_from_its_box() {
        let (_, _, lying) = sample(200., |_, _| divider().into_any_element());
        assert_eq!(f32::from(lying.get().size.height), 1.);
        let (_, _, standing) = sample(200., |_, _| div().flex().h(gpui_kit::px(40.)).child(divider().standing()).into_any_element());
        assert_eq!(f32::from(standing.get().size.height), 40.);
    }
}
