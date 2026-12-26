use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyView, App, Bounds, Context, IntoElement, Pixels, Render, Window, base::ElementExt as _, component::h_flex, div, prelude::*, px,
    relative,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, badge, genie, hint, icon, icon_button, panel, pop, progress, text, toolbar},
};

use super::{page, section, view};

struct Pane {
    name: &'static str,
    icon: &'static str,
    /// Left, top, width and height, as parts of the stage.
    at: [f32; 4],
    open: bool,
    button: Rc<Cell<Option<Bounds<Pixels>>>>,
}

struct Demo {
    panes: [Pane; 3],
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    let pane = |name, icon, at, open| Pane { name, icon, at, open, button: Rc::default() };
    view(cx, |_| Demo {
        panes: [
            pane("Files", "icons/folder.svg", [0.02, 0.12, 0.3, 0.84], true),
            pane("Map", "icons/map.svg", [0.34, 0.12, 0.42, 0.84], false),
            pane("Notes", "icons/bell.svg", [0.78, 0.5, 0.2, 0.3], false),
        ],
    })
}

/// Lines and bars, to see the picture bend.
fn content(pane: &Pane, cx: &App) -> impl IntoElement {
    let t = tokens(cx);
    let line = |at: usize| {
        h_flex()
            .h(px(34.))
            .px(t.u(3.))
            .gap(t.u(3.))
            .border_b_1()
            .border_color(t.color.stroke_1)
            .child(text(Text::Body, format!("{} {}", pane.name, at + 1), cx).flex_1())
            .child(badge(["New", "Kept", "Old"][at % 3], [Role::Accent, Role::Success, Role::Warning][at % 3]))
            .child(div().w(px(80.)).child(progress(("bar", at), "Done", (at % 7) as f32 / 6.)))
    };
    div()
        .size_full()
        .overflow_hidden()
        .child(h_flex().h(px(34.)).px(t.u(3.)).bg(t.color.accent.soft).child(text(Text::Label, pane.name, cx)))
        .children((0..16).map(line))
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut shown = Vec::new();
        for (at, pane) in self.panes.iter().enumerate() {
            let Some(genie) = genie(("pane", at), pane.open, pane.button.get(), window, cx) else { continue };
            let [x, y, w, h] = pane.at;
            let content = (!genie.leaving()).then(|| pop(cx).size_full().overflow_hidden().child(content(pane, cx)));
            let place = div().absolute().left(relative(x)).top(relative(y)).w(relative(w)).h(relative(h));
            shown.push(place.child(genie.draws(content.unwrap_or_else(div))));
        }
        let t = tokens(cx);
        let toggles = self.panes.iter().enumerate().map(|(at, pane)| {
            let (place, color) = (pane.button.clone(), if pane.open { t.color.accent.ink } else { t.color.text_3 });
            let toggle = icon_button(("toggle", at), pane.name, icon(pane.icon, 16., color), 38., cx)
                .on_press(cx.listener(move |this, _, _, cx| (this.panes[at].open ^= true, cx.notify()).0));
            div().child(toggle).on_prepaint(move |bounds, _, _| place.set(Some(bounds)))
        });
        let bar = h_flex().w_full().pt(t.u(2.)).justify_center().child(toolbar("panes", "Panes", cx).children(toggles));
        page(cx).child(
            section("GENIE", cx)
                .child(panel(cx).relative().h(px(600.)).overflow_hidden().child(bar).children(shown))
                .child(hint("A pane goes into the button that hides it and comes back out of it.", cx)),
        )
    }
}
