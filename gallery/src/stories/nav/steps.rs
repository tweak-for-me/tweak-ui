use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::widgets::{hint, steps};

use crate::stories::{page, section, view};

const LABELS: [&str; 3] = ["Choose", "Configure", "Finish"];

struct Flow;

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Flow)
}

impl Render for Flow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx)
            .child(section("FIRST STEP", cx).child(steps("first", LABELS, 0, cx)))
            .child(section("SECOND STEP", cx).child(steps("second", LABELS, 1, cx)))
            .child(section("LAST STEP", cx).child(steps("last", LABELS, 2, cx)))
            .child(section("FULL WIDTH", cx).child(steps("wide", LABELS, 1, cx).w_full()))
            .child(hint("The current step is lit; those before it are read, those after are faint. The line between two grows with the width given. Not interactive.", cx))
    }
}
