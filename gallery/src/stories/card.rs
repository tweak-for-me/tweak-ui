use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{card, divider, hint, name, panel, stat, text},
};

use crate::stories::{page, row, section, view};

struct Cards(usize);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Cards(1))
}

impl Render for Cards {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let words = [("First", "5 items, the best at 03:20"), ("Second", "A card with a press is one button"), ("Third", "As the first")];
        let picks = words.into_iter().enumerate().map(|(at, (title, line))| {
            card(("card", at), title)
                .w(px(220.))
                .selected(self.0 == at)
                .on_press(cx.listener(move |this, _, _, cx| {
                    this.0 = at;
                    cx.notify();
                }))
                .child(name(title, cx))
                .child(hint(line, cx))
        });
        let facts = || {
            [("BOSSES", "7 of 31", Role::Neutral), ("TRIES", "64", Role::Neutral), ("BEST", "01:52", Role::Success)]
                .map(|(label, value, tone)| stat(label, value).tone(tone))
        };
        let small = [("SIZE", "3.8 MB"), ("LICENSE", "MIT"), ("UPDATED", "30 Dec")].map(|(label, value)| stat(label, value).small());
        let body = || text(Text::Hint, "Words", cx).text_color(t.color.text_2);
        page(cx)
            .child(section("CARDS THAT ARE BUTTONS", cx).child(row(cx).items_stretch().children(picks)))
            .child(
                section("A CARD OF ANYTHING", cx)
                    .child(card("any", "Facts").w(px(460.)).child(name("Facts", cx)).child(row(cx).gap_7().children(facts()))),
            )
            .child(
                section("LABEL AND VALUE", cx).child(
                    panel(cx)
                        .w(px(460.))
                        .p(t.u(4.))
                        .flex()
                        .flex_col()
                        .gap(t.u(3.))
                        .child(div().flex().gap(t.u(7.)).children(facts()))
                        .child(divider())
                        .child(div().flex().gap(t.u(7.)).children(small))
                        .child(divider())
                        .child(stat("Engine", "Workshop").line())
                        .child(stat("Saves", "Damaged").line().tone(Role::Danger))
                        .child(stat("A label as long as they get in another language", "And a value that is as long as its label").line()),
                ),
            )
            .child(
                section("DIVIDERS", cx).child(
                    div()
                        .w(px(460.))
                        .flex()
                        .flex_col()
                        .gap(t.u(3.))
                        .child(body())
                        .child(divider())
                        .child(body())
                        .child(divider().label("Older"))
                        .child(body())
                        .child(div().flex().items_center().gap(t.u(3.5)).child(body()).child(divider().standing()).child(body()))
                        .child(
                            div()
                                .h(px(72.))
                                .flex()
                                .items_center()
                                .gap(t.u(3.5))
                                .child(body())
                                .child(divider().standing().label("or"))
                                .child(body()),
                        ),
                ),
            )
    }
}
