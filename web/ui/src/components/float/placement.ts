export type Side = 'top' | 'right' | 'bottom' | 'left'
export type Align = 'start' | 'center' | 'end'

/** How every float stands: its gap to what it hangs from, and what it keeps from the window's edge. */
export const STAND = { sideOffset: 6, collisionPadding: 8 }

/** Where a float with a trigger stands, and the caller's attributes: an `aria-label` outranks the trigger's own name,
 *  which reka binds. */
export function stand(attrs: Record<string, unknown>) {
    return {
        ...STAND,
        ...(attrs['aria-label'] ? { 'aria-labelledby': undefined } : {}),
        ...attrs,
    }
}
