import { shallowReactive } from 'vue'

/** The glyphs the kit draws itself, named as the GPUI kit's stock ones, as `TwIcon` names. */
const STOCK = {
    x: 'icon-[lucide--x]',
    check: 'icon-[lucide--check]',
    minus: 'icon-[lucide--minus]',
    plus: 'icon-[lucide--plus]',
    chevronDown: 'icon-[lucide--chevron-down]',
    chevronUp: 'icon-[lucide--chevron-up]',
    eye: 'icon-[lucide--eye]',
    eyeOff: 'icon-[lucide--eye-off]',
    circleCheck: 'icon-[lucide--circle-check]',
    triangleAlert: 'icon-[lucide--triangle-alert]',
    circleX: 'icon-[lucide--circle-x]',
    info: 'icon-[lucide--info]',
}

export type Glyphs = typeof STOCK

const current = shallowReactive({ ...STOCK })

export const glyphs: Readonly<Glyphs> = current

/** An app on another icon set swaps any, kit-wide; its names must be literal in the sources `tweakUi()` scans. */
export function setGlyphs(own: Partial<Glyphs>): void {
    Object.assign(current, own)
}
