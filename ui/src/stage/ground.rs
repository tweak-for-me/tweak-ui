//! The theme's own stage: its color, the accent's soft blobs and a dot or line pattern.

use std::sync::Arc;

use gpui_kit::{
    Bounds, Corners, Edges, ElementId, Hsla, Pixels, Point, RenderImage, Rgba, Size, SpriteBuffer, SpriteCamera, SpriteInstance, Window,
    fill, point, px, size,
};
use image::{Frame, RgbaImage};

use crate::{self as kit, Pattern, StageLook};

/// The look over `bounds`; keeps its picture under `id`.
pub(super) fn paint(id: ElementId, look: &Arc<StageLook<Hsla>>, bounds: Bounds<Pixels>, window: &mut Window) {
    if bounds.is_empty() {
        return release(id, window);
    }
    if let Some(effect) = look.effect {
        release(id, window);
        return crate::effects::paint(effect, look.base, bounds, window);
    }
    paint_ground(id.clone(), look, bounds, window);
    // One layer orders the whole pattern at once; a pattern quad over the window would shade every pixel.
    window.paint_layer(|window| match look.pattern {
        Some(Pattern::Dots { step, color }) => {
            if !paint_dots(id, (step, color), bounds, window) {
                for at in dots(step, bounds.size) {
                    window.paint_quad(fill(Bounds::new(bounds.origin + at, size(DOT, DOT)), color).corner_radii(DOT / 2.));
                }
            }
        }
        Some(Pattern::Grid { step, color }) => paint_grid(window, bounds, step, color, Corners::default()),
        None => {}
    });
}

const DOT: Pixels = px(2.);

/// The top left of each dot in `area`, one in the middle of every `step` px.
fn dots(step: f32, area: Size<Pixels>) -> impl Iterator<Item = Point<Pixels>> {
    let along = move |side: Pixels| (0..).map(move |i| px(step * (i as f32 + 0.5)) - DOT / 2.).take_while(move |at| *at < side);
    along(area.height).flat_map(move |y| along(area.width).map(move |x| point(x, y)))
}

/// The dots the renderer keeps for a look, a size and a scale.
struct Dots {
    of: (f32, Hsla, Size<Pixels>, f32),
    buffer: SpriteBuffer,
    count: usize,
}

/// The pattern as one draw: a quad for each of its thousands of dots is copied and sorted every frame. False where the
/// renderer keeps no sprites.
fn paint_dots(id: ElementId, (step, color): (f32, Hsla), bounds: Bounds<Pixels>, window: &mut Window) -> bool {
    let of = (step, color, bounds.size, window.scale_factor());
    window.with_global_id(id, |id, window| {
        window.with_element_state(id, |kept: Option<Option<Dots>>, window| {
            let mut kept = kept.flatten().filter(|kept| kept.of == of).or_else(|| Dots::new(of, window));
            let middle = bounds.size.center();
            let anchor = [middle.x.as_f32(), middle.y.as_f32()];
            let camera = SpriteCamera { center: [0.; 2], axis: [1., 0.], anchor, hidden: [None; 2] };
            let drawn = kept.as_mut().is_none_or(|kept| window.paint_sprite_buffer(bounds, camera, &mut kept.buffer, 0..kept.count));
            (drawn, kept)
        })
    })
}

impl Dots {
    /// `None`: an area too small for one.
    fn new(of: (f32, Hsla, Size<Pixels>, f32), window: &Window) -> Option<Self> {
        let (step, color, area, scale) = of;
        let snapped = |v| window.pixel_snap(v).as_f32();
        let points: Vec<_> =
            dots(step, area).zip(0..).map(|(at, id)| SpriteInstance { position: [snapped(at.x), snapped(at.y)], slot: 0, id }).collect();
        let (image, count) = (dot(color, scale), points.len());
        let mut buffer = SpriteBuffer::new(points, image.size(0), 1)?;
        buffer.set_image(0, image);
        Some(Self { of, buffer, count })
    }
}

/// A dot with the edge the quad shader gives a round one, as BGRA like GPUI's images.
fn dot(color: Hsla, scale: f32) -> Arc<RenderImage> {
    let across = DOT.as_f32() * scale;
    let side = across.ceil();
    let Rgba { r, g, b, a } = color.into();
    let texels = RgbaImage::from_fn(side as u32, side as u32, |x, y| {
        let from = |at: u32| at as f32 + 0.5 - side / 2.;
        let coverage = (0.5 + across / 2. - from(x).hypot(from(y))).clamp(0., 1.);
        bgra([r, g, b, a * coverage])
    });
    Arc::new(RenderImage::new([Frame::new(texels)]))
}

