use std::rc::Rc;

use gpui_kit::{
    App, Axis, BorderStyle, ClickEvent, Corners, Div, ElementId, FocusHandle, Hsla, SharedString, Window,
    base::{StyledExt, Switch as Base},
    div,
    prelude::*,
    px, quad,
};

use super::choice::{cell, sized};
use crate::{
    Radius,
    motion::{fade, full, mix},
    tokens,
    widgets::{
        Size,
        control::{DISABLED, Focus, OnPress, Primitive, gate, ring},
        forward::{bare, element},
        mark::Mark,
        surface::inner_radius,
    },
    words::words,
};

/// A soft switch's height, and its thumb's.
const TRACK: f32 = 20.;
const KNOB: f32 = 16.;

/// How the switch is drawn: the off-on pair's cells come at render, as they read `disabled`.
enum Look {
    Pair,
    Thumb(Track),
}

/// The soft switch's parts that move: its track's color and its thumb's place.
struct Track {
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
    id: ElementId,
    on: bool,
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
        true => (base, Look::Pair),
        false => {
            let face = base
                .items_center()
                .w(px(34.))
                .h(px(TRACK))
                .p(px((TRACK - KNOB) / 2.))
                .rounded(px(TRACK / 2.))
                .styles(|styles| styles.disabled(|style| style.opacity(DISABLED)));
            let thumb = div().size(px(KNOB)).flex_none().rounded(px(KNOB / 2.)).bg(c.thumb).shadow(vec![tokens(cx).thumb_shadow.clone()]);
            (face, Look::Thumb(Track { off_color: c.stroke_3, on_color: c.accent.base, thumb }))
        }
    };
    Switch { face: ring(face, false, cx), id, on, look, size: Size::Md, dense: false, disabled: false, on_press: None }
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
        let Self { mut face, id, on, look, size, dense, disabled, on_press } = self;
        let focus = Focus::of(&mut face);
        let (face, style) = bare(face);
        let mark = Mark::of(&id, usize::from(on), 2, Axis::Horizontal, window, cx);
        let face = match look {
            Look::Pair => pair(face, &mark, size, dense, disabled, cx),
            Look::Thumb(Track { off_color, on_color, thumb }) => {
                let color = fade((id, "color"), on, window, cx);
                let ([near, far], stretch) = (mark.between(), mark.stretch().min(1.));
                // The free room of the track, shared by `place`: the thumb stands right at any width the caller gives it.
                let room = |share: f32| div().flex_basis(px(0.)).flex_grow(share);
                // The accent pours in behind the thumb and drains after it.
                let poured = div().h_full().flex_basis(px(TRACK)).flex_grow(far).rounded(px(TRACK / 2.)).bg(on_color.opacity(color));
                let poured = div().absolute().inset_0().flex().child(poured).child(room(1. - far));
                let thumb = thumb.flex_basis(px(KNOB)).flex_grow(far - near).h(px(KNOB - 3. * stretch));
                let ground = if full(cx) { near } else { color };
                // At rest the track's own color is all: a second one would show through a faded switch.
                let face = face.relative().bg(mix(off_color, on_color, ground)).when(far > near, |face| face.child(poured));
                face.child(room(near)).child(thumb).child(room(1. - far))
            }
        };
        gate(face.refine_style(&style), focus, disabled, on_press)
    }
}

/// OFF and ON in a frame, the current one filled: ON with the accent, OFF with the selected fill; locked, neither lit.
fn pair(face: Base, mark: &Mark, size: Size, dense: bool, disabled: bool, cx: &App) -> Base {
    let t = tokens(cx);
    let c = t.color;
    let words = words(cx);
    let [near, far] = mark.between();
    let (frame, rest, fill, ink) = match disabled {
        true => (c.stroke_1, c.text_4, c.neutral.soft, c.text_3),
        // On its way it is as far lit as it has come.
        false => {
            let way = (near + far) / 2.;
            (c.stroke_2, c.text_3, mix(c.selected, c.accent.base, way), mix(c.text_1, c.accent.fg, way))
        }
    };
    let (height, least) = sized(Some(size), t);
    // Inside the frame's corners: a cell's fill would cover a round one.
    let inner = inner_radius(Radius::Base, cx);
    // A longer word (a language's) widens its cell.
    let (least, pad) = if dense { (t.u(6.), t.u(1.)) } else { (least, t.u(1.5)) };
    let cell = |text: SharedString, at: usize| mark.item(at, cell(text, mix(rest, ink, mark.covers(at)), t).min_w(least).h_full().px(pad));
    let (off, on) = (cell(words.off, 0), cell(words.on, 1));
    let corners =
        Corners { top_left: inner * (1. - near), bottom_left: inner * (1. - near), top_right: inner * far, bottom_right: inner * far };
    let fill = mark.drawn(px(0.), move |at| quad(at, corners, fill, px(0.), fill, BorderStyle::Solid));
    face.h(height).border_1().border_color(frame).rounded(t.radius(Radius::Base)).child(fill).child(off).child(on)
}
