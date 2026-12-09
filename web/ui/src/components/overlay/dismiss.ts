/**
 * Closes the top open layer (a modal, a drawer, a select's list) as Escape would, for a host's own back gesture;
 * `false` when none is open. A persistent one stays, and Back is still spent on it.
 */
export function dismissTop(): boolean {
    if (!document.querySelector('[data-dismissable-layer]')) return false
    // Cancelable as a real key's: a persistent layer refuses it by preventing it.
    document.dispatchEvent(
        new KeyboardEvent('keydown', {
            key: 'Escape',
            bubbles: true,
            cancelable: true,
        }),
    )
    return true
}
