use gpui_kit::{
    App, BoxShadow, Div, ElementId, Hsla, InteractiveElement, MouseButton, Outline, ParentElement, Pixels, Rgba, Role as Aria,
    SharedString, Stateful, Styled, Svg, Toggled, div, prelude::*, px, svg,
};

use super::{
    clipped::{Clipped, cap_style, clipped, keycap},
    control::control,
    feedback::spinner,
    text::styled,
};
use crate::{
    Radius, Role, Text, Tokens,
    effects::{Decorate, Surface},
    scaled, tokens,
};

/// A busy button's opacity: between one that waits for a press and one that takes none.
const BUSY: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Solid,
    Soft,
    Outline,
    Ghost,
    /// Text in a line, in the body's style whatever the size: no face, an underline on hover.
    Link,
}

/// Heights follow the style, never density.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Sm,
    Md,
    Lg,
}

/// A button named by its caption; the caller adds `on_press`.
pub fn button(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    variant: Variant,
    role: Role,
    size: Size,
    cx: &App,
) -> Stateful<Div> {
    let text = text.into();
    pressable(id, text.clone(), variant, role, size, cx).child(text)
}

/// A `button` whose press is under way: a glyph turns before its caption. It takes no press, and keeps the focus it had.
pub fn busy_button(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    variant: Variant,
    role: Role,
    size: Size,
    cx: &App,
) -> Stateful<Div> {
    let text = text.into();
    let t = tokens(cx);
    let side = (t.text(t.character.controls[size as usize].text) * 1.3).round();
    let turning = spinner(glyph::LOADER, 0., inks(t, variant, role).0, cx).size(side);
    let face = pressable(id, text.clone(), variant, role, size, cx).child(turning).child(text);
    face.tab_index(0).opacity(BUSY).cursor_default().no_hover().aria_disabled(true)
}

/// A `button` with the icon at `glyph` before its caption, drawn in the caption's color at rest and under the pointer.
pub fn button_with_icon(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    glyph: &'static str,
    variant: Variant,
    role: Role,
    size: Size,
    cx: &App,
) -> Stateful<Div> {
    let text = text.into();
    let face = pressable(id, text.clone(), variant, role, size, cx);
    leading_icon(face, glyph, variant, role, size, cx).child(text)
}

pub(super) fn leading_icon(face: Stateful<Div>, glyph: &'static str, variant: Variant, role: Role, size: Size, cx: &App) -> Stateful<Div> {
    const GROUP: &str = "button-icon";
    let t = tokens(cx);
    let (rest, lit) = inks(t, variant, role);
    let side = (t.text(t.character.controls[size as usize].text) * 1.3).round();
    face.group(GROUP).child(icon(glyph, 0., rest).size(side).group_hover(GROUP, move |style| style.text_color(lit)))
}

/// A face's caption color at rest and under the pointer.
fn inks(t: &Tokens, variant: Variant, role: Role) -> (Hsla, Hsla) {
    let (c, tone) = (&t.color, t.color.tone(role));
    let neutral = role == Role::Neutral;
    match variant {
        Variant::Solid => (tone.fg, tone.fg),
        Variant::Soft => (tone.ink, tone.ink),
        Variant::Outline | Variant::Link | Variant::Ghost if neutral => (c.text_2, c.text_1),
        Variant::Ghost if role != Role::Danger => (tone.ink, c.text_1),
        Variant::Outline | Variant::Link | Variant::Ghost => (tone.ink, tone.ink),
    }
}

/// A face's fill at rest (none: what is under it shows) and under the pointer; over media, the scrim under both.
fn fills(t: &Tokens, variant: Variant, role: Role, media: bool) -> (Option<Hsla>, Hsla) {
    let (c, tone) = (&t.color, t.color.tone(role));
    let (fill, lifted) = match variant {
        Variant::Solid => (Some(tone.base), tone.hover),
        Variant::Soft => (Some(tone.soft), tone.soft_hover),
        Variant::Outline => (None, c.hover),
        Variant::Ghost => (None, if role == Role::Danger { tone.soft } else { c.hover }),
        Variant::Link => unreachable!("a link has no face"),
    };
    match media {
        true => (Some(over(fill.unwrap_or_default(), c.scrim)), over(lifted, c.scrim)),
        false => (fill, lifted),
    }
}

