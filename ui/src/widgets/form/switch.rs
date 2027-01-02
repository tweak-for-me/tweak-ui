use std::rc::Rc;

use gpui_kit::{
    App, Axis, BorderStyle, ClickEvent, Corners, Div, ElementId, FocusHandle, Role as Aria, SharedString, Stateful, Window,
    base::{StyledExt, Switch as Base},
    div,
    prelude::*,
    px, quad,
};

use super::choice::{cell, sized};
use crate::{
    Radius, Text,
    motion::{fade, full, mix},
    tokens,
    widgets::{
        Size,
        control::{DISABLED, Focus, OnPress, Press, Primitive, gate, ring},
        forward::{bare, element},
        mark::Mark,
        text::text,
    },
    words::words,
};

/// A soft switch's height, and its thumb's.
const TRACK: f32 = 20.;
const KNOB: f32 = 16.;

/// A large pair's height and its cells' least width.
const LARGE: (f32, f32) = (30., 46.);

/// How the switch is drawn.
#[derive(Clone, Copy)]
struct Look {
    pair: bool,
    size: Size,
    dense: bool,
    large: bool,
    disabled: bool,
}

impl Look {
    fn new(pair: bool) -> Self {
        Self { pair, size: Size::Md, dense: false, large: false, disabled: false }
    }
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
    let base = Base::new(id.clone()).checked(on).accessibility_label(name).tab_stop(false).flex_none().cursor_pointer();
    // A locked pair is drawn locked, not faded.
    let base = if pair { base } else { base.styles(|styles| styles.disabled(|style| style.opacity(DISABLED))) };
    Switch { face: ring(base, false, cx), id, on, look: Look::new(pair), on_press: None }
}

impl Switch {
    /// Takes no press and no focus, and is read as disabled. As gpui-base's, a left press on it stops there: a pressable
    /// row under it does not get it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.look.disabled = disabled;
        self
    }

    /// The pair's height, a control's at `size` (medium unless said); a thumb keeps its own.
    pub fn size(mut self, size: Size) -> Self {
        self.look.size = size;
        self
    }

    /// Tighter cells for an off-on pair. A thumb keeps its own width.
    pub fn dense(mut self) -> Self {
        self.look.dense = true;
        self
    }

    /// A taller and wider off-on pair, for a far view; the row it is in takes the press too as a `switch_row`.
    pub fn large(mut self) -> Self {
        self.look.large = true;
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
        let Self { mut face, id, on, look, on_press } = self;
        let focus = Focus::of(&mut face);
        let (face, style) = bare(face);
        gate(look.draw(face, &id, on, window, cx).refine_style(&style), focus, look.disabled, on_press)
    }
}

/// A row that is one switch as a whole: its name, a line under it, and the switch's look at its end, a pair's `large`. For
/// a far view, and for `rows()`.
#[derive(IntoElement)]
pub struct SwitchRow {
    id: ElementId,
    name: SharedString,
    hint: Option<SharedString>,
    on: bool,
    disabled: bool,
    on_press: Option<OnPress>,
    root: Stateful<Div>,
}

pub fn switch_row(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool) -> SwitchRow {
    let id = id.into();
    SwitchRow { root: div().id(id.clone()), id, name: name.into(), hint: None, on, disabled: false, on_press: None }
}

impl SwitchRow {
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Takes no press and no focus, and is read as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

element!(SwitchRow, root, stateful);

impl RenderOnce for SwitchRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, hint, on, disabled, on_press, root } = self;
        let (root, style) = bare(root);
        let look = Look { large: true, disabled, ..Look::new(tokens(cx).character.solid_pick) };
        let shown = look.draw(div().flex_none(), &id, on, window, cx);
        let t = tokens(cx);
        let c = t.color;
        let faded = !look.pair && disabled;
        let words = div().flex().flex_col().flex_1().min_w_0().gap(t.px(2.)).child(text(Text::Name, name.clone(), cx).truncate()).children(
            hint.clone().map(|hint| text(Text::Hint, hint, cx).truncate().text_color(if disabled { c.text_4 } else { c.text_3 })),
        );
        let row = root
            .flex()
            .items_center()
            .gap(t.u(4.))
            .min_h(t.px(54.))
            .px(t.u(3.5))
            .py(t.u(1.5))
            .text_color(if disabled { c.text_4 } else { c.text_2 })
            .child(words)
            .child(shown.when(faded, |shown| shown.opacity(DISABLED)));
        // Rows touch: the ring stays inside its own.
        let row = ring(row.role(Aria::Switch).aria_label(name), true, cx).aria_toggled(on.into());
        let row = row.when_some(hint, |row, hint| row.aria_description(hint));
        let row = match on_press.filter(|_| !disabled) {
            Some(handler) => row
                .cursor_pointer()
                .hover(move |style| style.bg(c.hover).text_color(c.text_1))
                .on_press(move |event, window, cx| handler(event, window, cx)),
            None => row.when(disabled, |row| row.aria_disabled(true)),
        };
        row.refine_style(&style)
    }
}