/// A texel in the byte order of GPUI's images: blue, green, red, alpha.
pub(crate) fn bgra([r, g, b, a]: [f32; 4]) -> image::Rgba<u8> {
    let byte = |v: f32| (v * 255.).round() as u8;
    image::Rgba([byte(b), byte(g), byte(r), byte(a)])
}

/// A 1 px line every `step` px over `bounds`: GPUI has no repeating backgrounds.
pub(crate) fn paint_grid(window: &mut Window, bounds: Bounds<Pixels>, step: f32, color: Hsla, corners: Corners<Pixels>) {
    grid_lines(bounds, step, corners, |line| window.paint_quad(fill(line, color)));
}

fn grid_lines(bounds: Bounds<Pixels>, step: f32, corners: Corners<Pixels>, mut draw: impl FnMut(Bounds<Pixels>)) {
    let r = corners.clamp_radii_for_quad_size(bounds.size);
    let step = px(step.max(1.));
    for vertical in [true, false] {
        let (span, start, end) = if vertical {
            (bounds.size.width, [r.top_left, r.top_right], [r.bottom_left, r.bottom_right])
        } else {
            (bounds.size.height, [r.top_left, r.bottom_left], [r.top_right, r.bottom_right])
        };
        let mut at = step - px(1.);
        while at < span {
            let width = px(1.).min(span - at);
            let mid = at + width / 2.;
            let inset = |[a, b]: [Pixels; 2]| arc_inset(a, mid).max(arc_inset(b, span - mid));
            let (a, b) = (inset(start), inset(end));
            draw(if vertical {
                Bounds::new(bounds.origin + point(at, a), size(width, bounds.size.height - a - b))
            } else {
                Bounds::new(bounds.origin + point(a, at), size(bounds.size.width - a - b, width))
            });
            at += step;
        }
    }
}

/// Distance to the circular edge at the center of a grid line.
fn arc_inset(radius: Pixels, distance: Pixels) -> Pixels {
    if distance >= radius {
        return px(0.);
    }
    let (r, d) = (radius.as_f32(), distance.as_f32().max(0.));
    px(r - (d * (2. * r - d)).sqrt())
}

pub(super) fn release(id: ElementId, window: &mut Window) {
    texture(id, None, window);
}

/// The base and its blobs as one coarse picture, drawn again only for a new look or size: a blob as a blurred shadow
/// costs the GPU its whole area every frame.
struct Ground {
    look: Arc<StageLook<Hsla>>,
    size: Size<Pixels>,
    cell: Size<Pixels>,
    image: Arc<RenderImage>,
}

fn texture(
    id: ElementId,
    wanted: Option<(&Arc<StageLook<Hsla>>, Size<Pixels>)>,
    window: &mut Window,
) -> Option<(Size<Pixels>, Arc<RenderImage>)> {
    window.with_global_id(id, |id, window| {
        window.with_element_state(id, |ground: Option<Option<Ground>>, window| {
            let ground = match (ground.flatten(), wanted) {
                (Some(ground), Some((look, size))) if Arc::ptr_eq(&ground.look, look) && ground.size == size => Some(ground),
                (stale, wanted) => {
                    // An image left in the atlas stays there until the window closes.
                    if let Some(stale) = stale {
                        let _ = window.drop_image(stale.image);
                    }
                    wanted.map(|(look, size)| {
                        let (cell, image) = picture(look, size);
                        Ground { look: look.clone(), size, cell, image }
                    })
                }
            };
            (ground.as_ref().map(|ground| (ground.cell, ground.image.clone())), ground)
        })
    })
}

fn paint_ground(id: ElementId, look: &Arc<StageLook<Hsla>>, bounds: Bounds<Pixels>, window: &mut Window) {
    let wanted = (!look.blobs.is_empty()).then_some((look, bounds.size));
    let Some((cell, image)) = texture(id, wanted, window) else {
        return window.paint_quad(fill(bounds, look.base));
    };
    // Its outer texels lie outside `bounds`: filtering at the window's edge reads them, not the atlas's neighbors.
    let (x, y) = (cell.width, cell.height);
    let image_bounds = bounds.extend(Edges { top: y, right: x, bottom: y, left: x });
    if window.paint_image(bounds, image_bounds, Corners::default(), image, 0, false).is_err() {
        window.paint_quad(fill(bounds, look.base));
    }
}