/// `top` laid on `under`, alpha and all (source-over): `Hsla::blend` keeps `under`'s alpha, which would let a
/// translucent hover show more of the media than its own face does.
fn over(top: Hsla, under: Hsla) -> Hsla {
    match top.a {
        ..=0. => return under,
        1.0.. => return top,
        _ => {}
    }
    let (t, u) = (Rgba::from(top), Rgba::from(under));
    let a = t.a + u.a * (1. - t.a);
    let mix = |top: f32, under: f32| (top * t.a + under * u.a * (1. - t.a)) / a;
    Rgba { r: mix(t.r, u.r), g: mix(t.g, u.g), b: mix(t.b, u.b), a }.into()
}

/// A `pressable`'s caption cut where it does not fit, as `button` draws its text at `size`.
pub fn caption(id: impl Into<ElementId>, text: impl Into<SharedString>, size: Size, cx: &App) -> Clipped {
    let t = tokens(cx);
    clipped(id, Text::Label, text).text_size(t.text(t.character.controls[size as usize].text))
}

/// Ends `face`, a control of `size` drawn as `variant` in `role`, with a keycap of `keys` as a text field's side: as far
/// from its end as from its top and bottom, as tall as that leaves; on a solid face, in its caption's ink.
pub fn capped(
    face: Stateful<Div>,
    id: impl Into<ElementId>,
    keys: impl Into<SharedString>,
    variant: Variant,
    role: Role,
    size: Size,
    cx: &App,
) -> Stateful<Div> {
    end(face, keycap(id, keys, cx), variant, role, size, cx)
}

/// `capped` with a `cap` the caller made, a `keycap_button` that binds a key: a press on it is its own, the face's does
/// not fire. A `toggle`'s `variant` and `role` are `toggle_look`'s.
pub fn capped_with(face: Stateful<Div>, cap: Clipped, variant: Variant, role: Role, size: Size, cx: &App) -> Stateful<Div> {
    // The face never sees the press start: released over the face, it is still no press of the face.
    end(face, cap.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()), variant, role, size, cx)
}

/// A key's distance from its button's end, top and bottom, over a 1 px edge drawn or not. A small one has no room for more.
fn cap_inset(size: Size, cx: &App) -> Pixels {
    tokens(cx).u(if size == Size::Sm { 0.75 } else { 1.25 }) + px(1.)
}

/// A look-only cap's press is the face's.
fn end(face: Stateful<Div>, cap: Clipped, variant: Variant, role: Role, size: Size, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let inset = cap_inset(size, cx);
    let height = px(t.character.controls[size as usize].height) - inset * 2.;
    // At the end of a face wider than its content too.
    let cap = cap.flex_none().ml_auto().h(height).py(px(0.)).px(t.u(1.5));
    let cap = match variant {
        Variant::Solid => {
            let ink = inks(t, variant, role).0;
            cap.bg(ink.opacity(0.)).border_color(ink.opacity(0.45)).text_color(ink)
        }
        _ => cap,
    };
    face.pr(inset).child(cap)
}

/// The variant and role of a `toggle` that is `on`.
pub fn toggle_look(on: bool) -> (Variant, Role) {
    if on { (Variant::Soft, Role::Accent) } else { (Variant::Outline, Role::Neutral) }
}

/// A button that is on or off, named `name`: a soft accent when on, an outline when off. The caller adds `on_press`;
/// a group of them to pick from is `segmented`. `capped_with` ends it with a key.
pub fn toggle(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool, size: Size, cx: &App) -> Stateful<Div> {
    let (variant, role) = toggle_look(on);
    button(id, name, variant, role, size, cx).aria_toggled(if on { Toggled::True } else { Toggled::False })
}

