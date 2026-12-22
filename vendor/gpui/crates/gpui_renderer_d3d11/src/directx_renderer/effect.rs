//! Fork: procedural layers: a constant buffer and one instanced draw each, placed by the vertex shader.

use super::*;
use gpui::{EffectClock, PaintEffect};

pub(super) struct Program {
    vertex: ID3D11VertexShader,
    fragment: ID3D11PixelShader,
    params: Option<ID3D11Buffer>,
    blend: ID3D11BlendState,
}

#[repr(C)]
struct Params {
    bounds: Bounds<ScaledPixels>,
    mask: Bounds<ScaledPixels>,
    params: [f32; 4],
    pointer: [f32; 2],
    wind: [f32; 2],
    time: f32,
    opacity: f32,
    scale: f32,
    kind: u32,
}

const _: () = assert!(size_of::<Params>() == 80);

impl Program {
    fn new(device: &ID3D11Device) -> Result<Self> {
        Ok(Self {
            vertex: create_vertex_shader(
                device,
                shader_bytes(ShaderModule::Effect, ShaderStage::Vertex)?,
            )?,
            fragment: create_fragment_shader(
                device,
                shader_bytes(ShaderModule::Effect, ShaderStage::Fragment)?,
            )?,
            params: create_constant_buffer::<Params>(device)?,
            blend: create_premultiplied_blend_state(device)?,
        })
    }
}

/// Light adds with no alpha of its own.
fn create_premultiplied_blend_state(device: &ID3D11Device) -> Result<ID3D11BlendState> {
    let mut desc = D3D11_BLEND_DESC::default();
    let target = &mut desc.RenderTarget[0];
    target.BlendEnable = true.into();
    target.BlendOp = D3D11_BLEND_OP_ADD;
    target.BlendOpAlpha = D3D11_BLEND_OP_ADD;
    target.SrcBlend = D3D11_BLEND_ONE;
    target.SrcBlendAlpha = D3D11_BLEND_ONE;
    target.DestBlend = D3D11_BLEND_INV_SRC_ALPHA;
    target.DestBlendAlpha = D3D11_BLEND_INV_SRC_ALPHA;
    target.RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8;
    let mut state = None;
    // SAFETY: the description lives through the call.
    unsafe { device.CreateBlendState(&desc, Some(&mut state))? };
    state.context("creating the effects' blend state")
}

impl D3D11Renderer {
    /// Not on a software adapter, where the CPU would shade every pixel of every frame.
    pub fn supports_effects(&self) -> bool {
        // SAFETY: the adapter outlives the call.
        let adapter = |devices: &DirectXRendererDevices| unsafe { devices.adapter.GetDesc1() };
        let desc = self.devices.as_ref().map(adapter);
        desc.is_some_and(|desc| {
            desc.is_ok_and(|desc| desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0)
        })
    }

    pub(super) fn draw_effect(&self, effect: &PaintEffect, clock: EffectClock) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;
        let ctx = &devices.device_context;
        // Decoration: a device that cannot make it still draws the rest.
        let Some(program) = self
            .pipelines
            .effects
            .get_or_init(|| Program::new(&devices.device).log_err())
        else {
            return Ok(());
        };
        let params = Params {
            bounds: effect.bounds,
            mask: effect.content_mask.bounds,
            params: effect.params,
            pointer: clock.pointer,
            wind: clock.wind,
            time: clock.time,
            opacity: effect.opacity,
            scale: effect.scale,
            kind: effect.kind as u32,
        };
        update_buffer(
            ctx,
            program.params.as_ref().context("effect params")?,
            &[params],
        )?;
        set_pipeline_state(
            ctx,
            &[None],
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &program.vertex,
            &program.fragment,
            &program.blend,
            &self.pipelines.poly_sprites.depth_stencil_state,
        );
        // SAFETY: the program belongs to the active device.
        unsafe {
            ctx.VSSetConstantBuffers(2, Some(slice::from_ref(&program.params)));
            ctx.PSSetConstantBuffers(2, Some(slice::from_ref(&program.params)));
            ctx.DrawInstanced(4, effect.count, 0, 0);
            ctx.VSSetConstantBuffers(2, Some(&[None]));
            ctx.PSSetConstantBuffers(2, Some(&[None]));
        }
        Ok(())
    }
}
