//! Fork: procedural layers: a constant buffer and one instanced draw each, placed by the vertex shader.

use super::*;
use gpui::{EffectClock, EffectShader, PaintEffect};
use std::{cell::RefCell, sync::Weak};

pub(super) struct Program {
    vertex: ID3D11VertexShader,
    fragment: ID3D11PixelShader,
    params: Option<ID3D11Buffer>,
    blend: ID3D11BlendState,
    custom: RefCell<Vec<Compiled>>,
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

// Fork: b2 for a host layer. The same buffer holds the smaller built-in Params.
#[repr(C)]
struct LayerParams {
    size: [f32; 2],
    scale: f32,
    time: f32,
    pointer: [f32; 2],
    wind: [f32; 2],
    radius: f32,
    count: u32,
    opacity: f32,
    pad: f32,
    colors: [[f32; 4]; 4],
    numbers: [f32; 16],
    origin: [f32; 2],
    viewport: [f32; 2],
    clip: [f32; 4],
}

const _: () = assert!(size_of::<LayerParams>() == 208);

struct Compiled {
    vertex: Weak<[u8]>,
    pixel: Weak<[u8]>,
    pair: Option<(ID3D11VertexShader, ID3D11PixelShader)>,
}

impl Compiled {
    fn alive(&self) -> bool {
        self.vertex.strong_count() > 0 && self.pixel.strong_count() > 0
    }

    fn resolve<'a>(
        cache: &'a mut Vec<Self>,
        shader: &EffectShader,
        device: &ID3D11Device,
    ) -> Option<&'a (ID3D11VertexShader, ID3D11PixelShader)> {
        let matches = |item: &Self| {
            std::ptr::eq(item.vertex.as_ptr(), Arc::as_ptr(&shader.vertex))
                && std::ptr::eq(item.pixel.as_ptr(), Arc::as_ptr(&shader.pixel))
        };
        if let Some(index) = cache.iter().position(matches) {
            return cache[index].pair.as_ref();
        }
        let make = || -> Result<_> {
            Ok((
                create_vertex_shader(device, &shader.vertex)?,
                create_fragment_shader(device, &shader.pixel)?,
            ))
        };
        cache.push(Self {
            vertex: Arc::downgrade(&shader.vertex),
            pixel: Arc::downgrade(&shader.pixel),
            pair: make().context("creating an effect shader").log_err(),
        });
        cache.last()?.pair.as_ref()
    }
}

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
            custom: RefCell::default(),
            params: create_constant_buffer::<LayerParams>(device)?,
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
    /// The programs of a stack that is gone.
    pub(super) fn prune_effects(&self) {
        if let Some(Some(program)) = self.pipelines.effects.get() {
            program.custom.borrow_mut().retain(Compiled::alive);
        }
    }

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
        let buffer = program.params.as_ref().context("effect params")?;
        let mut programs;
        let (vertex, fragment) = if let Some(shader) = &effect.shader {
            programs = program.custom.borrow_mut();
            let Some((vertex, pixel)) = Compiled::resolve(&mut programs, shader, &devices.device)
            else {
                return Ok(());
            };
            let viewport = self.resources.as_ref().context("effect viewport")?.viewport;
            let mask = effect.content_mask.bounds;
            let bounds = effect.bounds;
            let scale = effect.scale;
            let origin = [bounds.origin.x.0, bounds.origin.y.0];
            let params = LayerParams {
                size: [bounds.size.width.0 / scale, bounds.size.height.0 / scale],
                scale,
                time: clock.time,
                pointer: [
                    (clock.pointer[0] - origin[0]) / scale,
                    (clock.pointer[1] - origin[1]) / scale,
                ],
                wind: clock.wind.map(|v| v / scale),
                radius: effect.params[0],
                count: effect.count,
                opacity: effect.opacity,
                pad: 0.,
                colors: shader.colors,
                numbers: shader.numbers,
                origin,
                viewport: [viewport.Width, viewport.Height],
                clip: [
                    mask.origin.x.0,
                    mask.origin.y.0,
                    mask.right().0,
                    mask.bottom().0,
                ],
            };
            update_buffer(ctx, buffer, &[params])?;
            (vertex, pixel)
        } else {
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
            update_buffer(ctx, buffer, &[params])?;
            (&program.vertex, &program.fragment)
        };
        set_pipeline_state(
            ctx,
            &[None],
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            vertex,
            fragment,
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
