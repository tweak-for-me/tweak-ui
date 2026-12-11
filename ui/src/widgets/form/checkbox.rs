use gpui_kit::{
    App, ClickEvent, Div, ElementId, FocusHandle, Hsla, SharedString, Window,
    base::{Checkbox as Base, CheckboxState, StateStyle, StyledExt},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

use crate::{
    Radius, Text, Tokens, tokens,
    widgets::{
        button::{Size, glyph},
        control::{DISABLED, Focus, OnPress, Primitive, gate, ring},
        forward::{bare, element},
        icon,
        text::styled,
    },
};

const SIDE: f32 = 16.;
const GLYPH: f32 = 12.;
/// The labelled row's group: hovering its words washes the box.
const GROUP: &str = "checkbox";

/// A checkbox's state; `Mixed` is a select-all over some of its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Off,
    On,
    Mixed,
}

impl From<bool> for Check {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

/// A checkbox named `name`, in the kit's look over gpui-base's: its role, focus and state are the primitive's. It is an
/// element as any other: styled (`.w(..)`, `.ml_auto()`), given a `.tip(..)`, a `.hover(..)` in place of the kit's wash, a
/// `.tab_index(..)`, a `.tab_stop(..)` or a `.track_focus(..)`. `disabled` gates `on_press`, not a raw `on_click`. Without
/// `on_press` it is a look-only sample: no tab stop, unless the caller says so. `.labelled()` shows the name beside the
/// box, both one control: a row that takes the press, the ring and the dimming of `disabled`.
#[derive(IntoElement)]
pub struct Checkbox {
    face: Base,
    name: SharedString,
    check: Check,
    glyphs: (&'static str, &'static str),
    labelled: bool,
    disabled: bool,
    on_press: Option<OnPress>,
}

pub fn checkbox(id: impl Into<ElementId>, name: impl Into<SharedString>, check: impl Into<Check>, cx: &App) -> Checkbox {
    let (name, check) = (name.into(), check.into());
    let face = primitive(id, check, name.clone(), cx);
    Checkbox { face, name, check, glyphs: (glyph::CHECK, glyph::MINUS), labelled: false, disabled: false, on_press: None }
}

/// The primitive a checkbox and a tile are: state, name, the ring, dimmed when disabled, no tab stop until pressable.
pub(super) fn primitive(id: impl Into<ElementId>, check: Check, name: SharedString, cx: &App) -> Base {
    let state = match check {
        Check::Off => CheckboxState::Unchecked,
        Check::On => CheckboxState::Checked,
        Check::Mixed => CheckboxState::Indeterminate,
    };
    let face = Base::new(id).state(state).accessibility_label(name).tab_stop(false);
    ring(face.styles(|styles| styles.disabled(|style| style.opacity(DISABLED))), false, cx)
}

/// The box's size, shape and edge.
fn frame<E: Styled>(element: E, edge: Hsla, t: &Tokens) -> E {
    element.size(px(SIDE)).flex().flex_none().items_center().justify_center().rounded(t.radius(Radius::Sm)).border_1().border_color(edge)
}

/// A look-only box, filled with `mark`'s glyph, else its `edge`: the labelled checkbox's and a tile's.
pub(super) fn tick(mark: Option<&'static str>, edge: Hsla, t: &Tokens) -> Div {
    let c = t.color;
    frame(div(), edge, t)
        .when_some(mark, |tick, path| tick.bg(c.accent.base).border_color(c.accent.base).child(icon(path, GLYPH, c.accent.fg)))
}

impl Checkbox {
    /// The svgs of `On` and `Mixed`, paths in the app's assets, over the stock check and minus.
    pub fn glyphs(mut self, on: &'static str, mixed: &'static str) -> Self {
        self.glyphs = (on, mixed);
        self
    }

    /// The name beside the box, in the label role: box and words are one control.
    pub fn labelled(mut self) -> Self {
        self.labelled = true;
        self
    }

    /// Takes no press and no focus, and is read as disabled; a label is dimmed with the box.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

element!(Checkbox, face, stateful);

impl Primitive for Base {
    fn own(self, disabled: bool, index: Option<isize>, stop: bool, handle: Option<&FocusHandle>) -> Self {
        self.disabled(disabled).when_some(index, Self::tab_index).tab_stop(stop).when_some(handle, Self::track_focus)
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { mut face, name, check, glyphs, labelled, disabled, on_press } = self;
        let t = tokens(cx);
        let c = t.color;
        let focus = Focus::of(&mut face);
        let own_hover = face.interactivity().has_hover();
        // The kit's style goes under the caller's, which `refine_style` lays back over it.
        let (face, style) = bare(face);
        let wash = (!own_hover && check == Check::Off && !disabled).then_some(c.hover);
        let mark = match check {
            Check::Off => None,
            Check::On => Some(glyphs.0),
            Check::Mixed => Some(glyphs.1),
        };
        let filled = move |style: StateStyle| style.bg(c.accent.base).border_color(c.accent.base);
        let face = face.cursor_pointer();
        let face = match labelled {
            false => frame(face, c.stroke_2, t)
                .styles(|styles| styles.checked(filled).indeterminate(filled))
                .when_some(wash, |face, wash| face.hover(move |style| style.bg(wash)))
                .when_some(mark, |face, path| face.child(icon(path, GLYPH, c.accent.fg))),
            true => {
                let boxed = tick(mark, c.stroke_2, t).when_some(wash, |boxed, wash| boxed.group_hover(GROUP, move |style| style.bg(wash)));
                let words = styled(div(), Text::Label, t)
                    .text_size(t.text(t.character.controls[Size::Md as usize].text))
                    .text_color(c.text_2)
                    .child(name);
                face.group(GROUP).flex().items_center().gap(t.u(2.)).child(boxed).child(words)
            }
        };
        gate(face.refine_style(&style), focus, disabled, on_press)
    }
}
