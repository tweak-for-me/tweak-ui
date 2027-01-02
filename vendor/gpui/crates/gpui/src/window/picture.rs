//! Fork: what a part of the window painted in its last frame, to paint again, moved and faded, once something else is in
//! its place. Only a picture: no element runs, nothing takes input.

use super::*;
use crate::{PaintOperation, Primitive, SpriteAnimationId, TransformationMatrix};

/// What [`Window::picture`] took, for the window it is of.
#[derive(Clone)]
pub struct Picture {
    mark: PictureMark,
    operations: Rc<[PaintOperation]>,
    /// All the images of that frame: the atlas keeps them while the picture is painted.
    images: Rc<[RenderImageParams]>,
}

/// Where a picture starts among the paint operations.
#[derive(Clone, Copy)]
pub(crate) struct PictureMark {
    pub(crate) id: EntityId,
    bounds: Bounds<Pixels>,
    /// What its colors were faded by already.
    opacity: f32,
    atlas_age: usize,
}

impl Picture {
    /// The bounds [`Window::with_picture`] was given.
    pub fn bounds(&self) -> Bounds<Pixels> {
        self.mark.bounds
    }
}

impl Window {
    /// Paints `f`, which stands at `bounds`; [`Self::picture`] finds in the next frame what it painted under `id`, one
    /// of a kind in the window.
    pub fn with_picture<R>(
        &mut self,
        id: EntityId,
        bounds: Bounds<Pixels>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.invalidator.debug_assert_paint();
        let mark = PictureMark {
            id,
            bounds,
            opacity: self.element_opacity(),
            atlas_age: self.atlas_age,
        };
        let scene = &mut self.next_frame.scene;
        scene.mark(PaintOperation::StartPicture(mark));
        let result = f(self);
        let scene = &mut self.next_frame.scene;
        scene.mark(PaintOperation::EndPicture(id));
        result
    }

    /// What was painted under `id` in the last frame, a replayed one too; `None` when nothing had it, or its tiles
    /// are gone. Deferred draws are no part of it.
    pub fn picture(&self, id: EntityId) -> Option<Picture> {
        let (mark, operations) = self.rendered_frame.scene.pictured(id)?;
        let images: FxHashSet<_> = self.rendered_frame.painted_images.iter().copied().collect();
        (mark.atlas_age == self.atlas_age).then(|| Picture {
            mark,
            operations: operations.into(),
            images: images.into_iter().collect(),
        })
    }

    /// Paints `picture` with its origin at `to`, moved by whole device pixels, so that its text stays sharp. Left out:
    /// videos and native views, and retained sprites unless it stays where it was.
    pub fn paint_picture(&mut self, picture: &Picture, to: Point<Pixels>, opacity: f32) {
        self.invalidator.debug_assert_paint();
        let PictureMark {
            bounds,
            opacity: faded,
            atlas_age,
            ..
        } = picture.mark;
        let opacity = opacity * self.element_opacity() / faded.max(f32::EPSILON);
        if opacity <= 0. || atlas_age != self.atlas_age {
            return;
        }
        let scale = self.scale_factor;
        let by = (to - bounds.origin).map(|along| ScaledPixels((along.0 * scale).round()));
        let mask = self.snapped_content_mask();
        let scene = &mut self.next_frame.scene;
        for operation in picture.operations.iter() {
            match operation {
                PaintOperation::Primitive(primitive) => {
                    if let Some(primitive) = primitive.pictured(by, opacity, &mask) {
                        scene.insert_primitive(primitive);
                    }
                }
                PaintOperation::StartLayer(_) => scene.push_layer(),
                PaintOperation::EndLayer => scene.pop_layer(),
                PaintOperation::StartPicture(_) | PaintOperation::EndPicture(_) => {}
            }
        }
        self.next_frame
            .painted_images
            .extend_from_slice(&picture.images);
    }
}

