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
/** The theme's hues (`--hue-*`) as tones: what a user marks things with, standing for nothing. */
export const HUES = [
    'hue-1',
    'hue-2',
    'hue-3',
    'hue-4',
    'hue-5',
    'hue-6',
    'hue-7',
    'hue-8',
    'hue-9',
    'hue-10',
] as const
export type Tone = (typeof TONES)[number] | (typeof HUES)[number]

/** As the GPUI kit's `Size`: a control's height (`--control-h-*`, the style's), or a mark's own size. */
export const SIZES = ['sm', 'md', 'lg'] as const
export type Size = (typeof SIZES)[number]

export const BUTTON_SIZES = ['xs', ...SIZES] as const
export type ButtonSize = (typeof BUTTON_SIZES)[number]

/** One of a few (a select, a segmented control, tabs): what it shows and what it stands for. */
export interface Option<T extends string | number = string | number> {
    label: string
    value: T
    icon?: string
    disabled?: boolean
}

export function toOption<T extends string | number>(
    item: Option<T> | T,
): Option<T> {
    return typeof item === 'object'
        ? item
        : { label: String(item), value: item }
}
