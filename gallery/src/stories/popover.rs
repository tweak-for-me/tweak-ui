use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyView, App, AppContext, Bounds, Context, Entity, IntoElement, Pixels, Render, Window,
    base::{Align, ElementExt},
    div, point,
    prelude::*,
    px, size,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Dropdown, ListBox, MenuEvent, Popover, Press, Side, Size, Variant, button, hint, list_option, popover, popover_at, select, text,
        well,
    },
};

use super::{page, row, section, setter, view};

const OPTIONS: [&str; 4] = ["Flat", "Subtle", "Glass", "Outline"];
const RECENT: [&str; 3] = ["Annual report", "Budget 2027", "Roadmap"];

/// What the form's dropdown shows: kept here, as a popover's content is built each frame it is shown.
struct Pick {
    current: usize,
    open: bool,
}

struct Demo {
    pick: Entity<Pick>,
    /// Whether the popover its owner opens is open.
    owned: bool,
    /// The pin whose popover is open, and where the canvas was drawn: pins are placed in it.
    pin: Option<usize>,
    canvas: Rc<Cell<Bounds<Pixels>>>,
    /// The tight popover's current row.
    recent: usize,
}

/// Pins on the canvas: where each is in it, in px.
const PINS: [(f32, f32); 3] = [(40., 30.), (170., 90.), (300., 40.)];
const PIN: f32 = 18.;

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |cx| Demo { pick: cx.new(|_| Pick { current: 0, open: false }), owned: false, pin: None, canvas: Rc::default(), recent: 0 })
}

/// A list whose rows bring their own inset, in a popover padded as a menu (`tight`): a pop's list, its current row
/// focused; a pick closes it.
fn recent(current: usize, cx: &Context<Demo>) -> Popover {
    let trigger = button("recent", "Recent", Variant::Outline, Role::Neutral, Size::Md, cx);
    let pick = Rc::new(setter(cx, |this: &mut Demo, at: usize| this.recent = at));
    popover("Recent", trigger, move |handle, _, cx| {
        let t = tokens(cx);
        let rows = RECENT.iter().enumerate().map(|(at, &name)| {
            let (handle, pick) = (handle.clone(), pick.clone());
            list_option(("recent", at), name, at == current, cx).h(px(30.)).px(t.u(2.5)).child(text(Text::Body, name, cx)).on_activate(
                move |_, window, cx| {
                    pick(at, window, cx);
                    handle.close(window, cx);
                },
            )
        });
        ListBox::new(div().id("recent-list").flex().flex_col().gap(px(2.)), "Recent", Some(current)).in_pop(true).rows(rows)
    })
    .tight()
    .width(px(220.))
}

/// A button that opens a popover saying `words`, preferring `side`.
fn sample(label: &'static str, side: Side, words: &'static str, cx: &App) -> Popover {
    let trigger = button(label, label, Variant::Outline, Role::Neutral, Size::Md, cx);
    popover(label, trigger, move |_, _, cx| text(Text::Body, words, cx)).side(side).width(px(220.))
}

/// A popover with a dropdown: its list opens over the popover.
fn form(pick: Entity<Pick>, cx: &App) -> Popover {
    let trigger = button("form", "Appearance", Variant::Outline, Role::Neutral, Size::Md, cx);
    popover("Appearance", trigger, move |this, _, cx| {
        let (current, open) = (pick.read(cx).current, pick.read(cx).open);
        let weak = pick.downgrade();
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            weak.update(cx, |pick, cx| {
                match event {
                    MenuEvent::Pick(at) => (pick.current, pick.open) = (at, false),
                    MenuEvent::Open(open) => pick.open = open,
                    MenuEvent::PickIn(..) => {}
                }
                cx.notify();
            })
            .ok();
        };
        let select = Dropdown::new(|label| select("surface", label, cx).w_full(), "Surface", OPTIONS, current, on_event).open(open);
        let close = this.clone();
        div()
            .flex()
            .flex_col()
            .gap(tokens(cx).u(3.))
            .child(text(Text::Body, "A list opened in a popover is over it.", cx))
            .child(select)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .child(button("done", "Done", Variant::Solid, Role::Accent, Size::Md, cx).on_press(move |_, w, cx| close.close(w, cx))),
            )
    })
}

