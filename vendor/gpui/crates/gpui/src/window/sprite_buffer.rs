//! Fork: stationary points with upright, native-size images and a moving camera.

use super::FxHashSet;
use super::{
    Arc, Bounds, ContentMask, Pixels, RenderImage, ResultExt as _, ScaledPixels, Window,
    round_to_device_pixel,
};
use crate::{DevicePixels, DrawOrder, Primitive, Size};
use std::{any::Any, ops::Range};

/// One instance in back-to-front order. The layout is shared with the vertex shader.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SpriteInstance {
    /// Position of the anchor in world units.
    pub position: [f32; 2],
    /// Zero-based image slot.
    pub slot: u32,
    /// Application identity, excluding `u32::MAX`.
    pub id: u32,
}

/// Projection relative to the center of the viewport. Sprites themselves never turn or scale.
#[derive(Clone, Copy, Debug)]
pub struct SpriteCamera {
    /// World position at the viewport center.
    pub center: [f32; 2],
    /// Screen vector of one world unit along positive X, in logical pixels.
    pub axis: [f32; 2],
    /// From the image's top left to the anchored point, in logical pixels.
    pub anchor: [f32; 2],
    /// Up to two identities drawn separately above the batch.
    pub hidden: [Option<u32>; 2],
}

/// Retained by the view, not by the window. The CPU copy survives a device replacement.
pub struct SpriteBuffer {
    points: Vec<SpriteInstance>,
    size: Size<DevicePixels>,
    images: Vec<Option<Arc<RenderImage>>>,
    dirty: FxHashSet<u32>,
    resident: Option<ResidentSprites>,
}

#[doc(hidden)]
pub type ResidentSprites = Arc<dyn Any + Send + Sync>;

impl SpriteBuffer {
    /// Empty slots are transparent. Returns `None` for an invalid projection.
    pub fn new(
        points: Vec<SpriteInstance>,
        size: Size<DevicePixels>,
        slots: usize,
    ) -> Option<Self> {
        if points.is_empty()
            || slots > points.len()
            || size.width.0 <= 0
            || size.height.0 <= 0
            || points
                .iter()
                .any(|p| p.slot as usize >= slots || p.id == u32::MAX)
        {
            return None;
        }
        Some(Self {
            points,
            size,
            images: vec![None; slots],
            dirty: FxHashSet::default(),
            resident: None,
        })
    }

    /// Stages a slot for the next paint. Invalidate cached views to paint the change;
    /// replay alone uses the last uploaded cells.
    pub fn set_image(&mut self, slot: u32, image: Arc<RenderImage>) -> bool {
        let Some(current) = self.images.get_mut(slot as usize) else {
            return false;
        };
        if image.size(0) != self.size
            || image.as_bytes(0).is_none_or(|data| {
                data.len() as u64 != self.size.width.0 as u64 * self.size.height.0 as u64 * 4
            })
        {
            return false;
        }
        if current.as_ref().is_none_or(|old| old.id != image.id) {
            *current = Some(image);
            self.dirty.insert(slot);
        }
        true
    }

    #[doc(hidden)]
    pub fn instances(&self) -> &[SpriteInstance] {
        &self.points
    }

    #[doc(hidden)]
    pub fn cell_size(&self) -> Size<DevicePixels> {
        self.size
    }

    #[doc(hidden)]
    pub fn images(&self) -> &[Option<Arc<RenderImage>>] {
        &self.images
    }

    #[doc(hidden)]
    pub fn dirty_slots(&self) -> impl ExactSizeIterator<Item = u32> + '_ {
        self.dirty.iter().copied()
    }

    #[doc(hidden)]
    pub fn resident(&self) -> Option<&ResidentSprites> {
        self.resident.as_ref()
    }

    fn prepare(
        &mut self,
        upload: impl FnOnce(&Self) -> Option<ResidentSprites>,
    ) -> Option<ResidentSprites> {
        let resident = upload(self)?;
        self.resident = Some(resident.clone());
        self.dirty.clear();
        Some(resident)
    }
}

/// One ordered draw. Camera and clip belong to the frame, GPU storage to the buffer.
#[derive(Clone)]
#[doc(hidden)]
pub struct PaintSpriteBuffer {
    pub order: DrawOrder,
    pub content_mask: ContentMask<ScaledPixels>,
    pub center: [f32; 2],
    pub axis: [f32; 2],
    pub origin: [f32; 2],
    pub offset: [f32; 2],
    pub hidden: [u32; 2],
    pub opacity: f32,
    pub range: Range<u32>,
    pub resident: ResidentSprites,
}

