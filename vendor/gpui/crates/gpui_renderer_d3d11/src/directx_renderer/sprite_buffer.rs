//! Fork: one immutable instance stream and a live sheet, independent of atlas placement.

use super::*;
use gpui::{PaintSpriteBuffer, ResidentSprites, SpriteBuffer, SpriteInstance};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BOX, D3D11_SUBRESOURCE_DATA, D3D11_USAGE_IMMUTABLE,
};

struct Resident {
    device: ID3D11Device,
    instances: Option<ID3D11ShaderResourceView>,
    count: u32,
    // Cached draws share the mask even if the first hide comes after their recording.
    mask: std::sync::OnceLock<(ID3D11Buffer, Option<ID3D11ShaderResourceView>)>,
    sheet: ID3D11Texture2D,
    view: Option<ID3D11ShaderResourceView>,
    cell: [u32; 2],
    columns: u32,
    program: Arc<Program>,
}

pub(super) struct Program {
    vertex: ID3D11VertexShader,
    fragment: ID3D11PixelShader,
    camera: Option<ID3D11Buffer>,
}

#[repr(C)]
struct Camera {
    center: [f32; 2],
    axis: [f32; 2],
    origin: [f32; 2],
    offset: [f32; 2],
    mask: Bounds<ScaledPixels>,
    hidden: [u32; 2],
    cell: [u32; 2],
    columns: u32,
    opacity: f32,
    first: u32,
    filtered: u32,
}

const _: () = assert!(size_of::<Camera>() == 80 && size_of::<SpriteInstance>() == 16);

impl D3D11Renderer {
    /// Rebuild on a replacement device; otherwise copy only staged cells and visibility changes.
    pub fn prepare_sprite_buffer(
        &mut self,
        buffer: &SpriteBuffer,
    ) -> Result<Option<ResidentSprites>> {
        let Some(devices) = &self.devices else {
            return Ok(None);
        };
        let device = &devices.device;
        if let Some(previous) = buffer.resident()
            && let Some(resident) = previous.downcast_ref::<Resident>()
            && resident.device == *device
        {
            for slot in buffer.dirty_slots() {
                resident.upload(&devices.device_context, slot, buffer)?;
            }
            if buffer.visibility_dirty() {
                resident.upload_mask(&devices.device_context, buffer.visibility_words())?;
            }
            return Ok(Some(previous.clone()));
        }

        let cell = buffer.cell_size();
        let (w, h) = (cell.width.0 as u32, cell.height.0 as u32);
        let slots = u32::try_from(buffer.images().len())?;
        let columns = (slots as f64).sqrt().ceil() as u32;
        let rows = slots.div_ceil(columns);
        // Bound both dimensions before multiplying, including the padding in the last row.
        if w > 8192 / columns
            || h > 8192 / rows
            || w * columns * h * rows * 4 > 32 * 1024 * 1024
            || size_of_val(buffer.instances()) > MAX_INSTANCE_BUFFER_SIZE
        {
            return Ok(None);
        }
        let desc = D3D11_BUFFER_DESC {
            ByteWidth: size_of_val(buffer.instances()) as u32,
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            MiscFlags: D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0 as u32,
            StructureByteStride: size_of::<SpriteInstance>() as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA {
            pSysMem: buffer.instances().as_ptr().cast(),
            ..Default::default()
        };
        let mut stream = None;
        // SAFETY: the nonempty, padding-free slice spans ByteWidth and lives through CreateBuffer.
        unsafe { device.CreateBuffer(&desc, Some(&data), Some(&mut stream))? };
        let instances = create_buffer_view(device, &stream.context("creating sprite instances")?)?;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: columns * w,
            Height: rows * h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let pitch = desc.Width * 4;
        let mut pixels = vec![0u8; (pitch * desc.Height) as usize];
        for (i, image) in buffer.images().iter().enumerate() {
            let Some(bytes) = image.as_ref().and_then(|image| image.as_bytes(0)) else {
                continue;
            };
            let x = i as u32 % columns * w;
            let y = i as u32 / columns * h;
            for (row, bytes) in bytes.chunks_exact((w * 4) as usize).enumerate() {
                let start = ((y + row as u32) * pitch + x * 4) as usize;
                pixels[start..start + bytes.len()].copy_from_slice(bytes);
            }
        }
        let data = D3D11_SUBRESOURCE_DATA {
            pSysMem: pixels.as_ptr().cast(),
            SysMemPitch: pitch,
            ..Default::default()
        };
        let mut sheet = None;
        // SAFETY: a single BGRA subresource with pitch * height initialized bytes.
        unsafe { device.CreateTexture2D(&desc, Some(&data), Some(&mut sheet))? };
        let sheet = sheet.context("creating sprite sheet")?;
        let mut view = None;
        // SAFETY: the texture was created on this device for shader resource binding.
        unsafe { device.CreateShaderResourceView(&sheet, None, Some(&mut view))? };
        anyhow::ensure!(
            instances.is_some() && view.is_some(),
            "missing sprite resource"
        );
        let program = if let Some(program) = self.pipelines.sprite_program.upgrade() {
            program
        } else {
            let camera = create_constant_buffer::<Camera>(device)?;
            anyhow::ensure!(camera.is_some(), "missing sprite camera");
            let program = Arc::new(Program {
                camera,
                vertex: create_vertex_shader(
                    device,
                    shader_bytes(ShaderModule::SpriteBuffer, ShaderStage::Vertex)?,
                )?,
                fragment: create_fragment_shader(
                    device,
                    shader_bytes(ShaderModule::SpriteBuffer, ShaderStage::Fragment)?,
                )?,
            });
            self.pipelines.sprite_program = Arc::downgrade(&program);
            program
        };
        let resident = Resident {
            device: device.clone(),
            instances,
            count: buffer.instances().len() as u32,
            mask: Default::default(),
            sheet,
            view,
            cell: [w, h],
            columns,
            program,
        };
        if !buffer.visibility_words().is_empty() {
            resident.upload_mask(&devices.device_context, buffer.visibility_words())?;
        }
        Ok(Some(Arc::new(resident)))
    }
}

impl Resident {
    fn upload_mask(&self, context: &ID3D11DeviceContext, words: &[u32]) -> Result<()> {
        if let Some((mask, _)) = self.mask.get() {
            return update_buffer(context, mask, words);
        }
        let mask = create_buffer(&self.device, size_of::<u32>(), words.len())?;
        let view = create_buffer_view(&self.device, &mask)?;
        anyhow::ensure!(view.is_some(), "missing sprite mask");
        update_buffer(context, &mask, words)?;
        self.mask.get_or_init(|| (mask, view));
        Ok(())
    }

