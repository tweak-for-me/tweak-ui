# Web kit: the first slice

Status: in progress on `feat/web-kit`. A checklist, ticked as each step lands. Delete it when the slice ships; what
lasts is in `DESIGN.md` ("Web kit") and `.claude/rules/web.md`.

## Settled
- Spec: the GPUI kit and `DESIGN.md`. Code: `Steam-Organizer/packages/ui` (Vue 3.5, reka-ui, Tailwind 4). Storybook:
  `framepod-app/packages/ui/.storybook`. Neither app migrates now: Steam-Organizer adapts to this kit later.
- The slice Impulse's remote panel needs, nothing more: Button, Icon, IconTile, Chip, Dot, Eyebrow, Switch, Slider,
  Input, Select, FormField, Collapsible, ListRow, Drawer, Modal, Toast, Empty, Spinner, and what they import.
- `Tw*` components, `tw-*` classes, keyframes and symbols; the kit names no app.
- Fonts are names only. Copy a component needs ("Close", "Show password") comes in by prop.
- Theme values: one Rust function, three deliveries (host push, `@tweak/theme` WASM, static `theme.css`). The `.wasm`
  is committed built.

## Steps
1. [x] **`tweak_theme::css`**: `Theme` to `[name, value]`, the names in `DESIGN.md`; `sheet` writes a block; tests;
   `theme.generated.css` blessed (`web` preset, dark and light).
2. [x] **Scaffold `web/`**: `pnpm-workspace.yaml`, the root `package.json` (`verify`: vue-tsc, biome, vitest),
   `web/ui` (`@tweak/ui`, source only), `.gitignore`; `applyTheme` (a host's or `@tweak/theme`'s list on the root).