/// An independent choice. The shortcut is part of the face, not a second button.
pub fn toggle_chip(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    glyph: &'static str,
    keys: impl Into<SharedString>,
    on: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = tokens(cx);
    let name = name.into();
    let (variant, role) = toggle_look(on);
    let (ink, edge) = if on { (t.color.text_1, t.color.accent.edge) } else { (t.color.text_3, t.color.stroke_1) };
    let size = t.text(t.character.controls[Size::Md as usize].text);
    let label = styled(div(), Text::Name, t)
        .text_size(size)
        .flex_1()
        .min_w_0()
        .truncate()
        .when(!on, |label| label.line_through())
        .child(name.clone());
    let cap = cap_style(styled(div(), Text::Tag, t), cx).px(t.u(1.25)).py_0().min_h(t.u(5.)).truncate().child(keys.into());
    let inset = cap_inset(Size::Sm, cx);
    pressable(id, name, variant, role, Size::Sm, cx)
        .aria_toggled(on.into())
        .h_auto()
        .min_h(px(t.character.controls[Size::Sm as usize].height))
        .py(inset)
        .max_w_full()
        .overflow_hidden()
        .pl(t.u(2.))
        .pr(inset)
        .gap(t.u(1.5))
        .shadow(vec![outline(edge)])
        .text_color(ink)
        .child(icon(glyph, 0., ink).size(size.round()))
        .child(label)
        .child(cap)
}

pub(super) fn outline(color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color).spread_radius(px(1.)).inset()
}

/// A button's face and caption style with no content: the caller adds icons, text and `on_press`.
pub fn pressable(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    variant: Variant,
    role: Role,
    size: Size,
    cx: &App,
) -> Stateful<Div> {
    pressable_on_media(false, id, name, variant, role, size, cx)
}

/// `pressable`, laid over media (art, a video) while `media`: the scrim stays under its face at rest and under the
/// pointer, where a hover's wash alone would let the media through.
pub fn pressable_on_media(
    media: bool,
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    variant: Variant,
    role: Role,
    size: Size,
    cx: &App,
) -> Stateful<Div> {
    let t = tokens(cx);
    let tone = t.color.tone(role);
    let sizing = t.character.controls[size as usize];
    let (rest, lit) = inks(t, variant, role);
    let base = |text| styled(div(), text, t).id(id).flex().flex_none().items_center().justify_center().cursor_pointer();
    // A link reads as the text around it, a small one as a hint; a button has a face of its size.
    if variant == Variant::Link {
        let link = base(if size == Size::Sm { Text::Hint } else { Text::Body })
            .text_color(rest)
            // In a tone it is one at a glance, by more than its color.
            .when(role != Role::Neutral, |link| link.underline().text_decoration_color(tone.edge))
            .hover(move |style| style.text_color(lit).underline().text_decoration_color(lit));
        return control(link, Aria::Button, name, cx);
    }
    let base = base(Text::Label)
        .gap(t.u(2.5))
        .h(px(sizing.height))
        .px(t.px(if size == Size::Lg { 16. } else { 12. }))
        .rounded(t.radius(Radius::Base))
        .text_size(t.text(sizing.text));
    let (fill, lifted) = fills(t, variant, role, media);
    // A solid or soft face's caption keeps its color under the pointer: a caller's own one too.
    let lights = matches!(variant, Variant::Outline | Variant::Ghost);
    let face = base.text_color(rest).when_some(fill, |face, fill| face.bg(fill)).hover(move |style| {
        let style = style.bg(lifted);
        if lights { style.text_color(lit) } else { style }
    });
    let face = if variant == Variant::Outline { face.shadow(vec![outline(tone.edge)]) } else { face };
    if variant != Variant::Solid {
        return control(face, Aria::Button, name, cx);
    }
    // Apart from the fill, often the ring's own color.
    let apart = Outline { color: t.color.accent.ink, width: t.px(2.), offset: t.px(2.) };
    control(face.decorate(Surface::SolidButton, cx), Aria::Button, name, cx).focus_outline(apart)
}

