---
paths:
  - "web/**"
---

# Web kit

- `web/ui` (`@tweak/ui`, source only), `web/theme` (`@tweak/theme`: the theme crate's `css` as WASM), `web/gallery`
  (Storybook): a pnpm workspace with its own lockfile. Decisions: `DESIGN.md` (Web kit); progress: `web/PLAN.md`.
- The spec is the GPUI kit and `DESIGN.md`; the code is ported from a Vue kit an app already has. A component comes
  when an app needs it, checked against its GPUI counterpart (look, states, motion); no parity for its own sake.

## Surface

- `@tweak/ui`: the `Tw*` components, `useToast`, `applyTheme`, their types; `styles.css`, imported after the app's
  `@import "tailwindcss"`; `@tweak/ui/vite` (`tweakUi()`: the kit as source, never pre-bundled, and its icons).
- `@tweak/theme`: `loadTheme(wasm?)`, a theme file's text to `[name, value][]`.
- A page reads the theme's names (`DESIGN.md`, Names); `tokens.css` maps Tailwind's onto them.

## Rules

- The kit derives no color, size or font: a name it lacks goes into `tweak_theme::css` first, then the bless.
- A tint is `data-tone` with `--tone-*` (`base.css`); the prop is `tone`.
- Distance moves through `--travel` (0 when motion is reduced); a loop runs only under `motion-full:`.
- Hover looks sit under `@media (hover: hover)`: a tap would leave them lit.
- Every component gets a story in `web/gallery/stories/<kind>/`, made of kit components only, naming no app.
- `web/ui/tests` hold the rest (copy, literals, layers, where component CSS lives); a rule they enforce stays there.

## Generated, committed

- `web/ui/src/theme.generated.css`: `TWEAK_BLESS=1 cargo test -p tweak-theme css`.
- `web/theme/dist`: `pnpm --dir web/theme build` after a change under `theme/` or `web/theme/src`; a test compares
  the sources' hash. Committed, so a git install builds no Rust.

## Traps

- A plain `@theme inline` redeclares the theme's names in `:root`; `@theme inline reference` does not.
- A role in the `font` shorthand outranks `text-control-*`: `type.css` writes longhands.
- An SFC `<style>` lands before Tailwind's layer order, so its `@layer components` sinks under `base`.
- The icon plugin takes every literal `icon-[set--glyph]`, comments included.
- The engine's exports carry `tw_`: a bare `free` replaces libc's in the native build clippy runs.
- Reka sets `--reka-*` at runtime: the contract test exempts them.
