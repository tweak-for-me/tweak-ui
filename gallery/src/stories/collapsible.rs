use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Check, Row, badge, checkbox, collapsible, guides, hint, indent, panel, rows, text},
};

use super::{page, section, setter, view};

struct Folds([bool; 8]);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Folds([true, false, true, true, true, false, true, false]))
}

impl Render for Folds {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let body = |cx: &App| text(Text::Body, "What is under the header: any elements, drawn only while it is open.", cx);
        let fold = |at: usize, title: &'static str, cx: &Context<Self>| {
            let header = text(Text::Name, title, cx).text_color(t.color.text_1);
            collapsible(header)
                .fold(("fold", at), title, self.0[at], setter(cx, move |this: &mut Self, open| this.0[at] = open))
                .child(body(cx))
        };
        let sub = |at: usize, level: usize, name: &'static str, count: &'static str, aside: &'static str, cx: &Context<Self>| {
            let header = div()
                .flex()
                .items_center()
                .gap(t.u(2.))
                .child(text(Text::Label, name, cx).text_color(t.color.text_1))
                .child(badge(count, Role::Neutral).small())
                .child(div().flex_1())
                .child(text(Text::Meta, aside, cx).text_color(t.color.text_3));
            collapsible(header).level(level).fold(
                ("fold", at),
                name,
                self.0[at],
                setter(cx, move |this: &mut Self, open| this.0[at] = open),
            )
        };
        // A flat list: an open group's rows follow its header as siblings.
        let mut groups: Vec<Row> = Vec::new();
        let plugins = [
            (4, 1, "Plugins", "2", "1 off", vec!["Maps", "Tables"]),
            (5, 2, "Themes", "1", "all on", vec!["Dark"]),
            (6, 1, "Fonts", "0", "none", vec![]),
        ];
        for (at, level, name, count, aside, children) in plugins {
            groups.push(sub(at, level, name, count, aside, cx).into());
            if self.0[at] {
                groups.extend(children.iter().map(|&child| {
                    let row = div().min_h(px(36.)).pl(px(16.) + indent(level, cx)).flex().items_center();
                    row.child(text(Text::Body, child, cx).text_color(t.color.text_2)).into()
                }));
            }
        }
        groups.push(collapsible(text(Text::Label, "Found while filtering", cx).text_color(t.color.text_1)).level(1).into());
        let inline = |at: usize, level: usize, label: &'static str, cx: &Context<Self>| {
            collapsible(label)
                .inline(level)
                .fold(("fold", at), label, self.0[at], setter(cx, move |this: &mut Self, open| this.0[at] = open))
                .child(div().flex().pl(indent(level, cx)).children(guides(level, cx)).child(text(Text::Body, "text, script", cx)))
        };
        page(cx)
            .child(section("OPEN", cx).child(div().w(px(360.)).child(panel(cx).p(t.u(4.)).child(fold(0, "Open at first", cx)))))
            .child(section("CLOSED", cx).child(div().w(px(360.)).child(panel(cx).p(t.u(4.)).child(fold(1, "Closed at first", cx)))))
            .child(
                section("GLYPHS", cx).child(
                    div()
                        .w(px(360.))
                        .child(panel(cx).p(t.u(4.)).child(fold(2, "A plus and a minus", cx).glyphs("icons/plus.svg", "icons/minus.svg"))),
                ),
            )
            .child(
                section("A CONTROL IN THE HEADER", cx)
                    .child(div().w(px(360.)).child(panel(cx).p(t.u(4.)).child(fold(3, "Beside the fold", cx).trailing(checkbox(
                        "shown",
                        "Shown",
                        Check::On,
                        cx,
                    )))))
                    .child(hint("Its control is beside the header, not in it: a press on it never folds the body.", cx)),
            )
            .child(section("SUB-HEADERS", cx).child(div().w(px(420.)).child(rows().rows(groups))).child(hint(
                "`level`: the chevron first, a sunken fill; the name, a count and an aside are the caller's. Without a fold, the \
                         chevron's room stays.",
                cx,
            )))
            .child(
                section("A FOLD LINE", cx)
                    .child(div().w(px(420.)).child(rows().rows([inline(7, 1, "2 not supported: text, script", cx)])))
                    .child(hint("`inline`: no fill, its text a meta line; it opens a hidden group of rows.", cx)),
            )
            .child(section("NOT FOLDING", cx).child(div().w(px(360.)).child(
                panel(cx).p(t.u(4.)).child(collapsible(text(Text::Name, "A header", cx).text_color(t.color.text_1)).child(body(cx))),
            )))
    }
}
