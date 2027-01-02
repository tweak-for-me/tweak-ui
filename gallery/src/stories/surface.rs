use gpui_kit::{
    AnyView, App, Context, Div, Hsla, IntoElement, KeyDownEvent, Render, Role as Aria, ScrollHandle, Window, div, prelude::*, px, size,
};
use tweak_ui::{
    Text,
    effects::{garland, snowfall},
    tokens,
    widgets::{
        Edge, MeasuredRows, Press, Reach, Side, Tiles, bar, brackets, chrome, control, frame, grid, guides, hint, keycap, panel,
        panel_inner_radius, plate, pop, rounded_grid, rows, setting_row, text, well,
    },
};

use super::{page, row, section, view};

struct Surfaces(ScrollHandle, Reach);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Surfaces(ScrollHandle::new(), Reach::default()))
}

fn sample(face: Div, caption: &'static str, width: f32, height: f32, cx: &App) -> Div {
    face.w(px(width)).h(px(height)).flex().items_center().justify_center().child(text(Text::Hint, caption, cx))
}

/// A shelf of 200 over a grid of 2000: the arrows go between the two.
fn tiles(reach: &Reach, cx: &App) -> impl IntoElement {
    let tile = |name: &'static str| {
        let reach = reach.clone();
        move |at: usize, window: &mut Window, cx: &mut App| {
            let focus = window.use_keyed_state((name, at), cx, |_, cx| cx.focus_handle().tab_stop(true)).read(cx).clone();
            let label = format!("{name} {}", at + 1);
            let face = panel(cx).id(at).flex().items_center().justify_center().child(text(Text::Name, label.clone(), cx));
            reach.stop(control(face, Aria::ListBoxOption, label, cx).track_focus(&focus).on_activate(|_, _, _| {}), &focus)
        }
    };
    let (arrows, gap) = (reach.clone(), tokens(cx).u(2.));
    reach.clear();
    div()
        .id("tiles")
        .h(px(420.))
        .max_w(px(720.))
        .overflow_y_scroll()
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let side = match event.keystroke.key.as_str() {
                "up" => Side::Top,
                "down" => Side::Bottom,
                "left" => Side::Left,
                "right" => Side::Right,
                _ => return,
            };
            arrows.go(side, window, cx);
            cx.stop_propagation();
        })
        .child(Tiles::shelf("shelf", size(px(110.), px(165.)), gap, 200, tile("Recent")).mb(gap))
        .child(Tiles::grid("grid", size(px(110.), px(165.)), gap, 2000, tile("All")))
}

