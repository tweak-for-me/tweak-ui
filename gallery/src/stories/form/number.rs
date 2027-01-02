use gpui_kit::{
    AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement, Render, Window, component::input::InputState, prelude::*, px,
};
use tweak_ui::widgets::{Reach, Side, hint, number_input, stepper};

use crate::{
    icons,
    stories::{page, row, section, setter, view},
};

struct Numbers {
    whole: Entity<InputState>,
    halves: Entity<InputState>,
    wide: Entity<InputState>,
    rate: f64,
    reach: Reach,
    ends: [FocusHandle; 2],
}

pub fn make(window: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |cx| Numbers {
        whole: cx.new(|cx| InputState::new(window, cx).step(1.).min(0.).max(100.).default_value("30")),
        halves: cx.new(|cx| InputState::new(window, cx).step(0.5).min(0.).max(10.).default_value("2.5")),
        wide: cx.new(|cx| InputState::new(window, cx).step(1.).min(0.).max(100.).default_value("30")),
        rate: 1.5,
        reach: Reach::default(),
        ends: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
    })
}

impl Render for Numbers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.reach.clear();
        let reach = self.reach.clone();
        page(cx)
            .child(
                section("WHOLE", cx)
                    .child(number_input(&self.whole, "Count"))
                    .child(hint("0 to 100; Up and Down step it, a bad key is not taken", cx)),
            )
            .child(section("HALVES", cx).child(number_input(&self.halves, "Halves")))
            .child(
                section("BUTTONS AT BOTH SIDES", cx)
                    .child(
                        row(cx)
                            .child(stepper("rate", "Rate", self.rate, (0., 3.), 0.5, setter(cx, |this: &mut Self, rate| this.rate = rate)))
                            .child(
                                stepper("worded", "Rate", self.rate, (0., 3.), 0.5, setter(cx, |this: &mut Self, rate| this.rate = rate))
                                    .label(|rate| format!("{rate} times"))
                                    .reach(&reach, self.ends.clone())
                                    .on_key_down(move |event, window, cx| {
                                        let side = match event.keystroke.key.as_str() {
                                            "left" => Side::Left,
                                            "right" => Side::Right,
                                            _ => return,
                                        };
                                        reach.go(side, window, cx);
                                    }),
                            )
                            .child(stepper("off", "Rate", 1., (0., 3.), 0.5, |_, _, _| {}).disabled(true)),
                    )
                    .child(hint(
                        "Up and Down step the first rate. Left and Right move between buttons on the second. Enter takes a step.",
                        cx,
                    )),
            )
            .child(
                section("WIDTH AND GLYPHS", cx)
                    .child(number_input(&self.wide, "Wide").w(px(200.)).glyphs(icons::CHEVRON_DOWN, icons::CHEVRON_UP)),
            )
    }
}
