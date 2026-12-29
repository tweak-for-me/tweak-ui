---
paths:
  - "web/**"
---

# Web kit

- `web/ui` (`@tweak/ui`, source only), `web/gallery` (Storybook): a pnpm workspace with its own lockfile. Decisions:
  `DESIGN.md` (Web kit).
- The spec is the GPUI kit and `DESIGN.md`; the code is ported from a Vue kit an app already has. A component comes
  when an app needs it, checked against its GPUI counterpart (look, states, motion); no parity for its own sake.

## Surface

- `@tweak/ui`: the `Tw*` components, `tip` (with one `TwTipLayer` around the app), `openContextMenuFrom`, `useHold`, `useToast`, `provideOverlayGate` (a page hidden but mounted closes its overlays), `applyTheme`, `setWords`, `setGlyphs` and `glyphs`, `dismissTop` (a
  host's back gesture closes the top layer as Escape would), `TONES` and `SIZES`, their types; `styles.css`, imported after the app's `@import "tailwindcss"`; `@tweak/ui/vite` (`tweakUi()`:
  the kit as source, never pre-bundled, and its icons); `@tweak/ui/toast` (`useToast` with no component behind it, for code
  a node test loads).
- Its CSS for an app: the faces (`tw-panel`, `tw-pop`, `tw-bar`, `tw-field`), `type-*` (`type-dialog` for modal and drawer titles), the theme's colors (`text-fg-1`,
  `bg-tone-soft` under a `data-tone`), the density scale on any spacing utility (`p-u-4`, `-mt-u-1`), `layer-*`,
  `safe-*`, `touch-target`, `touch-row`, the `touch:`, `motion-full:` and `motion-fade:` variants.
- The theme in a page: a property per knob (`--accent`, `--radius`, `--pop-lift`) and an attribute per choice (`data-mode`,
  `data-surface`, `data-density`, `data-stage`, `data-theme` for a preset). A `data-theme` below the root is a theme of its
  own: without it the root's colors are inherited already computed. Inside a `hud` one a `web` one keeps the off-on pair
  of its switches. `.tw-stage` draws `--stage`.
- A page reads the theme's names (`DESIGN.md`, Names); `tokens.css` maps Tailwind's onto them.

## Options

One grammar for every component (`DESIGN.md`, Web kit, Options):
- `tone` and `size` are `Tone` and `Size` (`options.ts`); a `tone` defaults to neutral. `TwButton` alone takes `ButtonSize` (`BUTTON_SIZES`): `xs` fits inside a field. Adjacent small squares need `touch` to keep their targets apart.
- `label` is a caption one sees, `title` a block's heading, `description` the line under either; a slot replaces the
  prop of its name. `icon` is a glyph (`TwIcon` alone takes `name`); `#leading` replaces the leading visual, `#actions`
  holds the buttons.
- A pressed `TwButton` never fills its glyph: a power or a grid turns into a blob. A star or a pin that is on passes `:solid`.
- The web's own, not GPUI's: a disabled solid button is gray, a field's caption is a muted hint, a checkbox is 18px with a corner too small to pass for a radio.
- `TwTextarea` uses native `rows`, not a single-line control height. Enter inserts a newline, including inside forms.
- A control takes its name, description and error from the `TwFormField` over it or the `TwFormRow` beside it (`useField`),
  alone from `aria-label`. A row draws no hairline: its list is `divide-y`.
- One of a few: `TwSegmented` (words side by side), `TwRadioGroup` of `TwRadioCard`s (a description, a picture), `TwSelect`
  (many). Their model is spelled out (`useModel`): `defineModel` would type a pick as maybe empty.