impl Window {
    /// Paints an instance range, clipped to `viewport`. Local positions snap before translation.
    /// Returns false without inserting a
    /// primitive when unsupported (currently all but D3D11) or preparation fails.
    #[must_use]
    pub fn paint_sprite_buffer(
        &mut self,
        viewport: Bounds<Pixels>,
        camera: SpriteCamera,
        buffer: &mut SpriteBuffer,
        range: Range<usize>,
    ) -> bool {
        self.invalidator.debug_assert_paint();
        if range.end > buffer.points.len()
            || range.end > u32::MAX as usize
            || range.start > range.end
        {
            return false;
        }
        let bounds = self
            .cover_bounds(viewport)
            .intersect(&self.snapped_content_mask().bounds);
        if range.is_empty()
            || bounds.is_empty()
            || (buffer.resident.is_none() && buffer.dirty.is_empty())
        {
            return true;
        }
        let Some(resident) = buffer.prepare(|b| {
            self.platform_window
                .prepare_sprite_buffer(b)
                .log_err()
                .flatten()
        }) else {
            return false;
        };
        let scale = self.scale_factor();
        let origin = viewport.origin.map(|p| round_to_device_pixel(p.0, scale));
        self.next_frame
            .scene
            .insert_primitive(Primitive::SpriteBuffer(PaintSpriteBuffer {
                order: 0,
                content_mask: ContentMask { bounds },
                center: camera.center,
                axis: camera.axis.map(|v| v * scale),
                origin: [origin.x, origin.y],
                offset: [
                    (viewport.size.width.0 * 0.5 - camera.anchor[0]) * scale,
                    (viewport.size.height.0 * 0.5 - camera.anchor[1]) * scale,
                ],
                hidden: camera.hidden.map(|id| id.unwrap_or(u32::MAX)),
                opacity: self.element_opacity(),
                range: range.start as u32..range.end as u32,
                resident,
            }));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Context, IntoElement, Render, Scene, Styled, TestAppContext, canvas, fill, px, rgb, size,
    };
    use image::{Frame, RgbaImage};
    use std::{cell::RefCell, rc::Rc};

    fn buffer() -> SpriteBuffer {
        let points = (0..5000)
            .map(|id| SpriteInstance {
                position: [0.5; 2],
                slot: id % 2,
                id,
            })
            .collect();
        SpriteBuffer::new(points, size(DevicePixels(8), DevicePixels(8)), 2).unwrap()
    }

    fn image(side: u32) -> Arc<RenderImage> {
        Arc::new(RenderImage::new([Frame::new(RgbaImage::new(side, side))]))
    }

    #[test]
    fn only_changed_cells_are_dirty_and_the_last_owner_releases_the_buffer() {
        let upload = |b: &SpriteBuffer| Some(b.resident().cloned().unwrap_or_else(|| Arc::new(())));
        let mut buffer = buffer();
        let a = image(8);
        assert!(!buffer.set_image(0, image(9)));
        assert!(!buffer.set_image(2, a.clone()));
        assert!(buffer.set_image(0, a.clone()));
        let resident = buffer.prepare(upload).unwrap();
        let weak = Arc::downgrade(&resident);
        assert!(buffer.set_image(0, a));
        assert_eq!(buffer.dirty_slots().len(), 0);
        for _ in 0..32 {
            assert!(buffer.set_image(1, image(8)));
            assert!(buffer.prepare(|_| None).is_none());
        }
        assert!(buffer.dirty_slots().eq([1]));
        assert!(Arc::ptr_eq(&resident, &buffer.prepare(upload).unwrap()));
        drop(resident);
        assert!(weak.upgrade().is_some());
        drop(buffer);
        assert!(weak.upgrade().is_none());
    }

    struct Moving(Rc<RefCell<SpriteBuffer>>);

    impl Render for Moving {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let batch = self.0.clone();
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let mut batch = batch.borrow_mut();
                    let mut camera = SpriteCamera {
                        center: [0.5; 2],
                        axis: [0., 100.],
                        anchor: [1., 4.],
                        hidden: [Some(42), None],
                    };
                    window.paint_layer(|window| {
                        window.paint_quad(fill(bounds, rgb(0)));
                        assert!(window.paint_sprite_buffer(bounds, camera, &mut batch, 20..4990));
                        window.paint_quad(fill(bounds, rgb(1)));
                        camera.center[0] = 0.7;
                        camera.hidden = [None, Some(21)];
                        assert!(window.paint_sprite_buffer(bounds, camera, &mut batch, 20..4990));
                    });
                },
            )
            .size(px(40.))
        }
    }

    #[gpui::test]
    fn cameras_share_one_stream_and_keep_order_on_layer_replay(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| {
            let mut buffer = buffer();
            buffer.set_image(0, image(8));
            Moving(Rc::new(RefCell::new(buffer)))
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            let scene = &window.rendered_frame.scene;
            let mut replay = Scene::default();
            replay.replay(0..scene.len(), scene);
            replay.finish();
            for scene in [scene, &replay] {
                let [a, b] = &scene.sprite_buffers[..] else {
                    panic!("one command per camera")
                };
                assert!(Arc::ptr_eq(&a.resident, &b.resident));
                assert_eq!(a.range, 20..4990);
                assert_eq!(a.axis, [0., 100. * window.scale_factor()]);
                assert_eq!(a.center, [0.5, 0.5]);
                assert_eq!(b.center, [0.7, 0.5]);
                assert_eq!(a.hidden, [42, u32::MAX]);
                assert_eq!(b.hidden, [u32::MAX, 21]);
                let quads = &scene.quads[scene.quads.len() - 2..];
                assert!(
                    quads[0].order <= a.order
                        && a.order < quads[1].order
                        && quads[1].order <= b.order
                );
                assert!(scene.polychrome_sprites.is_empty());
            }
        });
    }
}
