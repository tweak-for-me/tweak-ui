//! Fork: a window can write to a texture owned by its caller.

use windows::Win32::{
    Foundation::RECT,
    Graphics::Direct3D11::{ID3D11Device, ID3D11Texture2D},
};

/// Receives a frame during drawing. Do not reenter GPUI or wait for the GPU here.
/// See [`D3D11Frame::write`] for destination requirements in either mode.
pub enum D3D11Output {
    /// Copy the finished window into a supplied texture before presenting as usual.
    Copy(Box<dyn FnMut(D3D11Frame<'_>)>),
    /// While app-cloaked, render directly to the supplied render target without presenting.
    /// Dropping the frame skips rendering. Visible windows draw normally without a callback.
    Offscreen(Box<dyn FnMut(D3D11Frame<'_>)>),
}

type Paint<'a> = dyn FnMut(&ID3D11Texture2D, Option<RECT>) -> anyhow::Result<bool> + 'a;

enum Writer<'a> {
    Full(&'a mut dyn FnMut(&ID3D11Texture2D) -> anyhow::Result<()>),
    Offscreen(&'a mut Paint<'a>),
}

/// One opportunity to write a frame. Drop it when no target is free.
pub struct D3D11Frame<'a> {
    /// The current device, which can change after recovery.
    pub device: &'a ID3D11Device,
    /// Width and height in device pixels.
    pub size: (u32, u32),
    write: Writer<'a>,
}

impl<'a> D3D11Frame<'a> {
    #[doc(hidden)]
    pub fn new(
        device: &'a ID3D11Device,
        size: (u32, u32),
        write: &'a mut dyn FnMut(&ID3D11Texture2D) -> anyhow::Result<()>,
    ) -> Self {
        Self {
            device,
            size,
            write: Writer::Full(write),
        }
    }

    #[doc(hidden)]
    pub fn offscreen(device: &'a ID3D11Device, size: (u32, u32), write: &'a mut Paint<'a>) -> Self {
        Self {
            device,
            size,
            write: Writer::Offscreen(write),
        }
    }

    /// Use an exclusively owned texture on `device` matching `size`: BGRA8 UNORM, DEFAULT
    /// usage, one mip and array slice, sample count 1 and quality 0. Offscreen also needs
    /// `D3D11_BIND_RENDER_TARGET`. The window's own buffer is never a valid destination.
    /// The caller must confirm GPU completion before publishing or reusing the destination.
    /// Errors may modify the target. Do a complete write before publishing or clipping again.
    pub fn write(self, target: &ID3D11Texture2D) -> anyhow::Result<()> {
        self.paint(target, None).map(|_| ())
    }

    /// Like [`Self::write`], with all damage since this target's last successful write.
    /// Include old and new footprints in device pixels, right and bottom exclusive.
    /// Use `write` for a new target, repack, clear colour change or unknown contents.
    /// On error invalidate the target and fully rewrite it before publishing or clipping.
    /// Returns true for a clipped draw, false for a complete write (including copy mode).
    pub fn write_region(self, target: &ID3D11Texture2D, rect: RECT) -> anyhow::Result<bool> {
        self.paint(target, Some(rect))
    }

    fn paint(self, target: &ID3D11Texture2D, rect: Option<RECT>) -> anyhow::Result<bool> {
        match self.write {
            Writer::Full(copy) => copy(target).map(|_| false),
            Writer::Offscreen(paint) => paint(target, rect),
        }
    }
}