    fn upload(
        &self,
        context: &ID3D11DeviceContext,
        slot: u32,
        buffer: &SpriteBuffer,
    ) -> Result<()> {
        let [w, h] = self.cell;
        let bytes = buffer.images()[slot as usize]
            .as_ref()
            .and_then(|image| image.as_bytes(0))
            .context("missing sprite cell")?;
        anyhow::ensure!(
            bytes.len() == (w * h * 4) as usize,
            "unexpected sprite dimensions"
        );
        let left = slot % self.columns * w;
        let top = slot / self.columns * h;
        let region = D3D11_BOX {
            left,
            top,
            right: left + w,
            bottom: top + h,
            front: 0,
            back: 1,
        };
        // SAFETY: the cell is in the sheet and the checked bytes cover every row until the copy returns.
        unsafe {
            context.UpdateSubresource(
                &self.sheet,
                0,
                Some(&region),
                bytes.as_ptr().cast(),
                w * 4,
                0,
            )
        };
        Ok(())
    }
}

impl D3D11Renderer {
    pub(super) fn draw_sprite_buffer(&self, batch: &PaintSpriteBuffer) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;
        let Some(gpu) = batch.resident.downcast_ref::<Resident>() else {
            return Ok(());
        };
        if gpu.device != devices.device || batch.range.is_empty() || batch.range.end > gpu.count {
            return Ok(());
        }
        let ctx = &devices.device_context;
        let program = &gpu.program;
        let camera = Camera {
            center: batch.center,
            axis: batch.axis,
            origin: batch.origin,
            offset: batch.offset,
            mask: batch.content_mask.bounds,
            hidden: batch.hidden,
            cell: gpu.cell,
            columns: gpu.columns,
            opacity: batch.opacity,
            first: batch.range.start,
            filtered: u32::from(gpu.mask.get().is_some()),
        };
        update_buffer(
            ctx,
            program.camera.as_ref().context("sprite camera")?,
            &[camera],
        )?;
        let pipeline = &self.pipelines.poly_sprites;
        set_pipeline_state(
            ctx,
            slice::from_ref(&gpu.instances),
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &program.vertex,
            &program.fragment,
            &pipeline.blend_state,
            &pipeline.depth_stencil_state,
        );
        // SAFETY: all bindings belong to the active device. Unbind so the context doesn't retain the view's buffers.
        unsafe {
            ctx.VSSetConstantBuffers(2, Some(slice::from_ref(&program.camera)));
            ctx.PSSetConstantBuffers(2, Some(slice::from_ref(&program.camera)));
            if let Some((_, view)) = gpu.mask.get() {
                ctx.VSSetShaderResources(2, Some(slice::from_ref(view)));
            }
            ctx.PSSetShaderResources(0, Some(slice::from_ref(&gpu.view)));
            ctx.DrawInstanced(4, batch.range.end - batch.range.start, 0, 0);
            ctx.VSSetConstantBuffers(2, Some(&[None]));
            ctx.PSSetConstantBuffers(2, Some(&[None]));
            ctx.VSSetShaderResources(1, Some(&[None, None]));
            ctx.PSSetShaderResources(0, Some(&[None, None]));
        }
        Ok(())
    }
}