impl Primitive {
    /// Moved by `by` and faded, within `mask`; `None` for what only its own element can draw.
    fn pictured(
        &self,
        by: Point<ScaledPixels>,
        opacity: f32,
        mask: &ContentMask<ScaledPixels>,
    ) -> Option<Self> {
        let moved = |bounds: Bounds<ScaledPixels>| bounds + by;
        let content_mask = ContentMask {
            bounds: moved(self.content_mask().bounds).intersect(&mask.bounds),
        };
        let turned = |matrix: TransformationMatrix| {
            TransformationMatrix::unit()
                .translate(by)
                .compose(matrix)
                .translate(point(-by.x, -by.y))
        };
        Some(match self {
            Self::Shadow(shadow) => Self::Shadow(crate::Shadow {
                bounds: moved(shadow.bounds),
                shape_bounds: moved(shadow.shape_bounds),
                element_bounds: moved(shadow.element_bounds),
                color: shadow.color.opacity(opacity),
                content_mask,
                ..*shadow
            }),
            Self::Quad(quad) => Self::Quad(crate::Quad {
                bounds: moved(quad.bounds),
                background: quad.background.opacity(opacity),
                border_color: quad.border_color.opacity(opacity),
                content_mask,
                ..*quad
            }),
            Self::Path(path) => Self::Path(path.pictured(by, opacity, content_mask)),
            Self::Underline(underline) => Self::Underline(crate::Underline {
                bounds: moved(underline.bounds),
                color: underline.color.opacity(opacity),
                content_mask,
                ..*underline
            }),
            Self::MonochromeSprite(sprite) => Self::MonochromeSprite(crate::MonochromeSprite {
                animation: SpriteAnimationId::NONE,
                bounds: moved(sprite.bounds),
                color: sprite.color.opacity(opacity),
                transformation: turned(sprite.transformation),
                content_mask,
                ..*sprite
            }),
            Self::SubpixelSprite(sprite) => Self::SubpixelSprite(crate::SubpixelSprite {
                bounds: moved(sprite.bounds),
                color: sprite.color.opacity(opacity),
                transformation: turned(sprite.transformation),
                content_mask,
                ..*sprite
            }),
            Self::PolychromeSprite(sprite) => Self::PolychromeSprite(crate::PolychromeSprite {
                bounds: moved(sprite.bounds),
                opacity: sprite.opacity * opacity,
                transformation: turned(sprite.transformation),
                content_mask,
                ..*sprite
            }),
            Self::Backdrop(backdrop) => Self::Backdrop(crate::Backdrop {
                bounds: moved(backdrop.bounds),
                reach: moved(backdrop.reach),
                opacity: backdrop.opacity * opacity,
                content_mask,
                ..*backdrop
            }),
            Self::Effect(effect) => Self::Effect(crate::PaintEffect {
                bounds: moved(effect.bounds),
                reach: moved(effect.reach),
                opacity: effect.opacity * opacity,
                content_mask,
                // Fork: carry the shader with its moved face.
                ..effect.clone()
            }),
            Self::SpriteBuffer(buffer) if by == Point::default() => {
                Self::SpriteBuffer(crate::PaintSpriteBuffer {
                    opacity: buffer.opacity * opacity,
                    content_mask,
                    ..buffer.clone()
                })
            }
            Self::SpriteBuffer(_)
            | Self::Surface(_)
            | Self::NativeView(_)
            | Self::Morph(_) => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AtlasTextureId, AtlasTextureKind, AtlasTile, MonochromeSprite, PathBuilder, TestAppContext,
        canvas, div, fill, radians, rgb, size,
    };

    /// Paints itself, or only what it painted before.
    struct Page(Option<Picture>);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (id, picture) = (cx.entity_id(), self.0.clone());
            let square = |at: f32| Bounds::new(point(px(at), px(at)), size(px(20.), px(20.)));
            canvas(
                |_, _, _| (),
                move |_, _, window, _| {
                    if let Some(picture) = picture {
                        let mask = Some(ContentMask {
                            bounds: Bounds::new(Point::default(), size(px(60.), px(60.))),
                        });
                        window.with_content_mask(mask, |window| {
                            window.paint_picture(&picture, point(px(40.), px(5.)), 0.5)
                        });
                        return;
                    }
                    window.paint_quad(fill(square(0.), rgb(0x00ff00)));
                    window.with_picture(id, square(10.), |window| {
                        window.paint_quad(fill(square(10.), rgb(0xff0000)));
                        window.paint_layer(|window| {
                            window.paint_quad(fill(square(40.), rgb(0xff0000)));
                        });
                        let mut path = PathBuilder::fill();
                        path.move_to(point(px(10.), px(10.)));
                        path.curve_to(point(px(30.), px(30.)), point(px(30.), px(10.)));
                        path.line_to(point(px(10.), px(30.)));
                        path.close();
                        window.paint_path(path.build().unwrap(), rgb(0xff0000));
                    });
                },
            )
            .size_full()
        }
    }

