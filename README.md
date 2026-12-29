# tweak-ui

A themable UI kit for GPUI and the web (Vue): every color, shadow and size comes from a few knobs, so a scheme needs no build: a JSON file for GPUI, CSS properties for Vue.

```sh
cargo run --release                         # the gallery: theme.json in the working dir is the patch over a preset
STORY=form/checkbox cargo run --release     # opens that story; TWEAK_TWEAKS=0 docks the tweaks closed
TWEAK_KNOBS='{"surface":"glass","stage":"noisy"}' cargo run --release   # keys over theme.json for this run, never saved
TWEAK_SHOT=out.png cargo run --release -p tweak-gallery --features shot   # saves the first frames and quits
```

In the gallery Cmd+, (Ctrl+, on Windows) or the heading's switch shows or hides the tweaks.

```sh
pnpm --dir web install
pnpm --dir web/gallery dev      # the web kit's storybook; its toolbar turns the same knobs
pnpm --dir web verify           # types, lint, tests
TWEAK_BLESS=1 cargo test -p tweak-theme css   # the web kit's CSS after a change to the theme
```

- `theme/` - `tweak-theme`, no GPUI: `color` (OKLCH: ink, gamut), `knobs` (what the user turns, source overrides), `style` (the widgets' character: text roles, control sizes), `file` (a patch over a preset: version, extends, a bad key skipped), `resolve` (one pure function, run on a change) into `theme`'s plain data, `live` (the same formulas as the web kit's CSS); presets `oled` (what a file extends by default), `hud`, `web` (the Vue kit's default) and `winter`.
- `ui/` - `tweak-ui`, the kit: the resolved theme as tokens, gpui-component's theme, `widgets` (read only the tokens; folders by kind: `form/`, `menu/`, `nav/`, flat to the caller), the stage (its video decoders behind the `video` feature: AVFoundation on macOS, Media Foundation on Windows), tours.
- `gallery/` - `tweak-gallery`, the kit's storybook, self-contained (its own fonts, stock icons): a tree of stories (`stories/`, one per kit control, in the kit's folders), the open story on a canvas, the tweaks docked at its right over the kit's `look`.
- `web/` - the web kit, a pnpm workspace: `ui` (`@tweak/ui`: Vue 3 and Tailwind 4 components reading the theme as CSS custom properties, source only) and `gallery` (Storybook).
- `vendor/` - the GPUI fork the kit draws with (`vendor/README.md`).

## Using it

An app depends on `tweak-theme` and `tweak-ui` and repeats this workspace's `[patch.crates-io]` lines, its paths pointing at `vendor/`: patches apply only from the root of the app's workspace. Use the same `gpui-kit` pin and features as this workspace. For GPUI derives, add `extern crate gpui_kit as gpui;` at the crate root.

### The Vue kit

```css
@import "tailwindcss";
@import "@tweak/ui/styles.css";

:root {
  --accent: #7c86f8;
  --radius: 12px;
}
```

These knobs are properties: `--accent`, `--contrast`, `--tint`, `--ground`, `--lift` (`--pop-lift` for what opens over the page), `--radius`, `--text` (the body's size), `--dim` (over an image stage). A translucent surface takes `--frost`, `--pop-frost` and `--pop-veil` (how much of its own color a float has: none in dark Subtle, all in light Subtle, which has no blur); its panels ignore `--lift`, its light pops `--pop-lift`. A choice is an attribute of the root: `data-mode="light"`, `data-surface="subtle | glass"`, `data-density="compact | spacious"`, `data-stage="plain | clean | noisy | grid | image"`, `data-theme="hud | oled"`. The browser computes the rest, so a change at runtime is one `setProperty` or one attribute. `<div class="tw-stage">` draws the stage; an image one shows `--stage-image`.

Subtle and Glass share their names with the GPUI kit, not their look: each kit draws what its renderer can. The web's are in `web/ui/src/surface.css`.

The colors need relative color syntax (Chrome 119, Safari 18, Firefox 128). Glass's gradient border needs `background-clip: border-area`; elsewhere it is a solid one.

### Rust widgets in the browser

The library builds on stable Rust for `wasm32-unknown-unknown`. The desktop gallery and the Vue kit are separate. Check the library with `cargo clippy -p tweak-ui --lib --target wasm32-unknown-unknown -- -D warnings`.

```toml
gpui-kit = { version = "=1.0.0", default-features = false, features = ["gpui-pre", "component", "assets", "x11"] }
```

Cargo combines features across dependencies. One `gpui-kit` with defaults enables `web-threads`, which needs nightly and cross-origin isolation. Prefer `gpui_kit::web` to another platform dependency. If using `gpui_platform` or `gpui_platform_web` directly, disable their defaults too.

Use a single-threaded `WebPlatform` and WebGL2 on plain HTTP. The browser clipboard API needs a secure context, such as HTTPS or localhost. Register fonts before opening the window. `.with_assets(tweak_ui::widgets::WidgetAssets)` embeds the controls' own icons. For custom art, register one source that checks app overrides first, then `WidgetAssets`. A second `with_assets` replaces the first. Upstream browser `Assets` starts a fetch on a cache miss, so put it last if needed.

`Stage` draws the theme, not files on the host computer. The native gallery uses the Windows renderer; see `vendor/README.md` for other platform support.

GPUI gaps worked around now: no radial gradient (a stage blob is a blurred shadow), no gradient border (glass's lit edge is the backdrop's rim).

## License

The kit, the theme and the gallery are under the [MIT License](LICENSE). The fonts in `gallery/assets/fonts` are under the SIL Open Font License (their `OFL-*.txt`). Code in `vendor/` keeps its own licenses (`LICENSE-APACHE` in each crate).
