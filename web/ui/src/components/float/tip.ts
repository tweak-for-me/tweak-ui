import type { Side } from './placement'

export interface TipOptions {
    /** The text names the control too, for one that is only an icon. */
    label?: boolean
    side?: Side
    disabled?: boolean
}

/** A hint for any element, `v-bind="tip(text)"`: `TwTipLayer` shows the one bubble, nothing mounts per hint. */
export function tip(
    text: string | undefined,
    { label, side, disabled }: TipOptions = {},
) {
    const shown = !disabled && !!text
    return {
        'data-tip': shown ? text : undefined,
        'data-tip-side': side,
        // Reka's mark of a trigger, for the way of the pointer from it to the bubble.
        'data-grace-area-trigger': shown ? '' : undefined,
        'aria-label': label ? text : undefined,
    }
}