impl Demo {
    /// Pins on a well: a press on one opens a popover for its rect.
    fn canvas(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (t, origin) = (tokens(cx), self.canvas.get().origin);
        let seen = self.canvas.clone();
        let pins = PINS.iter().enumerate().map(|(at, &(x, y))| {
            let mut pin = div()
                .id(("pin", at))
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(PIN))
                .rounded_full()
                .bg(t.color.accent.base)
                .cursor_pointer();
            pin = pin.on_click(cx.listener(move |this, _, _, cx| {
                this.pin = Some(at);
                cx.notify();
            }));
            let target = Bounds::new(point(origin.x + px(x), origin.y + px(y)), size(px(PIN), px(PIN)));
            let words = format!("Pin {}: the popover stands by its rect, beside it.", at + 1);
            let card = popover_at("Pin", ("pin-card", at), target, move |_, _, cx| text(Text::Body, words, cx))
                .width(px(200.))
                .open(self.pin == Some(at))
                .on_open_change(setter(cx, move |this: &mut Demo, open: bool| {
                    if !open && this.pin == Some(at) {
                        this.pin = None;
                    }
                }));
            pin.child(card)
        });
        well(cx).relative().w(px(360.)).h(px(150.)).on_prepaint(move |bounds, _, _| seen.set(bounds)).children(pins)
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pick = self.pick.clone();
        page(cx)
            .child(
                section("SIDES", cx)
                    .child(
                        row(cx)
                            .child(sample("Top", Side::Top, "Above its button, the side it prefers.", cx))
                            .child(sample("Right", Side::Right, "To the right of its button.", cx))
                            .child(sample("Bottom", Side::Bottom, "Below its button, the default.", cx))
                            .child(sample("Left", Side::Left, "To the left of its button.", cx)),
                    )
                    .child(hint("The focus goes into it, Escape or a press outside closes it and the focus goes back to the button.", cx)),
            )
            .child(
                section("AT AN EDGE", cx)
                    .child(div().flex().justify_end().child(sample("Right edge", Side::Right, "Prefers the right, flips to the left.", cx)))
                    .child(hint(
                        "A side is a preference: it flips to the opposite side, and shifts into the window, when it does not fit.",
                        cx,
                    )),
            )
            .child(
                section("ALIGN", cx)
                    .child(
                        row(cx)
                            .child(sample("Start", Side::Bottom, "At its button's start.", cx).align(Align::Start))
                            .child(sample("Middle", Side::Bottom, "At its button's middle, the default.", cx))
                            .child(sample("End", Side::Bottom, "At its button's end.", cx).align(Align::End)),
                    )
                    .child(hint("Along the side it opens on: at the trigger's start, its middle or its end.", cx)),
            )
            .child(
                section("TIGHT, A LIST IN IT", cx)
                    .child(row(cx).child(recent(self.recent, cx)))
                    .child(hint(format!("A menu's pad for rows with their own inset. {} is current.", RECENT[self.recent]), cx)),
            )
            .child(
                section("FORM", cx)
                    .child(row(cx).child(form(pick, cx)))
                    .child(hint("A dropdown in it opens over it, and Escape closes the list before the popover.", cx)),
            )
            .child(
                section("OPENED BY ITS OWNER", cx)
                    .child(
                        row(cx)
                            .child(button("elsewhere", "Open it from here", Variant::Solid, Role::Accent, Size::Md, cx).on_press(
                                cx.listener(|this, _, _, cx| {
                                    this.owned = true;
                                    cx.notify();
                                }),
                            ))
                            .child(
                                sample("Owned", Side::Bottom, "Opened by a button elsewhere, and told when it is closed.", cx)
                                    .open(self.owned)
                                    .on_open_change(setter(cx, |this: &mut Demo, open: bool| this.owned = open)),
                            ),
                    )
                    .child(hint("Its owner says whether it is open; a press, Escape or a press outside only ask it to close.", cx)),
            )
            .child(section("ON A CANVAS", cx).child(self.canvas(cx)).child(hint(
                "For a rect its caller measured, not an element: a press on a pin opens it there, and it follows the pin.",
                cx,
            )))
            .child(
                section("MOTION", cx)
                    .child(hint("Tweaks, Motion: full rises it into place and fades it, reduced only fades, none snaps.", cx)),
            )
    }
}
