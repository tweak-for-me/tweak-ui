# Theme review: contrast and delivery

## Text contrast

**Decision: keep the original palette.** The screenshots show the current defaults on the left (Before, `5695bcf`) and a rejected experiment on the right (After). The experiment raised the light `web` warning's hover contrast from **1.92:1** to **4.77:1**, but turned amber `#e19000` into brown `#875400` on every warning label.

The same token serves several controls. Fitting it to the hardest background also darkened error text that already reached 5.20:1 on white. Use the measurements to decide which pairs deserve attention. Any stronger correction should be a choice, not a change to every preset.

Each Hover column shows the preceding button under the pointer. Pressed is a selected warning button under the pointer, with accent lettering. Disabled is a visual reference, not a contrast target.

![Light web preset: badges, soft and solid buttons, selected row, validation error and warning](contrast/web-light.webp)

![Dark web preset: lighter accent and danger text on the same backgrounds](contrast/web-dark.webp)

### What the experiment changed

The experimental resolver adjusted OKLCH lightness for colored text and opacity for secondary text. It reversed some hover changes to keep a solid button's caption legible. Both kits now use the original resolver again, including its choice of black or white text on solid fills.

| Text and background | Default | Experiment |
| --- | ---: | ---: |
| Web light, warning on soft | 2.13 | 5.28 |
| Web light, warning on soft hover | 1.92 | 4.77 |
| Web light, success on soft hover | 2.52 | 4.71 |
| Web light, danger on soft hover | 3.13 | 4.61 |
| Web light, white on solid danger hover | 4.41 | 6.56 |
| Web dark, accent on pressed warning hover in a panel | 3.21 | 4.69 |
| Web dark, danger badge in a selected row in a panel | 3.54 | 4.61 |
| HUD dark, hint in an accent-selected row in a pop | 3.88 | 5.22 |

### GPUI gallery

The native gallery draws the same callouts over its own stage. These are crops of `feedback/callout` with `extends: web`, not browser screenshots.

![GPUI light callout headings before and after](contrast/gpui-light.webp)

![GPUI dark callout headings before and after](contrast/gpui-dark.webp)

[HUD light buttons](contrast/gpui-button.webp) · [HUD light steps, before above and after below](contrast/gpui-steps.webp)

### Coverage

The [audit](../theme/tests/contrast.rs) reports text below **4.5:1** without failing the build for a color choice. It composites translucent layers in sRGB before linearizing the two visible colors for the WCAG ratio. The table uses 8-bit CSS colors, not antialiased pixels from screenshots.

Each preset and mode has 99 checks. Each check takes the lowest ratio across page, panel, bar and pop. The matrix covers twelve pairs per semantic role (including badges over selected rows), fourteen secondary-text pairs (including checked tiles on hover) and one selected segment on its track. Some pairs exercise the tokens beyond what a single widget draws. `winter` forces dark mode on snow, so it counts once.

| Preset | Default below 4.5 | Experiment below 4.5 | Lowest in experiment |
| --- | ---: | ---: | ---: |
| [Web light](contrast/web-light.webp) | 55 | 0 | 4.57 |
| [Web dark](contrast/web-dark.webp) | 29 | 0 | 4.60 |
| [HUD light](contrast/hud-light.webp) | 50 | 0 | 4.58 |
| [HUD dark](contrast/hud-dark.webp) | 12 | 0 | 4.60 |
| [OLED light](contrast/oled-light.webp) | 57 | 0 | 4.58 |
| [OLED dark](contrast/oled-dark.webp) | 5 | 0 | 4.60 |
| [Winter](contrast/winter-dark.webp) | 13 | 0 | 4.59 |
| **Total** | **221 / 693** | **0 / 693** | **4.57** |

Additional comparisons: [light dialog](contrast/web-light-modal.webp), [dark dialog](contrast/web-dark-modal.webp), [light with #ee2288](contrast/web-light-custom.webp), [dark with #393585](contrast/web-dark-custom.webp). The web captures use the Vue components in Chromium at 2x with forced `:hover`. Native shots use the gallery's `shot` feature on macOS. The paired images are lossless WebP.

As a separate check, Chromium's computed text colors and ancestor backgrounds on the 11 web screens gave 86 of 450 samples below 4.5 before and none after. The lowest after was 4.58:1 on the hovered soft Danger button in light `hud` and `oled`. This includes the sample headings and excludes disabled buttons. It checks the actual CSS cascade rather than every possible token pairing.

Run `cargo test -p tweak-theme --test contrast -- --nocapture` for the current presets, both native and rounded to 8 bits. The tests assume the stage's base color underneath each surface. They do not certify arbitrary overrides, patterned or moving backgrounds, stacked translucent panels, intermediate animation frames, disabled controls or the ten decorative hues. A host placing text over media needs a backing it can predict.

## Delivering a theme

**Decision: the page computes the theme in CSS.** `theme.generated.css` holds the resolver's formulas over a property per knob. An app sets `--accent` or `data-surface` and the browser recomputes what depends on it, with no engine and no build step.

The formulas are written once, in [resolve.rs](../theme/src/resolve.rs), generic over the number they compute in. `f32` gives GPUI its colors. `Css` prints the same expression as `calc()` and `oklch(from ...)`. A test runs all 324 combinations of attributes through the generated rules and compares them with the resolver.

| Artifact | Bytes | Brotli bytes |
| --- | ---: | ---: |
| Before: `web` in dark and light, fixed colors | 9,360 | 1,702 |
| Now: live, with `hud`, `oled`, surfaces, densities and stages | 29,212 | 2,951 |
| Before: `theme.wasm`, for any other theme (removed) | 184,082 | 62,783 |

Chromium against the previous engine, 454 looks with random knobs: every size, shadow, blur and font matches, and 95% of colors are within 1/255. The rest are outside sRGB, where a browser clips and the resolver lowers chroma: accent text of a vivid accent, the hover of a solid status button, a chart's series under a grey accent (a grey has no hue). Safari and Firefox have not been measured.

A host that resolves the theme itself still sends `tweak_theme::css(&theme)` to `applyTheme`. Its inline values outrank the formulas.

## Separate integration questions

These review findings remain open. They do not need a new theme format.

- Can a host import component styles without resetting its Tailwind colors, type, shadows and animations or restyling the whole page? Keep the current full-page entry for existing apps.
- Can two locally themed roots keep their own dialogs, selects, words and notifications? Check portal placement and the `:root` motion selectors together.
- Can a custom control inside `TwFormField` use the field's label, error and ID? A caller's `id` currently breaks the label association on `TwInput`, `TwSwitch` and `TwSelect`.
- Can a translated GPUI tab or radio option keep focus when its label changes or matches a neighbor? A stable key would separate identity from copy.
- Check a consumer against a fresh `file:` install and strict Vue templates. A stale package can hide new exports; a source alias alone can load a second Vue instance.