/// The picture of `look` over `area`, a texel per cell and a texel beyond each edge, as BGRA like GPUI's images.
fn picture(look: &StageLook<Hsla>, area: Size<Pixels>) -> (Size<Pixels>, Arc<RenderImage>) {
    let (w, h) = (area.width.as_f32(), area.height.as_f32());
    let blobs: Vec<Blob> = look.blobs.iter().map(|blob| Blob::new(blob, w, h)).collect();
    // Linear filtering between texels a sixth of the narrowest blur apart stays within a level of 8-bit color.
    let pitch = blobs.iter().map(|blob| blob.sigma).fold(f32::INFINITY, f32::min) / 6.;
    // A nearly collapsed side drives the pitch toward zero. Fit both borders on minimum-spec WebGL2.
    let cells = |side: f32| (side / pitch).ceil().clamp(1., 2048. - 2.);
    let (cols, rows) = (cells(w), cells(h));
    let cell = (w / cols, h / rows);
    let Rgba { r, g, b, .. } = look.base.into();
    let texels = RgbaImage::from_fn(cols as u32 + 2, rows as u32 + 2, |col, row| {
        let at = ((col as f32 - 0.5) * cell.0, (row as f32 - 0.5) * cell.1);
        let [r, g, b] = blobs.iter().fold([r, g, b], |under, blob| blob.over(under, at));
        bgra([r, g, b, 1.])
    });
    (size(px(cell.0), px(cell.1)), Arc::new(RenderImage::new([Frame::new(texels)])))
}

/// A blob as the shadow of an ellipse at 0.8 of its radii, blurred by 0.4 of the smaller: a blur wider than its core
/// spreads the color too thin to see.
struct Blob {
    center: (f32, f32),
    half: (f32, f32),
    corner: f32,
    sigma: f32,
    color: Rgba,
}

impl Blob {
    fn new(blob: &kit::Blob<Hsla>, w: f32, h: f32) -> Self {
        let (rx, ry) = (blob.radii.0 * w, blob.radii.1 * h);
        let half = (rx * 0.4, ry * 0.4);
        let center = (blob.at.0 * w, blob.at.1 * h);
        Self { center, half, corner: half.0.min(half.1), sigma: rx.min(ry) * 0.4, color: blob.color.into() }
    }

    fn over(&self, [r, g, b]: [f32; 3], at: (f32, f32)) -> [f32; 3] {
        let a = self.color.a * self.coverage((at.0 - self.center.0, at.1 - self.center.1));
        let mix = |under: f32, over: f32| under + (over - under) * a;
        [mix(r, self.color.r), mix(g, self.color.g), mix(b, self.color.b)]
    }

    /// The shadow shader's coverage (`shadow_fragment`), the same 4 samples, at `p` from the center.
    fn coverage(&self, (x, y): (f32, f32)) -> f32 {
        let (half, sigma) = (self.half, self.sigma);
        if x.abs() > half.0 + 3. * sigma || y.abs() > half.1 + 3. * sigma {
            return 0.;
        }
        let (start, end) = ((-3. * sigma).max(y - half.1).min(y + half.1), (3. * sigma).max(y - half.1).min(y + half.1));
        let step = (end - start) / 4.;
        (0..4)
            .map(|i| {
                let s = start + step * (i as f32 + 0.5);
                self.along_x(x, y - s) * gaussian(s, sigma) * step
            })
            .sum()
    }

    fn along_x(&self, x: f32, y: f32) -> f32 {
        let (half, corner) = (self.half, self.corner);
        let delta = (half.1 - corner - y.abs()).min(0.);
        let curved = half.0 - corner + (corner * corner - delta * delta).max(0.).sqrt();
        let k = 0.5f32.sqrt() / self.sigma;
        0.5 * (erf((x + curved) * k) - erf((x - curved) * k))
    }
}

fn gaussian(x: f32, sigma: f32) -> f32 {
    (-(x * x) / (2. * sigma * sigma)).exp() / ((2. * std::f32::consts::PI).sqrt() * sigma)
}

