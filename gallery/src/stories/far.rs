use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*, uniform_list};
use tweak_ui::{
    Role, Text, far, tokens,
    widgets::{
        Item, Menu, Press, Size, Slider, Variant, WithTip, button_with_icon, callout, checkbox, hint, icon, icon_button, keycap, panel,
        progress, segmented, select, switch, tabs, text, tip,
    },
};

use crate::{
    icons,
    stories::{page, row, section, setter, view},
};

const DAYS: [&str; 3] = ["Day", "Week", "Month"];
const ROWS: usize = 40;

struct FarView {
    far: bool,
    on: bool,
    day: usize,
    level: f32,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| FarView { far: true, on: true, day: 1, level: 0.4 })
}

impl FarView {
    /// The same code for both: each of its sizes is read where it is drawn.
    fn controls(&self, place: &'static str, cx: &Context<Self>) -> impl IntoElement + use<> {
        let t = tokens(cx);
        let list = uniform_list("rows", ROWS, |range, _, cx| {
            let t = tokens(cx);
            let line = |n| div().h(t.u(7.)).flex().items_center().child(text(Text::Name, format!("Row {}", n + 1), cx));
            range.map(line).collect::<Vec<_>>()
        });
        let menu = Menu::new(
            "Actions",
            |_, cx| select("actions", "Actions", cx).w(tokens(cx).px(110.)),
            |_| {
                [
                    Item::new("Rename").icon("icons/plus.svg"),
                    Item::new("Share").meta("Ctrl S").checked(true),
                    Item::new("Remove").danger().rule(),
                ]
            },
        );
        let line = || div().flex().items_center().gap(t.u(2.5));
        let (pick, check) = (setter(cx, |view: &mut Self, day| view.day = day), setter(cx, |view: &mut Self, ()| view.on ^= true));
        let (turn, leaf) = (setter(cx, |view: &mut Self, ()| view.on ^= true), setter(cx, |view: &mut Self, day| view.day = day));
        panel(cx)
            .id(place)
            .p(t.u(4.))
            .flex()
            .flex_col()
            .gap(t.u(3.))
            .child(text(Text::Title, "Backups", cx))
            .child(tabs("tabs", "Pages", DAYS, self.day, leaf))
            .child(
                line()
                    .child(
                        button_with_icon("new", "New", "icons/plus.svg", Variant::Solid, Role::Accent, Size::Md, cx).on_press(|_, _, _| {}),
                    )
                    .child(menu)
                    .child(
                        icon_button("more", "More", icon(icons::MORE, 14., t.color.text_2), 28., cx)
                            .on_press(|_, _, _| {})
                            .tip(tip("A tip grows with what it is for")),
                    )
                    .child(keycap("key", "F5", cx).flex_none()),
            )
            .child(
                line()
                    .child(switch("on", "On", self.on, cx).on_press(move |_, window, cx| turn((), window, cx)))
                    .child(checkbox("check", "Every day", self.on, cx).labelled().on_press(move |_, window, cx| check((), window, cx))),
            )
            .child(segmented("days", "Period", DAYS, self.day, pick))
            .child(
                Slider::new("level", "Level", self.level, (0., 1.), setter(cx, |view: &mut Self, level| view.level = level))
                    .label(|at| format!("{:.0}", at * 100.)),
            )
            .child(progress("progress", "Progress", self.level))
            .child(callout(Role::Info, "Copied").glyph("icons/info.svg").description("Your other devices get it when they connect."))
            .child(list.h(t.u(21.)))
    }
}

impl Render for FarView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let turn = setter(cx, |view: &mut Self, ()| view.far ^= true);
        let (near, other) = (self.controls("near", cx), self.far.then(|| far(|| self.controls("far", cx))));
        page(cx)
            .child(row(cx).child(switch("shown", "Show the far view", self.far, cx).on_press(move |_, window, cx| turn((), window, cx))))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(tokens(cx).u(8.))
                    .child(section("NEAR", cx).w(tokens(cx).px(300.)).child(near))
                    .child(section("FAR", cx).w(tokens(cx).px(450.)).children(other)),
            )
            .child(hint("One wrapper around what it shows. Its lists, menus and tips are at its scale, what is beside it is not.", cx))
    }
}
