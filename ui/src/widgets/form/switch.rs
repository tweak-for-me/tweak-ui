use std::rc::Rc;

use gpui_kit::{
    App, ClickEvent, Div, ElementId, FocusHandle, Hsla, SharedString, Window,
    base::{StyledExt, Switch as Base},
    div,
    prelude::*,
    px,
};

use super::choice::{cell, sized};
use crate::{
    Radius,
    motion::{fade, mix, slide},
    tokens,
    widgets::{
        Size,
        control::{DISABLED, Focus, OnPress, Primitive, gate, ring},
        forward::{bare, element},
    },
    words::words,
};

/// How the switch is drawn: the off-on pair's cells come at render, as they read `disabled`.
enum Look {
    Pair { on: bool },
    Thumb(Track),
}

/// The soft switch's parts that move: its track's color and its thumb's place.
struct Track {
    id: ElementId,
    on: bool,
    off_color: Hsla,
    on_color: Hsla,
    thumb: Div,
}

/// A switch named `name`, in the kit's look over gpui-base's: its role, focus and state are the primitive's. It is an
/// element as any other: styled (`.w(..)`, `.ml_auto()`), given a `.tip(..)`, an `on_hover`, a `.tab_index(..)`, a
/// `.tab_stop(..)` or a `.track_focus(..)`. `disabled` gates `on_press`, not a raw `on_click`. Without `on_press` it is a
/// look-only sample: no tab stop, unless the caller says so.
#[derive(IntoElement)]
pub struct Switch {
    face: Base,
    look: Look,
    size: Size,
    dense: bool,
    disabled: bool,
    on_press: Option<OnPress>,
}

pub fn switch(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool, cx: &App) -> Switch {
    build(id.into(), name.into(), on, tokens(cx).character.solid_pick, cx)
}

/// The off-on pair whatever the theme picks: a toggle that names its state.
pub fn switch_pair(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool, cx: &App) -> Switch {
    build(id.into(), name.into(), on, true, cx)
}

fn build(id: ElementId, name: SharedString, on: bool, pair: bool, cx: &App) -> Switch {
    let c = tokens(cx).color;
    let base = Base::new(id.clone()).checked(on).accessibility_label(name).tab_stop(false).flex().flex_none().cursor_pointer();
    let (face, look) = match pair {
        // A locked pair is drawn locked, not faded.
        true => (base, Look::Pair { on }),
        false => {
            let (knob, pad) = (16., 2.);
            let face = base
                .items_center()
                .w(px(34.))
                .h(px(20.))
                .p(px(pad))
                .rounded(px(10.))
                .styles(|styles| styles.disabled(|style| style.opacity(DISABLED)));
            let thumb = div().size(px(knob)).flex_none().rounded(px(8.)).bg(c.thumb).shadow(vec![tokens(cx).thumb_shadow.clone()]);
            (face, Look::Thumb(Track { id, on, off_color: c.stroke_3, on_color: c.accent.base, thumb }))
        }
    };
    Switch { face: ring(face, false, cx), look, size: Size::Md, dense: false, disabled: false, on_press: None }
}

impl Switch {
    /// Takes no press and no focus, and is read as disabled. As gpui-base's, a left press on it stops there: a pressable
    /// row under it does not get it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The pair's height, a control's at `size` (medium unless said); a thumb keeps its own.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Tighter cells for an off-on pair. A thumb keeps its own width.
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

element!(Switch, face, stateful);

impl Primitive for Base {
    fn own(self, disabled: bool, index: Option<isize>, stop: bool, handle: Option<&FocusHandle>) -> Self {
        self.disabled(disabled).when_some(index, Self::tab_index).tab_stop(stop).when_some(handle, Self::track_focus)
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { mut face, look, size, dense, disabled, on_press } = self;
        let focus = Focus::of(&mut face);
        let (face, style) = bare(face);
        let face = match look {
            Look::Pair { on } => pair(face, on, size, dense, disabled, cx),
            Look::Thumb(Track { id, on, off_color, on_color, thumb }) => {
                let color = fade((id.clone(), "color"), on, window, cx);
                let place = slide((id, "thumb"), on, window, cx);
                // The free room of the track, shared by `place`: the thumb stands right at any width the caller gives it.
                let room = |share: f32| div().flex_basis(px(0.)).flex_grow(share);
                face.bg(mix(off_color, on_color, color)).child(room(place)).child(thumb).child(room(1. - place))
            }
        };
        gate(face.refine_style(&style), focus, disabled, on_press)
    }
}

/// OFF and ON in a frame, the current one filled: ON with the accent, OFF with the selected fill; locked, neither lit.
fn pair(face: Base, on: bool, size: Size, dense: bool, disabled: bool, cx: &App) -> Base {
    let t = tokens(cx);
    let c = t.color;
    let words = words(cx);
    let (frame, rest, current) = match (disabled, on) {
        (true, _) => (c.stroke_1, c.text_4, (c.neutral.soft, c.text_3)),
        (false, true) => (c.stroke_2, c.text_3, (c.accent.base, c.accent.fg)),
        (false, false) => (c.stroke_2, c.text_3, (c.selected, c.text_1)),
    };
    let (height, least) = sized(Some(size), t);
    // Inside the frame's corners: a cell's fill would cover a round one.
    let inner = (t.radius(Radius::Base) - px(1.)).max(px(0.));
    // A longer word (a language's) widens its cell.
    let (least, pad) = if dense { (t.u(6.), t.u(1.)) } else { (least, t.u(1.5)) };
    let cell = |text: SharedString, lit: bool| cell(text, lit.then_some(current), rest, t).min_w(least).h_full().px(pad).rounded(px(0.));
    face.h(height)
        .border_1()
        .border_color(frame)
        .rounded(t.radius(Radius::Base))
        .child(cell(words.off, !on).rounded_l(inner))
        .child(cell(words.on, on).rounded_r(inner))
}
