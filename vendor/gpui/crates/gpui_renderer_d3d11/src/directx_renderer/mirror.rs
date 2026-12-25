//! Fork: a KMT reader can still be sampling a frame. Only copy into shared textures.

use super::*;
use anyhow::ensure;
use gpui::MirrorFence;
use windows::{
    Win32::{
        Foundation::{GENERIC_ALL, HANDLE},
        Graphics::Direct3D11::{
            D3D11_BOX, D3D11_FENCE_FLAG_SHARED, ID3D11Device5, ID3D11DeviceContext4, ID3D11Fence,
        },
    },
    core::Owned,
};

pub(super) struct Mirror {
    region: Option<Bounds<DevicePixels>>,
    area: Option<D3D11_BOX>,
    texture: ID3D11Texture2D,
    pub(super) frame: MirrorFrame,
}

/// Counts the frames copied, for readers on other devices.
pub(super) struct Done {
    context: ID3D11DeviceContext4,
    fence: ID3D11Fence,
    handle: Owned<HANDLE>,
    frames: u64,
}

impl Done {
    fn new(devices: &DirectXRendererDevices) -> Result<Self> {
        let context = devices.device_context.cast()?;
        let mut fence: Option<ID3D11Fence> = None;
        // SAFETY: a local output, and a new handle that is ours to close.
        unsafe {
            (devices.device.cast::<ID3D11Device5>()?).CreateFence(
                0,
                D3D11_FENCE_FLAG_SHARED,
                &mut fence,
            )?;
            let fence = fence.context("creating the mirror fence")?;
            let handle = Owned::new(fence.CreateSharedHandle(None, GENERIC_ALL.0, None)?);
            Ok(Self {
                context,
                fence,
                handle,
                frames: 0,
            })
        }
    }

    fn signal(&mut self) -> Result<MirrorFence> {
        self.frames += 1;
        // SAFETY: the fence is the context's device's.
        unsafe { self.context.Signal(&self.fence, self.frames)? };
        Ok(MirrorFence {
            handle: self.handle.0 as usize,
            value: self.frames,
        })
    }
}

fn crop(bounds: Bounds<DevicePixels>, (width, height): (u32, u32)) -> Result<D3D11_BOX> {
    let (x, y) = (bounds.origin.x.0, bounds.origin.y.0);
    let (w, h) = (bounds.size.width.0, bounds.size.height.0);
    ensure!(x >= 0 && y >= 0 && w > 0 && h > 0, "invalid mirror region");
    let (left, top) = (x as u32, y as u32);
    let (right, bottom) = (left + w as u32, top + h as u32);
    ensure!(right <= width && bottom <= height, "mirror outside frame");
    Ok(D3D11_BOX {
        left,
        top,
        front: 0,
        right,
        bottom,
        back: 1,
    })
}

impl Mirror {
    fn new(
        devices: &DirectXRendererDevices,
        size: (u32, u32),
        region: Option<Bounds<DevicePixels>>,
    ) -> Result<Self> {
        let area = region.map(|bounds| crop(bounds, size)).transpose()?;
        let (width, height) = area
            .as_ref()
            .map_or(size, |b| (b.right - b.left, b.bottom - b.top));
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            Format: RENDER_TARGET_FORMAT,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            MiscFlags: D3D11_RESOURCE_MISC_SHARED.0 as u32,
            MipLevels: 1,
            ArraySize: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            ..Default::default()
        };
        let mut texture = None;
        // SAFETY: the descriptor is complete and the texture owns the KMT handle.
        unsafe {
            devices
                .device
                .CreateTexture2D(&desc, None, Some(&mut texture))?
        };
        let texture = texture.context("creating the mirror texture")?;
        let handle = unsafe { texture.cast::<IDXGIResource>()?.GetSharedHandle()? };
        let adapter = unsafe { devices.adapter.GetDesc1()? }.DeviceId;
        let frame = MirrorFrame {
            handle: handle.0 as usize,
            width,
            height,
            adapter,
            ready: None,
        };
        Ok(Self {
            region,
            area,
            texture,
            frame,
        })
    }
}

impl D3D11Renderer {
    /// Keep the last textures alive during repacking, without writing to them again.
    pub fn retire_regions(&mut self) {
        self.replace_mirrors = true;
        self.mirrored = None;
    }

    /// Returns false during recovery. Only the app's own cloak permits skipping Present.
    pub fn draw_regions(
        &mut self,
        scene: &Scene,
        background: WindowBackgroundAppearance,
        regions: &[Bounds<DevicePixels>],
        present: bool,
        frames: &mut impl Extend<MirrorFrame>,
    ) -> Result<bool> {
        if self.skip_draws {
            return Ok(false);
        }
        self.render(scene, background)?;
        let copied = self.copy_regions(regions).log_err().is_some();
        if present {
            self.present()?;
        } else if copied {
            let devices = self.devices.as_ref().context("devices missing")?;
            // SAFETY: neither the copy nor Flush reports device removal.
            unsafe { devices.device.GetDeviceRemovedReason()? };
        }
        if copied {
            frames.extend(self.mirrors.iter().map(|mirror| mirror.frame));
        }
        Ok(true)
    }

    pub(super) fn copy_regions(&mut self, regions: &[Bounds<DevicePixels>]) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;
        let source = self
            .resources
            .as_ref()
            .and_then(|r| r.render_target.as_ref())
            .context("render target missing")?;
        let count = regions.len().max(1);
        // Resize retires the cache. A failed repack must not disturb a previous batch.
        if self.replace_mirrors
            || self.mirrors.len() != count
            || self
                .mirrors
                .iter()
                .enumerate()
                .any(|(i, m)| m.region.as_ref() != regions.get(i))
        {
            let size = (self.width, self.height);
            self.mirrors = (0..count)
                .map(|i| Mirror::new(devices, size, regions.get(i).copied()))
                .collect::<Result<_>>()?;
            self.replace_mirrors = false;
        }
        if self.mirrors_done.is_none() {
            self.mirrors_done = Done::new(devices).ok();
        }
        let context = &devices.device_context;
        for mirror in &self.mirrors {
            // SAFETY: each validated box exactly fills its own same-device texture.
            unsafe {
                if let Some(area) = &mirror.area {
                    context.CopySubresourceRegion(
                        &mirror.texture,
                        0,
                        0,
                        0,
                        0,
                        source,
                        0,
                        Some(area),
                    );
                } else {
                    context.CopyResource(&mirror.texture, source);
                }
            }
        }
        let ready = self.mirrors_done.as_mut().map(Done::signal).transpose()?;
        for mirror in &mut self.mirrors {
            mirror.frame.ready = ready;
        }
        // SAFETY: submit all copies before handing their handles to the reader.
        unsafe { context.Flush() };
        Ok(())
    }
}
