//! Fork: a popup growing out of its trigger. What the frame holds before the popup is kept, the popup is drawn as any
//! other, and one pass draws the way between the two.

use super::backdrop::{Scratch, to_f32, whole};
use super::*;
use gpui::{MorphShape, PaintMorph, point, size};
use windows::Win32::Graphics::Direct3D11::D3D11_BOX;

#[repr(C)]
struct Params {
    reach: Bounds<f32>,
    shape: MorphShape,
}

/// Made by the first morph; the textures last as long as something morphs.
#[derive(Default)]
pub(super) struct Morphs {
    program: Option<Program>,
    /// The frame without the popup, and with it: as large as the frame, as two may morph at once.
    frames: Option<[Scratch; 2]>,
}

struct Program {
    vertex: ID3D11VertexShader,
    fragment: ID3D11PixelShader,
    params: Option<ID3D11Buffer>,
}

impl Morphs {
    /// Nothing morphs.
    pub(super) fn rest(&mut self) {
        self.frames = None;
    }

    fn make(&mut self, device: &ID3D11Device, viewport: Size<f32>) -> Result<()> {
        if self.program.is_none() {
            self.program = Some(Program {
                vertex: create_vertex_shader(device, shader_bytes(ShaderModule::Morph, ShaderStage::Vertex)?)?,
                fragment: create_fragment_shader(device, shader_bytes(ShaderModule::Morph, ShaderStage::Fragment)?)?,
                params: create_constant_buffer::<Params>(device)?,
            });
        }
        if self.frames.as_ref().is_none_or(|[frame, _]| frame.size != viewport) {
            self.frames = Some([Scratch::new(device, viewport)?, Scratch::new(device, viewport)?]);
        }
        Ok(())
    }
}

impl D3D11Renderer {
    pub(super) fn draw_morph(&mut self, morph: &PaintMorph) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;
        let resources = self.resources.as_ref().context("resources missing")?;
        let target = resources.render_target.as_ref().context("render target missing")?;
        let context = &devices.device_context;
        let viewport = size(resources.viewport.Width, resources.viewport.Height);
        let reach = whole(to_f32(morph.reach.intersect(&morph.content_mask.bounds)))
            .intersect(&Bounds::new(point(0., 0.), viewport));
        if reach.size.width <= 0. || reach.size.height <= 0. {
            return Ok(());
        }
        let morphs = &mut self.pipelines.morphs;
        // With no memory for the two, the popup is there at once: it is painted in place, whole.
        if morph.shape.is_none()
            && let Err(error) = morphs.make(&devices.device, viewport)
        {
            log::warn!("a popup does not morph: {error:#}");
            morphs.rest();
        }
        let (Some(program), Some([under, over])) = (&morphs.program, &morphs.frames) else {
            return Ok(());
        };
        let copied = D3D11_BOX {
            left: reach.origin.x as u32,
            top: reach.origin.y as u32,
            front: 0,
            right: reach.right() as u32,
            bottom: reach.bottom() as u32,
            back: 1,
        };
        let into = if morph.shape.is_some() { over } else { under };
        // SAFETY: both textures belong to the active device and hold the box.
        unsafe {
            let (texture, copied) = (&into.texture, Some(std::ptr::from_ref(&copied)));
            context.CopySubresourceRegion(texture, 0, reach.origin.x as u32, reach.origin.y as u32, 0, target, 0, copied);
        }
        let Some(shape) = morph.shape else { return Ok(()) };
        let params = Params { reach, shape };
        update_buffer(context, program.params.as_ref().context("morph params")?, &[params])?;
        set_pipeline_state(
            context,
            &[None],
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &program.vertex,
            &program.fragment,
            &self.pipelines.backdrops.copy,
            &self.pipelines.backdrops.no_depth,
        );
        // SAFETY: the program and the views belong to the active device.
        unsafe {
            context.VSSetConstantBuffers(2, Some(slice::from_ref(&program.params)));
            context.PSSetConstantBuffers(2, Some(slice::from_ref(&program.params)));
            context.PSSetShaderResources(6, Some(&[under.view.clone(), over.view.clone()]));
            context.PSSetSamplers(0, Some(slice::from_ref(&self.globals.sampler)));
            context.DrawInstanced(4, 1, 0, 0);
            context.PSSetShaderResources(6, Some(&[None, None]));
            context.VSSetConstantBuffers(2, Some(&[None]));
            context.PSSetConstantBuffers(2, Some(&[None]));
        }
        Ok(())
    }
}
