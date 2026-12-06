//! macOS: AVFoundation's reader decodes into full-range 4:2:0 IOSurfaces, what Metal's surface path draws.

use std::{path::Path, sync::mpsc::Sender, time::Duration};

use gpui_kit::{Bounds, Pixels, Window};
use objc2::{rc::autoreleasepool, runtime::AnyObject};
use objc2_av_foundation::{AVAssetReader, AVAssetReaderStatus, AVAssetReaderTrackOutput, AVMediaTypeVideo, AVURLAsset};
use objc2_core_foundation::CFRetained;
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetHeight,
    CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange,
};
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};

use super::Sink;

/// An IOSurface-backed frame.
pub struct Held(Surface);

// SAFETY: made only of the reader's output, whose settings ask for IOSurface backing: a thread-safe CF object.
unsafe impl Send for Held {}

pub type Surface = CFRetained<CVPixelBuffer>;
/// AVFoundation needs no device of the window's.
pub struct Device;

pub fn device(_: &Window) -> Option<Device> {
    Some(Device)
}

pub fn surface(held: &Held) -> Surface {
    held.0.clone()
}

pub fn paint(window: &mut Window, bounds: Bounds<Pixels>, surface: Surface) {
    window.paint_surface(bounds, surface);
}

/// Decodes `path` into `frames`, looping, until they are dropped; the first frame's thumbnail, or why there is none,
/// goes to `ready` first. A file that fails midway stops on its last frame.
pub fn decode(path: &Path, _: Device, frames: Sink, ready: Sender<Result<Vec<[u8; 3]>, String>>) {
    let Some(path) = path.to_str() else { return drop(ready.send(Err("not a UTF-8 path".into()))) };
    // SAFETY: a file URL and no options.
    let asset = unsafe { AVURLAsset::URLAssetWithURL_options(&NSURL::fileURLWithPath(&NSString::from_str(path)), None) };
    #[expect(deprecated, reason = "the async loader takes a block; this thread may wait")]
    // SAFETY: AVFoundation's own media type, on a live asset.
    let track = unsafe { AVMediaTypeVideo.and_then(|kind| asset.tracksWithMediaType(kind).firstObject()) };
    let Some(track) = track else { return drop(ready.send(Err("no video track".into()))) };
    // SAFETY: a live track.
    let step = Duration::from_secs_f32(1. / unsafe { track.nominalFrameRate() }.max(1.));
    // Metal's surface path draws only full range; IOSurface backing lets it map the planes.
    let format = NSNumber::new_u32(kCVPixelFormatType_420YpCbCr8BiPlanarFullRange);
    let surface = NSDictionary::<NSString, AnyObject>::new();
    let settings = NSDictionary::<NSString, AnyObject>::from_slices(
        &[&*NSString::from_str("PixelFormatType"), &*NSString::from_str("IOSurfaceProperties")],
        &[&*format as &AnyObject, &*surface as &AnyObject],
    );
    let (mut start, mut ready) = (Duration::ZERO, Some(ready));
    // A reader cannot seek: each loop is a new one.
    loop {
        let last = autoreleasepool(|_| {
            // SAFETY: the asset's own track, settings of the documented keys; the output joins a reader not yet started.
            let (output, reader) = unsafe {
                let output = AVAssetReaderTrackOutput::assetReaderTrackOutputWithTrack_outputSettings(&track, Some(&settings));
                output.setAlwaysCopiesSampleData(false);
                let reader = AVAssetReader::assetReaderWithAsset_error(&asset).ok()?;
                reader.addOutput(&output);
                (output, reader)
            };
            // SAFETY: a live reader with its output.
            if !unsafe { reader.startReading() } {
                return None;
            }
            let mut last = None;
            // SAFETY: the started reader's output, read on this thread only.
            while let Some(sample) = unsafe { output.copyNextSampleBuffer() } {
                // SAFETY: a live sample.
                let (buffer, seconds) = unsafe { (sample.image_buffer(), sample.presentation_time_stamp().seconds()) };
                let Some(buffer) = buffer else { continue };
                let at = start + Duration::from_secs_f64(seconds.max(0.));
                // Anything but full-range 4:2:0 ends the video: Metal's surface path draws only that.
                if CVPixelBufferGetPixelFormatType(&buffer) != kCVPixelFormatType_420YpCbCr8BiPlanarFullRange {
                    return None;
                }
                let size = (CVPixelBufferGetWidth(&buffer) as u32, CVPixelBufferGetHeight(&buffer) as u32);
                if let Some(ready) = ready.take() {
                    ready.send(Ok(thumbnail(&buffer))).ok()?;
                }
                frames.send((at, (Held(buffer), size))).ok()?;
                last = Some(at);
            }
            // A read that failed ends here, not in a loop of what it read.
            // SAFETY: a live reader.
            last.filter(|_| unsafe { reader.status() } == AVAssetReaderStatus::Completed)
        });
        let Some(last) = last else { return };
        start = last + step;
    }
}

/// The frame's pixels as Metal's surface shader draws them: BT.601, full range.
fn thumbnail(buffer: &CVPixelBuffer) -> Vec<[u8; 3]> {
    // SAFETY: a live buffer, unlocked below.
    if unsafe { CVPixelBufferLockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly) } != 0 {
        return Vec::new();
    }
    let plane = |index| (CVPixelBufferGetBaseAddressOfPlane(buffer, index) as *const u8, CVPixelBufferGetBytesPerRowOfPlane(buffer, index));
    let ((luma, luma_row), (chroma, chroma_row)) = (plane(0), plane(1));
    let size = (CVPixelBufferGetWidth(buffer) as u32, CVPixelBufferGetHeight(buffer) as u32);
    let pixels = if luma.is_null() || chroma.is_null() {
        Vec::new()
    } else {
        // SAFETY: the locked planes of a 4:2:0 picture of `size`.
        unsafe {
            super::grid(luma, luma_row, chroma, chroma_row, size, |l, cb, cr| {
                let (cb, cr) = (cb - 128., cr - 128.);
                [l + 1.402 * cr, l - 0.3441 * cb - 0.7141 * cr, l + 1.772 * cb]
            })
        }
    };
    // SAFETY: pairs with the lock above; the planes are not read after it.
    unsafe { CVPixelBufferUnlockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly) };
    pixels
}
