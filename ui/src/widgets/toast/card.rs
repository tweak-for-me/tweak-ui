use std::sync::Arc;

use gpui_kit::{
    App, Bounds, Corners, Div, FontWeight, Hsla, IntoElement, Pixels, RenderImage, Rgba, Stateful, TextTransform, canvas, div, prelude::*,
    px, size,
};
use image::{Frame, RgbaImage};

use super::{Action, Toast, stock};
use crate::{
    Role, Text, tokens,
    widgets::{Size, Variant, button::leading_icon, caption, clipped, icon, pop, pop_inner_radius, pressable},
};

pub(super) const WIDTH: Pixels = px(300.);
pub(super) const CLOSE: f32 = 24.;

pub(super) fn face(id: u64, toast: &Toast, actions: impl Iterator<Item = Stateful<Div>>, close: Stateful<Div>, cx: &App) -> Div {
    let t = tokens(cx);
    let c = &t.color;
    let ink = if toast.role == Role::Neutral { c.text_2 } else { c.tone(toast.role).ink };
    let lead = toast.glyph.or_else(|| stock(toast.role)).map(|path| icon(path, 16., ink).mt(px(2.)));
    let (subject, detail) = toast.words();
    let title = clipped(("toast-title", id), Text::Name, subject)
        .min_w_0()
        .whitespace_normal()
        .line_clamp(if detail.is_some() { 2 } else { 3 })
        .text_transform(TextTransform::None)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c.text_1);
    let header = div().flex().min_h(px(20.)).pr(px(CLOSE)).gap(t.u(1.75)).children(lead).child(title);
    let description = detail
        .map(|words| clipped(("toast-description", id), t.character.note, words).whitespace_normal().line_clamp(3).text_color(c.text_2));
    let footer = (!toast.actions.is_empty()).then(|| {
        div().mt(t.u(1.5)).flex().flex_wrap().gap(t.u(1.5)).when(toast.actions.len() > 1, |row| row.justify_end()).children(actions)
    });
    // Last in the tree so Tab reaches the actions before Dismiss.
    let close = close.absolute().top(t.u(2.5) - px(2.)).right(t.u(2.));
    pop(cx)
        .relative()
        .flex()
        .flex_col()
        .gap(t.u(1.))
        .px(t.u(3.5))
        .py(t.u(2.5))
        .child(wash(id, ink, pop_inner_radius(cx)))
        .child(header)
        .children(description)
        .children(footer)
        .child(close)
}

pub(super) fn action(id: (&'static str, u64), action: &Action, variant: Variant, role: Role, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let label = caption("caption", action.label.clone(), Size::Sm, cx).min_w_0().text_transform(TextTransform::None);
    pressable(id, action.label.clone(), variant, role, Size::Sm, cx)
        .max_w_full()
        .gap(t.u(1.5))
        .px(t.u(2.5))
        .when_some(action.glyph, |face, path| leading_icon(face, path, variant, role, Size::Sm, cx))
        .child(label)
}

// GPUI quads have only linear gradients. Keep a small radial texture for the life of the card, not its changing height.
fn wash(id: u64, ink: Hsla, radius: Pixels) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let image = window.with_global_id(("toast-wash", id).into(), |key, window| {
                window.with_element_state(key, |last: Option<(Hsla, Arc<RenderImage>)>, _| {
                    let image = match last {
                        Some((old, image)) if old == ink => image,
                        _ => gradient(ink),
                    };
                    (image.clone(), (ink, image))
                })
            });
            let area = Bounds::new(bounds.origin, size(px(144.), px(84.)));
            let mut corners = Corners::all(radius);
            if area.size.height < bounds.size.height {
                corners.bottom_left = px(0.);
                corners.bottom_right = px(0.);
            }
            if area.size.width < bounds.size.width {
                corners.top_right = px(0.);
                corners.bottom_right = px(0.);
            }
            // All but the last row and column of texels: there the filter mixes in the next picture of the atlas.
            let seen = bounds.intersect(&Bounds::new(area.origin, area.size - size(px(3.), px(3.))));
            let _ = window.paint_image(seen, area, corners, image, 0, false);
        },
    )
    .absolute()
    .inset_0()
}

fn gradient(ink: Hsla) -> Arc<RenderImage> {
    let Rgba { r, g, b, a } = ink.into();
    let byte = |v: f32| (v * 255.).round() as u8;
    let pixels = RgbaImage::from_fn(48, 28, |x, y| {
        let distance = ((x as f32 + 0.5) / 48.).hypot((y as f32 + 0.5) / 28.);
        image::Rgba([byte(b), byte(g), byte(r), byte(a * 0.16 * (1. - distance).max(0.))])
    });
    Arc::new(RenderImage::new([Frame::new(pixels)]))
}
