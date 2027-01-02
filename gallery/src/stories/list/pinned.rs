use gpui_kit::{AnyView, App, Context, IntoElement, Render, ScrollHandle, Window, component::v_flex, prelude::*};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{PinnedRows, Press, Size, Variant, button, clipped, hint, rows, text},
};

use crate::stories::{page, row, section, view};

struct Demo {
    scroll: ScrollHandle,
    list: PinnedRows,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| {
        let scroll = ScrollHandle::new();
        Demo { list: PinnedRows::new(&scroll), scroll }
    })
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let pitch = tk.px(36.);
        let jump = |id, name: &'static str, at: usize| {
            button(id, name, Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(move |demo, _, _, cx| {
                demo.list.reveal(pitch * at as f32, pitch);
                cx.notify();
            }))
        };
        let head =
            row(cx).h(tk.px(48.)).child(text(Text::Name, "Chapters", cx)).child(jump("first", "First", 0)).child(jump("last", "Last", 99));
        let body = rows().flush().uniform(
            "chapters",
            100,
            tk.px(35.),
            |i, _| i.into(),
            |i, _, _| clipped(("chapter", i), Text::Body, format!("Chapter {}", i + 1)).when(i == 2, |label| label.highlight(8..9)),
        );
        let scroll = v_flex()
            .id("page")
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .h(tk.px(340.))
            .w(tk.px(540.))
            .child(hint("Scroll past this line or jump to the last chapter.", cx).h(tk.px(64.)).flex_none())
            .child(self.list.section(head, body));
        page(cx).child(section("PINNED ROWS", cx).child(scroll))
    }
}
