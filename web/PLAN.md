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
   `../tweak-ui/web/ui` with the panel's M3 (its skeleton).

## Slice 2: the panel's design
The design (approved 2026-12-07, local): `/Users/kitbyte/repos/self/pet/impulse/docs/design/panel-redesign`, its kit
map in `spec.md`, each component's look in `mock.css`. Two corrections to it: no Modal card on a phone (dialogs are
drawers there, item 22), and the stepped slider's cells are a variant of the ticks look.
10. [x] **New**: `Bar` (`edge` top or bottom: the bar face, a hairline on the inner edge, the safe area's padding),
    `ChipRow` (one line, scrolls sideways, no fade), `Callout` (a tone's soft fill and edge, an icon, `hint` text),
    `Kbd` (`tag` role, `stroke-2` edge, `--unit` × 5 tall), `NumberField` (reka's: minus, field, plus, the buttons
    once named; `min`, `max`, `step`, `staged`, `compact`; no wheel change; a blank commit shows the last value back),
    `Cover` (art or initials on `neutral-soft`, `sm`/`md`).
11. [x] **Changed**: `Button` (`text` role, `icon`/`iconEnd`, `pressed` as `aria-pressed` with accent ink and a filled
    glyph, `truncate`), `Input` (`clear`, named by it; `leading`/`trailing` were there), `<mark>` in the base,
    `ListRow` (`leading`/`title`/`badge`/`meta`/`actions`/`body` slots, `description`). No change needed: `Collapsible`
    (its `trigger` slot takes a count and an aside), `Dot` (`lg` was there), `Toaster` (`--toast-offset-bottom` was
    there). Dropped: ListRow `locked` (its controls take `disabled`).
12. [x] **Switch cells**: not a look but the theme's pick: `css` exports `--pick` (`solid_pick`), `applyTheme` sets
    `data-pick`, and a switch given `offLabel` and `onLabel` is the OFF/ON pair under `solid`, a thumb under `soft`.
13. [x] **Slider `look="ticks"`** (6 × 15 px, 3 px gap, lit up to the value, narrower where the width runs out) **and
    `cells`** (blocks sharing the width). A bar past 31 steps, for a range, or where `step` does not divide the span
    (float error forgiven). The grip is an unseen box one tick wide, so reka's inset span and the bubble center each
    step on its tick at any width.
14. [x] **Drawer for dialogs**: `closeLabel` puts a close button in the header (when dismissible); a confirm's answers
    go in `footer` (a story shows one). A Modal on a phone is this sheet (item 22).
15. [x] **Touch mode**: the `touch` variant (`pointer: coarse` or `data-touch` on the root) and `--touch` (44 px under
    it, 0 elsewhere). `touch-target` and `touch-row` are under it, so a mouse sees no change; Switch cells,
    NumberField's buttons and Slider ticks/cells grow by `max(.., var(--touch))`. The gallery has a Touch toolbar knob.
16. [x] **The panel's design pass**: `Collapsible` `title`/`count`/`icon`/`aside` (a band head: a line under it while
    open, one between titled neighbours); `ListRow` `flush` (edge to edge, `selected` fill, the name wraps, the list
    draws `divide-y`), `dense` and `stretch` (the title's button covers the row, under the actions); `Drawer` `meta`
    and `flush`; `Empty` `tone`; `Input` and `Select` `size`; `Button` `wrap` and `solid` (via `Icon` `solid`),
    `block` buttons share a row; Slider `cells` are one strip (a field's outer corners, square inside); Switch `pair`
    (the cells whatever the pick, as GPUI's `switch_pair`); a locked Switch pair and ticks drop the accent, keep the state;
    `border-panel-stroke`; the Vite plugin strips `?v=` from the icons map's id.

## Slice 3: options and flexibility
17. [x] **One grammar** (`DESIGN.md`, Options): `Size` and `Tone` in `options.ts` (`SIZES`, `TONES`), no component's
    own list; `Input`, `Select` and `Cover` take every size, `NumberField` takes `size`; every `tone` defaults to
    neutral (`Dot` was success). Contract rules `own-scale` and `glyph-literal`.
18. [x] **Attributes where a caller means them**: `Modal` and `Drawer` give theirs to the card (their roots render
    nothing, so a class was lost); `Input` and `Switch` dress the frame and the row with `class` and `style`, the rest
    goes to the control; `NumberField` and `Slider` keep reka's root and send `aria-label` to the input and every grip;
    the kit's `aria-*` bind before the caller's (an `aria-describedby` was wiped). `Switch` reads a `FormField` and
    links its description. `attrs.test.ts` (jsdom) holds each.
19. [x] **Words and glyphs**: `setWords` (close, off, on, decrease, increase, reveal, clear), a control's prop first;
    `setGlyphs` over `glyphs`, the GPUI kit's stock names. `Modal`'s close shows by the word, never when `persistent`.
20. [x] **Density** on Tailwind's spacing names (`--spacing-u-*`, a closed scale): `Drawer`'s `mt-u-1` drew nothing.
    `device.css` holds the safe area and touch; `Slider`'s thickness is `--sl-h` in its CSS, which a class may set.
21. [x] **Gallery**: a story file per component, a Playground of its options, then Variants and States drawing every
    prop and slot (`stories.test.ts`: it renders each story's template). The Toast stories mount their own toaster
    (`parameters.toaster: false`), so its options are args.
22. [x] **A dialog by the screen**: narrower than `sm` (640 px, `useNarrow`) `Modal` is a bottom `Drawer` with the
    same parts (title, description, close, body, `actions`; an `alert` stays `alertdialog`), a card wider; a `Drawer`
    is a sheet on every screen. `Modal` takes the sheet's `count` and `flush`. A sheet's answers share its width
    (no `block` needed), a card's stand at its end.

Breaking for an app on the kit (its vue-tsc does not flag an unknown prop or slot: each falls through silently):
- `TwDrawer` `#footer` is `#actions`, `meta` is `count`, `dismissible` is `persistent` (inverted).
- `TwCallout` `text` and `TwFormField` `note` are `description`; `TwListRow` `#meta` is `#description`;
  `TwCollapsible` `#icon` is `#leading`; `TwIconTile` `name` is `icon`.
- `TwEmpty` `#leading` replaces the tile: a glyph is `icon="…"`, a spinner `<TwIconTile size="lg"><TwSpinner /></TwIconTile>`.
- `TwSlider`, `TwNumberField`, `TwSpinner` and `TwToaster` `label` is the `aria-label` attribute; `TwSwitch` `ariaLabel`
  is the attribute too, unchanged in a template. `TwToaster` `dismissLabel` is `closeLabel`, or the words' `close`.
- `TwInput` `reveal` and `clear` also take `true` (the words'); a string still names them.
- The words once at the root: `setWords({ close, off, on, decrease, increase, reveal, clear })` in place of each
  `closeLabel`, `offLabel`, `onLabel`, `decrementLabel`, `incrementLabel`, which stay for a word of its own.
- Gone: `ButtonSize`, `CoverSize`, `DotSize`, `IconTileSize` (`Size`).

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
- Copy is the app's, never English in the kit: by prop, or once by `setWords` (slice 3).
- No wasm-bindgen: its CLI must match the crate's version on every machine. A bare `free` export replaces libc's in
  a native build (clippy caught it), so the exports carry the `tw_` prefix.
- The gallery names the theme crate's six `ACCENTS` itself (a toolbar needs a static list); an `accents` export
  when a second page needs them.
- Installed (not linked), Vite pre-bundles the kit's `.ts` but leaves its `.vue` as source, so `toast.ts` loaded
  twice in dev: `useToast()` filled one store, the Toaster read another. `tweakUi()` now excludes the kit from the
  pre-bundle and includes `@tweak/ui > reka-ui`; seen fixed in the empty app. The gallery links the kit and never
  showed it.
- The icon plugin scans comments too: a doc that writes an icon class literally makes it warn of an unknown icon.
