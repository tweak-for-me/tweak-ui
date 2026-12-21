//! Fork: ordered runs of overlapping images, using the ordinary sprite pipelines.

use super::{
    Arc, AtlasTile, Bounds, ContentMask, Corners, Pixels, Point, PolychromeSprite, RenderImage,
    ResultExt as _, ScaledPixels, TransformationMatrix, Window, mem, round_to_device_pixel,
};

impl PolychromeSprite {
    pub(super) fn plain(
        bounds: Bounds<ScaledPixels>,
        tile: AtlasTile,
        content_mask: ContentMask<ScaledPixels>,
        opacity: f32,
    ) -> Self {
        Self {
            order: 0,
            pad: 0,
            tile,
            grayscale: false.into(),
            opacity,
            bounds,
            content_mask,
            corner_radii: Corners::default(),
            transformation: TransformationMatrix::unit(),
        }
    }
}

impl Window {
    /// Paints the first frames at native resolution, back to front, at the given top lefts.
    /// Like [`Window::paint_layer`], a batch nested in another layer draws above its parent.
    pub fn paint_ordered_sprites(
        &mut self,
        sprites: impl IntoIterator<Item = (Point<Pixels>, Arc<RenderImage>)>,
    ) {
        self.invalidator.debug_assert_paint();
        let mask = self.snapped_content_mask();
        let opacity = self.element_opacity();
        let scale = self.scale_factor();
        let mut tiles = mem::take(&mut self.sprite_tiles);
        let mut texture = None;
        let mut run = 0;
        let mut layer_from = 1;
        for (origin, image) in sprites {
            let origin = origin.map(|v| ScaledPixels(round_to_device_pixel(v.0, scale)));
            let bounds = Bounds::new(origin, image.size(0).map(Into::into));
            if bounds.intersect(&mask.bounds).is_empty() {
                continue;
            }
            let Some(tile) = *tiles
                .entry(image.id)
                .or_insert_with(|| self.image_tile(&image, 0).log_err())
            else {
                continue;
            };
            let scene = &mut self.next_frame.scene;
            // Scene sorts a layer by kind and texture. Only ties keep insertion order.
            if texture != Some(tile.texture_id) {
                if run >= layer_from {
                    scene.pop_layer();
                }
                // After a page switch, let the scene merge short runs of disjoint sprites.
                if run > 0 && !scene.in_layer() {
                    layer_from = 9;
                }
                texture = Some(tile.texture_id);
                run = 0;
            }
            run += 1;
            if run == layer_from {
                scene.push_layer();
            }
            scene.insert_primitive(PolychromeSprite::plain(bounds, tile, mask, opacity));
        }
        if run >= layer_from {
            self.next_frame.scene.pop_layer();
        }
        tiles.clear();
        self.sprite_tiles = tiles;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Context, IntoElement, Render, Scene, Styled, TestAppContext, canvas, fill, point, px, rgb,
    };
    use image::{Frame, RgbaImage};

    struct Stack([Arc<RenderImage>; 4]);

    impl Render for Stack {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let images = self.0.clone();
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let at = bounds.origin;
                    let off = at - point(px(100.), px(100.));
                    let hidden = [(off, images[3].clone()), (off, images[0].clone())];
                    let stack = (0..5000).map(|i| {
                        (
                            at + point(px((i % 3) as f32), px(0.)),
                            images[i % 2].clone(),
                        )
                    });
                    let last = [(at, images[2].clone()), (at, images[0].clone())];
                    window.paint_ordered_sprites(hidden.into_iter().chain(stack).chain(last));
                    window.paint_quad(fill(bounds, rgb(0)));
                },
            )
            .size(px(40.))
        }
    }

    #[gpui::test]
    fn ordered_sprites_share_an_order_per_texture_run_even_on_replay(cx: &mut TestAppContext) {
        let image = || Arc::new(RenderImage::new([Frame::new(RgbaImage::new(8, 8))]));
        let (_, cx) = cx.add_window_view(|window, _| {
            let images = [image(), image(), image(), image()];
            let [a, b, c, d] = &images;
            window.sprite_atlas =
                super::super::tests::sprite_atlas(&[(a, 2), (b, 2), (c, 1), (d, 0)]);
            Stack(images)
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            let frame = &window.rendered_frame;
            assert_eq!(
                frame.painted_images.len(),
                3,
                "only distinct visible images"
            );
            let mut replay = Scene::default();
            replay.replay(0..frame.scene.len(), &frame.scene);
            replay.finish();
            for scene in [&frame.scene, &replay] {
                let sprites = &scene.polychrome_sprites;
                assert_eq!(sprites.len(), 5002);
                let first = sprites[0];
                assert_ne!(sprites[1].tile.tile_id, first.tile.tile_id);
                for (i, sprite) in sprites[..5000].iter().enumerate() {
                    assert_eq!(sprite.order, first.order);
                    assert_eq!(
                        sprite.bounds.origin.x.0,
                        (i % 3) as f32 * window.scale_factor()
                    );
                    assert_eq!(sprite.bounds.size.width.0, 8.);
                }
                assert_ne!(sprites[5000].tile.texture_id, first.tile.texture_id);
                assert_eq!(sprites[5001].tile, first.tile);
                assert!(first.order < sprites[5000].order);
                assert!(sprites[5000].order < sprites[5001].order);
                assert!(sprites[5001].order < scene.quads.last().unwrap().order);
            }
        });
    }
}