    #[crate::test]
    fn a_picture_is_what_was_painted_moved_faded_and_cut(cx: &mut TestAppContext) {
        let (page, cx) = cx.add_window_view(|_, _| Page(None));
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            let picture = window.picture(page.entity_id()).unwrap();
            let path = window.rendered_frame.scene.paths[0].clone();
            page.update(cx, |page, cx| {
                page.0 = Some(picture);
                cx.notify();
            });
            window.draw(cx).clear(cx);
            let scale = window.scale_factor();
            let scene = &window.rendered_frame.scene;
            let quads: Vec<_> = scene
                .quads
                .iter()
                .map(|quad| (quad.bounds.origin.map(|at| at.0 / scale), quad.background))
                .collect();
            let faded = Background::from(rgb(0xff0000)).opacity(0.5);
            assert_eq!(
                quads,
                [(point(40., 5.), faded)],
                "the one past the mask is left out"
            );
            let drawn = |path: &crate::PaintedPath| {
                let (mut paints, mut curves, mut tiles) = Default::default();
                path.append_to(&mut paints, &mut curves, &mut tiles);
                (curves, tiles)
            };
            let by = point(30. * scale, -5. * scale);
            let ((was, was_tiles), (now, now_tiles)) = (drawn(&path), drawn(&scene.paths[0]));
            assert!(
                !was.is_empty() && was.len() == now.len() && was_tiles.len() == now_tiles.len()
            );
            for (was, now) in was.iter().zip(&now) {
                assert_eq!((now.p0, now.p1), (was.p0 + by, was.p1 + by));
                assert_eq!((now.a, now.b), (was.a, was.b));
            }
            for (was, now) in was_tiles.iter().zip(&now_tiles) {
                assert_eq!(now.top_left, was.top_left + by);
            }
            assert!(
                window.picture(page.entity_id()).is_none(),
                "a picture is not taken of a picture's place"
            );
        });
    }

    /// A square under an opacity of a half, or its picture there.
    struct Faded(Option<Picture>);

    impl Render for Faded {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (id, picture) = (cx.entity_id(), self.0.clone());
            let paint =
                move |at: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| match &picture {
                    Some(picture) => window.paint_picture(picture, at.origin, 1.),
                    None => window.with_picture(id, at, |window| {
                        window.paint_quad(fill(at, rgb(0xff0000)));
                    }),
                };
            div()
                .size_full()
                .opacity(0.5)
                .child(canvas(|_, _, _| (), paint).size_full())
        }
    }

    #[crate::test]
    fn a_picture_is_not_faded_twice_and_ends_with_its_tiles(cx: &mut TestAppContext) {
        let (page, cx) = cx.add_window_view(|_, _| Faded(None));
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            let color = |window: &Window| window.rendered_frame.scene.quads[0].background;
            let (was, picture) = (color(window), window.picture(page.entity_id()));
            page.update(cx, |page, cx| (page.0 = picture, cx.notify()));
            window.draw(cx).clear(cx);
            assert_eq!(color(window), was);
            window.atlas_age += 1;
            window.refresh();
            window.draw(cx).clear(cx);
            assert!(window.rendered_frame.scene.quads.is_empty());
        });
    }

    #[test]
    fn a_turned_sprite_keeps_its_turn() {
        let (by, center) = (
            point(ScaledPixels(40.), ScaledPixels(-8.)),
            point(ScaledPixels(20.), ScaledPixels(20.)),
        );
        let bounds = Bounds::centered_at(center, size(ScaledPixels(10.), ScaledPixels(4.)));
        let turn = TransformationMatrix::unit()
            .translate(center)
            .rotate(radians(1.))
            .translate(point(-center.x, -center.y));
        let everywhere = ContentMask {
            bounds: Bounds::new(
                point(ScaledPixels(-500.), ScaledPixels(-500.)),
                size(ScaledPixels(1000.), ScaledPixels(1000.)),
            ),
        };
        let sprite = Primitive::MonochromeSprite(MonochromeSprite {
            order: 0,
            animation: SpriteAnimationId::default(),
            tile: AtlasTile {
                texture_id: AtlasTextureId {
                    index: 0,
                    kind: AtlasTextureKind::Monochrome,
                },
                tile_id: crate::TileId(0),
                padding: 0,
                bounds: Default::default(),
            },
            bounds,
            content_mask: everywhere,
            color: rgb(0xffffff).into(),
            transformation: turn,
        });
        let Some(Primitive::MonochromeSprite(moved)) = sprite.pictured(by, 0.5, &everywhere) else {
            panic!("a sprite stays one");
        };
        let was = turn.transform_bounds(bounds);
        let now = moved.transformation.transform_bounds(moved.bounds);
        assert!((now.origin.x - was.origin.x - by.x).0.abs() < 1e-3);
        assert!((now.origin.y - was.origin.y - by.y).0.abs() < 1e-3);
        assert_eq!(moved.color.a, 0.5);
    }
}