impl Look {
    /// The switch `id` on `face`, where it is now.
    fn draw<E: Styled + ParentElement + FluentBuilder>(self, face: E, id: &ElementId, on: bool, window: &mut Window, cx: &mut App) -> E {
        let mark = Mark::of(id, usize::from(on), 2, Axis::Horizontal, window, cx);
        if self.pair { self.cells(face.flex(), &mark, cx) } else { thumb(face.flex(), id, &mark, on, window, cx) }
    }

    /// OFF and ON in a frame, the current one filled: ON with the accent, OFF with the selected fill; locked, neither lit.
    fn cells<E: Styled + ParentElement>(self, face: E, mark: &Mark, cx: &App) -> E {
        let t = tokens(cx);
        let c = t.color;
        let words = words(cx);
        let [near, far] = mark.between();
        let (frame, rest, fill, ink) = match self.disabled {
            true => (c.stroke_1, c.text_4, c.neutral.soft, c.text_3),
            // On its way it is as far lit as it has come.
            false => {
                let way = (near + far) / 2.;
                (c.stroke_2, c.text_3, mix(c.selected, c.accent.base, way), mix(c.text_1, c.accent.fg, way))
            }
        };
        let (height, least) = sized(Some(self.size), t);
        // Inside the frame's corners: a cell's fill would cover a round one.
        let inner = (t.radius(Radius::Base) - px(1.)).max(px(0.));
        // A longer word (a language's) widens its cell.
        let (height, least, pad) = match self {
            Self { large: true, .. } => (height.max(t.px(LARGE.0)), least.max(t.px(LARGE.1)), t.u(1.5)),
            Self { dense: true, .. } => (height, t.u(6.), t.u(1.)),
            _ => (height, least, t.u(1.5)),
        };
        let cell =
            |text: SharedString, at: usize| mark.item(at, cell(text, mix(rest, ink, mark.covers(at)), t).min_w(least).h_full().px(pad));
        let (off, on) = (cell(words.off, 0), cell(words.on, 1));
        let corners =
            Corners { top_left: inner * (1. - near), bottom_left: inner * (1. - near), top_right: inner * far, bottom_right: inner * far };
        let fill = mark.drawn(px(0.), move |at| quad(at, corners, fill, px(0.), fill, BorderStyle::Solid));
        face.h(height).border_1().border_color(frame).rounded(t.radius(Radius::Base)).child(fill).child(off).child(on)
    }
}

/// The soft switch: a thumb on a track.
fn thumb<E: Styled + ParentElement + FluentBuilder>(
    face: E,
    id: &ElementId,
    mark: &Mark,
    on: bool,
    window: &mut Window,
    cx: &mut App,
) -> E {
    let color = fade((id.clone(), "color"), on, window, cx);
    let t = tokens(cx);
    let (off_color, on_color) = (t.color.stroke_3, t.color.accent.base);
    let ([near, far], stretch) = (mark.between(), mark.stretch().min(1.));
    // The free room of the track, shared by `place`: the thumb stands right at any width the caller gives it.
    let room = |share: f32| div().flex_basis(px(0.)).flex_grow(share);
    // The accent pours in behind the thumb and drains after it.
    let poured = div().h_full().flex_basis(t.px(TRACK)).flex_grow(far).rounded(t.px(TRACK / 2.)).bg(on_color.opacity(color));
    let poured = div().absolute().inset_0().flex().child(poured).child(room(1. - far));
    let knob = div().flex_none().rounded(t.px(KNOB / 2.)).bg(t.color.thumb).shadow(vec![t.thumb_shadow.clone()]);
    let knob = knob.flex_basis(t.px(KNOB)).flex_grow(far - near).h(t.px(KNOB - 3. * stretch));
    let ground = if full(cx) { near } else { color };
    face.items_center()
        .w(t.px(34.))
        .h(t.px(TRACK))
        .p(t.px((TRACK - KNOB) / 2.))
        .rounded(t.px(TRACK / 2.))
        .relative()
        // At rest the track's own color is all: a second one would show through a faded switch.
        .bg(mix(off_color, on_color, ground))
        .when(far > near, |face| face.child(poured))
        .child(room(near))
        .child(knob)
        .child(room(1. - far))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::testing::{click, press, sample};

    #[test]
    fn a_switch_row_is_one_stop_pressed_anywhere_and_a_disabled_one_is_none() {
        let presses = Rc::new(Cell::new((0, 0)));
        let seen = presses.clone();
        let (mut cx, window, _) = sample(300., move |_, _| {
            let (on, off) = (seen.clone(), seen.clone());
            let add = |to: &Rc<Cell<(u32, u32)>>, (live, dead)| to.set((to.get().0 + live, to.get().1 + dead));
            div()
                .child(switch_row("dead", "Dead", true).disabled(true).on_press(move |_, _, _| add(&off, (0, 1))))
                .child(switch_row("live", "Live", true).on_press(move |_, _, _| add(&on, (1, 0))))
                .into_any_element()
        });
        click(&mut cx, window, 20., 27.);
        click(&mut cx, window, 20., 54. + 27.);
        click(&mut cx, window, 280., 54. + 27.);
        assert_eq!(presses.get(), (2, 0), "on its name and on its switch");
        press(&mut cx, window, "space shift-tab tab space");
        assert_eq!(presses.get(), (4, 0), "the only stop of the two");
    }
}