impl Render for Surfaces {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let swatches = |colors: &[Hsla]| {
            row(cx).children(colors.iter().map(|&color| div().size(px(36.)).rounded(t.radius(tweak_ui::Radius::Base)).bg(color)))
        };
        let line = |label: &'static str| div().h(px(40.)).px(t.u(3.)).flex().items_center().child(text(Text::Body, label, cx));
        page(cx)
            .child(
                section("FACES", cx).child(
                    row(cx)
                        .items_start()
                        .gap(t.u(4.))
                        .child(sample(panel(cx), "panel", 180., 90., cx))
                        .child(sample(pop(cx), "pop", 180., 90., cx))
                        .child(sample(plate(cx), "plate", 180., 90., cx))
                        .child(sample(frame(cx), "frame", 180., 90., cx))
                        .child(sample(well(cx), "well", 180., 90., cx))
                        .child(sample(
                            panel(cx).relative().child(rounded_grid(20., t.color.stroke_1, panel_inner_radius(cx).into())),
                            "rounded grid",
                            180.,
                            90.,
                            cx,
                        )),
                ),
            )
            .child(
                section("SERIES", cx)
                    .child(swatches(&t.color.series))
                    .child(hint("Eight colors told apart, none standing for anything; as light as each other.", cx)),
            )
            .child(
                section("HUES", cx)
                    .child(swatches(&t.color.hues))
                    .child(hint("Ten colors a user marks things with; another accent leaves them as they are.", cx)),
            )
            .child(
                section("ROWS", cx).child(
                    row(cx)
                        .items_start()
                        .gap(t.u(4.))
                        .child(
                            div().w(px(320.)).child(
                                rows()
                                    .row(line("A hairline between each two"))
                                    .row(line("None after the last"))
                                    .row(line("The outer rows round to the panel")),
                            ),
                        )
                        .child(
                            pop(cx)
                                .w(px(320.))
                                .child(rows().flush().row(line("Flush: no panel of its own")).row(line("For a host that frames it"))),
                        ),
                ),
            )
            .child(section("UNIFORM ROWS", cx).child(rows().w(px(360.)).uniform(
                "sample",
                12,
                px(40.),
                |at, _| at.into(),
                |at, _, cx| div().px(tokens(cx).u(3.)).flex().items_center().child(text(Text::Body, format!("Row {}", at + 1), cx)),
            )))
            .child(section("MEASURED ROWS", cx).child(
                div().w(px(360.)).h(px(200.)).id("preview").overflow_y_scroll().track_scroll(&self.0).child(rows().measured(
                    "notes",
                    MeasuredRows {
                        scroll: self.0.clone(),
                        count: 2000,
                        revision: 0,
                        estimate: px(44.),
                        tabs: Default::default(),
                        retain: vec![],
                    },
                    |i, _| i.into(),
                    |i, _, cx| {
                        let note = if i % 3 == 0 {
                            "This longer entry wraps to the available width without cutting off its last line."
                        } else {
                            "Short entry"
                        };
                        div().p(tokens(cx).u(3.)).child(text(Text::Body, format!("{}. {note}", i + 1), cx)).into()
                    },
                )),
            ))
            .child(
                section("TILES", cx)
                    .child(tiles(&self.1, cx))
                    .child(hint("`Tiles::shelf` over `Tiles::grid`, only what is in view made. Focus one: the arrows are `Reach`.", cx)),
            )
            .child(
                section("NESTED ROWS", cx)
                    .child(div().w(px(320.)).child(rows().rows(
                        [(0, "A group"), (1, "Inside it"), (2, "Inside that"), (1, "Back one level")].into_iter().enumerate().map(
                            |(at, (level, label))| {
                                div()
                                    .min_h(px(36.))
                                    .px(t.u(3.))
                                    .flex()
                                    .items_center()
                                    .gap(t.u(2.))
                                    .child(div().flex().self_stretch().children(guides(level, cx)))
                                    .child(keycap(("depth", at), format!("{}", at + 1), cx))
                                    .child(text(Text::Body, label, cx))
                            },
                        ),
                    )))
                    .child(hint("`guides`: a line per level before the index, as tall as the row.", cx)),
            )
            .child(
                section("BARS", cx).child(
                    row(cx).items_start().gap(t.u(4.)).children(
                        [(Edge::Top, "top"), (Edge::Right, "right"), (Edge::Bottom, "bottom"), (Edge::Left, "left")]
                            .map(|(edge, caption)| sample(bar(edge, cx), caption, 120., 70., cx)),
                    ),
                ),
            )
            .child(
                section("CHROME", cx)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(sample(bar(Edge::Bottom, cx), "bar", 320., 36., cx))
                            .child(sample(chrome(cx), "chrome", 320., 90., cx))
                            .child(sample(bar(Edge::Top, cx), "bar", 320., 36., cx)),
                    )
                    .child(hint("As a bar, but opaque: a view that covers the page between the bars.", cx)),
            )
            .child(
                section("SETTING ROWS", cx)
                    .child(
                        panel(cx).w(px(320.)).flex().flex_col().gap(t.u(1.)).px(t.u(3.5)).py(t.u(3.)).children(
                            [("Search", "Ctrl+K"), ("Next", "Enter")]
                                .map(|(name, keys)| setting_row(text(Text::Meta, name, cx), keycap(name, keys, cx), cx)),
                        ),
                    )
                    .child(hint("As tall as a menu's row, with the panel's own inset.", cx)),
            )
            .child(
                section("GRID", cx)
                    .child(sample(panel(cx).relative().child(grid(24., t.color.stroke_1)), "nothing here yet", 320., 120., cx))
                    .child(hint("The stage's grid over a box of its own: a panel's empty ground.", cx)),
            )
            .child(
                section("WINTER", cx)
                    .child(
                        row(cx)
                            .gap(t.u(4.))
                            .child(sample(panel(cx).child(div().absolute().inset_0().child(garland())), "garland", 320., 90., cx))
                            .child(sample(panel(cx).relative().child(snowfall(px(0.))), "snowfall", 320., 90., cx)),
                    )
                    .child(hint("For a page over the snow stage, whose panels and solid buttons carry snow of their own.", cx)),
            )
            .child(section("BRACKETS", cx).child(sample(
                panel(cx).relative().children(brackets(cx)),
                "featured panel; none unless the style asks",
                320.,
                90.,
                cx,
            )))
    }
}
