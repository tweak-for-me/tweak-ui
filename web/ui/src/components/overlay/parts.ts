import { computed, useAttrs } from 'vue'
import { words } from '../../words'

/** What a `Modal` and a `Drawer` both take: a `Modal` on a phone hands them to its sheet. */
export interface OverlayParts {
    title: string
    description?: string
    /** The title and description for assistive tech only: the slot is the whole face, its padding and close too. */
    bare?: boolean
    /** What must be answered: no swipe, press outside, Escape or close takes it away. */
    persistent?: boolean
    /** Names the close at the header's end; the words' `close` without it, and no close with neither. */
    closeLabel?: string
    /** How many things it holds, at the header's end. */
    count?: string | number
    /** The body edge to edge: its rows bring their own inset. */
    flush?: boolean
}

export function useParts(props: OverlayParts) {
    const attrs = useAttrs()
    return {
        /** The close's name; no close is drawn without one. */
        close: computed(() =>
            props.persistent || props.bare
                ? undefined
                : (props.closeLabel ?? words().close),
        ),
        // No description: none is referenced, so reka does not warn of a missing one.
        content: () =>
            props.description
                ? attrs
                : { 'aria-describedby': undefined, ...attrs },
    }
}
