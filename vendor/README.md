# GPUI fork

`gpui/` is official GPUI ([zed-industries/gpui](https://github.com/zed-industries/gpui), v0.3.0) as a git subtree. The fork's changes are marked `Fork:` in comments. The root `Cargo.toml` patches every crate of it in, and an app on the kit repeats those lines.

Update: `git subtree pull --prefix vendor/gpui https://github.com/zed-industries/gpui <tag> --squash`, then keep `gpui-kit`'s exact pin in step.

## Changes

Text and focus:
- `Styled::letter_spacing`, `Styled::text_transform`: CSS `letter-spacing` and uppercase, keyed in the line layout cache.
- `TextLayout::is_truncated`.
- `InteractiveElement::focus_outline` (`Outline`, `Window::defer_outline`): a ring for keyboard focus only.
- Keyboard focus scrolls into view through nested scroll containers and lists, its ring included.
- Tab stops are a log sorted once on use.

Scroll:
- `App::set_smooth_wheel` eases wheel lines; precise pixels pass through.
- `ScrollHandle::adjust_for_reflow` keeps the wheel's travel when rows settle.

Shapes and effects:
- `Styled::nose(Nose)`: a popover's nose. `Quad`, `Shadow` and `Backdrop` carry its `NoseShape`.
- Drop shadows outside their box, as CSS: `Shadow::outside`, `Window::paint_outer_shadows`, `paint_nosed_inset_shadows`, `paint_nosed_quad`.
- `Styled::backdrop_filter(BackdropFilter)`, `Window::paint_backdrop`: blur with a liquid glass edge. `Scene::opaque_prefix_quad_count`: the opaque prepass stops at the first backdrop.
- `Window::paint_image_transformed`: an image turned by a matrix.
- A tour: `Window::paint_spotlight`, `cache_views`, `capture_focus`, `hold_outside`.

Drawing order and caching:
- Deferred draws are stacking contexts: a nested one stays between its layer and the next. They prepaint in paint's order.
- Cached views replay inside a redrawn parent. An entity a view read redraws it on notify (`Frame::readers`, `Window::frame_number`).
- `Anchored::attach_tracked`: reads its target at prepaint, so a dropdown follows its trigger in the same frame.

Windows of another program:
- `Window::mirror_frames`: each drawn frame copied into a shared texture.
- `Window::mirror_cursor`, `Window::hold_active`.
- `Window::paint_surface` draws NV12 on D3D11, `Window::d3d11_device` (multithread protection on only once handed out).
- `keystroke_in`: a key typed into another thread's window, in its layout.

Accessibility:
- `InteractiveElement::aria_disabled`, `no_hover`.
- `Interactivity::{tracked_focus, tab_order, has_hover}` read back what a caller set.
- An assistive tech Click focuses first.
- `Window::capture_a11y_debug` opts out of per-frame tree retention.

Smaller ones:
- `PathPromptOptions::filter` (`FileFilter`): a file prompt with types; it picks a path without opening it.
- `Asset::failure_level`: an image 404 logs at debug. A decoded still image moves into its frame.
- A file drag counts as pointer input.

Windows:
- Vsync wakes a window only on frame demand. An app-cloaked window stays `Hidden` but can draw offscreen. A shell or inherited cloak stops frames.
- A fullscreen window fills its monitor. `PopUp` is `WS_POPUP`.
- Runs under Wine: no `icuuc`, DirectWrite fallback, optional Direct Manipulation.
- A failed composition swap chain falls back to a window one.

## For code written for upstream

New fields break struct literals without `..`:
- `TextStyle`
- `Style` (`backdrop_filter`, `nose`)
- `Quad` (`nose`)
- `Shadow` (`outside`, `element_*`)
- `PolychromeSprite` (`transformation`)
- `PathPromptOptions` (`filter`)
- `Scene` (`backdrops`)

New variants break an exhaustive `match` on `Primitive` or `PrimitiveBatch`.

## Debts

- Metal: no nose, no outside shadows, no backdrop pass. A turned image is drawn upright. Not built on a Mac.
- wgpu (Linux, web): no backdrop pass, so a backdrop draws nothing.

# Forked crates

Copies of crates.io releases with the fork's changes (marked `Fork:` in their comments), used through `[patch.crates-io]` in the root `Cargo.toml`. Examples, tests and benches are left out.

- `gpui-pre` 0.3.14 - `paint_surface`, the window's D3D11 device and `mirror_frames` (each drawn frame copied into a KMT-shared texture, with its adapter's PCI device id) on Windows; `mirror_cursor` (the cursor the window wants on each change, hovered or not); `hold_active` (a window counted active while its keys come from elsewhere). `Anchored::attach_tracked`: a target read at prepaint, so a dropdown follows its trigger's bounds of the same frame. `Backdrop`, CSS `backdrop-filter` with a liquid glass edge (refraction, a rim lit from the top left): `Styled::backdrop_filter`, `Window::paint_backdrop`; `Scene::opaque_prefix_quads` gives the prefix of quads before the first backdrop in final batch order (empty when unproven). A styled element's drop shadows are left out of its own box, as CSS's (`Shadow::outside`, `Window::paint_outer_shadows`); `Shadow::pad` and `paint_inset_shadows` are upstream's, the nosed inset shadows are `paint_nosed_inset_shadows`; `Style::paint` and the shadow helpers skip shadow setup when no matching shadows exist. CSS `letter-spacing` and `text-transform: uppercase` (`Styled::letter_spacing`, `Styled::text_transform`): kept on `TextStyle` and passed by `TextLayout` through `TextSystem::line_wrapper_styled` and `WindowTextSystem::shape_text_styled`, keyed in the line layout cache (`LayoutRun`) and applied on a miss, letters cased in place and moved apart after shaping; truncation measures them too. `InteractiveElement::focus_outline` (`Outline`): a ring while keyboard focused, as CSS `:focus-visible { outline }`, drawn deferred at the current draw priority in the ancestors' mask grown by the ring, at the opacity its box painted with, none if it did not (`Window::defer_outline`); none in a prompt, a drag or a tooltip. `App::set_smooth_wheel` opts into eased wheel lines for scrolling divs and lists; precise pixels and reduced motion bypass it. `ScrollHandle::adjust_for_reflow` preserves wheel travel when row heights settle. Focus moved by the keyboard asks to be scrolled into view, its ring included (`Window::revealing`); a scroll container takes `request_autoscroll` after its children's prepaint, scrolls the least that shows it in its content box, notifies its view on the next frame and passes it on (`Scrollport`); a `List` keeps a request left before it for the containers around. Deferred draws prepaint in paint's order, by priority with a nested draw after its peers, so their hitboxes stack as painted; a deferred draw's mask applies in its prepaint too, and a cached view is redrawn when its deferred priority changes. Per frame: tab stops are a log sorted once on use, not a tree per insert; a truncated text's measure hits the cache; the wrapped-line cache is keyed by `max_lines` too, and `TextLayout::is_truncated` says whether layout cut the text, kept across measure cache hits; `BoundsTree` is an R-tree that splits full nodes, its entries inline (with upstream's `(ordering, kind)` keys). Cached views: an entity a view read while drawn marks it dirty when notified (`Frame::readers`); a cached view replays only the last frame's ranges (`Window::frame_number`), not older ones left by a reused ancestor, and so replays inside a cached view drawn again too (upstream redraws all of them); no reuse while assistive tech is active, its nodes coming from prepaint; its replay carries its window control areas too, so a title bar inside a cached view still drags. A tour's spotlight: `Window::paint_spotlight` (the window but a rounded hole, its edge feathered: `Shadow::outside` is the edge's width), `Window::cache_views` (off, no view is reused), `Window::capture_focus` (the focus handles tracked in a prepaint), `Window::hold_outside` (no `on_mouse_down_out`, as under a prompt). An assistive tech Click focuses its element first, as a pointer press does. `Window::capture_a11y_debug` lets an app opt out of per-frame accessibility tree retention, and `A11yDebug` defers timestamp formatting and tab-stop counting until `debug_a11y_tree_json()`. `InteractiveElement::aria_disabled`: the node an element writes is marked disabled, as GPUI had no setter for it. `InteractiveElement::no_hover`: the hover style dropped, as `hover` asserts it is set once. `Interactivity::{tracked_focus, tab_order, has_hover}` read back what a caller set on an element (its tab stop is unset apart from `false`), so a control built over it keeps them. A popover's nose: `Styled::nose(Nose)` (`Nose::toward` a target's bounds, a width, a height, a tip radius, a bend), resolved in `Style::paint` against the final bounds to a `NoseShape` (the side facing the target, its axis centered on what the target shares with that edge, kept clear of the corners; none if the target is beside no side); `Quad`, `Backdrop` and `Shadow` carry it (`Window::paint_nosed_quad`, a `nose` argument of `paint_backdrop` and `paint_outer_shadows`, `paint_nosed_inset_shadows`) and their `bounds` include it: the box is those less `height` on the nose's side, recovered in one place, the shader's `shape_sdf`. A nosed quad is not split into strips. `Window::paint_image_transformed`: an image turned by a matrix in device pixels, as `paint_svg`'s (`PolychromeSprite::transformation`, ordered and culled by its turned bounds), with no rounded corners or grayscale. A decoded still image is moved into its frame list, not cloned (`decode_static_image_from_decoder`). `img`'s loader (`ImgResourceLoader`, now `ImageLogger`) logs a 404 at debug, a fallback being the usual answer to it; other failures as `AssetLogger`.
- `gpui-pre-apple` 0.3.14 - draws `Backdrop`s (`metal_renderer/backdrop.rs`: halved, blurred both ways with incremental Gaussian weights and bilinear tap pairing, laid back saturated, bent and lit at the edge) and clips `Shadow::outside`, its edge fading over that many pixels; runs the opaque-quad prepass and quad suppression on `Scene::opaque_prefix_quads` before the first backdrop (skipping when unproven) and restores the depth attachment and globals on the resumed encoder; the layer is framebuffer-only (as upstream) until a scene with a backdrop is drawn, then it is not, so a backdrop can read it (it stays so; a drawable made before, a display link's, has its backdrops skipped for that frame, so the first one may show a frame late; not built on a Mac). A polychrome sprite's `transformation` is not read: a turned image is drawn upright. The shader types come from `../gpui-pre`, not a snapshot. `shape_sdf` is `quad_sdf` plus the nose (a wedge, its tip rounded, melted into the box by a polynomial smooth minimum), used by a nosed quad (one border width along the outline), the backdrop (its edge and rim follow the outline; its bevel is the box's, a point of the nose taken at the box's edge, since the nose's own distance folds along its axis; the rim's normal is mirrored over the nose's two slopes, so both have an edge) and the shadow clip. `gpui-pre-wgpu` (Linux, web) is not forked and would not build against the new batch.
- `gpui-pre-windows` 0.3.14 - `draw_surfaces`: NV12 textures drawn by a shader (slots `t4`/`t5`, past the path buffers); the device is made with video support, so Media Foundation decodes on it, and its multithread protection is turned on when `Window::d3d11_device` hands the device out, not before. A fullscreen window ignores the minimum size, so it fills a monitor smaller than that, and keeps filling its monitor when the DPI changes. A `PopUp` window is `WS_POPUP`, with no frame or rounded corners. The vsync thread's redraw of a window destroyed but not yet unlisted logs nothing. The vsync thread wakes a visible window only when it asked for a frame (`FrameDemand`: `request_frame`, `schedule_frame`, the frame waker, a forced render, a DirectManipulation gesture or its inertia), so an idle window is not drawn every vblank; device loss is still checked each vblank. The key code takes the keyboard layout as an argument (`ToUnicodeEx`, `MapVirtualKeyExW`; its own windows pass this thread's), and `keystroke_in` makes the keystroke of a key typed into another thread's window, in that thread's layout with a given key state. Backdrops are drawn as on Metal (`directx_renderer/backdrop.rs`: the region under one copied into a dedicated `grab` texture, as the swap chain's buffer cannot be sampled, then halved, blurred both ways with incremental Gaussian weights and bilinear tap pairing and laid back saturated, bent and lit at the edge; runs the opaque-quad prepass and quad suppression (`opaque_quad_count`) on `Scene::opaque_prefix_quads` before the first backdrop), `Shadow::outside` is clipped out of its element, and a nosed quad, a backdrop and a shadow's clip follow `shape_sdf`, as `shaders.metal`'s. A turned polychrome sprite is clipped by `SV_ClipDistance`, as a monochrome one; an upright one keeps its quad cut to the mask. Under Wine it starts: no `icuuc.dll` import (the jump list measures its own buffer), a font set without `GetMatchingFonts(family, ..)` or `AddMappings` falls back to the family's own matching, a window without Direct Manipulation only lacks touchpad gestures, and a failed composition swap chain falls back to a window one.

Upstream's public API is kept: what the fork added is new items, never a renamed, removed or re-signed one. What an added field or variant breaks in code written for upstream: a struct literal without `..` of `TextStyle` without `..Default::default()`, `Style` (`backdrop_filter`, `nose`), `Quad` (`nose`), `Shadow` (`outside`, `element_nose`, `element_bounds`, `element_corner_radii`), `PolychromeSprite` (`transformation`) and, on Windows, `PaintSurface` (`texture`); an exhaustive `match` on `Primitive` (`Backdrop`) or `PrimitiveBatch` (`Backdrops`); `Scene`'s literal (`backdrops`).

To update one, copy the new release over it and apply the changes again: `git diff` against the commit that added the release shows them.
