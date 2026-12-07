/** A role's colors as the theme resolves them (`--<tone>-*`), as the GPUI kit's `Role`; a tinted component takes one
 *  and sets `data-tone`, which maps them to `--tone-*` (`bg-tone-soft`, `text-tone-ink`). */
export const TONES = [
    'neutral',
    'accent',
    'success',
    'warning',
    'danger',
    'info',
] as const
export type Tone = (typeof TONES)[number]

/** As the GPUI kit's `Size`: a control's height (`--control-h-*`, the style's), or a mark's own size. */
export const SIZES = ['sm', 'md', 'lg'] as const
export type Size = (typeof SIZES)[number]
