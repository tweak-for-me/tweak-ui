//! Fork: one scissor for the complete scene, including the opaque depth pass.

use super::*;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_FEATURE_D3D11_OPTIONS, D3D11_FEATURE_DATA_D3D11_OPTIONS,
    D3D11_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE,
};

fn clipped_rasterizer(device: &ID3D11Device) -> Option<ID3D11RasterizerState> {
    let mut options = D3D11_FEATURE_DATA_D3D11_OPTIONS::default();
    // SAFETY: the query has the matching options structure and byte count.
    unsafe {
        device
            .CheckFeatureSupport(
                D3D11_FEATURE_D3D11_OPTIONS,
                (&raw mut options).cast(),
                size_of_val(&options) as u32,
            )
            .ok()?;
    }
    if !options.ClearView.as_bool() {
        return None;
    }
    create_rasterizer_state(device, true).ok()
}

pub(super) struct Raster {
    ctx: ID3D11DeviceContext,
    previous: Option<ID3D11RasterizerState>,
    pub(super) clip: Option<Scissor>,
}

pub(super) struct Scissor {
    ctx: ID3D11DeviceContext1,
    rects: [RECT; D3D11_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE as usize],
    count: u32,
    damage: RECT,
}

impl D3D11Renderer {
    pub(super) fn offscreen_raster(&self, scene: &Scene, damage: Option<RECT>) -> Result<Raster> {
        let ctx = &self
            .devices
            .as_ref()
            .context("missing devices")?
            .device_context;
        let base = &self.resources.as_ref().context("missing resources")?.raster;
        // RSGetState returns null for the D3D default state.
        let previous = unsafe { ctx.RSGetState().ok() };
        let clip = damage.and_then(|rect| self.scissor(scene, rect));
        if clip.is_none() && previous.as_ref() != Some(base) {
            unsafe { ctx.RSSetState(base) };
        }
        Ok(Raster {
            ctx: ctx.clone(),
            previous,
            clip,
        })
    }

    fn scissor(&self, scene: &Scene, rect: RECT) -> Option<Scissor> {
        let (w, h) = (self.width as i32, self.height as i32);
        if rect.left < 0
            || rect.top < 0
            || rect.left >= rect.right
            || rect.top >= rect.bottom
            || rect.right > w
            || rect.bottom > h
            || (rect.left, rect.top, rect.right, rect.bottom) == (0, 0, w, h)
        {
            return None;
        }
        // These passes read neighbouring pixels or can change without a view repaint.
        if !scene.backdrops.is_empty()
            || !scene.morphs.is_empty()
            || !scene.effects.is_empty()
            || scene.has_animated_sprites()
            || !scene.surfaces.is_empty()
            || !scene.sprite_buffers.is_empty()
        {
            return None;
        }
        let devices = self.devices.as_ref()?;
        let ctx = devices.device_context1.as_ref()?;
        let raster = self
            .pipelines
            .clip
            .get_or_init(|| clipped_rasterizer(&devices.device))
            .as_ref()?;
        // SAFETY: the frame owns the immediate context until the guard is dropped.
        unsafe {
            let mut guard = Scissor {
                ctx: ctx.clone(),
                rects: Default::default(),
                count: D3D11_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE,
                damage: rect,
            };
            ctx.RSGetScissorRects(&mut guard.count, Some(guard.rects.as_mut_ptr()));
            ctx.RSSetState(raster);
            ctx.RSSetScissorRects(Some(&[rect]));
            Some(guard)
        }
    }
}

impl Scissor {
    pub(super) fn clear(&self, target: &ID3D11RenderTargetView, color: &[f32; 4]) {
        // SAFETY: this is the checked scissor on the frame's BGRA target.
        unsafe {
            self.ctx
                .ClearView(target, color, Some(slice::from_ref(&self.damage)))
        };
    }
}

impl Drop for Raster {
    fn drop(&mut self) {
        // SAFETY: restore even on an early return from the pass.
        unsafe {
            if let Some(clip) = &self.clip {
                self.ctx
                    .RSSetScissorRects(Some(&clip.rects[..clip.count as usize]));
            }
            self.ctx.RSSetState(self.previous.as_ref());
        }
    }
}
