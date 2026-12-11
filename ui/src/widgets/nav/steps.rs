use gpui_kit::{App, Div, ElementId, Role as Aria, SharedString, Stateful, div, prelude::*, px};

use crate::{
    Text, tokens,
    widgets::{keycap, text::styled},
};

/// The steps of a flow, numbered from 1, `at` the current one: it is lit, those before it are read, those after are
/// faint. A hairline between two steps grows with the width given, at least four units. Not interactive. A list, the
/// current step marked selected (the fork has no "current" property).
pub fn steps(id: impl Into<ElementId>, labels: impl IntoIterator<Item = impl Into<SharedString>>, at: usize, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = t.color;
    let items = labels.into_iter().enumerate().map(|(index, label)| {
        let label: SharedString = label.into();
        let (label_ink, number_ink) = match index.cmp(&at) {
            std::cmp::Ordering::Equal => (c.text_1, c.accent.ink),
            std::cmp::Ordering::Less => (c.text_2, c.text_2),
            std::cmp::Ordering::Greater => (c.text_4, c.text_4),
        };
        // A keycap's own size is a key's: this box is five units tall and at least as wide.
        let number =
            keycap("number", (index + 1).to_string(), cx).h(t.u(5.)).min_w(t.u(5.)).px(t.u(1.25)).text_center().text_color(number_ink);
        let head = div()
            .flex()
            .items_center()
            .gap(t.u(2.))
            .child(number)
            .child(styled(div(), Text::Meta, t).text_color(label_ink).child(label.clone()));
        div()
            .id(index)
            .role(Aria::ListItem)
            .aria_label(label)
            .aria_selected(index == at)
            .aria_position_in_set(index)
            .flex()
            .items_center()
            .gap(t.u(3.))
            // The hairline from the step before.
            .when(index > 0, |item| item.flex_1().child(div().flex_1().min_w(t.u(4.)).h(px(1.)).bg(c.stroke_2)))
            .child(head)
    });
    div().id(id).role(Aria::List).flex().items_center().gap(t.u(3.)).children(items)
}