pub(super) mod glyph {
    // Widgets take static paths, but the upstream bundle takes icon names.
    macro_rules! glyphs {
        ($($key:ident: $icon:ident = $file:literal),* $(,)?) => {
            gpui_kit::assets::icon_assets!(pub WidgetAssets, [$($icon),*]);
            $(pub const $key: &str = concat!("icons/", $file, ".svg");)*
            #[cfg(test)]
            pub const ALL: &[&str] = &[$($key),*];
        };
    }

    glyphs! {
        FILE: File = "file",
        CHECK: Check = "check",
        MINUS: Minus = "minus",
        PLUS: Plus = "plus",
        X: Close = "close",
        CHEVRON_DOWN: ChevronDown = "chevron-down",
        CHEVRON_UP: ChevronUp = "chevron-up",
        CHEVRON_LEFT: ChevronLeft = "chevron-left",
        CHEVRON_RIGHT: ChevronRight = "chevron-right",
        CIRCLE_CHECK: CircleCheck = "circle-check",
        TRIANGLE_ALERT: TriangleAlert = "triangle-alert",
        CIRCLE_X: CircleX = "circle-x",
        INFO: Info = "info",
        EYE: Eye = "eye",
        EYE_OFF: EyeOff = "eye-off",
        LOADER: LoaderCircle = "loader-circle",
    }
}

/// An svg at `path` in the app's assets, in `color`: an icon takes no color from its parent.
pub fn icon(path: &'static str, size: f32, color: impl Into<Hsla>) -> Svg {
    svg().path(path).size(scaled(size)).flex_none().text_color(color)
}