/// The shader's approximation.
fn erf(x: f32) -> f32 {
    let a = x.abs();
    let r = 1. + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    let r2 = r * r;
    x.signum() * (1. - 1. / (r2 * r2))
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
        sync::Arc,
    };

    use gpui_kit::{Context, ElementId, IntoElement, Render, RenderImage, Styled, Window, canvas};
    use tweak_theme::{Knobs, Motion, Stage, Surface};

    use super::*;
    use crate::{testing, tokens};

    #[test]
    fn only_grid_lines_in_the_corner_stop_short() {
        let bounds = Bounds::new(point(px(5.), px(7.)), size(px(40.), px(44.)));
        let corners = Corners { bottom_left: px(10.), bottom_right: px(10.), ..Corners::default() };
        let mut lines = Vec::new();
        grid_lines(bounds, 20., corners, |line| lines.push(line));
        assert_eq!(lines[0].bottom(), bounds.bottom());
        assert_eq!(lines[1].top(), bounds.top());
        assert!(lines[1].bottom() < bounds.bottom() && lines[1].bottom() > bounds.bottom() - px(10.));
        assert_eq!(lines[2].size.width, bounds.size.width);
        assert!(lines[3].left() > bounds.left() && lines[3].right() < bounds.right());
        lines.clear();
        grid_lines(bounds, 20.375, Corners::default(), |line| lines.push(line));
        assert_eq!(lines[1].right(), bounds.right());
        assert_eq!(lines[1].bottom(), bounds.bottom());
    }

    #[test]
    fn a_dot_sits_in_the_middle_of_every_step() {
        let at: Vec<_> = dots(22., size(px(56.), px(30.))).map(|at| (at.x.as_f32(), at.y.as_f32())).collect();
        assert_eq!(at, [(10., 10.), (32., 10.), (54., 10.)]);
        assert_eq!(dots(22., size(px(10.), px(30.))).count(), 0);
        let alphas = |scale| dot(gpui_kit::white(), scale).as_bytes(0).unwrap().iter().skip(3).step_by(4).copied().collect::<Vec<_>>();
        assert_eq!(alphas(1.), [202; 4], "as the quad shader draws a circle of 2 px");
        assert_eq!(alphas(1.25), [86, 191, 86, 191, 255, 191, 86, 191, 86]);
    }

    #[derive(Clone, Default)]
    struct GroundView {
        seen: Rc<RefCell<Option<Arc<RenderImage>>>>,
        collapsed: Rc<Cell<bool>>,
    }

    impl Render for GroundView {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let look = tokens(cx).stage.clone();
            let seen = self.seen.clone();
            let collapsed = self.collapsed.get();
            canvas(
                |_, _, _| (),
                move |mut bounds, _, window, _| {
                    if collapsed {
                        bounds.size.width = px(0.);
                    }
                    let id = ElementId::from("ground");
                    paint(id.clone(), &look, bounds, window);
                    *seen.borrow_mut() = window.with_global_id(id, |id, window| {
                        window.with_element_state(id, |ground: Option<Option<Ground>>, _| {
                            let ground = ground.flatten();
                            let image = ground.as_ref().map(|g| g.image.clone());
                            (image, ground)
                        })
                    });
                },
            )
            .size_full()
        }
    }

    #[test]
    fn a_thin_stage_fits_the_minimum_webgl_texture_size() {
        let cx = testing::app();
        cx.update(|cx| {
            testing::set_knobs(cx, Knobs { stage: Stage::Noisy, ..Knobs::default() });
            for area in [size(px(1280.), px(1.)), size(px(1.), px(1280.))] {
                let (_, image) = picture(&tokens(cx).stage, area);
                let size = image.size(0);
                assert!(size.width.0 <= 2048 && size.height.0 <= 2048, "{size:?}");
            }
        });
    }

    #[test]
    fn a_collapsed_stage_releases_its_texture_and_can_reopen() {
        let mut cx = testing::app();
        let view = GroundView::default();
        let drawn = view.clone();
        let window = testing::window_of(&mut cx, move |_| drawn);
        for collapsed in [false, true, false] {
            view.collapsed.set(collapsed);
            testing::draw(&mut cx, window);
            assert_eq!(view.seen.borrow().is_none(), collapsed);
        }
    }

    #[test]
    fn ground_keeps_its_image_across_non_stage_edits() {
        let mut cx = testing::app();
        let view = GroundView::default();
        let seen = view.seen.clone();
        let window = testing::window_of(&mut cx, move |_| view);
        testing::draw(&mut cx, window);
        let first = seen.borrow().clone().expect("Clean stage produces a ground image");

        cx.update(|cx| testing::set_knobs(cx, Knobs { motion: Motion::None, surface: Surface::Glass, radius: 4., ..Knobs::default() }));
        testing::draw(&mut cx, window);
        let second = seen.borrow().clone().unwrap();
        assert!(Arc::ptr_eq(&first, &second), "non-stage edits must keep the atlas image");

        cx.update(|cx| testing::set_knobs(cx, Knobs { stage: Stage::Noisy, ..Knobs::default() }));
        testing::draw(&mut cx, window);
        let third = seen.borrow().clone().unwrap();
        assert!(!Arc::ptr_eq(&second, &third), "stage edit must rebuild the ground image");
    }
}
