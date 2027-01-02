use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Role,
    widgets::{Empty, Press, Size, Variant, button, empty, panel},
};

use crate::stories::{page, row, section, view};

struct Empties;

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Empties)
}

impl Render for Empties {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let framed = |empty: Empty| panel(cx).w(px(340.)).p_4().child(empty);
        let step =
            |id: &'static str, name: &'static str, variant, role| button(id, name, variant, role, Size::Md, cx).on_press(|_, _, _| {});
        let long = "Nothing matches these words in any of the places that were searched. Fewer words find more.";
        page(cx)
            .child(section("A TITLE ALONE", cx).child(framed(empty("icons/inbox.svg", "Nothing here"))))
            .child(
                section("WITH WORDS AND BUTTONS", cx).child(
                    row(cx)
                        .items_start()
                        .child(framed(empty("icons/inbox.svg", "No tries yet").text("Start one and it shows here.").action(step(
                            "how",
                            "How it counts",
                            Variant::Outline,
                            Role::Neutral,
                        ))))
                        .child(framed(
                            empty("icons/search.svg", "Nothing found")
                                .text(long)
                                .action(step("add", "Add a source", Variant::Solid, Role::Accent))
                                .action(step("clear", "Clear the filters", Variant::Ghost, Role::Neutral)),
                        )),
                ),
            )
            .child(section("FROM AFAR", cx).child(tweak_ui::far(|| {
                empty("icons/search.svg", "Nothing found")
                    .text(long)
                    .action(button("retry", "Try again", Variant::Solid, Role::Accent, Size::Lg, cx).on_press(|_, _, _| {}))
            })))
    }
}
