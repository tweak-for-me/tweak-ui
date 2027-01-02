use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::{
    tokens,
    widgets::{Press, chip, chip_row, hint},
};

use crate::stories::{page, row, section, setter, view};

const KINDS: [&str; 8] = ["All", "Themes", "Interface", "Maps", "Tables", "Automation", "Pin styles", "Languages"];
const LONG: [&str; 6] = ["Alle", "Designs", "Oberfläche", "Kartenmaterial", "Tabellen", "Automatisierung"];

struct Chips {
    kind: usize,
    filters: [bool; 2],
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Chips { kind: 0, filters: [true, false] })
}

impl Render for Chips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let line = |id: &'static str, names: &'static [&'static str], kind: usize, width: f32, cx: &Context<Self>| {
            let chips = names.iter().enumerate().map(move |(at, name)| (*name, at == kind));
            let more = |hidden: usize, _: &App| format!("More {hidden}").into();
            chip_row(id, "Kind", chips, more, setter(cx, |this: &mut Self, kind| this.kind = kind)).w(tokens(cx).px(width)).max_w_full()
        };
        let [here, new] = self.filters;
        page(cx)
            .child(section("ALL IN THE LINE", cx).child(line("wide", &KINDS, self.kind, 900., cx)))
            .child(section("THE REST IN A MENU", cx).child(line("narrow", &KINDS, self.kind, 380., cx)))
            .child(section("ONE OF THE REST IS ON", cx).child(line("lit", &KINDS, KINDS.len() - 1, 380., cx)))
            .child(section("LONG NAMES", cx).child(line("long", &LONG, self.kind, 380., cx)).child(line("least", &LONG, 0, 90., cx)))
            .child(
                section("ONE ALONE", cx).child(
                    row(cx)
                        .child(chip("here", "Works here", Some("icons/check.svg"), here, cx).on_press(cx.listener(|this, _, _, cx| {
                            this.filters[0] = !this.filters[0];
                            cx.notify();
                        })))
                        .child(chip("new", "New", None, new, cx).on_press(cx.listener(|this, _, _, cx| {
                            this.filters[1] = !this.filters[1];
                            cx.notify();
                        }))),
                ),
            )
            .child(hint("The line is measured as it is drawn: a chip is in it or in the menu from the first frame.", cx))
    }
}
