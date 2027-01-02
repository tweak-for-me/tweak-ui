---
paths:
  - "vendor/**"
---

# GPUI fork

- `vendor/gpui` is official GPUI as a git subtree with the fork's changes, every crate patched in by the workspace's `[patch.crates-io]`; every app on the kit repeats those lines. A crate left out of the patch comes unforked from crates.io and may not build against the forked `gpui`.
- Every change is marked `Fork:` in a comment and listed in `vendor/README.md` in the same change. A comment names no app: the fork serves any app on GPUI.
- Upstream's public API stays as it was: a new behavior is a new method, field or opt-in, never a changed signature or a renamed item.
- A cost the kit's effects need is paid only when they are used: D3D11's multithread protection once an app borrows the device, including for a frame destination.
- A draw-scoped D3D11 output replaces the shared mirror. Never expose the swap chain buffer. Only an app cloak permits offscreen rendering. Present the latest scene on reveal. Redirect both the texture and view through all passes; drop both before the caller signals completion.
- KMT readers give no exclusive lease: copy from a private target, never render into the shared texture. A crop batch publishes all handles or none, after one flush.
- Offscreen damage is relative to each destination, not the last frame. Clear and scissor the same rectangle. Restore raster state on error. Use complete scenes for target reads and independent animation.
- A scene struct is uploaded raw to wgpu: its WGSL twin keeps Rust's field order under WGSL alignment (explicit pad fields), and `Quad` stays a multiple of 16 bytes for WebGL's texel reader; `cargo test -p gpui_renderer_wgpu` checks all four shader variants; every Windows build compiles the HLSL with `fxc`.
- An ordered sprite layer never crosses atlas textures: scene sorting keeps insertion order only for ties. Resolve tiles anew on each paint.
- Retained sprites own their sheet and visibility mask. Replay shares the last uploaded cells and mask but keeps the painted camera, range and clip. Mask bits index the whole stream, not the draw range. A device change invalidates the resident copy, not its CPU source.
- A shader slot is resolved at paint. Its program and parameters belong to the scene through replay. Only host-compiled code, never bytes from a package. A failed creation stays failed for that program on that device.
- An effect layer's motion lives in the shader's clock alone: a value that must change with time never goes through a view. Its frame demand is read from the finished scene, so a replayed layer counts and a gone one stops the frames.
- A morph is two primitives around a popup's own paint, in its own deferred draw: the renderer copies the frame at each and draws between the copies. Two that run at once interleave, so each has its own place in the copies. What a popup paints past its box (its shadow) must lie within `REACH`, or it stands still beside the drop. No memory for the copies: the popup is there at once, the frame goes on.
- A picture is found by the marks it left among the scene's paint operations, not by an index: a cached view's replay carries them along. It holds atlas tiles, so each paint of it counts the images of its frame as painted, and glyphs dropped from the atlas (another scale, a device lost) end it.
- What a cached view's elements read from the window while drawn (`with_outlines`, `with_inert`, `zoom`) is in the view's cache key, or a replay keeps the old.
- Windows: an app-cloaked window needs frames for mirroring and pre-reveal draws. A shell or inherited cloak still suspends them. Idle mirrors sleep: stop mirroring before reveal or refresh on reveal.
- Never repost a borrowed `LPARAM` after a nested draw. The D3D11 monitor lends its snapshot only for the synchronous send.
- An axis reservation uses the enabled mount's identity, not its position or row index. Resolve direction once at slop, including on release. A touch that stops momentum belongs to the pan.
- Web touch: one owner at a time. A second contact cancels the first's pan, long press, tap and keyboard eligibility and starts a pinch; lifting one finger resumes as a pan only, never a tap or fling. `PinchEvent::rotation` and the recognizer's `DispatchEventResult::touch_tap` for the IME exist on `wasm32` alone.
- `navigator.clipboard` can be absent on LAN HTTP. Probe before calling it. Keep the call inside the gesture and handle rejection asynchronously.
- Wheel smoothing is opt-in. Only line deltas glide; precise pixels already carry inertia. Drive steps from mounted containers with current layout bounds, never a callback loop that outlives the view.
- A middle scroll is a glide that takes its speed from the pointer. The container's glide owns it and the window holds it weakly, so whatever cancels the glide ends it; at rest it asks for no frame.
- To follow a new release: `git subtree pull` (`vendor/README.md`), and keep `gpui-kit`'s exact pin in step.