3. [x] **Foundation CSS**: `tokens.css` (Tailwind's names on the flat ones, `bg-tone-*` for a `data-tone`), `type.css`
   (`type-<role>`), `motion.css` (`--dur-fade`, `--dur-slide`, `--travel`, `motion-full:`), `base.css` (the ring, the
   tones, the faces `tw-panel`, `tw-pop`, `tw-bar`, `tw-field`, `tw-float`), the Vite plugin (`tweakUi`: icons); contract tests.
4. [x] **Port the slice**: Button, Icon, IconTile, Badge, Dot, Eyebrow, Spinner, Empty, FormField, Input, Switch,
   Slider (`bar`, `rail`), Select, Collapsible, ListRow, Modal, Drawer, Toast and Toaster. Not yet run in a browser:
   step 6 is the first that renders them.
5. [x] **Contract tests** (`ui/tests/contract.test.ts`) from SO's `tests/ui`, over the kit's sources: `raw-text`,
   `sfc-style`, `unimported-style`, `layer-literal`, `token-class`, `motion-literal`, `motion-level-source`,
   `color-literal`, `text-off-scale`, `crowded-folder`; no baseline (the kit starts clean). Each was seen to fail on
   a planted file. Dropped as the app's: `raw-control`, `hover-only-reveal`, `radius-off-scale`, `route-query-owner`;
   `native-tooltip` waits for a tooltip in the kit. A glyph is sized by `size-*` (GPUI's per-widget px), not text.
6. [x] **Gallery** (`web/gallery`, `@tweak/gallery`): Storybook 10 from framepod; stories by kind
   (`stories/<kind>/`), every component in one, made of kit components only; the toolbar is step 7's.
   `pnpm --dir gallery dev`; `pnpm --dir gallery build` compiles every SFC, its CSS and the icons (checked: the
   glyphs and the kit's rules are in the bundle). Look at it in a browser.
7. [x] **`@tweak/theme`** (`web/theme`): the crate `tweak-theme-web` (a cdylib over a bare ABI: `tw_alloc`, `tw_css`,
   `tw_free`; profile `wasm`; the target in `rust-toolchain.toml`), `loadTheme()` in `index.ts`, `pnpm build`
   (`build.ts`) writes `dist/theme.wasm` and `dist/source.sha256`. 173 KiB, 70 in gzip, 60 in brotli. Tests: the
   hash is fresh (seen to fail on a planted change), the `web` preset through it equals `theme.generated.css`, a broken
   file is the base. The gallery's toolbar (preset, mode, accent, surface, density, motion) writes a theme file
   through it.
8. [x] **Gates and docs**: `scripts/check.ps1` runs `pnpm --dir web verify` once `web/node_modules` exists; CI sets
   up pnpm and node 24 and installs `web` first; `.claude/rules/web.md`; `CLAUDE.md`, `README.md`. The stories name
   no app (the kit's invariant).
9. [ ] **Taking it**: an empty Vite app installing `@tweak/ui` and `@tweak/theme` by `file:` (a copy in its store, as
   a git install makes) passes vue-tsc, builds (layer order, the kit's classes from inside `node_modules`, the icons,
   the `.wasm` as an asset) and serves in dev (the `.wasm` as `application/wasm`). The same from GitHub
   (`github:tweak-for-me/tweak-ui#<commit>&path:/web/ui`, and `/web/theme`): one toast store in dev, and the
   pre-bundled `@tweak/theme` keeps the `.wasm`'s URL (the optimizer rewrites it). Left: Impulse's workspace entry
   `../tweak-ui/web/ui` with the panel's M1.

## Found on the way
- Tailwind's namespaces share names with the theme's (`--radius-md`, `--font-mono`). `@theme inline reference` maps
  them with no redeclaration (a plain `inline` writes `--radius-md: var(--radius-md)` into `:root, :host`); a test
  holds it.
- The theme's defaults stay unlayered: they beat Tailwind's `@layer theme`, and a host's inline values beat them.
- A text role in the `font` shorthand sorts after `text-control-*` and wins; longhands sort before (a test holds it).
- A component's own CSS is in `@layer components`, so a caller's utilities win, as on any element. It sits in a
  `.css` next to the component, imported by `styles.css`, never in an SFC `<style>`: a bundler emits those first, so
  their `@layer components` came before Tailwind's order and sank under `base` (preflight made every button
  transparent). A test holds it.
- A tone is `data-tone` plus `--tone-*` (base.css), one table for every tinted component, as the GPUI kit's
  `tone(role)`. The prop is `tone`, not `color` (SO) or `role` (an ARIA attribute).
- Hover rules sit under `(hover: hover)`: a tap on a phone would leave a button lit.
- Changed from SO: Chip (a count over a corner) is not in the slice, Badge is (GPUI's `badge`, the tag the panel
  needs); no `scrim` button (GPUI has none); no Label, ErrorTip, ModalActions, overlay gate, `useTimer`, `motion.ts`
  or `placement.ts`; Modal is the GPUI dialog's single card (no stack, no measured morph; `persistent`,
  `ignoreScrim`, `alert`, `closeLabel`); Select has no icon-only face; Input has no `bare`, `warning`, `valid` or
  sizes (one height, as GPUI's text field); Switch is the soft look only (the HUD's off-on pair needs the character's
  `solid_pick`, which the contract does not carry); no bump or spring easing (GPUI moves by fade and slide only).
- Not in the contract yet: the pop's nose (Select draws none), `solid_pick` and the other structural flags. Add
  names to `css` when a web component needs one.
- Copy comes by prop, never in English in the kit: Toaster's `label` and `dismissLabel`, Modal's `closeLabel`,
  Input's `reveal`, Spinner's `label`.
- No wasm-bindgen: its CLI must match the crate's version on every machine. A bare `free` export replaces libc's in
  a native build (clippy caught it), so the exports carry the `tw_` prefix.
- The gallery names the theme crate's six `ACCENTS` itself (a toolbar needs a static list); an `accents` export
  when a second page needs them.
- Installed (not linked), Vite pre-bundles the kit's `.ts` but leaves its `.vue` as source, so `toast.ts` loaded
  twice in dev: `useToast()` filled one store, the Toaster read another. `tweakUi()` now excludes the kit from the
  pre-bundle and includes `@tweak/ui > reka-ui`; seen fixed in the empty app. The gallery links the kit and never
  showed it.
- The icon plugin scans comments too: a doc that writes an icon class literally makes it warn of an unknown icon.
