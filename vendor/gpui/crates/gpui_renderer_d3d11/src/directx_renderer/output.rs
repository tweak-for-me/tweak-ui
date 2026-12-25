//! Fork: the caller owns its destination and signals completion after the write.

use super::*;
use anyhow::ensure;
use gpui::D3D11Frame;
use windows::Win32::Graphics::Direct3D11::D3D11_BIND_RENDER_TARGET;

// Backdrops and morphs read the target texture, not just its view.
struct RestoreWindow<'a> {
    renderer: &'a mut D3D11Renderer,
    texture: Option<ID3D11Texture2D>,
    view: Option<ID3D11RenderTargetView>,
}

impl Drop for RestoreWindow<'_> {
    fn drop(&mut self) {
        self.renderer.unbind_target();
        if let Some(resources) = &mut self.renderer.resources {
            resources.render_target = self.texture.take();
            resources.render_target_view = self.view.take();
        }
    }
}

impl D3D11Renderer {
    fn unbind_target(&self) {
        if let Some(devices) = &self.devices {
            // SAFETY: neither party should inherit the other's view through the immediate context.
            unsafe { devices.device_context.OMSetRenderTargets(None, None) };
        }
    }

    /// Offer one copy of the finished window before presenting it.
    pub fn draw_with_copy(
        &mut self,
        scene: &Scene,
        background: WindowBackgroundAppearance,
        callback: &mut dyn FnMut(D3D11Frame<'_>),
    ) -> Result<()> {
        if self.skip_draws {
            return Ok(());
        }
        self.render(scene, background)?;
        self.unbind_target();
        let device = self.device().context("D3D11 device missing")?;
        let size = (self.width, self.height);
        callback(D3D11Frame::new(&device, size, &mut |target| {
            let (source, _) = self.check_target(target)?;
            let devices = self.devices.as_ref().context("D3D11 device missing")?;
            // SAFETY: the two images have the same device, extent, format and layout.
            unsafe { devices.device_context.CopyResource(target, source) };
            Ok(())
        }));
        self.present()
    }

    /// Render only into a supplied target. The platform must check the app cloak first.
    pub fn draw_offscreen(
        &mut self,
        scene: &Scene,
        background: WindowBackgroundAppearance,
        callback: &mut dyn FnMut(D3D11Frame<'_>),
    ) -> Result<()> {
        if self.skip_draws {
            return Ok(());
        }
        self.unbind_target();
        let device = self.device().context("D3D11 device missing")?;
        let size = (self.width, self.height);
        callback(D3D11Frame::offscreen(
            &device,
            size,
            &mut |target, damage| {
                let (_, desc) = self.check_target(target)?;
                ensure!(
                    desc.BindFlags & D3D11_BIND_RENDER_TARGET.0 as u32 != 0,
                    "not a render target"
                );
                let mut view = None;
                // SAFETY: the callback lends the same-device target until render returns.
                unsafe { device.CreateRenderTargetView(target, None, Some(&mut view))? };
                let view = view.context("creating frame target view")?;
                let resources = self.resources.as_mut().context("D3D11 resources missing")?;
                let restore = RestoreWindow {
                    texture: resources.render_target.replace(target.clone()),
                    view: resources.render_target_view.replace(view),
                    renderer: self,
                };
                let raster = restore.renderer.offscreen_raster(scene, damage)?;
                restore
                    .renderer
                    .render_pass(scene, background, raster.clip.as_ref())?;
                Ok(raster.clip.is_some())
            },
        ));
        Ok(())
    }

    fn check_target(
        &self,
        target: &ID3D11Texture2D,
    ) -> Result<(&ID3D11Texture2D, D3D11_TEXTURE2D_DESC)> {
        let devices = self.devices.as_ref().context("D3D11 device missing")?;
        let resources = self.resources.as_ref().context("D3D11 resources missing")?;
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: the destination is borrowed for this call.
        let owner = unsafe {
            target.GetDesc(&mut desc);
            target.GetDevice()?
        };
        ensure!(owner == devices.device, "D3D11 target is on another device");
        let source = resources
            .render_target
            .as_ref()
            .context("missing window target")?;
        ensure!(source != target, "cannot export to the window itself");
        ensure!(
            (desc.Width, desc.Height) == (self.width, self.height)
                && desc.Format == RENDER_TARGET_FORMAT
                && desc.Usage == D3D11_USAGE_DEFAULT
                && (desc.MipLevels, desc.ArraySize) == (1, 1)
                && (desc.SampleDesc.Count, desc.SampleDesc.Quality) == (1, 0),
            "incompatible D3D11 frame destination"
        );
        Ok((source, desc))
    }
}