/// A `side` px square around `glyph`, which lights on hover; `name` says what it does. The caller adds `on_press`.
pub fn icon_button(id: impl Into<ElementId>, name: impl Into<SharedString>, glyph: Svg, side: f32, cx: &App) -> Stateful<Div> {
    const GROUP: &str = "icon-button";
    let t = tokens(cx);
    let (hover, lit) = (t.color.hover, t.color.text_1);
    let square = div()
        .id(id)
        .group(GROUP)
        .size(t.px(side))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(t.radius(Radius::Sm))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(glyph.group_hover(GROUP, move |style| style.text_color(lit)));
    control(square, Aria::Button, name, cx)
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use gpui_kit::{App, AssetSource, ClickEvent, Context, IntoElement, Render, Window, assets::Assets, div, prelude::*, px};

    use super::{Size, Variant, capped, capped_with, fills, glyph, inks, pressable, toggle, toggle_chip, toggle_look};
    use crate::{
        Role,
        testing::{app, click, draw, release_at, window_of},
        tokens,
        widgets::{Press, keycap_button},
    };

    #[test]
    fn an_icon_follows_its_captions_color() {
        let cx = app();
        cx.update(|cx| {
            let (t, c) = (tokens(cx), &tokens(cx).color);
            assert_eq!(inks(t, Variant::Ghost, Role::Neutral), (c.text_2, c.text_1));
            assert_eq!(inks(t, Variant::Solid, Role::Accent), (c.accent.fg, c.accent.fg));
            assert_eq!(inks(t, Variant::Ghost, Role::Danger), (c.tone(Role::Danger).ink, c.tone(Role::Danger).ink));
        });
    }

    #[test]
    fn a_face_over_media_keeps_the_scrim_under_its_hover() {
        let cx = app();
        cx.update(|cx| {
            let (t, c) = (tokens(cx), &tokens(cx).color);
            assert_eq!(fills(t, Variant::Outline, Role::Neutral, false), (None, c.hover));
            let (fill, lifted) = fills(t, Variant::Outline, Role::Neutral, true);
            assert_eq!(fill, Some(c.scrim));
            assert!(lifted.a >= c.scrim.a && lifted != c.scrim, "the hover lights the face and shows no more of the media");
            // A solid face hides what is under it already.
            assert_eq!(fills(t, Variant::Solid, Role::Accent, true), (Some(c.accent.base), c.accent.hover));
            let (_, solid) = fills(t, Variant::Solid, Role::Neutral, true);
            assert!(solid.a > c.neutral.hover.a, "a translucent hover over the scrim is more opaque than alone");
        });
    }

    #[test]
    fn every_widget_glyph_matches_the_native_bundle() {
        for path in glyph::ALL {
            let native = Assets.load(path).unwrap().unwrap_or_else(|| panic!("missing native glyph: {path}"));
            let embedded = glyph::WidgetAssets.load(path).unwrap().unwrap_or_else(|| panic!("missing widget glyph: {path}"));
            assert_eq!(native, embedded, "{path}");
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Face {
        Button,
        Toggle,
        Chip(bool),
        /// `capped`'s keycap, a look only.
        Looked,
    }

    /// A 300 px capped face and what a press on each of its parts reached.
    struct Capped {
        face: Face,
        faces: Rc<Cell<usize>>,
        caps: Rc<Cell<usize>>,
    }

    impl Render for Capped {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (faces, caps) = (self.faces.clone(), self.caps.clone());
            let cap = keycap_button("cap", "K", "Bind", cx).on_press(move |_, _, _| caps.set(caps.get() + 1));
            let on = move |_: &ClickEvent, _: &mut Window, _: &mut App| faces.set(faces.get() + 1);
            let button = || pressable("face", "Face", Variant::Solid, Role::Accent, Size::Md, cx).w(px(300.)).child("Face");
            let (variant, role) = (Variant::Solid, Role::Accent);
            div().child(match self.face {
                Face::Button => capped_with(button().on_press(on), cap, variant, role, Size::Md, cx),
                Face::Toggle => {
                    let (variant, role) = toggle_look(true);
                    capped_with(toggle("face", "Freeze", true, Size::Md, cx).w(px(300.)).on_press(on), cap, variant, role, Size::Md, cx)
                }
                Face::Chip(selected) => toggle_chip("face", "Star", "icons/star.svg", "K", selected, cx).w(px(300.)).on_press(on),
                Face::Looked => capped(button().on_press(on), "cap", "K", variant, role, Size::Md, cx),
            })
        }
    }

    /// What a click on the cap, one on the face, and a press on the cap released on the face reached: (faces, caps).
    fn presses(face: Face) -> [(usize, usize); 3] {
        let mut cx = app();
        let (faces, caps) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let window = window_of(&mut cx, {
            let (faces, caps) = (faces.clone(), caps.clone());
            move |_| Capped { face, faces, caps }
        });
        draw(&mut cx, window);
        let mut seen = [(0, 0); 3];
        click(&mut cx, window, 282., 16.);
        seen[0] = (faces.get(), caps.get());
        click(&mut cx, window, 20., 16.);
        seen[1] = (faces.get(), caps.get());
        release_at(&mut cx, window, (282., 16.), (20., 16.));
        seen[2] = (faces.get(), caps.get());
        seen
    }

    #[test]
    fn a_press_on_a_keys_button_cap_is_its_alone_even_released_on_the_face_and_a_look_only_cap_is_the_faces() {
        for face in [Face::Button, Face::Toggle] {
            assert_eq!(presses(face), [(0, 1), (1, 1), (1, 1)], "{face:?}");
        }
        for face in [Face::Looked, Face::Chip(true), Face::Chip(false)] {
            assert_eq!(presses(face)[..2], [(1, 0), (2, 0)], "{face:?}");
        }
    }
}
