/** What a `Modal` and a `Drawer` both take: a `Modal` on a phone hands them to its sheet. */
export interface OverlayParts {
    title: string
    description?: string
    /** What must be answered: no swipe, press outside, Escape or close takes it away. */
    persistent?: boolean
    /** Names the close at the header's end; the words' `close` without it, and no close with neither. */
    closeLabel?: string
    /** How many things it holds, at the header's end. */
    count?: string | number
    /** The body edge to edge: its rows bring their own inset. */
    flush?: boolean
}