- `TwRadioCard` with `icon` draws a tile in the selected tone and moves the mark to the end. `#leading` gets `checked` to draw its own visual. The default slot replaces the whole face.
- A field is as wide as its place and taller than a button of its size (`h-field-*`, `HEIGHTS`; the web's own), 44px under a finger at least. A button joined to its end takes `h-field-*!`. `TwInput bare` has no face, height or inset: it
  stands in a surface that has them. `class` dresses the frame; the text takes `[&>input]:`.
- `TwPinInput` is one native input under drawn cells: a paste, a message's code and a label are the browser's.
- What cannot be taken back is held: `TwHoldButton`, or `useHold` for another gesture (`pans` inside a scroller).
- A name for assistive tech only is the `aria-label` attribute, which reaches the element that takes the focus.
- A part the kit draws is named by `<part>Label` (`closeLabel`, `offLabel`) or the app's `setWords`; an opt-in one takes
  `boolean | string` (`reveal`, `clear`, as `error`). With no word it is left out, but a toast's close.
- A question with one answer that goes on is `TwConfirm`: the caller closes it, `pending` holds it.
- A float is `v-bind="tip(..)"`, `TwPopover`, `TwMenu` or `TwContextMenu` (one list of `MenuItem`s and `MenuGroup`s), placed by
  `side` and `align`, sized by its `class`; it has no nose. A pick runs in its click; one that opens what takes the focus
  says `opens` and runs after the menu, with the focus back.
- `TwCard` pads its content; `flush` leaves that to rows with insets of their own (`divide-y` draws their hairlines).
- `TwCallout` has no stock glyph and no role (with no title its text is `type-note`, not a hint): the caller gives `icon`, and `role="alert"` or `"status"` to one that appears.
- `TwAsyncView` swaps the content for the slot of its `status`; the words of `#empty` and `#error` are the caller's.
- `TwTabs` draws a slot per tab's `value`. `TwProgress` counts from 0 to 1, with no `value` it only runs.
- `TwScrollArea` is as tall as its content up to the caller's bound, and exposes `viewport` for a virtual list.
- `bare`: the slot is an overlay's whole face, padding and close too; its title stays for assistive tech.
- `persistent`: what must be answered; no close is drawn on it. Reka tracks swipes and resolves snaps; the kit animates the offsets (`DESIGN.md`, TwDrawer). Reka's registered lengths do not inherit into pseudo-elements.

## Rules

- The kit derives no color, size or font: a name it lacks goes into `tweak_theme::css` first, then the bless. Only
  `theme.generated.css` holds formulas, printed from `theme/src/resolve.rs`; its `:where` lets an app's `:root` win.
- The exception is `surface.css`: the faces, and the web's own Subtle and Glass. The GPUI kit has others under the same
  names; do not port one to the other. A name a material adds is reset in its first rule, or it leaks into a flat theme
  below (tested). A page that takes a native host's values (`applyTheme`) sets no
  `data-surface`: they carry no sheen and no gradient edge, and the two would mix.
- A dark Subtle float is blur alone (`--pop-veil: 0`): a part drawn in its color takes `bg-pop`, the solid tone, never
  `var(--pop-fill)`; a float inside a face, with no blur of its own, is filled with it too.
- Glass's sheen and edge are background images over a transparent border: a color utility (`bg-panel`) keeps them, an image
  of the caller's own or a `background` shorthand drops both, so it brings a border color.
- A browser clips a color outside sRGB where the resolver lowers its chroma: vivid accent text and a status fill's hover
  differ a little from the desktop.
- A preset that picks solid is listed in the `solid-pick:` variant (`base.css`; a test compares them).
- A tint is `data-tone` with `--tone-*` (`base.css`); the prop is `tone`.
- `class` and `style` dress the visible root (a field's frame, a switch's row, a dialog's card); other attributes go to
  reka's root where there is one (its options and events stay open), else to the control. A renderless root takes
  `inheritAttrs: false`. The kit's defaults bind before the caller's attributes, so the caller's win.
- A glyph the kit draws is a key of `glyphs` (`components/icon/glyphs.ts`), never a literal in a component.
- Distance moves through `--travel` (0 when motion is reduced); a loop that moves runs only under `motion-full:`, one
  that only fades under `motion-fade:` too.
- An overlay opened from another lies over it with its own scrim, nothing under it moves. Its portal is mounted anew at
  each open (`useOpenings`): one kept from before would lie under what opened since.
- Hover looks sit under `@media (hover: hover)`: a tap would leave them lit.
- Every component gets a story file, `web/gallery/stories/<kind>/<Component>.stories.ts`: `component`, a Playground whose
  args drive the Controls, then Variants and States that draw every prop and slot, not only as a control
  (`stories.test.ts`; `UNDRAWN` lists what draws nothing); made of kit components only, naming no app.
- `web/ui/tests` hold the rest (copy, literals, layers, glyphs, scales, where component CSS lives, the density scale,
  where attributes land, every option in a story); a rule they enforce stays there.

## Generated, committed

- `web/ui/src/theme.generated.css`: `TWEAK_BLESS=1 cargo test -p tweak-theme css`.

## Traps

- A plain `@theme inline` redeclares the theme's names in `:root`; `@theme inline reference` does not.
- A role in the `font` shorthand outranks `text-control-*`: `type.css` writes longhands.
- An SFC `<style>` lands before Tailwind's layer order, so its `@layer components` sinks under `base`.
- Tailwind sorts one property's utilities by name: a caller's `w-48` loses to the kit's `w-full` on the same element.
  The caller writes `w-48!`.
- Menu and select items use `tw-menu-row`: `min-h-8` beats `touch-row` in compiled CSS. Keep `TwSelect`'s scroller height stable: mounting scroll arrows clips the focused item on End.
- A density step off the scale (`--spacing-u-*` in `tokens.css`) draws nothing; a test lists every one the kit names.
- Reka's portals draw only once mounted: no server render reaches a dialog, so `attrs.test.ts` mounts in jsdom.
- Interrupting a modal drawer's exit can retain its layer through Reka's pointer guard. A host with an inert background can use `modal="trap-focus"`.
- The icon plugin takes every literal `icon-[set--glyph]`, comments included.
- Reka sets `--reka-*` at runtime: the contract test exempts them.
